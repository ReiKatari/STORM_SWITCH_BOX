//! Library Auditor (duplicates, untrimmed dumps, encrypted 3DS, uncompressed NSP/XCI,
//! superseded updates, unmerged sets, 1-click delete superseded patches)
//! and Multi-Game Cartridge XCI/XCZ builder.
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{anyhow, Result};

use crate::hac::pfs0::{Pfs0Header, Pfs0WriteSource};
use crate::hac::storage::{FileStorage, VirtualStorage};
use crate::hac::xci::{write_xci_to_writer, OpenedXci};
use crate::models::AuditFinding;
use crate::n3ds::formats::inspect_3ds_file;

fn parse_switch_tid_from_name(name: &str) -> Option<(String, bool, u32)> {
    // Match 16-hex TitleID like [0100ABCD12340000] and optional version [v131072]
    let bytes = name.as_bytes();
    let mut tid = None;
    for i in 0..bytes.len().saturating_sub(15) {
        let slice = &bytes[i..i + 16];
        if slice.iter().all(|b| b.is_ascii_hexdigit()) {
            let s = std::str::from_utf8(slice).ok()?.to_ascii_uppercase();
            if s.starts_with("01") || s.starts_with("04") {
                tid = Some(s);
                break;
            }
        }
    }
    let tid = tid?;
    let is_patch = tid.ends_with("800");
    let low = name.to_ascii_lowercase();
    let mut ver = 0u32;
    if let Some(pos) = low.find("[v") {
        let rest = &low[pos + 2..];
        let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
        ver = digits.parse().unwrap_or(0);
    }
    Some((tid, is_patch, ver))
}

fn switch_base_group(tid: &str) -> String {
    if tid.len() >= 13 {
        format!("SW:{}000", &tid[..13])
    } else {
        format!("SW:{tid}")
    }
}

fn threeds_base_group(tid_hex: &str) -> String {
    if tid_hex.len() >= 14 {
        format!("3DS:00040000{}00", &tid_hex[8..14])
    } else {
        format!("3DS:{tid_hex}")
    }
}

#[derive(Debug, Clone)]
struct ScannedFile {
    path: PathBuf,
    size: u64,
    ext: String,
    group_key: Option<String>,
    is_patch: bool,
    version: u32,
    is_3ds: bool,
}

