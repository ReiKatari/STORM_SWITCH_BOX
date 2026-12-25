//! Library Auditor (duplicates, untrimmed dumps, encrypted 3DS, uncompressed NSP/XCI)
//! and Multi-Game Cartridge XCI/XCZ builder.
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{anyhow, Result};

use crate::hac::pfs0::{Pfs0Header, Pfs0WriteSource};
use crate::hac::storage::{FileStorage, VirtualStorage};
use crate::hac::xci::{write_xci_to_writer, OpenedXci};
use crate::models::AuditFinding;
use crate::n3ds::formats::inspect_3ds_file;

pub fn audit_folders(folders: &[String]) -> Vec<AuditFinding> {
    use rayon::prelude::*;
    let mut files = Vec::new();
    for folder in folders {
        let root = Path::new(folder);
        if !root.is_dir() { continue; }
        for entry in walkdir::WalkDir::new(root).into_iter().filter_map(|e| e.ok()) {
            if entry.file_type().is_file() {
                let sz = entry.metadata().map(|m| m.len()).unwrap_or(0);
                files.push((entry.path().to_path_buf(), sz));
            }
        }
    }
    files
        .into_par_iter()
        .flat_map(|(p, sz)| {
            let mut local = Vec::new();
            let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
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
            } else if matches!(ext.as_str(), "3ds" | "cci" | "cxi") {
                if let Ok(info) = inspect_3ds_file(&p) {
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
            local
        })
        .collect()
}

/// Combines multiple NSP/XCI containers into a single multi-game XCI cartridge.
pub fn build_multi_game_xci(input_paths: &[PathBuf], output_path: &Path) -> Result<usize> {
    let mut sources = Vec::new();
    let mut seen_names = std::collections::HashSet::new();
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
