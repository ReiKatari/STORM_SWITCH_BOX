//! IPS / IPSwitch (.pchtxt) / NSO BuildID patcher, LZ4 helper, and native Rust PNG optimizer (oxipng).
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

use anyhow::{anyhow, Result};
use sha2::{Digest, Sha256};

use crate::hac::read_u32_le;

#[inline]
fn write_u32_le(buf: &mut [u8], off: usize, v: u32) {
    buf[off..off + 4].copy_from_slice(&v.to_le_bytes());
}

/// Extracts 32-byte NSO0 BuildID (hex) from offset 0x40..0x60.
pub fn extract_nso_build_id(nso: &[u8]) -> Option<String> {
    if nso.len() < 0x60 || &nso[0..4] != b"NSO0" {
        return None;
    }
    Some(crate::hac::hex_encode_upper(&nso[0x40..0x60]))
}

/// Applies an IPS (`PATCH` ... `EOF`) or IPS32 (`IPS32` ... `EEOF`) patch onto a binary buffer.
/// When `target` is an NSO0 binary, decompresses LZ4 segments first and recalculates SHA-256 hashes after.
pub fn apply_ips_patch(target: &mut Vec<u8>, patch: &[u8]) -> Result<()> {
    if patch.len() >= 9 && &patch[0..5] == b"IPS32" {
        return apply_ips32_patch(target, patch);
    }
    if patch.len() < 8 || &patch[0..5] != b"PATCH" {
        return Err(anyhow!("Invalid IPS magic"));
    }
    let is_nso0 = target.len() >= 0x100 && &target[0..4] == b"NSO0";
    if is_nso0 && (read_u32_le(target, 0x0C) & 0x07) != 0 {
        *target = decompress_nso0_segments(target)?;
    }
    let mut pos = 5usize;
    while pos + 3 <= patch.len() {
        if &patch[pos..pos + 3] == b"EOF" {
            break;
        }
        let off = ((patch[pos] as usize) << 16)
            | ((patch[pos + 1] as usize) << 8)
            | (patch[pos + 2] as usize);
        pos += 3;
        if pos + 2 > patch.len() { break; }
        let len = u16::from_be_bytes([patch[pos], patch[pos + 1]]) as usize;
        pos += 2;
        if len == 0 {
            if pos + 3 > patch.len() { break; }
            let rle_len = u16::from_be_bytes([patch[pos], patch[pos + 1]]) as usize;
            let val = patch[pos + 2];
            pos += 3;
            let end = off.checked_add(rle_len).ok_or_else(|| anyhow!("IPS RLE offset overflow"))?;
            if end > target.len() { target.resize(end, 0); }
            target[off..end].fill(val);
        } else {
            if pos + len > patch.len() { break; }
            let end = off.checked_add(len).ok_or_else(|| anyhow!("IPS offset overflow"))?;
            if end > target.len() { target.resize(end, 0); }
            target[off..end].copy_from_slice(&patch[pos..pos + len]);
            pos += len;
        }
    }
    if is_nso0 {
        recalculate_nso0_segment_hashes(target);
    }
    Ok(())
}

/// Applies an IPS32 patch (`IPS32` header, 4-byte BE offset, 2-byte BE size, RLE on size==0, `EEOF` terminator).
/// When `target` is an NSO0 binary, decompresses LZ4 segments first and recalculates SHA-256 hashes after.
pub fn apply_ips32_patch(target: &mut Vec<u8>, patch: &[u8]) -> Result<()> {
    if patch.len() < 9 || &patch[0..5] != b"IPS32" {
        return Err(anyhow!("Invalid IPS32 magic"));
    }
    let is_nso0 = target.len() >= 0x100 && &target[0..4] == b"NSO0";
    if is_nso0 && (read_u32_le(target, 0x0C) & 0x07) != 0 {
        *target = decompress_nso0_segments(target)?;
    }
    let mut pos = 5usize;
    while pos + 4 <= patch.len() {
        if &patch[pos..pos + 4] == b"EEOF" {
            break;
        }
        let off = u32::from_be_bytes([patch[pos], patch[pos + 1], patch[pos + 2], patch[pos + 3]]) as usize;
        pos += 4;
        if pos + 2 > patch.len() {
            return Err(anyhow!("Truncated IPS32 record size"));
        }
        let len = u16::from_be_bytes([patch[pos], patch[pos + 1]]) as usize;
        pos += 2;
        if len == 0 {
            if pos + 3 > patch.len() {
                return Err(anyhow!("Truncated IPS32 RLE record"));
            }
            let rle_len = u16::from_be_bytes([patch[pos], patch[pos + 1]]) as usize;
            let val = patch[pos + 2];
            pos += 3;
            let end = off.checked_add(rle_len).ok_or_else(|| anyhow!("IPS32 RLE offset overflow"))?;
            check_alloc_cap(end, "IPS32 RLE target")?;
            if end > target.len() { target.resize(end, 0); }
            target[off..end].fill(val);
        } else {
            if pos + len > patch.len() {
                return Err(anyhow!("Truncated IPS32 data record"));
            }
            let end = off.checked_add(len).ok_or_else(|| anyhow!("IPS32 offset overflow"))?;
            check_alloc_cap(end, "IPS32 target")?;
            if end > target.len() { target.resize(end, 0); }
            target[off..end].copy_from_slice(&patch[pos..pos + len]);
            pos += len;
        }
    }
    if is_nso0 {
        recalculate_nso0_segment_hashes(target);
    }
    Ok(())
}

const MAX_PATCH_OUTPUT_BYTES: usize = 512 * 1024 * 1024;

fn check_alloc_cap(size: usize, label: &str) -> Result<()> {
    if size > MAX_PATCH_OUTPUT_BYTES {
        return Err(anyhow!("{label} size {size} exceeds {MAX_PATCH_OUTPUT_BYTES} byte safety cap"));
    }
    Ok(())
}

