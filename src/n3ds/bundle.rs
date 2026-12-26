//! 3DS 512-byte TAR bundle format (`.bcci`, `.bcxi`, `.bcia`) matching Azahar / STORM 3DS spec.
use std::collections::{BTreeMap, HashSet};
use std::fs::{self, File};
use std::path::{Component, Path, PathBuf};

use anyhow::{anyhow, Result};

use crate::n3ds::crypto::ThreeDsKeySet;
use crate::n3ds::formats::inspect_3ds_file;
use crate::n3ds::packer::convert_3ds_format;
use crate::n3ds::z3ds::{
    build_title_info_bytes, decode_z3ds_metadata, encode_z3ds_metadata, is_z3ds_extension,
    read_z3ds_header,
};

pub fn is_3ds_bundle_extension(ext: &str) -> bool {
    matches!(
        ext.trim_start_matches('.').to_ascii_lowercase().as_str(),
        "bcci" | "bcxi" | "bcia"
    )
}

fn sanitize_tar_title(raw: &str) -> String {
    raw.chars()
        .map(|c| {
            if c < '\x20' || c == '\x7F' || "/\\:*?\"<>|".contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect::<String>()
        .trim()
        .to_string()
}

fn truncate_utf8_safe(s: &str, max_bytes: usize) -> String {
    if s.len() <= max_bytes {
        return s.to_string();
    }
    let mut end = 0usize;
    for (idx, ch) in s.char_indices() {
        let next = idx + ch.len_utf8();
        if next > max_bytes {
            break;
        }
        end = next;
    }
    s[..end].trim().to_string()
}

fn format_bundle_entry_name(path: &Path, used: &mut HashSet<String>) -> String {
    let ext_raw = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("zcci")
        .to_ascii_lowercase();
    let ext = match ext_raw.as_str() {
        "3ds" => ".cci".to_string(),
        "app" => ".cxi".to_string(),
        other => format!(".{other}"),
    };
    let mut tid = 0u64;
    let mut short_title = String::new();
    if let Ok(zh) = read_z3ds_header(path) {
        if let Some(ti) = zh.metadata.get("titleinfo") {
            if ti.len() >= 8 {
                tid = crate::hac::read_u64_le(ti, 0);
            }
        }
    }
    if let Ok(info) = inspect_3ds_file(path) {
        if tid == 0 {
            tid = info.title_id;
        }
        if !info.title_en.trim().is_empty() {
            short_title = info.title_en;
        }
    }
    if short_title.is_empty() {
        short_title = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("title")
            .to_string();
    }
    let mut base = format!("{tid:016X}");
    let safe = sanitize_tar_title(&short_title);
    // Standard microtar entry name max is 99 UTF-8 bytes (+ NUL)
    let fixed = base.len() + 3 + ext.len() + 5;
    if !safe.is_empty() && 99 > fixed {
        let clipped = truncate_utf8_safe(&safe, 99 - fixed);
        if !clipped.is_empty() {
            base.push_str(" - ");
            base.push_str(&clipped);
        }
    }
    let mut candidate = format!("{base}{ext}");
    let mut i = 1usize;
    while !used.insert(candidate.clone()) {
        candidate = format!("{base} ({i}){ext}");
        i += 1;
    }
    candidate
}

fn build_bundle_metadata(main_file_name: &str, main_path: Option<&Path>) -> BTreeMap<String, Vec<u8>> {
    let mut meta = BTreeMap::new();
    // Match STORM 3DS / Azahar loader.cpp: copy Z3DS metadata ("titleinfo", "maxframesize") omitting "smdh"
    let mut got_titleinfo = false;
    if let Some(mp) = main_path {
        if let Ok(zh) = read_z3ds_header(mp) {
            for (k, v) in zh.metadata {
                if k == "smdh" {
                    continue;
                }
                if k == "titleinfo" {
                    got_titleinfo = true;
                }
                meta.insert(k, v);
            }
        }
        if !got_titleinfo {
            let tid = inspect_3ds_file(mp).map(|i| i.title_id).unwrap_or(0);
            let ver = inspect_3ds_file(mp).map(|i| i.version).unwrap_or(0);
            let sz = fs::metadata(mp).map(|m| m.len()).unwrap_or(0);
            meta.insert("titleinfo".into(), build_title_info_bytes(tid, sz, ver, 0));
        }
        meta.entry("maxframesize".into())
            .or_insert_with(|| crate::n3ds::z3ds::DEFAULT_FRAME_SIZE.to_string().into_bytes());
    }
    meta.insert(
        "bundler".into(),
        format!("STORM SWITCH BOX {}", env!("CARGO_PKG_VERSION")).into_bytes(),
    );
    meta.insert("mainfile".into(), main_file_name.as_bytes().to_vec());
    meta.insert(
        "date".into(),
        chrono::Utc::now()
            .format("%Y-%m-%dT%H:%M:%SZ")
            .to_string()
            .into_bytes(),
    );
    meta
}

pub fn create_3ds_bundle(
    output_path: &Path,
    main_file_name: &str,
    entries: &[(String, &Path)],
) -> Result<()> {
    if let Some(p) = output_path.parent() {
        fs::create_dir_all(p)?;
    }
    let tmp_out = output_path.with_extension(format!("tmp_{}", rand::random::<u32>()));
    let main_path = entries
        .iter()
        .find(|(n, _)| n == main_file_name)
        .or_else(|| entries.first())
        .map(|(_, p)| *p);
    let meta = build_bundle_metadata(main_file_name, main_path);
    let meta_bytes = encode_z3ds_metadata(&meta);

    let res = (|| -> Result<()> {
        let file = File::create(&tmp_out)?;
        let mut builder = tar::Builder::new(file);

        let mut m_hdr = tar::Header::new_gnu();
        m_hdr.set_size(meta_bytes.len() as u64);
        m_hdr.set_mode(0o644);
        m_hdr.set_cksum();
        builder.append_data(&mut m_hdr, "metadata", meta_bytes.as_slice())?;

        for (name, path) in entries {
            builder.append_path_with_name(path, name)?;
        }
        builder.finish()?;
        Ok(())
    })();

    if let Err(e) = res {
        let _ = fs::remove_file(&tmp_out);
        return Err(e);
    }
    if output_path.exists() {
        let _ = fs::remove_file(output_path);
    }
    fs::rename(&tmp_out, output_path)?;
    Ok(())
}

/// Smart Azahar/STORM 3DS bundle builder for `.bcci`, `.bcxi`, `.bcia`:
/// sub-converts main & dependency entries into `.zcci`/`.zcxi`/`.zcia` with embedded
/// `titleinfo` and `maxframesize` metadata, then packs a compliant 512-byte TAR bundle.
pub fn create_3ds_bundle_smart(
    output_path: &Path,
    main_file: &Path,
    dep_files: &[&Path],
    target_bundle_ext: &str,
    compression_level: i32,
    keys: &ThreeDsKeySet,
) -> Result<usize> {
    if !main_file.is_file() {
        return Err(anyhow!("Main 3DS bundle file not found: {}", main_file.display()));
    }
    let b_ext = target_bundle_ext.trim().trim_start_matches('.').to_ascii_lowercase();
    let main_sub_tgt = match b_ext.as_str() {
        "bcxi" => "zcxi",
        "bcia" => "zcia",
        _ => "zcci",
    };

    struct TempDirGuard(PathBuf);
    impl Drop for TempDirGuard {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    let tmp_dir = TempDirGuard(
        std::env::temp_dir().join(format!("STORM_3DS_BUNDLE_{}", rand::random::<u32>())),
    );
    fs::create_dir_all(&tmp_dir.0)?;

    let prepare_sub = |src: &Path, desired_tgt: &str, idx: usize| -> Result<PathBuf> {
        let cur_ext = src
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if (cur_ext == desired_tgt || cur_ext == "z3dsx") && read_z3ds_header(src).is_ok() {
            return Ok(src.to_path_buf());
        }
        // For dependencies in bcci/bcxi, keep already-valid Z3DS zcia/zcci/zcxi/z3dsx as-is unless bcia requires zcia
        if idx > 0 && is_z3ds_extension(&cur_ext) && (b_ext != "bcia" || cur_ext == "zcia") && read_z3ds_header(src).is_ok() {
            return Ok(src.to_path_buf());
        }
        let stem = src
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("entry");
        let dst = tmp_dir.0.join(format!("{idx:02}_{stem}.{desired_tgt}"));
        let _ = convert_3ds_format(src, &dst, desired_tgt, compression_level, keys)?;
        Ok(dst)
    };

    let mut staged_paths: Vec<PathBuf> = Vec::with_capacity(1 + dep_files.len());
    staged_paths.push(prepare_sub(main_file, main_sub_tgt, 0)?);
    for (i, dep) in dep_files.iter().enumerate() {
        if !dep.is_file() {
            continue;
        }
        let dep_ext = dep
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let dep_tgt = if b_ext == "bcia" || matches!(dep_ext.as_str(), "cia" | "zcia") {
            "zcia"
        } else {
            "zcia"
        };
        match prepare_sub(dep, dep_tgt, i + 1) {
            Ok(p) => staged_paths.push(p),
            Err(_) => {
                // Fallback to compressing directly into zcci/zcxi if dependency isn't convertible to zcia
                if let Ok(p2) = prepare_sub(dep, main_sub_tgt, i + 1) {
                    staged_paths.push(p2);
                }
            }
        }
    }

    let mut used = HashSet::new();
    let named: Vec<(String, PathBuf)> = staged_paths
        .into_iter()
        .map(|p| {
            let entry_name = format_bundle_entry_name(&p, &mut used);
            (entry_name, p)
        })
        .collect();
    let main_entry_name = named[0].0.clone();
    let refs: Vec<(String, &Path)> = named.iter().map(|(n, p)| (n.clone(), p.as_path())).collect();
    create_3ds_bundle(output_path, &main_entry_name, &refs)?;
    Ok(refs.len())
}

fn validate_bundle_rel_path(raw: &str) -> Result<PathBuf> {
    if raw.is_empty() || raw.contains('\0') {
        return Err(anyhow!("Empty or NUL 3DS bundle entry path"));
    }
    if raw.starts_with('/') || raw.starts_with('\\') {
        return Err(anyhow!("Absolute 3DS bundle entry path rejected: {raw}"));
    }
    if raw.as_bytes().get(1) == Some(&b':') {
        return Err(anyhow!("Drive-prefixed 3DS bundle entry path rejected: {raw}"));
    }
    let p = Path::new(raw);
    if p.is_absolute() {
        return Err(anyhow!("Absolute 3DS bundle entry path rejected: {raw}"));
    }
    for comp in p.components() {
        match comp {
            Component::Normal(_) => {}
            Component::Prefix(_)
            | Component::RootDir
            | Component::ParentDir
            | Component::CurDir => {
                return Err(anyhow!("Unsafe 3DS bundle entry path component rejected: {raw}"));
            }
        }
    }
    let mut clean = PathBuf::new();
    for seg in raw.split(['/', '\\']) {
        if seg.is_empty() || seg == "." || seg == ".." || seg.contains(':') {
            return Err(anyhow!("Unsafe 3DS bundle entry path segment rejected: {raw}"));
        }
        clean.push(seg);
    }
    if clean.as_os_str().is_empty() {
        return Err(anyhow!("Empty 3DS bundle entry path after sanitization: {raw}"));
    }
    Ok(clean)
}

pub fn extract_3ds_bundle(bundle_path: &Path, dest_dir: &Path) -> Result<(BTreeMap<String, Vec<u8>>, Vec<String>)> {
    fs::create_dir_all(dest_dir)?;
    let file = File::open(bundle_path)?;
    let mut archive = tar::Archive::new(file);
    let mut meta = BTreeMap::new();
    let mut extracted = Vec::new();
    for entry in archive.entries()? {
        let mut entry = entry?;
        if entry.header().entry_type().is_symlink() || entry.header().entry_type().is_hard_link() {
            return Err(anyhow!("Symlink/hardlink entries are forbidden in 3DS bundles"));
        }
        let path = entry.path()?.to_string_lossy().to_string();
        let clean_rel = validate_bundle_rel_path(&path)?;
        if clean_rel == Path::new("metadata") {
            let mut buf = Vec::new();
            std::io::Read::read_to_end(&mut entry, &mut buf)?;
            meta = decode_z3ds_metadata(&buf);
        } else {
            let dst = dest_dir.join(&clean_rel);
            if let Some(p) = dst.parent() { fs::create_dir_all(p)?; }
            entry.unpack(&dst)?;
            extracted.push(path);
        }
    }
    Ok((meta, extracted))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::n3ds::packer::{build_cci_from_ncch, build_cia_from_ncch};

    #[test]
    fn smart_bcci_bundle_compresses_subfiles_and_writes_titleinfo_maxframesize() {
        let dir = std::env::temp_dir().join(format!("ssb_bundle_smart_{}", rand::random::<u32>()));
        fs::create_dir_all(&dir).unwrap();
        let mut ncch = vec![0u8; 0x1000];
        ncch[0x100..0x104].copy_from_slice(b"NCCH");
        ncch[0x118..0x120].copy_from_slice(&0x0004_0000_0005_5D00u64.to_le_bytes());
        ncch[0x18F] = 0x04;

        let main_cci = dir.join("game.cci");
        let dlc_cia = dir.join("update.cia");
        build_cci_from_ncch(&ncch, &main_cci).unwrap();
        build_cia_from_ncch(&ncch, &dlc_cia).unwrap();

        let bcci = dir.join("game.bcci");
        let ks = ThreeDsKeySet::default();
        let cnt = create_3ds_bundle_smart(&bcci, &main_cci, &[dlc_cia.as_path()], "bcci", 3, &ks).unwrap();
        assert_eq!(cnt, 2);

        let out_dir = dir.join("ext");
        let (meta, files) = extract_3ds_bundle(&bcci, &out_dir).unwrap();
        assert_eq!(files.len(), 2);
        assert!(files[0].ends_with(".zcci"), "expected .zcci main entry, got {}", files[0]);
        assert!(files[1].ends_with(".zcia"), "expected .zcia dep entry, got {}", files[1]);
        assert!(meta.contains_key("titleinfo"), "bundle metadata missing titleinfo");
        assert!(meta.contains_key("maxframesize"), "bundle metadata missing maxframesize");
        assert!(meta.contains_key("mainfile"), "bundle metadata missing mainfile");
        assert!(!meta.contains_key("smdh"), "bundle metadata must omit smdh per STORM 3DS spec");
        assert_eq!(meta.get("titleinfo").unwrap().len(), 0x18);
        assert_eq!(
            crate::hac::read_u64_le(meta.get("titleinfo").unwrap(), 0),
            0x0004_0000_0005_5D00u64
        );
        let _ = fs::remove_dir_all(&dir);
    }
}
