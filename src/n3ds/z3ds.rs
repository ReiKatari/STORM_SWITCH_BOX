//! Z3DS v1 Seekable Zstandard compressor and decompressor (`.zcci`, `.zcxi`, `.zcia`, `.z3dsx`, `.z3ds`).
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

use anyhow::{anyhow, Result};

use crate::hac::{align_up, read_u16_le, read_u32_le, read_u64_le};

pub const Z3DS_MAGIC: &[u8; 4] = b"Z3DS";
pub const Z3DS_HEADER_SIZE: usize = 0x20;
pub const MAX_Z3DS_METADATA_SIZE: u32 = 16 * 1024 * 1024;
pub const SEEK_TABLE_MAGIC: u32 = 0x184D_2A5E;
pub const SEEK_TABLE_FOOTER_MAGIC: u32 = 0x8F92_EAB1;
pub const DEFAULT_FRAME_SIZE: usize = 256 * 1024;
pub const DEFAULT_CIA_FRAME_SIZE: usize = 32 * 1024 * 1024;

#[derive(Debug, Clone)]
pub struct Z3dsHeader {
    pub underlying_magic: [u8; 4],
    pub version: u8,
    pub metadata_size: u32,
    pub compressed_size: u64,
    pub uncompressed_size: u64,
    pub metadata: BTreeMap<String, Vec<u8>>,
}

pub fn is_z3ds_extension(ext: &str) -> bool {
    matches!(
        ext.trim_start_matches('.').to_ascii_lowercase().as_str(),
        "zcci" | "zcxi" | "zcia" | "z3dsx" | "z3ds"
    )
}

pub fn encode_z3ds_metadata(meta: &BTreeMap<String, Vec<u8>>) -> Vec<u8> {
    let mut out = vec![0x01u8]; // metadata version 1
    for (k, v) in meta {
        let kb = k.as_bytes();
        if kb.len() > 255 || v.len() > 65535 { continue; }
        out.push(0x01); // entry type = key/value
        out.push(kb.len() as u8);
        out.extend_from_slice(&(v.len() as u16).to_le_bytes());
        out.extend_from_slice(kb);
        out.extend_from_slice(v);
    }
    out.extend_from_slice(&[0u8; 4]);
    let aligned = align_up(out.len() as u64, 16) as usize;
    out.resize(aligned, 0);
    out
}

pub fn decode_z3ds_metadata(bytes: &[u8]) -> BTreeMap<String, Vec<u8>> {
    let mut map = BTreeMap::new();
    if bytes.is_empty() || bytes[0] != 0x01 {
        return map;
    }
    let mut pos = 1usize;
    while pos + 4 <= bytes.len() {
        let entry_type = bytes[pos];
        if entry_type == 0 {
            break;
        }
        let klen = bytes[pos + 1] as usize;
        let vlen = read_u16_le(bytes, pos + 2) as usize;
        pos += 4;
        if pos + klen + vlen > bytes.len() {
            break;
        }
        let key = String::from_utf8_lossy(&bytes[pos..pos + klen]).to_string();
        pos += klen;
        let val = bytes[pos..pos + vlen].to_vec();
        pos += vlen;
        map.insert(key, val);
    }
    map
}

pub fn read_z3ds_header(path: &Path) -> Result<Z3dsHeader> {
    let mut f = File::open(path)?;
    let mut hdr = [0u8; Z3DS_HEADER_SIZE];
    f.read_exact(&mut hdr)?;
    if &hdr[0..4] != Z3DS_MAGIC {
        return Err(anyhow!("Not a Z3DS file"));
    }
    let mut underlying_magic = [0u8; 4];
    underlying_magic.copy_from_slice(&hdr[4..8]);
    let version = hdr[8];
    let metadata_size = read_u32_le(&hdr, 0x0C);
    if metadata_size > MAX_Z3DS_METADATA_SIZE {
        return Err(anyhow!(
            "Z3DS metadata size {} exceeds safety limit {}",
            metadata_size,
            MAX_Z3DS_METADATA_SIZE
        ));
    }
    let compressed_size = read_u64_le(&hdr, 0x10);
    let uncompressed_size = read_u64_le(&hdr, 0x18);
    let mut meta_bytes = vec![0u8; metadata_size as usize];
    if metadata_size > 0 {
        f.read_exact(&mut meta_bytes)?;
    }
    Ok(Z3dsHeader {
        underlying_magic,
        version,
        metadata_size,
        compressed_size,
        uncompressed_size,
        metadata: decode_z3ds_metadata(&meta_bytes),
    })
}

