//! 100% Native Rust 3DS NCSD/NCCH/CIA/3DSX inspector, trimmer, SMDH icon/title editor,
//! CBMD/BCWAV banner patcher, BLZ decompressor, IPS/BPS ExeFS patcher, and streaming RomFS/ExeFS extractor.
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use anyhow::{anyhow, Result};
use sha2::{Digest, Sha256};
use walkdir::WalkDir;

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
    let en_val = title_en.map(str::trim).filter(|s| !s.is_empty());
    let ru_val = title_ru.map(str::trim).filter(|s| !s.is_empty());
    let pub_val = publisher.map(str::trim).filter(|s| !s.is_empty());

    // Update EN (slot 1) and RU (slot 11) without clobbering JP (0) or EU (2..5) slots
    if let Some(en) = en_val {
        let base = 0x08 + 1 * 0x200;
        write_utf16_cstr(&mut data[base..base + 0x80], en);
        write_utf16_cstr(&mut data[base + 0x80..base + 0x180], en);
    }
    if let Some(ru) = ru_val {
        let base = 0x08 + 11 * 0x200;
        write_utf16_cstr(&mut data[base..base + 0x80], ru);
        write_utf16_cstr(&mut data[base + 0x80..base + 0x180], ru);
    }
    if let Some(p) = pub_val {
        for slot in [1usize, 11usize] {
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
            let mut ver = 0u16;
            let mut tmd_chunk0_enc = false;
            if off_tmd + 0x200 <= file_size {
                let mut tmd = vec![0u8; tmd_sz.min(0x2000) as usize];
                f.seek(SeekFrom::Start(off_tmd))?;
                if f.read_exact(&mut tmd).is_ok() {
                    let sig = u32::from_be_bytes([tmd[0], tmd[1], tmd[2], tmd[3]]);
                    let body = match sig {
                        0x010000 | 0x010003 => 0x240,
                        0x010001 | 0x010004 => 0x140,
                        0x010002 | 0x010005 => 0x80,
                        _ => 0x140,
                    };
                    if body + 0x9E <= tmd.len() {
                        tid = u64::from_be_bytes([
                            tmd[body + 0x4C], tmd[body + 0x4D], tmd[body + 0x4E], tmd[body + 0x4F],
                            tmd[body + 0x50], tmd[body + 0x51], tmd[body + 0x52], tmd[body + 0x53],
                        ]);
                        ver = u16::from_be_bytes([tmd[body + 0x9C], tmd[body + 0x9D]]);
                    }
                    let chunk0 = body + 0xC4 + 0x900;
                    if chunk0 + 0x08 <= tmd.len() {
                        tmd_chunk0_enc = (u16::from_be_bytes([tmd[chunk0 + 0x06], tmd[chunk0 + 0x07]]) & 0x0001) != 0;
                    }
                }
            }
            let mut smdh = if meta_sz >= 0x400 + SMDH_SIZE as u64 && off_meta + 0x400 + SMDH_SIZE as u64 <= file_size {
                let mut sb = vec![0u8; SMDH_SIZE];
                f.seek(SeekFrom::Start(off_meta + 0x400))?;
                f.read_exact(&mut sb).ok().map(|_| sb)
            } else { None };
            let mut is_enc = tmd_chunk0_enc;
            if content_sz >= 0x200 && off_content + 0x200 <= file_size {
                let mut ncch = [0u8; 0x200];
                f.seek(SeekFrom::Start(off_content))?;
                if f.read_exact(&mut ncch).is_ok() {
                    if &ncch[0x100..0x104] == b"NCCH" {
                        let ncch_enc = (ncch[0x18F] & 0x04) == 0;
                        is_enc |= ncch_enc;
                        if ver == 0 {
                            ver = read_u16_le(&ncch, 0x112);
                        }
                        if smdh.is_none() && !ncch_enc {
                            smdh = try_read_ncch_smdh(&mut f, off_content, &ncch);
                        }
                    } else {
                        is_enc = true;
                    }
                }
            }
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
                version: ver,
                is_encrypted: is_enc,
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
        if let Err(e) = crate::storage::replace_file_atomically(&tmp_dst, dst) {
            let _ = fs::remove_file(&tmp_dst);
            return Err(e);
        }
    }
    Ok(orig - trim_end)
}

/// Patches SMDH inside an unencrypted NCCH (and recalculates ExeFS icon SHA-256 + NCCH superblock hash).
pub fn patch_ncch_smdh_in_place(ncch_path: &Path, title_en: Option<&str>, title_ru: Option<&str>, publisher: Option<&str>) -> Result<()> {
    patch_ncch_smdh_in_place_ext(ncch_path, title_en, title_ru, publisher, None, None, None)
}

const STREAM_BUF_LEN: usize = 1024 * 1024;

#[derive(Debug, Clone)]
enum ContainerKind {
    Ncch {
        ncch_len: u64,
    },
    Ncsd {
        ncch_off: u64,
        ncch_len: u64,
        file_len: u64,
    },
    Cia {
        hdr_sz: u64,
        cert_off: u64,
        cert_sz: u64,
        tik_off: u64,
        tik_sz: u64,
        tmd_off: u64,
        tmd_sz: u64,
        content_off: u64,
        content_sz: u64,
        meta_off: u64,
        meta_sz: u64,
        ncch_len: u64,
        file_len: u64,
    },
}

impl ContainerKind {
    fn ncch_span(&self) -> (u64, u64) {
        match *self {
            ContainerKind::Ncch { ncch_len, .. } => (0, ncch_len),
            ContainerKind::Ncsd { ncch_off, ncch_len, .. } => (ncch_off, ncch_len),
            ContainerKind::Cia { content_off, ncch_len, .. } => (content_off, ncch_len),
        }
    }
}

fn probe_container_file(f: &mut File) -> Result<ContainerKind> {
    let file_len = f.metadata()?.len();
    f.seek(SeekFrom::Start(0))?;
    let mut head = vec![0u8; file_len.min(0x4000) as usize];
    f.read_exact(&mut head)?;

    if head.len() >= 0x200 && &head[0x100..0x104] == b"NCCH" {
        return Ok(ContainerKind::Ncch {
            ncch_len: file_len,
        });
    }
    if head.len() >= 0x200 && &head[0x100..0x104] == b"NCSD" {
        let off = (read_u32_le(&head, 0x120) as u64) * 0x200;
        let sz = (read_u32_le(&head, 0x124) as u64) * 0x200;
        if sz >= 0x200 && off.saturating_add(sz) <= file_len {
            let mut ncch_hdr = [0u8; 0x200];
            f.seek(SeekFrom::Start(off))?;
            if f.read_exact(&mut ncch_hdr).is_ok() && &ncch_hdr[0x100..0x104] == b"NCCH" {
                return Ok(ContainerKind::Ncsd {
                    ncch_off: off,
                    ncch_len: sz,
                    file_len,
                });
            }
        }
    }
    if head.len() >= 0x2020 && read_u32_le(&head, 0x00) == 0x2020 {
        let hdr_sz = 0x2020u64;
        let cert_sz = read_u32_le(&head, 0x08) as u64;
        let tik_sz = read_u32_le(&head, 0x0C) as u64;
        let tmd_sz = read_u32_le(&head, 0x10) as u64;
        let meta_sz = read_u32_le(&head, 0x14) as u64;
        let content_sz = read_u64_le(&head, 0x18);
        let cert_off = align_up(hdr_sz, 64);
        let tik_off = align_up(cert_off + cert_sz, 64);
        let tmd_off = align_up(tik_off + tik_sz, 64);
        let content_off = align_up(tmd_off + tmd_sz, 64);
        let meta_off = align_up(content_off + content_sz, 64);
        if content_off + 0x200 <= file_len {
            let mut ncch_hdr = [0u8; 0x200];
            f.seek(SeekFrom::Start(content_off))?;
            if f.read_exact(&mut ncch_hdr).is_ok() && &ncch_hdr[0x100..0x104] == b"NCCH" {
                let hdr_ncch_sz = (read_u32_le(&ncch_hdr, 0x104) as u64) * 0x200;
                let max_avail = if content_sz > 0 {
                    content_sz.min(file_len - content_off)
                } else {
                    file_len - content_off
                };
                let ncch_len = if hdr_ncch_sz >= 0x200 {
                    hdr_ncch_sz.min(max_avail)
                } else {
                    max_avail
                };
                return Ok(ContainerKind::Cia {
                    hdr_sz,
                    cert_off,
                    cert_sz,
                    tik_off,
                    tik_sz,
                    tmd_off,
                    tmd_sz,
                    content_off,
                    content_sz: max_avail,
                    meta_off,
                    meta_sz,
                    ncch_len,
                    file_len,
                });
            }
        }
    }
    Err(anyhow!("Not a valid unencrypted 3DS NCCH/NCSD/CIA file"))
}

fn sibling_tmp_path(target: &Path, tag: &str) -> PathBuf {
    let fname = target.file_name().and_then(|n| n.to_str()).unwrap_or("rom.bin");
    let parent = target.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or_else(|| Path::new("."));
    parent.join(format!(".{fname}.{tag}.{}.tmp", rand::random::<u32>()))
}

fn copy_exact_streaming(src: &mut File, src_off: u64, dst: &mut File, len: u64, buf: &mut [u8]) -> Result<()> {
    src.seek(SeekFrom::Start(src_off))?;
    let mut left = len;
    while left > 0 {
        let want = buf.len().min(left as usize);
        src.read_exact(&mut buf[..want])?;
        dst.write_all(&buf[..want])?;
        left -= want as u64;
    }
    Ok(())
}

fn write_zeros_streaming(dst: &mut File, len: u64) -> Result<()> {
    if len == 0 {
        return Ok(());
    }
    let zeros = vec![0u8; (len as usize).min(65536)];
    let mut left = len;
    while left > 0 {
        let want = zeros.len().min(left as usize);
        dst.write_all(&zeros[..want])?;
        left -= want as u64;
    }
    Ok(())
}

fn hash_file_span(f: &mut File, off: u64, len: u64, buf: &mut [u8]) -> Result<[u8; 32]> {
    f.seek(SeekFrom::Start(off))?;
    let mut hasher = Sha256::new();
    let mut left = len;
    while left > 0 {
        let want = buf.len().min(left as usize);
        f.read_exact(&mut buf[..want])?;
        hasher.update(&buf[..want]);
        left -= want as u64;
    }
    Ok(hasher.finalize().into())
}

fn tmd_hdr_offset(tmd: &[u8]) -> usize {
    if tmd.len() < 4 {
        return 0x140;
    }
    let sig = u32::from_be_bytes([tmd[0], tmd[1], tmd[2], tmd[3]]);
    match sig {
        0x0001_0000 | 0x0001_0003 => 0x240,
        0x0001_0001 | 0x0001_0004 => 0x140,
        0x0001_0002 | 0x0001_0005 => 0x80,
        _ => 0x140,
    }
}

fn update_tmd_chunk0(tmd: &mut [u8], new_size: u64, new_sha256: &[u8; 32]) {
    let hdr = tmd_hdr_offset(tmd);
    if hdr + 0xC4 + 0x900 + 0x30 > tmd.len() {
        return;
    }
    let count = u16::from_be_bytes([tmd[hdr + 0x9E], tmd[hdr + 0x9F]]) as usize;
    if count == 0 {
        return;
    }
    let chunks_start = hdr + 0xC4 + 0x900;
    let chunks_end = chunks_start + count * 0x30;
    if chunks_end > tmd.len() {
        return;
    }
    tmd[chunks_start + 0x08..chunks_start + 0x10].copy_from_slice(&new_size.to_be_bytes());
    tmd[chunks_start + 0x10..chunks_start + 0x30].copy_from_slice(new_sha256);
    let chunk_hash: [u8; 32] = Sha256::digest(&tmd[chunks_start..chunks_end]).into();
    let info_off = hdr + 0xC4;
    tmd[info_off + 0x04..info_off + 0x24].copy_from_slice(&chunk_hash);
    let info_hash: [u8; 32] = Sha256::digest(&tmd[info_off..info_off + 0x900]).into();
    tmd[hdr + 0xA4..hdr + 0xC4].copy_from_slice(&info_hash);
}

fn update_cia_in_place_hashes(f: &mut File, kind: &ContainerKind, updated_smdh: Option<&[u8]>, buf: &mut [u8]) -> Result<()> {
    let ContainerKind::Cia {
        tmd_off,
        tmd_sz,
        content_off,
        ncch_len,
        meta_off,
        meta_sz,
        file_len,
        ..
    } = *kind
    else {
        return Ok(());
    };
    if let Some(smdh) = updated_smdh {
        if smdh.len() >= SMDH_SIZE
            && meta_sz >= 0x400 + SMDH_SIZE as u64
            && meta_off + 0x400 + SMDH_SIZE as u64 <= file_len
        {
            f.seek(SeekFrom::Start(meta_off + 0x400))?;
            f.write_all(&smdh[..SMDH_SIZE])?;
        }
    }
    if tmd_sz >= 0x140 + 0xC4 + 0x900 + 0x30 && tmd_sz <= 16 * 1024 * 1024 && tmd_off.saturating_add(tmd_sz) <= file_len {
        let new_sha = hash_file_span(f, content_off, ncch_len, buf)?;
        let mut tmd = vec![0u8; tmd_sz as usize];
        f.seek(SeekFrom::Start(tmd_off))?;
        f.read_exact(&mut tmd)?;
        update_tmd_chunk0(&mut tmd, ncch_len, &new_sha);
        f.seek(SeekFrom::Start(tmd_off))?;
        f.write_all(&tmd)?;
    }
    Ok(())
}

