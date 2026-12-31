//! Native Rust Nintendo Switch 2 NUP v1.0 container engine (NUP\x01, TOC\x01, SHA-256 dedup, Zstd, TLV metadata).
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use anyhow::{anyhow, Result};
use sha2::{Digest, Sha256};

use crate::hac::nacp::NacpInfo;
use crate::hac::storage::{FileStorage, VirtualStorage};
use crate::hac::{align_up, read_u16_le, read_u32_le, read_u64_le};

pub const NUP_MAGIC: &[u8; 4] = b"NUP\x01";
pub const TOC_MAGIC: &[u8; 4] = b"TOC\x01";
pub const NUP_HEADER_SIZE: u64 = 0x80;

pub const TLV_NPDM: u32 = 1;
pub const TLV_NACP: u32 = 2;
pub const TLV_ICON: u32 = 3;
pub const TLV_DISPLAY_VERSION: u32 = 4;
pub const TLV_TITLE: u32 = 5;
pub const TLV_PUBLISHER: u32 = 6;
pub const TLV_BUILD_ID: u32 = 7;
pub const TLV_TITLE_ALT: u32 = 8;

#[derive(Debug, Clone)]
pub struct NupPackageInfo {
    pub title_id: u64,
    pub version: u32,
    pub pkg_type: u32, // 0 = Base, 1 = Update, 2 = DLC
    pub title: String,
    pub publisher: String,
    pub display_version: String,
    pub build_id: String,
    pub icon: Option<Vec<u8>>,
    pub nacp: Option<Vec<u8>>,
    pub npdm: Option<Vec<u8>>,
    pub root_dir_idx: u32,
}

#[derive(Debug, Clone)]
pub struct NupFileRecord {
    pub name: String,
    pub rel_path: String,
    pub data_offset: u64,
    pub stored_size: u64,
    pub raw_size: u64,
    pub codec: u8, // 0 = raw, 1 = zstd
    pub sha256: [u8; 32],
}

#[derive(Debug, Clone)]
pub struct NupContainerInfo {
    pub file_size: u64,
    pub toc_offset: u64,
    pub toc_size: u64,
    pub blob_offset: u64,
    pub packages: Vec<NupPackageInfo>,
    pub files: Vec<NupFileRecord>,
    pub toc_hash_valid: bool,
}

pub fn inspect_nup(path: &Path) -> Result<NupContainerInfo> {
    let st: Arc<dyn VirtualStorage> = Arc::new(FileStorage::open(path)?);
    inspect_nup_storage(st.as_ref())
}

