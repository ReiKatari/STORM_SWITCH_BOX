//! IPS / IPSwitch (.pchtxt) / NSO BuildID patcher, LZ4 helper, and mod asset optimizer (oxipng).
use std::path::Path;
use std::process::Command;

use anyhow::{anyhow, Result};

/// Extracts 32-byte NSO0 BuildID (hex) from offset 0x40..0x60.
pub fn extract_nso_build_id(nso: &[u8]) -> Option<String> {
    if nso.len() < 0x60 || &nso[0..4] != b"NSO0" {
        return None;
    }
    Some(crate::hac::hex_encode_upper(&nso[0x40..0x60]))
}

/// Applies an IPS patch (`PATCH` ... `EOF`) onto a binary buffer.
pub fn apply_ips_patch(target: &mut Vec<u8>, patch: &[u8]) -> Result<()> {
    if patch.len() < 8 || &patch[0..5] != b"PATCH" {
        return Err(anyhow!("Invalid IPS magic"));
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
            if off + rle_len > target.len() { target.resize(off + rle_len, 0); }
            target[off..off + rle_len].fill(val);
        } else {
            if pos + len > patch.len() { break; }
            if off + len > target.len() { target.resize(off + len, 0); }
            target[off..off + len].copy_from_slice(&patch[pos..pos + len]);
            pos += len;
        }
    }
    Ok(())
}

/// Applies an IPSwitch `.pchtxt` patch text onto a binary buffer (offset shift 0x100 default).
pub fn apply_pchtxt_patch(target: &mut [u8], pchtxt: &str) -> Result<usize> {
    let mut shift = 0usize;
    let mut enabled = false;
    let mut applied = 0usize;
    for raw in pchtxt.lines() {
        let line = raw.split("//").next().unwrap_or("").trim();
        if line.is_empty() { continue; }
        if line.starts_with("@enabled") { enabled = true; continue; }
        if line.starts_with("@disabled") { enabled = false; continue; }
        if let Some(rest) = line.strip_prefix("@flag offset_shift ") {
            let v = rest.trim().trim_start_matches("0x");
            shift = usize::from_str_radix(v, 16).unwrap_or(0);
            continue;
        }
        if !enabled || line.starts_with('@') { continue; }
        let mut parts = line.split_whitespace();
        let (Some(off_hex), Some(bytes_hex)) = (parts.next(), parts.next()) else { continue; };
        let Ok(off) = usize::from_str_radix(off_hex.trim_start_matches("0x"), 16) else { continue; };
        let Some(data) = crate::hac::hex_decode(bytes_hex) else { continue; };
        let abs = off.saturating_sub(shift);
        if abs + data.len() <= target.len() {
            target[abs..abs + data.len()].copy_from_slice(&data);
            applied += 1;
        }
    }
    Ok(applied)
}

pub fn decompress_lz4_block(input: &[u8], expected_size: usize) -> Result<Vec<u8>> {
    lz4_flex::decompress(input, expected_size).map_err(|e| anyhow!("LZ4 decompress error: {e}"))
}

fn read_bps_vlq(data: &[u8], pos: &mut usize) -> Result<u64> {
    let mut result = 0u64;
    let mut shift = 0u64;
    loop {
        if *pos >= data.len() {
            return Err(anyhow!("Unexpected EOF in BPS varint"));
        }
        let b = data[*pos];
        *pos += 1;
        result = result.wrapping_add(((b & 0x7F) as u64) << shift);
        if (b & 0x80) != 0 {
            return Ok(result);
        }
        shift += 7;
        result = result.wrapping_add(1u64 << shift);
        if shift > 63 {
            return Err(anyhow!("BPS varint overflow"));
        }
    }
}

/// Applies a BPS (`BPS1`) patch onto `source`, returning the patched byte buffer.
pub fn apply_bps_patch(source: &[u8], patch: &[u8]) -> Result<Vec<u8>> {
    if patch.len() < 16 || &patch[0..4] != b"BPS1" {
        return Err(anyhow!("Invalid BPS1 magic"));
    }
    let body_end = patch.len() - 12; // 3 trailing CRC32s (source, target, patch)
    let mut pos = 4usize;
    let _src_size = read_bps_vlq(patch, &mut pos)? as usize;
    let dst_size = read_bps_vlq(patch, &mut pos)? as usize;
    let meta_size = read_bps_vlq(patch, &mut pos)? as usize;
    pos = pos.checked_add(meta_size).ok_or_else(|| anyhow!("BPS metadata overflow"))?;
    if pos > body_end {
        return Err(anyhow!("BPS metadata exceeds patch bounds"));
    }

    let mut target = Vec::with_capacity(dst_size);
    let mut src_rel = 0isize;
    let mut dst_rel = 0isize;

    while pos < body_end {
        let data = read_bps_vlq(patch, &mut pos)?;
        let cmd = data & 3;
        let len = ((data >> 2) + 1) as usize;
        match cmd {
            0 => {
                // SourceRead
                let start = target.len();
                for i in 0..len {
                    let b = source.get(start + i).copied().unwrap_or(0);
                    target.push(b);
                }
            }
            1 => {
                // TargetRead
                if pos + len > body_end {
                    return Err(anyhow!("BPS TargetRead out of bounds"));
                }
                target.extend_from_slice(&patch[pos..pos + len]);
                pos += len;
            }
            2 => {
                // SourceCopy
                let raw = read_bps_vlq(patch, &mut pos)?;
                let delta = (raw >> 1) as isize;
                if (raw & 1) != 0 { src_rel -= delta; } else { src_rel += delta; }
                for _ in 0..len {
                    if src_rel < 0 || src_rel as usize >= source.len() {
                        target.push(0);
                    } else {
                        target.push(source[src_rel as usize]);
                    }
                    src_rel += 1;
                }
            }
            3 => {
                // TargetCopy
                let raw = read_bps_vlq(patch, &mut pos)?;
                let delta = (raw >> 1) as isize;
                if (raw & 1) != 0 { dst_rel -= delta; } else { dst_rel += delta; }
                for _ in 0..len {
                    if dst_rel < 0 || dst_rel as usize >= target.len() {
                        target.push(0);
                    } else {
                        let b = target[dst_rel as usize];
                        target.push(b);
                    }
                    dst_rel += 1;
                }
            }
            _ => unreachable!(),
        }
    }
    if target.len() != dst_size {
        target.resize(dst_size, 0);
    }
    Ok(target)
}