/// Extended SMDH patcher using streaming File I/O (never loads multi-GB ROMs into RAM).
/// Supports `.cxi`/`.ncch`/`.3ds`/`.cci`/`.cia`, transparent Z3DS unwrap/recompress,
/// custom 48x48 icon bytes, badge preset/text overlay, and full ExeFS/NCCH/CIA SHA-256 updates.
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
        let tmp_z = sibling_tmp_path(rom_path, "z3ds_smdh");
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
        if let Err(e) = crate::storage::replace_file_atomically(&tmp_z, rom_path) {
            let _ = fs::remove_file(&tmp_z);
            return Err(e);
        }
        return Ok(());
    }

    let mut f = OpenOptions::new().read(true).write(true).open(rom_path)?;
    let kind = probe_container_file(&mut f)?;
    let (ncch_off, ncch_len) = kind.ncch_span();

    let mut ncch_hdr = [0u8; 0x200];
    f.seek(SeekFrom::Start(ncch_off))?;
    f.read_exact(&mut ncch_hdr)?;
    if (ncch_hdr[0x18F] & 0x04) == 0 {
        return Err(anyhow!("Encrypted NCCH must be decrypted before patching SMDH"));
    }

    let exefs_off = (read_u32_le(&ncch_hdr, 0x1A0) as u64) * 0x200;
    let exefs_sz = (read_u32_le(&ncch_hdr, 0x1A4) as u64) * 0x200;
    let exefs_sb_sz = (read_u32_le(&ncch_hdr, 0x1A8) as u64) * 0x200;
    if exefs_sz < 0x200 || exefs_off.saturating_add(exefs_sz) > ncch_len {
        return Err(anyhow!("Invalid ExeFS bounds in NCCH"));
    }

    let mut exefs_hdr = [0u8; 0x200];
    f.seek(SeekFrom::Start(ncch_off + exefs_off))?;
    f.read_exact(&mut exefs_hdr)?;

    for i in 0..10 {
        let eo = i * 16;
        let name = std::str::from_utf8(&exefs_hdr[eo..eo + 8]).unwrap_or("").trim_end_matches('\0');
        let off = read_u32_le(&exefs_hdr, eo + 8) as u64;
        let sz = read_u32_le(&exefs_hdr, eo + 12) as u64;
        if name == "icon" && sz >= SMDH_SIZE as u64 {
            let abs = exefs_off + 0x200 + off;
            if abs.saturating_add(sz) > ncch_len {
                break;
            }
            let mut smdh = vec![0u8; SMDH_SIZE];
            f.seek(SeekFrom::Start(ncch_off + abs))?;
            f.read_exact(&mut smdh)?;
            patch_smdh(&mut smdh, title_en, title_ru, publisher, true)?;

            let has_preset = badge_preset.map(|s| !s.trim().is_empty()).unwrap_or(false);
            let has_text = badge_text.map(|s| !s.trim().is_empty()).unwrap_or(false);
            let want_icon = custom_icon_bytes.is_some() || has_preset || has_text;
            if want_icon {
                let base_png: Option<Vec<u8>> = if let Some(raw_ic) = custom_icon_bytes {
                    Some(raw_ic.to_vec())
                } else {
                    let cur48 = decode_smdh_icon_48(&smdh);
                    rgba48_to_png(&cur48)
                };
                if let Some(mut ic_bytes) = base_png {
                    if has_preset || has_text {
                        if let Ok(base_img) = image::load_from_memory(&ic_bytes) {
                            let canvas256 = base_img.resize_exact(256, 256, image::imageops::FilterType::Lanczos3);
                            let mut png256 = Vec::new();
                            if canvas256.write_to(&mut std::io::Cursor::new(&mut png256), image::ImageFormat::Png).is_ok() {
                                let bp = badge_preset
                                    .map(str::trim)
                                    .filter(|s| !s.is_empty())
                                    .unwrap_or("bottom_right");
                                if let Ok(badged) = crate::hacpack::overlay_badge_on_image(
                                    &png256,
                                    badge_text.unwrap_or("").trim(),
                                    bp,
                                    false,
                                ) {
                                    ic_bytes = badged;
                                }
                            }
                        }
                    }
                    if let Ok(img) = image::load_from_memory(&ic_bytes) {
                        let rgba48 = img.resize_exact(48, 48, image::imageops::FilterType::Lanczos3).to_rgba8();
                        encode_smdh_icon_from_rgba48(&mut smdh, rgba48.as_raw());
                    }
                }
            }

            // Write patched SMDH in place
            f.seek(SeekFrom::Start(ncch_off + abs))?;
            f.write_all(&smdh)?;

            // Recompute icon entry SHA-256 (streaming tail if icon entry is larger than SMDH_SIZE)
            let mut buf = vec![0u8; STREAM_BUF_LEN.min(65536)];
            let new_sha = if sz == SMDH_SIZE as u64 {
                Sha256::digest(&smdh).into()
            } else {
                hash_file_span(&mut f, ncch_off + abs, sz, &mut buf)?
            };
            let h_off = 0x1E0 - i * 32;
            exefs_hdr[h_off..h_off + 32].copy_from_slice(&new_sha);
            f.seek(SeekFrom::Start(ncch_off + exefs_off))?;
            f.write_all(&exefs_hdr)?;

            // Recompute ExeFS superblock SHA-256 streaming
            let sb_len = exefs_sb_sz.max(0x200).min(ncch_len - exefs_off);
            let sb_sha = hash_file_span(&mut f, ncch_off + exefs_off, sb_len, &mut buf)?;
            ncch_hdr[0x1C0..0x1E0].copy_from_slice(&sb_sha);
            f.seek(SeekFrom::Start(ncch_off))?;
            f.write_all(&ncch_hdr)?;

            // Update CIA Meta SMDH and TMD chunk 0 hash if applicable
            update_cia_in_place_hashes(&mut f, &kind, Some(&smdh), &mut buf)?;
            f.flush()?;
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

enum ExefsEntrySource {
    Existing { abs_off: u64, size: u64 },
    ReplacementBytes(Vec<u8>),
    ReplacementFile { path: PathBuf, size: u64 },
}

struct ExefsPlanEntry {
    slot: usize,
    name: String,
    source: ExefsEntrySource,
}

impl ExefsPlanEntry {
    fn size(&self) -> u64 {
        match &self.source {
            ExefsEntrySource::Existing { size, .. } => *size,
            ExefsEntrySource::ReplacementBytes(b) => b.len() as u64,
            ExefsEntrySource::ReplacementFile { size, .. } => *size,
        }
    }
}

fn read_exefs_entry_list(f: &mut File, ncch_off: u64, ncch_len: u64, exefs_off: u64, exefs_sz: u64) -> Result<Vec<(usize, String, u64, u64)>> {
    if exefs_sz < 0x200 || exefs_off.saturating_add(exefs_sz) > ncch_len {
        return Err(anyhow!("Invalid ExeFS bounds in NCCH"));
    }
    let mut hdr = [0u8; 0x200];
    f.seek(SeekFrom::Start(ncch_off + exefs_off))?;
    f.read_exact(&mut hdr)?;
    let mut out = Vec::new();
    for i in 0..10 {
        let eo = i * 16;
        let name = std::str::from_utf8(&hdr[eo..eo + 8]).unwrap_or("").trim_end_matches('\0').to_string();
        if name.is_empty() {
            continue;
        }
        let off = read_u32_le(&hdr, eo + 8) as u64;
        let sz = read_u32_le(&hdr, eo + 12) as u64;
        let abs = exefs_off + 0x200 + off;
        if abs.saturating_add(sz) > ncch_len {
            return Err(anyhow!("Truncated ExeFS entry {name}"));
        }
        out.push((i, name, ncch_off + abs, sz));
    }
    Ok(out)
}

fn write_rebuilt_exefs_streaming(
    src: &mut File,
    dst: &mut File,
    dst_exefs_off: u64,
    entries: &[ExefsPlanEntry],
    exefs_sb_sz_hint: u64,
    buf: &mut [u8],
) -> Result<(u64, u64, [u8; 32])> {
    let mut new_hdr = [0u8; 0x200];
    let mut cursor = 0u64;
    dst.seek(SeekFrom::Start(dst_exefs_off + 0x200))?;

    for entry in entries {
        if entry.slot >= 10 {
            return Err(anyhow!("ExeFS slot index out of bounds: {}", entry.slot));
        }
        let sz = entry.size();
        let eo = entry.slot * 16;
        let nb = entry.name.as_bytes();
        let copy_len = nb.len().min(8);
        new_hdr[eo..eo + copy_len].copy_from_slice(&nb[..copy_len]);
        new_hdr[eo + 8..eo + 12].copy_from_slice(&(cursor as u32).to_le_bytes());
        new_hdr[eo + 12..eo + 16].copy_from_slice(&(sz as u32).to_le_bytes());

        let mut hasher = Sha256::new();
        match &entry.source {
            ExefsEntrySource::Existing { abs_off, size } => {
                src.seek(SeekFrom::Start(*abs_off))?;
                let mut left = *size;
                while left > 0 {
                    let want = buf.len().min(left as usize);
                    src.read_exact(&mut buf[..want])?;
                    hasher.update(&buf[..want]);
                    dst.write_all(&buf[..want])?;
                    left -= want as u64;
                }
            }
            ExefsEntrySource::ReplacementBytes(bytes) => {
                hasher.update(bytes);
                dst.write_all(bytes)?;
            }
            ExefsEntrySource::ReplacementFile { path, size } => {
                let mut rf = File::open(path)?;
                let mut left = *size;
                while left > 0 {
                    let want = buf.len().min(left as usize);
                    rf.read_exact(&mut buf[..want])?;
                    hasher.update(&buf[..want]);
                    dst.write_all(&buf[..want])?;
                    left -= want as u64;
                }
            }
        }
        let aligned_len = align_up(sz, 0x200);
        write_zeros_streaming(dst, aligned_len - sz)?;
        let sha: [u8; 32] = hasher.finalize().into();
        let h_off = 0x1E0 - entry.slot * 32;
        new_hdr[h_off..h_off + 32].copy_from_slice(&sha);
        cursor += aligned_len;
    }

    let new_exefs_sz = align_up(0x200 + cursor, 0x200);
    dst.seek(SeekFrom::Start(dst_exefs_off))?;
    dst.write_all(&new_hdr)?;

    let sb_len = exefs_sb_sz_hint.max(0x200).min(new_exefs_sz);
    let sb_sha = if sb_len <= 0x200 {
        Sha256::digest(&new_hdr[..sb_len as usize]).into()
    } else {
        // Caller computes multi-sector ExeFS superblock SHA-256 after flushing out
        [0u8; 32]
    };
    Ok((new_exefs_sz, sb_len, sb_sha))
}

fn finalize_ncch_in_container_streaming(
    mut src: File,
    kind: &ContainerKind,
    out_path: &Path,
    new_ncch_hdr: &[u8; 0x200],
    new_ncch_len: u64,
    tmp_path: &Path,
    mut out: File,
    buf: &mut [u8],
) -> Result<()> {
    let (old_ncch_off, old_ncch_len) = kind.ncch_span();
    let old_ncch_end = old_ncch_off + old_ncch_len;

    match *kind {
        ContainerKind::Ncch { .. } => {
            out.seek(SeekFrom::Start(0))?;
            out.write_all(new_ncch_hdr)?;
            out.flush()?;
            drop(out);
            drop(src);
        }
        ContainerKind::Ncsd { file_len, .. } => {
            // Write updated partition 0 size & shifted partition offsets in NCSD header
            let mut ncsd_hdr = vec![0u8; old_ncch_off as usize];
            src.seek(SeekFrom::Start(0))?;
            src.read_exact(&mut ncsd_hdr)?;
            let tail_len = file_len.saturating_sub(old_ncch_end);
            out.seek(SeekFrom::Start(old_ncch_off + new_ncch_len))?;
            copy_exact_streaming(&mut src, old_ncch_end, &mut out, tail_len, buf)?;

            let delta_units = (new_ncch_len as i64 - old_ncch_len as i64) / 0x200;
            let new_p0_units = (new_ncch_len / 0x200) as u32;
            ncsd_hdr[0x124..0x128].copy_from_slice(&new_p0_units.to_le_bytes());
            for p in 1..8 {
                let pe = 0x120 + p * 8;
                let po_u = read_u32_le(&ncsd_hdr, pe);
                let ps_u = read_u32_le(&ncsd_hdr, pe + 4);
                if ps_u > 0 && (po_u as u64) * 0x200 >= old_ncch_end {
                    let shifted = (po_u as i64 + delta_units).max(0) as u32;
                    ncsd_hdr[pe..pe + 4].copy_from_slice(&shifted.to_le_bytes());
                }
            }
            let new_total = old_ncch_off + new_ncch_len + tail_len;
            let total_units = (align_up(new_total, 0x200) / 0x200) as u32;
            ncsd_hdr[0x104..0x108].copy_from_slice(&total_units.to_le_bytes());

            out.seek(SeekFrom::Start(0))?;
            out.write_all(&ncsd_hdr)?;
            out.seek(SeekFrom::Start(old_ncch_off))?;
            out.write_all(new_ncch_hdr)?;
            out.flush()?;
            drop(out);
            drop(src);
        }
        ContainerKind::Cia {
            hdr_sz,
            cert_off,
            cert_sz,
            tik_off,
            tik_sz,
            tmd_off,
            tmd_sz,
            content_off,
            content_sz,
            meta_off,
            meta_sz,
            file_len,
            ..
        } => {
            let rem_content = content_sz.saturating_sub(old_ncch_len);
            let new_content_sz = new_ncch_len + rem_content;
            out.seek(SeekFrom::Start(content_off + new_ncch_len))?;
            if rem_content > 0 {
                copy_exact_streaming(&mut src, content_off + old_ncch_len, &mut out, rem_content, buf)?;
            }
            let content_pad = align_up(new_content_sz, 64) - new_content_sz;
            write_zeros_streaming(&mut out, content_pad)?;
            if meta_sz > 0 && meta_off.saturating_add(meta_sz) <= file_len {
                copy_exact_streaming(&mut src, meta_off, &mut out, meta_sz, buf)?;
                let meta_pad = align_up(meta_sz, 64) - meta_sz;
                write_zeros_streaming(&mut out, meta_pad)?;
            }

            // Copy header/cert/tik/tmd and update CIA content_size + TMD chunk 0
            let mut hdr = vec![0u8; hdr_sz as usize];
            src.seek(SeekFrom::Start(0))?;
            src.read_exact(&mut hdr)?;
            hdr[0x18..0x20].copy_from_slice(&new_content_sz.to_le_bytes());
            out.seek(SeekFrom::Start(0))?;
            out.write_all(&hdr)?;
            write_zeros_streaming(&mut out, align_up(hdr_sz, 64) - hdr_sz)?;

            out.seek(SeekFrom::Start(cert_off))?;
            copy_exact_streaming(&mut src, cert_off, &mut out, cert_sz, buf)?;
            write_zeros_streaming(&mut out, align_up(cert_sz, 64) - cert_sz)?;

            out.seek(SeekFrom::Start(tik_off))?;
            copy_exact_streaming(&mut src, tik_off, &mut out, tik_sz, buf)?;
            write_zeros_streaming(&mut out, align_up(tik_sz, 64) - tik_sz)?;

            if tmd_sz > 16 * 1024 * 1024 {
                return Err(anyhow!("CIA TMD size exceeds 16 MiB cap: {tmd_sz}"));
            }
            let mut tmd = vec![0u8; tmd_sz as usize];
            src.seek(SeekFrom::Start(tmd_off))?;
            src.read_exact(&mut tmd)?;
            drop(src);

            out.seek(SeekFrom::Start(content_off))?;
            out.write_all(new_ncch_hdr)?;
            out.flush()?;
            drop(out);

            // Reopen tmp to hash updated partition 0 cleanly and write TMD
            let mut rw = OpenOptions::new().read(true).write(true).open(tmp_path)?;
            let new_sha = hash_file_span(&mut rw, content_off, new_ncch_len, buf)?;
            update_tmd_chunk0(&mut tmd, new_ncch_len, &new_sha);
            rw.seek(SeekFrom::Start(tmd_off))?;
            rw.write_all(&tmd)?;
            rw.flush()?;
            drop(rw);
        }
    }

    crate::storage::replace_file_atomically(tmp_path, out_path)?;
    Ok(())
}

/// Replaces the CBMD banner audio (`BCWAV`) inside `.cxi`/`.ncch`/`.3ds`/`.cci`/`.cia` ExeFS `"banner"` entry
/// using streaming File I/O. When the new audio exceeds the original banner entry size, rebuilds the ExeFS
/// header, entries, ExeFS superblock hash, and NCCH/container headers cleanly via temp file + atomic rename.
pub fn patch_ncch_banner_audio_in_place(rom_path: &Path, bcwav_bytes: &[u8]) -> Result<()> {
    let ext = rom_path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    if crate::n3ds::z3ds::is_z3ds_extension(&ext) {
        let tmp_raw = std::env::temp_dir().join(format!("STORM_Z3DS_AUD_{}.bin", rand::random::<u32>()));
        let tmp_z = sibling_tmp_path(rom_path, "z3ds_aud");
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
        if let Err(e) = crate::storage::replace_file_atomically(&tmp_z, rom_path) {
            let _ = fs::remove_file(&tmp_z);
            return Err(e);
        }
        return Ok(());
    }

    let mut src = File::open(rom_path)?;
    let kind = probe_container_file(&mut src)?;
    let (ncch_off, ncch_len) = kind.ncch_span();

    let mut ncch_hdr = [0u8; 0x200];
    src.seek(SeekFrom::Start(ncch_off))?;
    src.read_exact(&mut ncch_hdr)?;
    if (ncch_hdr[0x18F] & 0x04) == 0 {
        return Err(anyhow!("Encrypted NCCH must be decrypted before replacing banner audio"));
    }

    let exefs_off = (read_u32_le(&ncch_hdr, 0x1A0) as u64) * 0x200;
    let exefs_sz = (read_u32_le(&ncch_hdr, 0x1A4) as u64) * 0x200;
    let exefs_sb_sz = (read_u32_le(&ncch_hdr, 0x1A8) as u64) * 0x200;
    let raw_entries = read_exefs_entry_list(&mut src, ncch_off, ncch_len, exefs_off, exefs_sz)?;

    let bi = raw_entries
        .iter()
        .position(|(_, name, _, _)| name == "banner")
        .ok_or_else(|| anyhow!("No 'banner' entry found in ExeFS"))?;
    let (b_slot, _, b_abs_off, b_old_sz) = raw_entries[bi];
    let mut old_banner = vec![0u8; b_old_sz as usize];
    src.seek(SeekFrom::Start(b_abs_off))?;
    src.read_exact(&mut old_banner)?;
    let patched_banner = patch_cbmd_bcwav(&old_banner, bcwav_bytes)?;

    let old_slot_aligned = align_up(b_old_sz, 0x200);
    let new_slot_aligned = align_up(patched_banner.len() as u64, 0x200);

    // Fast path: replacement fits within the existing aligned banner slot (true in-place write)
    if new_slot_aligned <= old_slot_aligned {
        drop(src);
        let mut f = OpenOptions::new().read(true).write(true).open(rom_path)?;
        let mut exefs_hdr = [0u8; 0x200];
        f.seek(SeekFrom::Start(ncch_off + exefs_off))?;
        f.read_exact(&mut exefs_hdr)?;

        f.seek(SeekFrom::Start(b_abs_off))?;
        f.write_all(&patched_banner)?;
        let pad = old_slot_aligned - patched_banner.len() as u64;
        write_zeros_streaming(&mut f, pad)?;

        let eo = b_slot * 16;
        exefs_hdr[eo + 12..eo + 16].copy_from_slice(&(patched_banner.len() as u32).to_le_bytes());
        let sha: [u8; 32] = Sha256::digest(&patched_banner).into();
        let h_off = 0x1E0 - b_slot * 32;
        exefs_hdr[h_off..h_off + 32].copy_from_slice(&sha);
        f.seek(SeekFrom::Start(ncch_off + exefs_off))?;
        f.write_all(&exefs_hdr)?;

        let mut buf = vec![0u8; STREAM_BUF_LEN.min(65536)];
        let sb_len = exefs_sb_sz.max(0x200).min(ncch_len - exefs_off);
        let sb_sha = hash_file_span(&mut f, ncch_off + exefs_off, sb_len, &mut buf)?;
        ncch_hdr[0x1C0..0x1E0].copy_from_slice(&sb_sha);
        f.seek(SeekFrom::Start(ncch_off))?;
        f.write_all(&ncch_hdr)?;
        update_cia_in_place_hashes(&mut f, &kind, None, &mut buf)?;
        f.flush()?;
        return Ok(());
    }

    // Rebuild path: banner grew beyond its original aligned slot (streaming via temp file + atomic rename)
    let plan: Vec<ExefsPlanEntry> = raw_entries
        .into_iter()
        .enumerate()
        .map(|(idx, (slot, name, abs_off, sz))| ExefsPlanEntry {
            slot,
            name,
            source: if idx == bi {
                ExefsEntrySource::ReplacementBytes(patched_banner.clone())
            } else {
                ExefsEntrySource::Existing { abs_off, size: sz }
            },
        })
        .collect();

    let tmp_path = sibling_tmp_path(rom_path, "banner_aud");
    let res = (|| -> Result<()> {
        let mut out = OpenOptions::new().read(true).write(true).create(true).truncate(true).open(&tmp_path)?;
        let mut buf = vec![0u8; STREAM_BUF_LEN];

        // Copy pre-ExeFS region of NCCH (header placeholder + ExHeader + Logo/Plain if before ExeFS)
        out.seek(SeekFrom::Start(ncch_off))?;
        copy_exact_streaming(&mut src, ncch_off, &mut out, exefs_off, &mut buf)?;

        let sb_hint = if exefs_sb_sz == exefs_sz { u64::MAX } else { exefs_sb_sz };
        let (new_exefs_sz, sb_len, mut sb_sha) =
            write_rebuilt_exefs_streaming(&mut src, &mut out, ncch_off + exefs_off, &plan, sb_hint, &mut buf)?;

        let old_exefs_end = exefs_off + exefs_sz;
        let new_exefs_end = exefs_off + new_exefs_sz;
        let tail_len = ncch_len.saturating_sub(old_exefs_end);
        let new_ncch_len = align_up(new_exefs_end + tail_len, 0x200);

        // Copy everything in NCCH after old ExeFS (RomFS, trailing regions, padding)
        out.seek(SeekFrom::Start(ncch_off + new_exefs_end))?;
        copy_exact_streaming(&mut src, ncch_off + old_exefs_end, &mut out, tail_len, &mut buf)?;
        write_zeros_streaming(&mut out, new_ncch_len - (new_exefs_end + tail_len))?;

        let actual_sb_len = if sb_hint == u64::MAX { new_exefs_sz } else { sb_len.min(new_exefs_sz) };
        if actual_sb_len > 0x200 {
            out.flush()?;
            sb_sha = hash_file_span(&mut out, ncch_off + exefs_off, actual_sb_len, &mut buf)?;
        }

        let delta_units = (new_exefs_sz as i64 - exefs_sz as i64) / 0x200;
        let old_exefs_end_units = old_exefs_end / 0x200;
        ncch_hdr[0x104..0x108].copy_from_slice(&((new_ncch_len / 0x200) as u32).to_le_bytes());
        ncch_hdr[0x1A4..0x1A8].copy_from_slice(&((new_exefs_sz / 0x200) as u32).to_le_bytes());
        if sb_hint == u64::MAX {
            ncch_hdr[0x1A8..0x1AC].copy_from_slice(&((new_exefs_sz / 0x200) as u32).to_le_bytes());
        }
        // Shift any region offsets located at or after the old ExeFS end
        for off_field in [0x190usize, 0x198, 0x1B0] {
            let sz_field = off_field + 4;
            let reg_off_u = read_u32_le(&ncch_hdr, off_field);
            let reg_sz_u = read_u32_le(&ncch_hdr, sz_field);
            if reg_sz_u > 0 && reg_off_u as u64 >= old_exefs_end_units {
                let shifted = (reg_off_u as i64 + delta_units).max(0) as u32;
                ncch_hdr[off_field..off_field + 4].copy_from_slice(&shifted.to_le_bytes());
            }
        }
        ncch_hdr[0x1C0..0x1E0].copy_from_slice(&sb_sha);

        finalize_ncch_in_container_streaming(src, &kind, rom_path, &ncch_hdr, new_ncch_len, &tmp_path, out, &mut buf)
    })();
    if res.is_err() {
        let _ = fs::remove_file(&tmp_path);
    }
    res
}

#[derive(Debug, Clone, Default)]
pub struct Extract3dsSummary {
    pub partitions: usize,
    pub exefs_files: usize,
    pub romfs_files: usize,
}

/// Decompresses a Nintendo 3DS ExeFS `.code` BLZ (Backward LZSS) buffer in pure Rust.
/// Footer layout (last 8 bytes):
/// - `u32 LE` at `len - 8`: `header_len = (val >> 24)` (`8..=comp_size`),
///   `comp_size = (val & 0x00FF_FFFF)` (compressed chunk length ending at EOF).
/// - `u32 LE` at `len - 4`: `original_bottom_diff` (`out_len = data.len() + diff`).
pub fn decompress_blz(data: &[u8]) -> Result<Vec<u8>> {
    if data.len() < 8 {
        return Err(anyhow!("BLZ buffer too small ({} bytes)", data.len()));
    }
    let total_len = data.len();
    let top_and_bottom = read_u32_le(data, total_len - 8);
    let extra_len = read_u32_le(data, total_len - 4) as usize;
    if top_and_bottom == 0 && extra_len == 0 {
        return Ok(data.to_vec());
    }
    let header_len = (top_and_bottom >> 24) as usize;
    let comp_size = (top_and_bottom & 0x00FF_FFFF) as usize;
    if comp_size == 0 {
        return Ok(data.to_vec());
    }
    if header_len < 8 || header_len > comp_size || comp_size > total_len {
        return Err(anyhow!(
            "Invalid BLZ footer (header_len={header_len}, comp_size={comp_size}, total={total_len})"
        ));
    }
    let out_len = total_len
        .checked_add(extra_len)
        .ok_or_else(|| anyhow!("BLZ uncompressed size overflow"))?;
    if out_len > 256 * 1024 * 1024 {
        return Err(anyhow!("BLZ uncompressed size exceeds safety cap ({out_len} bytes)"));
    }

    let comp_start = total_len - comp_size;
    let mut out = vec![0u8; out_len];
    if comp_start > 0 {
        out[..comp_start].copy_from_slice(&data[..comp_start]);
    }

    let mut in_pos = total_len - header_len;
    let mut out_pos = out_len;

    while in_pos > comp_start && out_pos > comp_start {
        in_pos -= 1;
        let mut flags = data[in_pos];
        for _ in 0..8 {
            if in_pos <= comp_start || out_pos <= comp_start {
                break;
            }
            if (flags & 0x80) == 0 {
                in_pos -= 1;
                out_pos -= 1;
                out[out_pos] = data[in_pos];
            } else {
                if in_pos < comp_start + 2 {
                    return Err(anyhow!("Truncated BLZ back-reference token"));
                }
                in_pos -= 1;
                let hi = data[in_pos] as usize;
                in_pos -= 1;
                let lo = data[in_pos] as usize;
                let copy_len = (hi >> 4) + 3;
                let disp = (((hi & 0x0F) << 8) | lo) + 3;
                if out_pos < comp_start + copy_len {
                    return Err(anyhow!("BLZ back-reference underflows output buffer"));
                }
                for _ in 0..copy_len {
                    out_pos -= 1;
                    let src_idx = out_pos + disp;
                    if src_idx >= out_len {
                        return Err(anyhow!("BLZ back-reference out of bounds (idx={src_idx}, len={out_len})"));
                    }
                    out[out_pos] = out[src_idx];
                }
            }
            flags <<= 1;
        }
    }
    Ok(out)
}

fn resolve_ncch_ctr_keys(
    ncch_hdr: &[u8; 0x200],
    keys: Option<&crate::n3ds::crypto::ThreeDsKeySet>,
) -> Option<([u8; 16], [u8; 16], u64)> {
    let flags7 = ncch_hdr[0x18F];
    if (flags7 & 0x04) != 0 {
        return None; // Already decrypted (NoCrypto)
    }
    let ks = keys?;
    let is_fixed = (flags7 & 0x01) != 0;
    let uses_seed = (flags7 & 0x20) != 0;
    let part_id = read_u64_le(ncch_hdr, 0x108);
    let prog_id = read_u64_le(ncch_hdr, 0x118);
    let mut key_y = [0u8; 16];
    key_y.copy_from_slice(&ncch_hdr[0x00..0x10]);

    let key0 = if is_fixed {
        [0u8; 16]
    } else {
        let &kx = ks.slot_keys_x.get(&0x2C)?;
        crate::n3ds::crypto::derive_normal_key(kx, u128::from_be_bytes(key_y))
    };
    let slot_sec = crate::n3ds::crypto::ThreeDsKeySet::secondary_key_slot(ncch_hdr[0x18B]);
    let key1 = if is_fixed {
        [0u8; 16]
    } else {
        let key_y_sec = if uses_seed {
            ks.compute_seed_key_y(prog_id, &key_y)?
        } else {
            key_y
        };
        if ncch_hdr[0x18B] != 0 {
            let &kx = ks.slot_keys_x.get(&slot_sec)?;
            crate::n3ds::crypto::derive_normal_key(kx, u128::from_be_bytes(key_y_sec))
        } else if uses_seed {
            let &kx0 = ks.slot_keys_x.get(&0x2C)?;
            crate::n3ds::crypto::derive_normal_key(kx0, u128::from_be_bytes(key_y_sec))
        } else {
            key0
        }
    };
    Some((key0, key1, part_id))
}

fn read_ncch_section_slice(
    f: &mut File,
    section_abs_off: u64,
    rel_off: u64,
    dst: &mut [u8],
    ctr_params: Option<(&[u8; 16], u64, u8)>,
) -> Result<()> {
    f.seek(SeekFrom::Start(section_abs_off + rel_off))?;
    f.read_exact(dst)?;
    if let Some((key, part_id, sec_type)) = ctr_params {
        crate::n3ds::crypto::apply_ncch_ctr_at(key, part_id, sec_type, rel_off as usize, dst);
    }
    Ok(())
}

fn stream_ncch_section_to_file(
    f: &mut File,
    section_abs_off: u64,
    rel_off: u64,
    len: u64,
    dst_path: &Path,
    ctr_params: Option<(&[u8; 16], u64, u8)>,
    buf: &mut [u8],
) -> Result<()> {
    if let Some(p) = dst_path.parent() {
        fs::create_dir_all(p)?;
    }
    let mut out = File::create(dst_path)?;
    let mut cur = 0u64;
    while cur < len {
        let want = buf.len().min((len - cur) as usize);
        read_ncch_section_slice(f, section_abs_off, rel_off + cur, &mut buf[..want], ctr_params)?;
        out.write_all(&buf[..want])?;
        cur += want as u64;
    }
    out.flush()?;
    Ok(())
}

/// Pure-Rust streaming 3DS extractor (`.3ds`/`.cci`/`.cia`/`.cxi`/`.ncch` and Z3DS wrappers)
/// extracting all present NCSD/CIA partitions (`0=Game`, `1=Manual`, `2=DLP`, `7=Update`, etc.)
/// using bounded-RAM streaming I/O without any external `.exe` tools.
pub fn extract_3ds_container(
    path: &Path,
    out_dir: &Path,
    keys: Option<&crate::n3ds::crypto::ThreeDsKeySet>,
) -> Result<Extract3dsSummary> {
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

        let (partitions, _) = crate::n3ds::packer::probe_container_partitions(&src_path)?;
        let mut f = File::open(&src_path)?;
        let mut buf = vec![0u8; STREAM_BUF_LEN];
        let mut summary = Extract3dsSummary::default();

        for (p_idx, (slot, _cid, ncch_off, ncch_len)) in partitions.into_iter().enumerate() {
            let part_dir = if p_idx == 0 {
                out_dir.to_path_buf()
            } else {
                let sub = match slot {
                    1 => "partition_1_manual".to_string(),
                    2 => "partition_2_dlp".to_string(),
                    6 => "partition_6_n3ds_update".to_string(),
                    7 => "partition_7_update".to_string(),
                    n => format!("partition_{n}"),
                };
                let d = out_dir.join(sub);
                fs::create_dir_all(&d)?;
                d
            };

            let mut ncch_hdr = [0u8; 0x200];
            f.seek(SeekFrom::Start(ncch_off))?;
            f.read_exact(&mut ncch_hdr)?;
            if &ncch_hdr[0x100..0x104] != b"NCCH" {
                continue;
            }
            let ctr_keys = resolve_ncch_ctr_keys(&ncch_hdr, keys);
            let is_still_encrypted = (ncch_hdr[0x18F] & 0x04) == 0 && ctr_keys.is_none();
            summary.partitions += 1;

            let exhdr_sz = read_u32_le(&ncch_hdr, 0x180) as u64;
            if exhdr_sz > 0 && 0x200 + 0x800 <= ncch_len && !is_still_encrypted {
                let ctr1 = ctr_keys.as_ref().map(|(k0, _, pid)| (k0, *pid, 1u8));
                let mut exh = vec![0u8; 0x800];
                read_ncch_section_slice(&mut f, ncch_off + 0x200, 0, &mut exh, ctr1)?;
                fs::write(part_dir.join("exheader.bin"), &exh)?;
            }

            let exefs_off = (read_u32_le(&ncch_hdr, 0x1A0) as u64) * 0x200;
            let exefs_sz = (read_u32_le(&ncch_hdr, 0x1A4) as u64) * 0x200;
            if exefs_sz >= 0x200 && exefs_off.saturating_add(exefs_sz) <= ncch_len && !is_still_encrypted {
                let edir = part_dir.join("exefs");
                fs::create_dir_all(&edir)?;
                let ctr_hdr = ctr_keys.as_ref().map(|(k0, _, pid)| (k0, *pid, 2u8));
                let mut exefs_hdr = [0u8; 0x200];
                read_ncch_section_slice(&mut f, ncch_off + exefs_off, 0, &mut exefs_hdr, ctr_hdr)?;
                for i in 0..10 {
                    let eo = i * 16;
                    let name = std::str::from_utf8(&exefs_hdr[eo..eo + 8]).unwrap_or("").trim_end_matches('\0');
                    if name.is_empty() {
                        continue;
                    }
                    let safe_name: String = name.chars().filter(|c| !matches!(c, '/' | '\\' | ':' | '\0')).collect();
                    if safe_name.is_empty() || safe_name == "." || safe_name == ".." {
                        continue;
                    }
                    let off = read_u32_le(&exefs_hdr, eo + 8) as u64;
                    let sz = read_u32_le(&exefs_hdr, eo + 12) as u64;
                    let rel = 0x200u64.saturating_add(off);
                    if rel.saturating_add(sz) <= exefs_sz {
                        let entry_ctr = ctr_keys.as_ref().map(|(k0, k1, pid)| {
                            let k = if name == ".code" { k1 } else { k0 };
                            (k, *pid, 2u8)
                        });
                        stream_ncch_section_to_file(
                            &mut f,
                            ncch_off + exefs_off,
                            rel,
                            sz,
                            &edir.join(&safe_name),
                            entry_ctr,
                            &mut buf,
                        )?;
                        summary.exefs_files += 1;
                    }
                }
            }

            let romfs_off = (read_u32_le(&ncch_hdr, 0x1B0) as u64) * 0x200;
            let romfs_sz = (read_u32_le(&ncch_hdr, 0x1B4) as u64) * 0x200;
            if romfs_sz >= 0x1000 && romfs_off.saturating_add(romfs_sz) <= ncch_len && !is_still_encrypted {
                let ctr3 = ctr_keys.as_ref().map(|(_, k1, pid)| (k1, *pid, 3u8));
                let mut magic = [0u8; 4];
                read_ncch_section_slice(&mut f, ncch_off + romfs_off, 0, &mut magic, ctr3)?;
                if &magic == b"IVFC" && romfs_sz > 0x1028 {
                    let mut l3_hdr = [0u8; 0x28];
                    read_ncch_section_slice(&mut f, ncch_off + romfs_off, 0x1000, &mut l3_hdr, ctr3)?;
                    let hdr_len = read_u32_le(&l3_hdr, 0) as usize;
                    if hdr_len == 0x28 {
                        let dir_meta_off = read_u32_le(&l3_hdr, 0x0C) as u64;
                        let dir_meta_len = read_u32_le(&l3_hdr, 0x10) as usize;
                        let file_meta_off = read_u32_le(&l3_hdr, 0x1C) as u64;
                        let file_meta_len = read_u32_le(&l3_hdr, 0x20) as usize;
                        let data_off = read_u32_le(&l3_hdr, 0x24) as u64;
                        let l3_max = romfs_sz.saturating_sub(0x1000);
                        if dir_meta_off.saturating_add(dir_meta_len as u64) <= l3_max
                            && file_meta_off.saturating_add(file_meta_len as u64) <= l3_max
                            && dir_meta_len <= 64 * 1024 * 1024
                            && file_meta_len <= 64 * 1024 * 1024
                        {
                            let mut dmeta = vec![0u8; dir_meta_len];
                            read_ncch_section_slice(&mut f, ncch_off + romfs_off, 0x1000 + dir_meta_off, &mut dmeta, ctr3)?;
                            let mut fmeta = vec![0u8; file_meta_len];
                            read_ncch_section_slice(&mut f, ncch_off + romfs_off, 0x1000 + file_meta_off, &mut fmeta, ctr3)?;
                            let rdir = part_dir.join("romfs");
                            fs::create_dir_all(&rdir)?;
                            extract_3ds_romfs_dir_streaming(
                                &mut f,
                                ncch_off + romfs_off,
                                romfs_sz,
                                &dmeta,
                                &fmeta,
                                data_off,
                                0,
                                &rdir,
                                ctr3,
                                &mut buf,
                                &mut summary.romfs_files,
                            )?;
                        }
                    }
                } else {
                    stream_ncch_section_to_file(
                        &mut f,
                        ncch_off + romfs_off,
                        0,
                        romfs_sz,
                        &part_dir.join("romfs.bin"),
                        ctr3,
                        &mut buf,
                    )?;
                    summary.romfs_files += 1;
                }
            }
        }
        Ok(summary)
    })();
    let _ = fs::remove_dir_all(&tmp);
    res
}

