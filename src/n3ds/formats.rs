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

/// Converts a RIFF/WAVE PCM16 or PCM8 mono/stereo buffer (max 3s) into a valid Nintendo 3DS CWAV (BCWAV) v2.1.0.0 container.
pub fn wav_to_bcwav(wav: &[u8]) -> Result<Vec<u8>> {
    if wav.len() >= 0x40 && &wav[0..4] == b"CWAV" {
        return Ok(wav.to_vec());
    }
    if wav.len() < 44 || &wav[0..4] != b"RIFF" || &wav[8..12] != b"WAVE" {
        return Err(anyhow!("Unsupported banner audio format (expected CWAV or RIFF/WAVE PCM)"));
    }
    let mut pos = 12usize;
    let mut channels: u16 = 1;
    let mut sample_rate: u32 = 32728;
    let mut bits_per_sample: u16 = 16;
    let mut audio_format: u16 = 1;
    let mut data_slice: Option<&[u8]> = None;

    while pos + 8 <= wav.len() {
        let id = &wav[pos..pos + 4];
        let sz = read_u32_le(wav, pos + 4) as usize;
        pos += 8;
        if pos + sz > wav.len() {
            break;
        }
        if id == b"fmt " && sz >= 16 {
            audio_format = u16::from_le_bytes([wav[pos], wav[pos + 1]]);
            channels = u16::from_le_bytes([wav[pos + 2], wav[pos + 3]]).clamp(1, 2);
            sample_rate = read_u32_le(wav, pos + 4).max(8000);
            bits_per_sample = u16::from_le_bytes([wav[pos + 14], wav[pos + 15]]);
        } else if id == b"data" {
            data_slice = Some(&wav[pos..pos + sz]);
            break;
        }
        pos += (sz + 1) & !1;
    }

    if audio_format != 1 || !matches!(bits_per_sample, 8 | 16) {
        return Err(anyhow!("WAV must be uncompressed PCM (8-bit or 16-bit)"));
    }
    let raw = data_slice.ok_or_else(|| anyhow!("WAV missing data chunk"))?;
    let bytes_per_sample = (bits_per_sample / 8) as usize;
    let frame_sz = bytes_per_sample * channels as usize;
    if frame_sz == 0 {
        return Err(anyhow!("Invalid WAV frame size"));
    }
    // Limit 3DS banner audio to 3 seconds matching Nintendo specifications
    let total_frames = (raw.len() / frame_sz).min((sample_rate as usize) * 3);
    let mut ch_pcm: Vec<Vec<u8>> = (0..channels as usize)
        .map(|_| Vec::with_capacity(total_frames * 2))
        .collect();
    for fi in 0..total_frames {
        for ci in 0..channels as usize {
            let off = fi * frame_sz + ci * bytes_per_sample;
            let sample: i16 = if bits_per_sample == 16 {
                i16::from_le_bytes([raw[off], raw[off + 1]])
            } else {
                ((raw[off] as i16) - 128) * 256
            };
            ch_pcm[ci].extend_from_slice(&sample.to_le_bytes());
        }
    }

    let ch_count = ch_pcm.len() as u32;
    let ch_data_len = ch_pcm[0].len() as u32;
    let ch_stride = align_up(ch_data_len as u64, 0x20) as usize;

    // Build INFO block (size aligned to 0x20)
    // Layout: "INFO"(4) + size(4) + ref_table(4+4+8*ch_count) + sound_info(0x1C) + ch_infos(0x14*ch_count)
    let info_hdr_sz = 8usize;
    let ref_table_sz = 4 + (ch_count as usize) * 8;
    let info_meta_rel = ref_table_sz;
    let mut info = Vec::new();
    info.extend_from_slice(b"INFO");
    info.extend_from_slice(&0u32.to_le_bytes()); // placeholder size
    info.extend_from_slice(&1u8.to_le_bytes()); // encoding: PCM16 (1)
    info.push(0); // non-looped
    info.extend_from_slice(&0u16.to_le_bytes());
    info.extend_from_slice(&sample_rate.to_le_bytes());
    info.extend_from_slice(&0u32.to_le_bytes()); // loop start
    info.extend_from_slice(&(total_frames as u32).to_le_bytes()); // loop end / sample count
    info.extend_from_slice(&0u32.to_le_bytes()); // reserved
    info.extend_from_slice(&ch_count.to_le_bytes());
    let ch_info_base = 0x1Cusize + (ch_count as usize) * 8;
    for ci in 0..ch_count as usize {
        info.extend_from_slice(&0x7100u32.to_le_bytes()); // channel info ref type
        info.extend_from_slice(&((ch_info_base + ci * 0x14) as u32).to_le_bytes());
    }
    let _ = (info_hdr_sz, info_meta_rel);
    // Per-channel info (0x14 bytes each): samples ref (0x1F00) + offset inside DATA body (from DATA+8)
    for ci in 0..ch_count as usize {
        info.extend_from_slice(&0x1F00u32.to_le_bytes()); // samples ref type
        info.extend_from_slice(&((ci * ch_stride) as u32).to_le_bytes());
        info.extend_from_slice(&0u32.to_le_bytes()); // adpcm info ref (none)
        info.extend_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
        info.extend_from_slice(&0u32.to_le_bytes());
    }
    let info_aligned_sz = align_up(info.len() as u64, 0x20) as usize;
    info.resize(info_aligned_sz, 0);
    info[4..8].copy_from_slice(&(info_aligned_sz as u32).to_le_bytes());

    // Build DATA block (0x08 header + padded PCM16 channels)
    let mut data_blk = Vec::with_capacity(8 + ch_stride * ch_count as usize);
    data_blk.extend_from_slice(b"DATA");
    let data_sz = align_up((8 + ch_stride * ch_count as usize) as u64, 0x20) as usize;
    data_blk.extend_from_slice(&(data_sz as u32).to_le_bytes());
    for pcm in &ch_pcm {
        data_blk.extend_from_slice(pcm);
        data_blk.resize(data_blk.len() + (ch_stride - pcm.len()), 0);
    }
    data_blk.resize(data_sz, 0);

    // Build CWAV file header (0x40 bytes, 2 blocks: INFO 0x7000 + DATA 0x7001)
    let total_sz = 0x40 + info.len() + data_blk.len();
    let mut out = Vec::with_capacity(total_sz);
    out.extend_from_slice(b"CWAV");
    out.extend_from_slice(&0xFEFFu16.to_le_bytes()); // LE BOM
    out.extend_from_slice(&0x0040u16.to_le_bytes()); // header size
    out.extend_from_slice(&0x0201_0000u32.to_le_bytes()); // version 2.1.0.0
    out.extend_from_slice(&(total_sz as u32).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes()); // num blocks
    out.extend_from_slice(&0u16.to_le_bytes());
    // Block 0: INFO
    out.extend_from_slice(&0x7000u32.to_le_bytes());
    out.extend_from_slice(&0x0040u32.to_le_bytes());
    out.extend_from_slice(&(info.len() as u32).to_le_bytes());
    // Block 1: DATA
    out.extend_from_slice(&0x7001u32.to_le_bytes());
    out.extend_from_slice(&((0x0040 + info.len()) as u32).to_le_bytes());
    out.extend_from_slice(&(data_blk.len() as u32).to_le_bytes());
    out.resize(0x40, 0);
    out.extend_from_slice(&info);
    out.extend_from_slice(&data_blk);
    Ok(out)
}

