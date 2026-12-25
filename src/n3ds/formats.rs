//! 3DS NCSD/NCCH/CIA/3DSX inspector, trimmer, SMDH icon/title editor, CBMD/BCWAV banner patcher,
//! and optional Windows fallback bridge to `tools/3ds/{makerom,ctrtool,3dstool}.exe`.
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::process::Command;

use anyhow::{anyhow, Result};
use sha2::{Digest, Sha256};

use crate::hac::{align_up, read_u16_le, read_u32_le, read_u64_le};

pub const SMDH_SIZE: usize = 0x36C0;

#[derive(Debug, Clone)]
pub struct ThreeDsGameInfo {
    pub format: String,
    pub title_id: u64,
    pub title_en: String,
    pub title_ru: String,
    pub publisher: String,
    pub version: u16,
    pub is_encrypted: bool,
    pub is_untrimmed: bool,
    pub file_size: u64,
    pub smdh_bytes: Option<Vec<u8>>,
    pub icon_png: Option<Vec<u8>>,
}

#[derive(Debug, Clone)]
pub struct SmdhInfo {
    pub title_en: String,
    pub title_ru: String,
    pub publisher: String,
    pub icon_48_rgba: Vec<u8>, // 48x48x4
}

fn read_utf16_cstr(bytes: &[u8]) -> String {
    let mut u16s = Vec::with_capacity(bytes.len() / 2);
    for ch in bytes.chunks_exact(2) {
        let v = u16::from_le_bytes([ch[0], ch[1]]);
        if v == 0 {
            break;
        }
        u16s.push(v);
    }
    String::from_utf16_lossy(&u16s).trim().to_string()
}

fn write_utf16_cstr(dst: &mut [u8], text: &str) {
    dst.fill(0);
    let max_units = (dst.len() / 2).saturating_sub(1);
    for (i, u) in text.encode_utf16().take(max_units).enumerate() {
        let b = u.to_le_bytes();
        dst[i * 2] = b[0];
        dst[i * 2 + 1] = b[1];
    }
}

/// Decodes a 3DS Morton-tiled RGB565 48x48 icon into RGBA8888.
pub fn decode_smdh_icon_48(smdh: &[u8]) -> Vec<u8> {
    let mut rgba = vec![0u8; 48 * 48 * 4];
    if smdh.len() < 0x24C0 + 0x1200 {
        return rgba;
    }
    let tile_data = &smdh[0x24C0..0x24C0 + 0x1200];
    let mut idx = 0usize;
    for ty in 0..6 {
        for tx in 0..6 {
            for p in 0..64 {
                let x_in = ((p & 0x01) | ((p & 0x04) >> 1) | ((p & 0x10) >> 2)) as usize;
                let y_in = (((p & 0x02) >> 1) | ((p & 0x08) >> 2) | ((p & 0x20) >> 3)) as usize;
                let c = u16::from_le_bytes([tile_data[idx], tile_data[idx + 1]]);
                idx += 2;
                let r = (((c >> 11) & 0x1F) * 255 / 31) as u8;
                let g = (((c >> 5) & 0x3F) * 255 / 63) as u8;
                let b = ((c & 0x1F) * 255 / 31) as u8;
                let px = ((ty * 8 + y_in) * 48 + (tx * 8 + x_in)) * 4;
                rgba[px] = r;
                rgba[px + 1] = g;
                rgba[px + 2] = b;
                rgba[px + 3] = 255;
            }
        }
    }
    rgba
}

