//! Native Rust reverse-engineered hacPack: builds Program/Control/Meta/Data/PublicData/Manual NCAs,
//! NSP/XCI/NSZ/XCZ containers, NRO->NSP forwarders, fast in-place Control NCA patching, and HardPatch.
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{anyhow, Result};
use sha2::{Digest, Sha256};

use crate::hac::cnmt::{
    CnmtContentRecord, CnmtFile, CNMT_TYPE_ADD_ON_CONTENT, CNMT_TYPE_APPLICATION,
    CONTENT_CONTROL, CONTENT_META, CONTENT_PROGRAM, CONTENT_PUBLIC_DATA,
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
    let kaek = keys
        .key_area_key(0, kg)
        .unwrap_or([0x04u8; 16]); // fallback only for mock/test without master keys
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
    let encrypt_sections = keys.key_area_key(0, kg).is_some();

    for (idx, (mut fs_hdr, mut sec_data)) in sections.into_iter().enumerate().take(4) {
        let padded_len = align_up(sec_data.len() as u64, 0x200) as usize;
        sec_data.resize(padded_len, 0);
        let abs_start = (cur_sector as u64) * 0x200;

        if encrypt_sections && fs_hdr[0x04] == 3 {
            let mut upper = [0u8; 8];
            upper.copy_from_slice(&fs_hdr[0x140..0x148]);
            let iv = build_section_ctr_iv(&upper, 0);
            apply_aes_ctr_at(&content_key, &iv, abs_start, &mut sec_data);
        } else if !encrypt_sections {
            fs_hdr[0x04] = 1; // NoCrypto when packing without full keyset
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
    let mut map = BTreeMap::new();
    map.insert("control.nacp".to_string(), RomFsInputSource::Bytes(nacp_bytes));
    if let Some(icon) = icon_bytes {
        map.insert("icon_AmericanEnglish.dat".to_string(), RomFsInputSource::Bytes(icon));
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
        let mut f = File::create(&opts.output_path)?;
        if fmt == "xci" {
            write_xci_to_writer(&mut f, &sources, None)?;
        } else {
            write_pfs0_to_writer(&mut f, &sources, None)?;
        }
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
    let mut f = File::create(output_path)?;
    write_pfs0_to_writer(&mut f, &sources, None)?;
    Ok(())
}

/// Builds an NRO->NSP forwarder using bundled `tools/forwarder/{main, main.npdm}`.
pub fn pack_nro_forwarder(
    nro_sdmc_path: &str,
    title_id: u64,
    title_en: &str,
    title_ru: Option<&str>,
    publisher: &str,
    icon_bytes: Option<Vec<u8>>,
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
            key_generation: 1,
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
        } else if low.ends_with(".ncz") && est.size() <= 64 * 1024 * 1024 {
            let mut dec = Vec::new();
            crate::hac::ncz::decompress_ncz_to_writer(est.as_ref(), &mut dec, None)
                .ok()
                .map(|_| Arc::new(crate::hac::storage::MemoryStorage::new(dec)) as Arc<dyn VirtualStorage>)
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
    let st: Arc<dyn VirtualStorage> = Arc::new(FileStorage::open(input_path)?);
    let ext = input_path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let is_xci = ext == "xci" || ext == "xcz";
    let entries: Vec<(String, Arc<dyn VirtualStorage>)> = if is_xci {
        let xci = OpenedXci::open(st)?;
        let sec = xci.secure_hfs0.as_ref().ok_or_else(|| anyhow!("XCI missing secure HFS0"))?;
        sec.entries.iter().map(|e| (e.name.clone(), sec.open_entry(xci.storage.clone(), e))).collect()
    } else {
        let pfs0 = Pfs0Header::parse(st.as_ref())?;
        pfs0.entries.iter().map(|e| (e.name.clone(), pfs0.open_entry(st.clone(), e))).collect()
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
        } else if low.ends_with(".ncz") {
            let mut dec = Vec::new();
            if crate::hac::ncz::decompress_ncz_to_writer(est.as_ref(), &mut dec, None).is_ok() {
                Some(Arc::new(crate::hac::storage::MemoryStorage::new(dec)))
            } else {
                None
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
                let mut existing_icon = None;
                if let Ok(romfs) = nca.open_romfs(0, None) {
                    if let Ok(mut raw_nacp) = romfs.read_file_by_path("control.nacp") {
                        let _ = patch_nacp_in_place(&mut raw_nacp, new_title_en, new_title_ru, new_publisher, None, None);
                        patched_nacp = Some(raw_nacp);
                    }
                    if new_icon_jpg.is_none() {
                        if let Ok(list) = romfs.list_files() {
                            if let Some(ic) = list.iter().find(|f| f.path.to_ascii_lowercase().ends_with(".dat")) {
                                existing_icon = romfs.open_file(ic).read_vec(0, ic.size as usize).ok();
                            }
                        }
                    }
                }
                if let Some(nacp) = patched_nacp {
                    let mut icon = new_icon_jpg.map(|b| b.to_vec()).or(existing_icon);
                    if let (Some(raw_ic), Some(bp)) = (icon.as_deref(), badge_preset.filter(|s| !s.is_empty())) {
                        let bt = badge_text.unwrap_or("");
                        if let Ok(badged) = overlay_badge_on_image(raw_ic, bt, bp, true) {
                            icon = Some(badged);
                        }
                    }
                    let new_ctrl = pack_control_nca(title_id, key_gen, nacp, icon, keys)?;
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
            let mut dec = Vec::new();
            crate::hac::ncz::decompress_ncz_to_writer(entries[mi].1.as_ref(), &mut dec, None)
                .ok()
                .map(|_| Arc::new(crate::hac::storage::MemoryStorage::new(dec)) as Arc<dyn VirtualStorage>)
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

    let out_ext = output_path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let out_is_xci = if out_ext.is_empty() { is_xci } else { out_ext == "xci" || out_ext == "xcz" };

    let same = crate::storage::same_disk_path(input_path, output_path);
    let write_path = if same {
        output_path.with_extension(format!("storm_tmp.{}", rand::random::<u32>()))
    } else {
        output_path.to_path_buf()
    };
    if let Some(p) = write_path.parent() {
        if !p.as_os_str().is_empty() {
            fs::create_dir_all(p)?;
        }
    }
    let mut out_f = File::create(&write_path)?;
    if out_is_xci {
        write_xci_to_writer(&mut out_f, &out_sources, None)?;
    } else {
        write_pfs0_to_writer(&mut out_f, &out_sources, None)?;
    }
    drop(out_f);
    drop(out_sources);
    if same {
        if output_path.exists() {
            let _ = fs::remove_file(output_path);
        }
        fs::rename(&write_path, output_path)?;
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
    use std::io::{Read, Seek, SeekFrom, Write};
    let total_romfs: u64 = romfs_files.values().map(|s| s.size()).sum();
    if total_romfs <= 32 * 1024 * 1024 {
        let built = pack_program_nca(title_id, key_generation, exefs_files, romfs_files, keys)?;
        fs::write(out_nca_path, &built.bytes)?;
        return Ok((built.nca_id, built.sha256, built.size, built.file_name));
    }

    let hk = keys.header_key.as_ref().ok_or_else(|| anyhow!("Missing header_key in prod.keys"))?;
    let kg = key_generation.max(1);
    let content_key: [u8; 16] = rand::random();
    let kaek = keys.key_area_key(0, kg).unwrap_or([0x04u8; 16]);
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

        let mut out_f = File::create(out_nca_path)?;
        out_f.write_all(&[0u8; NCA_HEADER_SIZE])?;
        let mut cur_sector = (NCA_HEADER_SIZE / 0x200) as u32;
        let encrypt_sections = keys.key_area_key(0, kg).is_some();
        let mut sec_idx = 0usize;

        if !exefs_files.is_empty() {
            let items: Vec<(String, Vec<u8>)> = exefs_files.into_iter().map(|(k, mut v)| {
                if k.eq_ignore_ascii_case("main.npdm") { let _ = patch_npdm_title_id(&mut v, title_id); }
                (k, v)
            }).collect();
            let pfs0 = build_pfs0_bytes(&items);
            let mut fs_hdr = [0u8; 0x200];
            fs_hdr[0..2].copy_from_slice(&2u16.to_le_bytes());
            fs_hdr[2] = 1; fs_hdr[3] = 2; fs_hdr[4] = if encrypt_sections { 3 } else { 1 };
            let mut sec = build_hierarchical_sha256_pfs0(&pfs0, 0x10000, &mut fs_hdr);
            let padded_len = align_up(sec.len() as u64, 0x200) as usize;
            sec.resize(padded_len, 0);
            let abs_start = (cur_sector as u64) * 0x200;
            if encrypt_sections {
                let mut upper = [0u8; 8]; upper.copy_from_slice(&fs_hdr[0x140..0x148]);
                apply_aes_ctr_at(&content_key, &build_section_ctr_iv(&upper, 0), abs_start, &mut sec);
            }
            out_f.write_all(&sec)?;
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

        // Stream RomFS to temp file, then stream IVFC onto output NCA file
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

        let mut fs_hdr = [0u8; 0x200];
        fs_hdr[0..2].copy_from_slice(&2u16.to_le_bytes());
        fs_hdr[2] = 0; fs_hdr[3] = 3; fs_hdr[4] = if encrypt_sections { 3 } else { 1 };
        ivfc.write_into_fs_header(&mut fs_hdr);
        let mut upper = [0u8; 8]; upper.copy_from_slice(&fs_hdr[0x140..0x148]);
        let base_iv = build_section_ctr_iv(&upper, 0);

        let mut ivfc_r = File::open(&ivfc_tmp_p)?;
        let mut chunk = vec![0u8; 4 * 1024 * 1024];
        let mut rel = 0u64;
        loop {
            let n = ivfc_r.read(&mut chunk)?;
            if n == 0 { break; }
            if encrypt_sections {
                apply_aes_ctr_at(&content_key, &base_iv, sec_start_abs + rel, &mut chunk[..n]);
            }
            out_f.write_all(&chunk[..n])?;
            rel += n as u64;
        }
        let pad = align_up(rel, 0x200) - rel;
        if pad > 0 { out_f.write_all(&vec![0u8; pad as usize])?; rel += pad; }
        let end_sector = cur_sector + (rel / 0x200) as u32;
        hdr[0x240 + sec_idx * 16..0x244 + sec_idx * 16].copy_from_slice(&cur_sector.to_le_bytes());
        hdr[0x244 + sec_idx * 16..0x248 + sec_idx * 16].copy_from_slice(&end_sector.to_le_bytes());
        hdr[0x248 + sec_idx * 16..0x24C + sec_idx * 16].copy_from_slice(&1u32.to_le_bytes());
        hdr[0x400 + sec_idx * 0x200..0x600 + sec_idx * 0x200].copy_from_slice(&fs_hdr);
        let fh_sha: [u8; 32] = Sha256::digest(&fs_hdr).into();
        hdr[0x280 + sec_idx * 0x20..0x2A0 + sec_idx * 0x20].copy_from_slice(&fh_sha);

        let total_size = (end_sector as u64) * 0x200;
        hdr[0x208..0x210].copy_from_slice(&total_size.to_le_bytes());
        let enc_hdr = NcaHeader::encrypt_raw(&hdr, hk)?;
        out_f.seek(SeekFrom::Start(0))?;
        out_f.write_all(&enc_hdr)?;
        out_f.flush()?;
        drop(out_f);

        // Hash final NCA
        let mut h = Sha256::new();
        let mut hr = File::open(out_nca_path)?;
        loop {
            let n = hr.read(&mut chunk)?;
            if n == 0 { break; }
            h.update(&chunk[..n]);
        }
        let sha256: [u8; 32] = h.finalize().into();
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
        let mut ctrl_icon = None;
        let mut title_id = 0u64;
        let mut key_gen = 1u8;

        for (name, est) in &base_entries {
            let Some(ns) = materialize_nca_if_ncz(name, est.clone(), &hp_tmp) else { continue; };
            if let Ok(nca) = OpenedNca::open(ns, &eff_keys) {
                if nca.header.content_type == NcaContentType::Program && base_prog.is_none() {
                    title_id = nca.header.title_id;
                    key_gen = nca.header.key_generation().max(1);
                    base_prog = Some(nca);
                } else if nca.header.content_type == NcaContentType::Control && ctrl_nacp.is_none() {
                    if let Ok(rfs) = nca.open_romfs(0, None) {
                        ctrl_nacp = rfs.read_file_by_path("control.nacp").ok();
                        if let Ok(list) = rfs.list_files() {
                            if let Some(ic) = list.iter().find(|f| f.path.to_ascii_lowercase().ends_with(".dat")) {
                                ctrl_icon = rfs.open_file(ic).read_vec(0, ic.size as usize).ok();
                            }
                        }
                    }
                }
            }
        }

        let mut active_prog = base_prog.as_ref().ok_or_else(|| anyhow!("Base Program NCA not found"))?;
        let mut upd_holder: Option<OpenedNca> = None;
        for up in update_paths {
            let up_entries = open_container_entries_for_hp(up)?;
            let up_keys = crate::hac::ticket::harvest_tickets_into_keys(&up_entries, &eff_keys);
            for (name, est) in &up_entries {
                let Some(ns) = materialize_nca_if_ncz(name, est.clone(), &hp_tmp) else { continue; };
                if let Ok(nca) = OpenedNca::open(ns, &up_keys) {
                    if nca.header.content_type == NcaContentType::Program {
                        key_gen = key_gen.max(nca.header.key_generation());
                        upd_holder = Some(nca);
                    } else if nca.header.content_type == NcaContentType::Control {
                        if let Ok(rfs) = nca.open_romfs(0, None) {
                            if let Ok(n) = rfs.read_file_by_path("control.nacp") { ctrl_nacp = Some(n); }
                        }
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

        // Apply explicit mod directories (RomFS/ExeFS + IPS/BPS/.pchtxt)
        for md in mod_dirs {
            if opts.optimize_mods {
                let _ = crate::services::graphics_patch::optimize_mod_directory(md, true);
            }
            let rdir = md.join("romfs");
            let edir = md.join("exefs");
            if rdir.is_dir() {
                for (k, v) in crate::hac::romfs::collect_dir_for_romfs(&rdir)? {
                    if should_keep_romfs_path(&k, opts.keep_languages) {
                        romfs_map.insert(k, v);
                    }
                }
            }
            if edir.is_dir() {
                for e in walkdir::WalkDir::new(&edir).into_iter().filter_map(|x| x.ok()) {
                    if !e.file_type().is_file() { continue; }
                    let fname = e.file_name().to_string_lossy().to_string();
                    let low = fname.to_ascii_lowercase();
                    if low.ends_with(".ips") {
                        if let (Some(main_buf), Ok(pbytes)) = (exefs_map.get_mut("main"), fs::read(e.path())) {
                            let _ = crate::services::graphics_patch::apply_ips_patch(main_buf, &pbytes);
                        }
                    } else if low.ends_with(".bps") {
                        if let (Some(main_buf), Ok(pbytes)) = (exefs_map.get("main"), fs::read(e.path())) {
                            if let Ok(patched) = crate::services::graphics_patch::apply_bps_patch(main_buf, &pbytes) {
                                exefs_map.insert("main".into(), patched);
                            }
                        }
                    } else if low.ends_with(".pchtxt") {
                        if let (Some(main_buf), Ok(ptxt)) = (exefs_map.get_mut("main"), fs::read_to_string(e.path())) {
                            let _ = crate::services::graphics_patch::apply_pchtxt_patch(main_buf, &ptxt);
                        }
                    } else if let Ok(data) = fs::read(e.path()) {
                        exefs_map.insert(fname, data);
                    }
                }
            }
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
        let ctrl = pack_control_nca(title_id, key_gen, nacp, ctrl_icon, &eff_keys)?;
        let records = vec![
            CnmtContentRecord { hash: prog_sha, nca_id: prog_id, size: prog_size, content_type: CONTENT_PROGRAM, id_offset: 0 },
            CnmtContentRecord { hash: ctrl.sha256, nca_id: ctrl.nca_id, size: ctrl.size, content_type: CONTENT_CONTROL, id_offset: 0 },
        ];
        let cnmt = CnmtFile {
            title_id,
            version: 0,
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

        let sources = vec![
            Pfs0WriteSource::Storage(prog_fname, prog_st),
            Pfs0WriteSource::Bytes(ctrl.file_name, ctrl.bytes),
            Pfs0WriteSource::Bytes(meta.file_name, meta.bytes),
        ];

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
            let mut f = File::create(output_path)?;
            if fmt == "xci" { write_xci_to_writer(&mut f, &sources, None)?; }
            else { write_pfs0_to_writer(&mut f, &sources, None)?; }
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
}

/// Renders a crisp high-contrast corner/bottom-ribbon badge onto an icon image (pure Rust, zero external fonts).
pub fn overlay_badge_on_image(bytes: &[u8], badge_text: &str, corner: &str, resize_256_jpeg: bool) -> Result<Vec<u8>> {
    use image::{ImageFormat, Rgba, RgbaImage};
    let img = image::load_from_memory(bytes)?;
    let mut rgba: RgbaImage = if resize_256_jpeg {
        img.resize_exact(256, 256, image::imageops::FilterType::Lanczos3).to_rgba8()
    } else {
        img.to_rgba8()
    };
    let text = badge_text.trim().to_ascii_uppercase();
    if !text.is_empty() {
        let (w, h) = rgba.dimensions();
        let scale: u32 = if w >= 200 { 2 } else { 1 };
        let char_w = 6 * scale;
        let char_h = 7 * scale;
        let pad_x = 6 * scale;
        let pad_y = 4 * scale;
        let tw = (text.len() as u32) * char_w;
        let th = char_h;
        let bw = (tw + pad_x * 2).min(w);
        let bh = (th + pad_y * 2).min(h);
        let (bx, by, rect_w) = match corner {
            "tl" => (4 * scale, 4 * scale, bw),
            "tr" => (w.saturating_sub(bw + 4 * scale), 4 * scale, bw),
            "bl" => (4 * scale, h.saturating_sub(bh + 4 * scale), bw),
            "bottom" => (0, h.saturating_sub(bh), w),
            _ => (w.saturating_sub(bw + 4 * scale), h.saturating_sub(bh + 4 * scale), bw),
        };
        let bg = if text.contains("RUS") {
            Rgba([22, 163, 74, 232])
        } else if text.contains("60") {
            Rgba([14, 165, 233, 232])
        } else if text.contains("DLC") {
            Rgba([139, 92, 246, 232])
        } else {
            Rgba([245, 158, 11, 235])
        };
        let border = Rgba([255, 255, 255, 210]);
        for y in by..(by + bh).min(h) {
            for x in bx..(bx + rect_w).min(w) {
                let is_border = corner != "bottom" && (x == bx || x + 1 == bx + rect_w || y == by || y + 1 == by + bh);
                let dst = rgba.get_pixel_mut(x, y);
                let src = if is_border { border } else { bg };
                let a = src[3] as f32 / 255.0;
                for c in 0..3 {
                    dst[c] = (src[c] as f32 * a + dst[c] as f32 * (1.0 - a)) as u8;
                }
                dst[3] = 255;
            }
        }
        let tx = bx + (rect_w.saturating_sub(tw)) / 2;
        let ty = by + (bh.saturating_sub(th)) / 2;
        for (idx, ch) in text.chars().enumerate() {
            let glyph = bitmap_glyph_5x7(ch);
            for row in 0..7 {
                let bits = glyph[row];
                for col in 0..5 {
                    if (bits & (1 << (4 - col))) != 0 {
                        for sy in 0..scale {
                            for sx in 0..scale {
                                let px = tx + (idx as u32) * char_w + col * scale + sx;
                                let py = ty + (row as u32) * scale + sy;
                                if px < w && py < h {
                                    rgba.put_pixel(px, py, Rgba([255, 255, 255, 255]));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    let mut out = Vec::new();
    let dyn_img = image::DynamicImage::ImageRgba8(rgba);
    if resize_256_jpeg {
        dyn_img.to_rgb8().write_to(&mut std::io::Cursor::new(&mut out), ImageFormat::Jpeg)?;
    } else {
        dyn_img.write_to(&mut std::io::Cursor::new(&mut out), ImageFormat::Png)?;
    }
    Ok(out)
}

fn bitmap_glyph_5x7(ch: char) -> [u8; 7] {
    match ch {
        'A' => [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'B' => [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E],
        'C' => [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],
        'D' => [0x1C, 0x12, 0x11, 0x11, 0x11, 0x12, 0x1C],
        'E' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F],
        'F' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10],
        'G' => [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0F],
        'H' => [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'I' => [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
        'J' => [0x07, 0x02, 0x02, 0x02, 0x12, 0x12, 0x0C],
        'K' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
        'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F],
        'M' => [0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11],
        'N' => [0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0x11],
        'O' => [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'P' => [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10],
        'Q' => [0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D],
        'R' => [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11],
        'S' => [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E],
        'T' => [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        'U' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'V' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04],
        'W' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x1B, 0x11],
        'X' => [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11],
        'Y' => [0x11, 0x11, 0x0A, 0x04, 0x04, 0x04, 0x04],
        'Z' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F],
        '0' => [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E],
        '1' => [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E],
        '2' => [0x0E, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1F],
        '3' => [0x1F, 0x02, 0x04, 0x02, 0x01, 0x11, 0x0E],
        '4' => [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02],
        '5' => [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E],
        '6' => [0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E],
        '7' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
        '8' => [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E],
        '9' => [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C],
        '+' => [0x00, 0x04, 0x04, 0x1F, 0x04, 0x04, 0x00],
        '-' => [0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00],
        '[' => [0x0E, 0x08, 0x08, 0x08, 0x08, 0x08, 0x0E],
        ']' => [0x0E, 0x02, 0x02, 0x02, 0x02, 0x02, 0x0E],
        '.' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x0C, 0x0C],
        _ => [0x00; 7],
    }
}
