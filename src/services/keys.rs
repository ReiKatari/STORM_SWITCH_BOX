//! Online Switch 1 keys downloader (port of 9.0.1 Services/KeysService.cs).
use std::fs;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{anyhow, Result};
use serde::Serialize;

pub const ONLINE_KEYS_VERSIONS: &[&str] = &[
    "23.0.0", "22.5.0", "22.1.0", "22.0.0", "21.2.0", "21.1.0", "21.0.1", "21.0.0", "20.5.0",
    "20.1.0", "20.0.1", "20.0.0", "19.0.1",
];

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct KeysDownloadResult {
    pub version: String,
    pub prod_keys_path: String,
    pub title_keys_path: Option<String>,
    pub key_count: usize,
    pub mirror_used: String,
}

pub fn firmware_by_master_key_rev(rev: u8) -> &'static str {
    match rev {
        0x16.. => "23.0.0 - 23.0.1",
        0x15 => "22.0.0 - 22.5.0",
        0x14 => "21.0.0 - 21.2.0",
        0x13 => "20.0.0 - 20.5.0",
        0x12 => "19.0.0 - 19.0.1",
        0x11 => "18.0.0 - 18.1.0",
        0x10 => "17.0.0 - 17.0.1",
        0x0F => "16.0.0 - 16.1.0",
        0x0E => "15.0.0 - 15.0.1",
        0x0D => "14.0.0 - 14.1.2",
        0x0C => "13.0.0 - 13.2.1",
        0x0B => "12.0.0 - 12.1.0",
        0x0A => "11.0.0 - 11.0.1",
        0x09 => "10.0.0 - 10.2.0",
        0x08 => "9.1.0 - 9.2.0",
        0x07 => "9.0.0 - 9.0.1",
        0x06 => "8.1.0",
        0x05 => "7.0.0 - 8.0.1",
        0x04 => "6.2.0",
        _ => "1.0.0 - 6.1.0",
    }
}

pub fn sanitize_keys_version(raw: &str) -> Result<String> {
    let v = raw.trim();
    if v.is_empty() || !v.chars().all(|c| c.is_ascii_digit() || c == '.') || !v.contains('.') {
        return Err(anyhow!("Invalid keys version: {raw}"));
    }
    Ok(v.to_string())
}

const MAX_KEYS_ZIP_BYTES: usize = 10 * 1024 * 1024;
const MAX_KEYS_ENTRY_BYTES: u64 = 2 * 1024 * 1024;

pub fn is_allowed_keys_url(raw: &str) -> bool {
    let Ok(u) = url::Url::parse(raw) else { return false; };
    if u.scheme() != "https" {
        return false;
    }
    let Some(host) = u.host_str() else { return false; };
    let hl = host.to_ascii_lowercase();
    if hl == "github.com" {
        return u
            .path()
            .to_ascii_lowercase()
            .starts_with("/reikatari/storm_switch_tools/");
    }
    matches!(
        hl.as_str(),
        "objects.githubusercontent.com" | "release-assets.githubusercontent.com"
    )
}

fn read_zip_entry_capped<R: Read>(entry: &mut R, limit: u64) -> Result<Vec<u8>> {
    let mut buf = Vec::new();
    entry.take(limit + 1).read_to_end(&mut buf)?;
    if buf.len() as u64 > limit {
        return Err(anyhow!("ZIP keys entry exceeds {} byte safety cap", limit));
    }
    Ok(buf)
}

fn write_keys_to_targets(
    data_keys_dir: &Path,
    prod_str: &str,
    title_data: Option<&[u8]>,
    mirror_home_switch: bool,
) -> Result<(PathBuf, Option<String>)> {
    fs::create_dir_all(data_keys_dir)?;
    let local_prod = data_keys_dir.join("prod.keys");
    crate::storage::atomic_write_bytes(&local_prod, prod_str.as_bytes())?;

    let mut local_title_opt = None;
    if let Some(td) = title_data {
        let lp = data_keys_dir.join("title.keys");
        crate::storage::atomic_write_bytes(&lp, td)?;
        local_title_opt = Some(lp.to_string_lossy().to_string());
    }

    // Mirror into ~/.switch/ ONLY when not running in isolated Portable / temp mode (P0-012)
    if mirror_home_switch {
        if let Some(home) = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")) {
            let sw_dir = PathBuf::from(home).join(".switch");
            if fs::create_dir_all(&sw_dir).is_ok() {
                if let Err(e) = crate::storage::atomic_write_bytes(&sw_dir.join("prod.keys"), prod_str.as_bytes()) {
                    eprintln!("[keys] warn: failed mirroring prod.keys: {e}");
                }
                if let Some(td) = title_data {
                    if let Err(e) = crate::storage::atomic_write_bytes(&sw_dir.join("title.keys"), td) {
                        eprintln!("[keys] warn: failed mirroring title.keys: {e}");
                    }
                }
            }
        }
    }
    Ok((local_prod, local_title_opt))
}

pub async fn download_online_switch_keys(version: &str, data_keys_dir: &Path) -> Result<KeysDownloadResult> {
    download_online_switch_keys_ext(version, data_keys_dir, false).await
}