/// Decompresses any LZ4-compressed `.text` / `.rodata` / `.data` segments inside an NSO0 binary,
/// updating header offsets/sizes and clearing compression flags (`flags & !0x07`).
pub fn decompress_nso0_segments(nso: &[u8]) -> Result<Vec<u8>> {
    if nso.len() < 0x100 || &nso[0..4] != b"NSO0" {
        return Err(anyhow!("Invalid NSO0 header"));
    }
    let flags = read_u32_le(nso, 0x0C);
    if (flags & 0x07) == 0 {
        return Ok(nso.to_vec());
    }
    let text_file_off = read_u32_le(nso, 0x10) as usize;
    let text_mem_off = read_u32_le(nso, 0x14) as usize;
    let text_size = read_u32_le(nso, 0x18) as usize;
    let mod_name_off = read_u32_le(nso, 0x1C) as usize;

    let ro_file_off = read_u32_le(nso, 0x20) as usize;
    let ro_mem_off = read_u32_le(nso, 0x24) as usize;
    let ro_size = read_u32_le(nso, 0x28) as usize;
    let mod_name_size = read_u32_le(nso, 0x2C) as usize;

    let data_file_off = read_u32_le(nso, 0x30) as usize;
    let data_mem_off = read_u32_le(nso, 0x34) as usize;
    let data_size = read_u32_le(nso, 0x38) as usize;

    let text_comp_size = read_u32_le(nso, 0x60) as usize;
    let ro_comp_size = read_u32_le(nso, 0x64) as usize;
    let data_comp_size = read_u32_le(nso, 0x68) as usize;

    let read_seg = |off: usize, comp_sz: usize, raw_sz: usize, is_comp: bool| -> Result<Vec<u8>> {
        if raw_sz == 0 {
            return Ok(Vec::new());
        }
        check_alloc_cap(raw_sz, "NSO0 segment")?;
        let src_len = if is_comp { comp_sz } else { raw_sz };
        let seg_end = off.checked_add(src_len).ok_or_else(|| anyhow!("NSO0 segment offset overflow"))?;
        if seg_end > nso.len() {
            return Err(anyhow!("NSO0 segment out of bounds (off=0x{off:X}, len=0x{src_len:X})"));
        }
        let slice = &nso[off..seg_end];
        if is_comp {
            decompress_lz4_block(slice, raw_sz)
        } else {
            Ok(slice.to_vec())
        }
    };

    let text_raw = read_seg(text_file_off, text_comp_size, text_size, (flags & 0x01) != 0)?;
    let ro_raw = read_seg(ro_file_off, ro_comp_size, ro_size, (flags & 0x02) != 0)?;
    let data_raw = read_seg(data_file_off, data_comp_size, data_size, (flags & 0x04) != 0)?;

    let new_mod_name_off = 0x100usize;
    let new_text_off = (new_mod_name_off + mod_name_size + 0x0F) & !0x0F;
    let new_text_off = new_text_off.max(0x100);
    let mut new_ro_off = if ro_mem_off >= text_mem_off {
        new_text_off + (ro_mem_off - text_mem_off)
    } else {
        new_text_off + text_size
    };
    if new_ro_off < new_text_off + text_size {
        new_ro_off = new_text_off + text_size;
    }
    let mut new_data_off = if data_mem_off >= ro_mem_off {
        new_ro_off + (data_mem_off - ro_mem_off)
    } else {
        new_ro_off + ro_size
    };
    if new_data_off < new_ro_off + ro_size {
        new_data_off = new_ro_off + ro_size;
    }

    let total_len = new_data_off.checked_add(data_size).ok_or_else(|| anyhow!("NSO0 total size overflow"))?;
    check_alloc_cap(total_len, "NSO0 output")?;
    let mut out = Vec::new();
    out.try_reserve_exact(total_len).map_err(|e| anyhow!("NSO0 allocation failed: {e}"))?;
    out.resize(total_len, 0);
    out[0..0x100].copy_from_slice(&nso[0..0x100]);
    if mod_name_size > 0
        && mod_name_off >= 0x100
        && mod_name_off + mod_name_size <= nso.len()
        && new_mod_name_off + mod_name_size <= new_text_off
    {
        out[new_mod_name_off..new_mod_name_off + mod_name_size]
            .copy_from_slice(&nso[mod_name_off..mod_name_off + mod_name_size]);
        write_u32_le(&mut out, 0x1C, new_mod_name_off as u32);
    }

    if !text_raw.is_empty() {
        out[new_text_off..new_text_off + text_raw.len()].copy_from_slice(&text_raw);
    }
    if !ro_raw.is_empty() {
        out[new_ro_off..new_ro_off + ro_raw.len()].copy_from_slice(&ro_raw);
    }
    if !data_raw.is_empty() {
        out[new_data_off..new_data_off + data_raw.len()].copy_from_slice(&data_raw);
    }

    write_u32_le(&mut out, 0x0C, flags & !0x07u32);
    write_u32_le(&mut out, 0x10, new_text_off as u32);
    write_u32_le(&mut out, 0x20, new_ro_off as u32);
    write_u32_le(&mut out, 0x30, new_data_off as u32);
    write_u32_le(&mut out, 0x60, text_size as u32);
    write_u32_le(&mut out, 0x64, ro_size as u32);
    write_u32_le(&mut out, 0x68, data_size as u32);
    Ok(out)
}

/// Recomputes NSO0 header SHA-256 hashes for `.text` (`0xA0`), `.rodata` (`0xC0`), and `.data` (`0xE0`).
pub fn recalculate_nso0_segment_hashes(nso: &mut [u8]) {
    if nso.len() < 0x100 || &nso[0..4] != b"NSO0" {
        return;
    }
    for (seg_off, hash_off) in [(0x10usize, 0xA0usize), (0x20, 0xC0), (0x30, 0xE0)] {
        let file_off = read_u32_le(nso, seg_off) as usize;
        let size = read_u32_le(nso, seg_off + 8) as usize;
        if size > 0 && file_off + size <= nso.len() {
            let digest: [u8; 32] = Sha256::digest(&nso[file_off..file_off + size]).into();
            nso[hash_off..hash_off + 32].copy_from_slice(&digest);
        }
    }
}

fn pchtxt_matches_nso_build_id(nso: &[u8], pchtxt: &str) -> bool {
    let Some(module_id) = extract_nso_build_id(nso) else {
        return true;
    };
    let mod_up = module_id.to_ascii_uppercase();
    let mut saw_nsobid = false;
    let mut matched = false;
    for raw in pchtxt.lines() {
        let line = raw.trim();
        if line.len() > 8 && line[..8].eq_ignore_ascii_case("@nsobid-") {
            saw_nsobid = true;
            let bid = line[8..]
                .split_whitespace()
                .next()
                .unwrap_or("")
                .trim()
                .to_ascii_uppercase();
            if !bid.is_empty() && mod_up.starts_with(&bid) {
                matched = true;
            }
        }
    }
    !saw_nsobid || matched
}

