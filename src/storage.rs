//! Persistent storage, 9.0.1 settings migration, atomic writes, and Windows DPAPI secret protection.
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::Result;

use crate::models::{AppSettings, HistoryEntry, ProcessingTask};

#[derive(Debug, Clone)]
pub struct StoragePaths {
    pub is_portable: bool,
    pub local_dir: PathBuf,
    pub roaming_dir: PathBuf,
    pub settings_file: PathBuf,
    pub settings_bak: PathBuf,
    pub history_file: PathBuf,
    pub tasks_file: PathBuf,
    pub icons_dir: PathBuf,
    pub covers_dir: PathBuf,
    pub keys_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub downloads_dir: PathBuf,
    pub updates_dir: PathBuf,
}

impl StoragePaths {
    pub fn resolve(custom_data_dir: Option<&Path>) -> Self {
        let mut is_portable = false;
        let (local_dir, roaming_dir, downloads_dir) = if let Some(d) = custom_data_dir {
            (d.to_path_buf(), d.to_path_buf(), d.join("Downloads"))
        } else {
            #[cfg(target_os = "windows")]
            {
                let exe_dir = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf()));
                if let Some(ref ed) = exe_dir {
                    if ed.join(".portable").exists() {
                        is_portable = true;
                        let data = ed.join("data");
                        (data.clone(), data.clone(), data.join("Downloads"))
                    } else {
                        let local = std::env::var_os("LOCALAPPDATA")
                            .map(PathBuf::from)
                            .unwrap_or_else(std::env::temp_dir)
                            .join("StormSwitchBox");
                        let roaming = std::env::var_os("APPDATA")
                            .map(PathBuf::from)
                            .unwrap_or_else(std::env::temp_dir)
                            .join("STORM SWITCH BOX");
                        let docs = std::env::var_os("USERPROFILE")
                            .map(|p| PathBuf::from(p).join("Documents").join("STORM_SWITCH_BOX_Downloads"))
                            .unwrap_or_else(|| roaming.join("Downloads"));
                        (local, roaming, docs)
                    }
                } else {
                    let local = std::env::var_os("LOCALAPPDATA")
                        .map(PathBuf::from)
                        .unwrap_or_else(std::env::temp_dir)
                        .join("StormSwitchBox");
                    let roaming = std::env::var_os("APPDATA")
                        .map(PathBuf::from)
                        .unwrap_or_else(std::env::temp_dir)
                        .join("STORM SWITCH BOX");
                    let docs = std::env::var_os("USERPROFILE")
                        .map(|p| PathBuf::from(p).join("Documents").join("STORM_SWITCH_BOX_Downloads"))
                        .unwrap_or_else(|| roaming.join("Downloads"));
                    (local, roaming, docs)
                }
            }
            #[cfg(not(target_os = "windows"))]
            {
                let root = PathBuf::from("/storage/emulated/0/STORM SWITCH BOX");
                (root.clone(), root.clone(), root.join("Downloads"))
            }
        };

        let p = Self {
            is_portable,
            settings_file: local_dir.join("ssb_native.settings.json"),
            settings_bak: local_dir.join("ssb_native.settings.json.good.bak"),
            history_file: local_dir.join("history.json"),
            tasks_file: roaming_dir.join("persisted_tasks.json"),
            icons_dir: local_dir.join("icons"),
            covers_dir: local_dir.join("covers"),
            keys_dir: local_dir.join("keys"),
            cache_dir: local_dir.join("cache"),
            updates_dir: local_dir.join("updates"),
            downloads_dir,
            local_dir,
            roaming_dir,
        };
        for d in [&p.local_dir, &p.roaming_dir, &p.icons_dir, &p.covers_dir, &p.keys_dir, &p.cache_dir, &p.updates_dir] {
            let _ = fs::create_dir_all(d);
        }
        p
    }
}

