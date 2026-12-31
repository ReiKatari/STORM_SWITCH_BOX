//! Switch 2 helper utilities: emulator timer patcher, Switch 2 keys auto-detection, and image clipboard copy.
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{anyhow, Result};

const OLD_TIMER_HZ: u32 = 19_200_000;
const NEW_TIMER_HZ: u32 = 31_250_000;

const PRIORITY_SWITCH2_KEY_NAMES: &[&str] = &["prod_s2.keys", "switch2.keys", "ounce.keys"];
const TITLE_KEY_NAMES: &[&str] = &["title_s2.keys", "title.keys", "title.keys.txt"];

/// Patches an emulator executable by replacing little-endian 19.2 MHz timer constant
/// with 31.25 MHz for Switch 2 Direct Boot, creating `<exe>.bak` if missing.
pub fn patch_emulator_exe(exe_path: &Path) -> Result<String> {
    if !exe_path.is_file() {
        return Err(anyhow!("Emulator executable not found: {}", exe_path.display()));
    }
    let mut data = fs::read(exe_path)?;
    let is_pe = data.len() >= 2 && &data[0..2] == b"MZ";
    let is_elf = data.len() >= 4 && &data[0..4] == b"\x7FELF";
    if !is_pe && !is_elf {
        return Err(anyhow!(
            "Refusing to patch non-executable file (missing MZ/ELF header): {}",
            exe_path.display()
        ));
    }
    let bak_path = PathBuf::from(format!("{}.bak", exe_path.to_string_lossy()));
    if !bak_path.exists() {
        fs::copy(exe_path, &bak_path)?;
    }
    let old_bytes = OLD_TIMER_HZ.to_le_bytes();
    let new_bytes = NEW_TIMER_HZ.to_le_bytes();

    let mut replaced = 0usize;
    let mut i = 0usize;
    while i + 4 <= data.len() {
        if data[i..i + 4] == old_bytes {
            data[i..i + 4].copy_from_slice(&new_bytes);
            replaced += 1;
            i += 4;
        } else {
            i += 1;
        }
    }

    let fname = exe_path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| exe_path.display().to_string());
    let bak_name = bak_path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| bak_path.display().to_string());

    if replaced > 0 {
        crate::storage::atomic_write_bytes(exe_path, &data)?;
        Ok(format!(
            "Patched {fname} ({replaced} replacement(s): 19.2 MHz -> 31.25 MHz, backup: {bak_name})"
        ))
    } else {
        let already = data.windows(4).any(|w| w == new_bytes);
        if already {
            Ok(format!(
                "{fname} already contains 31.25 MHz timer constant (0 replacements, backup: {bak_name})"
            ))
        } else {
            Ok(format!(
                "No 19.2 MHz timer constant found in {fname} (0 replacements, backup: {bak_name})"
            ))
        }
    }
}

/// Restores an emulator executable from `<exe>.bak`. If a `.bak` path is passed, strips `.bak` first.
pub fn restore_emulator_exe(chosen_path: &Path) -> Result<String> {
    let is_bak = chosen_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("bak"))
        .unwrap_or(false);
    let exe_path = if is_bak {
        chosen_path.with_extension("")
    } else {
        chosen_path.to_path_buf()
    };
    let bak_path = PathBuf::from(format!("{}.bak", exe_path.to_string_lossy()));
    if !bak_path.is_file() {
        return Err(anyhow!("Backup file not found: {}", bak_path.display()));
    }
    let bak_data = fs::read(&bak_path)?;
    crate::storage::atomic_write_bytes(&exe_path, &bak_data)?;
    let fname = exe_path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| exe_path.display().to_string());
    let bak_name = bak_path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| bak_path.display().to_string());
    Ok(format!("Restored {fname} from {bak_name}"))
}

fn has_key_entries(content: &str) -> bool {
    content
        .lines()
        .any(|line| {
            let trimmed = line.trim();
            !trimmed.is_empty() && !trimmed.starts_with('#') && trimmed.contains('=')
        })
}

fn is_switch2_prod_keys_content(content: &str) -> bool {
    if !has_key_entries(content) {
        return false;
    }
    let low = content.to_ascii_lowercase();
    low.contains("mariko")
        || low.contains("switch2")
        || low.contains("master_key_1")
        || low.contains("ounce")
}

