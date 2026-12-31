//! Library Auditor (duplicates, untrimmed dumps, encrypted 3DS, uncompressed NSP/XCI,
//! superseded updates, unmerged sets, 1-click delete superseded patches)
//! and Multi-Game Cartridge XCI/XCZ builder.
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{anyhow, Result};

use crate::hac::keys::SwitchKeySet;
use crate::hac::pfs0::{Pfs0Header, Pfs0WriteSource};
use crate::hac::storage::{FileStorage, VirtualStorage};
use crate::hac::xci::{write_xci_to_writer, OpenedXci};
use crate::models::AuditFinding;
use crate::n3ds::crypto::{decrypt_3ds_container, ThreeDsKeySet};
use crate::n3ds::formats::{inspect_3ds_file, trim_3ds_rom};

fn parse_switch_tid_from_name(name: &str) -> Option<(String, bool, Option<u32>)> {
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
    let mut ver = None;
    if let Some(pos) = low.find("[v") {
        let rest = &low[pos + 2..];
        let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
        if !digits.is_empty() {
            ver = digits.parse().ok();
        }
    }
    Some((tid, is_patch, ver))
}

fn read_switch_cnmt_info(path: &Path, keys: &SwitchKeySet) -> Option<(u64, bool, Option<u32>)> {
    let st: Arc<dyn VirtualStorage> = Arc::new(FileStorage::open(path).ok()?);
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let entries: Vec<(String, Arc<dyn VirtualStorage>)> = if ext == "xci" || ext == "xcz" {
        let xci = OpenedXci::open(st).ok()?;
        let sec = xci.secure_hfs0.as_ref()?;
        sec.entries.iter().map(|e| (e.name.clone(), sec.open_entry(xci.storage.clone(), e))).collect()
    } else {
        let pfs0 = Pfs0Header::parse(st.as_ref()).ok()?;
        pfs0.entries.iter().map(|e| (e.name.clone(), pfs0.open_entry(st.clone(), e))).collect()
    };
    let eff_keys = crate::hac::ticket::harvest_tickets_into_keys(&entries, keys);
    for (name, est) in &entries {
        let low = name.to_ascii_lowercase();
        let nca_st: Option<Arc<dyn VirtualStorage>> = if low.ends_with(".cnmt.nca") {
            Some(est.clone())
        } else if low.ends_with(".cnmt.ncz") && est.size() <= 16 * 1024 * 1024 {
            match crate::hac::ncz::inspect_ncz_nca_header(est.as_ref(), &eff_keys) {
                Some(ref ph)
                    if ph.content_type == crate::hac::nca::NcaContentType::Meta
                        && ph.content_size <= 16 * 1024 * 1024 =>
                {
                    let mut dec = Vec::new();
                    crate::hac::ncz::decompress_ncz_to_writer_capped(est.as_ref(), &mut dec, 16 * 1024 * 1024, None)
                        .ok()
                        .map(|_| Arc::new(crate::hac::storage::MemoryStorage::new(dec)) as Arc<dyn VirtualStorage>)
                }
                _ => None,
            }
        } else {
            None
        };
        let Some(ns) = nca_st else { continue; };
        if let Ok(nca) = crate::hac::nca::OpenedNca::open(ns, &eff_keys) {
            if let Ok(cnmt) = nca.read_cnmt() {
                let tid_hex = format!("{:016X}", cnmt.title_id);
                let is_patch = cnmt.meta_type == 0x81 || tid_hex.ends_with("800");
                return Some((cnmt.title_id, is_patch, Some(cnmt.version)));
            }
        }
    }
    None
}

fn switch_base_group(tid: &str) -> String {
    format!("SW:{}", crate::hac::normalize_base_title_id_hex(tid))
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
    version: Option<u32>,
    is_3ds: bool,
}

pub fn audit_folders(folders: &[String]) -> Vec<AuditFinding> {
    audit_folders_with_keys(folders, None, None)
}