/// Encodes RGBA8888 (48x48) into Morton-tiled RGB565 bytes inside SMDH (24x24 & 48x48).
pub fn encode_smdh_icon_from_rgba48(smdh: &mut [u8], rgba48: &[u8]) {
    if smdh.len() < SMDH_SIZE || rgba48.len() < 48 * 48 * 4 {
        return;
    }
    let mut idx = 0usize;
    for ty in 0..6 {
        for tx in 0..6 {
            for p in 0..64 {
                let x_in = ((p & 0x01) | ((p & 0x04) >> 1) | ((p & 0x10) >> 2)) as usize;
                let y_in = (((p & 0x02) >> 1) | ((p & 0x08) >> 2) | ((p & 0x20) >> 3)) as usize;
                let px = ((ty * 8 + y_in) * 48 + (tx * 8 + x_in)) * 4;
                let r = (rgba48[px] as u16) >> 3;
                let g = (rgba48[px + 1] as u16) >> 2;
                let b = (rgba48[px + 2] as u16) >> 3;
                let rgb565 = (r << 11) | (g << 5) | b;
                let bytes = rgb565.to_le_bytes();
                smdh[0x24C0 + idx] = bytes[0];
                smdh[0x24C0 + idx + 1] = bytes[1];
                idx += 2;
            }
        }
    }
    // Downsample 2x2 into 24x24 slot at 0x2040
    let mut idx24 = 0usize;
    for ty in 0..3 {
        for tx in 0..3 {
            for p in 0..64 {
                let x_in = ((p & 0x01) | ((p & 0x04) >> 1) | ((p & 0x10) >> 2)) as usize;
                let y_in = (((p & 0x02) >> 1) | ((p & 0x08) >> 2) | ((p & 0x20) >> 3)) as usize;
                let sx = (tx * 8 + x_in) * 2;
                let sy = (ty * 8 + y_in) * 2;
                let px = (sy * 48 + sx) * 4;
                let r = (rgba48[px] as u16) >> 3;
                let g = (rgba48[px + 1] as u16) >> 2;
                let b = (rgba48[px + 2] as u16) >> 3;
                let rgb565 = (r << 11) | (g << 5) | b;
                let bytes = rgb565.to_le_bytes();
                smdh[0x2040 + idx24] = bytes[0];
                smdh[0x2040 + idx24 + 1] = bytes[1];
                idx24 += 2;
            }
        }
    }
}

pub fn parse_smdh(data: &[u8]) -> Result<SmdhInfo> {
    if data.len() < SMDH_SIZE || &data[0..4] != b"SMDH" {
        return Err(anyhow!("Invalid SMDH magic or size"));
    }
    let read_slot = |slot: usize| -> (String, String, String) {
        let base = 0x08 + slot * 0x200;
        let short_t = read_utf16_cstr(&data[base..base + 0x80]);
        let long_t = read_utf16_cstr(&data[base + 0x80..base + 0x180]);
        let pub_t = read_utf16_cstr(&data[base + 0x180..base + 0x200]);
        (if !long_t.is_empty() { long_t } else { short_t }, pub_t, String::new())
    };
    let (en, pub_en, _) = read_slot(1);
    let (ru, _, _) = read_slot(11);
    let (jp, pub_jp, _) = read_slot(0);
    let title_en = if !en.is_empty() { en } else { jp };
    let publisher = if !pub_en.is_empty() { pub_en } else { pub_jp };
    Ok(SmdhInfo {
        title_en,
        title_ru: ru,
        publisher,
        icon_48_rgba: decode_smdh_icon_48(data),
    })
}

pub fn patch_smdh(
    data: &mut [u8],
    title_en: Option<&str>,
    title_ru: Option<&str>,
    publisher: Option<&str>,
    region_free: bool,
) -> Result<()> {
    if data.len() < SMDH_SIZE || &data[0..4] != b"SMDH" {
        return Err(anyhow!("Invalid SMDH buffer"));
    }
    if let Some(en) = title_en {
        for slot in 0..16 {
            if slot == 11 && title_ru.is_some() { continue; }
            let base = 0x08 + slot * 0x200;
            write_utf16_cstr(&mut data[base..base + 0x80], en);
            write_utf16_cstr(&mut data[base + 0x80..base + 0x180], en);
        }
    }
    if let Some(ru) = title_ru {
        let base = 0x08 + 11 * 0x200;
        write_utf16_cstr(&mut data[base..base + 0x80], ru);
        write_utf16_cstr(&mut data[base + 0x80..base + 0x180], ru);
    }
    if let Some(p) = publisher {
        for slot in 0..16 {
            let base = 0x08 + slot * 0x200;
            write_utf16_cstr(&mut data[base + 0x180..base + 0x200], p);
        }
    }
    if region_free {
        data[0x2018..0x201C].copy_from_slice(&0x7FFF_FFFFu32.to_le_bytes());
    }
    Ok(())
}

