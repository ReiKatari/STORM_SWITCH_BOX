//! Native Rust Nintendo Switch 2 NUP v1.0 container engine (NUP\x01, TOC\x01, SHA-256 dedup, Zstd, TLV metadata).
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;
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

    if toc_off + toc_sz > st.size() {
        return Err(anyhow!("NUP TOC exceeds file bounds"));
    }
    let toc = st.read_vec(toc_off, toc_sz as usize)?;
    let got_sha: [u8; 32] = Sha256::digest(&toc).into();
    let toc_hash_valid = got_sha == expected_toc_sha;

    if toc.len() < 0x30 || &toc[0..4] != TOC_MAGIC {
        return Err(anyhow!("Invalid NUP TOC magic"));
    }
    let pkg_cnt = read_u32_le(&toc, 4) as usize;
    let dir_cnt = read_u64_le(&toc, 8) as usize;
    let file_cnt = read_u64_le(&toc, 16) as usize;
    let str_pool_off = read_u64_le(&toc, 24) as usize;
    let str_pool_sz = read_u64_le(&toc, 32) as usize;

    let read_str = |off: u32, len: u32| -> String {
        let s = str_pool_off + off as usize;
        let e = (s + len as usize).min(str_pool_off + str_pool_sz).min(toc.len());
        if s >= e {
            return String::new();
        }
        String::from_utf8_lossy(&toc[s..e]).trim_end_matches('\0').to_string()
    };

    let mut pos = 0x30usize;
    let mut packages = Vec::with_capacity(pkg_cnt);
    for _ in 0..pkg_cnt {
        if pos + 0x40 > toc.len() {
            break;
        }
        let p = &toc[pos..pos + 0x40];
        let title_id = read_u64_le(p, 0x00);
        let version = read_u32_le(p, 0x08);
        let pkg_type = read_u32_le(p, 0x0C);
        let root_dir_idx = read_u32_le(p, 0x10);
        let tlv_off = read_u32_le(p, 0x14) as usize;
        let tlv_sz = read_u32_le(p, 0x18) as usize;
        pos += 0x40;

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
        if tlv_sz > 0 && tlv_off + tlv_sz <= toc.len() {
            let mut tp = tlv_off;
            let tend = tlv_off + tlv_sz;
            while tp + 8 <= tend {
                let tag = read_u32_le(&toc, tp);
                let len = read_u32_le(&toc, tp + 4) as usize;
                tp += 8;
                if tp + len > tend {
                    break;
                }
                let val = &toc[tp..tp + len];
                tp += len;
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
        packages.push(pkg);
    }

    // Parse dirs (0x18 each)
    let mut dirs = Vec::with_capacity(dir_cnt);
    for _ in 0..dir_cnt {
        if pos + 0x18 > toc.len() {
            break;
        }
        let d = &toc[pos..pos + 0x18];
        let name = read_str(read_u32_le(d, 0), read_u32_le(d, 4));
        let _child_off = read_u32_le(d, 8);
        let _child_cnt = read_u32_le(d, 12);
        dirs.push(name);
        pos += 0x18;
    }

    // Parse files (0x50 each)
    let mut files = Vec::with_capacity(file_cnt);
    for _ in 0..file_cnt {
        if pos + 0x50 > toc.len() {
            break;
        }
        let f = &toc[pos..pos + 0x50];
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
        pos += 0x50;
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

/// Packs a directory tree into a deduplicated Zstd-compressed Switch 2 NUP v1.0 container.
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
    let mut file_list: Vec<(String, std::path::PathBuf)> = Vec::new();
    for entry in walkdir::WalkDir::new(input_dir).into_iter().filter_map(|e| e.ok()) {
        if entry.file_type().is_file() {
            let rel = entry.path().strip_prefix(input_dir)?.to_string_lossy().replace('\\', "/");
            file_list.push((rel, entry.path().to_path_buf()));
        }
    }
    file_list.sort_by(|a, b| a.0.cmp(&b.0));

    // Build TLV block
    let mut tlv = Vec::new();
    let push_tlv = |buf: &mut Vec<u8>, tag: u32, data: &[u8]| {
        buf.extend_from_slice(&tag.to_le_bytes());
        buf.extend_from_slice(&(data.len() as u32).to_le_bytes());
        buf.extend_from_slice(data);
    };
    if !title.is_empty() { push_tlv(&mut tlv, TLV_TITLE, title.as_bytes()); }
    if !publisher.is_empty() { push_tlv(&mut tlv, TLV_PUBLISHER, publisher.as_bytes()); }
    if !display_version.is_empty() { push_tlv(&mut tlv, TLV_DISPLAY_VERSION, display_version.as_bytes()); }
    if let Some(ic) = icon_bytes { push_tlv(&mut tlv, TLV_ICON, ic); }

    // Deduplicate file payloads by SHA-256 into temporary blob file
    let tmp_blob = output_path.with_extension("nup.blob.tmp");
    if let Some(p) = output_path.parent() {
        fs::create_dir_all(p)?;
    }
    let mut blob_f = File::create(&tmp_blob)?;
    let mut dedup: HashMap<[u8; 32], (u64, u64, u8)> = HashMap::new();
    let mut str_pool: Vec<u8> = Vec::new();
    let mut file_recs: Vec<(u32, u32, u64, u64, u64, u8, [u8; 32])> = Vec::with_capacity(file_list.len());
    let mut blob_cursor = 0u64;

    for (rel, fp) in &file_list {
        let raw = fs::read(fp)?;
        let sha: [u8; 32] = Sha256::digest(&raw).into();
        let (data_off, stored_sz, codec) = if let Some(&existing) = dedup.get(&sha) {
            existing
        } else {
            let comp = if raw.len() > 256 && zstd_level > 0 {
                zstd::bulk::compress(&raw, zstd_level).ok().filter(|c| c.len() < raw.len())
            } else {
                None
            };
            let (payload, codec) = match comp {
                Some(c) => (c, 1u8),
                None => (raw.clone(), 0u8),
            };
            let off = blob_cursor;
            blob_f.write_all(&payload)?;
            blob_cursor += payload.len() as u64;
            let tuple = (off, payload.len() as u64, codec);
            dedup.insert(sha, tuple);
            tuple
        };
        let n_off = str_pool.len() as u32;
        str_pool.extend_from_slice(rel.as_bytes());
        file_recs.push((n_off, rel.len() as u32, data_off, stored_sz, raw.len() as u64, codec, sha));
    }
    blob_f.flush()?;
    drop(blob_f);

    // Assemble TOC: 0x30 hdr + 0x40 pkg + 0x50*files + tlv + str_pool
    let toc_tlv_off = 0x30 + 0x40 + file_recs.len() * 0x50;
    let str_pool_off = toc_tlv_off + tlv.len();
    let mut toc = Vec::with_capacity(str_pool_off + str_pool.len());
    toc.extend_from_slice(TOC_MAGIC);
    toc.extend_from_slice(&1u32.to_le_bytes()); // pkg_cnt
    toc.extend_from_slice(&0u64.to_le_bytes()); // dir_cnt
    toc.extend_from_slice(&(file_recs.len() as u64).to_le_bytes());
    toc.extend_from_slice(&(str_pool_off as u64).to_le_bytes());
    toc.extend_from_slice(&(str_pool.len() as u64).to_le_bytes());
    toc.extend_from_slice(&0u64.to_le_bytes());

    // NupPackage (0x40)
    let mut pkg = [0u8; 0x40];
    pkg[0x00..0x08].copy_from_slice(&title_id.to_le_bytes());
    pkg[0x08..0x0C].copy_from_slice(&version.to_le_bytes());
    pkg[0x0C..0x10].copy_from_slice(&0u32.to_le_bytes());
    pkg[0x14..0x18].copy_from_slice(&(toc_tlv_off as u32).to_le_bytes());
    pkg[0x18..0x1C].copy_from_slice(&(tlv.len() as u32).to_le_bytes());
    toc.extend_from_slice(&pkg);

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
    toc.extend_from_slice(&tlv);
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
    hdr[72..76].copy_from_slice(&1u32.to_le_bytes()); // pkg_cnt

    let mut out = File::create(output_path)?;
    out.write_all(&hdr)?;
    out.write_all(&toc)?;
    let pad = blob_off - (NUP_HEADER_SIZE + toc.len() as u64);
    if pad > 0 {
        out.write_all(&vec![0u8; pad as usize])?;
    }
    let mut bf = File::open(&tmp_blob)?;
    std::io::copy(&mut bf, &mut out)?;
    out.flush()?;
    drop(bf);
    let _ = fs::remove_file(&tmp_blob);

    inspect_nup(output_path)
}

/// Extracts all files from a NUP v1.0 container to `dest_dir`.
pub fn extract_nup(nup_path: &Path, dest_dir: &Path) -> Result<usize> {
    let info = inspect_nup(nup_path)?;
    let mut f = File::open(nup_path)?;
    let mut count = 0usize;
    for rec in &info.files {
        if rec.rel_path.contains("..") {
            continue;
        }
        let target = dest_dir.join(rec.rel_path.replace('/', std::path::MAIN_SEPARATOR_STR));
        if let Some(p) = target.parent() {
            fs::create_dir_all(p)?;
        }
        f.seek(SeekFrom::Start(info.blob_offset + rec.data_offset))?;
        let mut raw = vec![0u8; rec.stored_size as usize];
        f.read_exact(&mut raw)?;
        let out_bytes = if rec.codec == 1 {
            zstd::bulk::decompress(&raw, rec.raw_size as usize)?
        } else {
            raw
        };
        fs::write(&target, &out_bytes)?;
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
}
