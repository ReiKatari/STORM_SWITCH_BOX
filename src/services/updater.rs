//! Auto-updater checking STORM GAMES WORLD with GitHub Releases fallback, HTTPS allowlist,
//! PE (`MZ`) / ZIP (`PK`) / APK magic checks, and SHA-256 verification.
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{anyhow, Result};
use chrono::Utc;
use futures_util::StreamExt;
use regex::Regex;
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::models::{APP_VERSION, UpdateInfo};

const SGW_LATEST_URL: &str =
    "https://stormgamesworld.ru/api/programs/releases?repo=STORM_SWITCH_BOX&latest=1";
const GITHUB_LATEST_URL: &str =
    "https://api.github.com/repos/ReiKatari/STORM_SWITCH_BOX/releases/latest";

const ALLOWED_HOSTS: &[&str] = &[
    "stormgamesworld.ru",
    "github.com",
    "objects.githubusercontent.com",
    "release-assets.githubusercontent.com",
];

const GITHUB_ALLOWED_PREFIX: &str = "/reikatari/storm_switch_box/";

pub fn is_allowed_https(url_str: &str) -> bool {
    let Ok(u) = url::Url::parse(url_str) else { return false; };
    if u.scheme() != "https" { return false; }
    let Some(host) = u.host_str() else { return false; };
    let hl = host.to_ascii_lowercase();
    if hl == "github.com" || hl.ends_with(".github.com") {
        return u.path().to_ascii_lowercase().starts_with(GITHUB_ALLOWED_PREFIX);
    }
    ALLOWED_HOSTS.iter().any(|a| *a != "github.com" && (hl == *a || hl.ends_with(&format!(".{a}"))))
}

/// Validates that an external download URL uses HTTPS and does not resolve to
/// loopback, private RFC1918, link-local, unspecified, or ULA addresses.
pub fn is_safe_external_https_url(url_str: &str) -> Result<reqwest::Url> {
    crate::services::catalog::validate_safe_https_url(url_str)?;
    Ok(reqwest::Url::parse(url_str.trim())?)
}

pub fn normalize_semver(raw: &str) -> Option<(u32, u32, u32)> {
    let cleaned = raw.trim().trim_start_matches(['v', 'V']);
    let core = cleaned.split(['-', '+', ' ']).next().unwrap_or(cleaned);
    let mut parts = core.split('.').filter(|s| !s.is_empty());
    Some((
        parts.next()?.parse().ok()?,
        parts.next().and_then(|s| s.parse().ok()).unwrap_or(0),
        parts.next().and_then(|s| s.parse().ok()).unwrap_or(0),
    ))
}

pub fn is_newer_version(remote: &str, current: &str) -> bool {
    matches!((normalize_semver(remote), normalize_semver(current)), (Some(r), Some(c)) if r > c)
}

fn find_asset(assets: &[Value]) -> (String, String, u64) {
    #[allow(unused_mut)]
    let mut fallback = (String::new(), String::new(), 0u64);
    for a in assets {
        let name = a.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let url = a.get("browser_download_url").or_else(|| a.get("download_url")).or_else(|| a.get("url")).and_then(|v| v.as_str()).unwrap_or("").to_string();
        let size = a.get("size").or_else(|| a.get("sizeBytes")).or_else(|| a.get("size_bytes")).and_then(|v| v.as_u64()).unwrap_or(0);
        if name.is_empty() || !is_allowed_https(&url) { continue; }
        let low = name.to_ascii_lowercase();
        #[cfg(target_os = "android")]
        if low.ends_with(".apk") {
            let is_legacy_apk = low.contains("_legacy");
            if cfg!(any(target_arch = "arm", target_arch = "x86")) {
                if is_legacy_apk {
                    return (name, url, size);
                }
                if fallback.0.is_empty() {
                    fallback = (name, url, size);
                }
            } else if !is_legacy_apk {
                return (name, url, size);
            }
            continue;
        }
        #[cfg(not(target_os = "android"))]
        {
            if low.ends_with("_setup.exe") || low.ends_with("setup.exe") {
                return (name, url, size);
            }
            if fallback.0.is_empty() && low.ends_with(".zip") {
                fallback = (name, url, size);
            }
        }
    }
    fallback
}