/// Converts a 48x48 RGBA8888 buffer to PNG bytes for UI display.
pub fn rgba48_to_png(rgba: &[u8]) -> Option<Vec<u8>> {
    let img = image::RgbaImage::from_raw(48, 48, rgba.to_vec())?;
    let mut out = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(img).write_to(&mut out, image::ImageFormat::Png).ok()?;
    Some(out.into_inner())
}

/// Injects a BCWAV audio buffer into a CBMD banner.bin container, updating offset at 0x84 (32B aligned).
pub fn patch_cbmd_bcwav(banner_bin: &[u8], bcwav: &[u8]) -> Result<Vec<u8>> {
    if banner_bin.len() < 0x90 || &banner_bin[0..4] != b"CBMD" {
        return Err(anyhow!("Invalid CBMD banner magic"));
    }
    if bcwav.len() < 0x40 || &bcwav[0..4] != b"CWAV" {
        return Err(anyhow!("Invalid BCWAV magic"));
    }
    let old_cwav_off = read_u32_le(banner_bin, 0x84) as usize;
    let base_end = if old_cwav_off > 0x90 && old_cwav_off <= banner_bin.len() {
        old_cwav_off
    } else {
        banner_bin.len()
    };
    let new_off = align_up(base_end as u64, 0x20) as usize;
    let mut out = Vec::with_capacity(new_off + bcwav.len());
    out.extend_from_slice(&banner_bin[..base_end]);
    out.resize(new_off, 0);
    out.extend_from_slice(bcwav);
    out[0x84..0x88].copy_from_slice(&(new_off as u32).to_le_bytes());
    Ok(out)
}

