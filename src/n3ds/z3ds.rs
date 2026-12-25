//! Z3DS v1 Seekable Zstandard compressor and decompressor (`.zcci`, `.zcxi`, `.zcia`, `.z3dsx`, `.z3ds`).
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

use anyhow::{anyhow, Result};

use crate::hac::{align_up, read_u16_le, read_u32_le, read_u64_le};

pub const Z3DS_MAGIC: &[u8; 4] = b"Z3DS";
pub const Z3DS_HEADER_SIZE: usize = 0x20;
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

/// Compresses a raw 3DS file into Z3DS v1 Seekable Zstandard format.
pub fn compress_to_z3ds(
    input_path: &Path,
    output_path: &Path,
    level: i32,
    extra_meta: Option<BTreeMap<String, Vec<u8>>>,
) -> Result<()> {
    let ext = input_path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let underlying = match ext.as_str() {
        "cxi" => *b"NCCH",
        "cia" => *b"CIA\0",
        "3dsx" => *b"3DSX",
        _ => *b"NCSD",
    };
    let frame_size = if ext == "cia" { DEFAULT_CIA_FRAME_SIZE } else { DEFAULT_FRAME_SIZE };

    let mut meta = extra_meta.unwrap_or_default();
    meta.entry("compressor".into()).or_insert_with(|| format!("STORM SWITCH BOX {}", env!("CARGO_PKG_VERSION")).into_bytes());
    meta.entry("maxframesize".into()).or_insert_with(|| frame_size.to_string().into_bytes());
    meta.entry("date".into()).or_insert_with(|| chrono::Utc::now().format("%d.%m.%Y").to_string().into_bytes());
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
    let batch_frames = if ext == "cia" { 2usize } else { 32usize };
    let lvl = level.clamp(1, 22);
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
        assert_eq!(fs::read(&out).unwrap(), raw);
        let _ = fs::remove_dir_all(&base);
    }
}