pub fn audit_folders(folders: &[String]) -> Vec<AuditFinding> {
    use rayon::prelude::*;
    let mut raw_files = Vec::new();
    for folder in folders {
        let root = Path::new(folder);
        if !root.is_dir() { continue; }
        for entry in walkdir::WalkDir::new(root).into_iter().filter_map(|e| e.ok()) {
            if entry.file_type().is_file() {
                let sz = entry.metadata().map(|m| m.len()).unwrap_or(0);
                raw_files.push((entry.path().to_path_buf(), sz));
            }
        }
    }

    let scanned: Vec<(ScannedFile, Vec<AuditFinding>)> = raw_files
        .into_par_iter()
        .map(|(p, sz)| {
            let mut local = Vec::new();
            let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
            let fname = p.file_name().and_then(|e| e.to_str()).unwrap_or("");
            let mut group_key = None;
            let mut is_patch = false;
            let mut version = 0u32;
            let mut is_3ds = false;

            if matches!(ext.as_str(), "nsp" | "nsz" | "xci" | "xcz") {
                if let Some((tid, patch, ver)) = parse_switch_tid_from_name(fname) {
                    group_key = Some(switch_base_group(&tid));
                    is_patch = patch;
                    version = ver;
                }
            }

            if matches!(ext.as_str(), "nsp" | "xci") && sz > 64 * 1024 * 1024 {
                local.push(AuditFinding {
                    path: p.to_string_lossy().to_string(),
                    category: "UncompressedContainer".into(),
                    detail: format!("{} -> {} (~32%)", ext.to_ascii_uppercase(), if ext == "xci" { "XCZ" } else { "NSZ" }),
                    size: sz,
                    est_savings: (sz as f64 * 0.32) as u64,
                });
            }
            if ext == "xci" {
                if let Ok(fs) = FileStorage::open(&p) {
                    if let Ok(xci) = OpenedXci::open(Arc::new(fs)) {
                        if xci.is_untrimmed() {
                            let valid = xci.prefix + xci.header.valid_data_end_bytes();
                            local.push(AuditFinding {
                                path: p.to_string_lossy().to_string(),
                                category: "UntrimmedCartridge".into(),
                                detail: "XCI padding".into(),
                                size: sz,
                                est_savings: sz.saturating_sub(valid),
                            });
                        }
                    }
                }
            } else if matches!(ext.as_str(), "3ds" | "cci" | "cxi" | "cia" | "zcci" | "zcxi" | "zcia") {
                is_3ds = true;
                if let Ok(info) = inspect_3ds_file(&p) {
                    if info.title_id != 0 {
                        let tid_hex = format!("{:016X}", info.title_id);
                        group_key = Some(threeds_base_group(&tid_hex));
                        is_patch = tid_hex.starts_with("0004000E");
                    }
                    if info.is_encrypted {
                        local.push(AuditFinding {
                            path: p.to_string_lossy().to_string(),
                            category: "Encrypted3ds".into(),
                            detail: "3DS encrypted".into(),
                            size: sz,
                            est_savings: 0,
                        });
                    }
                    if info.is_untrimmed {
                        local.push(AuditFinding {
                            path: p.to_string_lossy().to_string(),
                            category: "UntrimmedCartridge".into(),
                            detail: "3DS 0xFF padding".into(),
                            size: sz,
                            est_savings: sz / 4,
                        });
                    }
                }
            }
            (
                ScannedFile { path: p, size: sz, ext, group_key, is_patch, version, is_3ds },
                local,
            )
        })
        .collect();

    let mut findings = Vec::new();
    let mut groups: HashMap<String, Vec<ScannedFile>> = HashMap::new();
    for (sf, local) in scanned {
        findings.extend(local);
        if let Some(ref gk) = sf.group_key {
            groups.entry(gk.clone()).or_default().push(sf);
        }
    }

    // Group-level checks: SupersededUpdate & UnmergedSet (port of 9.0.1 LibraryAuditorService)
    for (gk, items) in groups {
        let mut patches: Vec<&ScannedFile> = items.iter().filter(|i| i.is_patch).collect();
        if patches.len() > 1 {
            patches.sort_by(|a, b| b.version.cmp(&a.version).then_with(|| b.size.cmp(&a.size)));
            let newest_ver = patches[0].version;
            for old in patches.into_iter().skip(1) {
                findings.push(AuditFinding {
                    path: old.path.to_string_lossy().to_string(),
                    category: "SupersededUpdate".into(),
                    detail: format!("{gk} (old v{} < v{})", old.version, newest_ver),
                    size: old.size,
                    est_savings: old.size,
                });
            }
        }
        if items.len() > 1 && items.iter().any(|i| matches!(i.ext.as_str(), "nsp" | "nsz" | "xci" | "xcz" | "3ds" | "cci" | "cia" | "cxi")) {
            let total: u64 = items.iter().map(|i| i.size).sum();
            let pct = if items[0].is_3ds { 0.15 } else { 0.18 };
            let primary = items.iter().max_by_key(|i| i.size).unwrap_or(&items[0]);
            findings.push(AuditFinding {
                path: primary.path.to_string_lossy().to_string(),
                category: "UnmergedSet".into(),
                detail: format!("{gk} ({} files -> single container)", items.len()),
                size: total,
                est_savings: (total as f64 * pct) as u64,
            });
        }
    }

    // Clamp savings per unique path so summed estimates never exceed file size
    let mut best_by_path: HashMap<String, u64> = HashMap::new();
    for f in &mut findings {
        let seen = best_by_path.entry(f.path.clone()).or_insert(0);
        if f.category != "UnmergedSet" {
            let cap = f.size.saturating_sub(*seen);
            if f.est_savings > cap {
                f.est_savings = cap;
            }
            *seen += f.est_savings;
        }
    }
    findings
}