/// Inspects a 3DS file (`.3ds`, `.cci`, `.cxi`, `.cia`, `.3dsx`, `.zcci`, `.zcxi`, `.zcia`, `.z3dsx`).
pub fn inspect_3ds_file(path: &Path) -> Result<ThreeDsGameInfo> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    if crate::n3ds::z3ds::is_z3ds_extension(&ext) {
        let zh = crate::n3ds::z3ds::read_z3ds_header(path)?;
        let smdh = zh.metadata.get("smdh").cloned();
        let (title_en, title_ru, publisher, icon_png) = if let Some(ref sb) = smdh {
            if let Ok(info) = parse_smdh(sb) {
                (info.title_en, info.title_ru, info.publisher, rgba48_to_png(&info.icon_48_rgba))
            } else { (String::new(), String::new(), String::new(), None) }
        } else { (String::new(), String::new(), String::new(), None) };
        let title_id = zh.metadata.get("titleinfo")
            .filter(|b| b.len() >= 8)
            .map(|b| read_u64_le(b, 0))
            .unwrap_or(0);
        return Ok(ThreeDsGameInfo {
            format: ext.to_ascii_uppercase(),
            title_id,
            title_en,
            title_ru,
            publisher,
            version: 0,
            is_encrypted: false,
            is_untrimmed: false,
            file_size: fs::metadata(path)?.len(),
            smdh_bytes: smdh,
            icon_png,
        });
    }

    let mut f = File::open(path)?;
    let file_size = f.metadata()?.len();
    let mut head = vec![0u8; file_size.min(0x4000) as usize];
    f.read_exact(&mut head)?;

    if head.len() >= 0x2C && &head[0..4] == b"3DSX" {
        let smdh_off = read_u32_le(&head, 0x20) as u64;
        let smdh_len = read_u32_le(&head, 0x24) as usize;
        let smdh = if smdh_len >= SMDH_SIZE && smdh_off + smdh_len as u64 <= file_size {
            let mut sb = vec![0u8; SMDH_SIZE];
            f.seek(SeekFrom::Start(smdh_off))?;
            f.read_exact(&mut sb).ok().map(|_| sb)
        } else { None };
        let (title_en, title_ru, publisher, icon_png) = smdh.as_deref()
            .and_then(|s| parse_smdh(s).ok())
            .map(|i| (i.title_en, i.title_ru, i.publisher, rgba48_to_png(&i.icon_48_rgba)))
            .unwrap_or_default();
        return Ok(ThreeDsGameInfo {
            format: "3DSX".into(),
            title_id: 0,
            title_en,
            title_ru,
            publisher,
            version: 0,
            is_encrypted: false,
            is_untrimmed: false,
            file_size,
            smdh_bytes: smdh,
            icon_png,
        });
    }

    if head.len() >= 0x200 && &head[0x100..0x104] == b"NCSD" {
        let part0_off = (read_u32_le(&head, 0x120) as u64) * 0x200;
        let part0_sz = (read_u32_le(&head, 0x124) as u64) * 0x200;
        let mut is_enc = false;
        let mut tid = 0u64;
        let mut ver = 0u16;
        let mut smdh = None;
        if part0_off + 0x200 <= file_size {
            f.seek(SeekFrom::Start(part0_off))?;
            let mut ncch = [0u8; 0x200];
            if f.read_exact(&mut ncch).is_ok() && &ncch[0x100..0x104] == b"NCCH" {
                is_enc = (ncch[0x18F] & 0x04) == 0;
                tid = read_u64_le(&ncch, 0x118);
                ver = read_u16_le(&ncch, 0x112);
                if !is_enc {
                    smdh = try_read_ncch_smdh(&mut f, part0_off, &ncch);
                }
            }
        }
        let is_untrimmed = check_trailing_ff(&mut f, file_size, part0_off + part0_sz);
        let (title_en, title_ru, publisher, icon_png) = smdh.as_deref()
            .and_then(|s| parse_smdh(s).ok())
            .map(|i| (i.title_en, i.title_ru, i.publisher, rgba48_to_png(&i.icon_48_rgba)))
            .unwrap_or_default();
        return Ok(ThreeDsGameInfo {
            format: if ext == "cci" { "CCI" } else { "3DS" }.into(),
            title_id: tid,
            title_en,
            title_ru,
            publisher,
            version: ver,
            is_encrypted: is_enc,
            is_untrimmed,
            file_size,
            smdh_bytes: smdh,
            icon_png,
        });
    }

    if head.len() >= 0x200 && &head[0x100..0x104] == b"NCCH" {
        let is_enc = (head[0x18F] & 0x04) == 0;
        let tid = read_u64_le(&head, 0x118);
        let ver = read_u16_le(&head, 0x112);
        let smdh = if !is_enc { try_read_ncch_smdh(&mut f, 0, &head[..0x200]) } else { None };
        let (title_en, title_ru, publisher, icon_png) = smdh.as_deref()
            .and_then(|s| parse_smdh(s).ok())
            .map(|i| (i.title_en, i.title_ru, i.publisher, rgba48_to_png(&i.icon_48_rgba)))
            .unwrap_or_default();
        return Ok(ThreeDsGameInfo {
            format: "CXI".into(),
            title_id: tid,
            title_en,
            title_ru,
            publisher,
            version: ver,
            is_encrypted: is_enc,
            is_untrimmed: false,
            file_size,
            smdh_bytes: smdh,
            icon_png,
        });
    }

    // Check CIA
    if head.len() >= 0x20 {
        let hdr_sz = read_u32_le(&head, 0x00) as u64;
        let cert_sz = read_u32_le(&head, 0x08) as u64;
        let tik_sz = read_u32_le(&head, 0x0C) as u64;
        let tmd_sz = read_u32_le(&head, 0x10) as u64;
        let meta_sz = read_u32_le(&head, 0x14) as u64;
        let content_sz = read_u64_le(&head, 0x18);
        if hdr_sz >= 0x20 && hdr_sz <= 0x4000 && tik_sz > 0x100 && tmd_sz > 0x100 {
            let off_cert = align_up(hdr_sz, 64);
            let off_tik = align_up(off_cert + cert_sz, 64);
            let off_tmd = align_up(off_tik + tik_sz, 64);
            let off_content = align_up(off_tmd + tmd_sz, 64);
            let off_meta = align_up(off_content + content_sz, 64);
            let mut tid = 0u64;
            if off_tmd + 0x200 <= file_size {
                let mut tmd = vec![0u8; tmd_sz.min(0x400) as usize];
                f.seek(SeekFrom::Start(off_tmd))?;
                if f.read_exact(&mut tmd).is_ok() {
                    let sig = u32::from_be_bytes([tmd[0], tmd[1], tmd[2], tmd[3]]);
                    let body = match sig {
                        0x010000 | 0x010003 => 0x240,
                        0x010001 | 0x010004 => 0x140,
                        0x010002 | 0x010005 => 0x80,
                        _ => 0x140,
                    };
                    if body + 0x54 <= tmd.len() {
                        tid = u64::from_be_bytes([
                            tmd[body + 0x4C], tmd[body + 0x4D], tmd[body + 0x4E], tmd[body + 0x4F],
                            tmd[body + 0x50], tmd[body + 0x51], tmd[body + 0x52], tmd[body + 0x53],
                        ]);
                    }
                }
            }
            let smdh = if meta_sz >= 0x400 + SMDH_SIZE as u64 && off_meta + 0x400 + SMDH_SIZE as u64 <= file_size {
                let mut sb = vec![0u8; SMDH_SIZE];
                f.seek(SeekFrom::Start(off_meta + 0x400))?;
                f.read_exact(&mut sb).ok().map(|_| sb)
            } else { None };
            let (title_en, title_ru, publisher, icon_png) = smdh.as_deref()
                .and_then(|s| parse_smdh(s).ok())
                .map(|i| (i.title_en, i.title_ru, i.publisher, rgba48_to_png(&i.icon_48_rgba)))
                .unwrap_or_default();
            return Ok(ThreeDsGameInfo {
                format: "CIA".into(),
                title_id: tid,
                title_en,
                title_ru,
                publisher,
                version: 0,
                is_encrypted: false,
                is_untrimmed: false,
                file_size,
                smdh_bytes: smdh,
                icon_png,
            });
        }
    }

    Err(anyhow!("Unrecognized 3DS format: {}", path.display()))
}