/// Audits a single library folder with optional Switch and 3DS keysets for deeper inspection.
pub fn audit_library_folder(
    folder: &Path,
    keys_sw: Option<&SwitchKeySet>,
    keys_3ds: Option<&ThreeDsKeySet>,
) -> Vec<AuditFinding> {
    audit_folders_with_keys(&[folder.to_string_lossy().to_string()], keys_sw, keys_3ds)
}

pub fn audit_folders_with_keys(
    folders: &[String],
    keys_sw: Option<&SwitchKeySet>,
    keys_3ds: Option<&ThreeDsKeySet>,
) -> Vec<AuditFinding> {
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

    let sw_valid = keys_sw.filter(|k| k.is_valid());
    let has_3ds_keys = keys_3ds.map(|k| k.is_valid()).unwrap_or(false);

    let threads = std::thread::available_parallelism()
        .map(|n| n.get().saturating_sub(1).clamp(1, 4))
        .unwrap_or(2);
    let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build();
    let work = || raw_files
        .into_par_iter()
        .map(|(p, sz)| {
            let mut local = Vec::new();
            let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
            let fname = p.file_name().and_then(|e| e.to_str()).unwrap_or("");
            let mut group_key = None;
            let mut is_patch = false;
            let mut version: Option<u32> = None;
            let mut is_3ds = false;

            if matches!(ext.as_str(), "nsp" | "nsz" | "xci" | "xcz") {
                if let Some((tid, patch, ver)) = parse_switch_tid_from_name(fname) {
                    group_key = Some(switch_base_group(&tid));
                    is_patch = patch;
                    version = ver;
                }
                if (group_key.is_none() || version.is_none()) && sw_valid.is_some() {
                    if let Some(ks) = sw_valid {
                        if let Some((cnmt_tid, cnmt_patch, cnmt_ver)) = read_switch_cnmt_info(&p, ks) {
                            if group_key.is_none() && cnmt_tid != 0 {
                                let tid_hex = format!("{cnmt_tid:016X}");
                                group_key = Some(switch_base_group(&tid_hex));
                                is_patch = cnmt_patch;
                            }
                            if version.is_none() {
                                version = cnmt_ver;
                            }
                        } else if group_key.is_none() {
                            if let Ok((tid_num, _, _)) = crate::hacpack::read_control_metadata_from_container(&p, ks) {
                                if tid_num != 0 {
                                    let tid_hex = format!("{tid_num:016X}");
                                    group_key = Some(switch_base_group(&tid_hex));
                                    is_patch = tid_hex.ends_with("800");
                                }
                            }
                        }
                    }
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
                        let detail = if keys_3ds.is_some() {
                            if has_3ds_keys { "3DS encrypted (keys ready)" } else { "3DS encrypted (keys missing)" }
                        } else {
                            "3DS encrypted"
                        };
                        local.push(AuditFinding {
                            path: p.to_string_lossy().to_string(),
                            category: "Encrypted3ds".into(),
                            detail: detail.into(),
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
        .collect::<Vec<_>>();
    let scanned: Vec<(ScannedFile, Vec<AuditFinding>)> = match pool {
        Ok(tp) => tp.install(work),
        Err(_) => work(),
    };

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
        let mut patches: Vec<&ScannedFile> = items
            .iter()
            .filter(|i| i.is_patch && i.version.is_some())
            .collect();
        if patches.len() > 1 {
            patches.sort_by(|a, b| {
                b.version
                    .unwrap_or(0)
                    .cmp(&a.version.unwrap_or(0))
                    .then_with(|| b.size.cmp(&a.size))
            });
            let newest_ver = patches.first().and_then(|p| p.version).unwrap_or(0);
            for old in patches.into_iter().skip(1) {
                let old_ver = old.version.unwrap_or(0);
                if old_ver < newest_ver {
                    findings.push(AuditFinding {
                        path: old.path.to_string_lossy().to_string(),
                        category: "SupersededUpdate".into(),
                        detail: format!("{gk} (old v{old_ver} < v{newest_ver})"),
                        size: old.size,
                        est_savings: old.size,
                    });
                }
            }
        }
        if items.len() > 1 && items.iter().any(|i| matches!(i.ext.as_str(), "nsp" | "nsz" | "xci" | "xcz" | "3ds" | "cci" | "cia" | "cxi")) {
            let total: u64 = items.iter().map(|i| i.size).sum();
            let pct = if items.first().map(|i| i.is_3ds).unwrap_or(false) { 0.15 } else { 0.18 };
            if let Some(primary) = items.iter().max_by_key(|i| i.size).or_else(|| items.first()) {
                findings.push(AuditFinding {
                    path: primary.path.to_string_lossy().to_string(),
                    category: "UnmergedSet".into(),
                    detail: format!("{gk} ({} files -> single container)", items.len()),
                    size: total,
                    est_savings: (total as f64 * pct) as u64,
                });
            }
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
    if allowed_folders.is_empty() {
        return Err(anyhow!("Allowed folders list cannot be empty when deleting superseded patches"));
    }
    let allowed_roots: Vec<PathBuf> = allowed_folders
        .iter()
        .filter_map(|f| std::fs::canonicalize(f).ok())
        .collect();
    if allowed_roots.is_empty() {
        return Err(anyhow!("No valid directories found in allowed_folders"));
    }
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
        if !allowed_roots.iter().any(|r| canon.starts_with(r)) {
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

fn replace_file_atomically(tmp_path: &Path, target_path: &Path) -> Result<()> {
    crate::storage::replace_file_atomically(tmp_path, target_path)
}

/// One-click trims untrimmed 3DS cartridges (and XCI dumps when present) and decrypts encrypted
/// 3DS containers, returning `{ trimmed, decrypted, failed, errors }`.
pub fn quick_trim_and_decrypt(
    items: &[AuditFinding],
    keys_3ds: Option<&ThreeDsKeySet>,
) -> Result<serde_json::Value> {
    let mut trimmed = 0u64;
    let mut decrypted = 0u64;
    let mut failed = 0u64;
    let mut errors: Vec<String> = Vec::new();
    let mut decrypt_done: HashSet<String> = HashSet::new();
    let mut trim_done: HashSet<String> = HashSet::new();

    // Pass 1: decrypt encrypted 3DS containers before trimming so both steps can succeed on one file.
    for item in items {
        if item.category != "Encrypted3ds" || !decrypt_done.insert(item.path.clone()) {
            continue;
        }
        let p = Path::new(&item.path);
        if !p.is_file() {
            failed += 1;
            errors.push(format!("Missing file: {}", item.path));
            continue;
        }
        let Some(ks) = keys_3ds else {
            failed += 1;
            errors.push(format!("Missing 3DS keys to decrypt: {}", item.path));
            continue;
        };
        let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("bin");
        let tmp = p.with_extension(format!("{ext}.storm_dec.{}", rand::random::<u32>()));
        match decrypt_3ds_container(p, &tmp, ks) {
            Ok(summary) if summary.decrypted_sections > 0 => {
                if let Err(e) = replace_file_atomically(&tmp, p) {
                    let _ = std::fs::remove_file(&tmp);
                    failed += 1;
                    errors.push(format!("{}: replace failed: {e}", item.path));
                } else {
                    decrypted += 1;
                }
            }
            Ok(_) => {
                let _ = std::fs::remove_file(&tmp);
                failed += 1;
                errors.push(format!("{}: no sections decrypted (check 3DS keys)", item.path));
            }
            Err(e) => {
                let _ = std::fs::remove_file(&tmp);
                failed += 1;
                errors.push(format!("{}: decrypt error: {e}", item.path));
            }
        }
    }

    // Pass 2: trim untrimmed 3DS cartridges (and XCI dumps).
    for item in items {
        if item.category != "UntrimmedCartridge" || !trim_done.insert(item.path.clone()) {
            continue;
        }
        let p = Path::new(&item.path);
        if !p.is_file() {
            failed += 1;
            errors.push(format!("Missing file: {}", item.path));
            continue;
        }
        let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
        let tmp = p.with_extension(format!("{ext}.storm_trim.{}", rand::random::<u32>()));
        let trim_res = if ext == "xci" {
            crate::hac::xci::trim_xci_file(p, &tmp)
        } else if matches!(ext.as_str(), "3ds" | "cci" | "cxi") {
            trim_3ds_rom(p, &tmp)
        } else {
            continue;
        };
        match trim_res {
            Ok(saved) if saved > 0 => {
                if let Err(e) = replace_file_atomically(&tmp, p) {
                    let _ = std::fs::remove_file(&tmp);
                    failed += 1;
                    errors.push(format!("{}: replace failed: {e}", item.path));
                } else {
                    trimmed += 1;
                }
            }
            Ok(_) => {
                let _ = std::fs::remove_file(&tmp);
            }
            Err(e) => {
                let _ = std::fs::remove_file(&tmp);
                failed += 1;
                errors.push(format!("{}: trim error: {e}", item.path));
            }
        }
    }

    Ok(serde_json::json!({
        "trimmed": trimmed,
        "decrypted": decrypted,
        "failed": failed,
        "errors": errors,
    }))
}

fn collect_multi_game_sources(input_paths: &[PathBuf]) -> Result<Vec<Pfs0WriteSource>> {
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
        return Err(anyhow!("No entries found to merge into multi-game container"));
    }
    Ok(sources)
}

/// Combines multiple NSP/XCI containers into a single multi-game XCI or block-compressed XCZ.
/// Returns the output file size in bytes.
pub fn build_multi_game_container(
    inputs: &[PathBuf],
    out_path: &Path,
    compress_xcz: bool,
    keys: &SwitchKeySet,
    level: i32,
) -> Result<u64> {
    let sources = collect_multi_game_sources(inputs)?;
    if let Some(p) = out_path.parent() {
        if !p.as_os_str().is_empty() {
            std::fs::create_dir_all(p)?;
        }
    }
    if compress_xcz {
        let tmp_xci = std::env::temp_dir().join(format!("STORM_MULTICART_{}.xci", rand::random::<u32>()));
        let res = (|| -> Result<u64> {
            {
                let mut f = File::create(&tmp_xci)?;
                write_xci_to_writer(&mut f, &sources, None)?;
            }
            drop(sources);
            crate::hac::ncz::compress_container_to_nsz_or_xcz_ext(
                &tmp_xci,
                out_path,
                keys,
                true,
                level.clamp(1, 22),
                true,
                1,
                0,
                true,
                None,
            )?;
            Ok(std::fs::metadata(out_path)?.len())
        })();
        let _ = std::fs::remove_file(&tmp_xci);
        res
    } else {
        let mut f = File::create(out_path)?;
        write_xci_to_writer(&mut f, &sources, None)?;
        drop(f);
        Ok(std::fs::metadata(out_path)?.len())
    }
}

/// Combines multiple NSP/XCI containers into a single multi-game XCI cartridge.
pub fn build_multi_game_xci(input_paths: &[PathBuf], output_path: &Path) -> Result<usize> {
    let sources = collect_multi_game_sources(input_paths)?;
    let count = sources.len();
    if let Some(p) = output_path.parent() {
        if !p.as_os_str().is_empty() {
            std::fs::create_dir_all(p)?;
        }
    }
    let mut f = File::create(output_path)?;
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
        assert!(delete_superseded_patches(&[u2.to_string_lossy().to_string()], &[]).is_err());

        // Patch without [v...] and without keys must NOT be falsely marked SupersededUpdate
        let u_unknown = dir.join("Game [0100ABCD12340800].nsz");
        std::fs::write(&u_unknown, vec![0u8; 512]).unwrap();
        let findings_unknown = audit_folders(&[dir.to_string_lossy().to_string()]);
        assert!(!findings_unknown.iter().any(|f| f.category == "SupersededUpdate" && f.path.contains(".nsz")));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn quick_trim_and_decrypt_trims_3ds_and_reports_missing_keys() {
        let dir = std::env::temp_dir().join(format!("ssb_qtrim_test_{}", rand::random::<u32>()));
        std::fs::create_dir_all(&dir).unwrap();
        // Build minimal untrimmed NCSD (.3ds) with 0xFF trailing padding
        let rom_path = dir.join("untrimmed.3ds");
        let mut rom = vec![0xFFu8; 0x8000];
        rom[0x100..0x104].copy_from_slice(b"NCSD");
        rom[0x120..0x124].copy_from_slice(&0x20u32.to_le_bytes()); // part 0 at 0x4000
        rom[0x124..0x128].copy_from_slice(&0x08u32.to_le_bytes()); // len 0x1000
        rom[0x4100..0x4104].copy_from_slice(b"NCCH");
        rom[0x4104..0x4108].copy_from_slice(&0x08u32.to_le_bytes());
        std::fs::write(&rom_path, &rom).unwrap();

        let enc_dummy = dir.join("enc.3ds");
        std::fs::write(&enc_dummy, vec![0u8; 0x4200]).unwrap();

        let items = vec![
            AuditFinding {
                path: rom_path.to_string_lossy().to_string(),
                category: "UntrimmedCartridge".into(),
                detail: "3DS 0xFF padding".into(),
                size: rom.len() as u64,
                est_savings: 0x3000,
            },
            AuditFinding {
                path: enc_dummy.to_string_lossy().to_string(),
                category: "Encrypted3ds".into(),
                detail: "3DS encrypted".into(),
                size: 0x4200,
                est_savings: 0,
            },
        ];
        let res = quick_trim_and_decrypt(&items, None).unwrap();
        assert_eq!(res["trimmed"], 1);
        assert_eq!(res["decrypted"], 0);
        assert_eq!(res["failed"], 1);
        assert_eq!(res["errors"].as_array().unwrap().len(), 1);
        assert!(std::fs::metadata(&rom_path).unwrap().len() < rom.len() as u64);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn multi_game_container_builds_xci_and_block_xcz() {
        let mut ks = SwitchKeySet::default();
        ks.header_key = Some([0x21u8; 32]);
        ks.has_kaek_app[0] = true;
        ks.key_area_key_application[0] = [0x43u8; 16];

        let dir = std::env::temp_dir().join(format!("ssb_mcart_test_{}", rand::random::<u32>()));
        std::fs::create_dir_all(&dir).unwrap();
        let make_game = |name: &str, tid: u64, payload: &[u8]| {
            let p = dir.join(name);
            let mut romfs = std::collections::BTreeMap::new();
            romfs.insert("data/a.bin".into(), crate::hac::romfs::RomFsInputSource::Bytes(payload.to_vec()));
            let nacp = crate::hac::nacp::build_nacp(name, None, "STORM", "1.0.0", tid);
            crate::hacpack::pack_game_container(
                &crate::hacpack::PackGameOptions {
                    title_id: tid,
                    version: 0,
                    key_generation: 1,
                    exefs_files: std::collections::BTreeMap::new(),
                    romfs_files: romfs,
                    nacp_bytes: nacp,
                    icon_bytes: None,
                    output_path: p.clone(),
                    output_format: "nsp".into(),
                    compress_level: 3,
                    rsv_cap: None,
                    strip_titlerights: true,
                    block_compression: true,
                    block_size_mb: 1,
                    threads: 0,
                },
                &ks,
                None,
            )
            .unwrap();
            p
        };

        let g1 = make_game("g1.nsp", 0x0100_1000_0001_0000, &b"ALPHA".repeat(2000));
        let g2 = make_game("g2.nsp", 0x0100_2000_0002_0000, &b"BETA_".repeat(2000));
        let out_xci = dir.join("multi.xci");
        let out_xcz = dir.join("multi.xcz");

        let xci_sz = build_multi_game_container(&[g1.clone(), g2.clone()], &out_xci, false, &ks, 3).unwrap();
        assert!(xci_sz > 0);
        let xci = OpenedXci::open(Arc::new(FileStorage::open(&out_xci).unwrap())).unwrap();
        assert_eq!(xci.secure_hfs0.unwrap().entries.len(), 6);

        let xcz_sz = build_multi_game_container(&[g1, g2], &out_xcz, true, &ks, 3).unwrap();
        assert!(xcz_sz > 0);
        let xcz = OpenedXci::open(Arc::new(FileStorage::open(&out_xcz).unwrap())).unwrap();
        assert_eq!(xcz.secure_hfs0.unwrap().entries.len(), 6);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