/// Injects a BCWAV (or auto-converted RIFF/WAVE PCM) audio buffer into a CBMD banner.bin container, updating offset at 0x84 (32B aligned).
pub fn patch_cbmd_bcwav(banner_bin: &[u8], bcwav: &[u8]) -> Result<Vec<u8>> {
    if banner_bin.len() < 0x90 || &banner_bin[0..4] != b"CBMD" {
        return Err(anyhow!("Invalid CBMD banner magic"));
    }
    let converted;
    let cwav_bytes: &[u8] = if bcwav.len() >= 12 && &bcwav[0..4] == b"RIFF" && &bcwav[8..12] == b"WAVE" {
        converted = wav_to_bcwav(bcwav)?;
        &converted
    } else {
        bcwav
    };
    if cwav_bytes.len() < 0x40 || &cwav_bytes[0..4] != b"CWAV" {
        return Err(anyhow!("Invalid BCWAV magic"));
    }
    let old_cwav_off = read_u32_le(banner_bin, 0x84) as usize;
    let base_end = if old_cwav_off > 0x90 && old_cwav_off <= banner_bin.len() {
        old_cwav_off
    } else {
        banner_bin.len()
    };
    let new_off = align_up(base_end as u64, 0x20) as usize;
    let mut out = Vec::with_capacity(new_off + cwav_bytes.len());
    out.extend_from_slice(&banner_bin[..base_end]);
    out.resize(new_off, 0);
    out.extend_from_slice(cwav_bytes);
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
    let same = crate::storage::same_disk_path(src, dst);
    let tmp_dst = if same {
        dst.with_extension(format!("trim_tmp.{}", rand::random::<u32>()))
    } else {
        dst.to_path_buf()
    };
    if let Some(p) = tmp_dst.parent() {
        if !p.as_os_str().is_empty() { fs::create_dir_all(p)?; }
    }
    f.seek(SeekFrom::Start(0))?;
    let mut out = File::create(&tmp_dst)?;
    let mut left = trim_end;
    while left > 0 {
        let want = buf.len().min(left as usize);
        let n = f.read(&mut buf[..want])?;
        if n == 0 { break; }
        out.write_all(&buf[..n])?;
        left -= n as u64;
    }
    out.flush()?;
    drop(out);
    drop(f);
    if same {
        if dst.exists() { let _ = fs::remove_file(dst); }
        fs::rename(&tmp_dst, dst)?;
    }
    Ok(orig - trim_end)
}