fn find_title_keys_in_dir(dir: &Path) -> Option<PathBuf> {
    for name in TITLE_KEY_NAMES {
        let p = dir.join(name);
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

fn candidate_switch2_key_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    let push_unique = |list: &mut Vec<PathBuf>, p: PathBuf| {
        if !list.iter().any(|x| x == &p) {
            list.push(p);
        }
    };

    if let Some(home) = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")) {
        push_unique(&mut dirs, PathBuf::from(home).join(".switch"));
    }
    if let Some(appdata) = std::env::var_os("APPDATA") {
        let base = PathBuf::from(appdata);
        push_unique(&mut dirs, base.join("eden").join("keys"));
        push_unique(&mut dirs, base.join("citron").join("keys"));
        push_unique(&mut dirs, base.join("yuzu").join("keys"));
        push_unique(&mut dirs, base.join("ryujinx").join("system"));
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        let base = PathBuf::from(local);
        push_unique(&mut dirs, base.join("StormSwitchBox").join("keys"));
        push_unique(&mut dirs, base.join("STORM SWITCH BOX").join("keys"));
        push_unique(&mut dirs, base.join("eden").join("keys"));
        push_unique(&mut dirs, base.join("citron").join("keys"));
        push_unique(&mut dirs, base.join("yuzu").join("keys"));
        push_unique(&mut dirs, base.join("ryujinx").join("system"));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            push_unique(&mut dirs, parent.join("keys"));
        }
    }
    dirs
}

/// Scans an explicit list of directories for Switch 2 prod keys and matching title keys.
pub fn detect_switch2_keys_in_dirs(dirs: &[PathBuf]) -> (Option<String>, Option<String>) {
    let mut found_prod: Option<PathBuf> = None;

    // Pass 1: dedicated Switch 2 key filenames across all candidate directories.
    for dir in dirs {
        if !dir.is_dir() {
            continue;
        }
        for name in PRIORITY_SWITCH2_KEY_NAMES {
            let p = dir.join(name);
            if p.is_file() {
                if let Ok(txt) = fs::read_to_string(&p) {
                    if has_key_entries(&txt) {
                        found_prod = Some(p);
                        break;
                    }
                }
            }
        }
        if found_prod.is_some() {
            break;
        }
    }

    // Pass 2: prod.keys containing Switch 2 / Mariko / master_key_1x entries.
    if found_prod.is_none() {
        for dir in dirs {
            if !dir.is_dir() {
                continue;
            }
            let p = dir.join("prod.keys");
            if p.is_file() {
                if let Ok(txt) = fs::read_to_string(&p) {
                    if is_switch2_prod_keys_content(&txt) {
                        found_prod = Some(p);
                        break;
                    }
                }
            }
        }
    }

    // Prefer title.keys in the same directory as the matched prod keys file.
    let mut found_title: Option<PathBuf> = found_prod
        .as_deref()
        .and_then(|p| p.parent())
        .and_then(find_title_keys_in_dir);

    if found_title.is_none() {
        for dir in dirs {
            if !dir.is_dir() {
                continue;
            }
            if let Some(tp) = find_title_keys_in_dir(dir) {
                found_title = Some(tp);
                break;
            }
        }
    }

    (
        found_prod.map(|p| p.to_string_lossy().to_string()),
        found_title.map(|p| p.to_string_lossy().to_string()),
    )
}

/// Auto-detects Switch 2 keys (`prod_s2.keys`, `switch2.keys`, or Switch 2 `prod.keys`)
/// and matching `title.keys` in standard user and emulator directories.
pub fn auto_detect_switch2_keys() -> (Option<String>, Option<String>) {
    let dirs = candidate_switch2_key_dirs();
    detect_switch2_keys_in_dirs(&dirs)
}