/// Strips junk files (`.bak`, `.tmp`, `Thumbs.db`, `.DS_Store`) and optimizes PNGs via `tools/oxipng.exe`.
pub fn optimize_mod_directory(dir: &Path, run_oxipng: bool) -> (usize, usize) {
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
    let mut optimized = 0usize;
    if run_oxipng && !pngs.is_empty() {
        let exe = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join("tools/oxipng.exe")));
        let oxipng = exe.filter(|p| p.is_file()).unwrap_or_else(|| std::path::PathBuf::from("tools/oxipng.exe"));
        if oxipng.is_file() {
            for batch in pngs.chunks(30) {
                let mut cmd = Command::new(&oxipng);
                cmd.args(["-o", "4", "--strip", "safe", "--quiet"]);
                for p in batch { cmd.arg(p); }
                #[cfg(target_os = "windows")]
                {
                    use std::os::windows::process::CommandExt;
                    cmd.creation_flags(0x0800_0000 | 0x0000_4000); // CREATE_NO_WINDOW | BELOW_NORMAL_PRIORITY_CLASS
                }
                if cmd.status().map(|s| s.success()).unwrap_or(false) {
                    optimized += batch.len();
                }
            }
        } else {
            // Native Rust lossless PNG re-encode fallback (Android / missing oxipng.exe)
            for p in &pngs {
                if let Ok(raw_len) = std::fs::metadata(p).map(|m| m.len()) {
                    if let Ok(img) = image::open(p) {
                        let mut buf = Vec::new();
                        if img.write_to(&mut std::io::Cursor::new(&mut buf), image::ImageFormat::Png).is_ok()
                            && !buf.is_empty()
                            && (buf.len() as u64) < raw_len
                        {
                            let _ = std::fs::write(p, &buf);
                            optimized += 1;
                        }
                    }
                }
            }
        }
    }
    (removed, optimized)
}

/// Scans patch directories (`tools/patches/{TitleId}/` and custom roots) for `.ips`/`.bps`/`.pchtxt`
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
    let mut roots = vec![std::path::PathBuf::from("tools").join("patches").join(&tid_hex)];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            roots.push(d.join("tools").join("patches").join(&tid_hex));
        }
    }
    for er in extra_roots {
        roots.push(er.join(&tid_hex));
    }
    let mut applied = 0usize;
    for dir in roots {
        if !dir.is_dir() { continue; }
        for e in walkdir::WalkDir::new(&dir).into_iter().filter_map(|x| x.ok()) {
            if !e.file_type().is_file() { continue; }
            let name = e.file_name().to_string_lossy().to_ascii_lowercase();
            let matches_bid = bid_short.is_empty() || name.contains(&bid_short[..bid_short.len().min(16)]) || !name.chars().take(8).all(|c| c.is_ascii_hexdigit());
            if !matches_bid { continue; }
            if name.ends_with(".ips") {
                if let Ok(p) = std::fs::read(e.path()) {
                    if apply_ips_patch(main_nso, &p).is_ok() { applied += 1; }
                }
            } else if name.ends_with(".bps") {
                if let Ok(p) = std::fs::read(e.path()) {
                    if let Ok(out) = apply_bps_patch(main_nso, &p) { *main_nso = out; applied += 1; }
                }
            } else if name.ends_with(".pchtxt") {
                if let Ok(t) = std::fs::read_to_string(e.path()) {
                    if apply_pchtxt_patch(main_nso, &t).is_ok() { applied += 1; }
                }
            }
        }
    }
    applied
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
        // Build minimal BPS1: src=8, dst=8, meta=0, SourceRead(4), TargetRead("WXYZ"), 12B CRC pad
        let mut patch = b"BPS1".to_vec();
        patch.push(0x88); // src_size = 8
        patch.push(0x88); // dst_size = 8
        patch.push(0x80); // meta_size = 0
        patch.push(0x80 | ((3 << 2) | 0)); // SourceRead len=4 ("ABCD")
        patch.push(0x80 | ((3 << 2) | 1)); // TargetRead len=4 ("WXYZ")
        patch.extend_from_slice(b"WXYZ");
        patch.extend_from_slice(&[0u8; 12]);
        let out = apply_bps_patch(&src, &patch).unwrap();
        assert_eq!(&out, b"ABCDWXYZ");
    }
}