pub fn inspect_nup_storage(st: &dyn VirtualStorage) -> Result<NupContainerInfo> {
    if st.size() < NUP_HEADER_SIZE {
        return Err(anyhow!("NUP file too small"));
    }
    let hdr = st.read_vec(0, NUP_HEADER_SIZE as usize)?;
    if &hdr[0..4] != NUP_MAGIC {
        return Err(anyhow!("Invalid NUP magic"));
    }
    let _hdr_sz = read_u16_le(&hdr, 4);
    let _ver = read_u16_le(&hdr, 6);
    let toc_off = read_u64_le(&hdr, 8);
    let toc_sz = read_u64_le(&hdr, 16);
    let mut expected_toc_sha = [0u8; 32];
    expected_toc_sha.copy_from_slice(&hdr[24..56]);
    let blob_off = read_u64_le(&hdr, 56);
    let file_sz = read_u64_le(&hdr, 64);

    let toc_end = toc_off
        .checked_add(toc_sz)
        .ok_or_else(|| anyhow!("NUP TOC offset overflow"))?;
    if toc_end > st.size() {
        return Err(anyhow!("NUP TOC exceeds file bounds"));
    }
    let toc_sz_usize = usize::try_from(toc_sz).map_err(|_| anyhow!("NUP TOC exceeds addressable size"))?;
    let toc = st.read_vec(toc_off, toc_sz_usize)?;
    let got_sha: [u8; 32] = Sha256::digest(&toc).into();
    let toc_hash_valid = got_sha == expected_toc_sha;

    if toc.len() < 0x30 || &toc[0..4] != TOC_MAGIC {
        return Err(anyhow!("Invalid NUP TOC magic"));
    }
    let pkg_cnt = read_u32_le(&toc, 4) as usize;
    let dir_cnt = usize::try_from(read_u64_le(&toc, 8)).unwrap_or(usize::MAX);
    let file_cnt = usize::try_from(read_u64_le(&toc, 16)).unwrap_or(usize::MAX);
    let str_pool_off = usize::try_from(read_u64_le(&toc, 24))
        .map_err(|_| anyhow!("NUP string pool offset overflow"))?;
    let str_pool_sz = usize::try_from(read_u64_le(&toc, 32))
        .map_err(|_| anyhow!("NUP string pool size overflow"))?;
    let str_pool_end = str_pool_off.saturating_add(str_pool_sz).min(toc.len());

    let read_str = |off: u32, len: u32| -> String {
        let Some(s) = str_pool_off.checked_add(off as usize) else {
            return String::new();
        };
        if s >= str_pool_end {
            return String::new();
        }
        let e = s.saturating_add(len as usize).min(str_pool_end);
        String::from_utf8_lossy(&toc[s..e]).trim_end_matches('\0').to_string()
    };

    let mut pos = 0x30usize;
    let mut packages = Vec::with_capacity(pkg_cnt.min(toc.len() / 0x40));
    for _ in 0..pkg_cnt {
        let Some(next_pos) = pos.checked_add(0x40) else { break; };
        if next_pos > toc.len() {
            break;
        }
        let p = &toc[pos..next_pos];
        let title_id = read_u64_le(p, 0x00);
        let version = read_u32_le(p, 0x08);
        let pkg_type = read_u32_le(p, 0x0C);
        let root_dir_idx = read_u32_le(p, 0x10);
        let tlv_off = read_u32_le(p, 0x14) as usize;
        let tlv_sz = read_u32_le(p, 0x18) as usize;
        pos = next_pos;

        let mut pkg = NupPackageInfo {
            title_id,
            version,
            pkg_type,
            title: String::new(),
            publisher: String::new(),
            display_version: String::new(),
            build_id: String::new(),
            icon: None,
            nacp: None,
            npdm: None,
            root_dir_idx,
        };

        // Parse package TLVs inside string/metadata pool if present
        if tlv_sz > 0 {
            if let Some(tend) = tlv_off.checked_add(tlv_sz) {
                if tend <= toc.len() {
                    let mut tp = tlv_off;
                    while let Some(hdr_end) = tp.checked_add(8) {
                        if hdr_end > tend {
                            break;
                        }
                        let tag = read_u32_le(&toc, tp);
                        let len = read_u32_le(&toc, tp + 4) as usize;
                        tp = hdr_end;
                        let Some(val_end) = tp.checked_add(len) else { break; };
                        if val_end > tend {
                            break;
                        }
                        let val = &toc[tp..val_end];
                        tp = val_end;
                        match tag {
                            TLV_NPDM => pkg.npdm = Some(val.to_vec()),
                            TLV_NACP => {
                                pkg.nacp = Some(val.to_vec());
                                if let Ok(n) = NacpInfo::parse(val) {
                                    if pkg.title.is_empty() { pkg.title = n.primary_title().to_string(); }
                                    if pkg.publisher.is_empty() { pkg.publisher = n.primary_publisher().to_string(); }
                                    if pkg.display_version.is_empty() { pkg.display_version = n.display_version; }
                                }
                            }
                            TLV_ICON => pkg.icon = Some(val.to_vec()),
                            TLV_DISPLAY_VERSION => pkg.display_version = String::from_utf8_lossy(val).trim_end_matches('\0').to_string(),
                            TLV_TITLE | TLV_TITLE_ALT => {
                                if pkg.title.is_empty() {
                                    pkg.title = String::from_utf8_lossy(val).trim_end_matches('\0').to_string();
                                }
                            }
                            TLV_PUBLISHER => pkg.publisher = String::from_utf8_lossy(val).trim_end_matches('\0').to_string(),
                            TLV_BUILD_ID => pkg.build_id = String::from_utf8_lossy(val).trim_end_matches('\0').to_string(),
                            _ => {}
                        }
                    }
                }
            }
        }
        packages.push(pkg);
    }

    // Parse dirs (0x18 each)
    let mut dirs = Vec::with_capacity(dir_cnt.min(toc.len() / 0x18));
    for _ in 0..dir_cnt {
        let Some(next_pos) = pos.checked_add(0x18) else { break; };
        if next_pos > toc.len() {
            break;
        }
        let d = &toc[pos..next_pos];
        let name = read_str(read_u32_le(d, 0), read_u32_le(d, 4));
        let _child_off = read_u32_le(d, 8);
        let _child_cnt = read_u32_le(d, 12);
        dirs.push(name);
        pos = next_pos;
    }

    // Parse files (0x50 each)
    let mut files = Vec::with_capacity(file_cnt.min(toc.len() / 0x50));
    for _ in 0..file_cnt {
        let Some(next_pos) = pos.checked_add(0x50) else { break; };
        if next_pos > toc.len() {
            break;
        }
        let f = &toc[pos..next_pos];
        let name_off = read_u32_le(f, 0);
        let name_len = read_u32_le(f, 4);
        let data_offset = read_u64_le(f, 8);
        let stored_size = read_u64_le(f, 16);
        let raw_size = read_u64_le(f, 24);
        let codec = f[32];
        let mut sha256 = [0u8; 32];
        sha256.copy_from_slice(&f[40..72]);
        let name = read_str(name_off, name_len);
        files.push(NupFileRecord {
            rel_path: name.clone(),
            name,
            data_offset,
            stored_size,
            raw_size,
            codec,
            sha256,
        });
        pos = next_pos;
    }

    Ok(NupContainerInfo {
        file_size: file_sz.max(st.size()),
        toc_offset: toc_off,
        toc_size: toc_sz,
        blob_offset: blob_off,
        packages,
        files,
        toc_hash_valid,
    })
}

