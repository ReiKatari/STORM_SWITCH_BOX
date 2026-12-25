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

pub async fn download_online_switch_keys(version: &str, data_keys_dir: &Path) -> Result<KeysDownloadResult> {
    let ver = sanitize_keys_version(version)?;
    let base_url = format!(
        "https://github.com/ReiKatari/STORM_SWITCH_TOOLS/releases/download/STORM_SWITCH_TOOLS_KEYS/{ver}.zip"
    );
    let mirrors = [
        base_url.clone(),
        format!("https://gh.con.sh/{base_url}"),
        format!("https://gh.llkk.cc/{base_url}"),
        format!("https://ghfast.top/{base_url}"),
    ];

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .user_agent("STORM_SWITCH_BOX_KeysDownloader")
        .build()?;

    let mut zip_bytes = None;
    let mut mirror_used = String::new();
    let mut last_err = String::new();

    for url in &mirrors {
        match client.get(url).send().await {
            Ok(resp) if resp.status().is_success() => match resp.bytes().await {
                Ok(b) if b.len() > 200 && b[0] == 0x50 && b[1] == 0x4B => {
                    zip_bytes = Some(b.to_vec());
                    mirror_used = url.clone();
                    break;
                }
                Ok(b) => last_err = format!("Invalid ZIP payload ({} bytes) from {url}", b.len()),
                Err(e) => last_err = format!("{url}: {e}"),
            },
            Ok(resp) => last_err = format!("HTTP {} from {url}", resp.status()),
            Err(e) => last_err = format!("{url}: {e}"),
        }
    }

    let bytes = zip_bytes.ok_or_else(|| anyhow!("Failed to download keys {ver} from all mirrors: {last_err}"))?;
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes))?;
    let mut prod_data: Option<Vec<u8>> = None;
    let mut title_data: Option<Vec<u8>> = None;

    for i in 0..archive.len() {
        let Ok(mut entry) = archive.by_index(i) else { continue; };
        let name = entry.name().to_ascii_lowercase();
        if name.ends_with("prod.keys") {
            let mut buf = Vec::new();
            entry.read_to_end(&mut buf)?;
            prod_data = Some(buf);
        } else if name.ends_with("title.keys") {
            let mut buf = Vec::new();
            entry.read_to_end(&mut buf)?;
            title_data = Some(buf);
        }
    }

    let raw_prod = prod_data.ok_or_else(|| anyhow!("Archive for {ver} does not contain prod.keys"))?;
    let mut prod_str = String::from_utf8_lossy(&raw_prod).to_string();
    if !prod_str.starts_with("# STORM SWITCH KEYS:") {
        prod_str = format!("# STORM SWITCH KEYS: {ver}\n{prod_str}");
    }
    let key_count = prod_str.lines().filter(|l| l.contains('=') && !l.trim_start().starts_with('#')).count();

    fs::create_dir_all(data_keys_dir)?;
    let local_prod = data_keys_dir.join("prod.keys");
    fs::write(&local_prod, prod_str.as_bytes())?;

    let mut local_title_opt = None;
    if let Some(ref td) = title_data {
        let lp = data_keys_dir.join("title.keys");
        fs::write(&lp, td)?;
        local_title_opt = Some(lp.to_string_lossy().to_string());
    }

    // Mirror into ~/.switch/ for emulator discovery (non-fatal if read-only)
    if let Some(home) = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")) {
        let sw_dir = PathBuf::from(home).join(".switch");
        if fs::create_dir_all(&sw_dir).is_ok() {
            let _ = fs::write(sw_dir.join("prod.keys"), prod_str.as_bytes());
            if let Some(ref td) = title_data {
                let _ = fs::write(sw_dir.join("title.keys"), td);
            }
        }
    }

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
    }
}
