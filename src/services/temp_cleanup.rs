//! Stale temporary directory cleanup (scans %TEMP%, <appDir>\temp, Q:\STORM_TMP, retryable read-only removal).
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

const STALE_PREFIXES: &[&str] = &[
    "STORM_TMP_", "StormDecomp_", "StormSwitch2_", "STORM_SW2_", "storm_nup_test_", "storm_z3ds_",
];

pub fn purge_stale_temp_directories() -> usize {
    let mut roots: Vec<PathBuf> = vec![std::env::temp_dir()];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            roots.push(d.join("temp"));
        }
    }
    #[cfg(target_os = "windows")]
    {
        let q_tmp = PathBuf::from(r"Q:\STORM_TMP");
        if q_tmp.is_dir() {
            roots.push(q_tmp);
        }
        let q_root = PathBuf::from(r"Q:\");
        if q_root.is_dir() {
            roots.push(q_root);
        }
    }

    let cutoff = SystemTime::now().checked_sub(Duration::from_secs(300));
    let mut removed = 0usize;
    for root in roots {
        let Ok(rd) = fs::read_dir(&root) else { continue; };
        for entry in rd.flatten() {
            let p = entry.path();
            if !p.is_dir() { continue; }
            let name = entry.file_name().to_string_lossy().to_string();
            if !STALE_PREFIXES.iter().any(|pref| name.starts_with(pref)) {
                continue;
            }
            if let (Some(c), Ok(meta)) = (cutoff, entry.metadata()) {
                if let Ok(mod_t) = meta.modified() {
                    if mod_t > c { continue; }
                }
            }
            if force_delete_dir(&p) {
                removed += 1;
            }
        }
    }
    removed
}

pub fn force_delete_dir(path: &Path) -> bool {
    if !path.exists() { return true; }
    for entry in walkdir::WalkDir::new(path).into_iter().filter_map(|e| e.ok()) {
        if let Ok(meta) = entry.metadata() {
            let mut perms = meta.permissions();
            if perms.readonly() {
                perms.set_readonly(false);
                let _ = fs::set_permissions(entry.path(), perms);
            }
        }
    }
    for _ in 0..3 {
        if fs::remove_dir_all(path).is_ok() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(120));
    }
    false
}