/// Patches SMDH inside an unencrypted NCCH (and recalculates ExeFS icon SHA-256 + NCCH superblock hash).
pub fn patch_ncch_smdh_in_place(ncch_path: &Path, title_en: Option<&str>, title_ru: Option<&str>, publisher: Option<&str>) -> Result<()> {
    patch_ncch_smdh_in_place_ext(ncch_path, title_en, title_ru, publisher, None, None, None)
}

/// Extended SMDH patcher supporting `.cxi`/`.ncch`/`.3ds`/`.cci`/`.cia`, custom 48x48 icon bytes,
/// badge preset/text overlay on existing or replacement icon, and full ExeFS/NCCH SHA-256 updates.
pub fn patch_ncch_smdh_in_place_ext(
    rom_path: &Path,
    title_en: Option<&str>,
    title_ru: Option<&str>,
    publisher: Option<&str>,
    custom_icon_bytes: Option<&[u8]>,
    badge_preset: Option<&str>,
    badge_text: Option<&str>,
) -> Result<()> {
    let ext = rom_path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    if crate::n3ds::z3ds::is_z3ds_extension(&ext) {
        let tmp_raw = std::env::temp_dir().join(format!("STORM_Z3DS_SMDH_{}.bin", rand::random::<u32>()));
        let tmp_z = rom_path.with_extension(format!("{ext}.storm_tmp.{}", rand::random::<u32>()));
        let zh = crate::n3ds::z3ds::decompress_z3ds(rom_path, &tmp_raw)?;
        let res = (|| -> Result<()> {
            patch_ncch_smdh_in_place_ext(&tmp_raw, title_en, title_ru, publisher, custom_icon_bytes, badge_preset, badge_text)?;
            crate::n3ds::z3ds::compress_to_z3ds(&tmp_raw, &tmp_z, 9, Some(zh.metadata))?;
            Ok(())
        })();
        let _ = fs::remove_file(&tmp_raw);
        if let Err(e) = res {
            let _ = fs::remove_file(&tmp_z);
            return Err(e);
        }
        if rom_path.exists() { let _ = fs::remove_file(rom_path); }
        fs::rename(&tmp_z, rom_path)?;
        return Ok(());
    }
    let mut data = fs::read(rom_path)?;
    let (ncch_off, ncch_len) = locate_primary_ncch_span(&data)?;
    let ncch = &mut data[ncch_off..ncch_off + ncch_len];
    if (ncch[0x18F] & 0x04) == 0 {
        return Err(anyhow!("Encrypted NCCH must be decrypted before patching SMDH"));
    }
    let exefs_off = (read_u32_le(ncch, 0x1A0) as usize) * 0x200;
    let exefs_sb_sz = (read_u32_le(ncch, 0x1A8) as usize) * 0x200;
    for i in 0..10 {
        let eo = exefs_off + i * 16;
        if eo + 16 > ncch.len() { break; }
        let name = std::str::from_utf8(&ncch[eo..eo + 8]).unwrap_or("").trim_end_matches('\0');
        let off = read_u32_le(ncch, eo + 8) as usize;
        let sz = read_u32_le(ncch, eo + 12) as usize;
        if name == "icon" && sz >= SMDH_SIZE {
            let abs = exefs_off + 0x200 + off;
            if abs + SMDH_SIZE > ncch.len() { break; }
            let smdh = &mut ncch[abs..abs + SMDH_SIZE];
            patch_smdh(smdh, title_en, title_ru, publisher, true)?;
            // Encode custom icon and/or badge overlay onto 48x48 + 24x24 tiled RGB565 slots
            let want_icon = custom_icon_bytes.is_some() || badge_preset.map(|s| !s.is_empty()).unwrap_or(false);
            if want_icon {
                let base_png: Option<Vec<u8>> = if let Some(raw_ic) = custom_icon_bytes {
                    Some(raw_ic.to_vec())
                } else {
                    let cur48 = decode_smdh_icon_48(smdh);
                    rgba48_to_png(&cur48)
                };
                if let Some(mut ic_bytes) = base_png {
                    if let Some(bp) = badge_preset.filter(|s| !s.is_empty()) {
                        if let Ok(badged) = crate::hacpack::overlay_badge_on_image(&ic_bytes, badge_text.unwrap_or(""), bp, false) {
                            ic_bytes = badged;
                        }
                    }
                    if let Ok(img) = image::load_from_memory(&ic_bytes) {
                        let rgba48 = img.resize_exact(48, 48, image::imageops::FilterType::Lanczos3).to_rgba8();
                        encode_smdh_icon_from_rgba48(smdh, rgba48.as_raw());
                    }
                }
            }
            let new_sha: [u8; 32] = Sha256::digest(&ncch[abs..abs + sz]).into();
            let h_off = exefs_off + 0x1E0 - i * 32;
            ncch[h_off..h_off + 32].copy_from_slice(&new_sha);
            let sb_end = (exefs_off + exefs_sb_sz.max(0x200)).min(ncch.len());
            let sb_sha: [u8; 32] = Sha256::digest(&ncch[exefs_off..sb_end]).into();
            ncch[0x1C0..0x1E0].copy_from_slice(&sb_sha);
            fs::write(rom_path, data)?;
            return Ok(());
        }
    }
    Err(anyhow!("No icon (SMDH) entry found in ExeFS"))
}