fn parse_release(json: &Value, source: &str) -> Option<UpdateInfo> {
    let rel = json.get("release").unwrap_or(json);
    let tag = rel.get("tag_name").or_else(|| rel.get("version")).and_then(|v| v.as_str()).unwrap_or("").trim().trim_start_matches(['v', 'V']).to_string();
    if tag.is_empty() { return None; }
    let assets = rel.get("assets").and_then(|v| v.as_array()).map(|v| v.as_slice()).unwrap_or(&[]);
    let (asset_name, download_url, asset_size) = find_asset(assets);
    let notes = rel.get("body").or_else(|| rel.get("notes")).and_then(|v| v.as_str()).unwrap_or("").to_string();
    let asset_sha = extract_sha256_for_asset(&notes, &asset_name).unwrap_or_default();
    let release_url = if source == "github" {
        format!("https://github.com/ReiKatari/STORM_SWITCH_BOX/releases/tag/{tag}")
    } else {
        "https://stormgamesworld.ru/programs?repo=STORM_SWITCH_BOX".into()
    };
    Some(UpdateInfo {
        current_version: APP_VERSION.into(),
        latest_version: tag.clone(),
        has_update: is_newer_version(&tag, APP_VERSION),
        title: rel.get("name").or_else(|| rel.get("title")).and_then(|v| v.as_str()).unwrap_or(&format!("STORM SWITCH BOX {tag}")).into(),
        notes,
        download_url: download_url.clone(),
        source: source.into(),
        asset_name: asset_name.clone(),
        checked_at: Utc::now().to_rfc3339(),
        published_at: rel.get("published_at").or_else(|| rel.get("createdAt")).and_then(|v| v.as_str()).unwrap_or("").into(),
        asset_size,
        release_url: release_url.clone(),
        sgw_download_url: if source == "stormgamesworld" { download_url.clone() } else { String::new() },
        sgw_asset_name: if source == "stormgamesworld" { asset_name.clone() } else { String::new() },
        sgw_asset_size: if source == "stormgamesworld" { asset_size } else { 0 },
        sgw_release_url: if source == "stormgamesworld" { release_url.clone() } else { String::new() },
        sgw_sha256: if source == "stormgamesworld" { asset_sha.clone() } else { String::new() },
        github_download_url: if source == "github" { download_url } else { String::new() },
        github_asset_name: if source == "github" { asset_name } else { String::new() },
        github_asset_size: if source == "github" { asset_size } else { 0 },
        github_release_url: if source == "github" { release_url } else { String::new() },
        github_sha256: if source == "github" { asset_sha } else { String::new() },
        error: String::new(),
    })
}

pub async fn check_for_updates() -> UpdateInfo {
    let client = match reqwest::Client::builder()
        .user_agent(format!("STORM_SWITCH_BOX/{APP_VERSION}"))
        .timeout(Duration::from_secs(12))
        .build()
    {
        Ok(c) => c,
        Err(e) => return empty_err(e.to_string()),
    };
    let mut sgw = None;
    let mut gh = None;
    if let Ok(resp) = client.get(SGW_LATEST_URL).send().await {
        if let Ok(v) = resp.json::<Value>().await {
            sgw = parse_release(&v, "stormgamesworld");
        }
    }
    if let Ok(resp) = client.get(GITHUB_LATEST_URL).send().await {
        if let Ok(v) = resp.json::<Value>().await {
            gh = parse_release(&v, "github");
        }
    }
    match (sgw, gh) {
        (Some(mut s), Some(g)) => {
            s.github_download_url = g.github_download_url;
            s.github_asset_name = g.github_asset_name;
            s.github_asset_size = g.github_asset_size;
            s.github_release_url = g.github_release_url;
            s.github_sha256 = g.github_sha256;
            if is_newer_version(&g.latest_version, &s.latest_version) {
                s.latest_version = g.latest_version;
                s.has_update = g.has_update;
                s.notes = g.notes;
                s.download_url = g.download_url;
                s.asset_name = g.asset_name;
                s.asset_size = g.asset_size;
                s.source = "github".into();
            }
            s
        }
        (Some(s), None) => s,
        (None, Some(g)) => g,
        (None, None) => empty_err("Failed to query update servers"),
    }
}

