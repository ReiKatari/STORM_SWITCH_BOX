//! Native Rust reverse-engineered hacPack: builds Program/Control/Meta/Data/PublicData/Manual NCAs,
//! NSP/XCI/NSZ/XCZ containers, NRO->NSP forwarders, fast in-place Control NCA patching, and HardPatch.
use std::collections::{BTreeMap, HashSet};
use std::fs::{self, File, OpenOptions};
use std::io::{BufWriter, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use anyhow::{anyhow, Result};
use sha2::{Digest, Sha256};

use crate::hac::cnmt::{
    CnmtContentRecord, CnmtFile, CNMT_TYPE_ADD_ON_CONTENT, CNMT_TYPE_APPLICATION, CNMT_TYPE_PATCH,
    CONTENT_CONTROL, CONTENT_HTML_DOC, CONTENT_LEGAL_INFO, CONTENT_META, CONTENT_PROGRAM,
    CONTENT_PUBLIC_DATA,
};
use crate::hac::ivfc::{build_hierarchical_sha256_pfs0, build_ivfc_section_from_bytes};
use crate::hac::keys::{aes_ecb_encrypt_block, apply_aes_ctr_at, build_section_ctr_iv, SwitchKeySet};
use crate::hac::nacp::patch_nacp_in_place;
use crate::hac::nca::{NcaContentType, NcaHeader, OpenedNca, NCA_HEADER_SIZE};
use crate::hac::ncz::compress_container_to_nsz_or_xcz_ext;
use crate::hac::npdm::patch_npdm_title_id;
use crate::hac::pfs0::{build_pfs0_bytes, write_pfs0_to_writer, Pfs0Header, Pfs0WriteSource};
use crate::hac::romfs::{build_romfs_bytes, RomFsInputSource};
use crate::hac::storage::{FileStorage, VirtualStorage};
use crate::hac::xci::{write_xci_to_writer, OpenedXci};
use crate::hac::{align_up, hex_encode};

#[derive(Debug, Clone)]
pub struct BuiltNca {
    pub nca_id: [u8; 16],
    pub sha256: [u8; 32],
    pub size: u64,
    pub content_type: u8,
    pub file_name: String,
    pub bytes: Vec<u8>,
}

pub struct PackGameOptions {
    pub title_id: u64,
    pub version: u32,
    pub key_generation: u8,
    pub exefs_files: BTreeMap<String, Vec<u8>>,
    pub romfs_files: BTreeMap<String, RomFsInputSource>,
    pub nacp_bytes: Vec<u8>,
    pub icon_bytes: Option<Vec<u8>>,
    pub output_path: PathBuf,
    pub output_format: String, // "nsp", "nsz", "xci", "xcz"
    pub compress_level: i32,
    pub rsv_cap: Option<u32>,
    pub strip_titlerights: bool,
    pub block_compression: bool,
    pub block_size_mb: u32,
    pub threads: u32,
}

fn finalize_nca(
    content_type: NcaContentType,
    cnmt_content_type: u8,
    title_id: u64,
    key_generation: u8,
    sections: Vec<([u8; 0x200], Vec<u8>)>,
    keys: &SwitchKeySet,
) -> Result<BuiltNca> {
    let hk = keys
        .header_key
        .as_ref()
        .ok_or_else(|| anyhow!("Missing header_key in prod.keys"))?;
    let kg = key_generation.max(1);
    let content_key: [u8; 16] = rand::random();
    let kaek = keys.key_area_key(0, kg).ok_or_else(|| {
        anyhow!(
            "Missing key_area_key_application_{:02x} in prod.keys for key_generation {}",
            kg.saturating_sub(1),
            kg
        )
    })?;
    let mut enc_key = content_key;
    aes_ecb_encrypt_block(&kaek, &mut enc_key);

    let mut hdr = [0u8; NCA_HEADER_SIZE];
    hdr[0x200..0x204].copy_from_slice(b"NCA3");
    hdr[0x204] = 0; // Download distribution
    hdr[0x205] = content_type as u8;
    if kg <= 2 {
        hdr[0x206] = kg;
        hdr[0x220] = 0;
    } else {
        hdr[0x206] = 2;
        hdr[0x220] = kg;
    }
    hdr[0x207] = 0; // kaek_index = Application
    hdr[0x210..0x218].copy_from_slice(&title_id.to_le_bytes());
    for s in 0..4 {
        let o = 0x300 + s * 16;
        hdr[o..o + 16].copy_from_slice(&enc_key);
    }

    let mut body = Vec::new();
    let mut cur_sector = (NCA_HEADER_SIZE / 0x200) as u32;

    for (idx, (fs_hdr, mut sec_data)) in sections.into_iter().enumerate().take(4) {
        let padded_len = align_up(sec_data.len() as u64, 0x200) as usize;
        sec_data.resize(padded_len, 0);
        let abs_start = (cur_sector as u64) * 0x200;

        if fs_hdr[0x04] == 3 {
            let mut upper = [0u8; 8];
            upper.copy_from_slice(&fs_hdr[0x140..0x148]);
            let iv = build_section_ctr_iv(&upper, 0);
            apply_aes_ctr_at(&content_key, &iv, abs_start, &mut sec_data);
        }

        let end_sector = cur_sector + (padded_len / 0x200) as u32;
        let eo = 0x240 + idx * 16;
        hdr[eo..eo + 4].copy_from_slice(&cur_sector.to_le_bytes());
        hdr[eo + 4..eo + 8].copy_from_slice(&end_sector.to_le_bytes());
        hdr[eo + 8..eo + 12].copy_from_slice(&1u32.to_le_bytes());

        let fho = 0x400 + idx * 0x200;
        hdr[fho..fho + 0x200].copy_from_slice(&fs_hdr);
        let fh_sha: [u8; 32] = Sha256::digest(&fs_hdr).into();
        hdr[0x280 + idx * 0x20..0x2A0 + idx * 0x20].copy_from_slice(&fh_sha);

        body.extend_from_slice(&sec_data);
        cur_sector = end_sector;
    }

    let total_size = (NCA_HEADER_SIZE + body.len()) as u64;
    hdr[0x208..0x210].copy_from_slice(&total_size.to_le_bytes());

    let enc_hdr = NcaHeader::encrypt_raw(&hdr, hk)?;
    let mut full = Vec::with_capacity(total_size as usize);
    full.extend_from_slice(&enc_hdr);
    full.extend_from_slice(&body);

    let sha256: [u8; 32] = Sha256::digest(&full).into();
    let mut nca_id = [0u8; 16];
    nca_id.copy_from_slice(&sha256[..16]);
    let file_name = if cnmt_content_type == CONTENT_META {
        format!("{}.cnmt.nca", hex_encode(&nca_id))
    } else {
        format!("{}.nca", hex_encode(&nca_id))
    };

    Ok(BuiltNca {
        nca_id,
        sha256,
        size: total_size,
        content_type: cnmt_content_type,
        file_name,
        bytes: full,
    })
}

pub fn pack_control_nca(
    title_id: u64,
    key_generation: u8,
    nacp_bytes: Vec<u8>,
    icon_bytes: Option<Vec<u8>>,
    keys: &SwitchKeySet,
) -> Result<BuiltNca> {
    pack_control_nca_with_extras(title_id, key_generation, nacp_bytes, icon_bytes, BTreeMap::new(), keys)
}

/// Rebuilds a Control NCA while preserving ALL localized `icon_*.dat` files and extra Control RomFS files.
/// When `icon_bytes` is `Some`, replaces existing `icon_*.dat` entries (or creates `icon_AmericanEnglish.dat`
/// if none existed); when `None`, preserves all existing `icon_*.dat` entries from `extra_files` verbatim.
pub fn pack_control_nca_with_extras(
    title_id: u64,
    key_generation: u8,
    nacp_bytes: Vec<u8>,
    icon_bytes: Option<Vec<u8>>,
    extra_files: BTreeMap<String, Vec<u8>>,
    keys: &SwitchKeySet,
) -> Result<BuiltNca> {
    let mut map: BTreeMap<String, RomFsInputSource> = BTreeMap::new();
    let mut existing_icon_keys: Vec<String> = Vec::new();
    for (k, v) in extra_files {
        let k_norm = k.trim_start_matches('/').replace('\\', "/");
        if k_norm.eq_ignore_ascii_case("control.nacp") {
            continue;
        }
        let low = k_norm.to_ascii_lowercase();
        if low.starts_with("icon_") && low.ends_with(".dat") {
            existing_icon_keys.push(k_norm.clone());
        }
        map.insert(k_norm, RomFsInputSource::Bytes(v));
    }
    map.insert("control.nacp".to_string(), RomFsInputSource::Bytes(nacp_bytes));
    if let Some(icon) = icon_bytes {
        if existing_icon_keys.is_empty() {
            map.insert("icon_AmericanEnglish.dat".to_string(), RomFsInputSource::Bytes(icon));
        } else {
            for ik in existing_icon_keys {
                map.insert(ik, RomFsInputSource::Bytes(icon.clone()));
            }
        }
    }
    let romfs = build_romfs_bytes(map)?;
    let (sec, ivfc) = build_ivfc_section_from_bytes(&romfs);
    let mut fs_hdr = [0u8; 0x200];
    fs_hdr[0..2].copy_from_slice(&2u16.to_le_bytes());
    fs_hdr[2] = 0; // RomFS
    fs_hdr[3] = 3; // HierarchicalIntegrity
    fs_hdr[4] = 3; // AesCtr
    ivfc.write_into_fs_header(&mut fs_hdr);
    finalize_nca(
        NcaContentType::Control,
        CONTENT_CONTROL,
        title_id,
        key_generation,
        vec![(fs_hdr, sec)],
        keys,
    )
}

pub fn pack_program_nca(
    title_id: u64,
    key_generation: u8,
    exefs_files: BTreeMap<String, Vec<u8>>,
    romfs_files: BTreeMap<String, RomFsInputSource>,
    keys: &SwitchKeySet,
) -> Result<BuiltNca> {
    let mut sections = Vec::new();
    // Section 0: ExeFS PFS0
    if !exefs_files.is_empty() {
        let items: Vec<(String, Vec<u8>)> = exefs_files
            .into_iter()
            .map(|(k, mut v)| {
                if k.eq_ignore_ascii_case("main.npdm") {
                    let _ = patch_npdm_title_id(&mut v, title_id);
                }
                (k, v)
            })
            .collect();
        let pfs0 = build_pfs0_bytes(&items);
        let mut fs_hdr = [0u8; 0x200];
        fs_hdr[0..2].copy_from_slice(&2u16.to_le_bytes());
        fs_hdr[2] = 1; // PFS0
        fs_hdr[3] = 2; // HierarchicalSha256
        fs_hdr[4] = 3; // AesCtr
        let sec = build_hierarchical_sha256_pfs0(&pfs0, 0x10000, &mut fs_hdr);
        sections.push((fs_hdr, sec));
    }
    // Section 1: RomFS IVFC
    if !romfs_files.is_empty() {
        let romfs = build_romfs_bytes(romfs_files)?;
        let (sec, ivfc) = build_ivfc_section_from_bytes(&romfs);
        let mut fs_hdr = [0u8; 0x200];
        fs_hdr[0..2].copy_from_slice(&2u16.to_le_bytes());
        fs_hdr[2] = 0; // RomFS
        fs_hdr[3] = 3; // HierarchicalIntegrity
        fs_hdr[4] = 3; // AesCtr
        ivfc.write_into_fs_header(&mut fs_hdr);
        sections.push((fs_hdr, sec));
    }
    if sections.is_empty() {
        return Err(anyhow!("Program NCA requires ExeFS or RomFS content"));
    }
    finalize_nca(
        NcaContentType::Program,
        CONTENT_PROGRAM,
        title_id,
        key_generation,
        sections,
        keys,
    )
}

pub fn pack_data_or_dlc_nca(
    title_id: u64,
    key_generation: u8,
    romfs_files: BTreeMap<String, RomFsInputSource>,
    keys: &SwitchKeySet,
) -> Result<BuiltNca> {
    let romfs = build_romfs_bytes(romfs_files)?;
    let (sec, ivfc) = build_ivfc_section_from_bytes(&romfs);
    let mut fs_hdr = [0u8; 0x200];
    fs_hdr[0..2].copy_from_slice(&2u16.to_le_bytes());
    fs_hdr[2] = 0;
    fs_hdr[3] = 3;
    fs_hdr[4] = 3;
    ivfc.write_into_fs_header(&mut fs_hdr);
    finalize_nca(
        NcaContentType::PublicData,
        CONTENT_PUBLIC_DATA,
        title_id,
        key_generation,
        vec![(fs_hdr, sec)],
        keys,
    )
}

pub fn pack_meta_nca(
    cnmt: &CnmtFile,
    key_generation: u8,
    keys: &SwitchKeySet,
) -> Result<BuiltNca> {
    let cnmt_bytes = cnmt.build();
    let pfs0 = build_pfs0_bytes(&[(cnmt.xml_filename(), cnmt_bytes)]);
    let mut fs_hdr = [0u8; 0x200];
    fs_hdr[0..2].copy_from_slice(&2u16.to_le_bytes());
    fs_hdr[2] = 1; // PFS0
    fs_hdr[3] = 2; // HierarchicalSha256
    fs_hdr[4] = 3; // AesCtr
    let sec = build_hierarchical_sha256_pfs0(&pfs0, 0x1000, &mut fs_hdr);
    finalize_nca(
        NcaContentType::Meta,
        CONTENT_META,
        cnmt.title_id,
        key_generation,
        vec![(fs_hdr, sec)],
        keys,
    )
}

pub fn pack_game_container(
    opts: &PackGameOptions,
    keys: &SwitchKeySet,
    on_progress: Option<&dyn Fn(u64, u64)>,
) -> Result<()> {
    let mut built_ncas = Vec::new();
    let mut stream_ncas: Vec<(String, PathBuf)> = Vec::new();
    let mut records = Vec::new();
    let tmp_dir = std::env::temp_dir().join(format!("STORM_PACK_{}", rand::random::<u32>()));

    let res = (|| -> Result<()> {
    if let Some(cb) = on_progress { cb(1, 5); }
    let has_prog = !opts.romfs_files.is_empty() || !opts.exefs_files.is_empty();
    let total_romfs: u64 = opts.romfs_files.values().map(|s| s.size()).sum();
    if has_prog {
        let mut rmap = BTreeMap::new();
        for (k, v) in &opts.romfs_files {
            match v {
                RomFsInputSource::Bytes(b) => { rmap.insert(k.clone(), RomFsInputSource::Bytes(b.clone())); }
                RomFsInputSource::File(p, s) => { rmap.insert(k.clone(), RomFsInputSource::File(p.clone(), *s)); }
                RomFsInputSource::Storage(st) => { rmap.insert(k.clone(), RomFsInputSource::Storage(st.clone())); }
            }
        }
        if total_romfs > 32 * 1024 * 1024 {
            fs::create_dir_all(&tmp_dir)?;
            let out_nca = tmp_dir.join("program.nca");
            let (nca_id, sha256, size, file_name) = pack_program_nca_streaming(
                opts.title_id,
                opts.key_generation,
                opts.exefs_files.clone(),
                rmap,
                &out_nca,
                keys,
            )?;
            records.push(CnmtContentRecord {
                hash: sha256,
                nca_id,
                size,
                content_type: CONTENT_PROGRAM,
                id_offset: 0,
            });
            stream_ncas.push((file_name, out_nca));
        } else {
            let p = pack_program_nca(opts.title_id, opts.key_generation, opts.exefs_files.clone(), rmap, keys)?;
            records.push(CnmtContentRecord {
                hash: p.sha256,
                nca_id: p.nca_id,
                size: p.size,
                content_type: CONTENT_PROGRAM,
                id_offset: 0,
            });
            built_ncas.push(p);
        }
    }

    if let Some(cb) = on_progress { cb(2, 5); }
    let ctrl = pack_control_nca(
        opts.title_id,
        opts.key_generation,
        opts.nacp_bytes.clone(),
        opts.icon_bytes.clone(),
        keys,
    )?;
    records.push(CnmtContentRecord {
        hash: ctrl.sha256,
        nca_id: ctrl.nca_id,
        size: ctrl.size,
        content_type: CONTENT_CONTROL,
        id_offset: 0,
    });
    built_ncas.push(ctrl);

    if let Some(cb) = on_progress { cb(3, 5); }
    let cnmt = CnmtFile {
        title_id: opts.title_id,
        version: opts.version,
        meta_type: CNMT_TYPE_APPLICATION,
        attributes: 0,
        patch_or_app_title_id: opts.title_id + 0x800,
        required_system_version: opts.rsv_cap.unwrap_or(0),
        contents: records,
        raw_ext_extra: Vec::new(),
        raw_tail: Vec::new(),
        digest: [0u8; 32],
    };
    let meta = pack_meta_nca(&cnmt, opts.key_generation, keys)?;
    built_ncas.push(meta);

    let mut sources: Vec<Pfs0WriteSource> = Vec::with_capacity(stream_ncas.len() + built_ncas.len());
    for (fname, fpath) in stream_ncas {
        sources.push(Pfs0WriteSource::Storage(fname, Arc::new(FileStorage::open(&fpath)?)));
    }
    for n in built_ncas {
        sources.push(Pfs0WriteSource::Bytes(n.file_name, n.bytes));
    }

    if let Some(cb) = on_progress { cb(4, 5); }
    if let Some(p) = opts.output_path.parent() {
        if !p.as_os_str().is_empty() { fs::create_dir_all(p)?; }
    }

    let fmt = opts.output_format.to_ascii_lowercase();
    if fmt == "nsz" || fmt == "xcz" {
        let tmp_base = opts.output_path.with_extension(if fmt == "xcz" { "xci.tmp" } else { "nsp.tmp" });
        let mut f = File::create(&tmp_base)?;
        if fmt == "xcz" {
            write_xci_to_writer(&mut f, &sources, None)?;
        } else {
            write_pfs0_to_writer(&mut f, &sources, None)?;
        }
        drop(f);
        drop(sources);
        let res = compress_container_to_nsz_or_xcz_ext(
            &tmp_base,
            &opts.output_path,
            keys,
            fmt == "xcz",
            opts.compress_level.clamp(1, 22),
            opts.block_compression,
            opts.block_size_mb.max(1),
            opts.threads,
            true,
            None,
        );
        let _ = fs::remove_file(&tmp_base);
        res?;
    } else {
        let tmp_out = opts.output_path.with_extension(format!("{fmt}.part"));
        {
            let mut f = File::create(&tmp_out)?;
            let res = if fmt == "xci" {
                write_xci_to_writer(&mut f, &sources, None)
            } else {
                write_pfs0_to_writer(&mut f, &sources, None)
            };
            if let Err(e) = res {
                let _ = fs::remove_file(&tmp_out);
                return Err(e);
            }
            f.sync_all()?;
        }
        crate::storage::replace_file_atomically(&tmp_out, &opts.output_path)?;
    }
    if let Some(cb) = on_progress { cb(5, 5); }
    Ok(())
    })();
    let _ = fs::remove_dir_all(&tmp_dir);
    res
}

/// Builds a DLC unlocker NSP container (`AddOnContent` 0x82 CNMT + empty PublicData NCA).
pub fn pack_dlc_unlocker_nsp(
    dlc_title_id: u64,
    base_title_id: u64,
    key_generation: u8,
    output_path: &Path,
    keys: &SwitchKeySet,
) -> Result<()> {
    let mut dummy = BTreeMap::new();
    dummy.insert("unlocker.txt".to_string(), RomFsInputSource::Bytes(b"STORM_DLC_UNLOCKER".to_vec()));
    let dlc_nca = pack_data_or_dlc_nca(dlc_title_id, key_generation, dummy, keys)?;
    let cnmt = CnmtFile {
        title_id: dlc_title_id,
        version: 0,
        meta_type: CNMT_TYPE_ADD_ON_CONTENT,
        attributes: 0,
        patch_or_app_title_id: base_title_id,
        required_system_version: 0,
        contents: vec![CnmtContentRecord {
            hash: dlc_nca.sha256,
            nca_id: dlc_nca.nca_id,
            size: dlc_nca.size,
            content_type: CONTENT_PUBLIC_DATA,
            id_offset: 0,
        }],
        raw_ext_extra: Vec::new(),
        raw_tail: Vec::new(),
        digest: [0u8; 32],
    };
    let meta = pack_meta_nca(&cnmt, key_generation, keys)?;
    let sources = vec![
        Pfs0WriteSource::Bytes(dlc_nca.file_name, dlc_nca.bytes),
        Pfs0WriteSource::Bytes(meta.file_name, meta.bytes),
    ];
    if let Some(p) = output_path.parent() {
        fs::create_dir_all(p)?;
    }
    let tmp_out = output_path.with_extension("nsp.part");
    {
        let mut f = File::create(&tmp_out)?;
        if let Err(e) = write_pfs0_to_writer(&mut f, &sources, None) {
            let _ = fs::remove_file(&tmp_out);
            return Err(e);
        }
        f.sync_all()?;
    }
    crate::storage::replace_file_atomically(&tmp_out, output_path)?;
    Ok(())
}

/// Builds an NRO->NSP forwarder using bundled `tools/forwarder/{main, main.npdm}`.
#[allow(clippy::too_many_arguments)]
pub fn pack_nro_forwarder(
    nro_sdmc_path: &str,
    title_id: u64,
    title_en: &str,
    title_ru: Option<&str>,
    publisher: &str,
    icon_bytes: Option<Vec<u8>>,
    key_generation: u8,
    forwarder_dir: &Path,
    output_path: &Path,
    keys: &SwitchKeySet,
) -> Result<()> {
    let main_bin = fs::read(forwarder_dir.join("main"))
        .or_else(|_| fs::read(forwarder_dir.join("cnx29/main")))
        .map_err(|_| anyhow!("Forwarder template 'main' not found in {}", forwarder_dir.display()))?;
    let mut npdm_bin = fs::read(forwarder_dir.join("main.npdm"))
        .or_else(|_| fs::read(forwarder_dir.join("cnx29/main.npdm")))
        .map_err(|_| anyhow!("Forwarder template 'main.npdm' not found in {}", forwarder_dir.display()))?;
    let _ = patch_npdm_title_id(&mut npdm_bin, title_id);

    let mut exefs = BTreeMap::new();
    exefs.insert("main".into(), main_bin);
    exefs.insert("main.npdm".into(), npdm_bin);

    let mut romfs = BTreeMap::new();
    romfs.insert("nextNroPath".into(), RomFsInputSource::Bytes(nro_sdmc_path.as_bytes().to_vec()));
    romfs.insert("nextArgv".into(), RomFsInputSource::Bytes(nro_sdmc_path.as_bytes().to_vec()));

    let nacp = crate::hac::nacp::build_nacp(title_en, title_ru, publisher, "1.0.0", title_id);
    pack_game_container(
        &PackGameOptions {
            title_id,
            version: 0,
            key_generation: key_generation.clamp(1, 32),
            exefs_files: exefs,
            romfs_files: romfs,
            nacp_bytes: nacp,
            icon_bytes,
            output_path: output_path.to_path_buf(),
            output_format: "nsp".into(),
            compress_level: 1,
            rsv_cap: None,
            strip_titlerights: true,
            block_compression: true,
            block_size_mb: 1,
            threads: 0,
        },
        keys,
        None,
    )
}

/// Reads `(title_id, nacp_bytes, icon_jpg_bytes)` from `.nsp`, `.nsz`, `.xci`, or `.xcz`,
/// transparently decompressing small `.ncz` Control NCAs in memory.
pub fn read_control_metadata_from_container(
    path: &Path,
    keys: &SwitchKeySet,
) -> Result<(u64, Option<Vec<u8>>, Option<Vec<u8>>)> {
    let st: Arc<dyn VirtualStorage> = Arc::new(FileStorage::open(path)?);
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let entries: Vec<(String, Arc<dyn VirtualStorage>)> = if ext == "xci" || ext == "xcz" {
        let xci = OpenedXci::open(st)?;
        let sec = xci.secure_hfs0.as_ref().ok_or_else(|| anyhow!("XCI missing secure HFS0"))?;
        sec.entries.iter().map(|e| (e.name.clone(), sec.open_entry(xci.storage.clone(), e))).collect()
    } else {
        let pfs0 = Pfs0Header::parse(st.as_ref())?;
        pfs0.entries.iter().map(|e| (e.name.clone(), pfs0.open_entry(st.clone(), e))).collect()
    };
    let eff_keys = crate::hac::ticket::harvest_tickets_into_keys(&entries, keys);
    let mut tid = 0u64;
    let mut nacp = None;
    let mut icon = None;
    for (name, est) in &entries {
        let low = name.to_ascii_lowercase();
        let nca_st: Option<Arc<dyn VirtualStorage>> = if low.ends_with(".nca") {
            Some(est.clone())
        } else if low.ends_with(".ncz") && est.size() <= 64 * 1024 * 1024 && est.size() >= 0x4000 {
            // Inspect uncompressed 0x4000 NCA header prefix before decompressing into memory
            let prefix_hdr = est
                .read_vec(0, 0x4000)
                .ok()
                .and_then(|p| {
                    let mem = crate::hac::storage::MemoryStorage::new(p);
                    NcaHeader::parse_from_storage(&mem, &eff_keys).ok()
                });
            if let Some(ref ph) = prefix_hdr {
                if ph.content_type == NcaContentType::Control && ph.content_size <= 64 * 1024 * 1024 {
                    let mut dec = Vec::new();
                    crate::hac::ncz::decompress_ncz_to_writer(est.as_ref(), &mut dec, None)
                        .ok()
                        .map(|_| Arc::new(crate::hac::storage::MemoryStorage::new(dec)) as Arc<dyn VirtualStorage>)
                } else {
                    if tid == 0 && ph.content_type == NcaContentType::Program {
                        tid = ph.title_id;
                    }
                    None
                }
            } else {
                None
            }
        } else {
            None
        };
        let Some(ns) = nca_st else { continue; };
        if let Ok(nca) = OpenedNca::open(ns, &eff_keys) {
            if nca.header.content_type == NcaContentType::Control {
                tid = nca.header.title_id;
                if let Ok(rfs) = nca.open_romfs(0, None) {
                    nacp = rfs.read_file_by_path("control.nacp").ok();
                    if let Ok(list) = rfs.list_files() {
                        if let Some(ic) = list.iter().find(|f| f.path.to_ascii_lowercase().ends_with(".dat")) {
                            icon = rfs.open_file(ic).read_vec(0, ic.size as usize).ok();
                        }
                    }
                }
                break;
            } else if tid == 0 && nca.header.content_type == NcaContentType::Program {
                tid = nca.header.title_id;
            }
        }
    }
    Ok((tid, nacp, icon))
}

fn should_keep_romfs_path(path: &str, keep_langs: &[String]) -> bool {
    if keep_langs.is_empty() {
        return true;
    }
    // Only filter explicit localized folders/tags when clearly matching a known foreign language code
    let known = [
        ("ja", &["jpn", "ja-jp", "japanese", "ja_jp"][..]),
        ("en", &["eng", "en-us", "en-gb", "english", "en_us", "en_gb"][..]),
        ("ru", &["rus", "ru-ru", "russian", "ru_ru"][..]),
        ("fr", &["fra", "fre", "fr-fr", "fr-ca", "french", "fr_fr"][..]),
        ("de", &["deu", "ger", "de-de", "german", "de_de"][..]),
        ("es", &["spa", "es-es", "es-419", "spanish", "es_es"][..]),
        ("it", &["ita", "it-it", "italian", "it_it"][..]),
        ("pt", &["por", "pt-br", "pt-pt", "portuguese", "pt_br"][..]),
        ("nl", &["nld", "dut", "nl-nl", "dutch"][..]),
        ("ko", &["kor", "ko-kr", "korean", "ko_kr"][..]),
        ("zh", &["zhs", "zht", "chi", "zh-cn", "zh-tw", "zh-hans", "zh-hant", "chinese"][..]),
    ];
    let keep_prefixes: Vec<String> = keep_langs
        .iter()
        .map(|l| l.trim().to_ascii_lowercase().split(['-', '_']).next().unwrap_or("").to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if keep_prefixes.is_empty() {
        return true;
    }
    for seg in path.split('/').map(|s| s.to_ascii_lowercase()) {
        for (code, aliases) in &known {
            if aliases.iter().any(|a| *a == seg) {
                return keep_prefixes.iter().any(|kp| kp == code);
            }
        }
    }
    true
}

/// Fast in-place replacement of Control NCA (`control.nacp` + `icon_*.dat`) and Meta CNMT inside NSP/NSZ/XCI/XCZ
/// without rebuilding Program NCA!
pub fn patch_container_control_in_place(
    input_path: &Path,
    output_path: &Path,
    new_title_en: Option<&str>,
    new_title_ru: Option<&str>,
    new_publisher: Option<&str>,
    new_icon_jpg: Option<&[u8]>,
    keys: &SwitchKeySet,
) -> Result<()> {
    patch_container_control_in_place_ext(
        input_path,
        output_path,
        new_title_en,
        new_title_ru,
        new_publisher,
        new_icon_jpg,
        None,
        None,
        keys,
    )
}

pub fn patch_container_control_in_place_ext(
    input_path: &Path,
    output_path: &Path,
    new_title_en: Option<&str>,
    new_title_ru: Option<&str>,
    new_publisher: Option<&str>,
    new_icon_jpg: Option<&[u8]>,
    badge_preset: Option<&str>,
    badge_text: Option<&str>,
    keys: &SwitchKeySet,
) -> Result<()> {
    let _path_guard = ActivePatchGuard::acquire(output_path)?;
    let (is_xci, entries): (bool, Vec<(String, Arc<dyn VirtualStorage>)>) = {
        let st: Arc<dyn VirtualStorage> = Arc::new(FileStorage::open(input_path)?);
        let ext = input_path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
        let is_x = ext == "xci" || ext == "xcz";
        let list = if is_x {
            let xci = OpenedXci::open(st)?;
            let sec = xci.secure_hfs0.as_ref().ok_or_else(|| anyhow!("XCI missing secure HFS0"))?;
            sec.entries.iter().map(|e| (e.name.clone(), sec.open_entry(xci.storage.clone(), e))).collect()
        } else {
            let pfs0 = Pfs0Header::parse(st.as_ref())?;
            pfs0.entries.iter().map(|e| (e.name.clone(), pfs0.open_entry(st.clone(), e))).collect()
        };
        (is_x, list)
    };

    let harvested_keys = crate::hac::ticket::harvest_tickets_into_keys(&entries, keys);
    let keys = &harvested_keys;

    // Locate ALL Control NCAs & Meta NCAs (handles raw .nca and compressed .ncz entries)
    let mut ctrl_replacements: std::collections::HashMap<usize, BuiltNca> = std::collections::HashMap::new();
    let mut ctrl_by_old_id: std::collections::HashMap<[u8; 16], BuiltNca> = std::collections::HashMap::new();
    let mut meta_indices: Vec<usize> = Vec::new();
    let mut any_ctrl = false;

    for (i, (name, est)) in entries.iter().enumerate() {
        let low = name.to_ascii_lowercase();
        let nca_storage: Option<Arc<dyn VirtualStorage>> = if low.ends_with(".nca") {
            Some(est.clone())
        } else if low.ends_with(".ncz") && est.size() >= 0x4000 && est.size() <= 64 * 1024 * 1024 {
            let prefix_hdr = crate::hac::ncz::inspect_ncz_nca_header(est.as_ref(), keys);
            match prefix_hdr {
                Some(ref ph)
                    if matches!(ph.content_type, NcaContentType::Control | NcaContentType::Meta)
                        && ph.content_size <= 64 * 1024 * 1024 =>
                {
                    let mut dec = Vec::new();
                    if crate::hac::ncz::decompress_ncz_to_writer_capped(est.as_ref(), &mut dec, 64 * 1024 * 1024, None).is_ok() {
                        Some(Arc::new(crate::hac::storage::MemoryStorage::new(dec)))
                    } else {
                        None
                    }
                }
                _ => None,
            }
        } else {
            None
        };
        let Some(ns) = nca_storage else { continue; };
        if let Ok(nca) = OpenedNca::open(ns, keys) {
            if nca.header.content_type == NcaContentType::Control {
                any_ctrl = true;
                let title_id = nca.header.title_id;
                let key_gen = nca.header.key_generation().max(1);
                let mut patched_nacp = None;
                let mut extra_ctrl_files: BTreeMap<String, Vec<u8>> = BTreeMap::new();
                if let Ok(romfs) = nca.open_romfs(0, None) {
                    if let Ok(mut raw_nacp) = romfs.read_file_by_path("control.nacp") {
                        patch_nacp_in_place(&mut raw_nacp, new_title_en, new_title_ru, new_publisher, None, None)?;
                        patched_nacp = Some(raw_nacp);
                    }
                    if let Ok(list) = romfs.list_files() {
                        for f in list {
                            let f_norm = f.path.trim_start_matches('/').replace('\\', "/");
                            if f_norm.eq_ignore_ascii_case("control.nacp") {
                                continue;
                            }
                            if let Ok(b) = romfs.open_file(&f).read_vec(0, f.size as usize) {
                                extra_ctrl_files.insert(f_norm, b);
                            }
                        }
                    }
                }
                if let Some(nacp) = patched_nacp {
                    let bp_opt = badge_preset.filter(|s| !s.is_empty());
                    let bt = badge_text.unwrap_or("");
                    let override_icon = if let Some(custom_ic) = new_icon_jpg {
                        let mut ic = custom_ic.to_vec();
                        if let Some(bp) = bp_opt {
                            if let Ok(badged) = crate::services::graphics_patch::overlay_badges_on_image_ext(&ic, bp, bt, "br", true) {
                                ic = badged;
                            }
                        }
                        Some(ic)
                    } else {
                        // Preserve every localized icon_*.dat individually, overlaying badges onto each if requested
                        if let Some(bp) = bp_opt {
                            for (k, v) in extra_ctrl_files.iter_mut() {
                                let kl = k.to_ascii_lowercase();
                                if kl.starts_with("icon_") && kl.ends_with(".dat") {
                                    if let Ok(badged) = crate::services::graphics_patch::overlay_badges_on_image_ext(v, bp, bt, "br", true) {
                                        *v = badged;
                                    }
                                }
                            }
                        }
                        None
                    };
                    let new_ctrl = pack_control_nca_with_extras(title_id, key_gen, nacp, override_icon, extra_ctrl_files, keys)?;
                    // Derive old NCA ID from filename hex prefix (first 32 hex chars)
                    let stem = name.split('.').next().unwrap_or("");
                    if stem.len() >= 32 {
                        let mut old_id = [0u8; 16];
                        let mut ok_hex = true;
                        for bi in 0..16 {
                            if let Ok(bv) = u8::from_str_radix(&stem[bi * 2..bi * 2 + 2], 16) {
                                old_id[bi] = bv;
                            } else {
                                ok_hex = false;
                                break;
                            }
                        }
                        if ok_hex {
                            ctrl_by_old_id.insert(old_id, new_ctrl.clone());
                        }
                    }
                    ctrl_replacements.insert(i, new_ctrl);
                }
            } else if nca.header.content_type == NcaContentType::Meta {
                meta_indices.push(i);
            }
        }
    }

    if !any_ctrl || ctrl_replacements.is_empty() {
        return Err(anyhow!("No patchable Control NCA (control.nacp) found in container"));
    }

    // Rebuild EVERY Meta CNMT NCA whose CONTENT_CONTROL record references a patched Control NCA
    let mut meta_replacements: std::collections::HashMap<usize, BuiltNca> = std::collections::HashMap::new();
    let fallback_ctrl = ctrl_replacements.values().next().cloned();
    for mi in meta_indices {
        let m_low = entries[mi].0.to_ascii_lowercase();
        let m_st: Option<Arc<dyn VirtualStorage>> = if m_low.ends_with(".ncz") {
            match crate::hac::ncz::inspect_ncz_nca_header(entries[mi].1.as_ref(), keys) {
                Some(ref ph) if ph.content_type == NcaContentType::Meta && ph.content_size <= 16 * 1024 * 1024 => {
                    let mut dec = Vec::new();
                    crate::hac::ncz::decompress_ncz_to_writer_capped(entries[mi].1.as_ref(), &mut dec, 16 * 1024 * 1024, None)
                        .ok()
                        .map(|_| Arc::new(crate::hac::storage::MemoryStorage::new(dec)) as Arc<dyn VirtualStorage>)
                }
                _ => None,
            }
        } else {
            Some(entries[mi].1.clone())
        };
        if let Some(ms) = m_st {
            if let Ok(m_nca) = OpenedNca::open(ms, keys) {
                let m_kg = m_nca.header.key_generation().max(1);
                if let Ok(mut cnmt) = m_nca.read_cnmt() {
                    let mut updated = false;
                    for rec in &mut cnmt.contents {
                        if rec.content_type == CONTENT_CONTROL {
                            let matched = ctrl_by_old_id
                                .get(&rec.nca_id)
                                .cloned()
                                .or_else(|| {
                                    if ctrl_replacements.len() == 1 {
                                        fallback_ctrl.clone()
                                    } else {
                                        None
                                    }
                                });
                            if let Some(nc) = matched {
                                rec.hash = nc.sha256;
                                rec.nca_id = nc.nca_id;
                                rec.size = nc.size;
                                updated = true;
                            }
                        }
                    }
                    if updated {
                        if let Ok(rebuilt_meta) = pack_meta_nca(&cnmt, m_kg, keys) {
                            meta_replacements.insert(mi, rebuilt_meta);
                        }
                    }
                }
            }
        }
    }

    let out_ext = output_path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let out_is_xci = if out_ext.is_empty() { is_xci } else { out_ext == "xci" || out_ext == "xcz" };

    let same = crate::storage::same_disk_path(input_path, output_path);
    if same && !is_xci && !out_is_xci {
        // Drop all read handles before attempting direct in-place PFS0 slot overwrite
        drop(entries);
        if try_patch_pfs0_slots_in_place(output_path, &ctrl_replacements, &meta_replacements)? {
            return Ok(());
        }
        // Re-open entries cleanly for streaming temp-file fallback
        let st: Arc<dyn VirtualStorage> = Arc::new(FileStorage::open(input_path)?);
        let pfs0 = Pfs0Header::parse(st.as_ref())?;
        let reopened: Vec<(String, Arc<dyn VirtualStorage>)> = pfs0
            .entries
            .iter()
            .map(|e| (e.name.clone(), pfs0.open_entry(st.clone(), e)))
            .collect();
        return write_patched_container_via_fallback(
            input_path,
            output_path,
            out_is_xci,
            true,
            reopened,
            &ctrl_replacements,
            &meta_replacements,
        );
    }

    write_patched_container_via_fallback(
        input_path,
        output_path,
        out_is_xci,
        same,
        entries,
        &ctrl_replacements,
        &meta_replacements,
    )
}

static ACTIVE_PATCH_PATHS: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();

struct ActivePatchGuard(String);

impl ActivePatchGuard {
    fn acquire(path: &Path) -> Result<Self> {
        let norm = fs::canonicalize(path)
            .unwrap_or_else(|_| path.to_path_buf())
            .to_string_lossy()
            .to_ascii_lowercase();
        let set = ACTIVE_PATCH_PATHS.get_or_init(|| Mutex::new(HashSet::new()));
        let mut g = set.lock().unwrap_or_else(|e| e.into_inner());
        if !g.insert(norm.clone()) {
            return Err(anyhow!("File is already being patched: {}", path.display()));
        }
        Ok(Self(norm))
    }
}

impl Drop for ActivePatchGuard {
    fn drop(&mut self) {
        if let Some(set) = ACTIVE_PATCH_PATHS.get() {
            set.lock().unwrap_or_else(|e| e.into_inner()).remove(&self.0);
        }
    }
}

struct TempFileGuard(Option<PathBuf>);

impl TempFileGuard {
    fn new(path: PathBuf) -> Self {
        Self(Some(path))
    }
    fn disarm(&mut self) {
        self.0 = None;
    }
}

impl Drop for TempFileGuard {
    fn drop(&mut self) {
        if let Some(p) = self.0.take() {
            let _ = fs::remove_file(p);
        }
    }
}

fn try_patch_pfs0_slots_in_place(
    path: &Path,
    ctrl_replacements: &std::collections::HashMap<usize, BuiltNca>,
    meta_replacements: &std::collections::HashMap<usize, BuiltNca>,
) -> Result<bool> {
    if ctrl_replacements.is_empty() && meta_replacements.is_empty() {
        return Ok(false);
    }
    let (file_len, hdr_bytes, data_offset, entries, str_off, str_tbl_sz) = {
        let st = FileStorage::open(path)?;
        let flen = st.size();
        if flen < 0x10 {
            return Ok(false);
        }
        let h0 = st.read_vec(0, 0x10)?;
        if &h0[0..4] != b"PFS0" {
            return Ok(false);
        }
        let count = u32::from_le_bytes([h0[4], h0[5], h0[6], h0[7]]) as usize;
        let stsz = u32::from_le_bytes([h0[8], h0[9], h0[10], h0[11]]) as usize;
        let soff = 0x10u64 + (count as u64) * 0x18;
        let doff = soff + stsz as u64;
        if count > 65536 || doff > flen {
            return Ok(false);
        }
        let raw_hdr = st.read_vec(0, doff as usize)?;
        let pfs0 = Pfs0Header::parse(&st)?;
        (flen, raw_hdr, doff, pfs0.entries, soff, stsz)
    };

    // Build sorted list of (orig_idx, offset) to compute exact slot capacity for each entry
    let mut by_off: Vec<(usize, u64)> = entries.iter().enumerate().map(|(i, e)| (i, e.offset)).collect();
    by_off.sort_by_key(|&(_, off)| off);
    let mut slot_caps = vec![0u64; entries.len()];
    for pos in 0..by_off.len() {
        let (idx, off) = by_off[pos];
        let next_off = if pos + 1 < by_off.len() {
            by_off[pos + 1].1
        } else {
            file_len.saturating_sub(data_offset)
        };
        if next_off < off {
            return Ok(false);
        }
        slot_caps[idx] = next_off - off;
    }

    let mut patches: Vec<(usize, &BuiltNca, usize)> = Vec::new();
    for (&idx, nca) in ctrl_replacements.iter().chain(meta_replacements.iter()) {
        if idx >= entries.len() {
            return Ok(false);
        }
        let orig = &entries[idx];
        if (nca.bytes.len() as u64) > slot_caps[idx] {
            return Ok(false);
        }
        if nca.file_name.len() != orig.name.len() {
            return Ok(false);
        }
        let epos = 0x10 + idx * 0x18;
        let name_off = u32::from_le_bytes([
            hdr_bytes[epos + 16],
            hdr_bytes[epos + 17],
            hdr_bytes[epos + 18],
            hdr_bytes[epos + 19],
        ]) as usize;
        if name_off.saturating_add(orig.name.len()) > str_tbl_sz {
            return Ok(false);
        }
        patches.push((idx, nca, name_off));
    }

    // Open read-write with short retry for transient Windows sharing locks (e.g. antivirus/scanner)
    let mut last_err = None;
    let mut file_opt = None;
    for attempt in 0..6 {
        match OpenOptions::new().read(true).write(true).open(path) {
            Ok(f) => {
                file_opt = Some(f);
                break;
            }
            Err(e) => {
                let code = e.raw_os_error();
                last_err = Some(e);
                if matches!(code, Some(32) | Some(33) | Some(5)) && attempt < 5 {
                    std::thread::sleep(Duration::from_millis(150));
                    continue;
                }
                break;
            }
        }
    }
    let mut f = match file_opt {
        Some(f) => f,
        None => {
            if let Some(e) = last_err {
                return Err(anyhow!("Failed to open {} for in-place write: {e}", path.display()));
            }
            return Ok(false);
        }
    };

    for (idx, nca, name_off) in patches {
        let orig = &entries[idx];
        let abs_data_off = data_offset + orig.offset;
        f.seek(SeekFrom::Start(abs_data_off))?;
        f.write_all(&nca.bytes)?;
        let written = nca.bytes.len() as u64;
        if written < orig.size {
            let mut rem = orig.size - written;
            let zeros = vec![0u8; (rem as usize).min(65536)];
            while rem > 0 {
                let chunk = (rem as usize).min(zeros.len());
                f.write_all(&zeros[..chunk])?;
                rem -= chunk as u64;
            }
        }
        // Update PFS0 entry size (offset 8 within 0x18-byte entry)
        f.seek(SeekFrom::Start(0x10 + (idx as u64) * 0x18 + 8))?;
        f.write_all(&written.to_le_bytes())?;
        // Overwrite exact-length filename inside PFS0 string table
        f.seek(SeekFrom::Start(str_off + name_off as u64))?;
        f.write_all(nca.file_name.as_bytes())?;
    }
    f.flush()?;
    f.sync_data()?;
    Ok(true)
}

fn write_patched_container_via_fallback(
    input_path: &Path,
    output_path: &Path,
    out_is_xci: bool,
    same: bool,
    entries: Vec<(String, Arc<dyn VirtualStorage>)>,
    ctrl_replacements: &std::collections::HashMap<usize, BuiltNca>,
    meta_replacements: &std::collections::HashMap<usize, BuiltNca>,
) -> Result<()> {
    let mut out_sources = Vec::with_capacity(entries.len());
    for (i, (name, est)) in entries.into_iter().enumerate() {
        if let Some(nc) = ctrl_replacements.get(&i) {
            out_sources.push(Pfs0WriteSource::Bytes(nc.file_name.clone(), nc.bytes.clone()));
        } else if let Some(nm) = meta_replacements.get(&i) {
            out_sources.push(Pfs0WriteSource::Bytes(nm.file_name.clone(), nm.bytes.clone()));
        } else {
            out_sources.push(Pfs0WriteSource::Storage(name, est));
        }
    }

    let write_path = if same {
        let parent = output_path.parent().unwrap_or_else(|| Path::new("."));
        parent.join(format!(".storm_patch_{}.tmp", rand::random::<u32>()))
    } else {
        output_path.to_path_buf()
    };
    if let Some(p) = write_path.parent() {
        if !p.as_os_str().is_empty() {
            fs::create_dir_all(p)?;
        }
    }
    let mut tmp_guard = same.then(|| TempFileGuard::new(write_path.clone()));
    let mut out_w = BufWriter::with_capacity(16 * 1024 * 1024, File::create(&write_path)?);
    if out_is_xci {
        write_xci_to_writer(&mut out_w, &out_sources, None)?;
    } else {
        write_pfs0_to_writer(&mut out_w, &out_sources, None)?;
    }
    out_w.flush()?;
    drop(out_w);
    drop(out_sources);
    if same {
        let mut last_err = None;
        for attempt in 0..8 {
            match crate::storage::replace_file_atomically(&write_path, output_path) {
                Ok(()) => {
                    if let Some(ref mut g) = tmp_guard {
                        g.disarm();
                    }
                    return Ok(());
                }
                Err(e) => {
                    last_err = Some(e);
                    if attempt < 7 {
                        std::thread::sleep(Duration::from_millis(200));
                        continue;
                    }
                }
            }
        }
        return Err(last_err.unwrap_or_else(|| anyhow!("Failed to replace {}", input_path.display())));
    }
    Ok(())
}

/// Streaming Program NCA builder for large games (>32 MiB RomFS) writing directly to a temp file
/// so multi-GB Switch titles never exhaust RAM.
pub fn pack_program_nca_streaming(
    title_id: u64,
    key_generation: u8,
    exefs_files: BTreeMap<String, Vec<u8>>,
    romfs_files: BTreeMap<String, RomFsInputSource>,
    out_nca_path: &Path,
    keys: &SwitchKeySet,
) -> Result<( [u8; 16], [u8; 32], u64, String )> {
    use std::io::{Read, Write};
    let total_romfs: u64 = romfs_files.values().map(|s| s.size()).sum();
    if total_romfs <= 32 * 1024 * 1024 {
        let built = pack_program_nca(title_id, key_generation, exefs_files, romfs_files, keys)?;
        fs::write(out_nca_path, &built.bytes)?;
        return Ok((built.nca_id, built.sha256, built.size, built.file_name));
    }

    let hk = keys.header_key.as_ref().ok_or_else(|| anyhow!("Missing header_key in prod.keys"))?;
    let kg = key_generation.max(1);
    let content_key: [u8; 16] = rand::random();
    let kaek = keys.key_area_key(0, kg).ok_or_else(|| {
        anyhow!(
            "Missing key_area_key_application_{:02x} in prod.keys for key_generation {}",
            kg.saturating_sub(1),
            kg
        )
    })?;
    let mut enc_key = content_key;
    aes_ecb_encrypt_block(&kaek, &mut enc_key);

    let tmp_dir = std::env::temp_dir().join(format!("STORM_TMP_HP_{}", rand::random::<u32>()));
    fs::create_dir_all(&tmp_dir)?;
    let res = (|| -> Result<([u8; 16], [u8; 32], u64, String)> {
        let mut hdr = [0u8; NCA_HEADER_SIZE];
        hdr[0x200..0x204].copy_from_slice(b"NCA3");
        hdr[0x205] = NcaContentType::Program as u8;
        if kg <= 2 { hdr[0x206] = kg; hdr[0x220] = 0; } else { hdr[0x206] = 2; hdr[0x220] = kg; }
        hdr[0x210..0x218].copy_from_slice(&title_id.to_le_bytes());
        for s in 0..4 { hdr[0x300 + s * 16..0x310 + s * 16].copy_from_slice(&enc_key); }

        let mut cur_sector = (NCA_HEADER_SIZE / 0x200) as u32;
        let mut sec_idx = 0usize;
        let mut exefs_sec: Option<Vec<u8>> = None;

        if !exefs_files.is_empty() {
            let items: Vec<(String, Vec<u8>)> = exefs_files.into_iter().map(|(k, mut v)| {
                if k.eq_ignore_ascii_case("main.npdm") { let _ = patch_npdm_title_id(&mut v, title_id); }
                (k, v)
            }).collect();
            let pfs0 = build_pfs0_bytes(&items);
            let mut fs_hdr = [0u8; 0x200];
            fs_hdr[0..2].copy_from_slice(&2u16.to_le_bytes());
            fs_hdr[2] = 1; fs_hdr[3] = 2; fs_hdr[4] = 3;
            let mut sec = build_hierarchical_sha256_pfs0(&pfs0, 0x10000, &mut fs_hdr);
            let padded_len = align_up(sec.len() as u64, 0x200) as usize;
            sec.resize(padded_len, 0);
            let abs_start = (cur_sector as u64) * 0x200;
            let mut upper = [0u8; 8]; upper.copy_from_slice(&fs_hdr[0x140..0x148]);
            apply_aes_ctr_at(&content_key, &build_section_ctr_iv(&upper, 0), abs_start, &mut sec);
            exefs_sec = Some(sec);
            let end_sector = cur_sector + (padded_len / 0x200) as u32;
            hdr[0x240 + sec_idx * 16..0x244 + sec_idx * 16].copy_from_slice(&cur_sector.to_le_bytes());
            hdr[0x244 + sec_idx * 16..0x248 + sec_idx * 16].copy_from_slice(&end_sector.to_le_bytes());
            hdr[0x248 + sec_idx * 16..0x24C + sec_idx * 16].copy_from_slice(&1u32.to_le_bytes());
            hdr[0x400 + sec_idx * 0x200..0x600 + sec_idx * 0x200].copy_from_slice(&fs_hdr);
            let fh_sha: [u8; 32] = Sha256::digest(&fs_hdr).into();
            hdr[0x280 + sec_idx * 0x20..0x2A0 + sec_idx * 0x20].copy_from_slice(&fh_sha);
            cur_sector = end_sector;
            sec_idx += 1;
        }

        // Stream RomFS to temp file, build IVFC temp file, then finalize NCA header before single-pass write+SHA-256
        let raw_romfs_p = tmp_dir.join("romfs.bin");
        let mut rf_w = File::create(&raw_romfs_p)?;
        let rfs_len = crate::hac::romfs::write_romfs_streaming(&mut rf_w, romfs_files)?;
        rf_w.flush()?;
        drop(rf_w);

        let sec_start_abs = (cur_sector as u64) * 0x200;
        let ivfc_tmp_p = tmp_dir.join("ivfc.bin");
        let mut rf_r = File::open(&raw_romfs_p)?;
        let mut ivfc_w = File::create(&ivfc_tmp_p)?;
        let ivfc = crate::hac::ivfc::build_ivfc_section_streaming(&mut rf_r, rfs_len, &mut ivfc_w)?;
        ivfc_w.flush()?;
        drop(rf_r);
        drop(ivfc_w);
        let _ = fs::remove_file(&raw_romfs_p);

        let ivfc_len = fs::metadata(&ivfc_tmp_p)?.len();
        let ivfc_padded = align_up(ivfc_len, 0x200);
        let end_sector = cur_sector + (ivfc_padded / 0x200) as u32;

        let mut fs_hdr = [0u8; 0x200];
        fs_hdr[0..2].copy_from_slice(&2u16.to_le_bytes());
        fs_hdr[2] = 0; fs_hdr[3] = 3; fs_hdr[4] = 3;
        ivfc.write_into_fs_header(&mut fs_hdr);
        let mut upper = [0u8; 8]; upper.copy_from_slice(&fs_hdr[0x140..0x148]);
        let base_iv = build_section_ctr_iv(&upper, 0);

        hdr[0x240 + sec_idx * 16..0x244 + sec_idx * 16].copy_from_slice(&cur_sector.to_le_bytes());
        hdr[0x244 + sec_idx * 16..0x248 + sec_idx * 16].copy_from_slice(&end_sector.to_le_bytes());
        hdr[0x248 + sec_idx * 16..0x24C + sec_idx * 16].copy_from_slice(&1u32.to_le_bytes());
        hdr[0x400 + sec_idx * 0x200..0x600 + sec_idx * 0x200].copy_from_slice(&fs_hdr);
        let fh_sha: [u8; 32] = Sha256::digest(&fs_hdr).into();
        hdr[0x280 + sec_idx * 0x20..0x2A0 + sec_idx * 0x20].copy_from_slice(&fh_sha);

        let total_size = (end_sector as u64) * 0x200;
        hdr[0x208..0x210].copy_from_slice(&total_size.to_le_bytes());
        let enc_hdr = NcaHeader::encrypt_raw(&hdr, hk)?;

        // Single-pass write + inline SHA-256 (zero seek-back, zero second multi-GB disk read)
        struct HashWriter<W: Write> { inner: W, hasher: Sha256 }
        impl<W: Write> Write for HashWriter<W> {
            fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
                let n = self.inner.write(buf)?;
                self.hasher.update(&buf[..n]);
                Ok(n)
            }
            fn flush(&mut self) -> std::io::Result<()> { self.inner.flush() }
        }
        let mut out_w = HashWriter {
            inner: std::io::BufWriter::with_capacity(4 * 1024 * 1024, File::create(out_nca_path)?),
            hasher: Sha256::new(),
        };
        out_w.write_all(&enc_hdr)?;
        if let Some(sec) = exefs_sec {
            out_w.write_all(&sec)?;
        }
        let mut ivfc_r = File::open(&ivfc_tmp_p)?;
        let mut chunk = vec![0u8; 4 * 1024 * 1024];
        let mut rel = 0u64;
        loop {
            let n = ivfc_r.read(&mut chunk)?;
            if n == 0 { break; }
            apply_aes_ctr_at(&content_key, &base_iv, sec_start_abs + rel, &mut chunk[..n]);
            out_w.write_all(&chunk[..n])?;
            rel += n as u64;
        }
        let pad = ivfc_padded.saturating_sub(rel);
        if pad > 0 { out_w.write_all(&vec![0u8; pad as usize])?; }
        out_w.flush()?;
        drop(out_w.inner);
        let sha256: [u8; 32] = out_w.hasher.finalize().into();
        let mut nca_id = [0u8; 16];
        nca_id.copy_from_slice(&sha256[..16]);
        let fname = format!("{}.nca", hex_encode(&nca_id));
        Ok((nca_id, sha256, total_size, fname))
    })();
    let _ = fs::remove_dir_all(&tmp_dir);
    res
}

fn open_container_entries_for_hp(
    path: &Path,
) -> Result<Vec<(String, Arc<dyn VirtualStorage>)>> {
    let st: Arc<dyn VirtualStorage> = Arc::new(FileStorage::open(path)?);
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    if ext == "xci" || ext == "xcz" {
        let xci = OpenedXci::open(st)?;
        let sec = xci.secure_hfs0.as_ref().ok_or_else(|| anyhow!("XCI missing secure HFS0"))?;
        Ok(sec.entries.iter().map(|e| (e.name.clone(), sec.open_entry(xci.storage.clone(), e))).collect())
    } else {
        let pfs0 = Pfs0Header::parse(st.as_ref())?;
        Ok(pfs0.entries.iter().map(|e| (e.name.clone(), pfs0.open_entry(st.clone(), e))).collect())
    }
}

fn materialize_nca_if_ncz(name: &str, est: Arc<dyn VirtualStorage>, tmp_dir: &Path) -> Option<Arc<dyn VirtualStorage>> {
    let low = name.to_ascii_lowercase();
    if low.ends_with(".nca") {
        return Some(est);
    }
    if low.ends_with(".ncz") {
        let dst = tmp_dir.join(format!("dec_{}_{}.nca", rand::random::<u32>(), name.replace(".ncz", "")));
        let mut f = File::create(&dst).ok()?;
        if crate::hac::ncz::decompress_ncz_to_writer(est.as_ref(), &mut f, None).is_ok() {
            drop(f);
            return FileStorage::open(&dst).ok().map(|fs| Arc::new(fs) as Arc<dyn VirtualStorage>);
        }
        let _ = fs::remove_file(&dst);
    }
    None
}

#[derive(Debug, Clone, Default)]
pub struct HardPatchOptions<'a> {
    pub optimize_mods: bool,
    pub auto_inject_60fps: bool,
    pub keep_languages: &'a [String],
    pub strip_titlerights: bool,
    pub rsv_cap: Option<u32>,
    pub compress_level: i32,
    pub block_compression: bool,
    pub block_size_mb: u32,
    pub threads: u32,
    pub patch_search_dirs: &'a [PathBuf],
}

