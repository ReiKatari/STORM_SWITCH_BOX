//! Pure-native archive extraction service (`.zip`, `.7z`, `.rar`) with strict path-traversal
//! and symlink protection, requiring zero external `7z.exe` / `7z.dll` runtime tools.
use std::fs::{self, File};
use std::io::{self, BufWriter, Read};
use std::path::{Component, Path, PathBuf};

use anyhow::{anyhow, Context, Result};

/// Sanitizes an archive entry relative path against ZipSlip / traversal attacks:
/// rejects NUL bytes, leading `/` or `\`, Windows drive prefixes (`C:`), NTFS ADS (`:`),
/// UNC paths (`\\server\share`), and any `..` parent traversal segment.
pub fn sanitize_archive_rel_path(raw: &str) -> Option<PathBuf> {
    if raw.is_empty() || raw.contains('\0') {
        return None;
    }
    if raw.starts_with('/') || raw.starts_with('\\') {
        return None;
    }
    let normalized = raw.replace('\\', "/");
    let mut out = PathBuf::new();
    for seg in normalized.split('/') {
        if seg.is_empty() || seg == "." {
            continue;
        }
        if seg == ".." || seg.contains(':') {
            return None;
        }
        out.push(seg);
    }
    if out.as_os_str().is_empty() {
        return None;
    }
    for comp in out.components() {
        match comp {
            Component::Normal(_) => {}
            _ => return None,
        }
    }
    Some(out)
}

fn is_rar_symlink_attr(attr: u32) -> bool {
    let unix_type = attr & 0xF000;
    if unix_type == 0xA000 {
        return true; // POSIX S_IFLNK
    }
    if unix_type == 0 && (attr & 0x0400) != 0 {
        return true; // Windows FILE_ATTRIBUTE_REPARSE_POINT
    }
    false
}

fn is_7z_symlink_entry(entry: &sevenz_rust2::ArchiveEntry) -> bool {
    if !entry.has_windows_attributes {
        return false;
    }
    let attr = entry.windows_attributes;
    let unix_type = (attr >> 16) & 0xF000;
    unix_type == 0xA000 || (attr & 0x0400) != 0
}

const MAX_EXTRACT_BYTES: u64 = 64 * 1024 * 1024 * 1024;

fn detect_archive_kind(archive_path: &Path) -> Result<&'static str> {
    let mut f = File::open(archive_path)
        .with_context(|| format!("Failed to open archive {}", archive_path.display()))?;
    let mut magic = [0u8; 8];
    let n = f.read(&mut magic)?;
    let slice = &magic[..n];
    if slice.len() >= 4 && (&slice[..4] == b"PK\x03\x04" || &slice[..4] == b"PK\x05\x06") {
        return Ok("zip");
    }
    if slice.len() >= 6 && &slice[..6] == b"7z\xBC\xAF\x27\x1C" {
        return Ok("7z");
    }
    if slice.len() >= 7 && &slice[..7] == b"Rar!\x1A\x07\x00"
        || slice.len() >= 8 && &slice[..8] == b"Rar!\x1A\x07\x01\x00"
    {
        return Ok("rar");
    }
    let ext = archive_path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "zip" => Ok("zip"),
        "7z" => Ok("7z"),
        "rar" => Ok("rar"),
        _ => Err(anyhow!(
            "Unsupported archive format (expected .zip, .7z, or .rar): {}",
            archive_path.display()
        )),
    }
}

fn extract_zip_native(archive_path: &Path, out_dir: &Path) -> Result<usize> {
    let file = File::open(archive_path)
        .with_context(|| format!("Failed to open ZIP archive {}", archive_path.display()))?;
    let mut archive = zip::ZipArchive::new(file)
        .with_context(|| format!("Failed to read ZIP archive {}", archive_path.display()))?;
    let mut count = 0usize;
    let mut total_bytes = 0u64;

    for i in 0..archive.len() {
        let entry = archive.by_index(i)?;
        if entry.is_symlink() {
            continue;
        }
        if let Some(mode) = entry.unix_mode() {
            if (mode & 0o170000) == 0o120000 {
                continue;
            }
        }
        let raw_name = entry.name().to_string();
        let Some(rel) = sanitize_archive_rel_path(&raw_name) else {
            continue;
        };
        let dst = out_dir.join(&rel);
        if entry.is_dir() {
            fs::create_dir_all(&dst)?;
            continue;
        }
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent)?;
        }
        let out_file = File::create(&dst)
            .with_context(|| format!("Failed to create extracted file {}", dst.display()))?;
        let rem = MAX_EXTRACT_BYTES.saturating_sub(total_bytes);
        let mut writer = BufWriter::new(out_file);
        let copied = io::copy(&mut entry.take(rem.saturating_add(1)), &mut writer)?;
        if copied > rem {
            let _ = fs::remove_file(&dst);
            return Err(anyhow!("ZIP archive exceeded {MAX_EXTRACT_BYTES} byte extraction safety cap"));
        }
        total_bytes = total_bytes.saturating_add(copied);
        count += 1;
    }
    Ok(count)
}