pub fn build_title_info_bytes(tid: u64, size: u64, version: u16, title_type: u32) -> Vec<u8> {
    let mut buf = vec![0u8; 0x18];
    buf[0x00..0x08].copy_from_slice(&tid.to_le_bytes());
    buf[0x08..0x10].copy_from_slice(&size.to_le_bytes());
    buf[0x10..0x12].copy_from_slice(&version.to_le_bytes());
    buf[0x12..0x14].copy_from_slice(&0u16.to_le_bytes());
    buf[0x14..0x18].copy_from_slice(&title_type.to_le_bytes());
    buf
}

/// Extracts Azahar / STORM 3DS Z3DS metadata (`compressor`, `maxframesize`, `date`, `titleinfo`, `smdh`)
/// from an uncompressed 3DS container (`.3ds`, `.cci`, `.cxi`, `.cia`, `.3dsx`).
pub fn extract_container_metadata(
    plain_path: &Path,
    underlying: &[u8; 4],
    frame_size: usize,
) -> BTreeMap<String, Vec<u8>> {
    let mut meta = BTreeMap::new();
    meta.insert(
        "compressor".into(),
        format!("STORM SWITCH BOX {}", env!("CARGO_PKG_VERSION")).into_bytes(),
    );
    meta.insert("maxframesize".into(), frame_size.to_string().into_bytes());
    meta.insert(
        "date".into(),
        chrono::Utc::now()
            .format("%Y-%m-%dT%H:%M:%SZ")
            .to_string()
            .into_bytes(),
    );

    let file_size = fs::metadata(plain_path).map(|m| m.len()).unwrap_or(0);
    let mut tid = 0u64;
    let mut ver = 0u16;
    let mut title_type = 0u32;
    let mut content_total = file_size;

    if let Ok(info) = crate::n3ds::formats::inspect_3ds_file(plain_path) {
        tid = info.title_id;
        ver = info.version;
        if let Some(smdh) = info.smdh_bytes {
            if smdh.len() == crate::n3ds::formats::SMDH_SIZE && &smdh[0..4] == b"SMDH" {
                meta.insert("smdh".into(), smdh);
            }
        }
    }

    // Refine CIA TMD title_type / content size when underlying is CIA
    if underlying == b"CIA\0" {
        if let Ok(mut f) = File::open(plain_path) {
            let mut hdr = [0u8; 0x20];
            if f.read_exact(&mut hdr).is_ok() {
                let hdr_sz = read_u32_le(&hdr, 0x00) as u64;
                let cert_sz = read_u32_le(&hdr, 0x08) as u64;
                let tik_sz = read_u32_le(&hdr, 0x0C) as u64;
                let tmd_sz = read_u32_le(&hdr, 0x10) as u64;
                let content_sz = read_u64_le(&hdr, 0x18);
                if content_sz > 0 {
                    content_total = content_sz;
                }
                let tmd_off = align_up(hdr_sz, 64) + align_up(cert_sz, 64) + align_up(tik_sz, 64);
                if tmd_sz >= 0x200 && f.seek(SeekFrom::Start(tmd_off)).is_ok() {
                    let mut tmd_buf = vec![0u8; (tmd_sz as usize).min(0x400)];
                    if f.read_exact(&mut tmd_buf).is_ok() {
                        let sig_type = u32::from_be_bytes([tmd_buf[0], tmd_buf[1], tmd_buf[2], tmd_buf[3]]);
                        let sig_len: usize = match sig_type {
                            0x010000 | 0x010003 => 0x200 + 0x3C,
                            0x010001 | 0x010004 => 0x100 + 0x3C,
                            0x010002 | 0x010005 => 0x3C + 0x40,
                            _ => 0x100 + 0x3C,
                        };
                        let body = 4 + sig_len;
                        if body + 0xA0 <= tmd_buf.len() {
                            let tmd_tid = u64::from_be_bytes(tmd_buf[body + 0x4C..body + 0x54].try_into().unwrap_or([0; 8]));
                            if tmd_tid != 0 {
                                tid = tmd_tid;
                            }
                            title_type = u32::from_be_bytes(tmd_buf[body + 0x54..body + 0x58].try_into().unwrap_or([0; 4]));
                            ver = u16::from_be_bytes([tmd_buf[body + 0x9C], tmd_buf[body + 0x9D]]);
                        }
                    }
                }
            }
        }
    }

    if tid != 0 || underlying != b"3DSX" {
        meta.insert("titleinfo".into(), build_title_info_bytes(tid, content_total, ver, title_type));
    }
    meta
}