/// HardPatch pipeline supporting NSP/NSZ/XCI/XCZ inputs, multiple updates, RomFS/ExeFS mod dirs,
/// IPS/BPS/.pchtxt + auto 60FPS patches, language filtering, optional oxipng/Rust optimization,
/// and constant-RAM streaming Program NCA packing (`pack_program_nca_streaming`).
pub fn hard_patch_game(
    base_path: &Path,
    update_path: Option<&Path>,
    mod_dirs: &[PathBuf],
    output_path: &Path,
    output_format: &str,
    optimize_mods: bool,
    keys: &SwitchKeySet,
    on_progress: Option<&dyn Fn(u64, u64)>,
) -> Result<()> {
    let upds: Vec<PathBuf> = update_path.map(|p| vec![p.to_path_buf()]).unwrap_or_default();
    hard_patch_game_ext(
        base_path,
        &upds,
        mod_dirs,
        output_path,
        output_format,
        &HardPatchOptions {
            optimize_mods,
            strip_titlerights: true,
            compress_level: 15,
            block_compression: true,
            ..Default::default()
        },
        keys,
        on_progress,
    )
}

fn sha256_virtual_storage(st: &dyn VirtualStorage) -> Result<[u8; 32]> {
    let mut h = Sha256::new();
    let total = st.size();
    let mut off = 0u64;
    let mut buf = vec![0u8; 1024 * 1024];
    while off < total {
        let want = buf.len().min((total - off) as usize);
        let n = st.read_at(off, &mut buf[..want])?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
        off += n as u64;
    }
    Ok(h.finalize().into())
}