/// Deletes superseded update patch files that belong to the given allowlisted paths.
pub fn delete_superseded_patches(paths: &[String], allowed_folders: &[String]) -> Result<(usize, u64, Vec<String>)> {
    let allowed_roots: Vec<PathBuf> = allowed_folders
        .iter()
        .filter_map(|f| std::fs::canonicalize(f).ok())
        .collect();
    let mut deleted = 0usize;
    let mut freed = 0u64;
    let mut errors = Vec::new();
    let mut seen = HashSet::new();
    for raw in paths {
        if !seen.insert(raw.clone()) { continue; }
        let p = Path::new(raw);
        let Ok(canon) = std::fs::canonicalize(p) else {
            errors.push(format!("Missing: {raw}"));
            continue;
        };
        if !allowed_roots.is_empty() && !allowed_roots.iter().any(|r| canon.starts_with(r)) {
            errors.push(format!("Outside catalog folders: {raw}"));
            continue;
        }
        if !canon.is_file() { continue; }
        let sz = std::fs::metadata(&canon).map(|m| m.len()).unwrap_or(0);
        match std::fs::remove_file(&canon) {
            Ok(()) => {
                deleted += 1;
                freed += sz;
            }
            Err(e) => errors.push(format!("{raw}: {e}")),
        }
    }
    Ok((deleted, freed, errors))
}

/// Combines multiple NSP/XCI containers into a single multi-game XCI cartridge.
pub fn build_multi_game_xci(input_paths: &[PathBuf], output_path: &Path) -> Result<usize> {
    let mut sources = Vec::new();
    let mut seen_names = HashSet::new();
    for path in input_paths {
        let st: Arc<dyn VirtualStorage> = Arc::new(FileStorage::open(path)?);
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
        if ext == "xci" || ext == "xcz" {
            let xci = OpenedXci::open(st)?;
            let sec = xci.secure_hfs0.as_ref().ok_or_else(|| anyhow!("XCI missing secure HFS0"))?;
            for e in &sec.entries {
                if seen_names.insert(e.name.to_ascii_lowercase()) {
                    sources.push(Pfs0WriteSource::Storage(e.name.clone(), sec.open_entry(xci.storage.clone(), e)));
                }
            }
        } else {
            let pfs0 = Pfs0Header::parse(st.as_ref())?;
            for e in &pfs0.entries {
                if seen_names.insert(e.name.to_ascii_lowercase()) {
                    sources.push(Pfs0WriteSource::Storage(e.name.clone(), pfs0.open_entry(st.clone(), e)));
                }
            }
        }
    }
    if sources.is_empty() {
        return Err(anyhow!("No entries found to merge into multi-game XCI"));
    }
    if let Some(p) = output_path.parent() { std::fs::create_dir_all(p)?; }
    let mut f = File::create(output_path)?;
    let count = sources.len();
    write_xci_to_writer(&mut f, &sources, None)?;
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auditor_detects_superseded_update_and_unmerged_set() {
        let dir = std::env::temp_dir().join(format!("ssb_aud_test_{}", rand::random::<u32>()));
        std::fs::create_dir_all(&dir).unwrap();
        let base = dir.join("Game [0100ABCD12340000][v0].nsp");
        let u1 = dir.join("Game [0100ABCD12340800][v65536].nsp");
        let u2 = dir.join("Game [0100ABCD12340800][v131072].nsp");
        std::fs::write(&base, vec![0u8; 1024]).unwrap();
        std::fs::write(&u1, vec![0u8; 2048]).unwrap();
        std::fs::write(&u2, vec![0u8; 4096]).unwrap();

        let findings = audit_folders(&[dir.to_string_lossy().to_string()]);
        assert!(findings.iter().any(|f| f.category == "SupersededUpdate" && f.path.contains("v65536")));
        assert!(findings.iter().any(|f| f.category == "UnmergedSet"));

        let (del, freed, errs) = delete_superseded_patches(
            &[u1.to_string_lossy().to_string()],
            &[dir.to_string_lossy().to_string()],
        )
        .unwrap();
        assert_eq!(del, 1);
        assert_eq!(freed, 2048);
        assert!(errs.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