fn detect_underlying_magic(input_path: &Path, ext: &str) -> [u8; 4] {
    if let Ok(mut f) = File::open(input_path) {
        let mut head = [0u8; 0x200];
        let mut got = 0usize;
        while got < head.len() {
            match f.read(&mut head[got..]) {
                Ok(0) | Err(_) => break,
                Ok(n) => got += n,
            }
        }
        if got >= 4 && &head[0..4] == b"3DSX" {
            return *b"3DSX";
        }
        if got >= 0x104 && &head[0x100..0x104] == b"NCSD" {
            return *b"NCSD";
        }
        if got >= 0x104 && &head[0x100..0x104] == b"NCCH" {
            return *b"NCCH";
        }
        if got >= 0x20 {
            let hdr_sz = read_u32_le(&head, 0x00);
            let tik_sz = read_u32_le(&head, 0x0C);
            let tmd_sz = read_u32_le(&head, 0x10);
            if (0x20..=0x4000).contains(&hdr_sz) && tik_sz > 0x100 && tmd_sz > 0x100 {
                return *b"CIA\0";
            }
        }
    }
    match ext {
        "cxi" | "ncch" => *b"NCCH",
        "cia" => *b"CIA\0",
        "3dsx" => *b"3DSX",
        _ => *b"NCSD",
    }
}