#[allow(clippy::too_many_arguments)]
fn extract_3ds_romfs_dir_streaming(
    f: &mut File,
    romfs_abs_off: u64,
    romfs_sz: u64,
    dmeta: &[u8],
    fmeta: &[u8],
    data_off: u64,
    dir_off: usize,
    out_path: &Path,
    ctr3: Option<(&[u8; 16], u64, u8)>,
    buf: &mut [u8],
    count: &mut usize,
) -> Result<()> {
    let mut visited_dirs = std::collections::HashSet::new();
    let mut visited_files = std::collections::HashSet::new();
    extract_3ds_romfs_dir_streaming_inner(
        f, romfs_abs_off, romfs_sz, dmeta, fmeta, data_off, dir_off, out_path, ctr3, buf, count,
        &mut visited_dirs, &mut visited_files, 0,
    )
}

#[allow(clippy::too_many_arguments)]
fn extract_3ds_romfs_dir_streaming_inner(
    f: &mut File,
    romfs_abs_off: u64,
    romfs_sz: u64,
    dmeta: &[u8],
    fmeta: &[u8],
    data_off: u64,
    dir_off: usize,
    out_path: &Path,
    ctr3: Option<(&[u8; 16], u64, u8)>,
    buf: &mut [u8],
    count: &mut usize,
    visited_dirs: &mut std::collections::HashSet<usize>,
    visited_files: &mut std::collections::HashSet<usize>,
    depth: usize,
) -> Result<()> {
    if depth > 128 || dir_off + 0x18 > dmeta.len() || !visited_dirs.insert(dir_off) {
        return Ok(());
    }
    let first_child = read_u32_le(dmeta, dir_off + 0x08);
    let first_file = read_u32_le(dmeta, dir_off + 0x0C);

    let mut foff = first_file;
    while foff != 0xFFFF_FFFF && (foff as usize) + 0x20 <= fmeta.len() {
        let fo = foff as usize;
        if !visited_files.insert(fo) { break; }
        let next_sib = read_u32_le(fmeta, fo + 0x04);
        let d_off = read_u64_le(fmeta, fo + 0x08);
        let d_len = read_u64_le(fmeta, fo + 0x10);
        let n_len = read_u32_le(fmeta, fo + 0x1C) as usize;
        if fo + 0x20 + n_len <= fmeta.len() {
            let name = read_utf16_cstr(&fmeta[fo + 0x20..fo + 0x20 + n_len]);
            let safe: String = name.chars().filter(|c| !matches!(c, '/' | '\\' | ':' | '\0')).collect();
            let rel = 0x1000u64.saturating_add(data_off).saturating_add(d_off);
            if !safe.is_empty() && safe != "." && safe != ".." && rel.saturating_add(d_len) <= romfs_sz {
                if stream_ncch_section_to_file(f, romfs_abs_off, rel, d_len, &out_path.join(safe), ctr3, buf).is_ok() {
                    *count += 1;
                }
            }
        }
        foff = next_sib;
    }

    let mut coff = first_child;
    while coff != 0xFFFF_FFFF && (coff as usize) + 0x18 <= dmeta.len() {
        let co = coff as usize;
        let next_sib = read_u32_le(dmeta, co + 0x04);
        let n_len = read_u32_le(dmeta, co + 0x14) as usize;
        if co + 0x18 + n_len <= dmeta.len() {
            let name = read_utf16_cstr(&dmeta[co + 0x18..co + 0x18 + n_len]);
            let safe: String = name.chars().filter(|c| !matches!(c, '/' | '\\' | ':' | '\0')).collect();
            if !safe.is_empty() && safe != "." && safe != ".." {
                let sub = out_path.join(safe);
                let _ = fs::create_dir_all(&sub);
                extract_3ds_romfs_dir_streaming_inner(
                    f,
                    romfs_abs_off,
                    romfs_sz,
                    dmeta,
                    fmeta,
                    data_off,
                    co,
                    &sub,
                    ctr3,
                    buf,
                    count,
                    visited_dirs,
                    visited_files,
                    depth + 1,
                )?;
            }
        }
        coff = next_sib;
    }
    Ok(())
}

