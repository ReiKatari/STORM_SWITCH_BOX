//! Persistent storage, settings migration, atomic writes, and Windows DPAPI secret protection.
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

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
    pub webview_dir: PathBuf,
}

pub fn is_dir_writable(dir: &Path) -> bool {
    if fs::create_dir_all(dir).is_err() {
        return false;
    }
    let probe = dir.join(format!(".storm_write_probe_{}", rand::random::<u32>()));
    match fs::write(&probe, b"ok") {
        Ok(()) => {
            let _ = fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

pub fn is_protected_program_files(dir: &Path) -> bool {
    #[cfg(target_os = "windows")]
    {
        let norm = dir
            .to_string_lossy()
            .replace('/', "\\")
            .trim_end_matches('\\')
            .to_ascii_lowercase();
        for env_k in ["ProgramFiles", "ProgramFiles(x86)", "ProgramW6432"] {
            if let Some(val) = std::env::var_os(env_k) {
                let pf = val
                    .to_string_lossy()
                    .replace('/', "\\")
                    .trim_end_matches('\\')
                    .to_ascii_lowercase();
                if !pf.is_empty() && (norm == pf || norm.starts_with(&format!("{pf}\\"))) {
                    return true;
                }
            }
        }
        if norm.ends_with("\\program files")
            || norm.contains("\\program files\\")
            || norm.ends_with("\\program files (x86)")
            || norm.contains("\\program files (x86)\\")
        {
            return true;
        }
    }
    let _ = dir;
    false
}

fn copy_dir_recursive_if_missing(src: &Path, dst: &Path) {
    if !src.is_dir() {
        return;
    }
    let _ = fs::create_dir_all(dst);
    let Ok(rd) = fs::read_dir(src) else { return; };
    for entry in rd.flatten() {
        let sp = entry.path();
        let dp = dst.join(entry.file_name());
        if sp.is_dir() {
            copy_dir_recursive_if_missing(&sp, &dp);
        } else if sp.is_file() && !dp.exists() {
            let _ = fs::copy(&sp, &dp);
        }
    }
}

pub fn migrate_legacy_local_dir(legacy_local: &Path, new_local: &Path) {
    if !legacy_local.is_dir() || legacy_local == new_local {
        return;
    }
    if new_local.join("ssb_native.settings.json").exists() {
        return;
    }
    let _ = fs::create_dir_all(new_local);
    for fname in [
        "ssb_native.settings.json",
        "ssb_native.settings.json.good.bak",
        "history.json",
        "rutracker_seeding_state.json",
    ] {
        let sp = legacy_local.join(fname);
        let dp = new_local.join(fname);
        if sp.is_file() && !dp.exists() {
            let _ = fs::copy(&sp, &dp);
        }
    }
    for dname in ["icons", "covers", "keys"] {
        copy_dir_recursive_if_missing(&legacy_local.join(dname), &new_local.join(dname));
    }
}

pub fn same_disk_path(a: &Path, b: &Path) -> bool {
    let ca = fs::canonicalize(a).ok();
    let cb = fs::canonicalize(b).ok();
    match (ca, cb) {
        (Some(pa), Some(pb)) => {
            #[cfg(target_os = "windows")]
            {
                pa.to_string_lossy().eq_ignore_ascii_case(&pb.to_string_lossy())
            }
            #[cfg(not(target_os = "windows"))]
            {
                pa == pb
            }
        }
        _ => {
            let na = a.to_string_lossy().replace('/', "\\");
            let nb = b.to_string_lossy().replace('/', "\\");
            #[cfg(target_os = "windows")]
            {
                na.eq_ignore_ascii_case(&nb)
            }
            #[cfg(not(target_os = "windows"))]
            {
                na == nb
            }
        }
    }
}

pub fn resolve_portable_mode(exe_dir: &Path) -> bool {
    let has_marker = exe_dir.join(".portable").exists() || exe_dir.join("portable.marker").exists();
    if !has_marker {
        return false;
    }
    if is_protected_program_files(exe_dir) {
        return false;
    }
    is_dir_writable(&exe_dir.join("data"))
}

pub fn resolve_webview_dir(local_dir: &Path) -> PathBuf {
    let wv_primary = local_dir.join("WebView2Rust");
    let eb_dir = wv_primary.join("EBWebView");
    // Probe both WebView2Rust and any pre-existing EBWebView subdir to catch Admin-ACL lockouts from elevated runs
    let primary_ok = is_dir_writable(&wv_primary) && (!eb_dir.exists() || is_dir_writable(&eb_dir));
    if primary_ok {
        wv_primary
    } else {
        let fallback = std::env::temp_dir().join("STORM_SWITCH_BOX_WebView2");
        let _ = fs::create_dir_all(&fallback);
        fallback
    }
}

impl StoragePaths {
    pub fn resolve(custom_data_dir: Option<&Path>) -> Self {
        #[allow(unused_mut)]
        let mut is_portable = false;
        let (local_dir, roaming_dir, downloads_dir) = if let Some(d) = custom_data_dir {
            (d.to_path_buf(), d.to_path_buf(), d.join("Downloads"))
        } else {
            #[cfg(target_os = "windows")]
            {
                let exe_dir = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf()));
                let use_portable = exe_dir.as_deref().map(resolve_portable_mode).unwrap_or(false);
                if use_portable {
                    is_portable = true;
                    let data = exe_dir.unwrap().join("data");
                    (data.clone(), data.clone(), data.join("Downloads"))
                } else {
                    let local_root = std::env::var_os("LOCALAPPDATA")
                        .map(PathBuf::from)
                        .unwrap_or_else(std::env::temp_dir);
                    let local = local_root.join("STORM SWITCH BOX");
                    let legacy_local = local_root.join("StormSwitchBox");
                    migrate_legacy_local_dir(&legacy_local, &local);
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

        let webview_dir = resolve_webview_dir(&local_dir);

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
            webview_dir,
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

pub fn replace_file_atomically(tmp_path: &Path, target_path: &Path) -> Result<()> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::Storage::FileSystem::{
            MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH,
        };
        let src_w: Vec<u16> = tmp_path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
        let dst_w: Vec<u16> = target_path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
        let ok = unsafe {
            MoveFileExW(
                src_w.as_ptr(),
                dst_w.as_ptr(),
                MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
            )
        };
        if ok != 0 {
            return Ok(());
        }
        // Fallback staging with .bak rollback if MoveFileExW fails (e.g. cross-device or sharing quirk)
        if !target_path.exists() {
            fs::rename(tmp_path, target_path)?;
            return Ok(());
        }
        let ext = target_path.extension().and_then(|e| e.to_str()).unwrap_or("bin");
        let bak_path = target_path.with_extension(format!("{ext}.storm_bak.{}", rand::random::<u32>()));
        fs::rename(target_path, &bak_path)?;
        match fs::rename(tmp_path, target_path) {
            Ok(()) => {
                let _ = fs::remove_file(&bak_path);
                Ok(())
            }
            Err(e) => {
                let _ = fs::rename(&bak_path, target_path);
                Err(e.into())
            }
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        fs::rename(tmp_path, target_path)?;
        Ok(())
    }
}

pub fn atomic_write_bytes(path: &Path, data: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension(format!("tmp.{}", rand::random::<u32>()));
    fs::write(&tmp, data)?;
    if let Err(e) = replace_file_atomically(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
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

pub fn map_win32_lang_id(lang_id: u16) -> String {
    let primary = lang_id & 0x03FF;
    match primary {
        0x07 => "de",
        0x09 => "en",
        0x0A => "es",
        0x0C => "fr",
        0x10 => "it",
        0x16 => "pt-BR",
        0x2A => "vi",
        0x23 => "be",
        0x19 => "ru",
        0x22 => "uk",
        0x20 => "ur",
        0x01 => "ar",
        0x39 => "hi",
        0x45 => "bn",
        0x11 => "ja",
        0x04 => "zh",
        _ => "en",
    }
    .to_string()
}

pub fn detect_os_language() -> String {
    static CACHED_OS_LANG: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    CACHED_OS_LANG.get_or_init(|| {
        #[cfg(target_os = "windows")]
        {
            use windows_sys::Win32::Globalization::{GetSystemDefaultUILanguage, GetUserDefaultUILanguage};
            let uid = unsafe { GetUserDefaultUILanguage() };
            if uid != 0 {
                let mapped = map_win32_lang_id(uid);
                if mapped != "en" || (uid & 0x03FF) == 0x09 {
                    return mapped;
                }
            }
            let sid = unsafe { GetSystemDefaultUILanguage() };
            if sid != 0 {
                return map_win32_lang_id(sid);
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
    }).clone()
}

pub fn normalize_theme_id(raw: &str) -> String {
    crate::models::normalize_theme_id(raw).to_string()
}

pub fn normalize_nav_structure(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "s1" | "s2" | "s3" | "s4" | "s5" => raw.trim().to_ascii_lowercase(),
        _ => "s1".to_string(),
    }
}

pub fn normalize_icon_pack(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "sculpted_toy_hd" => "sculpted_toy_hd".to_string(),
        "ultra_gloss_3d" => "ultra_gloss_3d".to_string(),
        "jewel_enamel_chrome" => "jewel_enamel_chrome".to_string(),
        "hyper_vector_25d" => "hyper_vector_25d".to_string(),
        "studio_cel_vivid" => "studio_cel_vivid".to_string(),
        "anodized_neon_precision" => "anodized_neon_precision".to_string(),
        "crisp_optical_glass" => "crisp_optical_glass".to_string(),
        "vivid_porcelain_3d" => "vivid_porcelain_3d".to_string(),
        "premium_ink_vivid" => "premium_ink_vivid".to_string(),
        "luxe_electro_3d" => "luxe_electro_3d".to_string(),
        _ => "sculpted_toy_hd".to_string(),
    }
}

pub fn normalize_layout_view(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "flagship" => "flagship".to_string(),
        "compact" => "compact".to_string(),
        "minimal" => "minimal".to_string(),
        "cybergrid" => "cybergrid".to_string(),
        _ => "flagship".to_string(),
    }
}

pub fn normalize_accent_id(raw: &str) -> String {
    let low = raw.trim().to_ascii_lowercase();
    match low.as_str() {
        "violet" | "default" | "#8b5cf6" => "violet",
        "cyan" | "#06b6d4" => "cyan",
        "electric blue" | "blue" | "#3b82f6" => "blue",
        "royal indigo" | "indigo" | "#6366f1" => "indigo",
        "teal mint" | "teal" | "#14b8a6" => "teal",
        "emerald green" | "emerald" | "#10b981" => "emerald",
        "neon lime" | "lime" | "#84cc16" => "lime",
        "amber gold" | "amber" | "#f59e0b" => "amber",
        "solar orange" | "orange" | "#f97316" => "orange",
        "crimson red" | "crimson" | "#ef4444" | "#dc2626" => "crimson",
        "rose pink" | "rose" | "#f43f5e" => "rose",
        "magenta fuchsia" | "magenta" | "pink" | "#ec4899" => "pink",
        "platinum silver" | "platinum" | "silver" | "gold" | "#e2e8f0" | "#d4af37" => {
            if low == "gold" || low == "#d4af37" { "gold" } else { "platinum" }
        }
        _ => "violet",
    }
    .to_string()
}

fn normalize_legacy_901_json(mut val: serde_json::Value) -> serde_json::Value {
    let Some(obj) = val.as_object_mut() else { return val; };
    // Renamed field aliases from 9.0.1 C# AppSettings
    let renames = [
        ("AppVersion", "Version"),
        ("Switch2DefaultFormat", "Switch2OutputFormat"),
        ("Switch2ZstdRomFsHandling", "Switch2ZstdRomfs"),
        ("RuTrackerAutoBuildTaskV2", "RuTrackerAutoBuildTask"),
        ("RuTrackerAutoHeadroomReserveMbPerSec", "RuTrackerReserveMbps"),
    ];
    for (old_k, new_k) in renames {
        if !obj.contains_key(new_k) {
            if let Some(v) = obj.remove(old_k) {
                obj.insert(new_k.to_string(), v);
            }
        }
    }
    // Preserve RuTrackerGlobalSpeedLimitMbPerSec as f64 (MB/s) and seed RuTrackerMaxDownloadMbps (Mbps = MB/s * 8) if absent
    if let Some(mb_f) = obj.get("RuTrackerGlobalSpeedLimitMbPerSec").and_then(|v| v.as_f64()) {
        if !obj.contains_key("RuTrackerMaxDownloadMbps") {
            obj.insert("RuTrackerMaxDownloadMbps".into(), serde_json::json!((mb_f * 8.0).round() as i32));
        }
    }
    if let Some(ws) = obj.get("WindowState").and_then(|v| v.as_str()) {
        if !obj.contains_key("WindowMaximized") {
            obj.insert("WindowMaximized".into(), serde_json::Value::Bool(ws.eq_ignore_ascii_case("Maximized")));
        }
    }
    // Integer enum migrations from 9.0.1
    if let Some(n) = obj.get("MultiContentBuildMode").and_then(|v| v.as_i64()) {
        let s = match n { 1 => "HardPatch", 2 => "MultiContent", _ => "Smart" };
        obj.insert("MultiContentBuildMode".into(), serde_json::Value::String(s.into()));
    }
    for k in ["WatchFolderActionSwitch", "WatchFolderAction3ds"] {
        if let Some(n) = obj.get(k).and_then(|v| v.as_i64()) {
            let s = match n { 1 => "multi", 2 => "update", _ => "convert" };
            obj.insert(k.into(), serde_json::Value::String(s.into()));
        }
    }
    if let Some(n) = obj.get("WatchFolderFormatSwitch").and_then(|v| v.as_i64()) {
        let s = match n { 1 => "nsp", 2 => "xcz", 3 => "xci", _ => "nsz" };
        obj.insert("WatchFolderFormatSwitch".into(), serde_json::Value::String(s.into()));
    }
    if let Some(n) = obj.get("WatchFolderFormat3ds").and_then(|v| v.as_i64()) {
        let s = match n { 1 => "zcxi", 2 => "zcia", 3 => "cci", 4 => "cia", 5 => "3dsx", _ => "zcci" };
        obj.insert("WatchFolderFormat3ds".into(), serde_json::Value::String(s.into()));
    }
    // Float -> i32 for LogPanelHeight
    if let Some(f) = obj.get("LogPanelHeight").and_then(|v| v.as_f64()) {
        obj.insert("LogPanelHeight".into(), serde_json::json!(f.round() as i32));
    }
    // Float -> i32 for RuTrackerMaxDownloadMbps if needed
    if let Some(f) = obj.get("RuTrackerMaxDownloadMbps").and_then(|v| v.as_f64()) {
        obj.insert("RuTrackerMaxDownloadMbps".into(), serde_json::json!(f.round() as i32));
    }
    // Object -> "Version:DlcCount" string in SkippedRuTrackerUpdates
    if let Some(sk) = obj.get_mut("SkippedRuTrackerUpdates").and_then(|v| v.as_object_mut()) {
        for (_, entry) in sk.iter_mut() {
            if let Some(eo) = entry.as_object() {
                let ver = eo.get("Version").and_then(|x| x.as_str()).unwrap_or("");
                let dlc = eo.get("DlcCount").and_then(|x| x.as_u64()).unwrap_or(0);
                *entry = serde_json::Value::String(format!("{ver}:{dlc}"));
            } else if let Some(s) = entry.as_str() {
                if s.contains('|') {
                    *entry = serde_json::Value::String(s.replace('|', ":"));
                }
            }
        }
    }
    // Theme & Accent normalization
    if let Some(t) = obj.get("AppTheme").and_then(|v| v.as_str()).map(normalize_theme_id) {
        obj.insert("AppTheme".into(), serde_json::Value::String(t));
    }
    if let Some(a) = obj.get("AccentColorTheme").and_then(|v| v.as_str()).map(normalize_accent_id) {
        obj.insert("AccentColorTheme".into(), serde_json::Value::String(a));
    }
    if let Some(f) = obj.get("AppFont").and_then(|v| v.as_str()) {
        if f.eq_ignore_ascii_case("Century Gothic") {
            obj.insert("AppFont".into(), serde_json::Value::String("century".into()));
        }
    }
    val
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EcosystemProfile {
    #[serde(default)]
    pub theme: String,
    #[serde(default)]
    pub accent: String,
    #[serde(default)]
    pub font: String,
    #[serde(default)]
    pub language: String,
    #[serde(default)]
    pub scale: String,
    #[serde(default)]
    pub ui_scale: String,
    #[serde(default)]
    pub nav_structure: String,
    #[serde(default)]
    pub icon_pack: String,
    #[serde(default)]
    pub layout_view: String,
    #[serde(default)]
    pub icon_only_nav: Option<bool>,
    #[serde(default)]
    pub reduced_motion: Option<bool>,
    #[serde(default)]
    pub design_system_version: String,
    #[serde(default)]
    pub change_source: String,
    #[serde(default)]
    pub appearance_rev: u64,
    #[serde(default)]
    pub source_app: String,
    #[serde(default)]
    pub updated_by: String,
    #[serde(default)]
    pub updated_at: String,
    #[serde(default)]
    pub appearance_changed_at: String,
}

pub fn ecosystem_profile_path() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("APPDATA").map(|p| PathBuf::from(p).join("STORM").join("ecosystem_profile.json"))
    }
    #[cfg(not(target_os = "windows"))]
    {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(|p| PathBuf::from(p).join("STORM").join("ecosystem_profile.json"))
            .or_else(|| std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".config").join("STORM").join("ecosystem_profile.json")))
    }
}

pub fn is_isolated_storage(paths: &StoragePaths) -> bool {
    if paths.is_portable {
        return true;
    }
    let tmp = std::env::temp_dir();
    paths.local_dir.starts_with(&tmp)
}

#[cfg(test)]
fn is_isolated_temp_storage(paths: &StoragePaths) -> bool {
    is_isolated_storage(paths)
}

pub fn normalize_font_id(raw: &str) -> String {
    let low = raw.trim().to_ascii_lowercase();
    match low.as_str() {
        "century gothic" | "century" => "century",
        "inter" | "inter variable" => "inter",
        "plus jakarta sans" | "jakarta" | "segoe" | "segoe ui" => "jakarta",
        "geist" | "geist sans" | "roboto" => "geist",
        "manrope" => "manrope",
        "outfit" => "outfit",
        "montserrat" | "geologica" => "montserrat",
        "rubik" | "comfortaa" => "rubik",
        "orbitron" | "rajdhani" => "orbitron",
        "jetbrains mono" | "jetbrains" => "jetbrains",
        "fira code" | "firacode" | "cascadia code" | "system ui" | "system" => "firacode",
        _ => "century",
    }
    .to_string()
}

fn font_id_to_display(id: &str) -> &'static str {
    match id {
        "century" => "Century Gothic",
        "inter" => "Inter Variable",
        "jakarta" => "Plus Jakarta Sans",
        "geist" => "Geist Sans",
        "manrope" => "Manrope",
        "outfit" => "Outfit",
        "montserrat" => "Montserrat",
        "rubik" => "Rubik",
        "orbitron" | "rajdhani" => "Orbitron",
        "jetbrains" => "JetBrains Mono",
        "firacode" | "system" => "Fira Code",
        _ => "Century Gothic",
    }
}

pub fn apply_ecosystem_profile_value(settings: &mut AppSettings, val: &serde_json::Value) -> bool {
    let Some(obj) = val.as_object() else {
        return false;
    };
    let change_source = obj.get("change_source").and_then(|v| v.as_str()).unwrap_or("");
    if change_source != "user_appearance" {
        return false;
    }
    if let Some(theme) = obj.get("theme").and_then(|v| v.as_str()).filter(|s| !s.trim().is_empty()) {
        settings.app_theme = normalize_theme_id(theme);
    }
    if let Some(accent) = obj.get("accent").and_then(|v| v.as_str()).filter(|s| !s.trim().is_empty()) {
        settings.accent_color_theme = normalize_accent_id(accent);
    }
    if let Some(font) = obj.get("font").and_then(|v| v.as_str()).filter(|s| !s.trim().is_empty()) {
        settings.app_font = normalize_font_id(font);
    }
    if let Some(lang) = obj.get("language").and_then(|v| v.as_str()).filter(|s| !s.trim().is_empty()) {
        settings.language = if lang.eq_ignore_ascii_case("auto") {
            "auto".to_string()
        } else {
            normalize_os_lang(lang)
        };
    }
    let scale_str = obj
        .get("scale")
        .or_else(|| obj.get("ui_scale"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .unwrap_or("");
    if matches!(scale_str, "auto" | "90" | "100" | "110" | "125") {
        settings.ui_scale = scale_str.to_string();
    }
    if let Some(ns) = obj.get("nav_structure").and_then(|v| v.as_str()).filter(|s| !s.trim().is_empty()) {
        settings.nav_structure = normalize_nav_structure(ns);
    }
    if let Some(ip) = obj.get("icon_pack").and_then(|v| v.as_str()).filter(|s| !s.trim().is_empty()) {
        settings.icon_pack = normalize_icon_pack(ip);
    }
    if let Some(lv) = obj.get("layout_view").and_then(|v| v.as_str()).filter(|s| !s.trim().is_empty()) {
        settings.layout_view = normalize_layout_view(lv);
    }
    if let Some(ion) = obj.get("icon_only_nav").and_then(|v| v.as_bool()) {
        settings.icon_only_nav = ion;
    }
    if let Some(rm) = obj.get("reduced_motion").and_then(|v| v.as_bool()) {
        settings.reduced_motion = rm;
    }
    if let Some(fg) = obj.get("frosted_glass").and_then(|v| v.as_bool()) {
        settings.frosted_glass = fg;
    }
    if let Some(od) = obj.get("optical_dot_grid").and_then(|v| v.as_bool()) {
        settings.optical_dot_grid = od;
    }
    if let Some(gb) = obj.get("glass_blur").and_then(|v| v.as_i64()) {
        settings.glass_blur = (gb as i32).clamp(0, 28);
    }
    true
}

pub fn apply_ecosystem_profile_from(settings: &mut AppSettings, profile_path: &Path) -> bool {
    if !settings.sync_ecosystem_profile || !profile_path.is_file() {
        return false;
    }
    let Ok(txt) = fs::read_to_string(profile_path) else { return false; };
    let Ok(val) = serde_json::from_str::<serde_json::Value>(txt.trim_start_matches('\u{feff}')) else {
        return false;
    };
    apply_ecosystem_profile_value(settings, &val)
}

fn apply_ecosystem_profile_on_startup(
    settings: &mut AppSettings,
    profile_path: &Path,
    local_settings_missing: bool,
    local_mtime: Option<SystemTime>,
) -> bool {
    if !settings.sync_ecosystem_profile || !profile_path.is_file() {
        return false;
    }
    if !local_settings_missing {
        let eco_mtime = fs::metadata(profile_path).and_then(|m| m.modified()).ok();
        match (eco_mtime, local_mtime) {
            (Some(em), Some(lm)) if em > lm => {}
            _ => return false,
        }
    }
    apply_ecosystem_profile_from(settings, profile_path)
}

pub fn read_ecosystem_profile_if_user_changed(last_rev: &mut u64, self_app: &str) -> Option<serde_json::Value> {
    let ep = ecosystem_profile_path()?;
    read_ecosystem_profile_from_path_if_user_changed(&ep, last_rev, self_app)
}

pub fn read_ecosystem_profile_from_path_if_user_changed(
    profile_path: &Path,
    last_rev: &mut u64,
    self_app: &str,
) -> Option<serde_json::Value> {
    if !profile_path.is_file() {
        return None;
    }
    let txt = fs::read_to_string(profile_path).ok()?;
    let val: serde_json::Value = serde_json::from_str(txt.trim_start_matches('\u{feff}')).ok()?;
    let obj = val.as_object()?;
    if obj.get("change_source").and_then(|v| v.as_str()) != Some("user_appearance") {
        return None;
    }
    let rev = obj.get("appearance_rev").and_then(|v| v.as_u64()).unwrap_or(0);
    if rev <= *last_rev {
        return None;
    }
    *last_rev = rev;
    let src_app = obj
        .get("source_app")
        .or_else(|| obj.get("updated_by"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    if !self_app.is_empty() && src_app.eq_ignore_ascii_case(self_app) {
        return None;
    }
    Some(val)
}

pub fn write_ecosystem_profile_to(settings: &AppSettings, profile_path: &Path) -> Result<()> {
    if !settings.sync_ecosystem_profile {
        return Ok(());
    }
    // Non-destructive JSON merge: preserve unknown keys written by sibling STORM apps
    let mut map = fs::read_to_string(profile_path)
        .ok()
        .and_then(|txt| serde_json::from_str::<serde_json::Value>(txt.trim_start_matches('\u{feff}')).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default();

    let prev_rev = map.get("appearance_rev").and_then(|v| v.as_u64()).unwrap_or(0);
    let now_rfc3339 = chrono::Utc::now().to_rfc3339();
    let lang = if settings.language.eq_ignore_ascii_case("auto") || settings.language.trim().is_empty() {
        "auto".to_string()
    } else {
        normalize_os_lang(&settings.language)
    };

    map.insert("theme".into(), serde_json::Value::String(normalize_theme_id(&settings.app_theme)));
    map.insert("accent".into(), serde_json::Value::String(normalize_accent_id(&settings.accent_color_theme)));
    map.insert("font".into(), serde_json::Value::String(font_id_to_display(&normalize_font_id(&settings.app_font)).to_string()));
    map.insert("language".into(), serde_json::Value::String(lang));
    map.insert("scale".into(), serde_json::Value::String(settings.ui_scale.clone()));
    map.insert("ui_scale".into(), serde_json::Value::String(settings.ui_scale.clone()));
    map.insert("nav_structure".into(), serde_json::Value::String(normalize_nav_structure(&settings.nav_structure)));
    map.insert("icon_pack".into(), serde_json::Value::String(normalize_icon_pack(&settings.icon_pack)));
    map.insert("layout_view".into(), serde_json::Value::String(normalize_layout_view(&settings.layout_view)));
    map.insert("icon_only_nav".into(), serde_json::Value::Bool(settings.icon_only_nav));
    map.insert("reduced_motion".into(), serde_json::Value::Bool(settings.reduced_motion));
    map.insert("frosted_glass".into(), serde_json::Value::Bool(settings.frosted_glass));
    map.insert("optical_dot_grid".into(), serde_json::Value::Bool(settings.optical_dot_grid));
    map.insert("glass_blur".into(), serde_json::json!(settings.glass_blur.clamp(0, 28)));
    map.insert("approved_preset".into(), serde_json::Value::String("STORM PRISM".to_string()));
    map.insert("design_system_version".into(), serde_json::Value::String("5.0.0".to_string()));
    map.insert("change_source".into(), serde_json::Value::String("user_appearance".to_string()));
    map.insert("appearance_rev".into(), serde_json::json!(prev_rev.saturating_add(1)));
    map.insert("source_app".into(), serde_json::Value::String("STORM SWITCH BOX".to_string()));
    map.insert("updated_by".into(), serde_json::Value::String("STORM SWITCH BOX".to_string()));
    map.insert("updated_at".into(), serde_json::Value::String(now_rfc3339.clone()));
    map.insert("appearance_changed_at".into(), serde_json::Value::String(now_rfc3339));

    let bytes = serde_json::to_vec_pretty(&serde_json::Value::Object(map))?;
    atomic_write_bytes(profile_path, &bytes)
}

fn is_encrypted_secret_blob(stored: &str) -> bool {
    stored.starts_with("dpapi:")
        || stored.starts_with("aks:")
        || stored.starts_with("lks:")
        || stored.starts_with("lkm:")
        || stored.starts_with("lkc:")
}

fn version_is_before_10_9(ver: &str) -> bool {
    let clean = ver.trim().trim_start_matches(['v', 'V']);
    if clean.is_empty() {
        return true;
    }
    let mut parts = clean.split('.').map(|p| p.parse::<u32>().unwrap_or(0));
    let maj = parts.next().unwrap_or(0);
    let min = parts.next().unwrap_or(0);
    let pat = parts.next().unwrap_or(0);
    (maj, min, pat) < (10, 9, 0)
}

pub fn load_settings(paths: &StoragePaths, fallback_lang: Option<&str>) -> AppSettings {
    #[allow(unused_mut)]
    let mut cands = vec![paths.settings_file.clone(), paths.settings_bak.clone()];
    #[cfg(target_os = "windows")]
    let primary_exists = paths.settings_file.is_file();
    #[cfg(target_os = "windows")]
    if !is_isolated_storage(paths) && !primary_exists {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(d) = exe.parent() {
                let beside = d.join("ssb_native.settings.json");
                if beside != paths.settings_file { cands.push(beside); }
            }
        }
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            let legacy_local = PathBuf::from(local).join("StormSwitchBox").join("ssb_native.settings.json");
            if legacy_local != paths.settings_file { cands.push(legacy_local); }
        }
        if let Ok(app) = std::env::var("APPDATA") {
            let legacy_roam = PathBuf::from(app).join("STORM SWITCH BOX").join("settings.json");
            if legacy_roam != paths.settings_file { cands.push(legacy_roam); }
        }
    }
    for cand in cands {
        if let Ok(text) = fs::read_to_string(&cand) {
            let clean = text.trim_start_matches('\u{feff}');
            if let Ok(raw_val) = serde_json::from_str::<serde_json::Value>(clean) {
                let schema_ver = raw_val
                    .get("SchemaVersion")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0) as u32;
                let raw_ver = raw_val
                    .get("Version")
                    .or_else(|| raw_val.get("version"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let norm = if schema_ver >= 11 {
                    raw_val
                } else {
                    normalize_legacy_901_json(raw_val)
                };
                if let Ok(mut s) = serde_json::from_value::<AppSettings>(norm) {
                    if schema_ver < 11 && version_is_before_10_9(&raw_ver) {
                        s.ru_tracker_delete_source_on_success = false;
                    }
                    s.schema_version = 11;
                    s.app_theme = normalize_theme_id(&s.app_theme);
                    s.app_font = normalize_font_id(&s.app_font);
                    s.nav_structure = normalize_nav_structure(&s.nav_structure);
                    s.icon_pack = normalize_icon_pack(&s.icon_pack);
                    s.layout_view = normalize_layout_view(&s.layout_view);
                    s.version = crate::models::APP_VERSION.to_string();
                    if s.language.trim().is_empty() || s.language.eq_ignore_ascii_case("auto") {
                        s.language = "auto".to_string();
                    } else {
                        s.language = normalize_os_lang(&s.language);
                    }
                    if s.ru_tracker_download_folder.is_empty() {
                        s.ru_tracker_download_folder = paths.downloads_dir.to_string_lossy().to_string();
                    }
                    // Upgrade any legacy plaintext secrets to platform-encrypted blobs on load
                    let mut reencrypted = false;
                    if !s.ru_tracker_cookie.is_empty() && !is_encrypted_secret_blob(&s.ru_tracker_cookie) {
                        if let Ok(enc) = try_protect_secret(&s.ru_tracker_cookie) {
                            if !enc.is_empty() {
                                s.ru_tracker_cookie = enc;
                                reencrypted = true;
                            }
                        }
                    }
                    if !s.ru_tracker_cf_clearance.is_empty() && !is_encrypted_secret_blob(&s.ru_tracker_cf_clearance) {
                        if let Ok(enc) = try_protect_secret(&s.ru_tracker_cf_clearance) {
                            if !enc.is_empty() {
                                s.ru_tracker_cf_clearance = enc;
                                reencrypted = true;
                            }
                        }
                    }
                    if reencrypted {
                        let _ = save_settings_local_only(paths, &s);
                    }
                    let local_mtime = fs::metadata(&cand).and_then(|m| m.modified()).ok();
                    if !is_isolated_storage(paths) {
                        if let Some(ep) = ecosystem_profile_path() {
                            let _ = apply_ecosystem_profile_on_startup(&mut s, &ep, false, local_mtime);
                        }
                    }
                    s.glass_blur = s.glass_blur.clamp(0, 28);
                    return s;
                }
            }
        }
    }
    let mut def = AppSettings::default();
    def.language = fallback_lang.map(normalize_os_lang).unwrap_or_else(|| "auto".to_string());
    def.ru_tracker_download_folder = paths.downloads_dir.to_string_lossy().to_string();
    if !is_isolated_storage(paths) {
        if let Some(ep) = ecosystem_profile_path() {
            let _ = apply_ecosystem_profile_on_startup(&mut def, &ep, true, None);
        }
    }
    def
}

fn settings_bytes_parse_valid(bytes: &[u8]) -> bool {
    let Ok(text) = std::str::from_utf8(bytes) else { return false; };
    let clean = text.trim_start_matches('\u{feff}');
    let Ok(raw_val) = serde_json::from_str::<serde_json::Value>(clean) else { return false; };
    let norm = normalize_legacy_901_json(raw_val);
    serde_json::from_value::<AppSettings>(norm).is_ok()
}

/// Saves local `ssb_native.settings.json` + `.good.bak` ONLY; NEVER touches `ecosystem_profile.json`.
pub fn save_settings_local_only(paths: &StoragePaths, settings: &AppSettings) -> Result<()> {
    let mut cloned = settings.clone();
    cloned.app_theme = normalize_theme_id(&cloned.app_theme);
    cloned.nav_structure = normalize_nav_structure(&cloned.nav_structure);
    cloned.icon_pack = normalize_icon_pack(&cloned.icon_pack);
    cloned.layout_view = normalize_layout_view(&cloned.layout_view);
    cloned.version = crate::models::APP_VERSION.to_string();
    let json = serde_json::to_vec_pretty(&cloned)?;
    if !settings_bytes_parse_valid(&json) {
        anyhow::bail!("Serialized settings failed JSON validation");
    }
    if paths.settings_file.exists() {
        if let Ok(existing_bytes) = fs::read(&paths.settings_file) {
            if settings_bytes_parse_valid(&existing_bytes) {
                let _ = atomic_write_bytes(&paths.settings_bak, &existing_bytes);
            }
        }
    }
    atomic_write_bytes(&paths.settings_file, &json)?;
    if !paths.settings_bak.exists() {
        let _ = atomic_write_bytes(&paths.settings_bak, &json);
    }
    Ok(())
}

/// Saves local settings AND explicitly updates shared `%APPDATA%\STORM\ecosystem_profile.json`
/// ONLY when `!is_isolated_storage(paths) && settings.sync_ecosystem_profile`.
pub fn save_settings_and_sync_ecosystem(paths: &StoragePaths, settings: &AppSettings) -> Result<()> {
    save_settings_local_only(paths, settings)?;
    if settings.sync_ecosystem_profile && !is_isolated_storage(paths) {
        if let Some(ep) = ecosystem_profile_path() {
            let _ = write_ecosystem_profile_to(settings, &ep);
        }
    }
    Ok(())
}

/// Delegates to `save_settings_local_only` so incidental callers (resize, folder picks, etc.)
/// can NEVER silently overwrite `%APPDATA%\STORM\ecosystem_profile.json` (DEF-013).
pub fn save_settings(paths: &StoragePaths, settings: &AppSettings) -> Result<()> {
    save_settings_local_only(paths, settings)
}

pub fn load_history(paths: &StoragePaths) -> Vec<HistoryEntry> {
    fs::read_to_string(&paths.history_file)
        .ok()
        .and_then(|t| serde_json::from_str::<Vec<HistoryEntry>>(t.trim_start_matches('\u{feff}')).ok())
        .unwrap_or_default()
}

pub fn save_history(paths: &StoragePaths, entries: &[HistoryEntry]) -> Result<()> {
    const MAX_LOG_BYTES: usize = 16 * 1024;
    let slice = if entries.len() > 2000 { &entries[entries.len() - 2000..] } else { entries };
    let capped: Vec<HistoryEntry> = slice
        .iter()
        .map(|h| {
            let mut c = h.clone();
            if c.logs.len() > MAX_LOG_BYTES {
                let mut start = c.logs.len() - MAX_LOG_BYTES;
                while start < c.logs.len() && !c.logs.is_char_boundary(start) {
                    start += 1;
                }
                c.logs = c.logs[start..].to_string();
            }
            c.has_log = !c.logs.is_empty();
            c
        })
        .collect();
    let data = serde_json::to_vec(&capped)?;
    atomic_write_bytes(&paths.history_file, &data)
}

pub fn load_tasks(paths: &StoragePaths) -> Vec<ProcessingTask> {
    let mut tasks = fs::read_to_string(&paths.tasks_file)
        .ok()
        .and_then(|t| serde_json::from_str::<Vec<ProcessingTask>>(t.trim_start_matches('\u{feff}')).ok())
        .unwrap_or_default();
    for t in &mut tasks {
        if t.status == "running" {
            t.status = "pending".to_string();
            t.progress = 0.0;
            t.speed_bps = 0;
            t.eta_secs = 0;
            t.logs.clear();
        }
    }
    tasks
}

pub fn save_tasks(paths: &StoragePaths, tasks: &[ProcessingTask]) -> Result<()> {
    let data = serde_json::to_vec(tasks)?;
    atomic_write_bytes(&paths.tasks_file, &data)
}

/// Fail-closed DPAPI secret encryption (Windows) or AndroidKeyStore AES-GCM (Android).
/// Returns `Err` if platform encryption fails so callers can preserve existing secrets instead of wiping them.
pub fn try_protect_secret(plain: &str) -> Result<String> {
    if plain.is_empty() {
        return Ok(String::new());
    }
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
            return Ok(encoded);
        }
        anyhow::bail!("Windows DPAPI CryptProtectData failed: {}", std::io::Error::last_os_error());
    }
    #[cfg(target_os = "android")]
    {
        if let Some(enc) = crate::android::android_protect_secret(plain) {
            if !enc.is_empty() {
                return Ok(enc);
            }
        }
        anyhow::bail!("AndroidKeyStore secret encryption failed");
    }
    #[cfg(not(any(target_os = "windows", target_os = "android")))]
    {
        let _ = plain;
        anyhow::bail!("Platform secret encryption unavailable on this target")
    }
}

/// Convenience wrapper returning empty string on failure for backward compatibility.
pub fn protect_secret(plain: &str) -> String {
    try_protect_secret(plain).unwrap_or_default()
}

pub fn unprotect_secret(stored: &str) -> String {
    if stored.is_empty() { return String::new(); }
    if let Some(_b64) = stored.strip_prefix("dpapi:") {
        #[cfg(target_os = "windows")]
        {
            use base64::{engine::general_purpose::STANDARD, Engine};
            use windows_sys::Win32::Security::Cryptography::{CryptUnprotectData, CRYPT_INTEGER_BLOB};
            if let Ok(raw) = STANDARD.decode(_b64) {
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
    #[cfg(target_os = "android")]
    {
        if let Some(dec) = crate::android::android_unprotect_secret(stored) {
            return dec;
        }
        if stored.starts_with("aks:")
            || stored.starts_with("lks:")
            || stored.starts_with("lkm:")
            || stored.starts_with("lkc:")
        {
            return String::new();
        }
    }
    #[cfg(not(target_os = "android"))]
    if stored.starts_with("aks:")
        || stored.starts_with("lks:")
        || stored.starts_with("lkm:")
        || stored.starts_with("lkc:")
    {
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
        let legacy = r##"{
            "AppVersion":"9.0.1",
            "Language":"ru",
            "AppTheme":"STORM MIDNIGHT",
            "AccentColorTheme":"#8B5CF6",
            "WindowState":"Maximized",
            "MultiContentBuildMode":2,
            "WatchFolderActionSwitch":1,
            "WatchFolderFormatSwitch":0,
            "WatchFolderAction3ds":0,
            "WatchFolderFormat3ds":2,
            "LogPanelHeight":145.5,
            "CompressionLevel":22,
            "Switch2DefaultFormat":"nsz",
            "RuTrackerAutoBuildTaskV2":true,
            "RuTrackerGlobalSpeedLimitMbPerSec":12.0,
            "SkippedRuTrackerUpdates":{"0100123456780000":{"Version":"1.0.6","DlcCount":5}}
        }"##;
        fs::write(&paths.settings_file, legacy).unwrap();
        let s = load_settings(&paths, None);
        assert_eq!(s.language, "ru");
        assert_eq!(s.app_theme, "midnight");
        assert_eq!(s.accent_color_theme, "violet");
        assert!(s.window_maximized);
        assert_eq!(s.multi_content_build_mode, "MultiContent");
        assert_eq!(s.watch_folder_action_switch, "multi");
        assert_eq!(s.watch_folder_format_switch, "nsz");
        assert_eq!(s.watch_folder_format3ds, "zcia");
        assert_eq!(s.log_panel_height, 146);
        assert!((s.ru_tracker_global_speed_limit_mb_per_sec - 12.0).abs() < 0.001);
        assert_eq!(s.ru_tracker_max_download_mbps, 96);
        assert!(s.ru_tracker_auto_build_task);
        assert_eq!(s.compression_level, 22);
        assert_eq!(s.version, crate::models::APP_VERSION);
        assert_eq!(s.skipped_ru_tracker_updates.get("0100123456780000").map(|x| x.as_str()), Some("1.0.6:5"));
        save_settings(&paths, &s).unwrap();
        assert!(paths.settings_bak.exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn program_files_never_uses_portable_mode() {
        assert!(is_protected_program_files(Path::new(r"C:\Program Files\STORM SWITCH BOX")));
        assert!(!resolve_portable_mode(Path::new(r"C:\Program Files\STORM SWITCH BOX")));
    }

    #[test]
    fn legacy_local_dir_migrates_once_without_overwriting() {
        let base = std::env::temp_dir().join(format!("storm_mig_test_{}", rand::random::<u32>()));
        let old_d = base.join("StormSwitchBox");
        let new_d = base.join("STORM SWITCH BOX");
        fs::create_dir_all(old_d.join("keys")).unwrap();
        fs::write(old_d.join("ssb_native.settings.json"), r#"{"Language":"de"}"#).unwrap();
        fs::write(old_d.join("keys").join("prod.keys"), "header_key = 00\n").unwrap();
        migrate_legacy_local_dir(&old_d, &new_d);
        assert!(new_d.join("ssb_native.settings.json").is_file());
        assert!(new_d.join("keys").join("prod.keys").is_file());
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn same_disk_path_detects_case_insensitive_match() {
        let dir = std::env::temp_dir().join(format!("storm_same_test_{}", rand::random::<u32>()));
        fs::create_dir_all(&dir).unwrap();
        let f = dir.join("Game.nsp");
        fs::write(&f, b"data").unwrap();
        assert!(same_disk_path(&f, &f));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn save_settings_preserves_good_bak_when_existing_corrupt_and_load_tasks_resets_running() {
        let dir = std::env::temp_dir().join(format!("storm_bak_tasks_{}", rand::random::<u32>()));
        let paths = StoragePaths::resolve(Some(&dir));
        let mut s = AppSettings::default();
        s.language = "ru".into();
        save_settings(&paths, &s).unwrap();
        let good_bak_before = fs::read_to_string(&paths.settings_bak).unwrap();
        assert!(good_bak_before.contains("\"ru\""));

        fs::write(&paths.settings_file, b"{broken json").unwrap();
        s.language = "en".into();
        save_settings(&paths, &s).unwrap();
        let good_bak_after = fs::read_to_string(&paths.settings_bak).unwrap();
        assert!(settings_bytes_parse_valid(good_bak_after.as_bytes()));
        assert!(good_bak_after.contains("\"ru\""));

        let tasks = vec![
            ProcessingTask {
                id: "t1".into(),
                status: "running".into(),
                progress: 42.5,
                speed_bps: 1000,
                eta_secs: 9,
                logs: "mid-run".into(),
                ..Default::default()
            },
            ProcessingTask {
                id: "t2".into(),
                status: "completed".into(),
                progress: 100.0,
                ..Default::default()
            },
        ];
        save_tasks(&paths, &tasks).unwrap();
        let loaded = load_tasks(&paths);
        assert_eq!(loaded[0].status, "pending");
        assert_eq!(loaded[0].progress, 0.0);
        assert_eq!(loaded[0].speed_bps, 0);
        assert_eq!(loaded[0].eta_secs, 0);
        assert!(loaded[0].logs.is_empty());
        assert_eq!(loaded[1].status, "completed");
        assert_eq!(loaded[1].progress, 100.0);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn ecosystem_profile_roundtrip_contains_zero_secrets() {
        let dir = std::env::temp_dir().join(format!("storm_eco_prof_{}", rand::random::<u32>()));
        let prof_path = dir.join("ecosystem_profile.json");
        let mut s = AppSettings::default();
        s.app_theme = "day".into();
        s.accent_color_theme = "cyan".into();
        s.app_font = "century".into();
        s.language = "ru".into();
        s.ui_scale = "110".into();
        s.ru_tracker_cookie = "bb_session=SUPER_SECRET_TOKEN".into();
        s.ru_tracker_cf_clearance = "cf_clearance=SECRET_CF".into();
        write_ecosystem_profile_to(&s, &prof_path).unwrap();
        let raw = fs::read_to_string(&prof_path).unwrap();
        assert!(!raw.contains("SUPER_SECRET_TOKEN"));
        assert!(!raw.contains("SECRET_CF"));
        assert!(raw.contains(r#""design_system_version": "5.0.0""#));
        assert!(raw.contains(r#""approved_preset": "STORM PRISM""#));
        assert!(raw.contains(r#""change_source": "user_appearance""#));
        assert!(raw.contains(r#""appearance_rev": 1"#));
        assert!(raw.contains("Century Gothic"));

        // Non-destructive merge preserves sibling app keys and increments appearance_rev
        let mut parsed: serde_json::Value = serde_json::from_str(&raw).unwrap();
        parsed.as_object_mut().unwrap().insert("sibling_custom_key".into(), serde_json::json!("keep_me"));
        fs::write(&prof_path, serde_json::to_vec_pretty(&parsed).unwrap()).unwrap();
        s.nav_structure = "s3".into();
        s.icon_pack = "jewel_enamel_chrome".into();
        s.layout_view = "compact".into();
        s.icon_only_nav = true;
        s.reduced_motion = true;
        write_ecosystem_profile_to(&s, &prof_path).unwrap();
        let raw2 = fs::read_to_string(&prof_path).unwrap();
        assert!(raw2.contains(r#""sibling_custom_key": "keep_me""#));
        assert!(raw2.contains(r#""appearance_rev": 2"#));

        let mut s2 = AppSettings::default();
        assert!(apply_ecosystem_profile_from(&mut s2, &prof_path));
        assert_eq!(s2.app_theme, "day");
        assert_eq!(s2.accent_color_theme, "cyan");
        assert_eq!(s2.app_font, "century");
        assert_eq!(s2.language, "ru");
        assert_eq!(s2.ui_scale, "110");
        assert_eq!(s2.nav_structure, "s3");
        assert_eq!(s2.icon_pack, "jewel_enamel_chrome");
        assert_eq!(s2.layout_view, "compact");
        assert!(s2.icon_only_nav);
        assert!(s2.reduced_motion);

        // Non-user change_source must be ignored (DEF-013)
        fs::write(&prof_path, r#"{"theme":"gothic","change_source":"startup_sync","appearance_rev":99}"#).unwrap();
        let mut s3 = AppSettings::default();
        assert!(!apply_ecosystem_profile_from(&mut s3, &prof_path));
        assert_eq!(s3.app_theme, "midnight");

        // Portable paths must always be isolated
        let mut port_paths = StoragePaths::resolve(Some(&dir));
        port_paths.is_portable = true;
        assert!(is_isolated_storage(&port_paths));

        // Polling helper ignores self writes and detects sibling writes
        fs::write(&prof_path, r#"{"theme":"gothic","change_source":"user_appearance","appearance_rev":5,"source_app":"STORM ARCHIVATOR"}"#).unwrap();
        let mut rev = 2u64;
        let hit = read_ecosystem_profile_from_path_if_user_changed(&prof_path, &mut rev, "STORM SWITCH BOX");
        assert!(hit.is_some());
        assert_eq!(rev, 5);
        assert!(read_ecosystem_profile_from_path_if_user_changed(&prof_path, &mut rev, "STORM SWITCH BOX").is_none());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn resolve_webview_dir_probes_primary_and_ebwebview_with_fallback() {
        let base = std::env::temp_dir().join(format!("storm_wv_probe_test_{}", rand::random::<u32>()));
        fs::create_dir_all(&base).unwrap();

        assert!(is_dir_writable(&base));
        let blocker = base.join("file_blocker");
        fs::write(&blocker, b"not_a_dir").unwrap();
        assert!(!is_dir_writable(&blocker));

        let primary_ok = resolve_webview_dir(&base);
        assert_eq!(primary_ok, base.join("WebView2Rust"));

        // Writable pre-existing EBWebView keeps primary path
        let eb_dir = base.join("WebView2Rust").join("EBWebView");
        fs::create_dir_all(&eb_dir).unwrap();
        assert_eq!(resolve_webview_dir(&base), base.join("WebView2Rust"));

        // Non-writable EBWebView (simulated by file occupying EBWebView) triggers temp fallback
        fs::remove_dir_all(&eb_dir).unwrap();
        fs::write(&eb_dir, b"locked").unwrap();
        let fallback = resolve_webview_dir(&base);
        assert_eq!(fallback, std::env::temp_dir().join("STORM_SWITCH_BOX_WebView2"));

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn app_settings_sidebar_width_default_and_roundtrip() {
        let def = AppSettings::default();
        assert_eq!(def.sidebar_width, 224);
        let json = serde_json::to_string(&def).unwrap();
        assert!(json.contains(r#""SidebarWidth":224"#));
        let mut custom = def.clone();
        custom.sidebar_width = 336;
        let json_custom = serde_json::to_string(&custom).unwrap();
        let back: AppSettings = serde_json::from_str(&json_custom).unwrap();
        assert_eq!(back.sidebar_width, 336);
    }

    #[test]
    fn load_settings_isolates_temp_data_and_migrates_pre_10_9_delete_source() {
        let base = std::env::temp_dir().join(format!("storm_ui_test_{}", rand::random::<u32>()));
        let paths = StoragePaths::resolve(Some(&base));
        assert!(is_isolated_temp_storage(&paths));
        // Clean temp dir must NOT inherit host legacy settings
        let fresh = load_settings(&paths, Some("ru"));
        assert!(!fresh.ru_tracker_delete_source_on_success);

        // Pre-10.9.0 settings migrate RuTrackerDeleteSourceOnSuccess -> false once
        fs::write(
            &paths.settings_file,
            r#"{"Version":"10.8.0","RuTrackerDeleteSourceOnSuccess":true}"#,
        )
        .unwrap();
        let migrated = load_settings(&paths, Some("ru"));
        assert!(!migrated.ru_tracker_delete_source_on_success);

        // 10.9.0+ explicit opt-in stays true
        fs::write(
            &paths.settings_file,
            r#"{"Version":"10.9.0","RuTrackerDeleteSourceOnSuccess":true}"#,
        )
        .unwrap();
        let opted_in = load_settings(&paths, Some("ru"));
        assert!(opted_in.ru_tracker_delete_source_on_success);

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn prism_icon_packs_layout_views_glass_and_lkm_secret_roundtrip() {
        for pack in [
            "sculpted_toy_hd",
            "ultra_gloss_3d",
            "jewel_enamel_chrome",
            "hyper_vector_25d",
            "studio_cel_vivid",
            "anodized_neon_precision",
            "crisp_optical_glass",
            "vivid_porcelain_3d",
            "premium_ink_vivid",
            "luxe_electro_3d",
        ] {
            assert_eq!(normalize_icon_pack(pack), pack);
        }
        assert_eq!(normalize_icon_pack("studio_3d"), "sculpted_toy_hd");
        assert_eq!(normalize_icon_pack("minimal"), "sculpted_toy_hd");
        assert_eq!(normalize_icon_pack("prism_crystal_3d"), "sculpted_toy_hd");
        assert_eq!(normalize_icon_pack("isometric_diorama_3d"), "sculpted_toy_hd");
        assert_eq!(normalize_icon_pack("sovereign_3d"), "sculpted_toy_hd");
        for view in ["flagship", "compact", "minimal", "cybergrid"] {
            assert_eq!(normalize_layout_view(view), view);
        }
        assert_eq!(normalize_font_id("Fira Code"), "firacode");
        assert_eq!(font_id_to_display("firacode"), "Fira Code");
        assert_eq!(normalize_font_id("Orbitron"), "orbitron");
        assert_eq!(font_id_to_display("orbitron"), "Orbitron");
        assert_eq!(normalize_font_id("Outfit"), "outfit");
        assert_eq!(font_id_to_display("outfit"), "Outfit");
        assert!(is_encrypted_secret_blob("lkm:abc123"));
        assert!(is_encrypted_secret_blob("aks:abc123"));
        assert!(is_encrypted_secret_blob("dpapi:abc123"));
        assert_eq!(unprotect_secret("lkm:invalid_on_host"), "");

        let base = std::env::temp_dir().join(format!("storm_monolith_eco_{}", rand::random::<u32>()));
        fs::create_dir_all(&base).unwrap();
        let ep = base.join("ecosystem_profile.json");
        let mut s = AppSettings::default();
        assert!(s.frosted_glass);
        assert!(s.optical_dot_grid);
        assert_eq!(s.glass_blur, 18);
        s.frosted_glass = false;
        s.optical_dot_grid = false;
        s.glass_blur = 26;
        write_ecosystem_profile_to(&s, &ep).unwrap();
        let saved: serde_json::Value = serde_json::from_str(&fs::read_to_string(&ep).unwrap()).unwrap();
        assert_eq!(saved["design_system_version"], "5.0.0");
        assert_eq!(saved["approved_preset"], "STORM PRISM");
        assert_eq!(saved["frosted_glass"], false);
        assert_eq!(saved["optical_dot_grid"], false);
        assert_eq!(saved["glass_blur"], 26);

        let mut loaded = AppSettings::default();
        assert!(apply_ecosystem_profile_from(&mut loaded, &ep));
        assert!(!loaded.frosted_glass);
        assert!(!loaded.optical_dot_grid);
        assert_eq!(loaded.glass_blur, 26);
        let _ = fs::remove_dir_all(&base);
    }
}
