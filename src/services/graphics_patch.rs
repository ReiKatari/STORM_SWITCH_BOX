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

fn is_badge_corner(tok: &str) -> bool {
    matches!(tok, "tl" | "tr" | "bl" | "br" | "bottom")
}

/// Parses comma-separated multi-badge tokens and optional corner token.
fn parse_badges_and_corner(badges_csv: &str, custom_text: &str, default_corner: &str) -> (String, Vec<String>) {
    let mut corner = {
        let dc = default_corner.trim().to_ascii_lowercase();
        if is_badge_corner(&dc) { dc } else { "br".to_string() }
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
            if is_badge_corner(&low) {
                if !corner_set {
                    corner = low;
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
}