fn extract_7z_native(archive_path: &Path, out_dir: &Path) -> Result<usize> {
    let mut count = 0usize;
    let mut total_bytes = 0u64;
    let out_root = out_dir.to_path_buf();
    sevenz_rust2::decompress_file_with_extract_fn(archive_path, &out_root, |entry, reader, _| {
        if entry.is_anti_item || is_7z_symlink_entry(entry) {
            return Ok(true);
        }
        let Some(rel) = sanitize_archive_rel_path(entry.name()) else {
            return Err(sevenz_rust2::Error::Other(format!("Unsafe 7z entry path rejected: {}", entry.name()).into()));
        };
        let dst = out_root.join(rel);
        if entry.is_directory() {
            fs::create_dir_all(&dst)?;
            return Ok(true);
        }
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent)?;
        }
        let out_file = File::create(&dst)?;
        if entry.size() > 0 {
            let rem = MAX_EXTRACT_BYTES.saturating_sub(total_bytes);
            let mut writer = BufWriter::new(out_file);
            let copied = io::copy(&mut reader.take(rem.saturating_add(1)), &mut writer)?;
            if copied > rem {
                let _ = fs::remove_file(&dst);
                return Err(sevenz_rust2::Error::Other("7z archive exceeded extraction safety cap".into()));
            }
            total_bytes = total_bytes.saturating_add(copied);
        }
        count += 1;
        Ok(true)
    })
    .map_err(|e| anyhow!("Failed to extract 7z archive {}: {e}", archive_path.display()))?;
    Ok(count)
}

fn extract_rar_native(archive_path: &Path, out_dir: &Path) -> Result<usize> {
    let mut archive = unrar::Archive::new(archive_path)
        .open_for_processing()
        .map_err(|e| anyhow!("Failed to open RAR archive {}: {e}", archive_path.display()))?;
    let mut count = 0usize;
    let mut total_bytes = 0u64;

    while let Some(header) = archive
        .read_header()
        .map_err(|e| anyhow!("Failed to read RAR header in {}: {e}", archive_path.display()))?
    {
        let entry = header.entry();
        let raw_name = entry.filename.to_string_lossy().to_string();
        let is_dir = entry.is_directory();
        let is_symlink = is_rar_symlink_attr(entry.file_attr);

        if is_symlink {
            archive = header
                .skip()
                .map_err(|e| anyhow!("Failed to skip RAR symlink entry: {e}"))?;
            continue;
        }
        let Some(rel) = sanitize_archive_rel_path(&raw_name) else {
            archive = header
                .skip()
                .map_err(|e| anyhow!("Failed to skip unsafe RAR entry: {e}"))?;
            continue;
        };
        let dst = out_dir.join(&rel);
        if is_dir {
            fs::create_dir_all(&dst)?;
            archive = header
                .skip()
                .map_err(|e| anyhow!("Failed to advance RAR directory entry: {e}"))?;
            continue;
        }
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent)?;
        }
        let declared_sz = entry.unpacked_size;
        if total_bytes.saturating_add(declared_sz) > MAX_EXTRACT_BYTES {
            return Err(anyhow!("RAR archive exceeded extraction safety cap ({MAX_EXTRACT_BYTES} bytes)"));
        }
        archive = header
            .extract_to(&dst)
            .map_err(|e| anyhow!("Failed to extract RAR entry {} -> {}: {e}", raw_name, dst.display()))?;
        if let Ok(meta) = fs::symlink_metadata(&dst) {
            if meta.file_type().is_file() {
                total_bytes = total_bytes.saturating_add(meta.len());
                if total_bytes > MAX_EXTRACT_BYTES {
                    let _ = fs::remove_file(&dst);
                    return Err(anyhow!("RAR archive exceeded actual extraction safety cap ({MAX_EXTRACT_BYTES} bytes)"));
                }
            }
        }
        // Defense-in-depth: remove if backend still materialized a symlink
        if fs::symlink_metadata(&dst)
            .map(|m| m.file_type().is_symlink())
            .unwrap_or(false)
        {
            let _ = fs::remove_file(&dst);
            continue;
        }
        count += 1;
    }
    Ok(count)
}

