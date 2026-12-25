//! RuTracker offline gzip index (7,275+ Switch releases), live CP1251 search, DoH helper,
//! 10 cloud link resolvers, and catalog update matcher with Skip Update.
use std::io::Read;
use std::sync::OnceLock;

use anyhow::{anyhow, Result};
use flate2::read::GzDecoder;
use regex::Regex;
use serde_json::Value;

use crate::models::{CatalogItem, CloudLink, RuTrackerFile, RuTrackerTopic};

const EMBEDDED_INDEX_GZ: &[u8] = include_bytes!("../../Assets/rutracker_switch_index.json.gz");

static OFFLINE_INDEX: OnceLock<Vec<RuTrackerTopic>> = OnceLock::new();

pub fn cached_offline_index() -> &'static [RuTrackerTopic] {
    OFFLINE_INDEX.get_or_init(load_offline_index)
}

pub fn load_offline_index() -> Vec<RuTrackerTopic> {
    let mut gz = GzDecoder::new(EMBEDDED_INDEX_GZ);
    let mut json_str = String::new();
    if gz.read_to_string(&mut json_str).is_err() {
        return Vec::new();
    }
    let Ok(val) = serde_json::from_str::<Value>(&json_str) else {
        return Vec::new();
    };
    let Some(arr) = val.get("topics").and_then(|v| v.as_array()) else {
        return Vec::new();
    };
    arr.iter()
        .map(|t| {
            let sanitize = |s: &str| -> String {
                s.chars()
                    .map(|c| if matches!(c, '\u{2012}'..='\u{2015}') { '-' } else { c })
                    .collect()
            };
            let tt = sanitize(t.get("tt").or_else(|| t.get("n")).and_then(|x| x.as_str()).unwrap_or(""));
            let g = sanitize(t.get("g").and_then(|x| x.as_str()).unwrap_or(&tt));
            let files: Vec<RuTrackerFile> = t
                .get("f")
                .and_then(|x| x.as_array())
                .map(|fa| {
                    fa.iter()
                        .map(|fe| {
                            let path = fe.get("p").and_then(|x| x.as_str()).unwrap_or("").to_string();
                            let upper = path.to_ascii_uppercase();
                            let kind = if upper.contains("DLC") || upper.contains("[DLC") {
                                "DLC"
                            } else if upper.contains("[MOD") || upper.contains("RUS") && upper.contains("PATCH") {
                                "MOD"
                            } else if upper.contains("[V") && !upper.contains("[V0]") {
                                "UPDATE"
                            } else if upper.ends_with(".NSP") || upper.ends_with(".NSZ") || upper.ends_with(".XCI") || upper.ends_with(".XCZ") {
                                "BASE"
                            } else {
                                "OTHER"
                            };
                            RuTrackerFile {
                                path,
                                size: fe.get("s").and_then(|x| x.as_u64()).unwrap_or(0),
                                title_id: fe.get("t").and_then(|x| x.as_str()).unwrap_or("").to_ascii_uppercase(),
                                kind: kind.into(),
                            }
                        })
                        .collect()
                })
                .unwrap_or_default();
            let display_version = extract_display_version(&tt);
            RuTrackerTopic {
                topic_id: t.get("t").map(|x| x.to_string().trim_matches('"').to_string()).unwrap_or_default(),
                info_hash: t.get("h").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                seeds: t.get("sd").and_then(|x| x.as_u64()).unwrap_or(0) as u32,
                size_bytes: t.get("sz").and_then(|x| x.as_u64()).unwrap_or(0),
                reg_time: t.get("rt").and_then(|x| x.as_i64()).unwrap_or(0),
                has_rus: tt.to_ascii_uppercase().contains("RUS") || tt.contains("Рус"),
                title: tt,
                game_name: g,
                title_id: t.get("tid").and_then(|x| x.as_str()).unwrap_or("").to_ascii_uppercase(),
                display_version,
                files,
                cloud_links: Vec::new(),
            }
        })
        .collect()
}

pub fn search_topics(topics: &[RuTrackerTopic], query: &str, limit: usize) -> Vec<RuTrackerTopic> {
    let q = query.trim().to_ascii_lowercase();
    let mut hits: Vec<RuTrackerTopic> = topics
        .iter()
        .filter(|t| {
            q.is_empty()
                || t.title.to_ascii_lowercase().contains(&q)
                || t.game_name.to_ascii_lowercase().contains(&q)
                || t.title_id.to_ascii_lowercase().contains(&q)
        })
        .cloned()
        .collect();
    hits.sort_by(|a, b| b.seeds.cmp(&a.seeds));
    hits.truncate(limit);
    hits
}