pub async fn download_online_switch_keys_ext(
    version: &str,
    data_keys_dir: &Path,
    is_portable: bool,
) -> Result<KeysDownloadResult> {
    let ver = sanitize_keys_version(version)?;
    let url = format!(
        "https://github.com/ReiKatari/STORM_SWITCH_TOOLS/releases/download/STORM_SWITCH_TOOLS_KEYS/{ver}.zip"
    );
    crate::services::catalog::validate_safe_https_url(&url)?;
    if !is_allowed_keys_url(&url) {
        return Err(anyhow!("Untrusted keys source URL: {url}"));
    }

    let policy = reqwest::redirect::Policy::custom(|attempt| {
        if attempt.previous().len() >= 5 {
            return attempt.error("Too many redirects during keys download");
        }
        let target = attempt.url().as_str().to_string();
        if !is_allowed_keys_url(&target) {
            return attempt.error(format!("Blocked untrusted keys redirect host: {target}"));
        }
        match crate::services::catalog::validate_safe_https_url(&target) {
            Ok(()) => attempt.follow(),
            Err(e) => attempt.error(e.to_string()),
        }
    });

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .redirect(policy)
        .user_agent("STORM_SWITCH_BOX_KeysDownloader")
        .build()?;

    let mut resp = client.get(&url).send().await?.error_for_status()?;
    if let Some(cl) = resp.content_length() {
        if cl as usize > MAX_KEYS_ZIP_BYTES {
            return Err(anyhow!("Keys archive exceeds {} byte limit", MAX_KEYS_ZIP_BYTES));
        }
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = resp.chunk().await? {
        if bytes.len().saturating_add(chunk.len()) > MAX_KEYS_ZIP_BYTES {
            return Err(anyhow!("Keys archive stream exceeds {} byte limit", MAX_KEYS_ZIP_BYTES));
        }
        bytes.extend_from_slice(&chunk);
    }
    if bytes.len() <= 200 || bytes[0] != 0x50 || bytes[1] != 0x4B {
        return Err(anyhow!("Invalid or oversized ZIP payload ({} bytes) from {url}", bytes.len()));
    }
    let mirror_used = url;

    let mut archive = zip::ZipArchive::new(Cursor::new(bytes))?;
    let mut prod_data: Option<Vec<u8>> = None;
    let mut title_data: Option<Vec<u8>> = None;

    for i in 0..archive.len() {
        let Ok(mut entry) = archive.by_index(i) else { continue; };
        if entry.is_symlink() {
            return Err(anyhow!("Symlink entry rejected in keys ZIP archive"));
        }
        if let Some(mode) = entry.unix_mode() {
            if (mode & 0o170000) == 0o120000 {
                return Err(anyhow!("POSIX symlink entry rejected in keys ZIP archive"));
            }
        }
        if entry.size() > MAX_KEYS_ENTRY_BYTES {
            return Err(anyhow!("Keys ZIP entry '{}' exceeds {} byte safety cap", entry.name(), MAX_KEYS_ENTRY_BYTES));
        }
        let name = entry.name().to_ascii_lowercase();
        if name.ends_with("prod.keys") {
            prod_data = Some(read_zip_entry_capped(&mut entry, MAX_KEYS_ENTRY_BYTES)?);
        } else if name.ends_with("title.keys") {
            title_data = Some(read_zip_entry_capped(&mut entry, MAX_KEYS_ENTRY_BYTES)?);
        }
    }

    let raw_prod = prod_data.ok_or_else(|| anyhow!("Archive for {ver} does not contain prod.keys"))?;
    let mut prod_str = String::from_utf8_lossy(&raw_prod).to_string();
    if !prod_str.starts_with("# STORM SWITCH KEYS:") {
        prod_str = format!("# STORM SWITCH KEYS: {ver}\n{prod_str}");
    }
    let key_count = prod_str.lines().filter(|l| l.contains('=') && !l.trim_start().starts_with('#')).count();

    let (local_prod, local_title_opt) = write_keys_to_targets(
        data_keys_dir,
        &prod_str,
        title_data.as_deref(),
        !is_portable,
    )?;

    Ok(KeysDownloadResult {
        version: ver,
        prod_keys_path: local_prod.to_string_lossy().to_string(),
        title_keys_path: local_title_opt,
        key_count,
        mirror_used,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_and_fw_map() {
        assert_eq!(sanitize_keys_version("23.0.0").unwrap(), "23.0.0");
        assert!(sanitize_keys_version("../bad").is_err());
        assert_eq!(firmware_by_master_key_rev(0x16), "23.0.0 - 23.0.1");
        assert_eq!(firmware_by_master_key_rev(0x12), "19.0.0 - 19.0.1");
        assert!(is_allowed_keys_url("https://github.com/ReiKatari/STORM_SWITCH_TOOLS/releases/download/STORM_SWITCH_TOOLS_KEYS/23.0.0.zip"));
        assert!(!is_allowed_keys_url("https://gh.con.sh/https://github.com/ReiKatari/STORM_SWITCH_TOOLS/releases/download/STORM_SWITCH_TOOLS_KEYS/23.0.0.zip"));
        assert!(!is_allowed_keys_url("https://ghfast.top/anything"));

        // Portable mode key writer isolates keys inside data_keys_dir only
        let tmp = std::env::temp_dir().join(format!("storm_keys_port_{}", rand::random::<u32>()));
        let (lp, lt) = write_keys_to_targets(&tmp, "header_key = 00\n", Some(b"title = 11\n"), false).unwrap();
        assert!(lp.is_file());
        assert!(lt.as_deref().map(Path::new).map(Path::is_file).unwrap_or(false));
        let _ = fs::remove_dir_all(&tmp);
    }
}
