//! RuTracker offline gzip index (7,301 Switch releases, auto-enriched), live CP1251 search,
//! Cloudflare/Google DoH resolver, mirror fallback, login, cascading `.torrent`/viewtorrent file fetching,
//! multi-game slot splitter, 10 cloud link resolvers, and catalog update matcher.
use std::collections::HashMap;
use std::io::Read;
use std::net::{IpAddr, SocketAddr};
use std::path::Path;
use std::sync::{Arc, OnceLock, RwLock};
use std::time::Duration;

use anyhow::{anyhow, Result};
use flate2::read::GzDecoder;
use regex::Regex;
use reqwest::dns::{Addrs, Name, Resolve, Resolving};
use serde_json::{json, Value};

use crate::models::{AppSettings, CatalogItem, CloudLink, RuTrackerFile, RuTrackerTopic};

const EMBEDDED_INDEX_GZ: &[u8] = include_bytes!("../../Assets/rutracker_switch_index.json.gz");
const MIRRORS: [&str; 3] = ["https://rutracker.org", "https://rutracker.net", "https://rutracker.nl"];

static OFFLINE_INDEX: OnceLock<Vec<RuTrackerTopic>> = OnceLock::new();
static DOH_CACHE: OnceLock<RwLock<HashMap<String, Vec<IpAddr>>>> = OnceLock::new();

fn doh_cache() -> &'static RwLock<HashMap<String, Vec<IpAddr>>> {
    DOH_CACHE.get_or_init(|| RwLock::new(HashMap::new()))
}

struct StormDohResolver;

impl Resolve for StormDohResolver {
    fn resolve(&self, name: Name) -> Resolving {
        let host = name.as_str().to_string();
        Box::pin(async move {
            if let Ok(ip) = host.parse::<IpAddr>() {
                let addrs: Addrs = Box::new(vec![SocketAddr::new(ip, 0)].into_iter());
                return Ok(addrs);
            }
            if let Ok(g) = doh_cache().read() {
                if let Some(ips) = g.get(&host) {
                    if !ips.is_empty() {
                        let addrs: Addrs = Box::new(ips.iter().map(|&ip| SocketAddr::new(ip, 0)).collect::<Vec<_>>().into_iter());
                        return Ok(addrs);
                    }
                }
            }
            if let Ok(c) = reqwest::Client::builder().timeout(Duration::from_secs(5)).build() {
                let urls = [
                    format!("https://cloudflare-dns.com/dns-query?name={host}&type=A"),
                    format!("https://dns.google/resolve?name={host}&type=A"),
                ];
                for u in urls {
                    if let Ok(resp) = c.get(&u).header("Accept", "application/dns-json").send().await {
                        if let Ok(val) = resp.json::<Value>().await {
                            let ips: Vec<IpAddr> = val
                                .get("Answer")
                                .and_then(|v| v.as_array())
                                .map(|arr| {
                                    arr.iter()
                                        .filter(|a| a.get("type").and_then(|t| t.as_u64()) == Some(1))
                                        .filter_map(|a| a.get("data").and_then(|d| d.as_str()).and_then(|s| s.parse().ok()))
                                        .collect()
                                })
                                .unwrap_or_default();
                            if !ips.is_empty() {
                                if let Ok(mut w) = doh_cache().write() {
                                    w.insert(host.clone(), ips.clone());
                                }
                                let addrs: Addrs = Box::new(ips.into_iter().map(|ip| SocketAddr::new(ip, 0)).collect::<Vec<_>>().into_iter());
                                return Ok(addrs);
                            }
                        }
                    }
                }
            }
            let sys: Vec<SocketAddr> = tokio::net::lookup_host((host.as_str(), 0)).await?.collect();
            let addrs: Addrs = Box::new(sys.into_iter());
            Ok(addrs)
        })
    }
}

pub fn cached_offline_index() -> &'static [RuTrackerTopic] {
    OFFLINE_INDEX.get_or_init(load_offline_index)
}

fn sanitize_dashes(s: &str) -> String {
    if !s.chars().any(|c| matches!(c, '\u{2012}'..='\u{2015}')) {
        return s.to_string();
    }
    s.chars()
        .map(|c| if matches!(c, '\u{2012}'..='\u{2015}') { '-' } else { c })
        .collect()
}

pub fn clean_title_to_game(raw: &str) -> String {
    static BRACKET_RE: OnceLock<Regex> = OnceLock::new();
    let re = BRACKET_RE.get_or_init(|| Regex::new(r"\[[^\]]*\]|\([^)]*\)").expect("bracket regex"));
    let stripped = re.replace_all(raw, " ");
    let cleaned = stripped
        .split(['/', '|'])
        .next()
        .unwrap_or(&stripped)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    sanitize_dashes(if cleaned.is_empty() { raw } else { &cleaned })
}