fn try_read_ncch_smdh(f: &mut File, ncch_base: u64, ncch_hdr: &[u8]) -> Option<Vec<u8>> {
    let exefs_off = (read_u32_le(ncch_hdr, 0x1A0) as u64) * 0x200;
    let exefs_sz = (read_u32_le(ncch_hdr, 0x1A4) as u64) * 0x200;
    if exefs_off == 0 || exefs_sz < 0x200 { return None; }
    let mut e_hdr = [0u8; 0x200];
    f.seek(SeekFrom::Start(ncch_base + exefs_off)).ok()?;
    f.read_exact(&mut e_hdr).ok()?;
    for i in 0..10 {
        let e = &e_hdr[i * 16..(i + 1) * 16];
        let name = std::str::from_utf8(&e[0..8]).unwrap_or("").trim_end_matches('\0');
        let off = read_u32_le(e, 8) as u64;
        let sz = read_u32_le(e, 12) as usize;
        if name == "icon" && sz >= SMDH_SIZE {
            let mut sb = vec![0u8; SMDH_SIZE];
            f.seek(SeekFrom::Start(ncch_base + exefs_off + 0x200 + off)).ok()?;
            f.read_exact(&mut sb).ok()?;
            if &sb[0..4] == b"SMDH" {
                return Some(sb);
            }
        }
    }
    None
}

fn check_trailing_ff(f: &mut File, file_size: u64, expected_min: u64) -> bool {
    if file_size <= expected_min + 2 * 1024 * 1024 { return false; }
    let check_len = 65536usize.min(file_size as usize);
    let mut tail = vec![0u8; check_len];
    if f.seek(SeekFrom::Start(file_size - check_len as u64)).is_err() { return false; }
    if f.read_exact(&mut tail).is_err() { return false; }
    tail.iter().all(|&b| b == 0xFF)
}

