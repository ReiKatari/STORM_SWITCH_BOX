//! 3DS 512-byte TAR bundle format (`.bcci`, `.bcxi`, `.bcia`).
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::path::Path;

use anyhow::Result;

use crate::n3ds::z3ds::{decode_z3ds_metadata, encode_z3ds_metadata};

pub fn is_3ds_bundle_extension(ext: &str) -> bool {
    matches!(
        ext.trim_start_matches('.').to_ascii_lowercase().as_str(),
        "bcci" | "bcxi" | "bcia"
    )
}

pub fn create_3ds_bundle(
    output_path: &Path,
    main_file_name: &str,
    entries: &[(String, &Path)],
) -> Result<()> {
    if let Some(p) = output_path.parent() { fs::create_dir_all(p)?; }
    let file = File::create(output_path)?;
    let mut builder = tar::Builder::new(file);

    let mut meta = BTreeMap::new();
    meta.insert("bundler".into(), b"STORM SWITCH BOX 10.0.0".to_vec());
    meta.insert("mainfile".into(), main_file_name.as_bytes().to_vec());
    meta.insert("date".into(), chrono::Utc::now().format("%d.%m.%Y").to_string().into_bytes());
    let meta_bytes = encode_z3ds_metadata(&meta);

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
}

pub fn extract_3ds_bundle(bundle_path: &Path, dest_dir: &Path) -> Result<(BTreeMap<String, Vec<u8>>, Vec<String>)> {
    fs::create_dir_all(dest_dir)?;
    let file = File::open(bundle_path)?;
    let mut archive = tar::Archive::new(file);
    let mut meta = BTreeMap::new();
    let mut extracted = Vec::new();
    for entry in archive.entries()? {
        let mut entry = entry?;
        let path = entry.path()?.to_string_lossy().to_string();
        if path.contains("..") { continue; }
        if path == "metadata" {
            let mut buf = Vec::new();
            std::io::Read::read_to_end(&mut entry, &mut buf)?;
            meta = decode_z3ds_metadata(&buf);
        } else {
            let dst = dest_dir.join(&path);
            if let Some(p) = dst.parent() { fs::create_dir_all(p)?; }
            entry.unpack(&dst)?;
            extracted.push(path);
        }
    }
    Ok((meta, extracted))
}