/// Applies an IPSwitch `.pchtxt` patch onto a mutable `NSO0` `Vec<u8>`:
/// verifies `@nsobid-` BuildID, LZ4-decompresses compressed NSO0 segments, applies `@enabled`
/// patches with `@flag offset_shift` (default `0x100` for NSO0), and recalculates SHA-256 segment hashes.
pub fn apply_pchtxt_to_nso0(nso: &mut Vec<u8>, pchtxt: &str) -> Result<usize> {
    if nso.len() >= 0x100 && &nso[0..4] == b"NSO0" {
        if !pchtxt_matches_nso_build_id(nso, pchtxt) {
            return Ok(0);
        }
        let flags = read_u32_le(nso, 0x0C);
        if (flags & 0x07) != 0 {
            let decompressed = decompress_nso0_segments(nso)?;
            *nso = decompressed;
        }
    }
    apply_pchtxt_patch(nso.as_mut_slice(), pchtxt)
}

/// Applies an IPSwitch `.pchtxt` patch text onto an uncompressed binary buffer.
/// For NSO0 binaries, verifies `@nsobid-`, defaults `offset_shift` to `0x100`, and recalculates SHA-256 hashes.
pub fn apply_pchtxt_patch(target: &mut [u8], pchtxt: &str) -> Result<usize> {
    let is_nso0 = target.len() >= 0x100 && &target[0..4] == b"NSO0";
    if is_nso0 {
        if !pchtxt_matches_nso_build_id(target, pchtxt) {
            return Ok(0);
        }
        let flags = read_u32_le(target, 0x0C);
        if (flags & 0x07) != 0 {
            return Err(anyhow!(
                "NSO0 segments are LZ4-compressed; call apply_pchtxt_to_nso0() to decompress first"
            ));
        }
    }
    let mut shift = if is_nso0 { 0x100usize } else { 0usize };
    let mut enabled = false;
    let mut applied = 0usize;
    for raw in pchtxt.lines() {
        let line = raw.split("//").next().unwrap_or("").trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.eq_ignore_ascii_case("@enabled") {
            enabled = true;
            continue;
        }
        if line.eq_ignore_ascii_case("@disabled") {
            enabled = false;
            continue;
        }
        if line.eq_ignore_ascii_case("@stop") {
            break;
        }
        if line.len() >= 5 && line[..5].eq_ignore_ascii_case("@flag") {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 3 && parts[1].eq_ignore_ascii_case("offset_shift") {
                let v = parts[2].trim().trim_start_matches("0x").trim_start_matches("0X");
                if let Ok(parsed) = usize::from_str_radix(v, 16) {
                    shift = parsed;
                }
            }
            continue;
        }
        if !enabled || line.starts_with('@') {
            continue;
        }
        let mut parts = line.split_whitespace();
        let (Some(off_hex), Some(bytes_hex)) = (parts.next(), parts.next()) else {
            continue;
        };
        let Ok(off) = usize::from_str_radix(off_hex.trim_start_matches("0x").trim_start_matches("0X"), 16) else {
            continue;
        };
        let Some(data) = crate::hac::hex_decode(bytes_hex) else {
            continue;
        };
        let abs = off.checked_add(shift).ok_or_else(|| anyhow!("pchtxt offset overflow"))?;
        let end = abs.checked_add(data.len()).ok_or_else(|| anyhow!("pchtxt end offset overflow"))?;
        let min_off = if is_nso0 { 0x100usize } else { 0usize };
        if abs >= min_off && end <= target.len() && end <= MAX_PATCH_OUTPUT_BYTES {
            target[abs..end].copy_from_slice(&data);
            applied += 1;
        }
    }
    if applied > 0 && is_nso0 {
        recalculate_nso0_segment_hashes(target);
    }
    Ok(applied)
}

pub fn decompress_lz4_block(input: &[u8], expected_size: usize) -> Result<Vec<u8>> {
    lz4_flex::decompress(input, expected_size).map_err(|e| anyhow!("LZ4 decompress error: {e}"))
}

fn read_bps_vlq(data: &[u8], pos: &mut usize) -> Result<u64> {
    let mut result = 0u64;
    let mut shift = 0u32;
    loop {
        if *pos >= data.len() {
            return Err(anyhow!("Unexpected EOF in BPS varint"));
        }
        let b = data[*pos];
        *pos += 1;
        let part = ((b & 0x7F) as u64)
            .checked_shl(shift)
            .ok_or_else(|| anyhow!("BPS varint shift overflow"))?;
        result = result.checked_add(part).ok_or_else(|| anyhow!("BPS varint overflow"))?;
        if (b & 0x80) != 0 {
            return Ok(result);
        }
        if shift >= 56 {
            return Err(anyhow!("BPS varint overflow"));
        }
        shift += 7;
        let bias = 1u64
            .checked_shl(shift)
            .ok_or_else(|| anyhow!("BPS varint shift overflow"))?;
        result = result.checked_add(bias).ok_or_else(|| anyhow!("BPS varint overflow"))?;
    }
}

