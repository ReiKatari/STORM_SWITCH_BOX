//! Stale temporary directory cleanup (scans %TEMP% and writable <appDir>\temp, retryable read-only removal).
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

const STALE_PREFIXES: &[&str] = &[
    "STORM_TMP_",
    "STORM_3DS_HP_",
    "STORM_3DS_CONV_",
    "STORM_3DS_BUNDLE_",
    "STORM_3DS_VRFY_",
    "STORM_3DS_BMAIN_",
    "STORM_3DS_ZSTAGE_",
    "STORM_UNPACK_SW_",
    "STORM_UNPACK_3DS_",
    "STORM_SB_STAGE_",
    "STORM_PACK_",
    "STORM_MULTI_NCZ_",
    "STORM_MOD_",
    "_mod",
    "StormDecomp_",
    "StormSwitch2_",
    "STORM_SW2_",
    "storm_nup_test_",
    "storm_z3ds_",
];

pub fn purge_stale_temp_directories() -> usize {
    let mut roots: Vec<PathBuf> = vec![std::env::temp_dir()];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            let local_tmp = d.join("temp");
            if local_tmp.is_dir() && !crate::storage::is_protected_program_files(d) {
                roots.push(local_tmp);
            }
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