fn empty_err(msg: impl Into<String>) -> UpdateInfo {
    UpdateInfo {
        current_version: APP_VERSION.into(),
        latest_version: String::new(),
        has_update: false,
        title: String::new(),
        notes: String::new(),
        download_url: String::new(),
        source: String::new(),
        asset_name: String::new(),
        checked_at: Utc::now().to_rfc3339(),
        published_at: String::new(),
        asset_size: 0,
        release_url: String::new(),
        sgw_download_url: String::new(),
        sgw_asset_name: String::new(),
        sgw_asset_size: 0,
        sgw_release_url: String::new(),
        sgw_sha256: String::new(),
        github_download_url: String::new(),
        github_asset_name: String::new(),
        github_asset_size: 0,
        github_release_url: String::new(),
        github_sha256: String::new(),
        error: msg.into(),
    }
}

/// Strictly extracts a 64-hex SHA-256 digest located on the SAME line as `file_name`
/// (per-line `(?im)` only; never matches across newline boundaries).
pub fn extract_sha256_for_asset(notes: &str, file_name: &str) -> Option<String> {
    let trimmed_name = file_name.trim();
    if trimmed_name.is_empty() {
        return None;
    }
    let esc = regex::escape(trimmed_name);
    let pat_after = format!(r"(?im)^[^\r\n]*{esc}[^\r\n]*\b([0-9A-F]{{64}})\b");
    if let Ok(re) = Regex::new(&pat_after) {
        if let Some(cap) = re.captures(notes).and_then(|c| c.get(1)) {
            return Some(cap.as_str().to_ascii_uppercase());
        }
    }
    let pat_before = format!(r"(?im)^[^\r\n]*\b([0-9A-F]{{64}})\b[^\r\n]*{esc}");
    if let Ok(re) = Regex::new(&pat_before) {
        if let Some(cap) = re.captures(notes).and_then(|c| c.get(1)) {
            return Some(cap.as_str().to_ascii_uppercase());
        }
    }
    None
}

/// Verifies Windows Authenticode digital signature using `WinVerifyTrust` (`WINTRUST_ACTION_GENERIC_VERIFY_V2`).
pub fn verify_windows_authenticode(path: &Path) -> Result<()> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::core::GUID;
        use windows_sys::Win32::Security::WinTrust::{
            WinVerifyTrust, WINTRUST_DATA, WINTRUST_DATA_0, WINTRUST_FILE_INFO,
            WTD_CHOICE_FILE, WTD_REVOKE_NONE, WTD_STATEACTION_CLOSE, WTD_STATEACTION_VERIFY,
            WTD_UI_NONE,
        };
        if !path.is_file() {
            return Err(anyhow!("File not found for Authenticode verification: {}", path.display()));
        }
        let mut wide_path: Vec<u16> = path
            .as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let mut file_info: WINTRUST_FILE_INFO = unsafe { std::mem::zeroed() };
        file_info.cbStruct = std::mem::size_of::<WINTRUST_FILE_INFO>() as u32;
        file_info.pcwszFilePath = wide_path.as_mut_ptr();

        let mut action_guid = GUID {
            data1: 0x00AA_C56B,
            data2: 0xCD44,
            data3: 0x11D0,
            data4: [0x8C, 0xC2, 0x00, 0xC0, 0x4F, 0xC2, 0x95, 0xEE],
        };

        let mut data: WINTRUST_DATA = unsafe { std::mem::zeroed() };
        data.cbStruct = std::mem::size_of::<WINTRUST_DATA>() as u32;
        data.dwUIChoice = WTD_UI_NONE;
        data.fdwRevocationChecks = WTD_REVOKE_NONE;
        data.dwUnionChoice = WTD_CHOICE_FILE;
        data.Anonymous = WINTRUST_DATA_0 { pFile: &mut file_info };
        data.dwStateAction = WTD_STATEACTION_VERIFY;

        let status = unsafe {
            WinVerifyTrust(
                -1isize as windows_sys::Win32::Foundation::HWND,
                &mut action_guid,
                &mut data as *mut _ as *mut _,
            )
        };
        data.dwStateAction = WTD_STATEACTION_CLOSE;
        unsafe {
            let _ = WinVerifyTrust(
                -1isize as windows_sys::Win32::Foundation::HWND,
                &mut action_guid,
                &mut data as *mut _ as *mut _,
            );
        }
        if status != 0 {
            return Err(anyhow!(
                "Authenticode WinVerifyTrust failed for {} (status=0x{:08X})",
                path.display(),
                status as u32
            ));
        }
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = path;
        Ok(())
    }
}