fn read_utf16_exact(bytes: &[u8]) -> String {
    let mut u16s = Vec::with_capacity(bytes.len() / 2);
    for ch in bytes.chunks_exact(2) {
        u16s.push(u16::from_le_bytes([ch[0], ch[1]]));
    }
    String::from_utf16_lossy(&u16s)
}

enum RomfsFileSrc {
    Existing { abs_off: u64, size: u64 },
    ModFile { path: PathBuf, size: u64 },
}

fn romfs_calc_hash(parent_off: u32, name_u16: &[u16]) -> u32 {
    let mut hash = parent_off ^ 123_456_789u32;
    for &ch in name_u16 {
        hash = hash.rotate_right(5);
        hash ^= ch as u32;
    }
    hash
}

fn romfs_hash_bucket_count(count: usize) -> usize {
    if count < 3 {
        return 3;
    }
    if count < 19 {
        return count | 1;
    }
    let mut c = count;
    while c % 2 == 0 || c % 3 == 0 || c % 5 == 0 || c % 7 == 0 || c % 11 == 0 || c % 13 == 0 || c % 17 == 0 {
        c += 1;
    }
    c
}

fn ensure_romfs_dir(dirs: &mut BTreeMap<String, Vec<String>>, files: &mut BTreeMap<String, Vec<(String, RomfsFileSrc)>>, dir_path: &str) {
    if dirs.contains_key(dir_path) {
        return;
    }
    dirs.insert(dir_path.to_string(), Vec::new());
    files.entry(dir_path.to_string()).or_default();
    if !dir_path.is_empty() {
        let (parent, name) = match dir_path.rsplit_once('/') {
            Some((p, n)) => (p, n),
            None => ("", dir_path),
        };
        ensure_romfs_dir(dirs, files, parent);
        if let Some(children) = dirs.get_mut(parent) {
            if !children.iter().any(|c| c == name) {
                children.push(name.to_string());
            }
        }
    }
}

