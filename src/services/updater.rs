//! Auto-updater checking STORM GAMES WORLD with GitHub Releases fallback, HTTPS allowlist,
//! PE (`MZ`) / ZIP (`PK`) / APK magic checks, and SHA-256 verification.
use std::io::Write;
use std::path::PathBuf;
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

fn is_allowed_https(url_str: &str) -> bool {
    let Ok(u) = url::Url::parse(url_str) else { return false; };
    if u.scheme() != "https" { return false; }
    let Some(host) = u.host_str() else { return false; };
    let hl = host.to_ascii_lowercase();
    ALLOWED_HOSTS.iter().any(|a| hl == *a || hl.ends_with(&format!(".{a}")))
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
        if low.ends_with(".apk") { return (name, url, size); }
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
        notes: rel.get("body").or_else(|| rel.get("notes")).and_then(|v| v.as_str()).unwrap_or("").into(),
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
        github_download_url: if source == "github" { download_url } else { String::new() },
        github_asset_name: if source == "github" { asset_name } else { String::new() },
        github_asset_size: if source == "github" { asset_size } else { 0 },
        github_release_url: if source == "github" { release_url } else { String::new() },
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
        github_download_url: String::new(),
        github_asset_name: String::new(),
        github_asset_size: 0,
        github_release_url: String::new(),
        error: msg.into(),
    }
}

pub async fn download_and_verify_asset(
    url: &str,
    dest: &PathBuf,
    release_notes: &str,
    on_progress: impl Fn(u64, u64, f32),
) -> Result<PathBuf> {
    if !is_allowed_https(url) {
        return Err(anyhow!("Blocked untrusted update download host: {url}"));
    }
    let client = reqwest::Client::builder()
        .user_agent(format!("STORM_SWITCH_BOX/{APP_VERSION}"))
        .timeout(Duration::from_secs(300))
        .build()?;
    let resp = client.get(url).send().await?.error_for_status()?;
    let total = resp.content_length().unwrap_or(0);
    if let Some(p) = dest.parent() { std::fs::create_dir_all(p)?; }
    let mut f = std::fs::File::create(dest)?;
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

    // Verify PE (MZ) or ZIP/APK (PK) magic
    if magic != *b"MZ" && magic != *b"PK" {
        let _ = std::fs::remove_file(dest);
        return Err(anyhow!("Downloaded update file failed MZ/PK signature check"));
    }

    // Verify SHA-256 if present in release notes
    let actual_sha = crate::hac::hex_encode_upper(&hasher.finalize());
    let file_name = dest.file_name().unwrap_or_default().to_string_lossy();
    let pat = format!(r"(?i){}.*?([0-9A-F]{{64}})", regex::escape(&file_name));
    if let Ok(re) = Regex::new(&pat) {
        if let Some(cap) = re.captures(release_notes).and_then(|c| c.get(1)) {
            let expected = cap.as_str().to_ascii_uppercase();
            if expected != actual_sha {
                let _ = std::fs::remove_file(dest);
                return Err(anyhow!("SHA-256 mismatch: expected {expected}, got {actual_sha}"));
            }
        }
    }
    Ok(dest.clone())
}
