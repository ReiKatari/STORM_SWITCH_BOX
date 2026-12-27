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

use crate::models::{AppSettings, CatalogItem, CloudLink, RuTrackerFile, RuTrackerSlotPlan, RuTrackerTopic};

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
            let internal_version = extract_internal_version(&tt).unwrap_or(0);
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
                internal_version,
                files,
                cloud_links: Vec::new(),
            }
        })
        .collect()
}

pub fn search_topics(topics: &[RuTrackerTopic], query: &str, limit: usize) -> Vec<RuTrackerTopic> {
    let q_low = query.trim().to_lowercase();
    let tokens: Vec<&str> = q_low.split_whitespace().collect();
    let mut hits: Vec<RuTrackerTopic> = topics
        .iter()
        .filter(|t| {
            if tokens.is_empty() {
                return true;
            }
            let title_l = t.title.to_lowercase();
            let game_l = t.game_name.to_lowercase();
            let tid_l = t.title_id.to_lowercase();
            tokens.iter().all(|tok| {
                title_l.contains(tok) || game_l.contains(tok) || tid_l.contains(tok)
            })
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

pub fn extract_internal_version(text: &str) -> Option<u32> {
    static INT_VER_RE: OnceLock<Regex> = OnceLock::new();
    let re = INT_VER_RE.get_or_init(|| {
        Regex::new(r"(?i)(?:\[v(\d{5,})\]|\(v(\d{5,})\)|\bv(\d{5,})\b)").expect("valid internal version regex")
    });
    let mut best_64k: Option<u32> = None;
    let mut best_any: Option<u32> = None;
    for cap in re.captures_iter(text) {
        let Some(m) = cap.get(1).or_else(|| cap.get(2)).or_else(|| cap.get(3)) else {
            continue;
        };
        if text.as_bytes().get(m.end()) == Some(&b'.') {
            continue;
        }
        let Ok(v) = m.as_str().parse::<u32>() else {
            continue;
        };
        if v >= 65536 {
            best_64k = Some(best_64k.map_or(v, |cur| cur.max(v)));
        } else {
            best_any = Some(best_any.map_or(v, |cur| cur.max(v)));
        }
    }
    best_64k.or(best_any)
}

fn is_generic_dlc_label(s: &str) -> bool {
    static GEN_RE: OnceLock<Regex> = OnceLock::new();
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return true;
    }
    let re = GEN_RE.get_or_init(|| {
        Regex::new(r"(?i)^(?:dlc(?:\s*[#\-:_]?\s*\d+)?|unlocker|\d+|pack\s*\d*|add-?on\s*\d*)$")
            .expect("generic dlc regex")
    });
    re.is_match(trimmed)
}

fn trim_dlc_punct(s: &str) -> String {
    s.trim_matches(|c: char| c.is_whitespace() || matches!(c, '-' | ':' | '|' | '.' | ',' | '+' | '/'))
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn clean_dlc_name(raw: &str, game_title: Option<&str>) -> Option<String> {
    static EXT_RE: OnceLock<Regex> = OnceLock::new();
    static SQ_RE: OnceLock<Regex> = OnceLock::new();
    static PAREN_TECH_RE: OnceLock<Regex> = OnceLock::new();
    static TID_RE: OnceLock<Regex> = OnceLock::new();
    static VER_RE: OnceLock<Regex> = OnceLock::new();
    static NOISE_RE: OnceLock<Regex> = OnceLock::new();
    static TRAIL_DLC_RE: OnceLock<Regex> = OnceLock::new();

    let mut s = sanitize_dashes(raw.trim());
    if s.is_empty() {
        return None;
    }

    let ext_re = EXT_RE.get_or_init(|| {
        Regex::new(r"(?i)\.(?:nsp|nsz|xci|xcz|cia|3ds|zip|7z|rar|nup)$").expect("ext regex")
    });
    while ext_re.is_match(&s) {
        s = ext_re.replace(&s, "").into_owned();
    }

    let sq_re = SQ_RE.get_or_init(|| Regex::new(r"\[[^\]]*\]").expect("square bracket regex"));
    s = sq_re.replace_all(&s, " ").into_owned();

    let paren_re = PAREN_TECH_RE.get_or_init(|| {
        Regex::new(
            r"(?i)\(\s*(?:dlc(?:\s+unlocker)?|unlocker|nsp|nsz|xci|xcz|cia|3ds|nup|rus|eng|usa|eur|jpn|ww|kor|chn|twn|upd|update|base|mod|rus\s*\+\s*eng|0[14][0-9a-f]{14}|v?\d+(?:\.\d+){1,4}|v\d+|\d+(?:[.,]\d+)?\s*(?:b|kb|mb|gb|tb|кб|мб|гб))\s*\)",
        )
        .expect("paren tech regex")
    });
    s = paren_re.replace_all(&s, " ").into_owned();

    s = s.replace('_', " ");

    let tid_re = TID_RE.get_or_init(|| Regex::new(r"(?i)\b0[14][0-9a-f]{14}\b").expect("tid regex"));
    s = tid_re.replace_all(&s, " ").into_owned();

    let ver_re = VER_RE.get_or_init(|| Regex::new(r"(?i)\bv\d+(?:\.\d+)*\b").expect("ver regex"));
    s = ver_re.replace_all(&s, " ").into_owned();

    let noise_re = NOISE_RE.get_or_init(|| {
        Regex::new(r"(?i)\b(?:dlc\s+unlocker|unlocker|update|base)\b").expect("noise regex")
    });
    s = noise_re.replace_all(&s, " ").into_owned();

    let trail_dlc_re = TRAIL_DLC_RE.get_or_init(|| {
        Regex::new(r"(?i)(?:[\s\-:|,/]+dlc\s*$)").expect("trailing dlc regex")
    });
    s = trail_dlc_re.replace(&s, "").into_owned();

    s = trim_dlc_punct(&sanitize_dashes(&s));

    if let Some(gt) = game_title {
        let gt_clean = trim_dlc_punct(&clean_title_to_game(gt));
        if !gt_clean.is_empty() {
            let s_low = s.to_lowercase();
            let gt_low = gt_clean.to_lowercase();
            if s_low.starts_with(&gt_low) && s.len() > gt_clean.len() {
                if let Some(rest) = s.get(gt_clean.len()..) {
                    let first_ch = rest.chars().next();
                    if first_ch.map_or(false, |c| c.is_whitespace() || matches!(c, '-' | ':' | '|' | '/' | ',' | '.')) {
                        let rem = trim_dlc_punct(rest);
                        if !is_generic_dlc_label(&rem) {
                            s = rem;
                        }
                    }
                }
            }
        }
    }

    s = trim_dlc_punct(&sanitize_dashes(&s));
    if is_generic_dlc_label(&s) {
        None
    } else {
        Some(s)
    }
}

fn is_switch_dlc_tid(tid: &str) -> bool {
    let up = tid.trim().to_ascii_uppercase();
    if up.len() != 16 || (!up.starts_with("01") && !up.starts_with("04")) {
        return false;
    }
    u64::from_str_radix(&up, 16)
        .map(|num| (num & 0x1FFF) >= 0x1000)
        .unwrap_or(false)
}

fn extract_all_switch_tids(text: &str) -> Vec<String> {
    static ALL_TID_RE: OnceLock<Regex> = OnceLock::new();
    let re = ALL_TID_RE.get_or_init(|| Regex::new(r"(?i)(0[14][0-9a-f]{14})").expect("all tid regex"));
    re.captures_iter(text)
        .filter_map(|c| c.get(1).map(|m| m.as_str().to_ascii_uppercase()))
        .collect()
}

pub fn extract_clean_dlc_names(
    files: &[RuTrackerFile],
    base_tid: &str,
    game_title: &str,
    titledb_dlcs: &HashMap<String, String>,
) -> Vec<String> {
    let norm_base = switch_base_tid(base_tid);
    let gt_opt = (!game_title.trim().is_empty()).then_some(game_title.trim());
    let mut out = Vec::new();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();

    for f in files {
        let mut candidate_tids = Vec::new();
        if !f.title_id.trim().is_empty() {
            candidate_tids.push(f.title_id.trim().to_ascii_uppercase());
        }
        for t in extract_all_switch_tids(&f.path) {
            if !candidate_tids.contains(&t) {
                candidate_tids.push(t);
            }
        }

        if !norm_base.is_empty() && !candidate_tids.is_empty() {
            let belongs_to_base = candidate_tids.iter().any(|t| switch_base_tid(t) == norm_base);
            if !belongs_to_base {
                continue;
            }
        }

        let matching_dlc_tid = candidate_tids
            .iter()
            .find(|t| is_switch_dlc_tid(t) && (norm_base.is_empty() || switch_base_tid(t) == norm_base))
            .cloned();

        let is_dlc_file = f.kind.eq_ignore_ascii_case("DLC") || matching_dlc_tid.is_some();
        if !is_dlc_file {
            continue;
        }

        let tdb_hit = matching_dlc_tid.as_deref().and_then(|dtid| {
            titledb_dlcs
                .get(dtid)
                .or_else(|| titledb_dlcs.iter().find(|(k, _)| k.eq_ignore_ascii_case(dtid)).map(|(_, v)| v))
        });

        let cleaned_opt = if let Some(tdb_name) = tdb_hit {
            clean_dlc_name(tdb_name, gt_opt)
        } else {
            let fname = f.path.rsplit(['/', '\\']).next().unwrap_or(&f.path);
            clean_dlc_name(fname, gt_opt)
        };

        if let Some(cleaned) = cleaned_opt {
            let key = cleaned.to_lowercase();
            if seen.insert(key) {
                out.push(cleaned);
            }
        }
    }
    out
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
    let empty_overrides = HashMap::new();
    check_catalog_updates_with_overrides(catalog, topics, skipped, &empty_overrides)
}

pub fn check_catalog_updates_with_overrides(
    catalog: &mut [CatalogItem],
    topics: &[RuTrackerTopic],
    skipped: &HashMap<String, String>,
    version_overrides: &HashMap<String, String>,
) -> usize {
    let mut found = 0usize;
    for item in catalog.iter_mut() {
        let tid_up = item.title_id.to_ascii_uppercase();
        let base_tid = if tid_up.len() == 16 { format!("{}000", &tid_up[..13]) } else { tid_up.clone() };
        let override_str = version_overrides
            .get(&tid_up)
            .or_else(|| version_overrides.get(&base_tid))
            .or_else(|| version_overrides.get(&item.path))
            .or_else(|| {
                version_overrides.iter().find_map(|(k, v)| {
                    let ku = k.trim().to_ascii_uppercase();
                    ((!tid_up.is_empty() && (ku == tid_up || ku == base_tid)) || k == &item.path).then_some(v)
                })
            })
            .map(|s| s.trim().trim_start_matches(['v', 'V']).trim().to_string())
            .filter(|s| !s.is_empty());

        if let Some(ref ov) = override_str {
            if let Ok(code) = ov.parse::<u32>() {
                item.version = code.to_string();
                item.version_code = code;
                if item.latest_version_code > 0 && code >= item.latest_version_code && item.update_source == "TitleDB" {
                    item.is_outdated = false;
                    item.available_update_version.clear();
                    item.update_source.clear();
                }
            } else {
                item.display_version = ov.clone();
            }
        }

        // Keep TitleDB outdated info if present; refresh RuTracker fields cleanly
        let keep_tdb_ver = item.update_source == "TitleDB" && item.is_outdated;
        if !keep_tdb_ver {
            item.available_update_version.clear();
            item.available_update_dlc = 0;
        }
        item.update_topic_id.clear();
        item.update_skipped = false;
        if item.title_id.is_empty() && item.title_en.is_empty() { continue; }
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
            let overridden_same_or_newer = override_str
                .as_deref()
                .filter(|ov| ov.parse::<u32>().is_err() && !topic_ver.is_empty())
                .map(|ov| topic_ver.eq_ignore_ascii_case(ov) || compare_dotted_versions(&topic_ver, ov) <= 0)
                .unwrap_or(false);
            let newer_ver = !overridden_same_or_newer
                && !topic_ver.is_empty()
                && topic_ver != item.display_version
                && compare_dotted_versions(&topic_ver, &item.display_version) > 0;
            let newer_dlc = dlc_in_topic > item.dlc_count;
            if newer_ver || newer_dlc {
                let sig = format!("{topic_ver}:{dlc_in_topic}");
                let is_skip = skipped.get(&base_tid)
                    .or_else(|| skipped.get(&tid_up))
                    .map(|s| s == &sig || s.replace('|', ":") == sig)
                    .unwrap_or(false);
                if is_skip {
                    item.update_skipped = true;
                } else {
                    item.update_topic_id = topic.topic_id.clone();
                    item.is_outdated = true;
                    if newer_ver {
                        item.available_update_version = topic_ver;
                    }
                    item.available_update_dlc = dlc_in_topic;
                    item.update_source = "RuTracker".into();
                    if !keep_tdb_ver {
                        found += 1;
                    }
                }
            } else if keep_tdb_ver {
                item.update_topic_id = topic.topic_id.clone();
                let sig = format!("{}:{}", item.available_update_version, item.dlc_total);
                if skipped.get(&base_tid).or_else(|| skipped.get(&tid_up)).map(|s| s == &sig || s.replace('|', ":") == sig).unwrap_or(false) {
                    item.update_skipped = true;
                }
            }
        } else if keep_tdb_ver {
            let sig = format!("{}:{}", item.available_update_version, item.dlc_total);
            if skipped.get(&base_tid).or_else(|| skipped.get(&tid_up)).map(|s| s == &sig || s.replace('|', ":") == sig).unwrap_or(false) {
                item.update_skipped = true;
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
    let mut fallback_cf: Option<Value> = None;
    for mirror in mirror_list(settings) {
        let url = format!("{mirror}/forum/viewtopic.php?t={tid}");
        let mut req = client.get(&url);
        if !ck.is_empty() { req = req.header("Cookie", &ck); }
        match req.send().await {
            Ok(resp) => {
                let status = resp.status().as_u16();
                let html = decode_cp1251(&resp.bytes().await.unwrap_or_default());
                let cf_challenge = status == 403 || status == 503 || status >= 500 || html.contains("cf-challenge") || html.contains("Just a moment...");
                if cf_challenge {
                    last_err = format!("HTTP {status} / Cloudflare challenge on {mirror}");
                    if fallback_cf.is_none() {
                        fallback_cf = Some(json!({
                            "topicId": tid,
                            "url": url,
                            "httpStatus": status,
                            "cfChallenge": true,
                            "displayVersion": "",
                            "posterUrl": "",
                            "cloudLinks": [],
                        }));
                    }
                    continue;
                }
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
    if let Some(fb) = fallback_cf {
        return Ok(fb);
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

fn sanitize_filename_segment(s: &str) -> String {
    let cleaned = sanitize_dashes(s)
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            _ => c,
        })
        .collect::<String>();
    cleaned.split_whitespace().collect::<Vec<_>>().join(" ").trim_matches('.').to_string()
}

fn switch_base_tid(raw: &str) -> String {
    let up = raw.trim().to_ascii_uppercase();
    if up.len() == 16 && (up.starts_with("01") || up.starts_with("04")) {
        if let Ok(v) = u64::from_str_radix(&up, 16) {
            return format!("{:016X}", v & 0xFFFF_FFFF_FFFF_E000);
        }
    }
    String::new()
}

fn file_slot_prefix(path: &str) -> String {
    let norm = path.replace('\\', "/");
    let parts: Vec<&str> = norm.split('/').filter(|p| !p.is_empty()).collect();
    let candidate = if parts.len() >= 2 {
        parts[0]
    } else {
        parts.first().copied().unwrap_or("")
    };
    let stem = candidate
        .rsplit_once('.')
        .filter(|(base, ext)| !base.is_empty() && matches!(ext.to_ascii_lowercase().as_str(), "nsp" | "nsz" | "xci" | "xcz" | "nup" | "zip" | "7z" | "rar"))
        .map(|(base, _)| base)
        .unwrap_or(candidate);
    normalize_game_key(&clean_title_to_game(stem))
}

/// Splits multi-game packs into typed `RuTrackerSlotPlan` entries grouped by Base TitleID
/// and normalized game prefix.
pub fn auto_split_game_slots(topic_title: &str, files: &[RuTrackerFile]) -> Vec<RuTrackerSlotPlan> {
    let titledb = crate::services::catalog::cached_titledb_names();
    struct SlotGroup {
        base_tid: String,
        norm_prefix: String,
        label: String,
        version: String,
        internal_version: u32,
        file_indices: Vec<usize>,
        has_rus: bool,
        has_mod: bool,
        dlc_count: usize,
    }
    let mut groups: Vec<SlotGroup> = Vec::new();
    let topic_has_rus = {
        let up = topic_title.to_ascii_uppercase();
        up.contains("RUS") || topic_title.contains("Рус") || topic_title.contains("рус")
    };
    let topic_ver = extract_display_version(topic_title);
    let topic_int_ver = extract_internal_version(topic_title);

    for (fi, f) in files.iter().enumerate() {
        let kind = if f.kind.is_empty() { classify_file_kind(&f.path) } else { f.kind.as_str() };
        let is_aux = matches!(kind, "INFO" | "SAVES" | "OTHER");
        let raw_tid = if !f.title_id.is_empty() { f.title_id.clone() } else { extract_title_id(&f.path) };
        let base_tid = switch_base_tid(&raw_tid);
        let prefix = file_slot_prefix(&f.path);
        let up_path = f.path.to_ascii_uppercase();
        let f_rus = up_path.contains("RUS") || f.path.contains("Рус") || f.path.contains("рус");
        let f_mod = kind == "MOD";
        let f_dlc = matches!(kind, "DLC" | "UNLOCKER");
        let f_ver = extract_display_version(&f.path);
        let f_int_ver = extract_internal_version(&f.path).unwrap_or(0);

        let match_idx = if !base_tid.is_empty() {
            groups.iter().position(|g| g.base_tid == base_tid).or_else(|| {
                if prefix.len() >= 6 {
                    groups.iter().position(|g| {
                        g.base_tid.is_empty() && !g.norm_prefix.is_empty() && (g.norm_prefix == prefix || g.norm_prefix.starts_with(&prefix) || prefix.starts_with(&g.norm_prefix))
                    })
                } else {
                    None
                }
            })
        } else if prefix.len() >= 4 && !is_aux {
            groups.iter().position(|g| {
                !g.norm_prefix.is_empty() && (g.norm_prefix == prefix || (prefix.len() >= 8 && g.norm_prefix.starts_with(&prefix)) || (g.norm_prefix.len() >= 8 && prefix.starts_with(&g.norm_prefix)))
            })
        } else if !groups.is_empty() {
            Some(0)
        } else {
            None
        };

        if let Some(idx) = match_idx {
            let g = &mut groups[idx];
            g.file_indices.push(fi);
            if g.base_tid.is_empty() && !base_tid.is_empty() {
                g.base_tid = base_tid.clone();
                if let Some(tdb) = titledb.get(&base_tid) {
                    if !tdb.0.is_empty() {
                        g.label = sanitize_dashes(&tdb.0);
                    }
                }
            }
            if g.norm_prefix.is_empty() && !prefix.is_empty() {
                g.norm_prefix = prefix;
            }
            if !f_ver.is_empty() && (g.version.is_empty() || compare_dotted_versions(&f_ver, &g.version) > 0) {
                g.version = f_ver;
            }
            if f_int_ver > g.internal_version {
                g.internal_version = f_int_ver;
            }
            g.has_rus |= f_rus;
            g.has_mod |= f_mod;
            if f_dlc {
                g.dlc_count += 1;
            }
        } else if !is_aux || groups.is_empty() {
            let label = if !base_tid.is_empty() {
                titledb
                    .get(&base_tid)
                    .map(|x| sanitize_dashes(&x.0))
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| {
                        let first_seg = f.path.split(['/', '\\']).next().unwrap_or(&f.path);
                        clean_title_to_game(first_seg)
                    })
            } else {
                let first_seg = f.path.split(['/', '\\']).next().unwrap_or(&f.path);
                let cleaned = clean_title_to_game(first_seg);
                if cleaned.is_empty() { clean_title_to_game(topic_title) } else { cleaned }
            };
            groups.push(SlotGroup {
                base_tid,
                norm_prefix: prefix,
                label,
                version: f_ver,
                internal_version: f_int_ver,
                file_indices: vec![fi],
                has_rus: f_rus || (files.len() == 1 && topic_has_rus),
                has_mod: f_mod,
                dlc_count: usize::from(f_dlc),
            });
        }
    }

    if groups.is_empty() {
        let base_tid = switch_base_tid(&extract_title_id(topic_title));
        let label = if !base_tid.is_empty() {
            titledb
                .get(&base_tid)
                .map(|x| sanitize_dashes(&x.0))
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| clean_title_to_game(topic_title))
        } else {
            clean_title_to_game(topic_title)
        };
        groups.push(SlotGroup {
            base_tid,
            norm_prefix: normalize_game_key(&label),
            label,
            version: topic_ver.clone(),
            internal_version: topic_int_ver.unwrap_or(0),
            file_indices: Vec::new(),
            has_rus: topic_has_rus,
            has_mod: false,
            dlc_count: extract_dlc_count(topic_title) as usize,
        });
    }

    groups.sort_by(|a, b| a.norm_prefix.cmp(&b.norm_prefix).then_with(|| a.base_tid.cmp(&b.base_tid)));
    let single_slot = groups.len() == 1;

    groups
        .into_iter()
        .enumerate()
        .map(|(idx, g)| {
            let title = if g.label.trim().is_empty() {
                format!("Game #{}", idx + 1)
            } else {
                g.label.trim().to_string()
            };
            let publisher = titledb.get(&g.base_tid).map(|x| x.1.clone()).unwrap_or_default();
            let (tdb_ver_code, tdb_disp_ver, tdb_dlcs) =
                crate::services::catalog::lookup_titledb_meta_and_dlcs(&g.base_tid);
            let display_version = if !g.version.is_empty() {
                g.version
            } else if single_slot && !topic_ver.is_empty() {
                topic_ver.clone()
            } else if let Some(dv) = tdb_disp_ver {
                dv
            } else {
                topic_ver.clone()
            };
            let internal_version = if g.internal_version > 0 {
                g.internal_version
            } else if single_slot {
                topic_int_ver.or(tdb_ver_code).unwrap_or(0)
            } else {
                tdb_ver_code.or(topic_int_ver).unwrap_or(0)
            };
            let slot_files: Vec<RuTrackerFile> = g
                .file_indices
                .iter()
                .filter_map(|&fi| files.get(fi).cloned())
                .collect();
            let dlc_names = extract_clean_dlc_names(&slot_files, &g.base_tid, &title, &tdb_dlcs);
            RuTrackerSlotPlan {
                index: idx,
                enabled: true,
                output_filename: sanitize_filename_segment(&title),
                title_en: title.clone(),
                title,
                title_id: g.base_tid,
                display_version,
                internal_version,
                publisher,
                format: "NSZ".into(),
                build_mode: "Smart".into(),
                dlc_names,
                ..Default::default()
            }
        })
        .collect()
}

/// Appends normalized release tags (`[1.2.3]`, `[+5 DLC]`, `[RUS]`, `[MOD]`) without duplicating
/// tags already present in `base_name` and without any `v` prefix on versions.
pub fn format_auto_tags(base_name: &str, has_rus: bool, has_mod: bool, dlc_count: usize, version: &str) -> String {
    static DLC_TAG_RE: OnceLock<Regex> = OnceLock::new();
    let mut out = sanitize_dashes(base_name.trim());
    let up = out.to_ascii_uppercase();

    let ver_clean = sanitize_dashes(version.trim())
        .trim_start_matches(['v', 'V'])
        .trim()
        .to_string();
    if !ver_clean.is_empty() && ver_clean != "0" {
        let ver_up = ver_clean.to_ascii_uppercase();
        let has_ver = up.contains(&format!("[{ver_up}]"))
            || up.contains(&format!("[V{ver_up}]"))
            || up.contains(&format!("({ver_up})"))
            || up.contains(&format!("(V{ver_up})"));
        if !has_ver {
            out.push(' ');
            out.push_str(&format!("[{ver_clean}]"));
        }
    }

    if dlc_count > 0 {
        let dlc_re = DLC_TAG_RE.get_or_init(|| Regex::new(r"(?i)\+\s*\d+\s*(?:DLC|D)\b").expect("dlc tag regex"));
        if !dlc_re.is_match(&up) && !up.contains("[DLC") && !up.contains(" DLC]") {
            out.push(' ');
            out.push_str(&format!("[+{dlc_count} DLC]"));
        }
    }

    if has_rus && !up.contains("[RUS]") && !up.contains("(RUS)") && !up.contains("M. RUS") && !out.contains("РУС") && !out.contains("Рус") {
        out.push(' ');
        out.push_str("[RUS]");
    }

    if has_mod && !up.contains("[MOD") && !up.contains("(MOD") && !up.contains("MOD -") {
        out.push(' ');
        out.push_str("[MOD]");
    }

    out.trim().to_string()
}

/// Groups RuTracker files into `{ Base, Update, DLC, Mod, Other }`.
pub fn group_files_by_category(files: &[RuTrackerFile]) -> Value {
    let mut base: Vec<&RuTrackerFile> = Vec::new();
    let mut update: Vec<&RuTrackerFile> = Vec::new();
    let mut dlc: Vec<&RuTrackerFile> = Vec::new();
    let mut mod_files: Vec<&RuTrackerFile> = Vec::new();
    let mut other: Vec<&RuTrackerFile> = Vec::new();
    for f in files {
        let k = if f.kind.is_empty() { classify_file_kind(&f.path) } else { f.kind.as_str() };
        match k.to_ascii_uppercase().as_str() {
            "BASE" => base.push(f),
            "UPDATE" | "PATCH" => update.push(f),
            "DLC" | "UNLOCKER" => dlc.push(f),
            "MOD" => mod_files.push(f),
            _ => other.push(f),
        }
    }
    json!({
        "Base": base,
        "Update": update,
        "DLC": dlc,
        "Mod": mod_files,
        "Other": other,
    })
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
    let single_slot = slots.len() == 1;
    let topic_disp_ver = extract_display_version(topic_title);
    let topic_int_ver = extract_internal_version(topic_title);
    slots
        .into_iter()
        .enumerate()
        .map(|(idx, (tid, title, fidxs))| {
            let final_title = if title.is_empty() { format!("Game #{}", idx + 1) } else { title };
            let slot_files: Vec<RuTrackerFile> = fidxs.iter().filter_map(|&fi| files.get(fi).cloned()).collect();
            let mut file_disp_ver = String::new();
            let mut file_int_ver = 0u32;
            for sf in &slot_files {
                let fv = extract_display_version(&sf.path);
                if !fv.is_empty() && (file_disp_ver.is_empty() || compare_dotted_versions(&fv, &file_disp_ver) > 0) {
                    file_disp_ver = fv;
                }
                if let Some(iv) = extract_internal_version(&sf.path) {
                    file_int_ver = file_int_ver.max(iv);
                }
            }
            let (tdb_ver_code, tdb_disp_ver, tdb_dlcs) =
                crate::services::catalog::lookup_titledb_meta_and_dlcs(&tid);
            let ver = if !file_disp_ver.is_empty() {
                file_disp_ver
            } else if single_slot && !topic_disp_ver.is_empty() {
                topic_disp_ver.clone()
            } else if let Some(dv) = tdb_disp_ver {
                dv
            } else {
                topic_disp_ver.clone()
            };
            let internal_ver = if file_int_ver > 0 {
                file_int_ver
            } else if single_slot {
                topic_int_ver.or(tdb_ver_code).unwrap_or(0)
            } else {
                tdb_ver_code.or(topic_int_ver).unwrap_or(0)
            };
            let dlc_names = extract_clean_dlc_names(&slot_files, &tid, &final_title, &tdb_dlcs);
            let pub_name = titledb.get(&tid).map(|x| x.1.clone()).unwrap_or_default();
            let icon_url = titledb.get(&tid).map(|x| x.3.clone()).unwrap_or_default();
            json!({
                "slotIndex": idx + 1,
                "title": final_title,
                "titleId": tid,
                "displayVersion": ver,
                "version": ver,
                "internalVersion": internal_ver,
                "publisher": pub_name,
                "iconUrl": icon_url,
                "format": "NSZ",
                "fileIndices": fidxs,
                "dlcNames": dlc_names,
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
                let low_html = html.to_lowercase();
                if low_html.contains("just a moment")
                    || low_html.contains("cf-browser-verification")
                    || low_html.contains("challenge-platform")
                    || low_html.contains("ddos-guard")
                {
                    last_err = "Cloudflare/anti-bot challenge".into();
                    continue;
                }
                if (html.contains("name=\"login_username\"") || html.contains("login.php")) && !html.contains("trs-tr-") {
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
                        internal_version: extract_internal_version(&title).unwrap_or(0),
                        title,
                        files: Vec::new(),
                        cloud_links: Vec::new(),
                    });
                }
                if !out.is_empty() {
                    return Ok(out);
                }
                // HTTP 200 returned a valid RuTracker search page with 0 matches ("nothing found")
                if low_html.contains("tracker.php")
                    || low_html.contains("не найдено")
                    || low_html.contains("результатов поиска")
                    || low_html.contains("rutracker")
                {
                    return Ok(Vec::new());
                }
                last_err = "unexpected_empty_response".into();
            }
            Err(e) => last_err = e.to_string(),
        }
    }
    Err(anyhow!("Live search unavailable: {last_err}"))
}

fn sanitize_cd_filename(raw: &str) -> Option<String> {
    let trimmed = raw.trim().trim_matches('"').trim_matches('\'');
    let base = trimmed.rsplit(['/', '\\']).next().unwrap_or(trimmed).trim();
    let clean: String = base
        .chars()
        .filter(|&c| !c.is_control() && !matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*'))
        .collect();
    let clean = clean.trim().to_string();
    if clean.is_empty() || clean == "." || clean == ".." {
        None
    } else {
        Some(clean)
    }
}

fn percent_decode_utf8(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (
                (bytes[i + 1] as char).to_digit(16),
                (bytes[i + 2] as char).to_digit(16),
            ) {
                out.push(((hi << 4) | lo) as u8);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Parses an RFC 6266 / RFC 5987 `Content-Disposition` header value, preferring
/// `filename*=UTF-8''...` over `filename="..."`.
pub fn filename_from_content_disposition(header_val: &str) -> Option<String> {
    let mut ext_name: Option<String> = None;
    let mut plain_name: Option<String> = None;
    for part in header_val.split(';') {
        let p = part.trim();
        let low = p.to_ascii_lowercase();
        if low.starts_with("filename*=") {
            let val = p["filename*=".len()..].trim().trim_matches('"');
            let encoded = if let Some((_, rest)) = val.split_once("''") {
                rest
            } else if let Some((_, rest)) = val.split_once('\'') {
                rest.split_once('\'').map(|(_, r)| r).unwrap_or(rest)
            } else {
                val
            };
            let decoded = percent_decode_utf8(encoded);
            if let Some(clean) = sanitize_cd_filename(&decoded) {
                ext_name = Some(clean);
            }
        } else if low.starts_with("filename=") && plain_name.is_none() {
            let val = p["filename=".len()..].trim();
            let decoded = percent_decode_utf8(val);
            if let Some(clean) = sanitize_cd_filename(&decoded) {
                plain_name = Some(clean);
            }
        }
    }
    ext_name.or(plain_name)
}

/// Returns `true` when an HTTP response's `Content-Type` or leading bytes indicate
/// an HTML error/challenge page instead of a binary container download.
pub fn looks_like_html_error_page(content_type: &str, first_bytes: &[u8]) -> bool {
    let ct = content_type.to_ascii_lowercase();
    if ct.contains("text/html") || ct.contains("application/xhtml+xml") {
        return true;
    }
    let trimmed = first_bytes
        .strip_prefix(&[0xEF, 0xBB, 0xBF])
        .unwrap_or(first_bytes);
    let text = String::from_utf8_lossy(&trimmed[..trimmed.len().min(512)]);
    let low = text.trim_start().to_ascii_lowercase();
    low.starts_with("<!doctype html")
        || low.starts_with("<html")
        || low.starts_with("<head")
        || low.starts_with("<body")
        || low.starts_with("<script")
        || low.starts_with("<title")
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

    #[test]
    fn auto_split_groups_multi_game_pack_by_base_tid_and_prefix() {
        let files = vec![
            RuTrackerFile {
                path: "Bayonetta [010076F0049A2000][v0].nsp".into(),
                size: 1000,
                title_id: "010076F0049A2000".into(),
                kind: "BASE".into(),
            },
            RuTrackerFile {
                path: "Bayonetta [010076F0049A2800][v1.2.0].nsp".into(),
                size: 200,
                title_id: "010076F0049A2800".into(),
                kind: "UPDATE".into(),
            },
            RuTrackerFile {
                path: "Bayonetta 2/Bayonetta 2 [01007960049A0000][v0].nsp".into(),
                size: 2000,
                title_id: "01007960049A0000".into(),
                kind: "BASE".into(),
            },
            RuTrackerFile {
                path: "Bayonetta 2/Bayonetta 2 DLC [01007960049A1001].nsp".into(),
                size: 50,
                title_id: "01007960049A1001".into(),
                kind: "DLC".into(),
            },
            RuTrackerFile {
                path: "README.txt".into(),
                size: 10,
                title_id: String::new(),
                kind: "INFO".into(),
            },
        ];
        let slots = auto_split_game_slots("Bayonetta 1+2 Collection", &files);
        assert_eq!(slots.len(), 2);
        assert_eq!(slots[0].index, 0);
        assert_eq!(slots[1].index, 1);
        let tids: Vec<&str> = slots.iter().map(|s| s.title_id.as_str()).collect();
        assert!(tids.contains(&"010076F0049A2000"));
        assert!(tids.contains(&"01007960049A0000"));
        let bayo1 = slots.iter().find(|s| s.title_id == "010076F0049A2000").unwrap();
        assert_eq!(bayo1.display_version, "1.2.0");
    }

    #[test]
    fn format_auto_tags_omits_v_prefix_and_deduplicates() {
        assert_eq!(
            format_auto_tags("My Game", true, true, 5, "v1.2.3"),
            "My Game [1.2.3] [+5 DLC] [RUS] [MOD]"
        );
        assert_eq!(
            format_auto_tags("My Game [1.2.3] [RUS] [MOD] [+5 DLC]", true, true, 5, "v1.2.3"),
            "My Game [1.2.3] [RUS] [MOD] [+5 DLC]"
        );
        assert_eq!(
            format_auto_tags("My Game [v2.0.0]", false, false, 0, "2.0.0"),
            "My Game [v2.0.0]"
        );
    }

    #[test]
    fn group_files_by_category_buckets_all_five_categories() {
        let files = vec![
            RuTrackerFile { path: "game.nsp".into(), size: 10, title_id: String::new(), kind: "BASE".into() },
            RuTrackerFile { path: "upd.nsp".into(), size: 5, title_id: String::new(), kind: "UPDATE".into() },
            RuTrackerFile { path: "dlc.nsp".into(), size: 2, title_id: String::new(), kind: "DLC".into() },
            RuTrackerFile { path: "unlocker.nsp".into(), size: 1, title_id: String::new(), kind: "UNLOCKER".into() },
            RuTrackerFile { path: "mod.zip".into(), size: 3, title_id: String::new(), kind: "MOD".into() },
            RuTrackerFile { path: "readme.txt".into(), size: 1, title_id: String::new(), kind: "INFO".into() },
        ];
        let g = group_files_by_category(&files);
        assert_eq!(g["Base"].as_array().unwrap().len(), 1);
        assert_eq!(g["Update"].as_array().unwrap().len(), 1);
        assert_eq!(g["DLC"].as_array().unwrap().len(), 2);
        assert_eq!(g["Mod"].as_array().unwrap().len(), 1);
        assert_eq!(g["Other"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn search_topics_matches_cyrillic_unicode_and_multi_tokens() {
        let topics = vec![
            RuTrackerTopic {
                topic_id: "1".into(),
                title: "Зельда: Дыхание Дикой Природы [01007EF00011E000] [RUS / Рус]".into(),
                game_name: "Зельда: Дыхание Дикой Природы".into(),
                title_id: "01007EF00011E000".into(),
                seeds: 15,
                ..Default::default()
            },
            RuTrackerTopic {
                topic_id: "2".into(),
                title: "Mario Kart 8 Deluxe [ENG]".into(),
                game_name: "Mario Kart 8 Deluxe".into(),
                title_id: "0100152000022000".into(),
                seeds: 20,
                ..Default::default()
            },
        ];
        let hits = search_topics(&topics, "зельда рус", 10);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].topic_id, "1");
        assert!(search_topics(&topics, "ЗЕЛЬДА 01007EF00011E000", 10).len() == 1);
    }

    #[test]
    fn content_disposition_and_html_error_helpers_work() {
        assert_eq!(
            filename_from_content_disposition("attachment; filename=\"fallback.nsp\"; filename*=UTF-8''%D0%98%D0%B3%D1%80%D0%B0%201.nsz").as_deref(),
            Some("Игра 1.nsz")
        );
        assert_eq!(
            filename_from_content_disposition("attachment; filename=\"game.xci\"").as_deref(),
            Some("game.xci")
        );
        assert!(looks_like_html_error_page("text/html; charset=utf-8", b"PFS0"));
        assert!(looks_like_html_error_page("application/octet-stream", b"\n <!DOCTYPE html><html></html>"));
        assert!(!looks_like_html_error_page("application/octet-stream", b"PFS0\x01\x00\x00\x00"));
    }

    #[test]
    fn extract_internal_version_parses_brackets_parens_and_prefers_65536_plus() {
        assert_eq!(extract_internal_version("Game [01007EF00011E000][v65536].nsp"), Some(65536));
        assert_eq!(extract_internal_version("Game (v262144) [v131072].nsz"), Some(262144));
        assert_eq!(extract_internal_version("Update v131072 RUS"), Some(131072));
        assert_eq!(extract_internal_version("Game [v12345] [v65536]"), Some(65536));
        assert_eq!(extract_internal_version("Game [v0] [1.2.3]"), None);
    }

    #[test]
    fn clean_dlc_name_and_extract_clean_dlc_names_sanitize_and_deduplicate() {
        assert_eq!(
            clean_dlc_name(
                "Blasphemous \u{2014} Wounds of Eventide [010018E00D94B001][v0][DLC][RUS].nsz",
                Some("Blasphemous"),
            ).as_deref(),
            Some("Wounds of Eventide")
        );
        assert_eq!(
            clean_dlc_name(
                "Zelda - The Master Trials (DLC) (12.4 MB) (v65536) (ENG).nsp",
                Some("Zelda"),
            ).as_deref(),
            Some("The Master Trials")
        );
        assert_eq!(clean_dlc_name("01007EF00011F001_DLC_Unlocker_v0.nsp", Some("Zelda")), None);
        assert_eq!(clean_dlc_name("DLC 1", None), None);
        assert_eq!(clean_dlc_name("Unlocker", None), None);
        assert_eq!(clean_dlc_name("1", None), None);

        let mut titledb_dlcs = HashMap::new();
        titledb_dlcs.insert("01007EF00011F001".into(), "The Legend of Zelda: Breath of the Wild \u{2013} The Master Trials".into());
        titledb_dlcs.insert("01007EF00011F002".into(), "The Legend of Zelda: Breath of the Wild - The Champions' Ballad [DLC]".into());

        let files = vec![
            RuTrackerFile {
                path: "Zelda [01007EF00011E000][v0].nsp".into(),
                size: 1000,
                title_id: "01007EF00011E000".into(),
                kind: "BASE".into(),
            },
            RuTrackerFile {
                path: "DLC/01007EF00011F001 [v0].nsp".into(),
                size: 100,
                title_id: "01007EF00011F001".into(),
                kind: "DLC".into(),
            },
            RuTrackerFile {
                path: "DLC/duplicate_01007EF00011F001.nsp".into(),
                size: 100,
                title_id: "01007EF00011F001".into(),
                kind: "DLC".into(),
            },
            RuTrackerFile {
                path: "DLC/Pack_Two_01007EF00011F002.nsz".into(),
                size: 100,
                title_id: String::new(),
                kind: "BASE".into(), // detected via DLC TID in filename
            },
            RuTrackerFile {
                path: "DLC/Shadow_Expansion_[01007EF00011F003][v65536](15.2 MB).nsp".into(),
                size: 100,
                title_id: "01007EF00011F003".into(),
                kind: "DLC".into(),
            },
        ];
        let names = extract_clean_dlc_names(
            &files,
            "01007EF00011E000",
            "The Legend of Zelda: Breath of the Wild",
            &titledb_dlcs,
        );
        assert_eq!(
            names,
            vec![
                "The Master Trials".to_string(),
                "The Champions' Ballad".to_string(),
                "Shadow Expansion".to_string(),
            ]
        );
        for n in &names {
            assert!(!n.contains('[') && !n.contains(']'));
            assert!(!n.chars().any(|c| matches!(c, '\u{2012}'..='\u{2015}')));
        }
    }

    #[test]
    fn check_catalog_updates_marks_dlc_only_updates_outdated_and_avoids_tdb_double_count() {
        let mut items = vec![
            CatalogItem {
                id: "1".into(),
                title_id: "0100AAAA00010000".into(),
                title_en: "Alpha Quest".into(),
                display_version: "1.2.0".into(),
                dlc_count: 1,
                ..Default::default()
            },
            CatalogItem {
                id: "2".into(),
                title_id: "0100BBBB00020000".into(),
                title_en: "Beta Quest".into(),
                display_version: "1.0.0".into(),
                available_update_version: "1.1.0".into(),
                update_source: "TitleDB".into(),
                is_outdated: true,
                dlc_count: 0,
                ..Default::default()
            },
        ];
        let topics = vec![
            RuTrackerTopic {
                topic_id: "9001".into(),
                title_id: "0100AAAA00010000".into(),
                title: "Alpha Quest [1.2.0] + 3 DLC".into(),
                game_name: "Alpha Quest".into(),
                display_version: "1.2.0".into(),
                reg_time: 100,
                ..Default::default()
            },
            RuTrackerTopic {
                topic_id: "9002".into(),
                title_id: "0100BBBB00020000".into(),
                title: "Beta Quest [1.1.0]".into(),
                game_name: "Beta Quest".into(),
                display_version: "1.1.0".into(),
                reg_time: 100,
                ..Default::default()
            },
        ];
        let skipped = HashMap::new();
        let overrides = HashMap::new();
        let newly_found = check_catalog_updates_with_overrides(&mut items, &topics, &skipped, &overrides);
        // Item 1: DLC-only update (1 -> 3) must mark is_outdated = true and set update_topic_id
        assert!(items[0].is_outdated);
        assert_eq!(items[0].available_update_dlc, 3);
        assert_eq!(items[0].update_topic_id, "9001");
        // Item 2: already marked outdated by TitleDB (keep_tdb_ver), must NOT be double-counted
        assert_eq!(newly_found, 1);
    }
}