fn collect_existing_romfs_tree(
    f: &mut File,
    romfs_abs_off: u64,
    romfs_sz: u64,
    dirs: &mut BTreeMap<String, Vec<String>>,
    files: &mut BTreeMap<String, Vec<(String, RomfsFileSrc)>>,
) -> Result<()> {
    if romfs_sz < 0x1028 {
        return Err(anyhow!("Invalid existing RomFS size"));
    }
    let mut magic = [0u8; 4];
    f.seek(SeekFrom::Start(romfs_abs_off))?;
    f.read_exact(&mut magic)?;
    if &magic != b"IVFC" {
        return Err(anyhow!("Existing RomFS does not have IVFC magic"));
    }
    let l3_abs = romfs_abs_off + 0x1000;
    let mut l3_hdr = [0u8; 0x28];
    f.seek(SeekFrom::Start(l3_abs))?;
    f.read_exact(&mut l3_hdr)?;
    if read_u32_le(&l3_hdr, 0) != 0x28 {
        return Err(anyhow!("Unsupported RomFS Level 3 header length"));
    }
    let dir_meta_off = read_u32_le(&l3_hdr, 0x0C) as usize;
    let dir_meta_len = read_u32_le(&l3_hdr, 0x10) as usize;
    let file_meta_off = read_u32_le(&l3_hdr, 0x1C) as usize;
    let file_meta_len = read_u32_le(&l3_hdr, 0x20) as usize;
    let data_off = read_u32_le(&l3_hdr, 0x24) as u64;
    let max_l3 = romfs_sz.saturating_sub(0x1000);
    let dir_end = dir_meta_off
        .checked_add(dir_meta_len)
        .ok_or_else(|| anyhow!("RomFS dir metadata table offset overflow"))?;
    let file_end = file_meta_off
        .checked_add(file_meta_len)
        .ok_or_else(|| anyhow!("RomFS file metadata table offset overflow"))?;
    if dir_end as u64 > max_l3 || file_end as u64 > max_l3 {
        return Err(anyhow!("RomFS metadata tables exceed partition bounds"));
    }

    let mut dmeta = vec![0u8; dir_meta_len];
    f.seek(SeekFrom::Start(l3_abs + dir_meta_off as u64))?;
    f.read_exact(&mut dmeta)?;
    let mut fmeta = vec![0u8; file_meta_len];
    f.seek(SeekFrom::Start(l3_abs + file_meta_off as u64))?;
    f.read_exact(&mut fmeta)?;

    fn walk_dir(
        dmeta: &[u8],
        fmeta: &[u8],
        l3_abs: u64,
        data_off: u64,
        dir_off: usize,
        rel_dir: &str,
        dirs: &mut BTreeMap<String, Vec<String>>,
        files: &mut BTreeMap<String, Vec<(String, RomfsFileSrc)>>,
        visited_dirs: &mut std::collections::HashSet<usize>,
        visited_files: &mut std::collections::HashSet<usize>,
        depth: usize,
    ) {
        if depth > 128 || dir_off + 0x18 > dmeta.len() || !visited_dirs.insert(dir_off) {
            return;
        }
        ensure_romfs_dir(dirs, files, rel_dir);
        let first_child = read_u32_le(dmeta, dir_off + 0x08);
        let first_file = read_u32_le(dmeta, dir_off + 0x0C);

        let mut foff = first_file;
        while foff != 0xFFFF_FFFF && (foff as usize) + 0x20 <= fmeta.len() {
            let fo = foff as usize;
            if !visited_files.insert(fo) { break; }
            let next_sib = read_u32_le(fmeta, fo + 0x04);
            let d_off = read_u64_le(fmeta, fo + 0x08);
            let d_len = read_u64_le(fmeta, fo + 0x10);
            let n_len = read_u32_le(fmeta, fo + 0x1C) as usize;
            if fo + 0x20 + n_len <= fmeta.len() {
                let name = read_utf16_exact(&fmeta[fo + 0x20..fo + 0x20 + n_len]);
                if !name.is_empty() {
                    let list = files.entry(rel_dir.to_string()).or_default();
                    list.push((
                        name,
                        RomfsFileSrc::Existing {
                            abs_off: l3_abs + data_off + d_off,
                            size: d_len,
                        },
                    ));
                }
            }
            foff = next_sib;
        }

        let mut coff = first_child;
        while coff != 0xFFFF_FFFF && (coff as usize) + 0x18 <= dmeta.len() {
            let co = coff as usize;
            let next_sib = read_u32_le(dmeta, co + 0x04);
            let n_len = read_u32_le(dmeta, co + 0x14) as usize;
            if co + 0x18 + n_len <= dmeta.len() {
                let name = read_utf16_exact(&dmeta[co + 0x18..co + 0x18 + n_len]);
                if !name.is_empty() {
                    let child_rel = if rel_dir.is_empty() {
                        name
                    } else {
                        format!("{rel_dir}/{name}")
                    };
                    walk_dir(dmeta, fmeta, l3_abs, data_off, co, &child_rel, dirs, files, visited_dirs, visited_files, depth + 1);
                }
            }
            coff = next_sib;
        }
    }

    let mut visited_dirs = std::collections::HashSet::new();
    let mut visited_files = std::collections::HashSet::new();
    walk_dir(&dmeta, &fmeta, l3_abs, data_off, 0, "", dirs, files, &mut visited_dirs, &mut visited_files, 0);
    Ok(())
}

fn write_romfs_ivfc_streaming(
    src: &mut File,
    dst: &mut File,
    dst_romfs_off: u64,
    dirs: &BTreeMap<String, Vec<String>>,
    files: &BTreeMap<String, Vec<(String, RomfsFileSrc)>>,
    buf: &mut [u8],
) -> Result<(u64, u64, [u8; 32])> {
    // Pass 1: assign metadata offsets for all directories and files deterministically
    let mut dir_offsets: BTreeMap<String, u32> = BTreeMap::new();
    let mut dir_list: Vec<String> = Vec::new();
    let mut cur_dir_off = 0u32;
    for path in dirs.keys() {
        let name = path.rsplit_once('/').map(|(_, n)| n).unwrap_or(path.as_str());
        let name_bytes = name.encode_utf16().count() * 2;
        dir_offsets.insert(path.clone(), cur_dir_off);
        dir_list.push(path.clone());
        cur_dir_off += align_up((0x18 + name_bytes) as u64, 4) as u32;
    }

    let mut file_entries: Vec<(String, String, u32, &RomfsFileSrc)> = Vec::new();
    let mut dir_first_file: BTreeMap<String, u32> = BTreeMap::new();
    let mut file_next_sib: Vec<u32> = Vec::new();
    let mut cur_file_off = 0u32;
    for (dir_path, flist) in files {
        let mut prev_idx: Option<usize> = None;
        for (fname, fsrc) in flist {
            let idx = file_entries.len();
            if prev_idx.is_none() {
                dir_first_file.insert(dir_path.clone(), cur_file_off);
            } else if let Some(pi) = prev_idx {
                file_next_sib[pi] = cur_file_off;
            }
            let name_bytes = fname.encode_utf16().count() * 2;
            file_entries.push((dir_path.clone(), fname.clone(), cur_file_off, fsrc));
            file_next_sib.push(0xFFFF_FFFF);
            cur_file_off += align_up((0x20 + name_bytes) as u64, 4) as u32;
            prev_idx = Some(idx);
        }
    }

    // Pass 2: build directory metadata + hash table
    let dir_bucket_cnt = romfs_hash_bucket_count(dir_list.len());
    let mut dir_buckets = vec![0xFFFF_FFFFu32; dir_bucket_cnt];
    let mut dir_meta = vec![0u8; cur_dir_off as usize];
    for path in &dir_list {
        let my_off = dir_offsets.get(path).copied().unwrap_or(0);
        let parent_path = path.rsplit_once('/').map(|(p, _)| p).unwrap_or("");
        let parent_off = if path.is_empty() { 0 } else { dir_offsets.get(parent_path).copied().unwrap_or(0) };
        let name = if path.is_empty() {
            ""
        } else {
            path.rsplit_once('/').map(|(_, n)| n).unwrap_or(path.as_str())
        };
        let name_u16: Vec<u16> = name.encode_utf16().collect();

        // Sibling linkage via parent's child list
        let mut next_sib = 0xFFFF_FFFFu32;
        if !path.is_empty() {
            if let Some(sibs) = dirs.get(parent_path) {
                if let Some(pos) = sibs.iter().position(|c| c == name) {
                    if let Some(next_name) = sibs.get(pos + 1) {
                        let next_path = if parent_path.is_empty() {
                            next_name.clone()
                        } else {
                            format!("{parent_path}/{next_name}")
                        };
                        if let Some(&no) = dir_offsets.get(&next_path) {
                            next_sib = no;
                        }
                    }
                }
            }
        }
        let first_child = dirs
            .get(path)
            .and_then(|v| v.first())
            .and_then(|cn| {
                let cp = if path.is_empty() {
                    cn.clone()
                } else {
                    format!("{path}/{cn}")
                };
                dir_offsets.get(&cp).copied()
            })
            .unwrap_or(0xFFFF_FFFF);
        let first_file = dir_first_file.get(path).copied().unwrap_or(0xFFFF_FFFF);

        let b_idx = (romfs_calc_hash(parent_off, &name_u16) as usize) % dir_bucket_cnt;
        let next_hash = dir_buckets[b_idx];
        dir_buckets[b_idx] = my_off;

        let o = my_off as usize;
        dir_meta[o..o + 4].copy_from_slice(&parent_off.to_le_bytes());
        dir_meta[o + 4..o + 8].copy_from_slice(&next_sib.to_le_bytes());
        dir_meta[o + 8..o + 12].copy_from_slice(&first_child.to_le_bytes());
        dir_meta[o + 12..o + 16].copy_from_slice(&first_file.to_le_bytes());
        dir_meta[o + 16..o + 20].copy_from_slice(&next_hash.to_le_bytes());
        dir_meta[o + 20..o + 24].copy_from_slice(&((name_u16.len() * 2) as u32).to_le_bytes());
        for (i, u) in name_u16.iter().enumerate() {
            dir_meta[o + 24 + i * 2..o + 26 + i * 2].copy_from_slice(&u.to_le_bytes());
        }
    }

    // Pass 3: build file metadata + hash table + compute file data offsets
    let file_bucket_cnt = romfs_hash_bucket_count(file_entries.len());
    let mut file_buckets = vec![0xFFFF_FFFFu32; file_bucket_cnt];
    let mut file_meta = vec![0u8; cur_file_off as usize];
    let mut data_cursor = 0u64;
    let mut file_data_offsets: Vec<u64> = Vec::with_capacity(file_entries.len());
    for (idx, (dir_path, fname, my_off, fsrc)) in file_entries.iter().enumerate() {
        let parent_off = dir_offsets.get(dir_path).copied().unwrap_or(0);
        let name_u16: Vec<u16> = fname.encode_utf16().collect();
        let size = match fsrc {
            RomfsFileSrc::Existing { size, .. } => *size,
            RomfsFileSrc::ModFile { size, .. } => *size,
        };
        let d_off = align_up(data_cursor, 0x10);
        file_data_offsets.push(d_off);
        data_cursor = d_off + size;

        let b_idx = (romfs_calc_hash(parent_off, &name_u16) as usize) % file_bucket_cnt;
        let next_hash = file_buckets[b_idx];
        file_buckets[b_idx] = *my_off;

        let o = *my_off as usize;
        file_meta[o..o + 4].copy_from_slice(&parent_off.to_le_bytes());
        file_meta[o + 4..o + 8].copy_from_slice(&file_next_sib[idx].to_le_bytes());
        file_meta[o + 8..o + 16].copy_from_slice(&d_off.to_le_bytes());
        file_meta[o + 16..o + 24].copy_from_slice(&size.to_le_bytes());
        file_meta[o + 24..o + 28].copy_from_slice(&next_hash.to_le_bytes());
        file_meta[o + 28..o + 32].copy_from_slice(&((name_u16.len() * 2) as u32).to_le_bytes());
        for (i, u) in name_u16.iter().enumerate() {
            file_meta[o + 32 + i * 2..o + 34 + i * 2].copy_from_slice(&u.to_le_bytes());
        }
    }

    let dir_hash_off = 0x28u32;
    let dir_hash_len = (dir_buckets.len() * 4) as u32;
    let dir_meta_off = dir_hash_off + dir_hash_len;
    let dir_meta_len = dir_meta.len() as u32;
    let file_hash_off = dir_meta_off + dir_meta_len;
    let file_hash_len = (file_buckets.len() * 4) as u32;
    let file_meta_off = file_hash_off + file_hash_len;
    let file_meta_len = file_meta.len() as u32;
    let data_off = align_up((file_meta_off + file_meta_len) as u64, 0x10) as u32;

    let mut l3_hdr = [0u8; 0x28];
    l3_hdr[0x00..0x04].copy_from_slice(&0x28u32.to_le_bytes());
    l3_hdr[0x04..0x08].copy_from_slice(&dir_hash_off.to_le_bytes());
    l3_hdr[0x08..0x0C].copy_from_slice(&dir_hash_len.to_le_bytes());
    l3_hdr[0x0C..0x10].copy_from_slice(&dir_meta_off.to_le_bytes());
    l3_hdr[0x10..0x14].copy_from_slice(&dir_meta_len.to_le_bytes());
    l3_hdr[0x14..0x18].copy_from_slice(&file_hash_off.to_le_bytes());
    l3_hdr[0x18..0x1C].copy_from_slice(&file_hash_len.to_le_bytes());
    l3_hdr[0x1C..0x20].copy_from_slice(&file_meta_off.to_le_bytes());
    l3_hdr[0x20..0x24].copy_from_slice(&file_meta_len.to_le_bytes());
    l3_hdr[0x24..0x28].copy_from_slice(&data_off.to_le_bytes());

    // Stream Level 3 starting at dst_romfs_off + 0x1000
    let l3_abs = dst_romfs_off + 0x1000;
    dst.seek(SeekFrom::Start(l3_abs))?;
    dst.write_all(&l3_hdr)?;
    for &b in &dir_buckets {
        dst.write_all(&b.to_le_bytes())?;
    }
    dst.write_all(&dir_meta)?;
    for &b in &file_buckets {
        dst.write_all(&b.to_le_bytes())?;
    }
    dst.write_all(&file_meta)?;
    let meta_end = (file_meta_off + file_meta_len) as u64;
    write_zeros_streaming(dst, data_off as u64 - meta_end)?;

    let mut written_data = 0u64;
    for (idx, (_, _, _, fsrc)) in file_entries.iter().enumerate() {
        let target_d = file_data_offsets[idx];
        if target_d > written_data {
            write_zeros_streaming(dst, target_d - written_data)?;
            written_data = target_d;
        }
        match fsrc {
            RomfsFileSrc::Existing { abs_off, size } => {
                copy_exact_streaming(src, *abs_off, dst, *size, buf)?;
                written_data += *size;
            }
            RomfsFileSrc::ModFile { path, size } => {
                let mut mf = File::open(path)?;
                let mut left = *size;
                while left > 0 {
                    let want = buf.len().min(left as usize);
                    mf.read_exact(&mut buf[..want])?;
                    dst.write_all(&buf[..want])?;
                    left -= want as u64;
                }
                written_data += *size;
            }
        }
    }
    let l3_raw_len = data_off as u64 + written_data;
    let l3_padded_len = align_up(l3_raw_len, 0x1000);
    write_zeros_streaming(dst, l3_padded_len - l3_raw_len)?;
    dst.flush()?;

    // Compute IVFC hash levels: L3 -> L2, L2 -> L1, L1 -> Master
    let compute_hash_level = |rd: &mut File, start_off: u64, data_len: u64| -> Result<Vec<u8>> {
        let mut level = Vec::new();
        let mut blk = vec![0u8; 0x1000];
        let mut left = data_len;
        rd.seek(SeekFrom::Start(start_off))?;
        while left > 0 {
            let want = (left as usize).min(0x1000);
            rd.read_exact(&mut blk[..want])?;
            if want < 0x1000 {
                blk[want..].fill(0);
            }
            let digest: [u8; 32] = Sha256::digest(&blk).into();
            level.extend_from_slice(&digest);
            left -= want as u64;
        }
        Ok(level)
    };
    let l2_raw = compute_hash_level(dst, l3_abs, l3_padded_len)?;
    let l2_padded_len = align_up(l2_raw.len() as u64, 0x1000);
    let mut l2_buf = l2_raw;
    l2_buf.resize(l2_padded_len as usize, 0);

    let mut l1_buf = Vec::new();
    for chunk in l2_buf.chunks(0x1000) {
        let digest: [u8; 32] = Sha256::digest(chunk).into();
        l1_buf.extend_from_slice(&digest);
    }
    let l1_raw_len = l1_buf.len() as u64;
    let l1_padded_len = align_up(l1_raw_len, 0x1000);
    l1_buf.resize(l1_padded_len as usize, 0);

    let mut master_hashes = Vec::new();
    for chunk in l1_buf.chunks(0x1000) {
        let digest: [u8; 32] = Sha256::digest(chunk).into();
        master_hashes.extend_from_slice(&digest);
    }
    let master_sz = master_hashes.len() as u32;
    if 0x60 + master_hashes.len() > 0x1000 {
        return Err(anyhow!("RomFS exceeds single-page IVFC master hash table capacity"));
    }

    let mut ivfc = vec![0u8; 0x1000];
    ivfc[0x00..0x04].copy_from_slice(b"IVFC");
    ivfc[0x04..0x08].copy_from_slice(&0x0001_0000u32.to_le_bytes());
    ivfc[0x08..0x0C].copy_from_slice(&master_sz.to_le_bytes());
    // Level 1 descriptor
    ivfc[0x0C..0x14].copy_from_slice(&0u64.to_le_bytes());
    ivfc[0x14..0x1C].copy_from_slice(&l1_raw_len.to_le_bytes());
    ivfc[0x1C..0x20].copy_from_slice(&12u32.to_le_bytes());
    // Level 2 descriptor
    let l2_log_off = l1_padded_len;
    let l2_raw_len = (l3_padded_len / 0x1000) * 0x20;
    ivfc[0x24..0x2C].copy_from_slice(&l2_log_off.to_le_bytes());
    ivfc[0x2C..0x34].copy_from_slice(&l2_raw_len.to_le_bytes());
    ivfc[0x34..0x38].copy_from_slice(&12u32.to_le_bytes());
    // Level 3 descriptor
    let l3_log_off = l2_log_off + l2_padded_len;
    ivfc[0x3C..0x44].copy_from_slice(&l3_log_off.to_le_bytes());
    ivfc[0x44..0x4C].copy_from_slice(&l3_raw_len.to_le_bytes());
    ivfc[0x4C..0x50].copy_from_slice(&12u32.to_le_bytes());
    ivfc[0x60..0x60 + master_hashes.len()].copy_from_slice(&master_hashes);

    // Physical layout: [IVFC+MasterHash (0x1000)] [Level 3] [Level 1] [Level 2]
    dst.seek(SeekFrom::Start(dst_romfs_off))?;
    dst.write_all(&ivfc)?;
    dst.seek(SeekFrom::Start(l3_abs + l3_padded_len))?;
    dst.write_all(&l1_buf)?;
    dst.write_all(&l2_buf)?;

    let romfs_total_sz = 0x1000 + l3_padded_len + l1_padded_len + l2_padded_len;
    let romfs_sb_sz = align_up(0x60 + master_hashes.len() as u64, 0x200).min(0x1000);
    let romfs_sb_sha: [u8; 32] = Sha256::digest(&ivfc[..romfs_sb_sz as usize]).into();
    Ok((romfs_total_sz, romfs_sb_sz, romfs_sb_sha))
}

