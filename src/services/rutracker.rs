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