/// Locates primary NCCH `(offset, len)` inside `.cxi`/`.ncch`, `.3ds`/`.cci`, or `.cia`.
pub fn locate_primary_ncch_span(data: &[u8]) -> Result<(usize, usize)> {
    if data.len() >= 0x200 && &data[0x100..0x104] == b"NCCH" {
        return Ok((0, data.len()));
    }
    if data.len() >= 0x200 && &data[0x100..0x104] == b"NCSD" {
        let off = (read_u32_le(data, 0x120) as usize) * 0x200;
        let sz = (read_u32_le(data, 0x124) as usize) * 0x200;
        if sz >= 0x200 && off + sz <= data.len() && &data[off + 0x100..off + 0x104] == b"NCCH" {
            return Ok((off, sz));
        }
    }
    if data.len() >= 0x2020 && read_u32_le(data, 0x00) == 0x2020 {
        let align64 = |n: usize| (n + 63) & !63;
        let cert_sz = read_u32_le(data, 0x08) as usize;
        let tik_sz = read_u32_le(data, 0x0C) as usize;
        let tmd_sz = read_u32_le(data, 0x10) as usize;
        let mut off = align64(0x2020);
        off = align64(off + cert_sz);
        off = align64(off + tik_sz);
        off = align64(off + tmd_sz);
        if off + 0x200 <= data.len() && &data[off + 0x100..off + 0x104] == b"NCCH" {
            let sz = (read_u32_le(data, off + 0x104) as usize) * 0x200;
            return Ok((off, sz.min(data.len() - off)));
        }
    }
    Err(anyhow!("Not a valid unencrypted 3DS NCCH/NCSD/CIA file"))
}