#[derive(Debug, Clone)]
pub struct NupPackageInput {
    pub root_dir: std::path::PathBuf,
    pub rel_prefix: String,
    pub title_id: u64,
    pub version: u32,
    pub pkg_type: u32, // 0 = Base, 1 = Update, 2 = DLC
    pub title: String,
    pub publisher: String,
    pub display_version: String,
    pub icon_bytes: Option<Vec<u8>>,
}

/// Packs one or more Switch 2 packages (Base + Updates + DLCs) into a single deduplicated
/// Zstd-compressed NUP v1.0 container with per-package TLV metadata and TOC SHA-256 verification.
pub fn pack_multi_packages_to_nup(
    packages: &[NupPackageInput],
    output_path: &Path,
    zstd_level: i32,
) -> Result<NupContainerInfo> {
    if packages.is_empty() {
        return Err(anyhow!("No packages provided for NUP packing"));
    }
    let mut file_list: Vec<(String, std::path::PathBuf)> = Vec::new();
    for pkg in packages {
        if !pkg.root_dir.is_dir() {
            continue;
        }
        let pref = pkg.rel_prefix.trim_matches('/').to_string();
        for entry in walkdir::WalkDir::new(&pkg.root_dir).into_iter().filter_map(|e| e.ok()) {
            if entry.file_type().is_file() {
                let rel = entry.path().strip_prefix(&pkg.root_dir)?.to_string_lossy().replace('\\', "/");
                let full_rel = if pref.is_empty() { rel } else { format!("{pref}/{rel}") };
                file_list.push((full_rel, entry.path().to_path_buf()));
            }
        }
    }
    file_list.sort_by(|a, b| a.0.cmp(&b.0));

    let push_tlv = |buf: &mut Vec<u8>, tag: u32, data: &[u8]| {
        buf.extend_from_slice(&tag.to_le_bytes());
        buf.extend_from_slice(&(data.len() as u32).to_le_bytes());
        buf.extend_from_slice(data);
    };

    // Build per-package TLV blocks (enriching from control/control.nacp and exefs/main.npdm if present)
    let mut pkg_tlvs: Vec<Vec<u8>> = Vec::with_capacity(packages.len());
    for pkg in packages {
        let mut tlv = Vec::new();
        let mut title = pkg.title.clone();
        let mut publisher = pkg.publisher.clone();
        let mut display_ver = pkg.display_version.clone();
        let mut icon = pkg.icon_bytes.clone();

        let nacp_candidates = [
            pkg.root_dir.join("control").join("control.nacp"),
            pkg.root_dir.join("basedata").join("control").join("control.nacp"),
        ];
        if let Some(nacp_p) = nacp_candidates.iter().find(|p| p.is_file()) {
            if let Ok(nacp_raw) = fs::read(nacp_p) {
                if let Ok(info) = NacpInfo::parse(&nacp_raw) {
                    if title.is_empty() { title = info.primary_title().to_string(); }
                    if publisher.is_empty() { publisher = info.primary_publisher().to_string(); }
                    if display_ver.is_empty() { display_ver = info.display_version; }
                }
                push_tlv(&mut tlv, TLV_NACP, &nacp_raw);
            }
        }
        if icon.is_none() {
            for cdir in [pkg.root_dir.join("control"), pkg.root_dir.join("basedata").join("control")] {
                if let Ok(rd) = fs::read_dir(cdir) {
                    for e in rd.filter_map(|x| x.ok()) {
                        let nm = e.file_name().to_string_lossy().to_ascii_lowercase();
                        if nm.starts_with("icon_") && nm.ends_with(".dat") {
                            if let Ok(b) = fs::read(e.path()) {
                                if b.len() > 64 {
                                    icon = Some(b);
                                    break;
                                }
                            }
                        }
                    }
                }
                if icon.is_some() { break; }
            }
        }
        let npdm_p = pkg.root_dir.join("exefs").join("main.npdm");
        if npdm_p.is_file() {
            if let Ok(npdm) = fs::read(&npdm_p) {
                push_tlv(&mut tlv, TLV_NPDM, &npdm);
            }
        }
        if !title.is_empty() { push_tlv(&mut tlv, TLV_TITLE, title.as_bytes()); }
        if !publisher.is_empty() { push_tlv(&mut tlv, TLV_PUBLISHER, publisher.as_bytes()); }
        if !display_ver.is_empty() { push_tlv(&mut tlv, TLV_DISPLAY_VERSION, display_ver.as_bytes()); }
        if let Some(ref ic) = icon { push_tlv(&mut tlv, TLV_ICON, ic); }
        pkg_tlvs.push(tlv);
    }

    // Deduplicate file payloads by SHA-256 into temporary blob file
    let tmp_blob = output_path.with_extension(format!("nup.blob.{}.tmp", rand::random::<u32>()));
    if let Some(p) = output_path.parent() {
        fs::create_dir_all(p)?;
    }
    let mut blob_f = BufWriter::new(File::create(&tmp_blob)?);
    let mut dedup: HashMap<[u8; 32], (u64, u64, u8)> = HashMap::new();
    let mut str_pool: Vec<u8> = Vec::new();
    let mut file_recs: Vec<(u32, u32, u64, u64, u64, u8, [u8; 32])> = Vec::with_capacity(file_list.len());
    let mut blob_cursor = 0u64;

    const STREAM_THRESHOLD: u64 = 64 * 1024 * 1024;
    let mut copy_buf = vec![0u8; 256 * 1024];
    for (rel, fp) in &file_list {
        let f_len = fs::metadata(fp)?.len();
        let (sha, data_off, stored_sz, codec) = if f_len > STREAM_THRESHOLD {
            let mut rf = File::open(fp)?;
            let mut h = Sha256::new();
            loop {
                let n = rf.read(&mut copy_buf)?;
                if n == 0 { break; }
                h.update(&copy_buf[..n]);
            }
            let digest: [u8; 32] = h.finalize().into();
            let (off, ssz, cdc) = if let Some(&existing) = dedup.get(&digest) {
                existing
            } else {
                rf.seek(SeekFrom::Start(0))?;
                let off = blob_cursor;
                let mut written = 0u64;
                loop {
                    let n = rf.read(&mut copy_buf)?;
                    if n == 0 { break; }
                    blob_f.write_all(&copy_buf[..n])?;
                    written += n as u64;
                }
                blob_cursor += written;
                let tuple = (off, written, 0u8);
                dedup.insert(digest, tuple);
                tuple
            };
            (digest, off, ssz, cdc)
        } else {
            let raw = fs::read(fp)?;
            let digest: [u8; 32] = Sha256::digest(&raw).into();
            let (off, ssz, cdc) = if let Some(&existing) = dedup.get(&digest) {
                existing
            } else {
                let comp = if raw.len() > 256 && zstd_level > 0 {
                    zstd::bulk::compress(&raw, zstd_level).ok().filter(|c| c.len() < raw.len())
                } else {
                    None
                };
                let (payload, cdc) = match comp {
                    Some(c) => (c, 1u8),
                    None => (raw, 0u8),
                };
                let off = blob_cursor;
                blob_f.write_all(&payload)?;
                blob_cursor += payload.len() as u64;
                let tuple = (off, payload.len() as u64, cdc);
                dedup.insert(digest, tuple);
                tuple
            };
            (digest, off, ssz, cdc)
        };
        let n_off = str_pool.len() as u32;
        str_pool.extend_from_slice(rel.as_bytes());
        file_recs.push((n_off, rel.len() as u32, data_off, stored_sz, f_len, codec, sha));
    }
    blob_f.flush()?;
    drop(blob_f);

    // Assemble TOC: 0x30 hdr + 0x40*pkgs + 0x50*files + concatenated_tlvs + str_pool
    let tlv_base_off = 0x30 + packages.len() * 0x40 + file_recs.len() * 0x50;
    let total_tlv_len: usize = pkg_tlvs.iter().map(|v| v.len()).sum();
    let str_pool_off = tlv_base_off + total_tlv_len;
    let mut toc = Vec::with_capacity(str_pool_off + str_pool.len());
    toc.extend_from_slice(TOC_MAGIC);
    toc.extend_from_slice(&(packages.len() as u32).to_le_bytes());
    toc.extend_from_slice(&0u64.to_le_bytes()); // dir_cnt
    toc.extend_from_slice(&(file_recs.len() as u64).to_le_bytes());
    toc.extend_from_slice(&(str_pool_off as u64).to_le_bytes());
    toc.extend_from_slice(&(str_pool.len() as u64).to_le_bytes());
    toc.extend_from_slice(&0u64.to_le_bytes());

    let mut tlv_cursor = tlv_base_off;
    for (pkg, tlv) in packages.iter().zip(pkg_tlvs.iter()) {
        let mut rec = [0u8; 0x40];
        rec[0x00..0x08].copy_from_slice(&pkg.title_id.to_le_bytes());
        rec[0x08..0x0C].copy_from_slice(&pkg.version.to_le_bytes());
        rec[0x0C..0x10].copy_from_slice(&pkg.pkg_type.to_le_bytes());
        rec[0x14..0x18].copy_from_slice(&(tlv_cursor as u32).to_le_bytes());
        rec[0x18..0x1C].copy_from_slice(&(tlv.len() as u32).to_le_bytes());
        toc.extend_from_slice(&rec);
        tlv_cursor += tlv.len();
    }

    for (n_off, n_len, d_off, s_sz, r_sz, codec, sha) in file_recs {
        let mut fe = [0u8; 0x50];
        fe[0..4].copy_from_slice(&n_off.to_le_bytes());
        fe[4..8].copy_from_slice(&n_len.to_le_bytes());
        fe[8..16].copy_from_slice(&d_off.to_le_bytes());
        fe[16..24].copy_from_slice(&s_sz.to_le_bytes());
        fe[24..32].copy_from_slice(&r_sz.to_le_bytes());
        fe[32] = codec;
        fe[40..72].copy_from_slice(&sha);
        toc.extend_from_slice(&fe);
    }
    for tlv in &pkg_tlvs {
        toc.extend_from_slice(tlv);
    }
    toc.extend_from_slice(&str_pool);

    let toc_sha: [u8; 32] = Sha256::digest(&toc).into();
    let blob_off = align_up(NUP_HEADER_SIZE + toc.len() as u64, 16);
    let total_sz = blob_off + blob_cursor;

    let mut hdr = [0u8; NUP_HEADER_SIZE as usize];
    hdr[0..4].copy_from_slice(NUP_MAGIC);
    hdr[4..6].copy_from_slice(&(NUP_HEADER_SIZE as u16).to_le_bytes());
    hdr[6..8].copy_from_slice(&1u16.to_le_bytes());
    hdr[8..16].copy_from_slice(&NUP_HEADER_SIZE.to_le_bytes());
    hdr[16..24].copy_from_slice(&(toc.len() as u64).to_le_bytes());
    hdr[24..56].copy_from_slice(&toc_sha);
    hdr[56..64].copy_from_slice(&blob_off.to_le_bytes());
    hdr[64..72].copy_from_slice(&total_sz.to_le_bytes());
    hdr[72..76].copy_from_slice(&(packages.len() as u32).to_le_bytes());

    let mut out = BufWriter::new(File::create(output_path)?);
    out.write_all(&hdr)?;
    out.write_all(&toc)?;
    let pad = blob_off - (NUP_HEADER_SIZE + toc.len() as u64);
    if pad > 0 {
        out.write_all(&vec![0u8; pad as usize])?;
    }
    let mut bf = BufReader::new(File::open(&tmp_blob)?);
    std::io::copy(&mut bf, &mut out)?;
    out.flush()?;
    drop(bf);
    let _ = fs::remove_file(&tmp_blob);

    inspect_nup(output_path)
}