/// Compresses a raw 3DS file into Z3DS v1 Seekable Zstandard format.
pub fn compress_to_z3ds(
    input_path: &Path,
    output_path: &Path,
    level: i32,
    extra_meta: Option<BTreeMap<String, Vec<u8>>>,
) -> Result<()> {
    let ext = input_path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let underlying = detect_underlying_magic(input_path, &ext);
    let low_ram = crate::hac::ncz::is_low_ram_or_32bit();
    let is_cia = &underlying == b"CIA\0";
    let frame_size = if is_cia {
        if low_ram { 4 * 1024 * 1024 } else { DEFAULT_CIA_FRAME_SIZE }
    } else {
        DEFAULT_FRAME_SIZE
    };

    let mut meta = extract_container_metadata(input_path, &underlying, frame_size);
    if let Some(extra) = extra_meta {
        for (k, v) in extra {
            meta.insert(k, v);
        }
    }
    let meta_bytes = encode_z3ds_metadata(&meta);

    let mut src = File::open(input_path)?;
    let uncomp_sz = src.metadata()?.len();
    if let Some(p) = output_path.parent() { fs::create_dir_all(p)?; }
    let mut dst = File::create(output_path)?;

    // Placeholder header
    dst.write_all(&[0u8; Z3DS_HEADER_SIZE])?;
    dst.write_all(&meta_bytes)?;

    use rayon::prelude::*;
    let mut seek_entries: Vec<(u32, u32)> = Vec::new();
    let mut comp_total = 0u64;
    let batch_frames = if low_ram {
        1usize
    } else if is_cia {
        2usize
    } else {
        32usize
    };
    let lvl = if low_ram { level.clamp(1, 9) } else { level.clamp(1, 22) };
    loop {
        let mut chunks: Vec<Vec<u8>> = Vec::with_capacity(batch_frames);
        let mut eof = false;
        for _ in 0..batch_frames {
            let mut buf = vec![0u8; frame_size];
            let mut got = 0usize;
            while got < frame_size {
                let n = src.read(&mut buf[got..])?;
                if n == 0 {
                    eof = true;
                    break;
                }
                got += n;
            }
            if got == 0 { break; }
            buf.truncate(got);
            chunks.push(buf);
            if eof { break; }
        }
        if chunks.is_empty() { break; }
        let compressed: Result<Vec<(Vec<u8>, u32)>> = chunks
            .into_par_iter()
            .map(|c| {
                let orig_len = c.len() as u32;
                let out = zstd::bulk::compress(&c, lvl)?;
                Ok((out, orig_len))
            })
            .collect();
        for (comp, orig_len) in compressed? {
            dst.write_all(&comp)?;
            seek_entries.push((comp.len() as u32, orig_len));
            comp_total += comp.len() as u64;
        }
        if eof { break; }
    }

    // Write Zstd skippable Seek Table frame (0x184D2A5E)
    let table_payload_len = seek_entries.len() * 8 + 9;
    dst.write_all(&SEEK_TABLE_MAGIC.to_le_bytes())?;
    dst.write_all(&(table_payload_len as u32).to_le_bytes())?;
    for (c, d) in &seek_entries {
        dst.write_all(&c.to_le_bytes())?;
        dst.write_all(&d.to_le_bytes())?;
    }
    dst.write_all(&(seek_entries.len() as u32).to_le_bytes())?;
    dst.push_or_write_u8(0); // checksum flag = 0
    dst.write_all(&SEEK_TABLE_FOOTER_MAGIC.to_le_bytes())?;
    comp_total += 8 + table_payload_len as u64;

    // Rewrite Z3DS header
    let mut hdr = [0u8; Z3DS_HEADER_SIZE];
    hdr[0..4].copy_from_slice(Z3DS_MAGIC);
    hdr[4..8].copy_from_slice(&underlying);
    hdr[8] = 1; // version
    hdr[9] = 0;
    hdr[10..12].copy_from_slice(&(Z3DS_HEADER_SIZE as u16).to_le_bytes());
    hdr[12..16].copy_from_slice(&(meta_bytes.len() as u32).to_le_bytes());
    hdr[16..24].copy_from_slice(&comp_total.to_le_bytes());
    hdr[24..32].copy_from_slice(&uncomp_sz.to_le_bytes());
    dst.seek(SeekFrom::Start(0))?;
    dst.write_all(&hdr)?;
    dst.flush()?;
    Ok(())
}

trait WriteU8Ext: Write {
    fn push_or_write_u8(&mut self, v: u8) {
        let _ = self.write_all(&[v]);
    }
}
impl<T: Write> WriteU8Ext for T {}