/// Applies a BPS (`BPS1`) patch onto `source`, returning the patched byte buffer.
/// When `source` is an NSO0 binary, decompresses LZ4 segments first and recalculates SHA-256 hashes after.
pub fn apply_bps_patch(source: &[u8], patch: &[u8]) -> Result<Vec<u8>> {
    if patch.len() < 16 || &patch[0..4] != b"BPS1" {
        return Err(anyhow!("Invalid BPS1 magic"));
    }
    let is_nso0 = source.len() >= 0x100 && &source[0..4] == b"NSO0";
    let decomp_holder = if is_nso0 && (read_u32_le(source, 0x0C) & 0x07) != 0 {
        Some(decompress_nso0_segments(source)?)
    } else {
        None
    };
    let source = decomp_holder.as_deref().unwrap_or(source);
    let body_end = patch.len() - 12; // 3 trailing CRC32s (source, target, patch)
    let crc32_ieee = |bytes: &[u8]| -> u32 {
        let mut h = flate2::Crc::new();
        h.update(bytes);
        h.sum()
    };
    let expected_src_crc = read_u32_le(patch, body_end);
    let expected_dst_crc = read_u32_le(patch, body_end + 4);
    let expected_patch_crc = read_u32_le(patch, body_end + 8);
    let actual_patch_crc = crc32_ieee(&patch[..patch.len() - 4]);
    if actual_patch_crc != expected_patch_crc {
        return Err(anyhow!("BPS patch CRC32 mismatch (expected 0x{expected_patch_crc:08X}, got 0x{actual_patch_crc:08X})"));
    }
    let actual_src_crc = crc32_ieee(source);
    if actual_src_crc != expected_src_crc {
        return Err(anyhow!("BPS source CRC32 mismatch (expected 0x{expected_src_crc:08X}, got 0x{actual_src_crc:08X})"));
    }
    let mut pos = 4usize;
    let _src_size = read_bps_vlq(patch, &mut pos)? as usize;
    let dst_size_u64 = read_bps_vlq(patch, &mut pos)?;
    let dst_size = usize::try_from(dst_size_u64).map_err(|_| anyhow!("BPS target size overflow"))?;
    check_alloc_cap(dst_size, "BPS target")?;
    let meta_size = usize::try_from(read_bps_vlq(patch, &mut pos)?).map_err(|_| anyhow!("BPS metadata size overflow"))?;
    pos = pos.checked_add(meta_size).ok_or_else(|| anyhow!("BPS metadata overflow"))?;
    if pos > body_end {
        return Err(anyhow!("BPS metadata exceeds patch bounds"));
    }

    let mut target = Vec::new();
    target.try_reserve(dst_size).map_err(|e| anyhow!("BPS target allocation failed: {e}"))?;
    let mut src_rel = 0isize;
    let mut dst_rel = 0isize;

    while pos < body_end {
        let data = read_bps_vlq(patch, &mut pos)?;
        let cmd = data & 3;
        let len_u64 = (data >> 2).checked_add(1).ok_or_else(|| anyhow!("BPS command length overflow"))?;
        let len = usize::try_from(len_u64).map_err(|_| anyhow!("BPS command length overflow"))?;
        if target.len().checked_add(len).map(|n| n > dst_size).unwrap_or(true) {
            return Err(anyhow!("BPS command exceeds declared target size"));
        }
        match cmd {
            0 => {
                // SourceRead
                let start = target.len();
                for i in 0..len {
                    let b = start.checked_add(i).and_then(|idx| source.get(idx)).copied().unwrap_or(0);
                    target.push(b);
                }
            }
            1 => {
                // TargetRead
                let end = pos.checked_add(len).ok_or_else(|| anyhow!("BPS TargetRead offset overflow"))?;
                if end > body_end {
                    return Err(anyhow!("BPS TargetRead out of bounds"));
                }
                target.extend_from_slice(&patch[pos..end]);
                pos = end;
            }
            2 => {
                // SourceCopy
                let raw = read_bps_vlq(patch, &mut pos)?;
                let delta = isize::try_from(raw >> 1).map_err(|_| anyhow!("BPS SourceCopy delta overflow"))?;
                src_rel = if (raw & 1) != 0 {
                    src_rel.checked_sub(delta).ok_or_else(|| anyhow!("BPS SourceCopy offset underflow"))?
                } else {
                    src_rel.checked_add(delta).ok_or_else(|| anyhow!("BPS SourceCopy offset overflow"))?
                };
                for _ in 0..len {
                    if src_rel < 0 || src_rel as usize >= source.len() {
                        target.push(0);
                    } else {
                        target.push(source[src_rel as usize]);
                    }
                    src_rel = src_rel.checked_add(1).ok_or_else(|| anyhow!("BPS SourceCopy offset overflow"))?;
                }
            }
            3 => {
                // TargetCopy
                let raw = read_bps_vlq(patch, &mut pos)?;
                let delta = isize::try_from(raw >> 1).map_err(|_| anyhow!("BPS TargetCopy delta overflow"))?;
                dst_rel = if (raw & 1) != 0 {
                    dst_rel.checked_sub(delta).ok_or_else(|| anyhow!("BPS TargetCopy offset underflow"))?
                } else {
                    dst_rel.checked_add(delta).ok_or_else(|| anyhow!("BPS TargetCopy offset overflow"))?
                };
                for _ in 0..len {
                    if dst_rel < 0 || dst_rel as usize >= target.len() {
                        target.push(0);
                    } else {
                        let b = target[dst_rel as usize];
                        target.push(b);
                    }
                    dst_rel = dst_rel.checked_add(1).ok_or_else(|| anyhow!("BPS TargetCopy offset overflow"))?;
                }
            }
            _ => unreachable!(),
        }
    }
    if target.len() != dst_size {
        return Err(anyhow!("BPS output size mismatch: expected {dst_size}, got {}", target.len()));
    }
    let actual_dst_crc = crc32_ieee(&target);
    if actual_dst_crc != expected_dst_crc {
        return Err(anyhow!("BPS target CRC32 mismatch (expected 0x{expected_dst_crc:08X}, got 0x{actual_dst_crc:08X})"));
    }
    if target.len() >= 0x100 && &target[0..4] == b"NSO0" {
        recalculate_nso0_segment_hashes(&mut target);
    }
    Ok(target)
}

/// Strips junk files (`.bak`, `.tmp`, `Thumbs.db`, `.DS_Store`) and optimizes PNGs in-process
/// using native Rust `oxipng::optimize_from_memory` across bounded worker threads (zero `.exe` spawns).
pub fn optimize_mod_directory(dir: &Path, run_oxipng: bool) -> (usize, usize) {
    use rayon::prelude::*;

    let junk = [".bak", ".tmp", ".orig", "thumbs.db", ".ds_store", "desktop.ini"];
    let mut removed = 0usize;
    let mut pngs = Vec::new();
    for entry in walkdir::WalkDir::new(dir).into_iter().filter_map(|e| e.ok()) {
        if !entry.file_type().is_file() { continue; }
        let fname = entry.file_name().to_string_lossy().to_ascii_lowercase();
        if junk.iter().any(|j| fname == *j || fname.ends_with(j)) {
            if std::fs::remove_file(entry.path()).is_ok() {
                removed += 1;
            }
        } else if fname.ends_with(".png") {
            pngs.push(entry.path().to_path_buf());
        }
    }
    let optimized = AtomicUsize::new(0);
    if run_oxipng && !pngs.is_empty() {
        let num_cpus = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(2);
        let workers = (num_cpus / 2).clamp(1, 4);
        let mut opts = oxipng::Options::from_preset(4);
        opts.strip = oxipng::StripChunks::Safe;

        let optimize_one = |p: &Path| {
            let Ok(raw) = std::fs::read(p) else { return; };
            if raw.len() < 8 || &raw[..8] != b"\x89PNG\r\n\x1A\n" {
                return;
            }
            let Ok(out) = oxipng::optimize_from_memory(&raw, &opts) else { return; };
            if out.len() >= raw.len()
                || out.len() < 8
                || &out[..8] != b"\x89PNG\r\n\x1A\n"
                || image::load_from_memory(&out).is_err()
            {
                return;
            }
            let fname = p.file_name().and_then(|n| n.to_str()).unwrap_or("img.png");
            let parent = p.parent().unwrap_or_else(|| Path::new("."));
            let nonce = rand::random::<u32>();
            let tmp_path = parent.join(format!(".{fname}.oxipng.{nonce}.tmp"));
            if std::fs::write(&tmp_path, &out).is_err() {
                let _ = std::fs::remove_file(&tmp_path);
                return;
            }
            let bak_path = parent.join(format!(".{fname}.oxipng.{nonce}.bak"));
            let replaced = if std::fs::rename(p, &bak_path).is_ok() {
                if std::fs::rename(&tmp_path, p).is_ok() {
                    let _ = std::fs::remove_file(&bak_path);
                    true
                } else {
                    let _ = std::fs::rename(&bak_path, p);
                    let _ = std::fs::remove_file(&tmp_path);
                    false
                }
            } else {
                let _ = std::fs::remove_file(&tmp_path);
                false
            };
            if replaced {
                optimized.fetch_add(1, Ordering::Relaxed);
            }
        };

        if let Ok(pool) = rayon::ThreadPoolBuilder::new().num_threads(workers).build() {
            pool.install(|| {
                pngs.par_iter().for_each(|p| optimize_one(p));
            });
        } else {
            for p in &pngs {
                optimize_one(p);
            }
        }
    }
    (removed, optimized.load(Ordering::Relaxed))
}