/// Replaces the CBMD banner audio (`BCWAV`) inside `.cxi`/`.ncch`/`.3ds`/`.cci`/`.cia` ExeFS `"banner"` entry
/// and updates both ExeFS file SHA-256 and NCCH ExeFS superblock SHA-256!
pub fn patch_ncch_banner_audio_in_place(rom_path: &Path, bcwav_bytes: &[u8]) -> Result<()> {
    let ext = rom_path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    if crate::n3ds::z3ds::is_z3ds_extension(&ext) {
        let tmp_raw = std::env::temp_dir().join(format!("STORM_Z3DS_AUD_{}.bin", rand::random::<u32>()));
        let tmp_z = rom_path.with_extension(format!("{ext}.storm_tmp.{}", rand::random::<u32>()));
        let zh = crate::n3ds::z3ds::decompress_z3ds(rom_path, &tmp_raw)?;
        let res = (|| -> Result<()> {
            patch_ncch_banner_audio_in_place(&tmp_raw, bcwav_bytes)?;
            crate::n3ds::z3ds::compress_to_z3ds(&tmp_raw, &tmp_z, 9, Some(zh.metadata))?;
            Ok(())
        })();
        let _ = fs::remove_file(&tmp_raw);
        if let Err(e) = res {
            let _ = fs::remove_file(&tmp_z);
            return Err(e);
        }
        if rom_path.exists() { let _ = fs::remove_file(rom_path); }
        fs::rename(&tmp_z, rom_path)?;
        return Ok(());
    }
    let mut data = fs::read(rom_path)?;
    let (ncch_off, ncch_len) = locate_primary_ncch_span(&data)?;
    let ncch = &mut data[ncch_off..ncch_off + ncch_len];
    if (ncch[0x18F] & 0x04) == 0 {
        return Err(anyhow!("Encrypted NCCH must be decrypted before replacing banner audio"));
    }
    let exefs_off = (read_u32_le(ncch, 0x1A0) as usize) * 0x200;
    let exefs_sz = (read_u32_le(ncch, 0x1A4) as usize) * 0x200;
    let exefs_sb_sz = (read_u32_le(ncch, 0x1A8) as usize) * 0x200;
    if exefs_sz < 0x200 || exefs_off + exefs_sz > ncch.len() {
        return Err(anyhow!("Invalid ExeFS bounds in NCCH"));
    }
    let mut entries: Vec<(usize, String, Vec<u8>)> = Vec::new();
    let mut banner_idx = None;
    for i in 0..10 {
        let eo = exefs_off + i * 16;
        let name = std::str::from_utf8(&ncch[eo..eo + 8]).unwrap_or("").trim_end_matches('\0').to_string();
        if name.is_empty() { continue; }
        let off = read_u32_le(ncch, eo + 8) as usize;
        let sz = read_u32_le(ncch, eo + 12) as usize;
        let abs = exefs_off + 0x200 + off;
        if abs + sz > ncch.len() { return Err(anyhow!("Truncated ExeFS entry {name}")); }
        if name == "banner" { banner_idx = Some(entries.len()); }
        entries.push((i, name, ncch[abs..abs + sz].to_vec()));
    }
    let bi = banner_idx.ok_or_else(|| anyhow!("No 'banner' entry found in ExeFS"))?;
    let patched_banner = patch_cbmd_bcwav(&entries[bi].2, bcwav_bytes)?;
    entries[bi].2 = patched_banner;

    // Rebuild ExeFS inside existing allocated ExeFS space
    let mut new_exefs = vec![0u8; exefs_sz];
    let mut cursor = 0usize;
    for (slot, name, bytes) in &entries {
        let eo = slot * 16;
        let nb = name.as_bytes();
        let copy_len = nb.len().min(8);
        new_exefs[eo..eo + copy_len].copy_from_slice(&nb[..copy_len]);
        new_exefs[eo + 8..eo + 12].copy_from_slice(&(cursor as u32).to_le_bytes());
        new_exefs[eo + 12..eo + 16].copy_from_slice(&(bytes.len() as u32).to_le_bytes());
        let aligned_len = align_up(bytes.len() as u64, 0x200) as usize;
        if 0x200 + cursor + aligned_len > new_exefs.len() {
            return Err(anyhow!("Patched banner audio exceeds allocated ExeFS space ({} > {}). Use smaller BCWAV.", 0x200 + cursor + aligned_len, new_exefs.len()));
        }
        new_exefs[0x200 + cursor..0x200 + cursor + bytes.len()].copy_from_slice(bytes);
        let sha: [u8; 32] = Sha256::digest(bytes).into();
        let h_off = 0x1E0 - slot * 32;
        new_exefs[h_off..h_off + 32].copy_from_slice(&sha);
        cursor += aligned_len;
    }
    ncch[exefs_off..exefs_off + exefs_sz].copy_from_slice(&new_exefs);
    let sb_end = (exefs_off + exefs_sb_sz.max(0x200)).min(ncch.len());
    let sb_sha: [u8; 32] = Sha256::digest(&ncch[exefs_off..sb_end]).into();
    ncch[0x1C0..0x1E0].copy_from_slice(&sb_sha);
    fs::write(rom_path, data)?;
    Ok(())
}