/// Packs a directory tree into a deduplicated Zstd-compressed Switch 2 NUP v1.0 container.
/// Automatically detects multi-package Switch dump trees (`base/`, `updates/<ver>/`, `dlc/<tid>/`,
/// or `basedata/` + `dlcdata/<tid>/`) and packs all packages into one NUP container.
pub fn pack_directory_to_nup(
    input_dir: &Path,
    output_path: &Path,
    title_id: u64,
    version: u32,
    title: &str,
    publisher: &str,
    display_version: &str,
    icon_bytes: Option<&[u8]>,
    zstd_level: i32,
) -> Result<NupContainerInfo> {
    let mut detected: Vec<NupPackageInput> = Vec::new();
    let base_sub = if input_dir.join("base").is_dir() {
        Some(("base".to_string(), input_dir.join("base")))
    } else if input_dir.join("basedata").is_dir()
        && (input_dir.join("dlcdata").is_dir() || input_dir.join("updates").is_dir())
    {
        Some(("basedata".to_string(), input_dir.join("basedata")))
    } else {
        None
    };

    if let Some((b_pref, b_dir)) = base_sub {
        detected.push(NupPackageInput {
            root_dir: b_dir,
            rel_prefix: b_pref,
            title_id,
            version,
            pkg_type: 0,
            title: title.to_string(),
            publisher: publisher.to_string(),
            display_version: display_version.to_string(),
            icon_bytes: icon_bytes.map(|b| b.to_vec()),
        });
        let upd_root = input_dir.join("updates");
        if upd_root.is_dir() {
            if let Ok(rd) = fs::read_dir(&upd_root) {
                let mut subs: Vec<std::path::PathBuf> = rd
                    .filter_map(|e| e.ok())
                    .map(|e| e.path())
                    .filter(|p| p.is_dir())
                    .collect();
                subs.sort();
                for sp in subs {
                    let uname = sp.file_name().unwrap_or_default().to_string_lossy().to_string();
                    let uver = uname.parse::<u32>().unwrap_or(65536);
                    let utid = (title_id & 0xFFFF_FFFF_FFFF_E000) | 0x800;
                    detected.push(NupPackageInput {
                        root_dir: sp,
                        rel_prefix: format!("updates/{uname}"),
                        title_id: utid,
                        version: uver,
                        pkg_type: 1,
                        title: title.to_string(),
                        publisher: publisher.to_string(),
                        display_version: uname,
                        icon_bytes: None,
                    });
                }
            }
        }
        for dlc_dir_name in ["dlc", "dlcdata"] {
            let dlc_root = input_dir.join(dlc_dir_name);
            if dlc_root.is_dir() {
                if let Ok(rd) = fs::read_dir(&dlc_root) {
                    let mut subs: Vec<std::path::PathBuf> = rd
                        .filter_map(|e| e.ok())
                        .map(|e| e.path())
                        .filter(|p| p.is_dir())
                        .collect();
                    subs.sort();
                    for (idx, sp) in subs.into_iter().enumerate() {
                        let dname = sp.file_name().unwrap_or_default().to_string_lossy().to_string();
                        let dtid = u64::from_str_radix(dname.trim_start_matches("0x"), 16)
                            .unwrap_or_else(|_| (title_id & 0xFFFF_FFFF_FFFF_E000) + 0x1001 + idx as u64);
                        detected.push(NupPackageInput {
                            root_dir: sp,
                            rel_prefix: format!("{dlc_dir_name}/{dname}"),
                            title_id: dtid,
                            version: 0,
                            pkg_type: 2,
                            title: format!("{title} DLC"),
                            publisher: publisher.to_string(),
                            display_version: String::new(),
                            icon_bytes: None,
                        });
                    }
                }
            }
        }
    }

    if detected.is_empty() {
        detected.push(NupPackageInput {
            root_dir: input_dir.to_path_buf(),
            rel_prefix: String::new(),
            title_id,
            version,
            pkg_type: 0,
            title: title.to_string(),
            publisher: publisher.to_string(),
            display_version: display_version.to_string(),
            icon_bytes: icon_bytes.map(|b| b.to_vec()),
        });
    }
    pack_multi_packages_to_nup(&detected, output_path, zstd_level)
}