/// Resolves the user data `patches/` directory, creating it on demand if missing.
pub fn resolve_data_patches_dir() -> std::path::PathBuf {
    let data_dir = {
        #[cfg(target_os = "windows")]
        {
            let exe_dir = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf()));
            if exe_dir.as_deref().map(crate::storage::resolve_portable_mode).unwrap_or(false) {
                exe_dir.unwrap().join("data")
            } else {
                std::env::var_os("LOCALAPPDATA")
                    .map(std::path::PathBuf::from)
                    .unwrap_or_else(std::env::temp_dir)
                    .join("STORM SWITCH BOX")
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            std::env::var_os("XDG_DATA_HOME")
                .map(|p| std::path::PathBuf::from(p).join("STORM SWITCH BOX"))
                .unwrap_or_else(|| std::path::PathBuf::from("/storage/emulated/0/STORM SWITCH BOX"))
        }
    };
    let patches_dir = data_dir.join("patches");
    let _ = std::fs::create_dir_all(&patches_dir);
    patches_dir
}

/// Scans patch directories (`tools/patches/{TitleId}/`, `<exe_dir>/tools/patches/{TitleId}/`,
/// `<data_dir>/patches/{TitleId}/`, and custom roots) for `.ips`/`.bps`/`.pchtxt`
/// matching the NSO `main` BuildID at offset `0x40` and applies them in place.
pub fn try_inject_graphics_patches(
    main_nso: &mut Vec<u8>,
    title_id: u64,
    extra_roots: &[std::path::PathBuf],
) -> usize {
    if main_nso.len() < 0x60 || &main_nso[0..4] != b"NSO0" {
        return 0;
    }
    let build_id_hex: String = main_nso[0x40..0x60]
        .iter()
        .take_while(|&&b| b != 0 || main_nso[0x40..0x50].iter().any(|&x| x != 0))
        .take(32)
        .map(|b| format!("{b:02X}"))
        .collect();
    let bid_short = build_id_hex.trim_end_matches('0').to_ascii_lowercase();
    let tid_hex = format!("{title_id:016X}");
    let mut raw_roots = vec![std::path::PathBuf::from("tools").join("patches").join(&tid_hex)];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            raw_roots.push(d.join("tools").join("patches").join(&tid_hex));
        }
    }
    raw_roots.push(resolve_data_patches_dir().join(&tid_hex));
    for er in extra_roots {
        raw_roots.push(er.join(&tid_hex));
    }
    let mut seen_dirs = std::collections::HashSet::new();
    let mut roots = Vec::new();
    for r in raw_roots {
        let key = std::fs::canonicalize(&r).unwrap_or_else(|_| r.clone());
        if seen_dirs.insert(key) {
            roots.push(r);
        }
    }
    let mut applied = 0usize;
    for dir in roots {
        if !dir.is_dir() { continue; }
        for e in walkdir::WalkDir::new(&dir).into_iter().filter_map(|x| x.ok()) {
            if !e.file_type().is_file() { continue; }
            let name = e.file_name().to_string_lossy().to_ascii_lowercase();
            let matches_bid = bid_short.is_empty() || name.contains(&bid_short[..bid_short.len().min(16)]) || !name.chars().take(8).all(|c| c.is_ascii_hexdigit());
            if !matches_bid { continue; }
            if name.ends_with(".ips") || name.ends_with(".ips32") {
                if let Ok(p) = std::fs::read(e.path()) {
                    if apply_ips_patch(main_nso, &p).is_ok() { applied += 1; }
                }
            } else if name.ends_with(".bps") {
                if let Ok(p) = std::fs::read(e.path()) {
                    if let Ok(out) = apply_bps_patch(main_nso, &p) { *main_nso = out; applied += 1; }
                }
            } else if name.ends_with(".pchtxt") {
                if let Ok(t) = std::fs::read_to_string(e.path()) {
                    if let Ok(cnt) = apply_pchtxt_to_nso0(main_nso, &t) {
                        if cnt > 0 {
                            applied += 1;
                        }
                    }
                }
            }
        }
    }
    applied
}

fn normalize_badge_corner(tok: &str) -> Option<&'static str> {
    match tok {
        "tl" | "top_left" | "topleft" => Some("tl"),
        "tr" | "top_right" | "topright" => Some("tr"),
        "bl" | "bottom_left" | "bottomleft" => Some("bl"),
        "br" | "bottom_right" | "bottomright" => Some("br"),
        "bottom" => Some("bottom"),
        _ => None,
    }
}

/// Parses comma-separated multi-badge tokens and optional corner token.
fn parse_badges_and_corner(badges_csv: &str, custom_text: &str, default_corner: &str) -> (String, Vec<String>) {
    let mut corner = {
        let dc = default_corner.trim().to_ascii_lowercase();
        normalize_badge_corner(&dc).unwrap_or("br").to_string()
    };
    let mut corner_set = false;
    let mut badges: Vec<String> = Vec::new();
    let mut seen = std::collections::HashSet::new();

    for source in [badges_csv, custom_text] {
        for raw in source.split([',', ';']) {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                continue;
            }
            let low = trimmed.to_ascii_lowercase();
            if low == "none" {
                continue;
            }
            if let Some(norm) = normalize_badge_corner(&low) {
                if !corner_set {
                    corner = norm.to_string();
                    corner_set = true;
                }
                continue;
            }
            let up = trimmed.to_ascii_uppercase();
            if seen.insert(up.clone()) {
                badges.push(up);
            }
        }
    }
    (corner, badges)
}