pub fn hard_patch_game_ext(
    base_path: &Path,
    update_paths: &[PathBuf],
    mod_dirs: &[PathBuf],
    output_path: &Path,
    output_format: &str,
    opts: &HardPatchOptions<'_>,
    keys: &SwitchKeySet,
    on_progress: Option<&dyn Fn(u64, u64)>,
) -> Result<()> {
    let hp_tmp = std::env::temp_dir().join(format!("STORM_TMP_HPG_{}", rand::random::<u32>()));
    fs::create_dir_all(&hp_tmp)?;
    let res = (|| -> Result<()> {
        let base_entries = open_container_entries_for_hp(base_path)?;
        let eff_keys = crate::hac::ticket::harvest_tickets_into_keys(&base_entries, keys);

        let mut base_prog: Option<OpenedNca> = None;
        let mut ctrl_nacp = None;
        let mut ctrl_extra_files: BTreeMap<String, Vec<u8>> = BTreeMap::new();
        let mut title_id = 0u64;
        let mut key_gen = 1u8;
        let mut merged_version = 0u32;

        // Track preserved Manual NCAs (keyed by CNMT content_type: HTML_DOC=4 or LEGAL_INFO=5)
        // and preserved DLC NCAs (PublicData/Data + AddOnContent Meta CNMT NCAs)
        let mut manual_type_by_id: std::collections::HashMap<[u8; 16], u8> = std::collections::HashMap::new();
        let mut preserved_manuals: BTreeMap<u8, (String, Arc<dyn VirtualStorage>, [u8; 16], [u8; 32], u64)> = BTreeMap::new();
        let mut preserved_dlc_sources: Vec<(String, Arc<dyn VirtualStorage>)> = Vec::new();
        let mut preserved_dlc_meta: Vec<BuiltNca> = Vec::new();
        let mut seen_dlc_names: std::collections::HashSet<String> = std::collections::HashSet::new();

        let record_cnmt_hints = |cnmt: &CnmtFile,
                                 merged_ver: &mut u32,
                                 manual_map: &mut std::collections::HashMap<[u8; 16], u8>| {
            if cnmt.meta_type == CNMT_TYPE_APPLICATION || cnmt.meta_type == CNMT_TYPE_PATCH {
                *merged_ver = (*merged_ver).max(cnmt.version);
            }
            for rec in &cnmt.contents {
                if rec.content_type == CONTENT_HTML_DOC || rec.content_type == CONTENT_LEGAL_INFO {
                    manual_map.insert(rec.nca_id, rec.content_type);
                }
            }
        };

        let parse_stem_nca_id = |fname: &str| -> Option<[u8; 16]> {
            let stem = fname.split('.').next().unwrap_or("");
            if stem.len() < 32 {
                return None;
            }
            let mut id = [0u8; 16];
            for bi in 0..16 {
                id[bi] = u8::from_str_radix(&stem[bi * 2..bi * 2 + 2], 16).ok()?;
            }
            Some(id)
        };

        // First scan Base Meta CNMTs so we know Manual content types & base version
        let mut base_materialized: Vec<(String, Arc<dyn VirtualStorage>)> = Vec::new();
        for (name, est) in &base_entries {
            if let Some(ns) = materialize_nca_if_ncz(name, est.clone(), &hp_tmp) {
                if let Ok(nca) = OpenedNca::open(ns.clone(), &eff_keys) {
                    if nca.header.content_type == NcaContentType::Meta {
                        if let Ok(mut cnmt) = nca.read_cnmt() {
                            record_cnmt_hints(&cnmt, &mut merged_version, &mut manual_type_by_id);
                            if cnmt.meta_type == CNMT_TYPE_ADD_ON_CONTENT {
                                if let Some(cap) = opts.rsv_cap {
                                    cnmt.cap_rsv(cap);
                                }
                                if let Ok(rebuilt) = pack_meta_nca(&cnmt, nca.header.key_generation().max(1), &eff_keys) {
                                    if seen_dlc_names.insert(rebuilt.file_name.to_ascii_lowercase()) {
                                        preserved_dlc_meta.push(rebuilt);
                                    }
                                }
                            }
                        }
                    }
                }
                let norm_name = if name.to_ascii_lowercase().ends_with(".ncz") {
                    format!("{}.nca", &name[..name.len() - 4])
                } else {
                    name.clone()
                };
                base_materialized.push((norm_name, ns));
            }
        }

        for (name, ns) in &base_materialized {
            if let Ok(nca) = OpenedNca::open(ns.clone(), &eff_keys) {
                match nca.header.content_type {
                    NcaContentType::Program if base_prog.is_none() => {
                        title_id = nca.header.title_id;
                        key_gen = nca.header.key_generation().max(1);
                        base_prog = Some(nca);
                    }
                    NcaContentType::Control if ctrl_nacp.is_none() => {
                        if let Ok(rfs) = nca.open_romfs(0, None) {
                            ctrl_nacp = rfs.read_file_by_path("control.nacp").ok();
                            if let Ok(list) = rfs.list_files() {
                                for f in list {
                                    if f.path.eq_ignore_ascii_case("control.nacp") {
                                        continue;
                                    }
                                    if let Ok(b) = rfs.open_file(&f).read_vec(0, f.size as usize) {
                                        ctrl_extra_files.insert(f.path, b);
                                    }
                                }
                            }
                        }
                    }
                    NcaContentType::Manual => {
                        let sha = sha256_virtual_storage(ns.as_ref())?;
                        let mut nid = [0u8; 16];
                        nid.copy_from_slice(&sha[..16]);
                        let hint_id = parse_stem_nca_id(name).unwrap_or(nid);
                        let ctype = manual_type_by_id
                            .get(&hint_id)
                            .or_else(|| manual_type_by_id.get(&nid))
                            .copied()
                            .unwrap_or(CONTENT_HTML_DOC);
                        preserved_manuals.insert(ctype, (name.clone(), ns.clone(), nid, sha, ns.size()));
                    }
                    NcaContentType::PublicData | NcaContentType::Data => {
                        if seen_dlc_names.insert(name.to_ascii_lowercase()) {
                            preserved_dlc_sources.push((name.clone(), ns.clone()));
                        }
                    }
                    _ => {}
                }
            }
        }

        let mut active_prog = base_prog.as_ref().ok_or_else(|| anyhow!("Base Program NCA not found"))?;
        let mut upd_holder: Option<OpenedNca> = None;
        for up in update_paths {
            let up_entries = open_container_entries_for_hp(up)?;
            let up_keys = crate::hac::ticket::harvest_tickets_into_keys(&up_entries, &eff_keys);
            let mut up_materialized: Vec<(String, Arc<dyn VirtualStorage>)> = Vec::new();
            for (name, est) in &up_entries {
                if let Some(ns) = materialize_nca_if_ncz(name, est.clone(), &hp_tmp) {
                    if let Ok(nca) = OpenedNca::open(ns.clone(), &up_keys) {
                        if nca.header.content_type == NcaContentType::Meta {
                            if let Ok(mut cnmt) = nca.read_cnmt() {
                                record_cnmt_hints(&cnmt, &mut merged_version, &mut manual_type_by_id);
                                if cnmt.meta_type == CNMT_TYPE_ADD_ON_CONTENT {
                                    if let Some(cap) = opts.rsv_cap {
                                        cnmt.cap_rsv(cap);
                                    }
                                    if let Ok(rebuilt) = pack_meta_nca(&cnmt, nca.header.key_generation().max(1), &up_keys) {
                                        if seen_dlc_names.insert(rebuilt.file_name.to_ascii_lowercase()) {
                                            preserved_dlc_meta.push(rebuilt);
                                        }
                                    }
                                }
                            }
                        }
                    }
                    let norm_name = if name.to_ascii_lowercase().ends_with(".ncz") {
                        format!("{}.nca", &name[..name.len() - 4])
                    } else {
                        name.clone()
                    };
                    up_materialized.push((norm_name, ns));
                }
            }
            for (name, ns) in up_materialized {
                if let Ok(nca) = OpenedNca::open(ns.clone(), &up_keys) {
                    match nca.header.content_type {
                        NcaContentType::Program => {
                            key_gen = key_gen.max(nca.header.key_generation());
                            upd_holder = Some(nca);
                        }
                        NcaContentType::Control => {
                            if let Ok(rfs) = nca.open_romfs(0, None) {
                                if let Ok(n) = rfs.read_file_by_path("control.nacp") {
                                    ctrl_nacp = Some(n);
                                }
                                if let Ok(list) = rfs.list_files() {
                                    let mut upd_extras = BTreeMap::new();
                                    for f in list {
                                        if f.path.eq_ignore_ascii_case("control.nacp") {
                                            continue;
                                        }
                                        if let Ok(b) = rfs.open_file(&f).read_vec(0, f.size as usize) {
                                            upd_extras.insert(f.path, b);
                                        }
                                    }
                                    if !upd_extras.is_empty() {
                                        ctrl_extra_files = upd_extras;
                                    }
                                }
                            }
                        }
                        NcaContentType::Manual => {
                            let sha = sha256_virtual_storage(ns.as_ref())?;
                            let mut nid = [0u8; 16];
                            nid.copy_from_slice(&sha[..16]);
                            let hint_id = parse_stem_nca_id(&name).unwrap_or(nid);
                            let ctype = manual_type_by_id
                                .get(&hint_id)
                                .or_else(|| manual_type_by_id.get(&nid))
                                .copied()
                                .unwrap_or(CONTENT_HTML_DOC);
                            preserved_manuals.insert(ctype, (name, ns, nid, sha, nca.header.content_size));
                        }
                        NcaContentType::PublicData | NcaContentType::Data => {
                            if seen_dlc_names.insert(name.to_ascii_lowercase()) {
                                preserved_dlc_sources.push((name, ns));
                            }
                        }
                        _ => {}
                    }
                }
            }
        }

        let mut romfs_map: BTreeMap<String, RomFsInputSource> = BTreeMap::new();
        let mut exefs_map: BTreeMap<String, Vec<u8>> = BTreeMap::new();

        let (rfs_nca, rfs_base) = if let Some(ref u) = upd_holder { (u, base_prog.as_ref()) } else { (active_prog, None) };
        active_prog = rfs_nca;
        for fh in &active_prog.header.fs_headers {
            if fh.fs_type == 0 {
                if let Ok(rfs) = active_prog.open_romfs(fh.index, rfs_base) {
                    if let Ok(list) = rfs.list_files() {
                        for f in list {
                            if should_keep_romfs_path(&f.path, opts.keep_languages) {
                                romfs_map.insert(f.path.clone(), RomFsInputSource::Storage(rfs.open_file(&f)));
                            }
                        }
                    }
                }
            } else if fh.fs_type == 1 {
                if let Ok((pfs, pst)) = active_prog.open_pfs0(fh.index) {
                    for e in &pfs.entries {
                        if let Ok(b) = pfs.open_entry(pst.clone(), e).read_vec(0, e.size as usize) {
                            exefs_map.insert(e.name.clone(), b);
                        }
                    }
                }
            }
        }

        // Apply explicit mod directories (RomFS/ExeFS + IPS/IPS32/BPS/.pchtxt),
        // including nested atmosphere/contents/{TitleID}/{romfs,exefs} and atmosphere/exefs_patches/
        let tid_upper = format!("{title_id:016X}");
        let apply_exefs_dir = |edir: &Path, exefs_map: &mut BTreeMap<String, Vec<u8>>, check_bid: bool| -> Result<()> {
            if !edir.is_dir() {
                return Ok(());
            }
            let mut raw_files = Vec::new();
            let mut patch_files = Vec::new();
            for e in walkdir::WalkDir::new(edir).into_iter().filter_map(|x| x.ok()) {
                if !e.file_type().is_file() {
                    continue;
                }
                let fname = e.file_name().to_string_lossy().to_string();
                let low = fname.to_ascii_lowercase();
                if low.ends_with(".ips") || low.ends_with(".ips32") || low.ends_with(".bps") || low.ends_with(".pchtxt") {
                    patch_files.push((fname, low, e.path().to_path_buf()));
                } else {
                    raw_files.push((fname, e.path().to_path_buf()));
                }
            }
            for (fname, path) in raw_files {
                let data = fs::read(&path)?;
                exefs_map.insert(fname, data);
            }
            patch_files.sort_by(|a, b| a.0.cmp(&b.0));
            let bid_short = exefs_map
                .get("main")
                .and_then(|m| crate::services::graphics_patch::extract_nso_build_id(m))
                .map(|s| s.trim_end_matches('0').to_ascii_lowercase())
                .unwrap_or_default();
            for (fname, low, path) in patch_files {
                if check_bid && !bid_short.is_empty() && fname.chars().take(8).all(|c| c.is_ascii_hexdigit()) {
                    let prefix_len = bid_short.len().min(16);
                    if !low.contains(&bid_short[..prefix_len]) {
                        continue;
                    }
                }
                if low.ends_with(".ips") || low.ends_with(".ips32") {
                    let pbytes = fs::read(&path)?;
                    if let Some(main_buf) = exefs_map.get_mut("main") {
                        if main_buf.starts_with(b"NSO0") {
                            *main_buf = crate::services::graphics_patch::decompress_nso0_segments(main_buf)?;
                        }
                        crate::services::graphics_patch::apply_ips_patch(main_buf, &pbytes)
                            .map_err(|err| anyhow!("Failed to apply IPS/IPS32 patch {}: {err}", path.display()))?;
                        if main_buf.starts_with(b"NSO0") {
                            crate::services::graphics_patch::recalculate_nso0_segment_hashes(main_buf);
                        }
                    }
                } else if low.ends_with(".bps") {
                    let pbytes = fs::read(&path)?;
                    if let Some(main_buf) = exefs_map.get("main") {
                        let source_buf = if main_buf.starts_with(b"NSO0") {
                            std::borrow::Cow::Owned(crate::services::graphics_patch::decompress_nso0_segments(main_buf)?)
                        } else {
                            std::borrow::Cow::Borrowed(main_buf.as_slice())
                        };
                        let mut patched = crate::services::graphics_patch::apply_bps_patch(&source_buf, &pbytes)
                            .map_err(|err| anyhow!("Failed to apply BPS patch {}: {err}", path.display()))?;
                        if patched.starts_with(b"NSO0") {
                            crate::services::graphics_patch::recalculate_nso0_segment_hashes(&mut patched);
                        }
                        exefs_map.insert("main".into(), patched);
                    }
                } else if low.ends_with(".pchtxt") {
                    let ptxt = fs::read_to_string(&path)?;
                    if let Some(main_buf) = exefs_map.get_mut("main") {
                        crate::services::graphics_patch::apply_pchtxt_to_nso0(main_buf, &ptxt)
                            .map_err(|err| anyhow!("Failed to apply pchtxt patch {}: {err}", path.display()))?;
                    }
                }
            }
            Ok(())
        };

        for md in mod_dirs {
            if opts.optimize_mods {
                let _ = crate::services::graphics_patch::optimize_mod_directory(md, true);
            }
            let mut content_roots = vec![md.to_path_buf()];
            let atmo_contents = md.join("atmosphere").join("contents");
            if atmo_contents.is_dir() {
                if let Ok(rd) = fs::read_dir(&atmo_contents) {
                    for e in rd.flatten() {
                        let p = e.path();
                        if p.is_dir()
                            && e.file_name().to_string_lossy().eq_ignore_ascii_case(&tid_upper)
                        {
                            content_roots.push(p);
                        }
                    }
                }
            }
            for root in content_roots {
                let rdir = root.join("romfs");
                if rdir.is_dir() {
                    for (k, v) in crate::hac::romfs::collect_dir_for_romfs(&rdir)? {
                        if should_keep_romfs_path(&k, opts.keep_languages) {
                            romfs_map.insert(k, v);
                        }
                    }
                }
                apply_exefs_dir(&root.join("exefs"), &mut exefs_map, false)?;
            }
            let atmo_exefs_patches = md.join("atmosphere").join("exefs_patches");
            apply_exefs_dir(&atmo_exefs_patches, &mut exefs_map, true)?;
        }

        // Auto-inject 60 FPS / graphics patches matching BuildID from tools/patches/{TitleID}/
        if opts.auto_inject_60fps {
            if let Some(main_buf) = exefs_map.get_mut("main") {
                let _ = crate::services::graphics_patch::try_inject_graphics_patches(
                    main_buf,
                    title_id,
                    opts.patch_search_dirs,
                );
            }
        }

        if let Some(cb) = on_progress { cb(2, 5); }
        // Stream Program NCA directly to disk (constant low RAM even for multi-GB games!)
        let prog_out = hp_tmp.join("program.nca");
        let (prog_id, prog_sha, prog_size, prog_fname) = pack_program_nca_streaming(
            title_id,
            key_gen,
            exefs_map,
            romfs_map,
            &prog_out,
            &eff_keys,
        )?;
        let prog_st: Arc<dyn VirtualStorage> = Arc::new(FileStorage::open(&prog_out)?);

        if let Some(cb) = on_progress { cb(3, 5); }
        let nacp = ctrl_nacp.unwrap_or_else(|| crate::hac::nacp::build_nacp("Patched Game", None, "STORM", "1.0.0", title_id));
        let ctrl = pack_control_nca_with_extras(title_id, key_gen, nacp, None, ctrl_extra_files, &eff_keys)?;
        let mut records = vec![
            CnmtContentRecord { hash: prog_sha, nca_id: prog_id, size: prog_size, content_type: CONTENT_PROGRAM, id_offset: 0 },
            CnmtContentRecord { hash: ctrl.sha256, nca_id: ctrl.nca_id, size: ctrl.size, content_type: CONTENT_CONTROL, id_offset: 0 },
        ];
        let mut manual_sources: Vec<Pfs0WriteSource> = Vec::new();
        for (ctype, (m_name, m_st, m_id, m_sha, m_sz)) in preserved_manuals {
            records.push(CnmtContentRecord {
                hash: m_sha,
                nca_id: m_id,
                size: m_sz,
                content_type: ctype,
                id_offset: 0,
            });
            manual_sources.push(Pfs0WriteSource::Storage(m_name, m_st));
        }
        let cnmt = CnmtFile {
            title_id,
            version: merged_version,
            meta_type: CNMT_TYPE_APPLICATION,
            attributes: 0,
            patch_or_app_title_id: title_id + 0x800,
            required_system_version: opts.rsv_cap.unwrap_or(0),
            contents: records,
            raw_ext_extra: Vec::new(),
            raw_tail: Vec::new(),
            digest: [0u8; 32],
        };
        let meta = pack_meta_nca(&cnmt, key_gen, &eff_keys)?;

        let mut sources = vec![
            Pfs0WriteSource::Storage(prog_fname, prog_st),
            Pfs0WriteSource::Bytes(ctrl.file_name, ctrl.bytes),
            Pfs0WriteSource::Bytes(meta.file_name, meta.bytes),
        ];
        sources.extend(manual_sources);
        for (d_name, d_st) in preserved_dlc_sources {
            sources.push(Pfs0WriteSource::Storage(d_name, d_st));
        }
        for dm in preserved_dlc_meta {
            sources.push(Pfs0WriteSource::Bytes(dm.file_name, dm.bytes));
        }

        if let Some(cb) = on_progress { cb(4, 5); }
        if let Some(p) = output_path.parent() { fs::create_dir_all(p)?; }
        let fmt = output_format.to_ascii_lowercase();
        if fmt == "nsz" || fmt == "xcz" {
            let tmp_raw = hp_tmp.join(if fmt == "xcz" { "out.xci" } else { "out.nsp" });
            {
                let mut f = File::create(&tmp_raw)?;
                if fmt == "xcz" { write_xci_to_writer(&mut f, &sources, None)?; }
                else { write_pfs0_to_writer(&mut f, &sources, None)?; }
            }
            compress_container_to_nsz_or_xcz_ext(
                &tmp_raw,
                output_path,
                &eff_keys,
                fmt == "xcz",
                opts.compress_level.clamp(1, 22),
                opts.block_compression,
                opts.block_size_mb.max(1),
                opts.threads,
                true,
                None,
            )?;
        } else {
            let tmp_out = output_path.with_extension(format!("{fmt}.part"));
            {
                let mut f = File::create(&tmp_out)?;
                let wres = if fmt == "xci" { write_xci_to_writer(&mut f, &sources, None) }
                else { write_pfs0_to_writer(&mut f, &sources, None) };
                if let Err(e) = wres {
                    let _ = fs::remove_file(&tmp_out);
                    return Err(e);
                }
                f.sync_all()?;
            }
            crate::storage::replace_file_atomically(&tmp_out, output_path)?;
        }
        if let Some(cb) = on_progress { cb(5, 5); }
        Ok(())
    })();
    let _ = fs::remove_dir_all(&hp_tmp);
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pfs0_fast_in_place_patch_updates_nacp_and_meta_without_rewrite() {
        let mut ks = SwitchKeySet::default();
        ks.header_key = Some([0x21u8; 32]);
        ks.has_kaek_app[0] = true;
        ks.key_area_key_application[0] = [0x43u8; 16];

        let tmp = std::env::temp_dir().join(format!("storm_fast_inplace_{}.nsp", rand::random::<u32>()));
        let mut romfs = BTreeMap::new();
        romfs.insert("data/hello.txt".into(), RomFsInputSource::Bytes(b"STORM FAST INPLACE".to_vec()));
        let nacp = crate::hac::nacp::build_nacp("Old EN", Some("Старое РУ"), "Old Pub", "1.0.0", 0x0100_5555_6666_0000);
        pack_game_container(
            &PackGameOptions {
                title_id: 0x0100_5555_6666_0000,
                version: 0,
                key_generation: 1,
                exefs_files: BTreeMap::new(),
                romfs_files: romfs,
                nacp_bytes: nacp,
                icon_bytes: Some(vec![0xFF; 512]),
                output_path: tmp.clone(),
                output_format: "nsp".into(),
                compress_level: 3,
                rsv_cap: None,
                strip_titlerights: true,
                block_compression: true,
                block_size_mb: 1,
                threads: 0,
            },
            &ks,
            None,
        ).unwrap();

        let size_before = fs::metadata(&tmp).unwrap().len();
        patch_container_control_in_place(
            &tmp,
            &tmp,
            Some("New EN Title"),
            Some("Новое Русское"),
            Some("New Pub"),
            None,
            &ks,
        ).unwrap();
        let size_after = fs::metadata(&tmp).unwrap().len();
        assert_eq!(size_before, size_after, "in-place PFS0 slot overwrite must keep file size unchanged");

        let st: Arc<dyn VirtualStorage> = Arc::new(FileStorage::open(&tmp).unwrap());
        let pfs0 = Pfs0Header::parse(st.as_ref()).unwrap();
        let mut ctrl_name = String::new();
        let mut ctrl_bytes = Vec::new();
        let mut meta_ref_id = None;
        let mut meta_ref_sha = None;
        for e in &pfs0.entries {
            let est = pfs0.open_entry(st.clone(), e);
            let nca = OpenedNca::open(est.clone(), &ks).unwrap();
            if nca.header.content_type == NcaContentType::Control {
                let (info, _) = nca.read_control_data().unwrap();
                assert_eq!(info.primary_title(), "New EN Title");
                assert_eq!(info.russian_title(), "Новое Русское");
                assert_eq!(info.primary_publisher(), "New Pub");
                ctrl_name = e.name.clone();
                ctrl_bytes = est.read_vec(0, e.size as usize).unwrap();
            } else if nca.header.content_type == NcaContentType::Meta {
                let cnmt = nca.read_cnmt().unwrap();
                for rec in cnmt.contents {
                    if rec.content_type == CONTENT_CONTROL {
                        meta_ref_id = Some(rec.nca_id);
                        meta_ref_sha = Some(rec.hash);
                    }
                }
            }
        }
        let actual_sha: [u8; 32] = Sha256::digest(&ctrl_bytes).into();
        let actual_id: [u8; 16] = actual_sha[..16].try_into().unwrap();
        assert_eq!(meta_ref_sha, Some(actual_sha), "Meta CNMT hash must match patched Control NCA");
        assert_eq!(meta_ref_id, Some(actual_id), "Meta CNMT NCA ID must match patched Control NCA");
        assert!(ctrl_name.starts_with(&hex_encode(&actual_id)), "PFS0 entry name must match new Control NCA ID");

        let _ = fs::remove_file(&tmp);
    }

    #[test]
    fn hacpack_pack_and_inspect_nsp_roundtrip() {
        let mut ks = SwitchKeySet::default();
        ks.header_key = Some([0x21u8; 32]);
        ks.has_kaek_app[0] = true;
        ks.key_area_key_application[0] = [0x43u8; 16];

        let tmp = std::env::temp_dir().join(format!("storm_hacpack_test_{}.nsp", rand::random::<u32>()));
        let mut romfs = BTreeMap::new();
        romfs.insert("data/hello.txt".into(), RomFsInputSource::Bytes(b"STORM HACPACK".to_vec()));
        let nacp = crate::hac::nacp::build_nacp("Test Game", Some("Тест Игра"), "STORM", "1.0.0", 0x0100_1111_2222_0000);

        pack_game_container(
            &PackGameOptions {
                title_id: 0x0100_1111_2222_0000,
                version: 0,
                key_generation: 1,
                exefs_files: BTreeMap::new(),
                romfs_files: romfs,
                nacp_bytes: nacp,
                icon_bytes: Some(b"JPEG".to_vec()),
                output_path: tmp.clone(),
                output_format: "nsp".into(),
                compress_level: 3,
                rsv_cap: None,
                strip_titlerights: true,
                block_compression: true,
                block_size_mb: 1,
                threads: 0,
            },
            &ks,
            None,
        ).unwrap();

        let st: Arc<dyn VirtualStorage> = Arc::new(FileStorage::open(&tmp).unwrap());
        let pfs0 = Pfs0Header::parse(st.as_ref()).unwrap();
        assert_eq!(pfs0.entries.len(), 3); // Program + Control + Meta

        let mut found_ctrl = false;
        for e in &pfs0.entries {
            let nca = OpenedNca::open(pfs0.open_entry(st.clone(), e), &ks).unwrap();
            if nca.header.content_type == NcaContentType::Control {
                let (info, icon) = nca.read_control_data().unwrap();
                assert_eq!(info.primary_title(), "Test Game");
                assert_eq!(info.russian_title(), "Тест Игра");
                assert_eq!(icon.as_deref(), Some(&b"JPEG"[..]));
                found_ctrl = true;
            }
        }
        assert!(found_ctrl);

        let _ = fs::remove_file(&tmp);
    }

    #[test]
    fn rename_control_then_block_nsz_roundtrip_preserves_new_nacp_title() {
        let mut ks = SwitchKeySet::default();
        ks.header_key = Some([0x21u8; 32]);
        ks.has_kaek_app[0] = true;
        ks.key_area_key_application[0] = [0x43u8; 16];

        let dir = std::env::temp_dir().join(format!("storm_nsz_rename_{}", rand::random::<u32>()));
        fs::create_dir_all(&dir).unwrap();
        let nsp = dir.join("base.nsp");
        let nsz = dir.join("renamed.nsz");
        let dec = dir.join("decompressed.nsp");
        let mut romfs = BTreeMap::new();
        romfs.insert("data/a.txt".into(), RomFsInputSource::Bytes(b"hello world ".repeat(200)));
        let nacp = crate::hac::nacp::build_nacp("Old Name", None, "Old Pub", "1.0.0", 0x0100_3333_4444_0000);
        pack_game_container(
            &PackGameOptions {
                title_id: 0x0100_3333_4444_0000,
                version: 0,
                key_generation: 1,
                exefs_files: BTreeMap::new(),
                romfs_files: romfs,
                nacp_bytes: nacp,
                icon_bytes: None,
                output_path: nsp.clone(),
                output_format: "nsp".into(),
                compress_level: 3,
                rsv_cap: None,
                strip_titlerights: true,
                block_compression: true,
                block_size_mb: 1,
                threads: 0,
            },
            &ks,
            None,
        ).unwrap();

        patch_container_control_in_place_ext(
            &nsp,
            &nsp,
            Some("New Internal Name"),
            Some("Новое Имя"),
            Some("STORM TEAM"),
            None,
            None,
            None,
            &ks,
        ).unwrap();
        crate::hac::ncz::compress_container_to_nsz_or_xcz_ext(
            &nsp, &nsz, &ks, false, 3, true, 1, 0, false, None,
        ).unwrap();
        crate::hac::ncz::decompress_nsz_or_xcz_to_container(&nsz, &dec, false, None).unwrap();

        let (_tid, nacp_after, _ic) = read_control_metadata_from_container(&dec, &ks).unwrap();
        let info = crate::hac::nacp::NacpInfo::parse(&nacp_after.unwrap()).unwrap();
        assert_eq!(info.primary_title(), "New Internal Name");
        assert_eq!(info.russian_title(), "Новое Имя");
        assert_eq!(info.publishers.iter().find(|x| !x.is_empty()).map(|x| x.as_str()), Some("STORM TEAM"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn control_nca_preserves_all_language_icons_and_extra_romfs_files() {
        let mut ks = SwitchKeySet::default();
        ks.header_key = Some([0x21u8; 32]);
        ks.has_kaek_app[0] = true;
        ks.key_area_key_application[0] = [0x43u8; 16];

        let dir = std::env::temp_dir().join(format!("storm_ctrl_multi_ic_{}", rand::random::<u32>()));
        fs::create_dir_all(&dir).unwrap();
        let nsp = dir.join("multi_icon.nsp");
        let nsz = dir.join("multi_icon.nsz");

        let tid = 0x0100_7777_8888_0000u64;
        let nacp = crate::hac::nacp::build_nacp("Original", Some("Оригинал"), "Pub", "1.0.0", tid);
        let mut extras = BTreeMap::new();
        extras.insert("icon_AmericanEnglish.dat".into(), b"EN_ICON".to_vec());
        extras.insert("icon_Russian.dat".into(), b"RU_ICON".to_vec());
        extras.insert("icon_Japanese.dat".into(), b"JP_ICON".to_vec());
        extras.insert("extra/meta.bin".into(), b"EXTRA_DATA".to_vec());

        let ctrl = pack_control_nca_with_extras(tid, 1, nacp, None, extras, &ks).unwrap();
        let mut romfs = BTreeMap::new();
        romfs.insert("data/a.txt".into(), RomFsInputSource::Bytes(b"payload ".repeat(200)));
        let prog = pack_program_nca(tid, 1, BTreeMap::new(), romfs, &ks).unwrap();
        let cnmt = CnmtFile {
            title_id: tid,
            version: 0,
            meta_type: CNMT_TYPE_APPLICATION,
            attributes: 0,
            patch_or_app_title_id: tid + 0x800,
            required_system_version: 0,
            contents: vec![
                CnmtContentRecord { hash: prog.sha256, nca_id: prog.nca_id, size: prog.size, content_type: CONTENT_PROGRAM, id_offset: 0 },
                CnmtContentRecord { hash: ctrl.sha256, nca_id: ctrl.nca_id, size: ctrl.size, content_type: CONTENT_CONTROL, id_offset: 0 },
            ],
            raw_ext_extra: Vec::new(),
            raw_tail: Vec::new(),
            digest: [0u8; 32],
        };
        let meta = pack_meta_nca(&cnmt, 1, &ks).unwrap();
        let sources = vec![
            Pfs0WriteSource::Bytes(prog.file_name, prog.bytes),
            Pfs0WriteSource::Bytes(ctrl.file_name, ctrl.bytes),
            Pfs0WriteSource::Bytes(meta.file_name, meta.bytes),
        ];
        {
            let mut f = File::create(&nsp).unwrap();
            write_pfs0_to_writer(&mut f, &sources, None).unwrap();
        }
        // Compress to NSZ, then patch Control in-place directly on NSZ without full recompression!
        crate::hac::ncz::compress_container_to_nsz_or_xcz_ext(&nsp, &nsz, &ks, false, 3, true, 1, 0, false, None).unwrap();
        patch_container_control_in_place_ext(&nsz, &nsz, Some("Renamed"), Some("Переименовано"), None, None, None, None, &ks).unwrap();

        let st: Arc<dyn VirtualStorage> = Arc::new(FileStorage::open(&nsz).unwrap());
        let pfs = Pfs0Header::parse(st.as_ref()).unwrap();
        assert!(pfs.entries.iter().any(|e| e.name.ends_with(".ncz")));
        let ctrl_entry = pfs
            .entries
            .iter()
            .find(|e| e.name.ends_with(".nca") && !e.name.ends_with(".cnmt.nca"))
            .unwrap();
        let ctrl_nca = OpenedNca::open(pfs.open_entry(st.clone(), ctrl_entry), &ks).unwrap();
        let rfs = ctrl_nca.open_romfs(0, None).unwrap();
        assert_eq!(rfs.read_file_by_path("icon_AmericanEnglish.dat").unwrap(), b"EN_ICON");
        assert_eq!(rfs.read_file_by_path("icon_Russian.dat").unwrap(), b"RU_ICON");
        assert_eq!(rfs.read_file_by_path("icon_Japanese.dat").unwrap(), b"JP_ICON");
        assert_eq!(rfs.read_file_by_path("extra/meta.bin").unwrap(), b"EXTRA_DATA");
        let nacp_after = crate::hac::nacp::NacpInfo::parse(&rfs.read_file_by_path("control.nacp").unwrap()).unwrap();
        assert_eq!(nacp_after.primary_title(), "Renamed");
        assert_eq!(nacp_after.russian_title(), "Переименовано");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn pack_nro_forwarder_respects_key_generation() {
        let mut ks = SwitchKeySet::default();
        ks.header_key = Some([0x21u8; 32]);
        ks.has_kaek_app[2] = true; // key_generation 3 -> index 2
        ks.key_area_key_application[2] = [0x65u8; 16];

        let dir = std::env::temp_dir().join(format!("storm_fwd_kg_{}", rand::random::<u32>()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("main"), b"MAIN_EXE").unwrap();
        fs::write(dir.join("main.npdm"), vec![0u8; 0x100]).unwrap();
        let out_nsp = dir.join("fwd.nsp");

        pack_nro_forwarder("/switch/app.nro", 0x0500_0000_0001_0000, "Fwd", None, "STORM", None, 3, &dir, &out_nsp, &ks).unwrap();

        let st: Arc<dyn VirtualStorage> = Arc::new(FileStorage::open(&out_nsp).unwrap());
        let pfs = Pfs0Header::parse(st.as_ref()).unwrap();
        for e in &pfs.entries {
            let nca = OpenedNca::open(pfs.open_entry(st.clone(), e), &ks).unwrap();
            assert_eq!(nca.header.key_generation(), 3);
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn hard_patch_game_ext_preserves_version_manual_and_dlc() {
        let mut ks = SwitchKeySet::default();
        ks.header_key = Some([0x21u8; 32]);
        ks.has_kaek_app[0] = true;
        ks.key_area_key_application[0] = [0x43u8; 16];

        let dir = std::env::temp_dir().join(format!("storm_hp_ver_dlc_{}", rand::random::<u32>()));
        fs::create_dir_all(&dir).unwrap();
        let tid = 0x0100_9999_1111_0000u64;
        let dlc_tid = tid + 0x1001;

        // Build Base NSP with Program + Control + Manual (HTML_DOC) + Application CNMT (version 65536)
        let mut rfs = BTreeMap::new();
        rfs.insert("data/a.txt".into(), RomFsInputSource::Bytes(b"BASE".to_vec()));
        let prog = pack_program_nca(tid, 1, BTreeMap::new(), rfs, &ks).unwrap();
        let nacp = crate::hac::nacp::build_nacp("HP Game", None, "STORM", "1.1.0", tid);
        let ctrl = pack_control_nca(tid, 1, nacp, Some(b"IC".to_vec()), &ks).unwrap();
        let mut man_rfs = BTreeMap::new();
        man_rfs.insert("manual.html".into(), RomFsInputSource::Bytes(b"<html>manual</html>".to_vec()));
        let man_romfs = build_romfs_bytes(man_rfs).unwrap();
        let (man_sec, man_ivfc) = build_ivfc_section_from_bytes(&man_romfs);
        let mut man_hdr = [0u8; 0x200];
        man_hdr[0..2].copy_from_slice(&2u16.to_le_bytes());
        man_hdr[2] = 0; man_hdr[3] = 3; man_hdr[4] = 3;
        man_ivfc.write_into_fs_header(&mut man_hdr);
        let manual = finalize_nca(NcaContentType::Manual, CONTENT_HTML_DOC, tid, 1, vec![(man_hdr, man_sec)], &ks).unwrap();

        let base_cnmt = CnmtFile {
            title_id: tid,
            version: 65536,
            meta_type: CNMT_TYPE_APPLICATION,
            attributes: 0,
            patch_or_app_title_id: tid + 0x800,
            required_system_version: 0,
            contents: vec![
                CnmtContentRecord { hash: prog.sha256, nca_id: prog.nca_id, size: prog.size, content_type: CONTENT_PROGRAM, id_offset: 0 },
                CnmtContentRecord { hash: ctrl.sha256, nca_id: ctrl.nca_id, size: ctrl.size, content_type: CONTENT_CONTROL, id_offset: 0 },
                CnmtContentRecord { hash: manual.sha256, nca_id: manual.nca_id, size: manual.size, content_type: CONTENT_HTML_DOC, id_offset: 0 },
            ],
            raw_ext_extra: Vec::new(),
            raw_tail: Vec::new(),
            digest: [0u8; 32],
        };
        let base_meta = pack_meta_nca(&base_cnmt, 1, &ks).unwrap();
        let base_nsp = dir.join("base.nsp");
        {
            let mut f = File::create(&base_nsp).unwrap();
            write_pfs0_to_writer(&mut f, &[
                Pfs0WriteSource::Bytes(prog.file_name, prog.bytes),
                Pfs0WriteSource::Bytes(ctrl.file_name, ctrl.bytes),
                Pfs0WriteSource::Bytes(manual.file_name, manual.bytes),
                Pfs0WriteSource::Bytes(base_meta.file_name, base_meta.bytes),
            ], None).unwrap();
        }

        // Build a DLC NSP to pass alongside Base
        let dlc_nsp = dir.join("dlc.nsp");
        pack_dlc_unlocker_nsp(dlc_tid, tid, 1, &dlc_nsp, &ks).unwrap();

        // Mod dir
        let mod_dir = dir.join("mod");
        fs::create_dir_all(mod_dir.join("romfs/data")).unwrap();
        fs::write(mod_dir.join("romfs/data/a.txt"), b"MODDED").unwrap();

        let out_nsp = dir.join("out.nsp");
        hard_patch_game_ext(
            &base_nsp,
            &[dlc_nsp],
            &[mod_dir],
            &out_nsp,
            "nsp",
            &HardPatchOptions::default(),
            &ks,
            None,
        ).unwrap();

        let st: Arc<dyn VirtualStorage> = Arc::new(FileStorage::open(&out_nsp).unwrap());
        let pfs = Pfs0Header::parse(st.as_ref()).unwrap();
        let mut saw_app_ver = None;
        let mut saw_manual = false;
        let mut saw_dlc_data = false;
        let mut saw_dlc_meta = false;
        for e in &pfs.entries {
            let nca = OpenedNca::open(pfs.open_entry(st.clone(), e), &ks).unwrap();
            match nca.header.content_type {
                NcaContentType::Meta => {
                    let c = nca.read_cnmt().unwrap();
                    if c.meta_type == CNMT_TYPE_APPLICATION {
                        saw_app_ver = Some(c.version);
                        assert!(c.contents.iter().any(|r| r.content_type == CONTENT_HTML_DOC));
                    } else if c.meta_type == CNMT_TYPE_ADD_ON_CONTENT {
                        saw_dlc_meta = true;
                    }
                }
                NcaContentType::Manual => saw_manual = true,
                NcaContentType::PublicData => saw_dlc_data = true,
                _ => {}
            }
        }
        assert_eq!(saw_app_ver, Some(65536));
        assert!(saw_manual);
        assert!(saw_dlc_data);
        assert!(saw_dlc_meta);
        let _ = fs::remove_dir_all(&dir);
    }
}

/// Patches Control NCA metadata and icon badges while folding active RomFS/ExeFS mod names
/// into the comma-separated multi-badge overlay (preserving existing signature compatibility).
#[allow(clippy::too_many_arguments)]
pub fn patch_container_control_with_mods(
    input_path: &Path,
    output_path: &Path,
    new_title_en: Option<&str>,
    new_title_ru: Option<&str>,
    new_publisher: Option<&str>,
    new_icon_jpg: Option<&[u8]>,
    badge_preset: Option<&str>,
    badge_text: Option<&str>,
    mod_name_romfs: &str,
    mod_name_exefs: &str,
    keys: &SwitchKeySet,
) -> Result<()> {
    let mut tokens: Vec<String> = Vec::new();
    if let Some(bp) = badge_preset.map(str::trim).filter(|s| !s.is_empty()) {
        for tok in bp.split([',', ';']).map(str::trim).filter(|s| !s.is_empty()) {
            tokens.push(tok.to_string());
        }
    }
    if !mod_name_romfs.trim().is_empty() && !tokens.iter().any(|t| t.eq_ignore_ascii_case("MOD")) {
        tokens.push("MOD".to_string());
    }
    if !mod_name_exefs.trim().is_empty() {
        let ex_low = mod_name_exefs.to_ascii_lowercase();
        let ex_tok = if ex_low.contains("60") { "60FPS" } else { "EXEFS" };
        if !tokens.iter().any(|t| t.eq_ignore_ascii_case(ex_tok)) {
            tokens.push(ex_tok.to_string());
        }
    }
    let combined = (!tokens.is_empty()).then(|| tokens.join(","));
    patch_container_control_in_place_ext(
        input_path,
        output_path,
        new_title_en,
        new_title_ru,
        new_publisher,
        new_icon_jpg,
        combined.as_deref(),
        badge_text,
        keys,
    )
}

/// Renders crisp high-contrast corner/bottom-ribbon or comma-separated multi-badges onto an icon image.
pub fn overlay_badge_on_image(bytes: &[u8], badge_text: &str, corner: &str, resize_256_jpeg: bool) -> Result<Vec<u8>> {
    crate::services::graphics_patch::overlay_badges_on_image_ext(bytes, corner, badge_text, "br", resize_256_jpeg)
}