pub fn extract_title_id(text: &str) -> String {
    static TID_RE: OnceLock<Regex> = OnceLock::new();
    let re = TID_RE.get_or_init(|| Regex::new(r"\b(0[14][0-9A-Fa-f]{14})\b").expect("tid regex"));
    re.captures(text)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_ascii_uppercase())
        .unwrap_or_default()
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
            let tt = sanitize_dashes(t.get("tt").or_else(|| t.get("n")).and_then(|x| x.as_str()).unwrap_or(""));
            let g_raw = t.get("g").and_then(|x| x.as_str()).unwrap_or("");
            let g = if g_raw.is_empty() { clean_title_to_game(&tt) } else { sanitize_dashes(g_raw) };
            let files: Vec<RuTrackerFile> = t
                .get("f")
                .and_then(|x| x.as_array())
                .map(|fa| {
                    fa.iter()
                        .filter_map(|fe| {
                            if let Some(arr) = fe.as_array() {
                                let path = arr.first().and_then(|x| x.as_str()).unwrap_or("").to_string();
                                if path.is_empty() { return None; }
                                let sz = arr.get(1).and_then(|x| x.as_u64()).unwrap_or(0);
                                let tid = arr.get(2).and_then(|x| x.as_str()).unwrap_or("").to_ascii_uppercase();
                                let kind = arr.get(3).and_then(|x| x.as_str()).unwrap_or_else(|| classify_file_kind(&path)).to_string();
                                return Some(RuTrackerFile { path, size: sz, title_id: tid, kind });
                            }
                            let path = fe.get("p").and_then(|x| x.as_str()).unwrap_or("").to_string();
                            if path.is_empty() { return None; }
                            Some(RuTrackerFile {
                                kind: classify_file_kind(&path).into(),
                                size: fe.get("s").and_then(|x| x.as_u64()).unwrap_or(0),
                                title_id: fe.get("t").and_then(|x| x.as_str()).unwrap_or("").to_ascii_uppercase(),
                                path,
                            })
                        })
                        .collect()
                })
                .unwrap_or_default();
            let raw_tid = t.get("tid").and_then(|x| x.as_str()).unwrap_or("");
            let title_id = if raw_tid.is_empty() { extract_title_id(&tt) } else { raw_tid.to_ascii_uppercase() };
            let display_version = extract_display_version(&tt);
            let up = tt.to_ascii_uppercase();
            RuTrackerTopic {
                topic_id: t.get("t").map(|x| x.to_string().trim_matches('"').to_string()).unwrap_or_default(),
                info_hash: t.get("h").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                seeds: t.get("sd").and_then(|x| x.as_u64()).unwrap_or(0) as u32,
                size_bytes: t.get("sz").and_then(|x| x.as_u64()).unwrap_or(0),
                reg_time: t.get("rt").and_then(|x| x.as_i64()).unwrap_or(0),
                has_rus: up.contains("RUS") || tt.contains("Рус") || tt.contains("рус"),
                title: tt,
                game_name: g,
                title_id,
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

pub fn extract_display_version(text: &str) -> String {
    static VER_RE: OnceLock<Regex> = OnceLock::new();
    static BRACKET_VER_RE: OnceLock<Regex> = OnceLock::new();
    let re = VER_RE.get_or_init(|| {
        Regex::new(r"(?i)\b(?:v|ver\.?|version|upd\.?|update|версия)\s*[:.]?\s*(\d+(?:\.\d+){1,5})").expect("valid version regex")
    });
    let bre = BRACKET_VER_RE.get_or_init(|| {
        Regex::new(r"[\[(]\s*(\d+\.\d+(?:\.\d+){0,3})\s*[\])]").expect("valid bracket version regex")
    });
    for line in text.lines() {
        let low = line.to_ascii_lowercase();
        if low.contains("hos ") || low.contains("atmosphere") || low.contains("yuzu") || low.contains("ryujinx") || low.contains("eden") || low.contains("citron") {
            continue;
        }
        if let Some(m) = re.captures(line).and_then(|c| c.get(1)) {
            return m.as_str().to_string();
        }
        if let Some(m) = bre.captures(line).and_then(|c| c.get(1)) {
            return m.as_str().to_string();
        }
    }
    String::new()
}

pub fn extract_dlc_count(text: &str) -> u32 {
    static DLC_RE: OnceLock<Regex> = OnceLock::new();
    let re = DLC_RE.get_or_init(|| Regex::new(r"(?i)(?:\+\s*)?(\d{1,3})\s*DLC\b").expect("valid dlc regex"));
    re.captures(text)
        .and_then(|c| c.get(1))
        .and_then(|m| m.as_str().parse::<u32>().ok())
        .unwrap_or(0)
}

pub fn normalize_game_key(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        if matches!(ch, '™' | '®' | '©' | ':' | '-' | '_' | '\'' | '"' | ',' | '.' | '!' | '?' | '/') {
            out.push(' ');
        } else if ch == '(' || ch == '[' {
            break;
        } else if ch.is_alphanumeric() || ch == ' ' {
            for lc in ch.to_lowercase() { out.push(lc); }
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn extract_cloud_links(text: &str) -> Vec<CloudLink> {
    static PATTERNS: OnceLock<Vec<(&'static str, Regex)>> = OnceLock::new();
    let pats = PATTERNS.get_or_init(|| {
        vec![
            ("Yandex.Disk", Regex::new(r#"https?://(?:disk\.yandex\.[a-z]+|yadi\.sk)/[^\s"'<>]+"#).unwrap()),
            ("Google Drive", Regex::new(r#"https?://drive\.google\.com/[^\s"'<>]+"#).unwrap()),
            ("MEGA", Regex::new(r#"https?://mega\.nz/[^\s"'<>]+"#).unwrap()),
            ("MediaFire", Regex::new(r#"https?://(?:www\.)?mediafire\.com/[^\s"'<>]+"#).unwrap()),
            ("Dropbox", Regex::new(r#"https?://(?:www\.)?dropbox\.com/[^\s"'<>]+"#).unwrap()),
            ("PixelDrain", Regex::new(r#"https?://pixeldrain\.com/[^\s"'<>]+"#).unwrap()),
            ("Mail.ru Cloud", Regex::new(r#"https?://cloud\.mail\.ru/public/[^\s"'<>]+"#).unwrap()),
            ("WDfiles", Regex::new(r#"https?://wdfiles\.ru/[^\s"'<>]+"#).unwrap()),
            ("WorkUpload", Regex::new(r#"https?://workupload\.com/file/[^\s"'<>]+"#).unwrap()),
            ("GitHub Releases", Regex::new(r#"https?://github\.com/[^/\s]+/[^/\s]+/releases/[^\s"'<>]+"#).unwrap()),
            ("GoFile", Regex::new(r#"https?://gofile\.io/d/[^\s"'<>]+"#).unwrap()),
            ("Catbox", Regex::new(r#"https?://files\.catbox\.moe/[^\s"'<>]+"#).unwrap()),
            ("1fichier", Regex::new(r#"https?://1fichier\.com/\?[^\s"'<>]+"#).unwrap()),
            ("ModsFire", Regex::new(r#"https?://modsfire\.com/[^\s"'<>]+"#).unwrap()),
            ("Send.cm", Regex::new(r#"https?://send\.cm/[^\s"'<>]+"#).unwrap()),
        ]
    });
    let mut out = Vec::new();
    for (provider, re) in pats {
        for m in re.find_iter(text) {
            let u = m.as_str().trim_end_matches([')', ']', ',', '.', ';']).to_string();
            if !out.iter().any(|l: &CloudLink| l.url == u) {
                out.push(CloudLink { provider: (*provider).into(), url: u, label: (*provider).into() });
            }
        }
    }
    out
}

pub async fn resolve_cloud_direct_url(client: &reqwest::Client, url: &str) -> Result<String> {
    let low = url.to_ascii_lowercase();
    if low.contains("pixeldrain.com/u/") {
        let id = url.split("/u/").nth(1).unwrap_or("").split(['?', '#']).next().unwrap_or("");
        return Ok(format!("https://pixeldrain.com/api/file/{id}?download"));
    }
    if low.contains("pixeldrain.com/l/") {
        let id = url.split("/l/").nth(1).unwrap_or("").split(['?', '#', '/']).next().unwrap_or("");
        return Ok(format!("https://pixeldrain.com/api/list/{id}/zip"));
    }
    if low.contains("disk.yandex.") || low.contains("yadi.sk/") {
        let api = format!(
            "https://cloud-api.yandex.net/v1/disk/public/resources/download?public_key={}",
            url::form_urlencoded::byte_serialize(url.as_bytes()).collect::<String>()
        );
        let val: Value = client.get(api).send().await?.json().await?;
        if let Some(href) = val.get("href").and_then(|v| v.as_str()) {
            return Ok(href.to_string());
        }
    }
    if low.contains("files.catbox.moe/") {
        return Ok(url.to_string());
    }
    if low.contains("gofile.io/d/") {
        let id = url.split("/d/").nth(1).unwrap_or("").split(['?', '#', '/']).next().unwrap_or("");
        if !id.is_empty() {
            if let Ok(acc) = client.post("https://api.gofile.io/accounts").send().await {
                if let Ok(av) = acc.json::<Value>().await {
                    if let Some(tok) = av.pointer("/data/token").and_then(|v| v.as_str()) {
                        let content_url = format!("https://api.gofile.io/contents/{id}?wt=4fd6sg89d7s6");
                        if let Ok(cv) = client.get(&content_url).bearer_auth(tok).send().await {
                            if let Ok(cvj) = cv.json::<Value>().await {
                                if let Some(children) = cvj.pointer("/data/children").and_then(|v| v.as_object()) {
                                    if let Some(first) = children.values().next() {
                                        if let Some(link) = first.get("link").and_then(|v| v.as_str()) {
                                            return Ok(link.to_string());
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if low.contains("modsfire.com/") {
        if let Ok(html) = client.get(url).send().await.and_then(|r| Ok(r)).map(|r| r) {
            if let Ok(text) = html.text().await {
                let re = Regex::new(r#"https?://[^"'\s<>]*modsfire\.com/d/[^"'\s<>]+"#)?;
                if let Some(m) = re.find(&text) {
                    return Ok(m.as_str().to_string());
                }
            }
        }
    }
    if low.contains("send.cm/") {
        if let Ok(resp) = client.get(url).send().await {
            if let Ok(text) = resp.text().await {
                let re = Regex::new(r#"https?://[^"'\s<>]*send\.cm/[^"'\s<>]*\.(?:zip|7z|rar|nsp|nsz|xci|xcz)"#)?;
                if let Some(m) = re.find(&text) {
                    return Ok(m.as_str().to_string());
                }
            }
        }
    }
    if low.contains("1fichier.com/") {
        if let Ok(resp) = client.get(url).send().await {
            if let Ok(text) = resp.text().await {
                let re = Regex::new(r#"https?://[a-z0-9\-]+\.1fichier\.com/[A-Za-z0-9]+"#)?;
                if let Some(m) = re.find(&text) {
                    return Ok(m.as_str().to_string());
                }
            }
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
    if low.contains("cloud.mail.ru/public/") {
        let weblink = url.split("/public/").nth(1).unwrap_or("").trim_end_matches('/').split('?').next().unwrap_or("");
        if !weblink.is_empty() {
            let disp: Value = client.get("https://cloud.mail.ru/api/v2/dispatcher?api=2").send().await?.json().await?;
            let base = disp.pointer("/body/weblink_get/0/url").and_then(|v| v.as_str()).unwrap_or("");
            if !base.is_empty() {
                let info_url = format!("https://cloud.mail.ru/api/v2/file?weblink={weblink}&api=2");
                if let Ok(info) = client.get(&info_url).send().await?.json::<Value>().await {
                    if info.pointer("/body/kind").and_then(|v| v.as_str()) == Some("folder") {
                        let f_url = format!("https://cloud.mail.ru/api/v2/folder?weblink={weblink}&api=2");
                        if let Ok(fv) = client.get(&f_url).send().await?.json::<Value>().await {
                            if let Some(list) = fv.pointer("/body/list").and_then(|v| v.as_array()) {
                                let picked = list
                                    .iter()
                                    .filter(|it| {
                                        let n = it.get("name").and_then(|x| x.as_str()).unwrap_or("").to_ascii_lowercase();
                                        n.ends_with(".zip") || n.ends_with(".7z") || n.ends_with(".rar")
                                            || n.ends_with(".nsp") || n.ends_with(".nsz") || n.ends_with(".xci")
                                    })
                                    .max_by_key(|it| it.get("name").and_then(|x| x.as_str()).unwrap_or(""));
                                if let Some(item) = picked {
                                    if let Some(wl) = item.get("weblink").and_then(|x| x.as_str()) {
                                        return Ok(format!("{base}/{wl}"));
                                    }
                                }
                            }
                        }
                    } else {
                        return Ok(format!("{base}/{weblink}"));
                    }
                }
            }
        }
    }
    if low.contains("github.com/") && low.contains("/releases") {
        if let Some((owner, repo, tag)) = parse_github_release_url(url) {
            let api = match tag {
                Some(t) => format!("https://api.github.com/repos/{owner}/{repo}/releases/tags/{t}"),
                None => format!("https://api.github.com/repos/{owner}/{repo}/releases/latest"),
            };
            let rel: Value = client
                .get(&api)
                .header("Accept", "application/vnd.github+json")
                .header("User-Agent", "STORM_SWITCH_BOX")
                .send()
                .await?
                .json()
                .await?;
            if let Some(assets) = rel.get("assets").and_then(|v| v.as_array()) {
                for a in assets {
                    let name = a.get("name").and_then(|v| v.as_str()).unwrap_or("").to_ascii_lowercase();
                    if name.ends_with(".zip") || name.ends_with(".7z") || name.ends_with(".rar")
                        || name.ends_with(".nsp") || name.ends_with(".nsz") || name.ends_with(".xci")
                    {
                        if let Some(dl) = a.get("browser_download_url").and_then(|v| v.as_str()) {
                            return Ok(dl.to_string());
                        }
                    }
                }
            }
        }
    }
    if low.contains("mega.nz/") || low.contains("mega.co.nz/") {
        if let Some((id, key_b64)) = parse_mega_file_url(url) {
            let info = resolve_mega_download(&client, &id, &key_b64).await?;
            return Ok(format!("mega-resolved://{}#{}|{}", info.url, key_b64, info.filename));
        }
    }
    Err(anyhow!("Could not resolve direct URL for cloud link: {url}"))
}

#[derive(Debug, Clone)]
pub struct MegaFileInfo {
    pub url: String,
    pub filename: String,
    pub aes_key: [u8; 16],
    pub iv_prefix: [u8; 8],
}

pub fn parse_github_release_url(url: &str) -> Option<(String, String, Option<String>)> {
    let parsed = url::Url::parse(url).ok()?;
    let segs: Vec<&str> = parsed.path_segments()?.collect();
    if segs.len() < 3 || segs[2] != "releases" {
        return None;
    }
    let owner = segs[0].to_string();
    let repo = segs[1].to_string();
    let tag = if segs.len() >= 5 && segs[3] == "tag" {
        Some(segs[4].to_string())
    } else {
        None
    };
    Some((owner, repo, tag))
}

pub fn parse_mega_file_url(url: &str) -> Option<(String, String)> {
    // mega.nz/file/<id>#<key> or mega.nz/#!<id>!<key>
    if let Some(idx) = url.find("/file/") {
        let rest = &url[idx + 6..];
        let (id, key) = rest.split_once('#')?;
        let clean_key = key.split(['?', '&', '/']).next()?;
        if !id.is_empty() && !clean_key.is_empty() {
            return Some((id.to_string(), clean_key.to_string()));
        }
    }
    if let Some(idx) = url.find("#!") {
        let rest = &url[idx + 2..];
        let (id, key) = rest.split_once('!')?;
        let clean_key = key.split(['?', '&', '/']).next()?;
        if !id.is_empty() && !clean_key.is_empty() {
            return Some((id.to_string(), clean_key.to_string()));
        }
    }
    None
}

pub fn derive_mega_key(key_b64url: &str) -> Result<([u8; 16], [u8; 8])> {
    use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
    let clean = key_b64url.trim_end_matches('=');
    let raw = URL_SAFE_NO_PAD.decode(clean).map_err(|e| anyhow!("Invalid MEGA key: {e}"))?;
    if raw.len() < 32 {
        return Err(anyhow!("MEGA key too short: {} bytes", raw.len()));
    }
    let mut aes_key = [0u8; 16];
    for i in 0..16 {
        aes_key[i] = raw[i] ^ raw[i + 16];
    }
    let mut iv_prefix = [0u8; 8];
    iv_prefix.copy_from_slice(&raw[16..24]);
    Ok((aes_key, iv_prefix))
}

pub fn decrypt_mega_attributes(at_b64url: &str, aes_key: &[u8; 16]) -> Option<String> {
    use aes::cipher::{BlockDecryptMut, KeyIvInit};
    use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
    let clean = at_b64url.trim_end_matches('=');
    let mut buf = URL_SAFE_NO_PAD.decode(clean).ok()?;
    if buf.len() % 16 != 0 || buf.is_empty() {
        return None;
    }
    let zero_iv = [0u8; 16];
    let mut dec = cbc::Decryptor::<aes::Aes128>::new(aes_key.into(), (&zero_iv).into());
    for chunk in buf.chunks_mut(16) {
        dec.decrypt_block_mut(chunk.into());
    }
    let txt = String::from_utf8_lossy(&buf);
    let json_part = txt.strip_prefix("MEGA")?;
    let trimmed = json_part.trim_end_matches('\0');
    let v: Value = serde_json::from_str(trimmed).ok()?;
    v.get("n").and_then(|x| x.as_str()).map(|s| s.to_string())
}

pub async fn resolve_mega_download(client: &reqwest::Client, id: &str, key_b64url: &str) -> Result<MegaFileInfo> {
    let (aes_key, iv_prefix) = derive_mega_key(key_b64url)?;
    let req_id: u32 = rand::random::<u32>() % 9_000_000 + 1_000_000;
    let body = serde_json::json!([{ "a": "g", "g": 1, "p": id }]);
    let resp: Value = client
        .post(format!("https://g.api.mega.co.nz/cs?id={req_id}"))
        .json(&body)
        .send()
        .await?
        .json()
        .await?;
    let url = resp
        .pointer("/0/g")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow!("MEGA API did not return download URL"))?
        .to_string();
    let filename = resp
        .pointer("/0/at")
        .and_then(|v| v.as_str())
        .and_then(|at| decrypt_mega_attributes(at, &aes_key))
        .unwrap_or_else(|| format!("mega_{id}.bin"));
    Ok(MegaFileInfo { url, filename, aes_key, iv_prefix })
}

/// Streams a MEGA encrypted HTTP body to `dest_path` decrypting on-the-fly with AES-128-CTR.
pub async fn download_mega_stream_to_file(
    client: &reqwest::Client,
    info: &MegaFileInfo,
    dest_path: &Path,
) -> Result<u64> {
    use aes::cipher::{KeyIvInit, StreamCipher};
    use futures_util::StreamExt;
    use tokio::io::AsyncWriteExt;
    let resp = client.get(&info.url).send().await?;
    if !resp.status().is_success() {
        return Err(anyhow!("MEGA CDN HTTP {}", resp.status()));
    }
    let mut iv = [0u8; 16];
    iv[0..8].copy_from_slice(&info.iv_prefix);
    let mut cipher = ctr::Ctr128BE::<aes::Aes128>::new((&info.aes_key).into(), (&iv).into());
    if let Some(p) = dest_path.parent() { tokio::fs::create_dir_all(p).await?; }
    let mut file = tokio::fs::File::create(dest_path).await?;
    let mut stream = resp.bytes_stream();
    let mut written = 0u64;
    while let Some(chunk) = stream.next().await {
        let mut buf = chunk?.to_vec();
        cipher.apply_keystream(&mut buf);
        file.write_all(&buf).await?;
        written += buf.len() as u64;
    }
    file.flush().await?;
    Ok(written)
}

pub fn load_seeding_state(path: &Path) -> Vec<crate::models::PersistedSeedingRecord> {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|t| serde_json::from_str::<Vec<crate::models::PersistedSeedingRecord>>(t.trim_start_matches('\u{feff}')).ok())
        .unwrap_or_default()
}

pub fn save_seeding_state(path: &Path, records: &[crate::models::PersistedSeedingRecord]) -> Result<()> {
    let data = serde_json::to_vec_pretty(records)?;
    crate::storage::atomic_write_bytes(path, &data)
}

pub fn check_catalog_updates(
    catalog: &mut [CatalogItem],
    topics: &[RuTrackerTopic],
    skipped: &HashMap<String, String>,
) -> usize {
    let mut found = 0usize;
    for item in catalog.iter_mut() {
        // Keep TitleDB outdated info if present; refresh RuTracker fields cleanly
        let keep_tdb_ver = item.update_source == "TitleDB" && item.is_outdated;
        if !keep_tdb_ver {
            item.available_update_version.clear();
            item.available_update_dlc = 0;
        }
        item.update_topic_id.clear();
        item.update_skipped = false;
        if item.title_id.is_empty() && item.title_en.is_empty() { continue; }
        let tid_up = item.title_id.to_ascii_uppercase();
        let base_tid = if tid_up.len() == 16 { format!("{}000", &tid_up[..13]) } else { tid_up.clone() };
        let norm_en = normalize_game_key(&item.title_en);
        let norm_ru = normalize_game_key(&item.title_ru);
        let matched = topics
            .iter()
            .filter(|t| {
                let t_tid = t.title_id.to_ascii_uppercase();
                let tid_hit = !tid_up.is_empty() && !t_tid.is_empty() && (t_tid == tid_up || t_tid == base_tid);
                if tid_hit { return true; }
                let ng = normalize_game_key(&t.game_name);
                if norm_en.len() >= 5 && !ng.is_empty() && (ng == norm_en || ng.starts_with(&norm_en) && norm_en.len() >= 10) {
                    return true;
                }
                if norm_ru.len() >= 5 && !ng.is_empty() && ng == norm_ru {
                    return true;
                }
                false
            })
            .max_by_key(|t| t.reg_time);
        if let Some(topic) = matched {
            let file_dlc = topic.files.iter().filter(|f| f.kind == "DLC").count() as u32;
            let title_dlc = extract_dlc_count(&topic.title);
            let dlc_in_topic = file_dlc.max(title_dlc);
            let topic_ver = if !topic.display_version.is_empty() {
                topic.display_version.clone()
            } else {
                extract_display_version(&topic.title)
            };
            let newer_ver = !topic_ver.is_empty()
                && topic_ver != item.display_version
                && compare_dotted_versions(&topic_ver, &item.display_version) > 0;
            let newer_dlc = dlc_in_topic > item.dlc_count;
            item.update_topic_id = topic.topic_id.clone();
            if newer_ver || newer_dlc {
                let sig = format!("{topic_ver}:{dlc_in_topic}");
                item.available_update_version = if newer_ver { topic_ver } else { item.available_update_version.clone() };
                item.available_update_dlc = dlc_in_topic;
                item.update_source = "RuTracker".into();
                let is_skip = skipped.get(&base_tid)
                    .or_else(|| skipped.get(&tid_up))
                    .map(|s| s == &sig || s.replace('|', ":") == sig)
                    .unwrap_or(false);
                if is_skip {
                    item.update_skipped = true;
                } else {
                    found += 1;
                }
            } else if keep_tdb_ver {
                let sig = format!("{}:{}", item.available_update_version, item.dlc_total);
                if skipped.get(&base_tid).or_else(|| skipped.get(&tid_up)).map(|s| s == &sig || s.replace('|', ":") == sig).unwrap_or(false) {
                    item.update_skipped = true;
                } else {
                    found += 1;
                }
            }
        } else if keep_tdb_ver {
            let sig = format!("{}:{}", item.available_update_version, item.dlc_total);
            if skipped.get(&base_tid).or_else(|| skipped.get(&tid_up)).map(|s| s == &sig || s.replace('|', ":") == sig).unwrap_or(false) {
                item.update_skipped = true;
            } else {
                found += 1;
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
        if va != vb { return if va > vb { 1 } else { -1 }; }
    }
    0
}

pub fn build_rt_client(settings: &AppSettings) -> Result<reqwest::Client> {
    let mut b = reqwest::Client::builder()
        .timeout(Duration::from_secs(18))
        .user_agent(&settings.ru_tracker_user_agent);
    if settings.ru_tracker_use_doh && settings.ru_tracker_proxy.trim().is_empty() {
        b = b.dns_resolver(Arc::new(StormDohResolver));
    }
    if !settings.ru_tracker_proxy.trim().is_empty() {
        if let Ok(p) = reqwest::Proxy::all(settings.ru_tracker_proxy.trim()) {
            b = b.proxy(p);
        }
    }
    Ok(b.build()?)
}

fn cookie_header_value(settings: &AppSettings) -> String {
    let mut parts = Vec::new();
    let ck = crate::storage::unprotect_secret(&settings.ru_tracker_cookie);
    let cf = crate::storage::unprotect_secret(&settings.ru_tracker_cf_clearance);
    let ck_t = ck.trim();
    if !ck_t.is_empty() {
        if ck_t.contains('=') { parts.push(ck_t.to_string()); } else { parts.push(format!("bb_session={ck_t}")); }
    }
    let cf_t = cf.trim();
    if !cf_t.is_empty() {
        if cf_t.contains('=') { parts.push(cf_t.to_string()); } else { parts.push(format!("cf_clearance={cf_t}")); }
    }
    parts.join("; ")
}

fn mirror_list(settings: &AppSettings) -> Vec<String> {
    let mut list = Vec::new();
    let pref = settings.ru_tracker_mirror.trim().trim_end_matches('/');
    if !pref.is_empty() { list.push(pref.to_string()); }
    for m in MIRRORS {
        if !list.iter().any(|x| x.eq_ignore_ascii_case(m)) {
            list.push(m.to_string());
        }
    }
    list
}

fn decode_cp1251(bytes: &[u8]) -> String {
    let (cow, _, _) = encoding_rs::WINDOWS_1251.decode(bytes);
    sanitize_dashes(&cow)
}

pub fn classify_file_kind(path: &str) -> &'static str {
    let upper = path.to_ascii_uppercase();
    if upper.contains("UNLOCKER") { "UNLOCKER" }
    else if upper.contains("DLC") || upper.contains("[DLC") { "DLC" }
    else if upper.contains("SAVE") || upper.contains("СЭЙВ") || upper.contains("СОХРАН") { "SAVES" }
    else if upper.ends_with(".TXT") || upper.ends_with(".NFO") || upper.ends_with(".MD") || upper.ends_with(".PDF") { "INFO" }
    else if upper.contains("[MOD") || upper.contains("ROMFS") || upper.contains("EXEFS") || (upper.contains("RUS") && upper.contains("PATCH")) || upper.contains("РУСИФИК") { "MOD" }
    else if upper.contains("[V") && !upper.contains("[V0]") && !upper.contains("[0]") { "UPDATE" }
    else if upper.ends_with(".NSP") || upper.ends_with(".NSZ") || upper.ends_with(".XCI") || upper.ends_with(".XCZ") || upper.ends_with(".NUP") { "BASE" }
    else { "OTHER" }
}

/// Performs CP1251 login POST to RuTracker and returns `bb_session` cookie value if successful.
pub async fn login_rutracker(username: &str, password: &str, settings: &AppSettings) -> Result<String> {
    let client = build_rt_client(settings)?;
    let (eu, _, _) = encoding_rs::WINDOWS_1251.encode(username.trim());
    let (ep, _, _) = encoding_rs::WINDOWS_1251.encode(password);
    let enc = |b: &[u8]| b.iter().map(|x| format!("%{x:02X}")).collect::<String>();
    let body = format!("login_username={}&login_password={}&login=%C2%F5%EE%E4", enc(&eu), enc(&ep));
    for mirror in mirror_list(settings) {
        let url = format!("{mirror}/forum/login.php");
        let mut req = client.post(&url)
            .header("Content-Type", "application/x-www-form-urlencoded")
            .header("Referer", format!("{mirror}/forum/index.php"))
            .body(body.clone());
        let ck = cookie_header_value(settings);
        if !ck.is_empty() { req = req.header("Cookie", ck); }
        if let Ok(resp) = req.send().await {
            for hv in resp.headers().get_all(reqwest::header::SET_COOKIE).iter() {
                if let Ok(s) = hv.to_str() {
                    if let Some(pair) = s.split(';').next() {
                        if pair.trim().starts_with("bb_session=") {
                            return Ok(pair.trim().to_string());
                        }
                    }
                }
            }
        }
    }
    Err(anyhow!("RuTracker login failed: bb_session not returned (check credentials or complete Cloudflare check)"))
}

fn isolate_post_body_before_spoilers(html: &str) -> &str {
    let start = html.find(r#"class="post_body""#).or_else(|| html.find("class='post_body'")).unwrap_or(0);
    let slice = &html[start..];
    let end = slice.find(r#"class="sp-wrap""#).or_else(|| slice.find("class=\"post-align")).unwrap_or(slice.len().min(32_000));
    &slice[..end]
}

fn strip_html_tags(s: &str) -> String {
    static TAG_RE: OnceLock<Regex> = OnceLock::new();
    let re = TAG_RE.get_or_init(|| Regex::new(r"<[^>]+>").expect("tag regex"));
    re.replace_all(s, " ").replace("&nbsp;", " ").replace("&amp;", "&")
}

fn extract_poster_url(body_html: &str) -> String {
    static POSTER_RE1: OnceLock<Regex> = OnceLock::new();
    static POSTER_RE2: OnceLock<Regex> = OnceLock::new();
    let r1 = POSTER_RE1.get_or_init(|| Regex::new(r#"class="postImg[^"]*"[^>]*title="([^"]+)""#).unwrap());
    let r2 = POSTER_RE2.get_or_init(|| Regex::new(r#"title="([^"]+)"[^>]*class="postImg[^"]*""#).unwrap());
    for cap in r1.captures_iter(body_html).chain(r2.captures_iter(body_html)) {
        let u = cap[1].trim();
        let low = u.to_ascii_lowercase();
        if u.starts_with("http") && !low.contains("avatar") && !low.contains("smile") && !low.contains("static.rutracker") {
            return u.to_string();
        }
    }
    String::new()
}

/// Live inspection of RuTracker topic HTML (body + comment pages) and optional `.torrent`/`viewtorrent` file list.
pub async fn inspect_topic_live(topic_id: &str, settings: &AppSettings) -> Result<Value> {
    let tid = topic_id.trim().trim_start_matches('t');
    let client = build_rt_client(settings)?;
    let ck = cookie_header_value(settings);
    let mut last_err = String::new();
    for mirror in mirror_list(settings) {
        let url = format!("{mirror}/forum/viewtopic.php?t={tid}");
        let mut req = client.get(&url);
        if !ck.is_empty() { req = req.header("Cookie", &ck); }
        match req.send().await {
            Ok(resp) => {
                let status = resp.status().as_u16();
                let html = decode_cp1251(&resp.bytes().await.unwrap_or_default());
                let cf_challenge = status == 403 || status == 503 || html.contains("cf-challenge") || html.contains("Just a moment...");
                let body_head = isolate_post_body_before_spoilers(&html);
                let poster = extract_poster_url(body_head);
                let plain_head = strip_html_tags(body_head);
                let ver = extract_display_version(&plain_head);
                let mut cloud_links = extract_cloud_links(&html);

                // Scan up to last 2 comment pages for updated mod/RUS cloud links
                if !cf_challenge && status == 200 {
                    static OFF_RE: OnceLock<Regex> = OnceLock::new();
                    let ore = OFF_RE.get_or_init(|| Regex::new(r"viewtopic\.php\?t=\d+&amp;start=(\d+)").unwrap());
                    let mut offsets: Vec<u32> = ore.captures_iter(&html).filter_map(|c| c[1].parse().ok()).collect();
                    offsets.sort_unstable();
                    offsets.dedup();
                    for off in offsets.into_iter().rev().take(2) {
                        let purl = format!("{mirror}/forum/viewtopic.php?t={tid}&start={off}");
                        let mut pr = client.get(&purl);
                        if !ck.is_empty() { pr = pr.header("Cookie", &ck); }
                        if let Ok(resp2) = pr.send().await {
                            let h2 = decode_cp1251(&resp2.bytes().await.unwrap_or_default());
                            for cl in extract_cloud_links(&h2) {
                                if !cloud_links.iter().any(|x| x.url == cl.url) {
                                    cloud_links.push(cl);
                                }
                            }
                        }
                    }
                }
                return Ok(json!({
                    "topicId": tid,
                    "url": url,
                    "httpStatus": status,
                    "cfChallenge": cf_challenge,
                    "displayVersion": ver,
                    "posterUrl": poster,
                    "cloudLinks": cloud_links,
                }));
            }
            Err(e) => last_err = e.to_string(),
        }
    }
    Err(anyhow!("All RuTracker mirrors failed: {last_err}"))
}

/// Fetches `.torrent` bytes or `viewtorrent.php` HTML file list with local disk caching.
pub async fn fetch_topic_files(
    topic_id: &str,
    info_hash: &str,
    settings: &AppSettings,
    cache_dir: &Path,
) -> Result<(Vec<RuTrackerFile>, String)> {
    let tid = topic_id.trim().trim_start_matches('t');
    let t_dir = cache_dir.join("torrents");
    let _ = std::fs::create_dir_all(&t_dir);
    let cache_key = if !info_hash.is_empty() { info_hash.to_ascii_uppercase() } else { format!("t_{tid}") };
    let cached_torrent = t_dir.join(format!("{cache_key}.torrent"));
    if cached_torrent.is_file() {
        if let Ok(v) = parse_torrent_file(&cached_torrent) {
            let files: Vec<RuTrackerFile> = serde_json::from_value(v.get("files").cloned().unwrap_or(json!([]))).unwrap_or_default();
            if !files.is_empty() {
                return Ok((files, cached_torrent.to_string_lossy().to_string()));
            }
        }
    }

    let client = build_rt_client(settings)?;
    let ck = cookie_header_value(settings);
    for mirror in mirror_list(settings) {
        // 1. Try dl.php?t={tid}
        let dl_url = format!("{mirror}/forum/dl.php?t={tid}");
        let mut req = client.get(&dl_url).header("Referer", format!("{mirror}/forum/viewtopic.php?t={tid}"));
        if !ck.is_empty() { req = req.header("Cookie", &ck); }
        if let Ok(resp) = req.send().await {
            if resp.status().is_success() {
                if let Ok(bytes) = resp.bytes().await {
                    if bytes.starts_with(b"d8:announce") || bytes.starts_with(b"d") && bytes.windows(6).any(|w| w == b"4:info") {
                        let _ = std::fs::write(&cached_torrent, &bytes);
                        if let Ok(v) = parse_torrent_file(&cached_torrent) {
                            let files: Vec<RuTrackerFile> = serde_json::from_value(v.get("files").cloned().unwrap_or(json!([]))).unwrap_or_default();
                            if !files.is_empty() {
                                return Ok((files, cached_torrent.to_string_lossy().to_string()));
                            }
                        }
                    }
                }
            }
        }
        // 2. Try viewtorrent.php
        let vt_url = format!("{mirror}/forum/viewtorrent.php");
        let mut req2 = client.post(&vt_url)
            .header("Content-Type", "application/x-www-form-urlencoded")
            .header("Referer", format!("{mirror}/forum/viewtopic.php?t={tid}"))
            .body(format!("t={tid}"));
        if !ck.is_empty() { req2 = req2.header("Cookie", &ck); }
        if let Ok(resp2) = req2.send().await {
            if resp2.status().is_success() {
                let html = decode_cp1251(&resp2.bytes().await.unwrap_or_default());
                let parsed = parse_viewtorrent_html(&html);
                if !parsed.is_empty() {
                    return Ok((parsed, String::new()));
                }
            }
        }
    }
    Err(anyhow!("Could not fetch torrent file list (auth cookies or peers needed)"))
}

fn parse_viewtorrent_html(html: &str) -> Vec<RuTrackerFile> {
    static ITEM_RE: OnceLock<Regex> = OnceLock::new();
    let re = ITEM_RE.get_or_init(|| Regex::new(r"<b>([^<]+)</b>\s*<i>([^<]+)</i>").unwrap());
    let mut out = Vec::new();
    for cap in re.captures_iter(html) {
        let name = cap[1].trim().to_string();
        if name.is_empty() { continue; }
        let sz = cap[2].trim().parse::<u64>().unwrap_or(0);
        out.push(RuTrackerFile {
            kind: classify_file_kind(&name).into(),
            title_id: extract_title_id(&name),
            size: sz,
            path: sanitize_dashes(&name),
        });
    }
    out
}

/// Groups resolved files into Multi-Game Slots (`#1`, `#2`...) enriched from NUTDB.
pub fn build_game_slots(topic_title: &str, files: &[RuTrackerFile]) -> Vec<Value> {
    let titledb = crate::services::catalog::cached_titledb_names();
    let mut slots: Vec<(String, String, Vec<usize>)> = Vec::new(); // (base_tid, title, file_idxs)
    for (i, f) in files.iter().enumerate() {
        let raw_tid = if !f.title_id.is_empty() { f.title_id.clone() } else { extract_title_id(&f.path) };
        let base_tid = if raw_tid.len() == 16 {
            if let Ok(v) = u64::from_str_radix(&raw_tid, 16) {
                format!("{:016X}", v & 0xFFFF_FFFF_FFFF_E000)
            } else { raw_tid }
        } else { String::new() };
        let folder_key = f.path.split(['/', '\\']).next().unwrap_or("").to_string();
        let match_idx = if !base_tid.is_empty() {
            slots.iter().position(|(t, _, _)| t == &base_tid)
        } else if !folder_key.is_empty() && folder_key.contains(' ') {
            slots.iter().position(|(_, n, _)| n.eq_ignore_ascii_case(&folder_key))
        } else {
            (!slots.is_empty()).then_some(0)
        };
        if let Some(si) = match_idx {
            slots[si].2.push(i);
        } else {
            let label = if !base_tid.is_empty() {
                titledb.get(&base_tid).map(|x| x.0.clone()).unwrap_or_else(|| clean_title_to_game(&folder_key))
            } else if !folder_key.is_empty() {
                clean_title_to_game(&folder_key)
            } else {
                clean_title_to_game(topic_title)
            };
            slots.push((base_tid, label, vec![i]));
        }
    }
    if slots.is_empty() {
        let base_tid = extract_title_id(topic_title);
        slots.push((base_tid, clean_title_to_game(topic_title), Vec::new()));
    }
    slots
        .into_iter()
        .enumerate()
        .map(|(idx, (tid, title, fidxs))| {
            let ver = extract_display_version(topic_title);
            let pub_name = titledb.get(&tid).map(|x| x.1.clone()).unwrap_or_default();
            let icon_url = titledb.get(&tid).map(|x| x.3.clone()).unwrap_or_default();
            json!({
                "slotIndex": idx + 1,
                "title": if title.is_empty() { format!("Game #{}", idx + 1) } else { title },
                "titleId": tid,
                "version": ver,
                "publisher": pub_name,
                "iconUrl": icon_url,
                "format": "NSZ",
                "fileIndices": fidxs,
                "enabled": true,
            })
        })
        .collect()
}

/// Live search against RuTracker forum (CP1251) with mirror fallback and offline hash merge.
pub async fn search_live(query: &str, category: &str, settings: &AppSettings) -> Result<Vec<RuTrackerTopic>> {
    let f_id = match category {
        "games" => "1605",
        "mods" => "2481",
        _ => "1605,2481",
    };
    let (enc, _, _) = encoding_rs::WINDOWS_1251.encode(query.trim());
    let nm: String = enc.iter().map(|b| format!("%{b:02X}")).collect();
    let client = build_rt_client(settings)?;
    let ck = cookie_header_value(settings);
    let offline = cached_offline_index();
    let mut last_err = String::new();

    for mirror in mirror_list(settings) {
        let url = format!("{mirror}/forum/tracker.php?f={f_id}&nm={nm}");
        let mut req = client.get(&url);
        if !ck.is_empty() { req = req.header("Cookie", &ck); }
        match req.send().await {
            Ok(resp) => {
                if !resp.status().is_success() {
                    last_err = format!("HTTP {}", resp.status());
                    continue;
                }
                let html = decode_cp1251(&resp.bytes().await.unwrap_or_default());
                if html.contains("name=\"login_username\"") || html.contains("login.php") && !html.contains("trs-tr-") {
                    return Err(anyhow!("RuTracker auth required (sign in or paste bb_session cookie)"));
                }
                static TR_RE: OnceLock<Regex> = OnceLock::new();
                static LINK_RE: OnceLock<Regex> = OnceLock::new();
                static SEED_RE: OnceLock<Regex> = OnceLock::new();
                static SZ_RE: OnceLock<Regex> = OnceLock::new();
                let tr_re = TR_RE.get_or_init(|| Regex::new(r#"(?s)id="trs-tr-(\d+)".*?</tr>"#).unwrap());
                let link_re = LINK_RE.get_or_init(|| Regex::new(r#"href="viewtopic\.php\?t=\d+"[^>]*>([^<]+)</a>"#).unwrap());
                let seed_re = SEED_RE.get_or_init(|| Regex::new(r#"class="seedmed"[^>]*><b>(\d+)</b>"#).unwrap());
                let sz_re = SZ_RE.get_or_init(|| Regex::new(r#"data-ts_text="(\d+)""#).unwrap());

                let mut out = Vec::new();
                for cap in tr_re.captures_iter(&html).take(80) {
                    let tid = cap[1].to_string();
                    let row = &cap[0];
                    let title = link_re.captures(row).map(|c| sanitize_dashes(c[1].trim())).unwrap_or_default();
                    if title.is_empty() { continue; }
                    let seeds = seed_re.captures(row).and_then(|c| c[1].parse().ok()).unwrap_or(0u32);
                    let size_bytes = sz_re.captures(row).and_then(|c| c[1].parse().ok()).unwrap_or(0u64);
                    let info_hash = offline.iter().find(|o| o.topic_id == tid).map(|o| o.info_hash.clone()).unwrap_or_default();
                    out.push(RuTrackerTopic {
                        topic_id: tid,
                        info_hash,
                        seeds,
                        size_bytes,
                        reg_time: 0,
                        has_rus: title.to_ascii_uppercase().contains("RUS") || title.contains("Рус"),
                        game_name: clean_title_to_game(&title),
                        title_id: extract_title_id(&title),
                        display_version: extract_display_version(&title),
                        title,
                        files: Vec::new(),
                        cloud_links: Vec::new(),
                    });
                }
                if !out.is_empty() {
                    return Ok(out);
                }
                last_err = "empty_results".into();
            }
            Err(e) => last_err = e.to_string(),
        }
    }
    Err(anyhow!("Live search unavailable: {last_err}"))
}

/// Minimal bencode parser extracting info-hash, torrent name, and file list from local `.torrent` files.
pub fn parse_torrent_file(path: &Path) -> Result<Value> {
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
    let mut total_size = 0u64;
    if let Some((f_start, f_end)) = find_bencode_dict_value_span(info_bytes, b"files") {
        let mut pos = f_start + 1;
        while pos < f_end && info_bytes[pos] == b'd' {
            let Some(d_end) = bencode_skip(info_bytes, pos) else { break; };
            let entry = &info_bytes[pos..d_end];
            let sz = find_bencode_int(entry, b"length").unwrap_or(0) as u64;
            let p_parts = find_bencode_string_list(entry, b"path");
            let rel = p_parts.join("/");
            if !rel.is_empty() {
                total_size += sz;
                files.push(RuTrackerFile {
                    kind: classify_file_kind(&rel).into(),
                    title_id: extract_title_id(&rel),
                    size: sz,
                    path: rel,
                });
            }
            pos = d_end;
        }
    } else if let Some(sz) = find_bencode_int(info_bytes, b"length") {
        total_size = sz as u64;
        files.push(RuTrackerFile {
            kind: classify_file_kind(&name).into(),
            title_id: extract_title_id(&name),
            size: total_size,
            path: name.clone(),
        });
    }
    Ok(json!({
        "name": name,
        "infoHash": hash_hex,
        "totalSize": total_size,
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
        if k == key { return Some((next_p, val_end)); }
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
        } else { break; }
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
        assert!(zelda.iter().any(|t| !t.game_name.is_empty() && t.game_name != t.title));
        assert!(idx.iter().all(|t| {
            !t.title.chars().any(|c| matches!(c, '\u{2012}'..='\u{2015}'))
                && !t.game_name.chars().any(|c| matches!(c, '\u{2012}'..='\u{2015}'))
        }));
    }

    #[test]
    fn mega_github_parsers_and_seeding_state_roundtrip() {
        assert_eq!(
            parse_mega_file_url("https://mega.nz/file/AbC123#XYZkey456"),
            Some(("AbC123".into(), "XYZkey456".into()))
        );
        assert_eq!(
            parse_mega_file_url("https://mega.nz/#!oldId!oldKey"),
            Some(("oldId".into(), "oldKey".into()))
        );
        let key_bytes = [0x11u8; 32];
        use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
        let b64 = URL_SAFE_NO_PAD.encode(key_bytes);
        let (k, iv) = derive_mega_key(&b64).unwrap();
        assert_eq!(k, [0u8; 16]);
        assert_eq!(iv, [0x11u8; 8]);

        assert_eq!(
            parse_github_release_url("https://github.com/ReiKatari/STORM_SWITCH_BOX/releases/tag/10.2.0"),
            Some(("ReiKatari".into(), "STORM_SWITCH_BOX".into(), Some("10.2.0".into())))
        );
        assert_eq!(
            parse_github_release_url("https://github.com/owner/repo/releases/latest"),
            Some(("owner".into(), "repo".into(), None))
        );

        let tmp = std::env::temp_dir().join(format!("ssb_seed_test_{}.json", rand::random::<u32>()));
        let rec = crate::models::PersistedSeedingRecord {
            info_hash: "deadbeef".into(),
            display_title: "Test Game".into(),
            total_uploaded_bytes: 4096,
            ..Default::default()
        };
        save_seeding_state(&tmp, &[rec]).unwrap();
        let loaded = load_seeding_state(&tmp);
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].info_hash, "deadbeef");
        assert_eq!(loaded[0].total_uploaded_bytes, 4096);
        let _ = std::fs::remove_file(&tmp);
    }

    #[test]
    fn slot_plan_accepts_camelcase_and_pascalcase_and_version_parser_handles_brackets() {
        let camel = r#"{"index":0,"enabled":true,"title":"Game","outputFilename":"My_Game_RU","titleEn":"My Game","titleRu":"Моя Игра","publisher":"STORM","format":"NSZ","iconPath":"ic.png","badgePreset":"RUS","audioPath":"a.wav"}"#;
        let p: crate::models::RuTrackerSlotPlan = serde_json::from_str(camel).unwrap();
        assert_eq!(p.output_filename, "My_Game_RU");
        assert_eq!(p.title_en, "My Game");
        assert_eq!(p.title_ru, "Моя Игра");
        assert_eq!(p.format, "NSZ");
        assert_eq!(p.icon_path, "ic.png");
        assert_eq!(p.badge_preset, "RUS");
        assert_eq!(p.audio_path, "a.wav");

        assert_eq!(extract_display_version("Game Name [1.4.2] + 5 DLC"), "1.4.2");
        assert_eq!(extract_dlc_count("Game Name [1.4.2] + 5 DLC"), 5);
        assert_eq!(normalize_game_key("The Legend of Zelda™: Breath (EUR)"), "the legend of zelda breath");
    }
}