fn badge_pill_color(text: &str) -> [u8; 4] {
    if text.contains("RUS") || text == "RU" {
        [22, 163, 74, 235]
    } else if text.contains("60") || text.contains("FPS") {
        [14, 165, 233, 235]
    } else if text.contains("DLC") {
        [139, 92, 246, 235]
    } else if text.contains("UPD") {
        [20, 184, 166, 235]
    } else if text.contains("CHEAT") {
        [236, 72, 153, 235]
    } else if text.contains("MOD") {
        [245, 158, 11, 235]
    } else if text.contains("EXEFS") || text.contains("PATCH") || text.contains("HD") || text.contains("4K") {
        [99, 102, 241, 235]
    } else {
        [245, 158, 11, 235]
    }
}

/// Computes non-overlapping stacked/wrapped pill rectangles `(x, y, w, h)` anchored at `corner`.
fn layout_badge_pills(w: u32, h: u32, corner: &str, labels: &[String], scale: u32) -> Vec<(u32, u32, u32, u32)> {
    let margin = 4 * scale;
    let gap = 3 * scale;
    let char_w = 6 * scale;
    let char_h = 7 * scale;
    let pad_x = 5 * scale;
    let pad_y = 3 * scale;
    let bh = (char_h + pad_y * 2).min(h);

    let mut rects = Vec::with_capacity(labels.len());
    if corner == "bottom" {
        let mut cursor_x = margin;
        let mut row_y = h.saturating_sub(bh + margin / 2);
        for lbl in labels {
            let bw = ((lbl.chars().count() as u32) * char_w + pad_x * 2).min(w.saturating_sub(margin * 2)).max(1);
            if cursor_x > margin && cursor_x + bw + margin > w {
                cursor_x = margin;
                row_y = row_y.saturating_sub(bh + gap);
            }
            rects.push((cursor_x, row_y, bw, bh));
            cursor_x = cursor_x.saturating_add(bw + gap);
        }
        return rects;
    }

    let is_right = corner == "tr" || corner == "br";
    let is_bottom = corner == "bl" || corner == "br";
    let mut col_offset_x = margin;
    let mut col_max_w = 0u32;
    let mut cursor_y = if is_bottom { h.saturating_sub(bh + margin) } else { margin };
    let mut first_in_col = true;

    for lbl in labels {
        let bw = ((lbl.chars().count() as u32) * char_w + pad_x * 2).min(w.saturating_sub(margin * 2)).max(1);
        let needs_wrap = if is_bottom {
            !first_in_col && cursor_y < margin
        } else {
            !first_in_col && cursor_y + bh + margin > h
        };
        if needs_wrap {
            col_offset_x = col_offset_x.saturating_add(col_max_w + gap);
            col_max_w = 0;
            cursor_y = if is_bottom { h.saturating_sub(bh + margin) } else { margin };
        }
        let x = if is_right {
            w.saturating_sub(bw + col_offset_x)
        } else {
            col_offset_x.min(w.saturating_sub(bw))
        };
        let y = cursor_y.min(h.saturating_sub(bh));
        rects.push((x, y, bw, bh));
        col_max_w = col_max_w.max(bw);
        if is_bottom {
            cursor_y = cursor_y.saturating_sub(bh + gap);
        } else {
            cursor_y = cursor_y.saturating_add(bh + gap);
        }
        first_in_col = false;
    }
    rects
}

/// Renders one or more comma-separated badges (e.g. `"RUS,MOD,60FPS,UPD,DLC,CHEATS"`) plus optional
/// `custom_text` onto an image as crisp, non-overlapping stacked/corner pills (PNG output).
pub fn overlay_badges_on_image(img_bytes: &[u8], badges_csv: &str, custom_text: &str) -> Result<Vec<u8>> {
    overlay_badges_on_image_ext(img_bytes, badges_csv, custom_text, "br", false)
}