/// Encodes raw image bytes into a `CF_DIB` buffer (40-byte BITMAPINFOHEADER + bottom-up BGRA pixels).
pub fn build_cf_dib_from_image_bytes(bytes: &[u8]) -> Result<Vec<u8>> {
    let rgba = image::load_from_memory(bytes)?.to_rgba8();
    let (w, h) = rgba.dimensions();
    if w == 0 || h == 0 {
        return Err(anyhow!("Decoded image has zero dimensions"));
    }
    let pixel_bytes = (w as usize)
        .checked_mul(h as usize)
        .and_then(|px| px.checked_mul(4))
        .ok_or_else(|| anyhow!("Image dimensions overflow buffer size"))?;
    let bi_size_image = u32::try_from(pixel_bytes)
        .map_err(|_| anyhow!("Image exceeds 32-bit CF_DIB size limit"))?;

    let mut dib = Vec::with_capacity(40 + pixel_bytes);
    dib.extend_from_slice(&40u32.to_le_bytes());          // biSize
    dib.extend_from_slice(&(w as i32).to_le_bytes());     // biWidth
    dib.extend_from_slice(&(h as i32).to_le_bytes());     // biHeight (positive = bottom-up)
    dib.extend_from_slice(&1u16.to_le_bytes());           // biPlanes
    dib.extend_from_slice(&32u16.to_le_bytes());          // biBitCount
    dib.extend_from_slice(&0u32.to_le_bytes());           // biCompression (BI_RGB)
    dib.extend_from_slice(&bi_size_image.to_le_bytes());  // biSizeImage
    dib.extend_from_slice(&0i32.to_le_bytes());           // biXPelsPerMeter
    dib.extend_from_slice(&0i32.to_le_bytes());           // biYPelsPerMeter
    dib.extend_from_slice(&0u32.to_le_bytes());           // biClrUsed
    dib.extend_from_slice(&0u32.to_le_bytes());           // biClrImportant

    let raw = rgba.as_raw();
    let stride = (w as usize) * 4;
    for y in (0..h as usize).rev() {
        let row = &raw[y * stride..(y + 1) * stride];
        for px in row.chunks_exact(4) {
            dib.push(px[2]); // B
            dib.push(px[1]); // G
            dib.push(px[0]); // R
            dib.push(px[3]); // A
        }
    }
    Ok(dib)
}