fn collect_code_patches_in_dir(dir: &Path, out: &mut Vec<PathBuf>) {
    if let Ok(rd) = fs::read_dir(dir) {
        for ent in rd.flatten() {
            let p = ent.path();
            if !p.is_file() {
                continue;
            }
            let low = ent.file_name().to_string_lossy().to_ascii_lowercase();
            if low.ends_with(".ips") || low.ends_with(".ips32") || low.ends_with(".bps") {
                out.push(p);
            }
        }
    }
}

fn dir_has_code_patches(dir: &Path) -> bool {
    let mut tmp = Vec::new();
    collect_code_patches_in_dir(dir, &mut tmp);
    !tmp.is_empty()
}

fn detect_3ds_mod_dirs(mod_dir: &Path, title_id: u64) -> (Option<PathBuf>, Option<PathBuf>, Vec<PathBuf>) {
    let mut roots: Vec<PathBuf> = Vec::new();
    let luma_titles = mod_dir.join("luma").join("titles");
    if luma_titles.is_dir() {
        let tid_hex = format!("{title_id:016X}");
        let mut matched: Option<PathBuf> = None;
        let mut candidates: Vec<PathBuf> = Vec::new();
        if let Ok(rd) = fs::read_dir(&luma_titles) {
            for ent in rd.flatten() {
                let p = ent.path();
                if !p.is_dir() {
                    continue;
                }
                if !p.join("exefs").is_dir() && !p.join("romfs").is_dir() && !dir_has_code_patches(&p) {
                    continue;
                }
                let name = ent.file_name().to_string_lossy().to_ascii_uppercase();
                if title_id != 0 && name == tid_hex {
                    matched = Some(p);
                    break;
                }
                if title_id != 0 {
                    if let Ok(parsed) = u64::from_str_radix(&name, 16) {
                        if parsed == title_id {
                            matched = Some(p);
                            break;
                        }
                    }
                }
                candidates.push(p);
            }
        }
        if let Some(dir) = matched.or_else(|| if candidates.len() == 1 { candidates.pop() } else { None }) {
            roots.push(dir);
        }
    }
    if roots.is_empty() {
        roots.push(mod_dir.to_path_buf());
    }

    let root = &roots[0];
    let ex_dir = root.join("exefs");
    let rm_dir = root.join("romfs");
    let mut patches = Vec::new();
    collect_code_patches_in_dir(root, &mut patches);
    if ex_dir.is_dir() {
        collect_code_patches_in_dir(&ex_dir, &mut patches);
    }
    patches.sort();
    patches.dedup();
    (
        ex_dir.is_dir().then_some(ex_dir),
        rm_dir.is_dir().then_some(rm_dir),
        patches,
    )
}

fn map_exefs_override_name(file_name: &str, existing_names: &[String]) -> Option<String> {
    let lower = file_name.to_ascii_lowercase();
    if matches!(lower.as_str(), "thumbs.db" | ".ds_store")
        || lower.ends_with(".ips")
        || lower.ends_with(".ips32")
        || lower.ends_with(".bps")
        || lower.ends_with(".ups")
        || lower.ends_with(".txt")
        || lower.ends_with(".md")
    {
        return None;
    }
    if let Some(found) = existing_names.iter().find(|n| n.eq_ignore_ascii_case(file_name)) {
        return Some(found.clone());
    }
    if let Some(stem) = file_name.strip_suffix(".bin").or_else(|| file_name.strip_suffix(".BIN")) {
        if let Some(found) = existing_names.iter().find(|n| n.eq_ignore_ascii_case(stem)) {
            return Some(found.clone());
        }
        if stem.eq_ignore_ascii_case("code") {
            if let Some(dot_code) = existing_names.iter().find(|n| n.eq_ignore_ascii_case(".code")) {
                return Some(dot_code.clone());
            }
            return Some("code".to_string());
        }
        if matches!(stem.to_ascii_lowercase().as_str(), "icon" | "banner" | "logo") {
            return Some(stem.to_ascii_lowercase());
        }
    }
    if file_name.len() <= 8 {
        return Some(file_name.to_string());
    }
    None
}