/// Decompresses a Z3DS v1 file back into its original raw 3DS/CCI/CXI/CIA/3DSX image (streaming, low RAM).
pub fn decompress_z3ds(input_path: &Path, output_path: &Path) -> Result<Z3dsHeader> {
    let zh = read_z3ds_header(input_path)?;
    let mut src = File::open(input_path)?;
    let data_start = Z3DS_HEADER_SIZE as u64 + zh.metadata_size as u64;
    let file_len = src.metadata()?.len();
    let mut payload_len = (file_len.saturating_sub(data_start)).min(zh.compressed_size);

    // Strip trailing Zstd skippable seek table footer without loading the payload into RAM
    if payload_len >= 17 {
        src.seek(SeekFrom::Start(data_start + payload_len - 17))?;
        let mut foot = [0u8; 17];
        if src.read_exact(&mut foot).is_ok() && read_u32_le(&foot, 13) == SEEK_TABLE_FOOTER_MAGIC {
            let frame_cnt = read_u32_le(&foot, 8) as u64;
            let seek_total = 8 + frame_cnt * 8 + 9;
            if seek_total <= payload_len {
                payload_len -= seek_total;
            }
        }
    }

    src.seek(SeekFrom::Start(data_start))?;
    let limited = std::io::BufReader::with_capacity(1024 * 1024, src.take(payload_len));

    let same = crate::storage::same_disk_path(input_path, output_path);
    let tmp_out = if same {
        output_path.with_extension(format!("z3ds_tmp.{}", rand::random::<u32>()))
    } else {
        output_path.to_path_buf()
    };
    if let Some(p) = tmp_out.parent() {
        if !p.as_os_str().is_empty() {
            fs::create_dir_all(p)?;
        }
    }
    let mut dst = File::create(&tmp_out)?;
    let mut decoder = zstd::stream::read::Decoder::new(limited)?;
    let mut buf = vec![0u8; 4 * 1024 * 1024];
    loop {
        let n = decoder.read(&mut buf)?;
        if n == 0 {
            break;
        }
        dst.write_all(&buf[..n])?;
    }
    dst.flush()?;
    drop(dst);
    drop(decoder);
    if same {
        if output_path.exists() {
            let _ = fs::remove_file(output_path);
        }
        fs::rename(&tmp_out, output_path)?;
    }
    Ok(zh)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn z3ds_roundtrip() {
        let base = std::env::temp_dir().join(format!("storm_z3ds_{}", rand::random::<u32>()));
        fs::create_dir_all(&base).unwrap();
        let src = base.join("game.cxi");
        let z = base.join("game.zcxi");
        let out = base.join("game_out.cxi");
        let raw: Vec<u8> = (0..300_000).map(|i| (i % 31) as u8).collect();
        fs::write(&src, &raw).unwrap();

        let mut meta = BTreeMap::new();
        meta.insert("smdh".into(), b"SMDH_MOCK".to_vec());
        compress_to_z3ds(&src, &z, 3, Some(meta)).unwrap();
        let hdr = decompress_z3ds(&z, &out).unwrap();
        assert_eq!(&hdr.underlying_magic, b"NCCH");
        assert_eq!(hdr.metadata.get("smdh").map(|v| v.as_slice()), Some(&b"SMDH_MOCK"[..]));
        assert!(hdr.metadata.contains_key("titleinfo"));
        assert!(hdr.metadata.contains_key("maxframesize"));
        assert_eq!(fs::read(&out).unwrap(), raw);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn z3ds_extracts_titleinfo_from_cia_and_cci() {
        let base = std::env::temp_dir().join(format!("storm_z3ds_meta_{}", rand::random::<u32>()));
        fs::create_dir_all(&base).unwrap();
        let mut ncch = vec![0u8; 0x1000];
        ncch[0x100..0x104].copy_from_slice(b"NCCH");
        ncch[0x118..0x120].copy_from_slice(&0x0004_0000_0003_0800u64.to_le_bytes());
        ncch[0x18F] = 0x04;
        let cci = base.join("zelda.cci");
        let zcci = base.join("zelda.zcci");
        crate::n3ds::packer::build_cci_from_ncch(&ncch, &cci).unwrap();
        compress_to_z3ds(&cci, &zcci, 3, None).unwrap();
        let zh = read_z3ds_header(&zcci).unwrap();
        assert_eq!(&zh.underlying_magic, b"NCSD");
        let ti = zh.metadata.get("titleinfo").expect("titleinfo present");
        assert_eq!(ti.len(), 0x18);
        assert_eq!(read_u64_le(ti, 0), 0x0004_0000_0003_0800u64);
        assert_eq!(
            std::str::from_utf8(zh.metadata.get("maxframesize").unwrap()).unwrap(),
            DEFAULT_FRAME_SIZE.to_string()
        );
        let _ = fs::remove_dir_all(&base);
    }
}