pub fn verify_sha256_strict(dest: &std::path::Path, expected: &str) -> Result<String> {
    use std::io::Read;
    let exp = expected.trim().to_ascii_uppercase();
    if exp.len() != 64 || !exp.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(anyhow!("Invalid expected SHA-256 digest format"));
    }
    let mut f = std::fs::File::open(dest)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let actual = crate::hac::hex_encode_upper(&hasher.finalize());
    if actual != exp {
        return Err(anyhow!("SHA-256 mismatch: expected {exp}, got {actual}"));
    }
    Ok(actual)
}

pub async fn download_and_verify_asset_strict(
    url: &str,
    dest: &PathBuf,
    release_notes: &str,
    expected_sha256: Option<&str>,
    on_progress: impl Fn(u64, u64, f32),
) -> Result<PathBuf> {
    if !is_allowed_https(url) {
        return Err(anyhow!("Blocked untrusted update download host: {url}"));
    }
    let file_name = dest.file_name().unwrap_or_default().to_string_lossy().to_string();
    let expected = match expected_sha256.map(str::trim).filter(|s| !s.is_empty()) {
        Some(s) => s.to_ascii_uppercase(),
        None => extract_sha256_for_asset(release_notes, &file_name)
            .ok_or_else(|| anyhow!("Missing SHA-256 checksum for update asset '{file_name}' in release notes"))?,
    };
    if expected.len() != 64 || !expected.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(anyhow!("Invalid SHA-256 checksum for update asset '{file_name}'"));
    }

    let policy = reqwest::redirect::Policy::custom(|attempt| {
        if attempt.previous().len() >= 5 {
            return attempt.error("Too many redirects during update download");
        }
        if is_allowed_https(attempt.url().as_str()) {
            attempt.follow()
        } else {
            let bad_url = attempt.url().to_string();
            attempt.error(format!("Blocked untrusted redirect host: {bad_url}"))
        }
    });
    let client = reqwest::Client::builder()
        .user_agent(format!("STORM_SWITCH_BOX/{APP_VERSION}"))
        .redirect(policy)
        .timeout(Duration::from_secs(300))
        .build()?;
    let resp = client.get(url).send().await?.error_for_status()?;
    let total = resp.content_length().unwrap_or(0);
    if let Some(p) = dest.parent() { std::fs::create_dir_all(p)?; }
    let part_name = format!(
        "{}.{}.part",
        dest.file_name().and_then(|s| s.to_str()).unwrap_or("update"),
        std::process::id()
    );
    let part_path = dest.with_file_name(part_name);
    struct PartCleanup(PathBuf);
    impl Drop for PartCleanup {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }
    let cleanup = PartCleanup(part_path.clone());
    let mut f = std::fs::File::create(&part_path)?;
    let mut stream = resp.bytes_stream();
    let mut done = 0u64;
    let mut hasher = Sha256::new();
    let mut magic = [0u8; 2];
    let mut got_magic = 0usize;

    while let Some(chunk) = stream.next().await {
        let b = chunk?;
        if got_magic < 2 {
            let take = (2 - got_magic).min(b.len());
            magic[got_magic..got_magic + take].copy_from_slice(&b[..take]);
            got_magic += take;
        }
        hasher.update(&b);
        f.write_all(&b)?;
        done += b.len() as u64;
        let pct = if total > 0 { (done as f32 / total as f32) * 100.0 } else { 0.0 };
        on_progress(done, total, pct);
    }
    f.flush()?;
    f.sync_all()?;
    drop(f);

    // Verify PE (MZ) or ZIP/APK (PK) magic
    if magic != *b"MZ" && magic != *b"PK" {
        return Err(anyhow!("Downloaded update file failed MZ/PK signature check"));
    }

    let actual_sha = crate::hac::hex_encode_upper(&hasher.finalize());
    if expected != actual_sha {
        return Err(anyhow!("SHA-256 mismatch: expected {expected}, got {actual_sha}"));
    }
    crate::storage::replace_file_atomically(&part_path, dest)?;
    std::mem::forget(cleanup);
    Ok(dest.clone())
}