fn validate_nup_rel_path(rel: &str) -> Result<PathBuf> {
    if rel.is_empty() || rel.contains('\0') {
        return Err(anyhow!("Empty or NUL NUP entry path"));
    }
    if rel.starts_with('/') || rel.starts_with('\\') {
        return Err(anyhow!("Absolute NUP entry path rejected: {rel}"));
    }
    if rel.as_bytes().get(1) == Some(&b':') {
        return Err(anyhow!("Drive-prefixed NUP entry path rejected: {rel}"));
    }
    let p = Path::new(rel);
    if p.is_absolute() {
        return Err(anyhow!("Absolute NUP entry path rejected: {rel}"));
    }
    for comp in p.components() {
        match comp {
            Component::Normal(_) => {}
            Component::Prefix(_)
            | Component::RootDir
            | Component::ParentDir
            | Component::CurDir => {
                return Err(anyhow!("Unsafe NUP entry path component rejected: {rel}"));
            }
        }
    }
    let mut clean = PathBuf::new();
    for seg in rel.split(['/', '\\']) {
        if seg.is_empty() || seg == "." || seg == ".." || seg.contains(':') {
            return Err(anyhow!("Unsafe NUP entry path segment rejected: {rel}"));
        }
        clean.push(seg);
    }
    if clean.as_os_str().is_empty() {
        return Err(anyhow!("Empty NUP entry path after sanitization: {rel}"));
    }
    Ok(clean)
}