/// Extended multi-badge renderer with optional corner default and 256x256 JPEG output for Switch icons.
pub fn overlay_badges_on_image_ext(
    img_bytes: &[u8],
    badges_csv: &str,
    custom_text: &str,
    default_corner: &str,
    resize_256_jpeg: bool,
) -> Result<Vec<u8>> {
    use image::{ImageFormat, Rgba, RgbaImage};
    let img = image::load_from_memory(img_bytes)?;
    let mut rgba: RgbaImage = if resize_256_jpeg {
        img.resize_exact(256, 256, image::imageops::FilterType::Lanczos3).to_rgba8()
    } else {
        img.to_rgba8()
    };
    let (corner, labels) = parse_badges_and_corner(badges_csv, custom_text, default_corner);
    if !labels.is_empty() {
        let (w, h) = rgba.dimensions();
        let mut scale: u32 = if w >= 200 && h >= 160 { 2 } else { 1 };
        if scale == 2 && labels.len() > 8 {
            scale = 1;
        }
        let rects = layout_badge_pills(w, h, &corner, &labels, scale);
        let char_w = 6 * scale;
        let char_h = 7 * scale;
        let border = Rgba([255, 255, 255, 215]);
        for (lbl, (bx, by, bw, bh)) in labels.iter().zip(rects.iter().copied()) {
            let bg = Rgba(badge_pill_color(lbl));
            for y in by..(by + bh).min(h) {
                for x in bx..(bx + bw).min(w) {
                    let is_border = x == bx || x + 1 == bx + bw || y == by || y + 1 == by + bh;
                    let dst = rgba.get_pixel_mut(x, y);
                    let src = if is_border { border } else { bg };
                    let a = src[3] as f32 / 255.0;
                    for c in 0..3 {
                        dst[c] = (src[c] as f32 * a + dst[c] as f32 * (1.0 - a)) as u8;
                    }
                    dst[3] = 255;
                }
            }
            let tw = (lbl.chars().count() as u32) * char_w;
            let tx = bx + bw.saturating_sub(tw) / 2;
            let ty = by + bh.saturating_sub(char_h) / 2;
            for (idx, ch) in lbl.chars().enumerate() {
                let glyph = bitmap_glyph_5x7(ch);
                for (row, &bits) in glyph.iter().enumerate() {
                    for col in 0..5u32 {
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

pub(crate) fn bitmap_glyph_5x7(ch: char) -> [u8; 7] {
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
        ':' => [0x00, 0x0C, 0x0C, 0x00, 0x0C, 0x0C, 0x00],
        '/' => [0x01, 0x01, 0x02, 0x04, 0x08, 0x10, 0x10],
        '!' => [0x04, 0x04, 0x04, 0x04, 0x04, 0x00, 0x04],
        '?' => [0x0E, 0x11, 0x01, 0x02, 0x04, 0x00, 0x04],
        '_' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x1F],
        '%' => [0x19, 0x19, 0x02, 0x04, 0x08, 0x13, 0x13],
        '*' => [0x00, 0x15, 0x0E, 0x1F, 0x0E, 0x15, 0x00],
        _ => [0x00; 7],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ips_patch_roundtrip() {
        let mut buf = b"HELLO WORLD".to_vec();
        // PATCH at offset 6, len 4, "RUST", EOF
        let mut patch = b"PATCH".to_vec();
        patch.extend_from_slice(&[0x00, 0x00, 0x06, 0x00, 0x04]);
        patch.extend_from_slice(b"RUST");
        patch.extend_from_slice(b"EOF");
        apply_ips_patch(&mut buf, &patch).unwrap();
        assert_eq!(&buf, b"HELLO RUSTD");
    }

    #[test]
    fn bps_patch_roundtrip() {
        let src = b"ABCDEFGH".to_vec();
        let expected_out = b"ABCDWXYZ";
        let crc = |b: &[u8]| {
            let mut h = flate2::Crc::new();
            h.update(b);
            h.sum()
        };
        let mut patch = b"BPS1".to_vec();
        patch.push(0x88); // src_size = 8
        patch.push(0x88); // dst_size = 8
        patch.push(0x80); // meta_size = 0
        patch.push(0x80 | ((3 << 2) | 0)); // SourceRead len=4 ("ABCD")
        patch.push(0x80 | ((3 << 2) | 1)); // TargetRead len=4 ("WXYZ")
        patch.extend_from_slice(b"WXYZ");
        patch.extend_from_slice(&crc(&src).to_le_bytes());
        patch.extend_from_slice(&crc(expected_out).to_le_bytes());
        let patch_crc = crc(&patch);
        patch.extend_from_slice(&patch_crc.to_le_bytes());
        let out = apply_bps_patch(&src, &patch).unwrap();
        assert_eq!(&out, expected_out);

        // Tampered CRC must fail closed
        let mut bad = patch.clone();
        let last = bad.len() - 1;
        bad[last] ^= 0xFF;
        assert!(apply_bps_patch(&src, &bad).is_err());
    }

    #[test]
    fn multi_badge_overlay_stacks_without_overlap() {
        let base = image::RgbaImage::from_pixel(256, 256, image::Rgba([20, 24, 38, 255]));
        let mut png = Vec::new();
        image::DynamicImage::ImageRgba8(base)
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        let csv = "RUS,MOD,60FPS,UPD,DLC,CHEATS";
        let (corner, labels) = parse_badges_and_corner(csv, "V2", "br");
        assert_eq!(corner, "br");
        assert_eq!(labels.len(), 7);
        let rects = layout_badge_pills(256, 256, &corner, &labels, 2);
        assert_eq!(rects.len(), 7);
        for i in 0..rects.len() {
            let (ax, ay, aw, ah) = rects[i];
            for j in (i + 1)..rects.len() {
                let (bx, by, bw, bh) = rects[j];
                let overlap = ax < bx + bw && ax + aw > bx && ay < by + bh && ay + ah > by;
                assert!(!overlap, "pills {i} and {j} overlap: {:?} vs {:?}", rects[i], rects[j]);
            }
        }
        let out = overlay_badges_on_image(&png, csv, "V2").unwrap();
        let dec = image::load_from_memory(&out).unwrap().to_rgba8();
        assert_eq!(dec.dimensions(), (256, 256));
        assert_ne!(dec.get_pixel(240, 240).0, [20, 24, 38, 255]);
    }

    #[test]
    fn pchtxt_nso0_honors_nsobid_decompresses_lz4_and_recomputes_sha256() {
        let text_raw = vec![0x11u8; 0x80];
        let ro_raw = vec![0x22u8; 0x40];
        let data_raw = vec![0x33u8; 0x40];
        let text_lz4 = lz4_flex::compress(&text_raw);
        let ro_lz4 = lz4_flex::compress(&ro_raw);
        let data_lz4 = lz4_flex::compress(&data_raw);

        let text_off = 0x100usize;
        let ro_off = text_off + text_lz4.len();
        let data_off = ro_off + ro_lz4.len();
        let mut nso = vec![0u8; data_off + data_lz4.len()];
        nso[0..4].copy_from_slice(b"NSO0");
        write_u32_le(&mut nso, 0x0C, 0x3F); // all 3 LZ4 compressed + all 3 hash checks enabled
        write_u32_le(&mut nso, 0x10, text_off as u32);
        write_u32_le(&mut nso, 0x14, 0x0000);
        write_u32_le(&mut nso, 0x18, text_raw.len() as u32);
        write_u32_le(&mut nso, 0x20, ro_off as u32);
        write_u32_le(&mut nso, 0x24, 0x0080);
        write_u32_le(&mut nso, 0x28, ro_raw.len() as u32);
        write_u32_le(&mut nso, 0x30, data_off as u32);
        write_u32_le(&mut nso, 0x34, 0x00C0);
        write_u32_le(&mut nso, 0x38, data_raw.len() as u32);
        // ModuleId (BuildID) at 0x40
        nso[0x40..0x48].copy_from_slice(&[0xAB, 0xCD, 0xEF, 0x01, 0x23, 0x45, 0x67, 0x89]);
        write_u32_le(&mut nso, 0x60, text_lz4.len() as u32);
        write_u32_le(&mut nso, 0x64, ro_lz4.len() as u32);
        write_u32_le(&mut nso, 0x68, data_lz4.len() as u32);
        nso[text_off..ro_off].copy_from_slice(&text_lz4);
        nso[ro_off..data_off].copy_from_slice(&ro_lz4);
        nso[data_off..].copy_from_slice(&data_lz4);

        // Wrong @nsobid- must refuse to touch NSO
        let wrong_pch = "@nsobid-DEADBEEF\n@flag offset_shift 0x100\n@enabled\n00000004 1F2003D5\n";
        let mut untouched = nso.clone();
        assert_eq!(apply_pchtxt_to_nso0(&mut untouched, wrong_pch).unwrap(), 0);
        assert_eq!(untouched, nso);

        // Matching @nsobid- must decompress LZ4, apply patch at 0x100 + 0x04, clear LZ4 flags, and update SHA-256
        let ok_pch = "@nsobid-ABCDEF0123456789\n@flag offset_shift 0x100\n@enabled\n00000004 1F2003D5\n@stop\n00000008 FFFFFFFF\n";
        let applied = apply_pchtxt_to_nso0(&mut nso, ok_pch).unwrap();
        assert_eq!(applied, 1);
        assert_eq!(read_u32_le(&nso, 0x0C) & 0x07, 0);
        assert_eq!(&nso[0x104..0x108], &[0x1F, 0x20, 0x03, 0xD5]);
        assert_eq!(&nso[0x108..0x10C], &[0x11, 0x11, 0x11, 0x11]); // @stop prevented patching 0x08
        let expected_text_sha: [u8; 32] = Sha256::digest(&nso[0x100..0x180]).into();
        assert_eq!(&nso[0xA0..0xC0], &expected_text_sha);
        let expected_ro_sha: [u8; 32] = Sha256::digest(&nso[0x180..0x1C0]).into();
        assert_eq!(&nso[0xC0..0xE0], &expected_ro_sha);
        let expected_data_sha: [u8; 32] = Sha256::digest(&nso[0x1C0..0x200]).into();
        assert_eq!(&nso[0xE0..0x100], &expected_data_sha);
    }

    #[test]
    fn ips32_patch_roundtrip() {
        let mut buf = b"HELLO WORLD!".to_vec();
        let mut patch = b"IPS32".to_vec();
        // Record 1: offset 6 (4-byte BE), len 4, "RUST"
        patch.extend_from_slice(&6u32.to_be_bytes());
        patch.extend_from_slice(&4u16.to_be_bytes());
        patch.extend_from_slice(b"RUST");
        // Record 2 (RLE): offset 0x10, len 0, rle_len 3, 'Z'
        patch.extend_from_slice(&0x10u32.to_be_bytes());
        patch.extend_from_slice(&0u16.to_be_bytes());
        patch.extend_from_slice(&3u16.to_be_bytes());
        patch.push(b'Z');
        patch.extend_from_slice(b"EEOF");
        apply_ips_patch(&mut buf, &patch).unwrap();
        assert_eq!(&buf[0..12], b"HELLO RUSTD!");
        assert_eq!(&buf[0x10..0x13], b"ZZZ");
    }

    #[test]
    fn nso0_ips_and_ips32_roundtrip() {
        let text_raw = vec![0x11u8; 0x80];
        let text_lz4 = lz4_flex::compress(&text_raw);
        let text_off = 0x100usize;
        let mut nso = vec![0u8; text_off + text_lz4.len()];
        nso[0..4].copy_from_slice(b"NSO0");
        write_u32_le(&mut nso, 0x0C, 0x09); // text LZ4 compressed + hash check
        write_u32_le(&mut nso, 0x10, text_off as u32);
        write_u32_le(&mut nso, 0x14, 0x0000);
        write_u32_le(&mut nso, 0x18, text_raw.len() as u32);
        write_u32_le(&mut nso, 0x60, text_lz4.len() as u32);
        nso[text_off..].copy_from_slice(&text_lz4);

        let mut ips = b"PATCH".to_vec();
        ips.extend_from_slice(&[0x00, 0x01, 0x04, 0x00, 0x04]); // offset 0x104, len 4
        ips.extend_from_slice(&[0x1F, 0x20, 0x03, 0xD5]);
        ips.extend_from_slice(b"EOF");

        let mut nso_ips = nso.clone();
        apply_ips_patch(&mut nso_ips, &ips).unwrap();
        assert_eq!(read_u32_le(&nso_ips, 0x0C) & 0x07, 0);
        assert_eq!(&nso_ips[0x104..0x108], &[0x1F, 0x20, 0x03, 0xD5]);
        let expected_sha: [u8; 32] = Sha256::digest(&nso_ips[0x100..0x180]).into();
        assert_eq!(&nso_ips[0xA0..0xC0], &expected_sha);

        let mut ips32 = b"IPS32".to_vec();
        ips32.extend_from_slice(&0x108u32.to_be_bytes());
        ips32.extend_from_slice(&4u16.to_be_bytes());
        ips32.extend_from_slice(&[0xC0, 0x03, 0x5F, 0xD6]);
        ips32.extend_from_slice(b"EEOF");

        apply_ips_patch(&mut nso_ips, &ips32).unwrap();
        assert_eq!(&nso_ips[0x108..0x10C], &[0xC0, 0x03, 0x5F, 0xD6]);
        let expected_sha2: [u8; 32] = Sha256::digest(&nso_ips[0x100..0x180]).into();
        assert_eq!(&nso_ips[0xA0..0xC0], &expected_sha2);
    }

    #[test]
    fn native_oxipng_optimizes_mod_directory_losslessly() {
        let dir = std::env::temp_dir().join(format!("ssb_oxipng_{}", rand::random::<u32>()));
        std::fs::create_dir_all(&dir).unwrap();
        let png_path = dir.join("tex.png");
        let junk_path = dir.join("old.bak");
        std::fs::write(&junk_path, b"junk").unwrap();

        // Build an uncompressed/fast PNG with a strippable tEXt metadata chunk so oxipng shrinks it
        let mut img = image::RgbaImage::new(64, 64);
        for (x, y, px) in img.enumerate_pixels_mut() {
            *px = image::Rgba([((x * 4) & 0xFF) as u8, ((y * 4) & 0xFF) as u8, 128, 255]);
        }
        let mut raw_png = Vec::new();
        {
            use image::ImageEncoder;
            let enc = image::codecs::png::PngEncoder::new_with_quality(
                &mut raw_png,
                image::codecs::png::CompressionType::Fast,
                image::codecs::png::FilterType::NoFilter,
            );
            enc.write_image(img.as_raw(), 64, 64, image::ExtendedColorType::Rgba8).unwrap();
        }
        let orig_len = raw_png.len();
        std::fs::write(&png_path, &raw_png).unwrap();

        let (removed, optimized) = optimize_mod_directory(&dir, true);
        assert_eq!(removed, 1);
        assert!(!junk_path.exists());
        assert_eq!(optimized, 1);

        let opt_bytes = std::fs::read(&png_path).unwrap();
        assert!(opt_bytes.len() <= orig_len);
        let decoded = image::load_from_memory(&opt_bytes).unwrap().to_rgba8();
        assert_eq!(decoded.as_raw(), img.as_raw());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn bps_vlq_overflow_and_ips32_oom_return_err_without_panic() {
        let mut pos = 0usize;
        let overflow_vlq = [0x00u8; 12];
        assert!(read_bps_vlq(&overflow_vlq, &mut pos).is_err());

        let mut target = vec![0u8; 16];
        let mut bad_ips = b"IPS32".to_vec();
        bad_ips.extend_from_slice(&0x3000_0000u32.to_be_bytes());
        bad_ips.extend_from_slice(&4u16.to_be_bytes());
        bad_ips.extend_from_slice(&[1, 2, 3, 4]);
        bad_ips.extend_from_slice(b"EEOF");
        assert!(apply_ips32_patch(&mut target, &bad_ips).is_err());
    }
}