#[derive(Debug, Clone, Default)]
pub struct Extract3dsSummary {
    pub partitions: usize,
    pub exefs_files: usize,
    pub romfs_files: usize,
}

/// Pure-Rust 3DS extractor (`.3ds`/`.cci`/`.cia`/`.cxi`/`.ncch` and Z3DS/B3DS wrappers)
/// extracting `exheader.bin`, `exefs/*`, and `romfs/*` without requiring Windows `ctrtool.exe`!
pub fn extract_3ds_container(path: &Path, out_dir: &Path, keys: Option<&crate::n3ds::crypto::ThreeDsKeySet>) -> Result<Extract3dsSummary> {
    fs::create_dir_all(out_dir)?;
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let tmp = std::env::temp_dir().join(format!("STORM_3DS_EX_{}", rand::random::<u32>()));
    fs::create_dir_all(&tmp)?;
    let res = (|| -> Result<Extract3dsSummary> {
        let src_path = if crate::n3ds::z3ds::is_z3ds_extension(&ext) {
            let p = tmp.join("unwrapped.bin");
            crate::n3ds::z3ds::decompress_z3ds(path, &p)?;
            p
        } else {
            path.to_path_buf()
        };
        let mut raw = fs::read(&src_path)?;
        let (ncch_off, ncch_len) = locate_primary_ncch_span(&raw)?;
        if let Some(ks) = keys {
            let _ = crate::n3ds::crypto::decrypt_ncch_in_place(&mut raw[ncch_off..ncch_off + ncch_len], ks);
        }
        let ncch = &raw[ncch_off..ncch_off + ncch_len];
        let mut summary = Extract3dsSummary { partitions: 1, exefs_files: 0, romfs_files: 0 };

        let exhdr_sz = read_u32_le(ncch, 0x180) as usize;
        if exhdr_sz > 0 && 0x200 + 0x800 <= ncch.len() {
            fs::write(out_dir.join("exheader.bin"), &ncch[0x200..0x200 + 0x800])?;
        }
        let exefs_off = (read_u32_le(ncch, 0x1A0) as usize) * 0x200;
        let exefs_sz = (read_u32_le(ncch, 0x1A4) as usize) * 0x200;
        if exefs_sz >= 0x200 && exefs_off + exefs_sz <= ncch.len() {
            let edir = out_dir.join("exefs");
            fs::create_dir_all(&edir)?;
            for i in 0..10 {
                let eo = exefs_off + i * 16;
                let name = std::str::from_utf8(&ncch[eo..eo + 8]).unwrap_or("").trim_end_matches('\0');
                if name.is_empty() { continue; }
                let off = read_u32_le(ncch, eo + 8) as usize;
                let sz = read_u32_le(ncch, eo + 12) as usize;
                let abs = exefs_off + 0x200 + off;
                if abs + sz <= ncch.len() {
                    fs::write(edir.join(name), &ncch[abs..abs + sz])?;
                    summary.exefs_files += 1;
                }
            }
        }
        let romfs_off = (read_u32_le(ncch, 0x1B0) as usize) * 0x200;
        let romfs_sz = (read_u32_le(ncch, 0x1B4) as usize) * 0x200;
        if romfs_sz >= 0x1000 && romfs_off + romfs_sz <= ncch.len() {
            let rfs = &ncch[romfs_off..romfs_off + romfs_sz];
            // 3DS RomFS IVFC magic at 0x00, level3 starts at 0x1000
            if &rfs[0..4] == b"IVFC" && rfs.len() > 0x1028 {
                let l3 = &rfs[0x1000..];
                let hdr_len = read_u32_le(l3, 0) as usize;
                if hdr_len == 0x28 {
                    let dir_meta_off = read_u32_le(l3, 0x0C) as usize;
                    let dir_meta_len = read_u32_le(l3, 0x10) as usize;
                    let file_meta_off = read_u32_le(l3, 0x1C) as usize;
                    let file_meta_len = read_u32_le(l3, 0x20) as usize;
                    let data_off = read_u32_le(l3, 0x24) as usize;
                    if dir_meta_off + dir_meta_len <= l3.len() && file_meta_off + file_meta_len <= l3.len() {
                        let rdir = out_dir.join("romfs");
                        fs::create_dir_all(&rdir)?;
                        let dmeta = &l3[dir_meta_off..dir_meta_off + dir_meta_len];
                        let fmeta = &l3[file_meta_off..file_meta_off + file_meta_len];
                        extract_3ds_romfs_dir(l3, dmeta, fmeta, data_off, 0, &rdir, &mut summary.romfs_files);
                    }
                }
            } else {
                fs::write(out_dir.join("romfs.bin"), rfs)?;
                summary.romfs_files = 1;
            }
        }
        Ok(summary)
    })();
    let _ = fs::remove_dir_all(&tmp);
    res
}