/// Extracts `.zip`, `.7z`, or `.rar` archives natively in-process into `out_dir`,
/// rejecting path traversal (`..`, absolute paths, drive letters, UNC paths) and symlinks.
/// Returns the number of regular files safely extracted.
pub fn extract_archive_native(archive_path: &Path, out_dir: &Path) -> Result<usize> {
    if !archive_path.is_file() {
        return Err(anyhow!("Archive file does not exist: {}", archive_path.display()));
    }
    fs::create_dir_all(out_dir)?;
    match detect_archive_kind(archive_path)? {
        "zip" => extract_zip_native(archive_path, out_dir),
        "7z" => extract_7z_native(archive_path, out_dir),
        "rar" => extract_rar_native(archive_path, out_dir),
        other => Err(anyhow!("Unsupported archive format: {other}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn sanitize_archive_rel_path_rejects_traversal_and_accepts_safe_paths() {
        // Malicious / unsafe inputs must be rejected
        let bad = [
            "",
            ".",
            "./",
            "..",
            "../evil.txt",
            "..\\evil.txt",
            "a/../../evil.txt",
            "a\\..\\..\\evil.txt",
            "sub/dir/../../../escape.bin",
            "/etc/passwd",
            "\\Windows\\System32\\cmd.exe",
            "\\\\server\\share\\payload.exe",
            "//server/share/payload.exe",
            "C:\\Users\\evil.txt",
            "C:/Users/evil.txt",
            "c:relative_drive.txt",
            "dir/file.txt:ads",
            "safe\0evil.txt",
            "dir/sub\0/file.bin",
        ];
        for case in bad {
            assert!(
                sanitize_archive_rel_path(case).is_none(),
                "Expected path to be rejected: {case:?}"
            );
        }

        // Valid relative paths must be accepted and normalized
        assert_eq!(
            sanitize_archive_rel_path("romfs/data/text.bin"),
            Some(PathBuf::from("romfs").join("data").join("text.bin"))
        );
        assert_eq!(
            sanitize_archive_rel_path("atmosphere\\contents\\0100000000010000\\exefs\\main"),
            Some(
                PathBuf::from("atmosphere")
                    .join("contents")
                    .join("0100000000010000")
                    .join("exefs")
                    .join("main")
            )
        );
        assert_eq!(
            sanitize_archive_rel_path("./safe//nested/file.txt"),
            Some(PathBuf::from("safe").join("nested").join("file.txt"))
        );
    }

    #[test]
    fn zip_roundtrip_extracts_valid_files_and_blocks_traversal() {
        let dir = std::env::temp_dir().join(format!("ssb_arch_zip_{}", rand::random::<u32>()));
        let out_dir = dir.join("out");
        fs::create_dir_all(&dir).unwrap();

        let zip_path = dir.join("mod.zip");
        {
            let f = File::create(&zip_path).unwrap();
            let mut zw = zip::ZipWriter::new(f);
            let opts = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated);
            zw.start_file("romfs/hello.txt", opts).unwrap();
            zw.write_all(b"STORM ARCHIVE OK").unwrap();
            zw.start_file("exefs/code.ips", opts).unwrap();
            zw.write_all(b"PATCHEOF").unwrap();
            zw.start_file("../evil.txt", opts).unwrap();
            zw.write_all(b"SHOULD NOT ESCAPE").unwrap();
            zw.start_file("a/../../evil2.txt", opts).unwrap();
            zw.write_all(b"SHOULD NOT ESCAPE 2").unwrap();
            zw.start_file("C:\\evil_drive.txt", opts).unwrap();
            zw.write_all(b"SHOULD NOT ESCAPE 3").unwrap();
            zw.finish().unwrap();
        }

        let extracted = extract_archive_native(&zip_path, &out_dir).unwrap();
        assert_eq!(extracted, 2);
        assert_eq!(fs::read(out_dir.join("romfs/hello.txt")).unwrap(), b"STORM ARCHIVE OK");
        assert_eq!(fs::read(out_dir.join("exefs/code.ips")).unwrap(), b"PATCHEOF");
        assert!(!dir.join("evil.txt").exists());
        assert!(!dir.join("evil2.txt").exists());
        assert!(!out_dir.join("evil_drive.txt").exists());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn sevenz_roundtrip_extracts_valid_files() {
        let dir = std::env::temp_dir().join(format!("ssb_arch_7z_{}", rand::random::<u32>()));
        let src_dir = dir.join("src");
        let out_dir = dir.join("out");
        fs::create_dir_all(src_dir.join("romfs")).unwrap();
        fs::write(src_dir.join("romfs/lang.bin"), b"NATIVE 7Z PAYLOAD").unwrap();

        let sz_path = dir.join("pack.7z");
        sevenz_rust2::compress_to_path(&src_dir, &sz_path).unwrap();

        let extracted = extract_archive_native(&sz_path, &out_dir).unwrap();
        assert_eq!(extracted, 1);
        assert_eq!(fs::read(out_dir.join("romfs/lang.bin")).unwrap(), b"NATIVE 7Z PAYLOAD");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn detect_archive_kind_prefers_magic_over_wrong_extension() {
        let dir = std::env::temp_dir().join(format!("storm_arch_magic_{}", rand::random::<u32>()));
        fs::create_dir_all(&dir).unwrap();
        let fake_rar = dir.join("actually_zip.rar");
        fs::write(&fake_rar, b"PK\x03\x04\x00\x00\x00\x00").unwrap();
        assert_eq!(detect_archive_kind(&fake_rar).unwrap(), "zip");
        let _ = fs::remove_dir_all(&dir);
    }
}