/// Decodes image bytes and writes them to the system clipboard as `CF_DIB`.
#[cfg(target_os = "windows")]
pub fn copy_image_bytes_to_clipboard(bytes: &[u8]) -> Result<()> {
    use windows_sys::Win32::Foundation::GlobalFree;
    use windows_sys::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
    };
    use windows_sys::Win32::System::Memory::{
        GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE,
    };

    const CF_DIB: u32 = 8;
    let dib = build_cf_dib_from_image_bytes(bytes)?;

    unsafe {
        let hmem = GlobalAlloc(GMEM_MOVEABLE, dib.len());
        if hmem.is_null() {
            return Err(anyhow!("GlobalAlloc failed for clipboard DIB"));
        }
        let ptr = GlobalLock(hmem) as *mut u8;
        if ptr.is_null() {
            let _ = GlobalFree(hmem);
            return Err(anyhow!("GlobalLock failed for clipboard DIB"));
        }
        std::ptr::copy_nonoverlapping(dib.as_ptr(), ptr, dib.len());
        let _ = GlobalUnlock(hmem);

        let mut opened = false;
        for _ in 0..3 {
            if OpenClipboard(std::ptr::null_mut()) != 0 {
                opened = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        if !opened {
            let _ = GlobalFree(hmem);
            return Err(anyhow!("OpenClipboard failed"));
        }
        if EmptyClipboard() == 0 {
            let _ = CloseClipboard();
            let _ = GlobalFree(hmem);
            return Err(anyhow!("EmptyClipboard failed"));
        }
        if SetClipboardData(CF_DIB, hmem).is_null() {
            let _ = CloseClipboard();
            let _ = GlobalFree(hmem);
            return Err(anyhow!("SetClipboardData(CF_DIB) failed"));
        }
        let _ = CloseClipboard();
    }
    Ok(())
}

/// Decodes image bytes and writes them to the system clipboard (unsupported on non-Windows targets).
#[cfg(not(target_os = "windows"))]
pub fn copy_image_bytes_to_clipboard(_bytes: &[u8]) -> Result<()> {
    Err(anyhow!("Image clipboard copy is only supported on Windows"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn make_temp_dir(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("storm_sw2_test_{label}_{}", rand::random::<u32>()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn patch_and_restore_emulator_exe_roundtrip() {
        let dir = make_temp_dir("patch");
        let exe = dir.join("eden.exe");
        let bak = dir.join("eden.exe.bak");

        let mut original = vec![0x90u8; 32];
        original[0..2].copy_from_slice(b"MZ");
        original[4..8].copy_from_slice(&OLD_TIMER_HZ.to_le_bytes());
        original[20..24].copy_from_slice(&OLD_TIMER_HZ.to_le_bytes());
        fs::write(&exe, &original).unwrap();

        let non_bin = dir.join("notes.txt");
        fs::write(&non_bin, b"not an exe").unwrap();
        assert!(patch_emulator_exe(&non_bin).is_err());

        let msg = patch_emulator_exe(&exe).unwrap();
        assert!(msg.contains("2 replacement(s)"), "unexpected message: {msg}");
        assert!(bak.is_file());
        assert_eq!(fs::read(&bak).unwrap(), original);

        let patched = fs::read(&exe).unwrap();
        assert_eq!(&patched[4..8], &NEW_TIMER_HZ.to_le_bytes());
        assert_eq!(&patched[20..24], &NEW_TIMER_HZ.to_le_bytes());

        let msg2 = patch_emulator_exe(&exe).unwrap();
        assert!(msg2.contains("already contains 31.25 MHz"), "unexpected message: {msg2}");

        let rmsg = restore_emulator_exe(&bak).unwrap();
        assert!(rmsg.contains("Restored eden.exe"), "unexpected restore msg: {rmsg}");
        assert_eq!(fs::read(&exe).unwrap(), original);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn detect_switch2_keys_priority_and_content() {
        let dir_old = make_temp_dir("keys_old");
        let dir_s2 = make_temp_dir("keys_s2");
        fs::write(dir_old.join("prod.keys"), "master_key_00 = 0011\nmaster_key_0f = 2233\n").unwrap();
        let (p_none, t_none) = detect_switch2_keys_in_dirs(&[dir_old.clone()]);
        assert!(p_none.is_none());
        assert!(t_none.is_none());

        fs::write(dir_old.join("prod.keys"), "master_key_14 = AABB\n").unwrap();
        fs::write(dir_old.join("title.keys"), "0100000000000000 = CCDD\n").unwrap();
        let (p_match, t_match) = detect_switch2_keys_in_dirs(&[dir_old.clone()]);
        assert!(p_match.unwrap().ends_with("prod.keys"));
        assert!(t_match.unwrap().ends_with("title.keys"));

        fs::write(dir_s2.join("prod_s2.keys"), "mariko_key = EEFF\n").unwrap();
        fs::write(dir_s2.join("title.keys"), "0400000000000000 = 1122\n").unwrap();
        let (p_prio, t_prio) = detect_switch2_keys_in_dirs(&[dir_old.clone(), dir_s2.clone()]);
        assert!(p_prio.unwrap().ends_with("prod_s2.keys"));
        assert_eq!(Path::new(&t_prio.unwrap()), dir_s2.join("title.keys"));

        let _ = fs::remove_dir_all(&dir_old);
        let _ = fs::remove_dir_all(&dir_s2);
    }

    #[test]
    fn cf_dib_encodes_bottom_up_bgra_header() {
        let mut img = image::RgbaImage::new(2, 2);
        // Top row: red, green; bottom row: blue, white
        img.put_pixel(0, 0, image::Rgba([255, 0, 0, 255]));
        img.put_pixel(1, 0, image::Rgba([0, 255, 0, 255]));
        img.put_pixel(0, 1, image::Rgba([0, 0, 255, 128]));
        img.put_pixel(1, 1, image::Rgba([255, 255, 255, 255]));

        let mut png_bytes = Vec::new();
        image::DynamicImage::ImageRgba8(img)
            .write_to(&mut Cursor::new(&mut png_bytes), image::ImageFormat::Png)
            .unwrap();

        let dib = build_cf_dib_from_image_bytes(&png_bytes).unwrap();
        assert_eq!(dib.len(), 40 + 2 * 2 * 4);
        assert_eq!(u32::from_le_bytes(dib[0..4].try_into().unwrap()), 40);
        assert_eq!(i32::from_le_bytes(dib[4..8].try_into().unwrap()), 2);
        assert_eq!(i32::from_le_bytes(dib[8..12].try_into().unwrap()), 2);
        assert_eq!(u16::from_le_bytes(dib[14..16].try_into().unwrap()), 32);
        // First row in bottom-up DIB is original y=1: blue (BGRA) then white (BGRA)
        assert_eq!(&dib[40..44], &[255, 0, 0, 128]);
        assert_eq!(&dib[44..48], &[255, 255, 255, 255]);
        // Second row in bottom-up DIB is original y=0: red (BGRA) then green (BGRA)
        assert_eq!(&dib[48..52], &[0, 0, 255, 255]);
        assert_eq!(&dib[52..56], &[0, 255, 0, 255]);
    }
}