/// Trims trailing 0xFF padding from a `.3ds`/`.cci` cartridge dump.
pub fn trim_3ds_rom(src: &Path, dst: &Path) -> Result<u64> {
    let mut f = File::open(src)?;
    let orig = f.metadata()?.len();
    let mut trim_end = orig;
    let chunk_sz = 1024 * 1024usize;
    let mut buf = vec![0u8; chunk_sz];
    while trim_end > 0x4000 {
        let step = (trim_end - 0x4000).min(chunk_sz as u64) as usize;
        f.seek(SeekFrom::Start(trim_end - step as u64))?;
        f.read_exact(&mut buf[..step])?;
        if let Some(pos) = buf[..step].iter().rposition(|&b| b != 0xFF) {
            trim_end = trim_end - step as u64 + pos as u64 + 1;
            break;
        }
        trim_end -= step as u64;
    }
    trim_end = align_up(trim_end, 0x200).min(orig);
    if trim_end >= orig {
        return Ok(0);
    }
    if let Some(p) = dst.parent() { fs::create_dir_all(p)?; }
    f.seek(SeekFrom::Start(0))?;
    let mut out = File::create(dst)?;
    let mut left = trim_end;
    while left > 0 {
        let want = buf.len().min(left as usize);
        let n = f.read(&mut buf[..want])?;
        if n == 0 { break; }
        out.write_all(&buf[..n])?;
        left -= n as u64;
    }
    out.flush()?;
    Ok(orig - trim_end)
}

/// Patches SMDH inside an unencrypted NCCH (and recalculates ExeFS icon SHA-256).
pub fn patch_ncch_smdh_in_place(ncch_path: &Path, title_en: Option<&str>, title_ru: Option<&str>, publisher: Option<&str>) -> Result<()> {
    let mut data = fs::read(ncch_path)?;
    if data.len() < 0x200 || &data[0x100..0x104] != b"NCCH" {
        return Err(anyhow!("Not an NCCH file"));
    }
    if (data[0x18F] & 0x04) == 0 {
        return Err(anyhow!("Encrypted NCCH must be decrypted before patching SMDH"));
    }
    let exefs_off = (read_u32_le(&data, 0x1A0) as usize) * 0x200;
    for i in 0..10 {
        let eo = exefs_off + i * 16;
        if eo + 16 > data.len() { break; }
        let name = std::str::from_utf8(&data[eo..eo + 8]).unwrap_or("").trim_end_matches('\0');
        let off = read_u32_le(&data, eo + 8) as usize;
        let sz = read_u32_le(&data, eo + 12) as usize;
        if name == "icon" && sz >= SMDH_SIZE {
            let abs = exefs_off + 0x200 + off;
            patch_smdh(&mut data[abs..abs + SMDH_SIZE], title_en, title_ru, publisher, true)?;
            let new_sha: [u8; 32] = Sha256::digest(&data[abs..abs + sz]).into();
            let h_off = exefs_off + 0x1E0 - i * 32;
            data[h_off..h_off + 32].copy_from_slice(&new_sha);
            fs::write(ncch_path, data)?;
            return Ok(());
        }
    }
    Err(anyhow!("No icon (SMDH) entry found in ExeFS"))
}

/// Optional Windows CLI helper for complex 3DS rebuilds via bundled `tools/3ds/{makerom,ctrtool,3dstool}.exe`.
pub fn run_3ds_cli(tool_exe: &str, args: &[&str]) -> Result<String> {
    let exe_dir = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf()));
    let candidates = [
        exe_dir.as_ref().map(|d| d.join("tools").join("3ds").join(tool_exe)),
        Some(std::path::PathBuf::from("tools").join("3ds").join(tool_exe)),
    ];
    let path = candidates
        .into_iter()
        .flatten()
        .find(|p| p.is_file())
        .ok_or_else(|| anyhow!("3DS helper not found: {tool_exe}"))?;

    let mut cmd = Command::new(&path);
    cmd.args(args);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let out = cmd.output()?;
    if !out.status.success() {
        return Err(anyhow!(
            "{tool_exe} failed ({}): {}",
            out.status,
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smdh_patch_and_morton_roundtrip() {
        let mut smdh = vec![0u8; SMDH_SIZE];
        smdh[0..4].copy_from_slice(b"SMDH");
        let rgba = vec![0xFFu8; 48 * 48 * 4];
        encode_smdh_icon_from_rgba48(&mut smdh, &rgba);
        patch_smdh(&mut smdh, Some("Mario 3DS"), Some("Марио 3DS"), Some("Nintendo"), true).unwrap();
        let info = parse_smdh(&smdh).unwrap();
        assert_eq!(info.title_en, "Mario 3DS");
        assert_eq!(info.title_ru, "Марио 3DS");
        assert_eq!(info.publisher, "Nintendo");
        assert_eq!(info.icon_48_rgba[0], 255);
        assert_eq!(info.icon_48_rgba[3], 255);
    }
}