fn extract_3ds_romfs_dir(
    l3: &[u8],
    dmeta: &[u8],
    fmeta: &[u8],
    data_off: usize,
    dir_off: usize,
    out_path: &Path,
    count: &mut usize,
) {
    if dir_off + 0x18 > dmeta.len() { return; }
    let first_child = read_u32_le(dmeta, dir_off + 0x08);
    let first_file = read_u32_le(dmeta, dir_off + 0x0C);
    // Extract files in this dir
    let mut foff = first_file;
    while foff != 0xFFFF_FFFF && (foff as usize) + 0x20 <= fmeta.len() {
        let fo = foff as usize;
        let next_sib = read_u32_le(fmeta, fo + 0x04);
        let d_off = read_u64_le_local(fmeta, fo + 0x08) as usize;
        let d_len = read_u64_le_local(fmeta, fo + 0x10) as usize;
        let n_len = read_u32_le(fmeta, fo + 0x1C) as usize;
        if fo + 0x20 + n_len <= fmeta.len() {
            let name = read_utf16_cstr(&fmeta[fo + 0x20..fo + 0x20 + n_len]);
            let safe: String = name.chars().filter(|c| !matches!(c, '/' | '\\' | ':' | '\0')).collect();
            let abs = data_off + d_off;
            if !safe.is_empty() && abs + d_len <= l3.len() {
                if fs::write(out_path.join(safe), &l3[abs..abs + d_len]).is_ok() {
                    *count += 1;
                }
            }
        }
        foff = next_sib;
    }
    // Recurse subdirectories
    let mut coff = first_child;
    while coff != 0xFFFF_FFFF && (coff as usize) + 0x18 <= dmeta.len() {
        let co = coff as usize;
        let next_sib = read_u32_le(dmeta, co + 0x04);
        let n_len = read_u32_le(dmeta, co + 0x14) as usize;
        if co + 0x18 + n_len <= dmeta.len() {
            let name = read_utf16_cstr(&dmeta[co + 0x18..co + 0x18 + n_len]);
            let safe: String = name.chars().filter(|c| !matches!(c, '/' | '\\' | ':' | '\0')).collect();
            if !safe.is_empty() {
                let sub = out_path.join(safe);
                let _ = fs::create_dir_all(&sub);
                extract_3ds_romfs_dir(l3, dmeta, fmeta, data_off, co, &sub, count);
            }
        }
        coff = next_sib;
    }
}