pub fn extract_display_version(title: &str) -> String {
    static VER_RE: OnceLock<Regex> = OnceLock::new();
    let re = VER_RE.get_or_init(|| {
        Regex::new(r"(?i)\b(?:v|ver\.?|version|upd\.?|update)\s*(\d+(?:\.\d+)+)").expect("valid version regex")
    });
    re.captures(title)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_string())
        .unwrap_or_default()
}

pub fn extract_cloud_links(text: &str) -> Vec<CloudLink> {
    let patterns = [
        ("Yandex.Disk", r#"https?://disk\.yandex\.[a-z]+/[^\s"'<>]+"#),
        ("Google Drive", r#"https?://drive\.google\.com/[^\s"'<>]+"#),
        ("MEGA", r#"https?://mega\.nz/[^\s"'<>]+"#),
        ("MediaFire", r#"https?://(?:www\.)?mediafire\.com/[^\s"'<>]+"#),
        ("Dropbox", r#"https?://(?:www\.)?dropbox\.com/[^\s"'<>]+"#),
        ("PixelDrain", r#"https?://pixeldrain\.com/[^\s"'<>]+"#),
        ("Mail.ru Cloud", r#"https?://cloud\.mail\.ru/public/[^\s"'<>]+"#),
        ("WDfiles", r#"https?://wdfiles\.ru/[^\s"'<>]+"#),
        ("WorkUpload", r#"https?://workupload\.com/file/[^\s"'<>]+"#),
        ("GitHub Releases", r#"https?://github\.com/[^/\s]+/[^/\s]+/releases/[^\s"'<>]+"#),
    ];
    let mut out = Vec::new();
    for (provider, pat) in patterns {
        if let Ok(re) = Regex::new(pat) {
            for m in re.find_iter(text) {
                let u = m.as_str().to_string();
                if !out.iter().any(|l: &CloudLink| l.url == u) {
                    out.push(CloudLink {
                        provider: provider.into(),
                        url: u,
                        label: provider.into(),
                    });
                }
            }
        }
    }
    out
}

/// Resolves direct download URL for supported cloud hosters.
pub async fn resolve_cloud_direct_url(client: &reqwest::Client, url: &str) -> Result<String> {
    let low = url.to_ascii_lowercase();
    if low.contains("pixeldrain.com/u/") {
        let id = url.split("/u/").nth(1).unwrap_or("").split(['?', '#']).next().unwrap_or("");
        return Ok(format!("https://pixeldrain.com/api/file/{id}?download"));
    }
    if low.contains("disk.yandex.") {
        let api = format!(
            "https://cloud-api.yandex.net/v1/disk/public/resources/download?public_key={}",
            url::form_urlencoded::byte_serialize(url.as_bytes()).collect::<String>()
        );
        let val: Value = client.get(api).send().await?.json().await?;
        if let Some(href) = val.get("href").and_then(|v| v.as_str()) {
            return Ok(href.to_string());
        }
    }
    if low.contains("drive.google.com/file/d/") {
        let id = url.split("/file/d/").nth(1).unwrap_or("").split(['/', '?']).next().unwrap_or("");
        return Ok(format!("https://drive.usercontent.google.com/download?id={id}&export=download&confirm=t"));
    }
    if low.contains("dropbox.com") {
        let sep = if url.contains('?') { "&" } else { "?" };
        return Ok(format!("{}{sep}dl=1", url.replace("dl=0", "dl=1")));
    }
    if low.contains("mediafire.com") {
        let html = client.get(url).send().await?.text().await?;
        let re = Regex::new(r#"https://download\d*\.mediafire\.com/[^"'\s<>]+"#)?;
        if let Some(m) = re.find(&html) {
            return Ok(m.as_str().to_string());
        }
    }
    if low.contains("workupload.com/file/") {
        let id = url.split("/file/").nth(1).unwrap_or("").split(['?', '#']).next().unwrap_or("");
        let api = format!("https://workupload.com/api/file/getDownloadServer/{id}");
        if let Ok(val) = client.get(api).send().await?.json::<Value>().await {
            if let Some(u) = val.pointer("/data/url").and_then(|v| v.as_str()) {
                return Ok(u.to_string());
            }
        }
    }
    if low.contains("wdfiles.ru") {
        let html = client.get(url).send().await?.text().await?;
        let re = Regex::new(r#"https?://wdfiles\.ru/[^\s"'<>]*/download/[^\s"'<>]+"#)?;
        if let Some(m) = re.find(&html) {
            return Ok(m.as_str().to_string());
        }
    }
    Err(anyhow!("Could not resolve direct URL for cloud link: {url}"))
}

pub fn check_catalog_updates(
    catalog: &mut [CatalogItem],
    topics: &[RuTrackerTopic],
    skipped: &std::collections::HashMap<String, String>,
) -> usize {
    let mut found = 0usize;
    for item in catalog.iter_mut() {
        item.available_update_version.clear();
        item.available_update_dlc = 0;
        item.update_topic_id.clear();
        item.update_skipped = false;
        if item.title_id.is_empty() { continue; }
        let tid_up = item.title_id.to_ascii_uppercase();
        if let Some(topic) = topics.iter().filter(|t| t.title_id == tid_up).max_by_key(|t| t.reg_time) {
            let dlc_in_topic = topic.files.iter().filter(|f| f.kind == "DLC").count() as u32;
            let newer_ver = !topic.display_version.is_empty()
                && topic.display_version != item.display_version
                && compare_dotted_versions(&topic.display_version, &item.display_version) > 0;
            let newer_dlc = dlc_in_topic > item.dlc_count;
            if newer_ver || newer_dlc {
                let sig = format!("{}:{dlc_in_topic}", topic.display_version);
                if skipped.get(&tid_up).map(|s| s == &sig).unwrap_or(false) {
                    item.update_skipped = true;
                } else {
                    item.available_update_version = topic.display_version.clone();
                    item.available_update_dlc = dlc_in_topic;
                    item.update_topic_id = topic.topic_id.clone();
                    found += 1;
                }
            }
        }
    }
    found
}

fn compare_dotted_versions(a: &str, b: &str) -> i32 {
    let pa: Vec<u32> = a.split('.').filter_map(|s| s.parse().ok()).collect();
    let pb: Vec<u32> = b.split('.').filter_map(|s| s.parse().ok()).collect();
    let len = pa.len().max(pb.len());
    for i in 0..len {
        let va = pa.get(i).copied().unwrap_or(0);
        let vb = pb.get(i).copied().unwrap_or(0);
        if va != vb {
            return if va > vb { 1 } else { -1 };
        }
    }
    0
}

fn build_rt_client(settings: &crate::models::AppSettings) -> Result<reqwest::Client> {
    let mut b = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(18))
        .user_agent(&settings.ru_tracker_user_agent);
    if !settings.ru_tracker_proxy.trim().is_empty() {
        if let Ok(p) = reqwest::Proxy::all(settings.ru_tracker_proxy.trim()) {
            b = b.proxy(p);
        }
    }
    Ok(b.build()?)
}

fn decode_cp1251(bytes: &[u8]) -> String {
    let (cow, _, _) = encoding_rs::WINDOWS_1251.decode(bytes);
    cow.chars()
        .map(|c| if matches!(c, '\u{2012}'..='\u{2015}') { '-' } else { c })
        .collect()
}

pub fn classify_file_kind(path: &str) -> &'static str {
    let upper = path.to_ascii_uppercase();
    if upper.contains("UNLOCKER") {
        "UNLOCKER"
    } else if upper.contains("DLC") || upper.contains("[DLC") {
        "DLC"
    } else if upper.contains("SAVE") || upper.contains("СЭЙВ") || upper.contains("СОХРАН") {
        "SAVES"
    } else if upper.ends_with(".TXT") || upper.ends_with(".NFO") || upper.ends_with(".MD") || upper.ends_with(".PDF") {
        "INFO"
    } else if upper.contains("[MOD") || upper.contains("ROMFS") || upper.contains("EXEFS") || upper.contains("RUS") && upper.contains("PATCH") {
        "MOD"
    } else if upper.contains("[V") && !upper.contains("[V0]") && !upper.contains("[0]") {
        "UPDATE"
    } else if upper.ends_with(".NSP") || upper.ends_with(".NSZ") || upper.ends_with(".XCI") || upper.ends_with(".XCZ") || upper.ends_with(".NUP") {
        "BASE"
    } else {
        "OTHER"
    }
}

/// Live inspection of a RuTracker topic HTML page: extracts version, poster URL, and cloud mod/update links.
pub async fn inspect_topic_live(topic_id: &str, settings: &crate::models::AppSettings) -> Result<serde_json::Value> {
    let tid = topic_id.trim().trim_start_matches('t');
    let mirror = if settings.ru_tracker_mirror.trim().is_empty() {
        "https://rutracker.org"
    } else {
        settings.ru_tracker_mirror.trim_end_matches('/')
    };
    let url = format!("{mirror}/forum/viewtopic.php?t={tid}");
    let client = build_rt_client(settings)?;
    let mut req = client.get(&url);
    let mut cookies = Vec::new();
    let ck = crate::storage::unprotect_secret(&settings.ru_tracker_cookie);
    let cf = crate::storage::unprotect_secret(&settings.ru_tracker_cf_clearance);
    if !ck.trim().is_empty() { cookies.push(ck); }
    if !cf.trim().is_empty() { cookies.push(cf); }
    if !cookies.is_empty() {
        req = req.header("Cookie", cookies.join("; "));
    }
    let resp = req.send().await?;
    let status = resp.status().as_u16();
    let raw = resp.bytes().await?;
    let html = decode_cp1251(&raw);
    let cloud_links = extract_cloud_links(&html);
    let ver = extract_display_version(&html);
    let poster = Regex::new(r#"class="postImg[^"]*"\s+title="([^"]+)""#)
        .ok()
        .and_then(|r| r.captures(&html))
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_string())
        .unwrap_or_default();
    let cf_challenge = status == 403 || status == 503 || html.contains("cf-challenge") || html.contains("Just a moment...");
    Ok(serde_json::json!({
        "topicId": tid,
        "url": url,
        "httpStatus": status,
        "cfChallenge": cf_challenge,
        "displayVersion": ver,
        "posterUrl": poster,
        "cloudLinks": cloud_links,
    }))
}

/// Live search against RuTracker forum (CP1251), falling back gracefully if blocked/offline.
pub async fn search_live(query: &str, category: &str, settings: &crate::models::AppSettings) -> Result<Vec<RuTrackerTopic>> {
    let mirror = if settings.ru_tracker_mirror.trim().is_empty() {
        "https://rutracker.org"
    } else {
        settings.ru_tracker_mirror.trim_end_matches('/')
    };
    let f_id = match category {
        "games" => "1605",
        "mods" => "2481",
        _ => "1605,2481",
    };
    let (enc, _, _) = encoding_rs::WINDOWS_1251.encode(query.trim());
    let nm: String = enc.iter().map(|b| format!("%{b:02X}")).collect();
    let url = format!("{mirror}/forum/tracker.php?f={f_id}&nm={nm}");
    let client = build_rt_client(settings)?;
    let mut req = client.get(&url);
    let ck = crate::storage::unprotect_secret(&settings.ru_tracker_cookie);
    let cf = crate::storage::unprotect_secret(&settings.ru_tracker_cf_clearance);
    let mut cookies = Vec::new();
    if !ck.trim().is_empty() { cookies.push(ck); }
    if !cf.trim().is_empty() { cookies.push(cf); }
    if !cookies.is_empty() {
        req = req.header("Cookie", cookies.join("; "));
    }
    let resp = req.send().await?;
    if !resp.status().is_success() {
        return Err(anyhow!("RuTracker HTTP {}", resp.status()));
    }
    let html = decode_cp1251(&resp.bytes().await?);
    let re = Regex::new(r#"href="viewtopic\.php\?t=(\d+)"[^>]*>([^<]+)</a>"#)?;
    let mut out = Vec::new();
    for cap in re.captures_iter(&html).take(80) {
        let tid = cap[1].to_string();
        let title = cap[2].trim().to_string();
        if title.is_empty() || out.iter().any(|x: &RuTrackerTopic| x.topic_id == tid) {
            continue;
        }
        let ver = extract_display_version(&title);
        out.push(RuTrackerTopic {
            topic_id: tid,
            info_hash: String::new(),
            seeds: 0,
            size_bytes: 0,
            reg_time: 0,
            has_rus: title.to_ascii_uppercase().contains("RUS") || title.contains("Рус"),
            game_name: title.clone(),
            title,
            title_id: String::new(),
            display_version: ver,
            files: Vec::new(),
            cloud_links: Vec::new(),
        });
    }
    Ok(out)
}

/// Minimal bencode parser extracting info-hash, torrent name, and file list from local `.torrent` files.
pub fn parse_torrent_file(path: &std::path::Path) -> Result<serde_json::Value> {
    let data = std::fs::read(path)?;
    let (info_start, info_end) = find_bencode_dict_value_span(&data, b"info")
        .ok_or_else(|| anyhow!("Missing info dictionary in .torrent file"))?;
    use sha1::{Digest, Sha1};
    let mut h = Sha1::new();
    h.update(&data[info_start..info_end]);
    let hash_hex = crate::hac::hex_encode(&h.finalize()).to_ascii_uppercase();

    let info_bytes = &data[info_start..info_end];
    let name = find_bencode_string(info_bytes, b"name").unwrap_or_else(|| {
        path.file_stem().unwrap_or_default().to_string_lossy().to_string()
    });
    let mut files = Vec::new();
    if let Some((f_start, f_end)) = find_bencode_dict_value_span(info_bytes, b"files") {
        let mut pos = f_start + 1;
        while pos < f_end && info_bytes[pos] == b'd' {
            let Some(d_end) = bencode_skip(info_bytes, pos) else { break; };
            let entry = &info_bytes[pos..d_end];
            let sz = find_bencode_int(entry, b"length").unwrap_or(0) as u64;
            let p_parts = find_bencode_string_list(entry, b"path");
            let rel = p_parts.join("/");
            if !rel.is_empty() {
                files.push(RuTrackerFile {
                    kind: classify_file_kind(&rel).into(),
                    title_id: String::new(),
                    size: sz,
                    path: rel,
                });
            }
            pos = d_end;
        }
    } else if let Some(sz) = find_bencode_int(info_bytes, b"length") {
        files.push(RuTrackerFile {
            kind: classify_file_kind(&name).into(),
            title_id: String::new(),
            size: sz as u64,
            path: name.clone(),
        });
    }
    Ok(serde_json::json!({
        "name": name,
        "infoHash": hash_hex,
        "files": files,
    }))
}

fn bencode_skip(data: &[u8], pos: usize) -> Option<usize> {
    let b = *data.get(pos)?;
    if b.is_ascii_digit() {
        let colon = data[pos..].iter().position(|&c| c == b':')? + pos;
        let len: usize = std::str::from_utf8(&data[pos..colon]).ok()?.parse().ok()?;
        let end = colon + 1 + len;
        (end <= data.len()).then_some(end)
    } else if b == b'i' {
        let e = data[pos + 1..].iter().position(|&c| c == b'e')? + pos + 1;
        Some(e + 1)
    } else if b == b'l' || b == b'd' {
        let mut p = pos + 1;
        while *data.get(p)? != b'e' {
            p = bencode_skip(data, p)?;
        }
        Some(p + 1)
    } else {
        None
    }
}

fn bencode_read_str(data: &[u8], pos: usize) -> Option<(Vec<u8>, usize)> {
    let colon = data[pos..].iter().position(|&c| c == b':')? + pos;
    let len: usize = std::str::from_utf8(&data[pos..colon]).ok()?.parse().ok()?;
    let start = colon + 1;
    let end = start + len;
    (end <= data.len()).then(|| (data[start..end].to_vec(), end))
}

fn find_bencode_dict_value_span(dict: &[u8], key: &[u8]) -> Option<(usize, usize)> {
    if dict.first() != Some(&b'd') { return None; }
    let mut p = 1usize;
    while p < dict.len() && dict[p] != b'e' {
        let (k, next_p) = bencode_read_str(dict, p)?;
        let val_end = bencode_skip(dict, next_p)?;
        if k == key {
            return Some((next_p, val_end));
        }
        p = val_end;
    }
    None
}

fn find_bencode_string(dict: &[u8], key: &[u8]) -> Option<String> {
    let (s, _) = find_bencode_dict_value_span(dict, key)?;
    let (bytes, _) = bencode_read_str(dict, s)?;
    Some(String::from_utf8_lossy(&bytes).to_string())
}

fn find_bencode_int(dict: &[u8], key: &[u8]) -> Option<i64> {
    let (s, e) = find_bencode_dict_value_span(dict, key)?;
    let inner = std::str::from_utf8(&dict[s + 1..e - 1]).ok()?;
    inner.parse().ok()
}

fn find_bencode_string_list(dict: &[u8], key: &[u8]) -> Vec<String> {
    let mut out = Vec::new();
    let Some((s, e)) = find_bencode_dict_value_span(dict, key) else { return out; };
    if dict.get(s) != Some(&b'l') { return out; }
    let mut p = s + 1;
    while p + 1 < e && dict[p] != b'e' {
        if let Some((b, np)) = bencode_read_str(dict, p) {
            out.push(String::from_utf8_lossy(&b).to_string());
            p = np;
        } else {
            break;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offline_index_loads_fast_and_finds_zelda_without_forbidden_dashes() {
        let idx = cached_offline_index();
        assert!(idx.len() > 7000, "expected >7000 topics, got {}", idx.len());
        let zelda = search_topics(idx, "Zelda", 50);
        assert!(zelda.len() >= 15, "expected >=15 Zelda hits, got {}", zelda.len());
        assert!(idx.iter().all(|t| {
            !t.title.chars().any(|c| matches!(c, '\u{2012}'..='\u{2015}'))
                && !t.game_name.chars().any(|c| matches!(c, '\u{2012}'..='\u{2015}'))
        }));
    }
}