pub fn atomic_write_bytes(path: &Path, data: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension(format!("tmp.{}", rand::random::<u32>()));
    fs::write(&tmp, data)?;
    if path.exists() {
        let _ = fs::remove_file(path);
    }
    fs::rename(&tmp, path)?;
    Ok(())
}

pub fn normalize_os_lang(raw: &str) -> String {
    let low = raw.trim().to_ascii_lowercase().replace('_', "-");
    let prefix = low.split('-').next().unwrap_or("en");
    match prefix {
        "de" => "de",
        "en" => "en",
        "es" => "es",
        "fr" => "fr",
        "it" => "it",
        "pt" => "pt-BR",
        "vi" => "vi",
        "be" => "be",
        "ru" => "ru",
        "uk" => "uk",
        "ur" => "ur",
        "ar" => "ar",
        "hi" => "hi",
        "bn" => "bn",
        "ja" => "ja",
        "zh" => "zh",
        _ => "en",
    }
    .to_string()
}

pub fn detect_os_language() -> String {
    #[cfg(target_os = "windows")]
    {
        use windows_sys::Win32::Globalization::GetUserDefaultLocaleName;
        let mut buf = [0u16; 85];
        let n = unsafe { GetUserDefaultLocaleName(buf.as_mut_ptr(), buf.len() as i32) };
        if n > 0 {
            let s = String::from_utf16_lossy(&buf[..(n as usize).saturating_sub(1)]);
            return normalize_os_lang(&s);
        }
    }
    for key in ["LC_ALL", "LANG"] {
        if let Ok(v) = std::env::var(key) {
            if !v.is_empty() {
                return normalize_os_lang(&v);
            }
        }
    }
    "en".to_string()
}

pub fn load_settings(paths: &StoragePaths, fallback_lang: Option<&str>) -> AppSettings {
    for cand in [&paths.settings_file, &paths.settings_bak] {
        if let Ok(text) = fs::read_to_string(cand) {
            let clean = text.trim_start_matches('\u{feff}');
            if let Ok(mut s) = serde_json::from_str::<AppSettings>(clean) {
                s.version = crate::models::APP_VERSION.to_string();
                s.language = normalize_os_lang(&s.language);
                if s.ru_tracker_download_folder.is_empty() {
                    s.ru_tracker_download_folder = paths.downloads_dir.to_string_lossy().to_string();
                }
                return s;
            }
        }
    }
    let mut def = AppSettings::default();
    def.language = fallback_lang.map(normalize_os_lang).unwrap_or_else(detect_os_language);
    def.ru_tracker_download_folder = paths.downloads_dir.to_string_lossy().to_string();
    def
}

pub fn save_settings(paths: &StoragePaths, settings: &AppSettings) -> Result<()> {
    let mut cloned = settings.clone();
    cloned.version = crate::models::APP_VERSION.to_string();
    let json = serde_json::to_vec_pretty(&cloned)?;
    if paths.settings_file.exists() {
        let _ = fs::copy(&paths.settings_file, &paths.settings_bak);
    }
    atomic_write_bytes(&paths.settings_file, &json)?;
    Ok(())
}

pub fn load_history(paths: &StoragePaths) -> Vec<HistoryEntry> {
    fs::read_to_string(&paths.history_file)
        .ok()
        .and_then(|t| serde_json::from_str::<Vec<HistoryEntry>>(t.trim_start_matches('\u{feff}')).ok())
        .unwrap_or_default()
}

pub fn save_history(paths: &StoragePaths, entries: &[HistoryEntry]) -> Result<()> {
    let capped = if entries.len() > 2000 { &entries[entries.len() - 2000..] } else { entries };
    let data = serde_json::to_vec(capped)?;
    atomic_write_bytes(&paths.history_file, &data)
}