/// Extracts all files from a NUP v1.0 container to `dest_dir`.
pub fn extract_nup(nup_path: &Path, dest_dir: &Path) -> Result<usize> {
    let info = inspect_nup(nup_path)?;
    if !info.toc_hash_valid {
        return Err(anyhow!("NUP Table of Contents SHA-256 verification failed (tampered container)"));
    }
    let mut f = File::open(nup_path)?;
    let mut count = 0usize;
    for rec in &info.files {
        let clean_rel = validate_nup_rel_path(&rec.rel_path)?;
        let target = dest_dir.join(&clean_rel);
        if let Some(p) = target.parent() {
            fs::create_dir_all(p)?;
        }
        let abs_off = info
            .blob_offset
            .checked_add(rec.data_offset)
            .ok_or_else(|| anyhow!("NUP entry offset overflow: {}", rec.rel_path))?;
        let data_end = abs_off
            .checked_add(rec.stored_size)
            .ok_or_else(|| anyhow!("NUP entry size overflow: {}", rec.rel_path))?;
        if data_end > info.file_size {
            return Err(anyhow!("NUP entry exceeds container bounds: {}", rec.rel_path));
        }

        f.seek(SeekFrom::Start(abs_off))?;
        struct ShaWriter<W: Write> { inner: W, hasher: Sha256 }
        impl<W: Write> Write for ShaWriter<W> {
            fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
                let n = self.inner.write(buf)?;
                self.hasher.update(&buf[..n]);
                Ok(n)
            }
            fn flush(&mut self) -> std::io::Result<()> { self.inner.flush() }
        }
        let mut limited = BufReader::new((&mut f).take(rec.stored_size));
        let mut out_w = ShaWriter { inner: BufWriter::new(File::create(&target)?), hasher: Sha256::new() };
        if rec.codec == 1 {
            let dec = zstd::stream::read::Decoder::new(limited)?;
            let written = std::io::copy(&mut dec.take(rec.raw_size), &mut out_w)?;
            if written != rec.raw_size {
                let _ = fs::remove_file(&target);
                return Err(anyhow!(
                    "NUP Zstd entry size mismatch for {} (expected {}, got {})",
                    rec.rel_path,
                    rec.raw_size,
                    written
                ));
            }
        } else {
            let written = std::io::copy(&mut limited, &mut out_w)?;
            if written != rec.stored_size {
                let _ = fs::remove_file(&target);
                return Err(anyhow!(
                    "NUP raw entry size mismatch for {} (expected {}, got {})",
                    rec.rel_path,
                    rec.stored_size,
                    written
                ));
            }
        }
        out_w.flush()?;
        let actual_sha: [u8; 32] = out_w.hasher.finalize().into();
        if rec.sha256.iter().all(|&b| b == 0) {
            let _ = fs::remove_file(&target);
            return Err(anyhow!("NUP entry missing SHA-256 digest for {}", rec.rel_path));
        }
        if actual_sha != rec.sha256 {
            let _ = fs::remove_file(&target);
            return Err(anyhow!("NUP SHA-256 verification failed for {}", rec.rel_path));
        }
        count += 1;
    }
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nup_pack_inspect_extract_dedup_roundtrip() {
        let base = std::env::temp_dir().join(format!("storm_nup_test_{}", rand::random::<u32>()));
        let src = base.join("src");
        let dst = base.join("dst");
        let nup = base.join("game.nup");
        fs::create_dir_all(src.join("romfs")).unwrap();
        let data = vec![0x42u8; 4096];
        fs::write(src.join("romfs/a.bin"), &data).unwrap();
        fs::write(src.join("romfs/b.bin"), &data).unwrap(); // identical -> deduped!

        let info = pack_directory_to_nup(
            &src,
            &nup,
            0x0400_4860_24DE_C000,
            131072,
            "Ocarina Test",
            "Nintendo",
            "1.0.2",
            Some(b"ICON"),
            3,
        ).unwrap();
        assert!(info.toc_hash_valid);
        assert_eq!(info.packages.len(), 1);
        assert_eq!(info.packages[0].title, "Ocarina Test");
        assert_eq!(info.files.len(), 2);
        assert_eq!(info.files[0].data_offset, info.files[1].data_offset);

        let extracted = extract_nup(&nup, &dst).unwrap();
        assert_eq!(extracted, 2);
        assert_eq!(fs::read(dst.join("romfs/a.bin")).unwrap(), data);
        assert_eq!(fs::read(dst.join("romfs/b.bin")).unwrap(), data);

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn nup_multi_package_detects_base_updates_dlc_and_dedups() {
        let base = std::env::temp_dir().join(format!("storm_nup_multi_{}", rand::random::<u32>()));
        fs::create_dir_all(base.join("src/base/romfs")).unwrap();
        fs::create_dir_all(base.join("src/updates/65536/romfs")).unwrap();
        fs::create_dir_all(base.join("src/dlc/0400486024DED001/romfs")).unwrap();
        let payload = vec![0x77u8; 2048];
        fs::write(base.join("src/base/romfs/shared.dat"), &payload).unwrap();
        fs::write(base.join("src/updates/65536/romfs/shared.dat"), &payload).unwrap();
        fs::write(base.join("src/dlc/0400486024DED001/romfs/dlc.dat"), b"DLC_DATA").unwrap();
        let nup = base.join("multi.nup");
        let info = pack_directory_to_nup(
            &base.join("src"),
            &nup,
            0x0400_4860_24DE_C000,
            0,
            "Multi NUP",
            "STORM",
            "1.0.0",
            None,
            3,
        ).unwrap();
        assert!(info.toc_hash_valid);
        assert_eq!(info.packages.len(), 3);
        assert_eq!(info.packages[0].pkg_type, 0);
        assert_eq!(info.packages[1].pkg_type, 1);
        assert_eq!(info.packages[1].version, 65536);
        assert_eq!(info.packages[2].pkg_type, 2);
        assert_eq!(info.packages[2].title_id, 0x0400_4860_24DE_D001);
        assert_eq!(info.files.len(), 3);
        // Base & Update shared.dat must share identical blob offset
        let base_f = info.files.iter().find(|f| f.rel_path.starts_with("base/")).unwrap();
        let upd_f = info.files.iter().find(|f| f.rel_path.starts_with("updates/")).unwrap();
        assert_eq!(base_f.data_offset, upd_f.data_offset);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn nup_path_validation_rejects_traversal_and_absolute_paths() {
        assert!(validate_nup_rel_path("romfs/data.bin").is_ok());
        assert!(validate_nup_rel_path("../escape.bin").is_err());
        assert!(validate_nup_rel_path("romfs/../../escape.bin").is_err());
        assert!(validate_nup_rel_path("romfs\\..\\escape.bin").is_err());
        assert!(validate_nup_rel_path("/etc/passwd").is_err());
        assert!(validate_nup_rel_path("\\Windows\\System32").is_err());
        assert!(validate_nup_rel_path("C:\\evil.bin").is_err());
        assert!(validate_nup_rel_path("C:evil.bin").is_err());
    }

    #[test]
    fn nup_extract_rejects_tampered_toc_and_zero_sha() {
        let dir = std::env::temp_dir().join(format!("storm_nup_sec_{}", rand::random::<u32>()));
        let _ = fs::create_dir_all(&dir);
        let src_dir = dir.join("src");
        let _ = fs::create_dir_all(src_dir.join("romfs"));
        fs::write(src_dir.join("romfs/hello.bin"), b"STORM_NUP_TEST_PAYLOAD").unwrap();
        let nup_path = dir.join("test.nup");
        pack_directory_to_nup(
            &src_dir,
            &nup_path,
            0x0400_4860_24DE_C000,
            0,
            "Test",
            "STORM",
            "1.0.0",
            None,
            3,
        ).unwrap();

        // Corrupt a byte in the ToC area (offset after 0x80 header)
        let mut raw = fs::read(&nup_path).unwrap();
        let tampered_path = dir.join("tampered.nup");
        let mut bad = raw.clone();
        if bad.len() > 0x90 { bad[0x88] ^= 0xFF; }
        fs::write(&tampered_path, &bad).unwrap();
        let out_dir = dir.join("out");
        assert!(extract_nup(&tampered_path, &out_dir).is_err(), "tampered ToC must be rejected");

        // Zero out record sha256 -> must fail closed
        let info = inspect_nup(&nup_path).unwrap();
        let toc_off = info.toc_offset as usize;
        let toc_sz = info.toc_size as usize;
        if toc_off + toc_sz <= raw.len() && toc_sz >= 0x40 {
            let entry_sha_off = toc_off + 0x20;
            for b in &mut raw[entry_sha_off..entry_sha_off.saturating_add(32).min(toc_off + toc_sz)] {
                *b = 0;
            }
        }
        let zero_sha_path = dir.join("zero_sha.nup");
        fs::write(&zero_sha_path, &raw).unwrap();
        assert!(extract_nup(&zero_sha_path, &out_dir).is_err(), "corrupted/zero sha entry must be rejected");
        let _ = fs::remove_dir_all(&dir);
    }
}