pub async fn download_and_verify_asset(
    url: &str,
    dest: &PathBuf,
    release_notes: &str,
    on_progress: impl Fn(u64, u64, f32),
) -> Result<PathBuf> {
    download_and_verify_asset_strict(url, dest, release_notes, None, on_progress).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allowlist_restricts_github_path_to_official_repo() {
        assert!(is_allowed_https("https://github.com/ReiKatari/STORM_SWITCH_BOX/releases/download/10.7.0/STORM_SWITCH_BOX_10.7.0_Setup.exe"));
        assert!(is_allowed_https("https://github.com/reikatari/storm_switch_box/releases/latest"));
        assert!(!is_allowed_https("https://github.com/attacker/evil/releases/download/1.0/Setup.exe"));
        assert!(!is_allowed_https("http://github.com/ReiKatari/STORM_SWITCH_BOX/releases/download/1.0/Setup.exe"));
        assert!(is_allowed_https("https://stormgamesworld.ru/files/STORM_SWITCH_BOX.exe"));
        assert!(is_allowed_https("https://objects.githubusercontent.com/github-production-release-asset-123/file.exe"));
    }

    #[test]
    fn extract_and_verify_sha256_strict_works() {
        let tmp = std::env::temp_dir().join(format!("storm_upd_sha_{}.bin", rand::random::<u32>()));
        let payload = b"PK\x03\x04test-update-payload";
        std::fs::write(&tmp, payload).unwrap();
        let digest = crate::hac::hex_encode_upper(&Sha256::digest(payload));
        let fname = tmp.file_name().unwrap().to_string_lossy().to_string();
        let notes = format!("{digest}  {fname}\nother_file.zip: {}", "0".repeat(64));
        assert_eq!(extract_sha256_for_asset(&notes, &fname).as_deref(), Some(digest.as_str()));
        assert!(verify_sha256_strict(&tmp, &digest).is_ok());
        assert!(verify_sha256_strict(&tmp, &"F".repeat(64)).is_err());
        assert!(extract_sha256_for_asset("no hashes here", &fname).is_none());
        // Cross-line matching must NEVER pair an asset name on line 1 with a hash on line 2
        let cross_line = format!("{fname}\nother_file.zip: {}", "A".repeat(64));
        assert!(extract_sha256_for_asset(&cross_line, &fname).is_none());
        let _ = std::fs::remove_file(&tmp);
    }

    #[test]
    fn find_asset_selects_expected_platform_artifact() {
        let assets = vec![
            serde_json::json!({
                "name": "STORM_SWITCH_BOX_10.7.0_LEGACY.apk",
                "browser_download_url": "https://github.com/ReiKatari/STORM_SWITCH_BOX/releases/download/10.7.0/STORM_SWITCH_BOX_10.7.0_LEGACY.apk",
                "size": 100
            }),
            serde_json::json!({
                "name": "STORM_SWITCH_BOX_10.7.0.apk",
                "browser_download_url": "https://github.com/ReiKatari/STORM_SWITCH_BOX/releases/download/10.7.0/STORM_SWITCH_BOX_10.7.0.apk",
                "size": 200
            }),
            serde_json::json!({
                "name": "STORM_SWITCH_BOX_10.7.0_Setup.exe",
                "browser_download_url": "https://github.com/ReiKatari/STORM_SWITCH_BOX/releases/download/10.7.0/STORM_SWITCH_BOX_10.7.0_Setup.exe",
                "size": 300
            }),
        ];
        let (name, _url, _sz) = find_asset(&assets);
        #[cfg(target_os = "android")]
        {
            if cfg!(any(target_arch = "arm", target_arch = "x86")) {
                assert!(name.to_ascii_lowercase().contains("_legacy.apk"));
            } else {
                assert_eq!(name, "STORM_SWITCH_BOX_10.7.0.apk");
            }
        }
        #[cfg(not(target_os = "android"))]
        assert_eq!(name, "STORM_SWITCH_BOX_10.7.0_Setup.exe");
    }
}