pub fn load_tasks(paths: &StoragePaths) -> Vec<ProcessingTask> {
    fs::read_to_string(&paths.tasks_file)
        .ok()
        .and_then(|t| serde_json::from_str::<Vec<ProcessingTask>>(t.trim_start_matches('\u{feff}')).ok())
        .unwrap_or_default()
}

pub fn save_tasks(paths: &StoragePaths, tasks: &[ProcessingTask]) -> Result<()> {
    let data = serde_json::to_vec(tasks)?;
    atomic_write_bytes(&paths.tasks_file, &data)
}

/// DPAPI secret encryption (Windows) with base64 encoding; passthrough on non-Windows.
pub fn protect_secret(plain: &str) -> String {
    if plain.is_empty() { return String::new(); }
    #[cfg(target_os = "windows")]
    {
        use base64::{engine::general_purpose::STANDARD, Engine};
        use windows_sys::Win32::Security::Cryptography::{CryptProtectData, CRYPT_INTEGER_BLOB};
        let bytes = plain.as_bytes();
        let in_blob = CRYPT_INTEGER_BLOB { cbData: bytes.len() as u32, pbData: bytes.as_ptr() as *mut u8 };
        let mut out_blob = CRYPT_INTEGER_BLOB { cbData: 0, pbData: std::ptr::null_mut() };
        let ok = unsafe { CryptProtectData(&in_blob, std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null(), 0, &mut out_blob) };
        if ok != 0 && !out_blob.pbData.is_null() {
            let enc = unsafe { std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize) };
            let encoded = format!("dpapi:{}", STANDARD.encode(enc));
            unsafe { windows_sys::Win32::Foundation::LocalFree(out_blob.pbData as *mut _); }
            return encoded;
        }
    }
    plain.to_string()
}

pub fn unprotect_secret(stored: &str) -> String {
    if let Some(b64) = stored.strip_prefix("dpapi:") {
        #[cfg(target_os = "windows")]
        {
            use base64::{engine::general_purpose::STANDARD, Engine};
            use windows_sys::Win32::Security::Cryptography::{CryptUnprotectData, CRYPT_INTEGER_BLOB};
            if let Ok(raw) = STANDARD.decode(b64) {
                let in_blob = CRYPT_INTEGER_BLOB { cbData: raw.len() as u32, pbData: raw.as_ptr() as *mut u8 };
                let mut out_blob = CRYPT_INTEGER_BLOB { cbData: 0, pbData: std::ptr::null_mut() };
                let ok = unsafe { CryptUnprotectData(&in_blob, std::ptr::null_mut(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null(), 0, &mut out_blob) };
                if ok != 0 && !out_blob.pbData.is_null() {
                    let dec = unsafe { std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize) };
                    let s = String::from_utf8_lossy(dec).to_string();
                    unsafe { windows_sys::Win32::Foundation::LocalFree(out_blob.pbData as *mut _); }
                    return s;
                }
            }
        }
        return String::new();
    }
    stored.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_migrate_from_901_json_and_persist() {
        let dir = std::env::temp_dir().join(format!("storm_settings_test_{}", rand::random::<u32>()));
        let paths = StoragePaths::resolve(Some(&dir));
        let legacy = r#"{"Version":"9.0.1","Language":"ru","AppTheme":"cyberpunk","CompressionLevel":22,"SkippedRuTrackerUpdates":{"0100123456780000":"1.0.6"}}"#;
        fs::write(&paths.settings_file, legacy).unwrap();
        let s = load_settings(&paths, None);
        assert_eq!(s.language, "ru");
        assert_eq!(s.app_theme, "cyberpunk");
        assert_eq!(s.compression_level, 22);
        assert_eq!(s.version, crate::models::APP_VERSION);
        assert_eq!(s.skipped_ru_tracker_updates.get("0100123456780000").map(|x| x.as_str()), Some("1.0.6"));
        save_settings(&paths, &s).unwrap();
        assert!(paths.settings_bak.exists());
        let _ = fs::remove_dir_all(&dir);
    }
}