/// 100% Native Rust 3DS HardPatch (works on Windows and Android with zero `.exe` dependencies).
/// Supports unencrypted `.3ds`/`.cci`/`.cxi`/`.cia` plus transparent Z3DS unwrap/recompress.
/// Detects `mod_dir/exefs`, `mod_dir/romfs`, `code.ips`/`code.bps` (`exefs/*.ips`/`*.bps`), and
/// `mod_dir/luma/titles/<TID>/{exefs,romfs,code.ips,code.bps}` layouts.
/// Automatically BLZ-decompresses ExeFS `.code` when `exh[0x0D] & 1 != 0` before applying IPS/BPS,
/// clears `exh[0x0D] &= 0xFE` ONLY when `.code` was decompressed, and recomputes all ExHeader/ExeFS/NCCH SHA-256 hashes.
pub fn hard_patch_3ds_native(input_path: &Path, mod_dir: &Path, out_path: &Path) -> Result<String> {
    let in_ext = input_path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let out_ext = out_path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let in_is_z3ds = crate::n3ds::z3ds::is_z3ds_extension(&in_ext);
    let out_is_z3ds = crate::n3ds::z3ds::is_z3ds_extension(&out_ext);

    let tmp_in = if in_is_z3ds {
        Some(std::env::temp_dir().join(format!("STORM_Z3DS_HP_IN_{}.bin", rand::random::<u32>())))
    } else {
        None
    };
    let z3ds_meta = if let Some(ref p) = tmp_in {
        Some(crate::n3ds::z3ds::decompress_z3ds(input_path, p)?.metadata)
    } else {
        None
    };
    let work_in = tmp_in.as_deref().unwrap_or(input_path);
    let tmp_out_raw = if out_is_z3ds {
        Some(std::env::temp_dir().join(format!("STORM_Z3DS_HP_OUT_{}.bin", rand::random::<u32>())))
    } else {
        None
    };
    let work_out = tmp_out_raw.as_deref().unwrap_or(out_path);

    let res = (|| -> Result<String> {
        let mut src = File::open(work_in)?;
        let kind = probe_container_file(&mut src)?;
        let (ncch_off, ncch_len) = kind.ncch_span();

        let mut ncch_hdr = [0u8; 0x200];
        src.seek(SeekFrom::Start(ncch_off))?;
        src.read_exact(&mut ncch_hdr)?;
        if (ncch_hdr[0x18F] & 0x04) == 0 {
            return Err(anyhow!("Encrypted NCCH must be decrypted before applying HardPatch"));
        }
        let title_id = read_u64_le(&ncch_hdr, 0x118);
        let (exefs_mod_dir, romfs_mod_dir, code_patch_files) = detect_3ds_mod_dirs(mod_dir, title_id);
        if exefs_mod_dir.is_none() && romfs_mod_dir.is_none() && code_patch_files.is_empty() {
            return Err(anyhow!(
                "No ExeFS, RomFS, or IPS/BPS code patches found in mod folder: {}",
                mod_dir.display()
            ));
        }

        // Read ExHeader if present so we can inspect/update CompressExefsCode flag (exh[0x0D] & 1)
        let exhdr_sz = read_u32_le(&ncch_hdr, 0x180) as usize;
        let mut exheader_bytes: Option<Vec<u8>> = if exhdr_sz >= 0x10 && 0x200 + (exhdr_sz as u64) <= ncch_len {
            let read_len = exhdr_sz.max(0x400).min((ncch_len - 0x200) as usize).min(0x800);
            let mut eb = vec![0u8; read_len];
            src.seek(SeekFrom::Start(ncch_off + 0x200))?;
            src.read_exact(&mut eb)?;
            Some(eb)
        } else {
            None
        };

        // Collect ExeFS overrides
        let old_exefs_off = (read_u32_le(&ncch_hdr, 0x1A0) as u64) * 0x200;
        let old_exefs_sz = (read_u32_le(&ncch_hdr, 0x1A4) as u64) * 0x200;
        let old_exefs_sb_sz = (read_u32_le(&ncch_hdr, 0x1A8) as u64) * 0x200;
        let existing_exefs = if old_exefs_sz >= 0x200 {
            read_exefs_entry_list(&mut src, ncch_off, ncch_len, old_exefs_off, old_exefs_sz)?
        } else {
            Vec::new()
        };
        let existing_names: Vec<String> = existing_exefs.iter().map(|(_, n, _, _)| n.clone()).collect();
        let mut exefs_overrides: BTreeMap<String, (PathBuf, u64)> = BTreeMap::new();
        if let Some(ref edir) = exefs_mod_dir {
            for ent in fs::read_dir(edir)?.flatten() {
                let p = ent.path();
                if !p.is_file() {
                    continue;
                }
                let fname = ent.file_name().to_string_lossy().to_string();
                if let Some(mapped) = map_exefs_override_name(&fname, &existing_names) {
                    let sz = fs::metadata(&p)?.len();
                    exefs_overrides.insert(mapped, (p, sz));
                }
            }
        }

        // Collect RomFS overrides
        let mut romfs_overrides: Vec<(String, PathBuf, u64)> = Vec::new();
        if let Some(ref rdir) = romfs_mod_dir {
            for ent in WalkDir::new(rdir).into_iter().flatten() {
                if !ent.file_type().is_file() {
                    continue;
                }
                let rel = ent.path().strip_prefix(rdir)?;
                let rel_str = rel
                    .components()
                    .map(|c| c.as_os_str().to_string_lossy().to_string())
                    .collect::<Vec<_>>()
                    .join("/");
                if !rel_str.is_empty() {
                    let sz = ent.metadata()?.len();
                    romfs_overrides.push((rel_str, ent.path().to_path_buf(), sz));
                }
            }
        }
        romfs_overrides.sort_by(|a, b| a.0.cmp(&b.0));

        if exefs_overrides.is_empty() && romfs_overrides.is_empty() && code_patch_files.is_empty() {
            return Err(anyhow!("No ExeFS, RomFS, or IPS/BPS replacement files found in mod folder"));
        }

        let old_romfs_off = (read_u32_le(&ncch_hdr, 0x1B0) as u64) * 0x200;
        let old_romfs_sz = (read_u32_le(&ncch_hdr, 0x1B4) as u64) * 0x200;

        // Build final ExeFS plan
        let mut exefs_plan: Vec<ExefsPlanEntry> = Vec::new();
        let mut used_slots = [false; 10];
        let mut replaced_exefs_count = 0usize;
        for (slot, name, abs_off, sz) in existing_exefs {
            if slot < 10 {
                used_slots[slot] = true;
            }
            if let Some((path, new_sz)) = exefs_overrides.remove(&name) {
                exefs_plan.push(ExefsPlanEntry {
                    slot,
                    name,
                    source: ExefsEntrySource::ReplacementFile { path, size: new_sz },
                });
                replaced_exefs_count += 1;
            } else {
                exefs_plan.push(ExefsPlanEntry {
                    slot,
                    name,
                    source: ExefsEntrySource::Existing { abs_off, size: sz },
                });
            }
        }
        for (name, (path, new_sz)) in exefs_overrides {
            let slot = used_slots
                .iter()
                .position(|&used| !used)
                .ok_or_else(|| anyhow!("ExeFS has no free slot to add {name} (max 10 entries)"))?;
            used_slots[slot] = true;
            exefs_plan.push(ExefsPlanEntry {
                slot,
                name,
                source: ExefsEntrySource::ReplacementFile { path, size: new_sz },
            });
            replaced_exefs_count += 1;
        }

        // Apply IPS / IPS32 / BPS patches onto ExeFS `.code` (or `code`) with BLZ decompression when compressed
        let mut code_was_decompressed = false;
        let mut applied_code_patches = 0usize;
        if !code_patch_files.is_empty() {
            let code_idx = exefs_plan
                .iter()
                .position(|e| e.name == ".code")
                .or_else(|| exefs_plan.iter().position(|e| e.name.eq_ignore_ascii_case("code")))
                .ok_or_else(|| anyhow!("Cannot apply IPS/BPS patch: ExeFS has no '.code' entry"))?;

            let (mut code_bytes, from_existing) = match &exefs_plan[code_idx].source {
                ExefsEntrySource::Existing { abs_off, size } => {
                    let mut b = vec![0u8; *size as usize];
                    src.seek(SeekFrom::Start(*abs_off))?;
                    src.read_exact(&mut b)?;
                    (b, true)
                }
                ExefsEntrySource::ReplacementBytes(b) => (b.clone(), false),
                ExefsEntrySource::ReplacementFile { path, .. } => (fs::read(path)?, false),
            };

            let code_compressed_flag = exheader_bytes
                .as_ref()
                .map(|eb| eb.len() > 0x0D && (eb[0x0D] & 0x01) != 0)
                .unwrap_or(false);
            if from_existing && code_compressed_flag {
                code_bytes = decompress_blz(&code_bytes)?;
                code_was_decompressed = true;
            }

            for ppath in &code_patch_files {
                let plow = ppath
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("")
                    .to_ascii_lowercase();
                let patch_raw = fs::read(ppath)?;
                if plow.ends_with(".ips") || plow.ends_with(".ips32") {
                    crate::services::graphics_patch::apply_ips_patch(&mut code_bytes, &patch_raw)
                        .map_err(|e| anyhow!("Failed to apply 3DS IPS patch {}: {e}", ppath.display()))?;
                    applied_code_patches += 1;
                } else if plow.ends_with(".bps") {
                    code_bytes = crate::services::graphics_patch::apply_bps_patch(&code_bytes, &patch_raw)
                        .map_err(|e| anyhow!("Failed to apply 3DS BPS patch {}: {e}", ppath.display()))?;
                    applied_code_patches += 1;
                }
            }

            if applied_code_patches > 0 {
                exefs_plan[code_idx].source = ExefsEntrySource::ReplacementBytes(code_bytes);
                if from_existing {
                    replaced_exefs_count += 1;
                }
            }
        }

        if let Some(p) = work_out.parent() {
            if !p.as_os_str().is_empty() {
                fs::create_dir_all(p)?;
            }
        }
        let tmp_path = sibling_tmp_path(work_out, "hardpatch");
        let write_res = (|| -> Result<usize> {
            let mut out = OpenOptions::new().read(true).write(true).create(true).truncate(true).open(&tmp_path)?;
            let mut buf = vec![0u8; STREAM_BUF_LEN];

            // Determine pre-ExeFS region length (or full pre-RomFS when no ExeFS exists)
            let exefs_anchor = if old_exefs_off > 0 {
                old_exefs_off
            } else if old_romfs_off > 0 {
                old_romfs_off
            } else {
                align_up(ncch_len, 0x200)
            };

            out.seek(SeekFrom::Start(ncch_off))?;
            copy_exact_streaming(&mut src, ncch_off, &mut out, exefs_anchor.min(ncch_len), &mut buf)?;
            if exefs_anchor > ncch_len {
                write_zeros_streaming(&mut out, exefs_anchor - ncch_len)?;
            }

            // Clear ExHeader CompressExefsCode bit (0x0D & 1) ONLY when `.code` was actually decompressed,
            // and recompute ExHeader SHA-256 into NCCH header 0x160..0x180.
            if code_was_decompressed {
                if let Some(ref mut exh) = exheader_bytes {
                    exh[0x0D] &= 0xFE;
                    out.seek(SeekFrom::Start(ncch_off + 0x200))?;
                    out.write_all(exh)?;
                    let hash_len = exhdr_sz.min(exh.len());
                    let exh_sha: [u8; 32] = Sha256::digest(&exh[..hash_len]).into();
                    ncch_hdr[0x160..0x180].copy_from_slice(&exh_sha);
                }
            }

            let mut cur_rel_off = exefs_anchor;
            // Write ExeFS (either rebuilt or copied verbatim if untouched)
            if replaced_exefs_count > 0 {
                let sb_hint = if old_exefs_sz > 0 && old_exefs_sb_sz == old_exefs_sz {
                    u64::MAX
                } else {
                    old_exefs_sb_sz
                };
                let (new_exefs_sz, sb_len, mut sb_sha) =
                    write_rebuilt_exefs_streaming(&mut src, &mut out, ncch_off + cur_rel_off, &exefs_plan, sb_hint, &mut buf)?;
                let actual_sb_len = if sb_hint == u64::MAX {
                    new_exefs_sz
                } else {
                    sb_len.min(new_exefs_sz)
                };
                if actual_sb_len > 0x200 {
                    out.flush()?;
                    sb_sha = hash_file_span(&mut out, ncch_off + cur_rel_off, actual_sb_len, &mut buf)?;
                }
                ncch_hdr[0x1A0..0x1A4].copy_from_slice(&((cur_rel_off / 0x200) as u32).to_le_bytes());
                ncch_hdr[0x1A4..0x1A8].copy_from_slice(&((new_exefs_sz / 0x200) as u32).to_le_bytes());
                ncch_hdr[0x1A8..0x1AC].copy_from_slice(&((actual_sb_len / 0x200) as u32).to_le_bytes());
                ncch_hdr[0x1C0..0x1E0].copy_from_slice(&sb_sha);
                cur_rel_off += new_exefs_sz;
            } else if old_exefs_sz > 0 {
                copy_exact_streaming(&mut src, ncch_off + old_exefs_off, &mut out, old_exefs_sz, &mut buf)?;
                cur_rel_off += old_exefs_sz;
            }

            // Preserve any gap or region between old ExeFS end and old RomFS start
            let after_exefs_src = if old_exefs_sz > 0 { old_exefs_off + old_exefs_sz } else { exefs_anchor };
            let old_romfs_anchor = if old_romfs_off > 0 && old_romfs_off >= after_exefs_src {
                old_romfs_off
            } else if old_romfs_off == 0 {
                ncch_len
            } else {
                after_exefs_src
            };
            let mid_len = old_romfs_anchor.saturating_sub(after_exefs_src);
            if mid_len > 0 {
                out.seek(SeekFrom::Start(ncch_off + cur_rel_off))?;
                copy_exact_streaming(&mut src, ncch_off + after_exefs_src, &mut out, mid_len, &mut buf)?;
                cur_rel_off += mid_len;
            }
            let delta_units = (cur_rel_off as i64 - old_romfs_anchor as i64) / 0x200;
            // Shift Logo/Plain if they sat between ExeFS and RomFS
            for off_field in [0x190usize, 0x198] {
                let sz_field = off_field + 4;
                let reg_off_u = read_u32_le(&ncch_hdr, off_field);
                let reg_sz_u = read_u32_le(&ncch_hdr, sz_field);
                if reg_sz_u > 0 && (reg_off_u as u64) * 0x200 >= after_exefs_src {
                    let shifted = (reg_off_u as i64 + delta_units).max(0) as u32;
                    ncch_hdr[off_field..off_field + 4].copy_from_slice(&shifted.to_le_bytes());
                }
            }

            // Write RomFS (rebuilt with IVFC hashes when overrides present, or copied verbatim)
            let replaced_romfs_count = romfs_overrides.len();
            if replaced_romfs_count > 0 {
                let mut dirs: BTreeMap<String, Vec<String>> = BTreeMap::new();
                let mut files: BTreeMap<String, Vec<(String, RomfsFileSrc)>> = BTreeMap::new();
                ensure_romfs_dir(&mut dirs, &mut files, "");
                if old_romfs_sz >= 0x1028 {
                    collect_existing_romfs_tree(&mut src, ncch_off + old_romfs_off, old_romfs_sz, &mut dirs, &mut files)?;
                }
                for (rel_path, mod_path, mod_sz) in romfs_overrides {
                    let (dir_p, fname) = match rel_path.rsplit_once('/') {
                        Some((d, n)) => (d, n),
                        None => ("", rel_path.as_str()),
                    };
                    ensure_romfs_dir(&mut dirs, &mut files, dir_p);
                    let list = files.entry(dir_p.to_string()).or_default();
                    if let Some(pos) = list.iter().position(|(n, _)| n == fname) {
                        list[pos].1 = RomfsFileSrc::ModFile { path: mod_path, size: mod_sz };
                    } else {
                        list.push((fname.to_string(), RomfsFileSrc::ModFile { path: mod_path, size: mod_sz }));
                    }
                }
                // Align RomFS start to 0x1000 for clean IVFC alignment
                let aligned_romfs_start = align_up(cur_rel_off, 0x1000);
                out.seek(SeekFrom::Start(ncch_off + cur_rel_off))?;
                write_zeros_streaming(&mut out, aligned_romfs_start - cur_rel_off)?;
                cur_rel_off = aligned_romfs_start;

                let (new_romfs_sz, new_romfs_sb_sz, new_romfs_sb_sha) =
                    write_romfs_ivfc_streaming(&mut src, &mut out, ncch_off + cur_rel_off, &dirs, &files, &mut buf)?;
                ncch_hdr[0x1B0..0x1B4].copy_from_slice(&((cur_rel_off / 0x200) as u32).to_le_bytes());
                ncch_hdr[0x1B4..0x1B8].copy_from_slice(&((new_romfs_sz / 0x200) as u32).to_le_bytes());
                ncch_hdr[0x1B8..0x1BC].copy_from_slice(&((new_romfs_sb_sz / 0x200) as u32).to_le_bytes());
                ncch_hdr[0x1E0..0x200].copy_from_slice(&new_romfs_sb_sha);
                cur_rel_off += new_romfs_sz;
            } else if old_romfs_sz > 0 {
                out.seek(SeekFrom::Start(ncch_off + cur_rel_off))?;
                copy_exact_streaming(&mut src, ncch_off + old_romfs_off, &mut out, old_romfs_sz, &mut buf)?;
                ncch_hdr[0x1B0..0x1B4].copy_from_slice(&((cur_rel_off / 0x200) as u32).to_le_bytes());
                cur_rel_off += old_romfs_sz;
            }

            // Copy any remaining NCCH tail after old RomFS
            let old_romfs_end = if old_romfs_sz > 0 {
                old_romfs_off + old_romfs_sz
            } else {
                after_exefs_src + mid_len
            };
            let rem_tail = ncch_len.saturating_sub(old_romfs_end);
            if rem_tail > 0 {
                out.seek(SeekFrom::Start(ncch_off + cur_rel_off))?;
                copy_exact_streaming(&mut src, ncch_off + old_romfs_end, &mut out, rem_tail, &mut buf)?;
                cur_rel_off += rem_tail;
            }
            let new_ncch_len = align_up(cur_rel_off, 0x200);
            write_zeros_streaming(&mut out, new_ncch_len - cur_rel_off)?;
            ncch_hdr[0x104..0x108].copy_from_slice(&((new_ncch_len / 0x200) as u32).to_le_bytes());

            finalize_ncch_in_container_streaming(src, &kind, work_out, &ncch_hdr, new_ncch_len, &tmp_path, out, &mut buf)?;
            Ok(replaced_romfs_count)
        })();

        match write_res {
            Ok(r_cnt) => Ok(format!(
                "HardPatched 3DS container natively ({replaced_exefs_count} ExeFS, {applied_code_patches} IPS/BPS, {r_cnt} RomFS file(s))."
            )),
            Err(e) => {
                let _ = fs::remove_file(&tmp_path);
                Err(e)
            }
        }
    })();

    if let Some(ref p) = tmp_in {
        let _ = fs::remove_file(p);
    }
    let msg = match res {
        Ok(m) => m,
        Err(e) => {
            if let Some(ref p) = tmp_out_raw {
                let _ = fs::remove_file(p);
            }
            return Err(e);
        }
    };

    if let Some(ref p) = tmp_out_raw {
        let tmp_z = sibling_tmp_path(out_path, "z3ds_hp");
        let zres = crate::n3ds::z3ds::compress_to_z3ds(p, &tmp_z, 9, z3ds_meta);
        let _ = fs::remove_file(p);
        if let Err(e) = zres {
            let _ = fs::remove_file(&tmp_z);
            return Err(e);
        }
        if let Err(e) = crate::storage::replace_file_atomically(&tmp_z, out_path) {
            let _ = fs::remove_file(&tmp_z);
            return Err(e);
        }
    }
    Ok(msg)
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

    fn build_synthetic_ncch_with_exefs_and_romfs() -> Vec<u8> {
        let mut smdh = vec![0u8; SMDH_SIZE];
        smdh[0..4].copy_from_slice(b"SMDH");
        patch_smdh(&mut smdh, Some("Old Title"), Some("Старое"), Some("OldPub"), false).unwrap();

        let mut banner = vec![0u8; 0x100];
        banner[0..4].copy_from_slice(b"CBMD");
        banner[0x84..0x88].copy_from_slice(&0xE0u32.to_le_bytes());

        let code = vec![0xAAu8; 0x240];

        // Build ExeFS: slot 0 = "code", slot 1 = "banner", slot 2 = "icon"
        let exefs_entries: [(&str, &[u8]); 3] = [
            ("code", &code),
            ("banner", &banner),
            ("icon", &smdh),
        ];
        let mut exefs = vec![0u8; 0x200];
        let mut cursor = 0usize;
        for (slot, (name, bytes)) in exefs_entries.iter().enumerate() {
            let eo = slot * 16;
            exefs[eo..eo + name.len()].copy_from_slice(name.as_bytes());
            exefs[eo + 8..eo + 12].copy_from_slice(&(cursor as u32).to_le_bytes());
            exefs[eo + 12..eo + 16].copy_from_slice(&(bytes.len() as u32).to_le_bytes());
            let sha: [u8; 32] = Sha256::digest(bytes).into();
            let h_off = 0x1E0 - slot * 32;
            exefs[h_off..h_off + 32].copy_from_slice(&sha);
            exefs.extend_from_slice(bytes);
            let aligned = align_up(bytes.len() as u64, 0x200) as usize;
            exefs.resize(exefs.len() + (aligned - bytes.len()), 0);
            cursor += aligned;
        }
        let exefs_sz = align_up(exefs.len() as u64, 0x200) as usize;
        exefs.resize(exefs_sz, 0);
        let exefs_sb_sha: [u8; 32] = Sha256::digest(&exefs[..0x200]).into();

        // Build RomFS via our own IVFC builder with hello.txt
        let dir = std::env::temp_dir().join(format!("ssb_3ds_syn_{}", rand::random::<u32>()));
        fs::create_dir_all(&dir).unwrap();
        let src_txt = dir.join("hello.txt");
        fs::write(&src_txt, b"original romfs data").unwrap();
        let mut dirs = BTreeMap::new();
        let mut files = BTreeMap::new();
        ensure_romfs_dir(&mut dirs, &mut files, "");
        files.entry(String::new()).or_default().push((
            "hello.txt".to_string(),
            RomfsFileSrc::ModFile { path: src_txt, size: 19 },
        ));
        let rfs_tmp = dir.join("rfs.bin");
        let mut dummy_src = File::create(&rfs_tmp).unwrap();
        let mut rfs_out = OpenOptions::new().read(true).write(true).create(true).truncate(true).open(&rfs_tmp).unwrap();
        let mut buf = vec![0u8; 4096];
        let (rfs_sz, rfs_sb_sz, rfs_sb_sha) = write_romfs_ivfc_streaming(&mut dummy_src, &mut rfs_out, 0, &dirs, &files, &mut buf).unwrap();
        drop(rfs_out);
        let rfs_bytes = fs::read(&rfs_tmp).unwrap();
        let _ = fs::remove_dir_all(&dir);

        let exefs_off = 0x1000usize;
        let romfs_off = align_up((exefs_off + exefs_sz) as u64, 0x1000) as usize;
        let total_sz = align_up((romfs_off as u64) + rfs_sz, 0x200) as usize;

        let mut ncch = vec![0u8; total_sz];
        ncch[0x100..0x104].copy_from_slice(b"NCCH");
        ncch[0x104..0x108].copy_from_slice(&((total_sz / 0x200) as u32).to_le_bytes());
        ncch[0x118..0x120].copy_from_slice(&0x0004_0000_0055_AA00u64.to_le_bytes());
        ncch[0x18F] = 0x04; // NoCrypto
        ncch[0x1A0..0x1A4].copy_from_slice(&((exefs_off / 0x200) as u32).to_le_bytes());
        ncch[0x1A4..0x1A8].copy_from_slice(&((exefs_sz / 0x200) as u32).to_le_bytes());
        ncch[0x1A8..0x1AC].copy_from_slice(&1u32.to_le_bytes());
        ncch[0x1B0..0x1B4].copy_from_slice(&((romfs_off / 0x200) as u32).to_le_bytes());
        ncch[0x1B4..0x1B8].copy_from_slice(&((rfs_sz / 0x200) as u32).to_le_bytes());
        ncch[0x1B8..0x1BC].copy_from_slice(&((rfs_sb_sz / 0x200) as u32).to_le_bytes());
        ncch[0x1C0..0x1E0].copy_from_slice(&exefs_sb_sha);
        ncch[0x1E0..0x200].copy_from_slice(&rfs_sb_sha);
        ncch[exefs_off..exefs_off + exefs_sz].copy_from_slice(&exefs);
        ncch[romfs_off..romfs_off + rfs_bytes.len()].copy_from_slice(&rfs_bytes);
        ncch
    }

    #[test]
    fn streaming_smdh_patch_updates_title_and_hashes() {
        let dir = std::env::temp_dir().join(format!("ssb_3ds_smdh_{}", rand::random::<u32>()));
        fs::create_dir_all(&dir).unwrap();
        let cxi = dir.join("test.cxi");
        fs::write(&cxi, build_synthetic_ncch_with_exefs_and_romfs()).unwrap();

        patch_ncch_smdh_in_place_ext(&cxi, Some("New Title"), Some("Новое Имя"), Some("STORM"), None, None, None).unwrap();
        let info = inspect_3ds_file(&cxi).unwrap();
        assert_eq!(info.title_en, "New Title");
        assert_eq!(info.title_ru, "Новое Имя");
        assert_eq!(info.publisher, "STORM");

        let raw = fs::read(&cxi).unwrap();
        let exefs_off = (read_u32_le(&raw, 0x1A0) as usize) * 0x200;
        let sb_sha: [u8; 32] = Sha256::digest(&raw[exefs_off..exefs_off + 0x200]).into();
        assert_eq!(&raw[0x1C0..0x1E0], &sb_sha);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn banner_audio_patch_grows_exefs_and_shifts_romfs_cleanly() {
        let dir = std::env::temp_dir().join(format!("ssb_3ds_ban_{}", rand::random::<u32>()));
        fs::create_dir_all(&dir).unwrap();
        let cxi = dir.join("game.cxi");
        let orig = build_synthetic_ncch_with_exefs_and_romfs();
        let orig_len = orig.len();
        fs::write(&cxi, &orig).unwrap();

        // Build a synthetic BCWAV much larger than the original 0x100-byte banner entry
        let mut big_cwav = vec![0u8; 0x1800];
        let big_cwav_len = big_cwav.len() as u32;
        big_cwav[0..4].copy_from_slice(b"CWAV");
        big_cwav[0x08..0x0C].copy_from_slice(&0x0201_0000u32.to_le_bytes());
        big_cwav[0x0C..0x10].copy_from_slice(&big_cwav_len.to_le_bytes());

        patch_ncch_banner_audio_in_place(&cxi, &big_cwav).unwrap();
        let patched_len = fs::metadata(&cxi).unwrap().len() as usize;
        assert!(patched_len > orig_len);

        // Verify ExeFS, SMDH, and RomFS are all intact after growth
        let ex_dir = dir.join("out");
        let summary = extract_3ds_container(&cxi, &ex_dir, None).unwrap();
        assert_eq!(summary.exefs_files, 3);
        assert_eq!(summary.romfs_files, 1);
        assert_eq!(fs::read(ex_dir.join("romfs").join("hello.txt")).unwrap(), b"original romfs data");
        let patched_banner = fs::read(ex_dir.join("exefs").join("banner")).unwrap();
        assert_eq!(&patched_banner[0..4], b"CBMD");
        let cwav_off = read_u32_le(&patched_banner, 0x84) as usize;
        assert_eq!(&patched_banner[cwav_off..cwav_off + 4], b"CWAV");
        assert_eq!(patched_banner.len() - cwav_off, big_cwav.len());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn hard_patch_3ds_native_exefs_romfs_and_in_place() {
        let dir = std::env::temp_dir().join(format!("ssb_3ds_hp_{}", rand::random::<u32>()));
        fs::create_dir_all(&dir).unwrap();
        let cxi = dir.join("game.cxi");
        fs::write(&cxi, build_synthetic_ncch_with_exefs_and_romfs()).unwrap();

        let mod_root = dir.join("mod").join("luma").join("titles").join("000400000055AA00");
        fs::create_dir_all(mod_root.join("exefs")).unwrap();
        fs::create_dir_all(mod_root.join("romfs").join("sub")).unwrap();
        fs::write(mod_root.join("exefs").join("code.bin"), vec![0x55u8; 0x300]).unwrap();
        fs::write(mod_root.join("romfs").join("hello.txt"), b"patched russian romfs!").unwrap();
        fs::write(mod_root.join("romfs").join("sub").join("extra.bin"), b"added file").unwrap();

        // Patch in place (input_path == out_path)
        let msg = hard_patch_3ds_native(&cxi, &dir.join("mod"), &cxi).unwrap();
        assert!(msg.contains("1 ExeFS"));
        assert!(msg.contains("2 RomFS"));

        let ex_dir = dir.join("extracted");
        let summary = extract_3ds_container(&cxi, &ex_dir, None).unwrap();
        assert_eq!(summary.exefs_files, 3);
        assert_eq!(summary.romfs_files, 2);
        assert_eq!(fs::read(ex_dir.join("exefs").join("code")).unwrap(), vec![0x55u8; 0x300]);
        assert_eq!(fs::read(ex_dir.join("romfs").join("hello.txt")).unwrap(), b"patched russian romfs!");
        assert_eq!(fs::read(ex_dir.join("romfs").join("sub").join("extra.bin")).unwrap(), b"added file");

        // Verify IVFC hashes and NCCH RomFS superblock SHA-256
        let raw = fs::read(&cxi).unwrap();
        let exefs_off = (read_u32_le(&raw, 0x1A0) as usize) * 0x200;
        let exefs_sb_sha: [u8; 32] = Sha256::digest(&raw[exefs_off..exefs_off + 0x200]).into();
        assert_eq!(&raw[0x1C0..0x1E0], &exefs_sb_sha);
        let romfs_off = (read_u32_le(&raw, 0x1B0) as usize) * 0x200;
        let romfs_sb_sz = (read_u32_le(&raw, 0x1B8) as usize) * 0x200;
        let romfs_sb_sha: [u8; 32] = Sha256::digest(&raw[romfs_off..romfs_off + romfs_sb_sz]).into();
        assert_eq!(&raw[0x1E0..0x200], &romfs_sb_sha);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn decompress_blz_decodes_known_vector_with_prefix_and_overlap() {
        // Expected 22-byte output: "HEAD" + "XYZ" * 6 ("HEADXYZXYZXYZXYZXYZXYZ")
        // Backward encoding: 3 literals ('Z','Y','X') + 1 backref (len=15 => hi=0xC0, disp=3 => lo=0x00)
        // Flags byte: 0b0001_0000 = 0x10; header_len = 8; comp_size = 14; extra_len = 4
        let mut blz = Vec::new();
        blz.extend_from_slice(b"HEAD");
        blz.extend_from_slice(&[0x00, 0xC0, b'X', b'Y', b'Z', 0x10]);
        let top_and_bottom: u32 = (8u32 << 24) | 14u32;
        blz.extend_from_slice(&top_and_bottom.to_le_bytes());
        blz.extend_from_slice(&4u32.to_le_bytes());

        let decoded = decompress_blz(&blz).unwrap();
        assert_eq!(&decoded, b"HEADXYZXYZXYZXYZXYZXYZ");

        // Also test 9-byte padded footer (header_len = 9, 1 padding byte before footer)
        let mut blz_pad = Vec::new();
        blz_pad.extend_from_slice(b"HEAD");
        blz_pad.extend_from_slice(&[0x00, 0xC0, b'X', b'Y', b'Z', 0x10, 0xFF]);
        let top_pad: u32 = (9u32 << 24) | 15u32;
        blz_pad.extend_from_slice(&top_pad.to_le_bytes());
        blz_pad.extend_from_slice(&3u32.to_le_bytes());
        assert_eq!(decompress_blz(&blz_pad).unwrap(), b"HEADXYZXYZXYZXYZXYZXYZ");
    }

    #[test]
    fn hard_patch_3ds_native_blz_decompresses_code_and_applies_ips_and_updates_exheader_sha() {
        let dir = std::env::temp_dir().join(format!("ssb_3ds_blz_ips_{}", rand::random::<u32>()));
        fs::create_dir_all(&dir).unwrap();

        // Construct BLZ-compressed .code that decompresses to "HEADXYZXYZXYZXYZXYZXYZ" (22 bytes)
        let mut blz_code = Vec::new();
        blz_code.extend_from_slice(b"HEAD");
        blz_code.extend_from_slice(&[0x00, 0xC0, b'X', b'Y', b'Z', 0x10]);
        blz_code.extend_from_slice(&(((8u32 << 24) | 14u32)).to_le_bytes());
        blz_code.extend_from_slice(&4u32.to_le_bytes());

        let mut exefs = vec![0u8; 0x400];
        exefs[0..5].copy_from_slice(b".code");
        exefs[8..12].copy_from_slice(&0u32.to_le_bytes());
        exefs[12..16].copy_from_slice(&(blz_code.len() as u32).to_le_bytes());
        let code_sha: [u8; 32] = Sha256::digest(&blz_code).into();
        exefs[0x1E0..0x200].copy_from_slice(&code_sha);
        exefs[0x200..0x200 + blz_code.len()].copy_from_slice(&blz_code);
        let exefs_sb_sha: [u8; 32] = Sha256::digest(&exefs[..0x200]).into();

        // Build NCCH with ExHeader at 0x200 (size 0x400, full 0x800 region), CompressExefsCode bit set
        let mut ncch = vec![0u8; 0x1400];
        let ncch_units = (ncch.len() / 0x200) as u32;
        ncch[0x100..0x104].copy_from_slice(b"NCCH");
        ncch[0x104..0x108].copy_from_slice(&ncch_units.to_le_bytes());
        ncch[0x118..0x120].copy_from_slice(&0x0004_0000_0077_8800u64.to_le_bytes());
        ncch[0x180..0x184].copy_from_slice(&0x400u32.to_le_bytes());
        ncch[0x18F] = 0x04; // NoCrypto
        ncch[0x1A0..0x1A4].copy_from_slice(&(0x1000u32 / 0x200).to_le_bytes());
        ncch[0x1A4..0x1A8].copy_from_slice(&(0x400u32 / 0x200).to_le_bytes());
        ncch[0x1A8..0x1AC].copy_from_slice(&1u32.to_le_bytes());
        ncch[0x1C0..0x1E0].copy_from_slice(&exefs_sb_sha);
        ncch[0x200 + 0x0D] = 0x03; // bit 0 (CompressExefsCode) + bit 1 (SDApplication)
        let exh_sha: [u8; 32] = Sha256::digest(&ncch[0x200..0x600]).into();
        ncch[0x160..0x180].copy_from_slice(&exh_sha);
        ncch[0x1000..0x1400].copy_from_slice(&exefs);

        let cxi = dir.join("blz_game.cxi");
        fs::write(&cxi, &ncch).unwrap();

        // Create IPS patch overwriting bytes 4..8 ("XYZX" -> "RUST")
        let mod_dir = dir.join("mod");
        fs::create_dir_all(&mod_dir).unwrap();
        let mut ips = b"PATCH".to_vec();
        ips.extend_from_slice(&[0x00, 0x00, 0x04, 0x00, 0x04]);
        ips.extend_from_slice(b"RUST");
        ips.extend_from_slice(b"EOF");
        fs::write(mod_dir.join("code.ips"), &ips).unwrap();

        let out_cxi = dir.join("patched.cxi");
        let msg = hard_patch_3ds_native(&cxi, &mod_dir, &out_cxi).unwrap();
        assert!(msg.contains("1 IPS/BPS"));

        let out_raw = fs::read(&out_cxi).unwrap();
        // Bit 0 cleared, bit 1 preserved
        assert_eq!(out_raw[0x200 + 0x0D], 0x02);
        // ExHeader SHA-256 updated in NCCH header
        let expected_exh_sha: [u8; 32] = Sha256::digest(&out_raw[0x200..0x600]).into();
        assert_eq!(&out_raw[0x160..0x180], &expected_exh_sha);

        // Extract patched .code and verify decompressed + IPS-patched bytes
        let ex_dir = dir.join("extracted");
        let summary = extract_3ds_container(&out_cxi, &ex_dir, None).unwrap();
        assert_eq!(summary.exefs_files, 1);
        assert_eq!(fs::read(ex_dir.join("exefs").join(".code")).unwrap(), b"HEADRUSTYZXYZXYZXYZXYZ");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn extract_3ds_container_extracts_all_ncsd_partitions() {
        let dir = std::env::temp_dir().join(format!("ssb_3ds_ex_multi_{}", rand::random::<u32>()));
        fs::create_dir_all(&dir).unwrap();

        let p0 = build_synthetic_ncch_with_exefs_and_romfs();
        let p1 = build_synthetic_ncch_with_exefs_and_romfs();
        let cci = dir.join("multi.cci");
        crate::n3ds::packer::build_cci_from_slots(&[(0, &p0), (1, &p1)], &cci).unwrap();

        let out_dir = dir.join("extracted");
        let summary = extract_3ds_container(&cci, &out_dir, None).unwrap();
        assert_eq!(summary.partitions, 2);
        assert_eq!(summary.exefs_files, 6);
        assert_eq!(summary.romfs_files, 2);
        assert!(out_dir.join("romfs").join("hello.txt").is_file());
        assert!(out_dir.join("partition_1_manual").join("romfs").join("hello.txt").is_file());

        let _ = fs::remove_dir_all(&dir);
    }
}