fn read_u64_le_local(buf: &[u8], off: usize) -> u64 {
    let mut b = [0u8; 8];
    b.copy_from_slice(&buf[off..off + 8]);
    u64::from_le_bytes(b)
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

    #[test]
    fn wav_to_bcwav_and_cbmd_patch_roundtrip() {
        let mut wav = Vec::new();
        let samples: Vec<i16> = (0..1000).map(|i| ((i * 50) % 10000) as i16).collect();
        let data_sz = (samples.len() * 2) as u32;
        wav.extend_from_slice(b"RIFF");
        wav.extend_from_slice(&(36 + data_sz).to_le_bytes());
        wav.extend_from_slice(b"WAVEfmt ");
        wav.extend_from_slice(&16u32.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes()); // PCM
        wav.extend_from_slice(&1u16.to_le_bytes()); // mono
        wav.extend_from_slice(&32728u32.to_le_bytes());
        wav.extend_from_slice(&(32728u32 * 2).to_le_bytes());
        wav.extend_from_slice(&2u16.to_le_bytes());
        wav.extend_from_slice(&16u16.to_le_bytes());
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&data_sz.to_le_bytes());
        for s in samples { wav.extend_from_slice(&s.to_le_bytes()); }

        let cwav = wav_to_bcwav(&wav).unwrap();
        assert_eq!(&cwav[0..4], b"CWAV");
        assert_eq!(read_u32_le(&cwav, 0x08), 0x0201_0000);
        assert_eq!(read_u32_le(&cwav, 0x0C) as usize, cwav.len());

        let mut banner = vec![0u8; 0x100];
        banner[0..4].copy_from_slice(b"CBMD");
        banner[0x84..0x88].copy_from_slice(&0xE0u32.to_le_bytes());
        let patched = patch_cbmd_bcwav(&banner, &wav).unwrap();
        assert_eq!(read_u32_le(&patched, 0x84), 0xE0);
        assert_eq!(&patched[0xE0..0xE4], b"CWAV");
    }
}
