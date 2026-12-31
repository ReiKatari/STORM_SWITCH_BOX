//! Local Catalog Scanner, TitleDB (nutdb.json.zst + online sync), 19-platform Nintendo Library (catalogs.zst),
//! eShop cover lookup, and Switch/Atmosphere Error Codes (2xxx-xxxx).
use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, RwLock};

use anyhow::Result;
use flate2::read::GzDecoder;
use rayon::prelude::*;
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::hac::format_title_id;
use crate::hac::keys::SwitchKeySet;
use crate::hac::nca::{NcaContentType, OpenedNca};
use crate::hac::nup::inspect_nup;
use crate::hac::pfs0::Pfs0Header;
use crate::hac::storage::{FileStorage, VirtualStorage};
use crate::hac::xci::OpenedXci;
use crate::models::{AppSettings, CatalogItem, LibraryGame};
use crate::n3ds::formats::inspect_3ds_file;

pub const NINTENDO_SYSTEMS: [&str; 19] = [
    "Nintendo Color TV-Game",
    "Nintendo Game & Watch",
    "NES / Famicom",
    "Famicom Disk System",
    "Game Boy",
    "SNES / Super Famicom",
    "Satellaview (BS-X)",
    "Virtual Boy",
    "Nintendo 64",
    "Game Boy Color",
    "Game Boy Advance",
    "Pokemon mini",
    "Nintendo GameCube",
    "Nintendo DS",
    "Wii",
    "Nintendo 3DS",
    "Wii U",
    "Nintendo Switch",
    "Nintendo Switch 2",
];

pub fn nintendo_systems_json() -> Value {
    serde_json::json!(NINTENDO_SYSTEMS)
}

#[derive(Debug, Clone, Default)]
pub struct TitleDbRich {
    pub name: String,
    pub publisher: String,
    pub developer: String,
    pub release_date: String,
    pub icon_url: String,
    pub dlc_total: u32,
    pub regions: String,
    pub category: String,
    pub languages: Vec<String>,
    pub description: String,
    pub intro: String,
    pub rating_age: String,
    pub players: String,
    pub screenshots: Vec<String>,
    pub latest_version_code: u32,
    pub latest_display_version: String,
}

#[derive(Debug, Clone, Default)]
pub struct CachedParsedTopic {
    pub display_version: String,
    pub title_versions: HashMap<String, String>,
    pub poster_url: String,
}

static CACHED_LIBRARY: RwLock<Option<Arc<Vec<LibraryGame>>>> = RwLock::new(None);
static CACHED_TITLEDB_NAMES_RW: RwLock<Option<Arc<HashMap<String, (String, String, String, String, u32, String)>>>> = RwLock::new(None);
static CACHED_TITLEDB_RICH_RW: RwLock<Option<Arc<HashMap<String, TitleDbRich>>>> = RwLock::new(None);
static LIBRARY_INIT_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
static TITLEDB_INIT_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
static COVER_NEG_CACHE: OnceLock<RwLock<HashMap<String, std::time::Instant>>> = OnceLock::new();
static ONLINE_TITLEDB_CACHE_DIR: OnceLock<PathBuf> = OnceLock::new();
static KNOWN_DISPLAY_VERSIONS: OnceLock<RwLock<HashMap<String, String>>> = OnceLock::new();
static LEGACY_PARSED_TOPICS: OnceLock<HashMap<String, CachedParsedTopic>> = OnceLock::new();

pub fn register_online_titledb_dir(cache_dir: &Path) {
    let _ = ONLINE_TITLEDB_CACHE_DIR.set(cache_dir.to_path_buf());
    let _ = known_display_versions_lock();
    let _ = load_legacy_parsed_topics_cached(cache_dir);
}

fn load_legacy_parsed_topics_cached(cache_dir: &Path) -> &'static HashMap<String, CachedParsedTopic> {
    LEGACY_PARSED_TOPICS.get_or_init(|| {
        let mut out = HashMap::new();
        let fp = cache_dir.join("rutracker_topic_parsed_v2.json");
        let Ok(bytes) = fs::read(&fp) else { return out; };
        let Ok(val) = serde_json::from_slice::<Value>(&bytes) else { return out; };
        let Some(obj) = val.as_object() else { return out; };
        for (tid, entry) in obj {
            let dv = entry
                .get("ParsedGameVersion")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .trim_start_matches(['v', 'V'])
                .trim()
                .to_string();
            let poster = entry
                .get("PosterUrl")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            let mut tv = HashMap::new();
            if let Some(m) = entry.get("ParsedTitleVersions").and_then(|v| v.as_object()) {
                for (k, vv) in m {
                    if let Some(vs) = vv.as_str() {
                        let clean = vs.trim().trim_start_matches(['v', 'V']).trim();
                        if !clean.is_empty() && clean.contains('.') {
                            tv.insert(k.to_ascii_uppercase(), clean.to_string());
                        }
                    }
                }
            }
            if !dv.is_empty() || !tv.is_empty() || !poster.is_empty() {
                out.insert(
                    tid.clone(),
                    CachedParsedTopic {
                        display_version: dv,
                        title_versions: tv,
                        poster_url: poster,
                    },
                );
            }
        }
        out
    })
}

pub fn lookup_legacy_parsed_topic(cache_dir: &Path, topic_id: &str) -> Option<CachedParsedTopic> {
    let tid = topic_id.trim();
    if tid.is_empty() {
        return None;
    }
    load_legacy_parsed_topics_cached(cache_dir).get(tid).cloned()
}

fn known_display_versions_lock() -> &'static RwLock<HashMap<String, String>> {
    KNOWN_DISPLAY_VERSIONS.get_or_init(|| {
        let mut map = HashMap::new();
        if let Some(cd) = ONLINE_TITLEDB_CACHE_DIR.get() {
            let fp = cd.join("known_display_versions.json");
            if let Ok(bytes) = fs::read(&fp) {
                if let Ok(parsed) = serde_json::from_slice::<HashMap<String, String>>(&bytes) {
                    map = parsed;
                }
            }
            // Merge legacy 9.0.1 known_display_versions_v2.json (supports both string and {"Version", "Authoritative"} entries)
            let fp_v2 = cd.join("known_display_versions_v2.json");
            if let Ok(bytes) = fs::read(&fp_v2) {
                if let Ok(val) = serde_json::from_slice::<Value>(&bytes) {
                    if let Some(obj) = val.as_object() {
                        for (k, v) in obj {
                            let (ver, auth) = if let Some(s) = v.as_str() {
                                (s.trim().trim_start_matches(['v', 'V']).trim(), false)
                            } else {
                                (
                                    v.get("Version")
                                        .and_then(|x| x.as_str())
                                        .unwrap_or("")
                                        .trim()
                                        .trim_start_matches(['v', 'V'])
                                        .trim(),
                                    v.get("Authoritative").and_then(|x| x.as_bool()).unwrap_or(false),
                                )
                            };
                            if !ver.is_empty() && ver.contains('.') && ver.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false) {
                                if auth || !map.contains_key(k) {
                                    map.insert(k.clone(), ver.to_string());
                                }
                            }
                        }
                    }
                }
            }
            // Seed from local catalog_cache.json for verified Switch titles
            let fp_cc = cd.join("catalog_cache.json");
            if let Ok(bytes) = fs::read(&fp_cc) {
                if let Ok(items) = serde_json::from_slice::<Vec<CatalogItem>>(&bytes) {
                    for it in items {
                        let tid_up = it.title_id.trim().to_ascii_uppercase();
                        let dv = it.display_version.trim().trim_start_matches(['v', 'V']).trim();
                        if tid_up.len() == 16 && it.version_code > 0 && crate::services::rutracker::is_valid_display_version(dv, it.version_code) && dv != "1.0.0" {
                            if let Some(base) = switch_base_title_id(&tid_up) {
                                map.entry(format!("{base}:{}", it.version_code))
                                    .or_insert_with(|| dv.to_string());
                            }
                        }
                    }
                }
            }
        }
        // Purge any bogus persisted entries (e.g. "196608.7", or ACNH 2228224 -> "0.6.3")
        map.retain(|k, v| {
            let iv = k.rsplit_once(':').and_then(|(_, s)| s.parse::<u32>().ok()).unwrap_or(0);
            crate::services::rutracker::is_valid_display_version(v, iv)
        });
        // Seed verified authoritative mappings for popular Switch titles missing from SGW
        const VERIFIED_DISPLAY_VERSIONS: &[(&str, &str)] = &[
            ("0100DCA0064A6000:327680", "1.4.0"), // Luigi's Mansion 3
            ("01001F5010DFA000:262144", "1.1.1"), // Pokemon Legends: Arceus
            ("0100A5C00D162000:655360", "1.3.7"), // Cuphead
            ("01006F8002326000:2228224", "3.0.3"), // Animal Crossing: New Horizons
            ("0100000000010000:393216", "1.4.1"), // Super Mario Odyssey
        ];
        for (k, v) in VERIFIED_DISPLAY_VERSIONS {
            map.insert((*k).to_string(), (*v).to_string());
        }
        RwLock::new(map)
    })
}

pub fn lookup_any_known_display_version_for_tid(title_id: &str, preferred_version_code: u32) -> Option<String> {
    let tid_up = title_id.trim().to_ascii_uppercase();
    if tid_up.len() != 16 {
        return None;
    }
    let base = switch_base_title_id(&tid_up).unwrap_or(tid_up);
    let guard = known_display_versions_lock().read().ok()?;
    let key = format!("{base}:{preferred_version_code}");
    guard.get(&key).cloned().filter(|v| !v.trim().is_empty())
}

pub fn lookup_known_display_version(title_id: &str, version_code: u32) -> Option<String> {
    if version_code == 0 {
        return None;
    }
    let tid_up = title_id.trim().to_ascii_uppercase();
    if tid_up.len() != 16 {
        return None;
    }
    let base = switch_base_title_id(&tid_up).unwrap_or(tid_up);
    let key = format!("{base}:{version_code}");
    let guard = known_display_versions_lock().read().ok()?;
    guard.get(&key).cloned().filter(|v| !v.trim().is_empty())
}

pub fn record_known_display_version(
    cache_dir: Option<&Path>,
    title_id: &str,
    version_code: u32,
    display_version: &str,
) {
    let dv = display_version.trim().trim_start_matches(['v', 'V']).trim();
    if dv.is_empty() || version_code == 0 {
        return;
    }
    if !crate::services::rutracker::is_valid_display_version(dv, version_code) {
        return;
    }
    let tid_up = title_id.trim().to_ascii_uppercase();
    if tid_up.len() != 16 {
        return;
    }
    let base = switch_base_title_id(&tid_up).unwrap_or(tid_up);
    let key = format!("{base}:{version_code}");
    let mut changed = false;
    if let Ok(mut w) = known_display_versions_lock().write() {
        if w.get(&key).map(|s| s.as_str()) != Some(dv) {
            w.insert(key, dv.to_string());
            changed = true;
        }
        if changed {
            if let Some(cd) = cache_dir.or_else(|| ONLINE_TITLEDB_CACHE_DIR.get().map(|p| p.as_path())) {
                if let Ok(bytes) = serde_json::to_vec(&*w) {
                    let _ = crate::storage::atomic_write_bytes(&cd.join("known_display_versions.json"), &bytes);
                }
            }
        }
    }
}

/// Batch-records multiple known display versions under a single write lock and at most one atomic disk write.
pub fn record_known_display_versions_batch(
    cache_dir: Option<&Path>,
    entries: &[(String, u32, String)],
) {
    if entries.is_empty() {
        return;
    }
    let mut changed = false;
    if let Ok(mut w) = known_display_versions_lock().write() {
        for (title_id, version_code, display_version) in entries {
            let dv = display_version.trim().trim_start_matches(['v', 'V']).trim();
            if dv.is_empty() || *version_code == 0 {
                continue;
            }
            if !crate::services::rutracker::is_valid_display_version(dv, *version_code) {
                continue;
            }
            let tid_up = title_id.trim().to_ascii_uppercase();
            if tid_up.len() != 16 {
                continue;
            }
            let base = switch_base_title_id(&tid_up).unwrap_or(tid_up);
            let key = format!("{base}:{version_code}");
            if w.get(&key).map(|s| s.as_str()) != Some(dv) {
                w.insert(key, dv.to_string());
                changed = true;
            }
        }
        if changed {
            if let Some(cd) = cache_dir.or_else(|| ONLINE_TITLEDB_CACHE_DIR.get().map(|p| p.as_path())) {
                if let Ok(bytes) = serde_json::to_vec(&*w) {
                    let _ = crate::storage::atomic_write_bytes(&cd.join("known_display_versions.json"), &bytes);
                }
            }
        }
    }
}

pub fn load_catalog_cache(cache_dir: &Path) -> Vec<CatalogItem> {
    let fp = cache_dir.join("catalog_cache.json");
    fs::read_to_string(&fp)
        .ok()
        .and_then(|s| serde_json::from_str::<Vec<CatalogItem>>(s.trim_start_matches('\u{feff}')).ok())
        .unwrap_or_default()
}

pub fn save_catalog_cache(cache_dir: &Path, items: &[CatalogItem]) -> Result<()> {
    let _ = fs::create_dir_all(cache_dir);
    let bytes = serde_json::to_vec(items)?;
    crate::storage::atomic_write_bytes(&cache_dir.join("catalog_cache.json"), &bytes)
}

pub fn extract_storm_filename_meta(stem: &str) -> (String, String, u32) {
    // Matches STORM naming pattern: "(3.2.0 - 458752 - 040074A01BF12000)"
    static STORM_META_RE: OnceLock<regex::Regex> = OnceLock::new();
    let re = STORM_META_RE.get_or_init(|| {
        regex::Regex::new(r"\((\d+(?:\.\d+){1,4}[a-zA-Z]?)\s*-\s*(\d+)\s*-\s*([0-9A-Fa-f]{16})\)")
            .expect("valid storm meta regex")
    });
    if let Some(cap) = re.captures(stem) {
        let dv = cap.get(1).map(|m| m.as_str().to_string()).unwrap_or_default();
        let vc = cap.get(2).and_then(|m| m.as_str().parse::<u32>().ok()).unwrap_or(0);
        let tid = cap.get(3).map(|m| m.as_str().to_ascii_uppercase()).unwrap_or_default();
        return (dv, tid, vc);
    }
    (String::new(), String::new(), 0)
}

fn get_library_arc() -> Arc<Vec<LibraryGame>> {
    if let Ok(g) = CACHED_LIBRARY.read() {
        if let Some(ref arc) = *g {
            return Arc::clone(arc);
        }
    }
    let _init = LIBRARY_INIT_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    if let Ok(g) = CACHED_LIBRARY.read() {
        if let Some(ref arc) = *g {
            return Arc::clone(arc);
        }
    }
    let loaded = Arc::new(load_all_library_games());
    if let Ok(mut w) = CACHED_LIBRARY.write() {
        *w = Some(Arc::clone(&loaded));
    }
    loaded
}

pub fn get_titledb_names_arc() -> Arc<HashMap<String, (String, String, String, String, u32, String)>> {
    if let Ok(g) = CACHED_TITLEDB_NAMES_RW.read() {
        if let Some(ref arc) = *g {
            return Arc::clone(arc);
        }
    }
    // Derive lightweight names projection from the single parsed TitleDbRich snapshot (parse nutdb.json.zst ONCE!)
    let rich = get_titledb_rich_arc();
    let mut map: HashMap<String, (String, String, String, String, u32, String)> =
        HashMap::with_capacity(rich.len());
    for (tid, info) in rich.iter() {
        if !tid.is_empty() && !info.name.is_empty() {
            map.insert(
                tid.clone(),
                (
                    info.name.clone(),
                    info.publisher.clone(),
                    info.release_date.clone(),
                    info.icon_url.clone(),
                    info.dlc_total,
                    info.regions.clone(),
                ),
            );
        }
    }
    let loaded = Arc::new(map);
    if let Ok(mut w) = CACHED_TITLEDB_NAMES_RW.write() {
        *w = Some(Arc::clone(&loaded));
    }
    loaded
}

pub fn get_titledb_rich_arc() -> Arc<HashMap<String, TitleDbRich>> {
    if let Ok(g) = CACHED_TITLEDB_RICH_RW.read() {
        if let Some(ref arc) = *g {
            return Arc::clone(arc);
        }
    }
    let _init = TITLEDB_INIT_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    if let Ok(g) = CACHED_TITLEDB_RICH_RW.read() {
        if let Some(ref arc) = *g {
            return Arc::clone(arc);
        }
    }
    let loaded = Arc::new(load_local_titledb_rich());
    if let Ok(mut w) = CACHED_TITLEDB_RICH_RW.write() {
        *w = Some(Arc::clone(&loaded));
    }
    loaded
}

/// Clears cached Nintendo library and TitleDB maps so the next query reloads from disk.
pub fn invalidate_library_cache() {
    if let Ok(mut w) = CACHED_LIBRARY.write() {
        *w = None;
    }
    if let Ok(mut w) = CACHED_TITLEDB_NAMES_RW.write() {
        *w = None;
    }
    if let Ok(mut w) = CACHED_TITLEDB_RICH_RW.write() {
        *w = None;
    }
}

/// `(name, publisher, release_date, icon_url, dlc_total, regions)` keyed by uppercase TitleID.
pub fn cached_titledb_names() -> Arc<HashMap<String, (String, String, String, String, u32, String)>> {
    get_titledb_names_arc()
}

pub fn cached_titledb_rich() -> Arc<HashMap<String, TitleDbRich>> {
    get_titledb_rich_arc()
}

/// Returns `(latest_version_code, latest_display_version, dlc_tid_to_clean_name_map)`
/// from cached `TitleDbRich` (`nutdb.json.zst` + `versions.json`) for `base_tid`.
pub fn lookup_titledb_meta_and_dlcs(
    base_tid: &str,
) -> (Option<u32>, Option<String>, HashMap<String, String>) {
    let clean = base_tid.trim().to_ascii_uppercase();
    if clean.len() < 13 || !clean.chars().take(13).all(|c| c.is_ascii_hexdigit()) {
        return (None, None, HashMap::new());
    }
    let prefix13 = &clean[..13];
    let norm_base = if clean.len() == 16 {
        switch_base_title_id(&clean).unwrap_or_else(|| format!("{prefix13}000"))
    } else {
        format!("{prefix13}000")
    };
    let rich = get_titledb_rich_arc();
    let (ver_code, disp_ver) = rich
        .get(&norm_base)
        .or_else(|| rich.get(&clean))
        .map(|info| {
            let vc = (info.latest_version_code > 0).then_some(info.latest_version_code);
            let dv = (!info.latest_display_version.trim().is_empty())
                .then(|| info.latest_display_version.trim().to_string());
            (vc, dv)
        })
        .unwrap_or((None, None));

    let mut dlc_map: HashMap<String, String> = HashMap::new();
    for (tid, info) in rich.iter() {
        let tid_up = tid.trim().to_ascii_uppercase();
        if tid_up.len() != 16 {
            continue;
        }
        if switch_base_title_id(&tid_up).as_deref() != Some(norm_base.as_str()) {
            continue;
        }
        if let Ok(num) = u64::from_str_radix(&tid_up, 16) {
            if (num & 0x1FFF) >= 0x1000 && !info.name.trim().is_empty() {
                dlc_map.insert(tid_up, normalize_titledb_text(&info.name));
            }
        }
    }
    (ver_code, disp_ver, dlc_map)
}

fn switch_base_title_id(tid: &str) -> Option<String> {
    let clean = tid.trim();
    if clean.len() != 16 {
        return None;
    }
    let num = u64::from_str_radix(clean, 16).ok()?;
    Some(format!("{:016X}", crate::hac::normalize_base_title_id(num)))
}

fn is_switch_dlc_title_id(tid: &str) -> bool {
    let clean = tid.trim();
    if clean.len() != 16 {
        return false;
    }
    let up = clean.to_ascii_uppercase();
    if !up.starts_with("01") && !up.starts_with("04") {
        return false;
    }
    u64::from_str_radix(&up, 16)
        .map(|num| (num & 0x1FFF) >= 0x1000)
        .unwrap_or(false)
}

fn normalize_titledb_text(s: &str) -> String {
    let collapsed = s.split_whitespace().collect::<Vec<_>>().join(" ");
    sanitize_dashes(&collapsed)
}

pub fn overlay_versions_json(map: &mut HashMap<String, TitleDbRich>, cache_dir: &Path) {
    let p = cache_dir.join("versions.json");
    let Ok(bytes) = fs::read(p) else { return; };
    let Ok(val) = serde_json::from_slice::<Value>(&bytes) else { return; };
    if let Some(obj) = val.as_object() {
        for (k, v) in obj {
            let base = crate::hac::normalize_base_title_id_hex(k);
            let max_ver = v.as_object()
                .map(|vo| vo.keys().filter_map(|vk| vk.parse::<u32>().ok()).max().unwrap_or(0))
                .unwrap_or(0);
            if max_ver > 0 {
                let entry = map.entry(base).or_default();
                if max_ver > entry.latest_version_code {
                    entry.latest_version_code = max_ver;
                }
            }
        }
    }
}

pub fn load_local_titledb_rich() -> HashMap<String, TitleDbRich> {
    let mut map: HashMap<String, TitleDbRich> = HashMap::new();
    let mut dlc_counts: HashMap<u64, u32> = HashMap::new();
    let parse_obj = |val: &Value, dst: &mut HashMap<String, TitleDbRich>, dlcs: &mut HashMap<u64, u32>| {
        if let Some(obj) = val.as_object() {
            for (k, v) in obj {
                let tid = v.get("id").and_then(|x| x.as_str()).unwrap_or(k).to_ascii_uppercase();
                if let Ok(num) = u64::from_str_radix(&tid, 16) {
                    if (num & 0x1FFF) >= 0x1000 {
                        *dlcs.entry(num & 0xFFFF_FFFF_FFFF_E000).or_insert(0) += 1;
                    }
                }
                if tid.is_empty() { continue; }
                let name = v.get("name").and_then(|x| x.as_str()).map(sanitize_dashes).unwrap_or_default();
                let publisher = v.get("publisher").and_then(|x| x.as_str()).unwrap_or("").to_string();
                let developer = v.get("developer").and_then(|x| x.as_str()).unwrap_or("").to_string();
                let icon_url = v.get("iconUrl").or_else(|| v.get("bannerUrl")).and_then(|x| x.as_str()).unwrap_or("").to_string();
                let regions = v.get("region").and_then(|x| x.as_str()).unwrap_or("").to_string();
                let rel = v.get("releaseDate").and_then(|x| x.as_i64()).map(|d| {
                    let s = d.to_string();
                    if s.len() == 8 { format!("{}.{}.{}", &s[6..8], &s[4..6], &s[0..4]) } else { s }
                }).unwrap_or_default();
                let category = v.get("category").and_then(|x| x.as_array())
                    .map(|arr| arr.iter().filter_map(|c| c.as_str()).collect::<Vec<_>>().join(", "))
                    .unwrap_or_default();
                let languages = v.get("languages").and_then(|x| x.as_array())
                    .map(|arr| arr.iter().filter_map(|l| l.as_str().map(|s| s.to_ascii_uppercase())).collect::<Vec<_>>())
                    .unwrap_or_default();
                let description = v.get("description").and_then(|x| x.as_str()).map(sanitize_dashes).unwrap_or_default();
                let intro = v.get("intro").and_then(|x| x.as_str()).map(normalize_titledb_text).unwrap_or_default();
                let rating_age = v.get("rating").and_then(|x| {
                    if let Some(n) = x.as_i64() {
                        (n >= 0).then(|| format!("{n}+"))
                    } else if let Some(s) = x.as_str() {
                        let t = s.trim().trim_end_matches('+');
                        (!t.is_empty()).then(|| format!("{t}+"))
                    } else {
                        None
                    }
                }).unwrap_or_default();
                let players = v.get("numberOfPlayers").or_else(|| v.get("players")).and_then(|x| {
                    if let Some(n) = x.as_u64() {
                        if n == 0 { None }
                        else if n == 1 { Some("1".to_string()) }
                        else { Some(format!("1-{n}")) }
                    } else if let Some(s) = x.as_str() {
                        let t = sanitize_dashes(s.trim());
                        (!t.is_empty()).then_some(t)
                    } else {
                        None
                    }
                }).unwrap_or_default();
                let screenshots = v.get("screenshots").and_then(|x| x.as_array())
                    .map(|arr| arr.iter().filter_map(|s| s.as_str().map(String::from)).take(12).collect::<Vec<_>>())
                    .unwrap_or_default();
                let ver_code = v.get("version").and_then(|x| x.as_u64()).unwrap_or(0) as u32;
                let entry = dst.entry(tid).or_default();
                if !name.is_empty() { entry.name = name; }
                if !publisher.is_empty() { entry.publisher = publisher; }
                if !developer.is_empty() { entry.developer = developer; }
                if !rel.is_empty() { entry.release_date = rel; }
                if !icon_url.is_empty() { entry.icon_url = icon_url; }
                if !regions.is_empty() { entry.regions = regions; }
                if !category.is_empty() { entry.category = category; }
                if !languages.is_empty() { entry.languages = languages; }
                if !description.is_empty() { entry.description = description; }
                if !intro.is_empty() { entry.intro = intro; }
                if !rating_age.is_empty() { entry.rating_age = rating_age; }
                if !players.is_empty() { entry.players = players; }
                if !screenshots.is_empty() { entry.screenshots = screenshots; }
                if ver_code > entry.latest_version_code { entry.latest_version_code = ver_code; }
            }
        }
    };
    if let Some(path) = find_db_file("nutdb.json.zst") {
        if let Ok(raw) = fs::read(path) {
            if let Ok(dec) = zstd::stream::decode_all(std::io::Cursor::new(raw)) {
                if let Ok(val) = serde_json::from_slice::<Value>(&dec) {
                    parse_obj(&val, &mut map, &mut dlc_counts);
                }
            }
        }
    }
    if let Some(cd) = ONLINE_TITLEDB_CACHE_DIR.get() {
        if let Ok(bytes) = fs::read(cd.join("titledb.json")) {
            if let Ok(val) = serde_json::from_slice::<Value>(&bytes) {
                parse_obj(&val, &mut map, &mut dlc_counts);
            }
        }
        // Optional Russian titles overlay (ru.json)
        if let Ok(bytes) = fs::read(cd.join("titledb_ru.json")) {
            if let Ok(val) = serde_json::from_slice::<Value>(&bytes) {
                if let Some(obj) = val.as_object() {
                    for (k, v) in obj {
                        let tid = v.get("id").and_then(|x| x.as_str()).unwrap_or(k).to_ascii_uppercase();
                        if tid.is_empty() { continue; }
                        if let Some(desc) = v.get("description").and_then(|x| x.as_str()) {
                            let clean_d = sanitize_dashes(desc);
                            if !clean_d.is_empty() {
                                map.entry(tid.clone()).or_default().description = clean_d;
                            }
                        }
                        if let Some(nm) = v.get("name").and_then(|x| x.as_str()) {
                            let e = map.entry(tid).or_default();
                            if e.name.is_empty() {
                                e.name = sanitize_dashes(nm);
                            }
                        }
                    }
                }
            }
        }
        overlay_versions_json(&mut map, cd);
    }
    // Enrich latest_display_version from persistent known_display_versions.json
    if let Ok(kdv) = known_display_versions_lock().read() {
        for (tid, entry) in map.iter_mut() {
            if entry.latest_version_code > 0 && entry.latest_display_version.is_empty() {
                if let Some(base) = switch_base_title_id(tid) {
                    if let Some(dv) = kdv.get(&format!("{base}:{}", entry.latest_version_code)) {
                        entry.latest_display_version = dv.clone();
                    }
                }
            }
        }
    }
    for (tid, entry) in map.iter_mut() {
        if let Ok(num) = u64::from_str_radix(tid, 16) {
            let base = num & 0xFFFF_FFFF_FFFF_E000;
            if let Some(&cnt) = dlc_counts.get(&base) {
                entry.dlc_total = entry.dlc_total.max(cnt);
            }
        }
    }
    map
}

fn apply_version_override(item: &mut CatalogItem, overrides: &HashMap<String, String>) {
    if overrides.is_empty() {
        return;
    }
    let tid_up = item.title_id.trim().to_ascii_uppercase();
    let base_tid = switch_base_title_id(&tid_up).unwrap_or_else(|| tid_up.clone());
    let ov_opt = overrides
        .get(&tid_up)
        .or_else(|| overrides.get(&base_tid))
        .or_else(|| overrides.get(&item.path))
        .or_else(|| {
            overrides.iter().find_map(|(k, v)| {
                let ku = k.trim().to_ascii_uppercase();
                ((!tid_up.is_empty() && (ku == tid_up || ku == base_tid)) || k == &item.path).then_some(v)
            })
        });
    let Some(raw) = ov_opt else { return; };
    let clean = sanitize_dashes(raw.trim()).trim_start_matches(['v', 'V']).trim().to_string();
    if clean.is_empty() {
        return;
    }
    if let Ok(code) = clean.parse::<u32>() {
        item.version = code.to_string();
        item.version_code = code;
    } else if let Some(hex) = clean.strip_prefix("0x").or_else(|| clean.strip_prefix("0X")) {
        if let Ok(code) = u32::from_str_radix(hex, 16) {
            item.version = code.to_string();
            item.version_code = code;
        }
    } else {
        item.display_version = clean;
    }
}

pub fn check_catalog_against_titledb_with_overrides(
    items: &mut [CatalogItem],
    version_overrides: &HashMap<String, String>,
) -> usize {
    let base_rich = get_titledb_rich_arc();
    let rich_arc: Arc<HashMap<String, TitleDbRich>> = if let Some(cd) = ONLINE_TITLEDB_CACHE_DIR.get() {
        let vp = cd.join("versions.json");
        if let Ok(meta) = fs::metadata(&vp) {
            let mtime = meta.modified().ok().and_then(|x| x.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
            let key = (Arc::as_ptr(&base_rich) as usize, mtime, meta.len());
            static OVERLAY_CACHE: OnceLock<RwLock<Option<((usize, u64, u64), Arc<HashMap<String, TitleDbRich>>)>>> = OnceLock::new();
            let cache = OVERLAY_CACHE.get_or_init(|| RwLock::new(None));
            let hit = cache.read().ok().and_then(|g| g.as_ref().filter(|(k, _)| *k == key).map(|(_, v)| v.clone()));
            if let Some(cached) = hit {
                cached
            } else {
                let mut m = (*base_rich).clone();
                overlay_versions_json(&mut m, cd);
                let built = Arc::new(m);
                if let Ok(mut w) = cache.write() {
                    *w = Some((key, built.clone()));
                }
                built
            }
        } else {
            base_rich
        }
    } else {
        base_rich
    };
    let rich: &HashMap<String, TitleDbRich> = rich_arc.as_ref();
    let mut outdated = 0usize;
    for item in items.iter_mut() {
        apply_version_override(item, version_overrides);
        if item.title_id.is_empty() { continue; }
        let tid_up = item.title_id.to_ascii_uppercase();
        let base_tid = switch_base_title_id(&tid_up).unwrap_or_else(|| tid_up.clone());
        if let Some(info) = rich.get(&tid_up).or_else(|| rich.get(&base_tid)) {
            if info.latest_version_code > 0 {
                item.latest_version_code = info.latest_version_code;
            }
            if !info.latest_display_version.is_empty() {
                item.latest_version = info.latest_display_version.clone();
            }
            if item.version_code > 0 && item.latest_version_code > item.version_code {
                item.is_outdated = true;
                if item.available_update_version.is_empty() {
                    item.available_update_version = if !item.latest_version.is_empty() {
                        item.latest_version.clone()
                    } else {
                        item.latest_version_code.to_string()
                    };
                }
                if item.update_source.is_empty() {
                    item.update_source = "TitleDB".into();
                }
                if !item.update_skipped { outdated += 1; }
            } else if item.version_code >= item.latest_version_code && item.update_source == "TitleDB" {
                item.is_outdated = false;
                item.available_update_version.clear();
                item.update_source.clear();
            }
        }
    }
    outdated
}

pub fn check_catalog_against_titledb(items: &mut [CatalogItem]) -> usize {
    let empty = HashMap::new();
    check_catalog_against_titledb_with_overrides(items, &empty)
}

pub fn check_catalog_updates(items: &mut [CatalogItem], version_overrides: &HashMap<String, u32>) -> usize {
    let str_overrides: HashMap<String, String> = version_overrides
        .iter()
        .map(|(k, v)| (k.clone(), v.to_string()))
        .collect();
    check_catalog_against_titledb_with_overrides(items, &str_overrides)
}

fn is_forbidden_ip(ip: std::net::IpAddr) -> bool {
    match ip {
        std::net::IpAddr::V4(v4) => {
            v4.is_loopback()
                || v4.is_private()
                || v4.is_link_local()
                || v4.is_unspecified()
                || v4.is_broadcast()
                || v4.is_multicast()
                || v4.is_documentation()
        }
        std::net::IpAddr::V6(v6) => {
            if let Some(mapped) = v6.to_ipv4_mapped() {
                return is_forbidden_ip(std::net::IpAddr::V4(mapped));
            }
            let segs = v6.segments();
            let is_ula = (segs[0] & 0xFE00) == 0xFC00;
            let is_link_local = (segs[0] & 0xFFC0) == 0xFE80;
            v6.is_loopback() || v6.is_unspecified() || v6.is_multicast() || is_ula || is_link_local
        }
    }
}

/// Validates that `raw` is an external HTTPS URL and does not target localhost, `.local`,
/// loopback, RFC1918 private networks, link-local, unspecified, or IPv6 ULA/link-local ranges.
pub fn validate_safe_https_url(raw: &str) -> Result<()> {
    use std::net::ToSocketAddrs;
    let u = url::Url::parse(raw.trim()).map_err(|e| anyhow::anyhow!("Invalid URL: {e}"))?;
    if !u.scheme().eq_ignore_ascii_case("https") {
        return Err(anyhow::anyhow!("Only HTTPS URLs are permitted"));
    }
    let host = u.host_str().ok_or_else(|| anyhow::anyhow!("URL missing host"))?;
    let hl = host.trim_end_matches('.').to_ascii_lowercase();
    if hl.is_empty() || hl == "localhost" || hl.ends_with(".localhost") || hl.ends_with(".local") || hl == "ip6-localhost" {
        return Err(anyhow::anyhow!("Blocked local host: {host}"));
    }
    if hl == "stormgamesworld.ru" || hl.ends_with(".stormgamesworld.ru") {
        return Ok(());
    }
    match u.host() {
        Some(url::Host::Ipv4(v4)) => {
            if is_forbidden_ip(std::net::IpAddr::V4(v4)) {
                return Err(anyhow::anyhow!("Blocked private/loopback IPv4 address: {v4}"));
            }
        }
        Some(url::Host::Ipv6(v6)) => {
            if is_forbidden_ip(std::net::IpAddr::V6(v6)) {
                return Err(anyhow::anyhow!("Blocked private/loopback IPv6 address: {v6}"));
            }
        }
        Some(url::Host::Domain(dom)) => {
            if let Ok(ip) = dom.parse::<std::net::IpAddr>() {
                if is_forbidden_ip(ip) {
                    return Err(anyhow::anyhow!("Blocked private/loopback IP address: {ip}"));
                }
            } else {
                let port = u.port_or_known_default().unwrap_or(443);
                if let Ok(addrs) = (dom, port).to_socket_addrs() {
                    for sa in addrs {
                        if is_forbidden_ip(sa.ip()) {
                            return Err(anyhow::anyhow!("Blocked DNS resolution to private/loopback IP: {}", sa.ip()));
                        }
                    }
                }
            }
        }
        None => return Err(anyhow::anyhow!("URL missing host")),
    }
    Ok(())
}

/// Non-blocking async SSRF validation using `tokio::net::lookup_host` instead of blocking DNS on tokio threads.
pub async fn validate_safe_https_url_async(raw: &str) -> Result<()> {
    let u = url::Url::parse(raw.trim()).map_err(|e| anyhow::anyhow!("Invalid URL: {e}"))?;
    if !u.scheme().eq_ignore_ascii_case("https") {
        return Err(anyhow::anyhow!("Only HTTPS URLs are permitted"));
    }
    let host = u.host_str().ok_or_else(|| anyhow::anyhow!("URL missing host"))?;
    let hl = host.trim_end_matches('.').to_ascii_lowercase();
    if hl.is_empty() || hl == "localhost" || hl.ends_with(".localhost") || hl.ends_with(".local") || hl == "ip6-localhost" {
        return Err(anyhow::anyhow!("Blocked local host: {host}"));
    }
    if hl == "stormgamesworld.ru" || hl.ends_with(".stormgamesworld.ru") {
        return Ok(());
    }
    match u.host() {
        Some(url::Host::Ipv4(v4)) => {
            if is_forbidden_ip(std::net::IpAddr::V4(v4)) {
                return Err(anyhow::anyhow!("Blocked private/loopback IPv4 address: {v4}"));
            }
        }
        Some(url::Host::Ipv6(v6)) => {
            if is_forbidden_ip(std::net::IpAddr::V6(v6)) {
                return Err(anyhow::anyhow!("Blocked private/loopback IPv6 address: {v6}"));
            }
        }
        Some(url::Host::Domain(dom)) => {
            if let Ok(ip) = dom.parse::<std::net::IpAddr>() {
                if is_forbidden_ip(ip) {
                    return Err(anyhow::anyhow!("Blocked private/loopback IP address: {ip}"));
                }
            } else {
                let port = u.port_or_known_default().unwrap_or(443);
                if let Ok(addrs) = tokio::net::lookup_host((dom, port)).await {
                    for sa in addrs {
                        if is_forbidden_ip(sa.ip()) {
                            return Err(anyhow::anyhow!("Blocked DNS resolution to private/loopback IP: {}", sa.ip()));
                        }
                    }
                }
            }
        }
        None => return Err(anyhow::anyhow!("URL missing host")),
    }
    Ok(())
}

/// Builds a reqwest Client that validates every redirect hop against SSRF/non-HTTPS rules.
pub fn build_safe_https_client(timeout: std::time::Duration) -> Result<reqwest::Client> {
    let policy = reqwest::redirect::Policy::custom(|attempt| {
        if attempt.previous().len() >= 5 {
            return attempt.error("Too many HTTP redirects");
        }
        match validate_safe_https_url(attempt.url().as_str()) {
            Ok(()) => attempt.follow(),
            Err(e) => attempt.error(e.to_string()),
        }
    });
    Ok(reqwest::Client::builder()
        .timeout(timeout)
        .redirect(policy)
        .user_agent("STORM-SWITCH-BOX")
        .build()?)
}

pub(crate) async fn read_capped_bytes(resp: reqwest::Response, max_bytes: usize) -> Option<Vec<u8>> {
    use futures_util::StreamExt;
    if let Some(cl) = resp.content_length() {
        if cl as usize > max_bytes {
            return None;
        }
    }
    let mut out = Vec::new();
    let mut stream = resp.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let b = chunk.ok()?;
        if out.len().saturating_add(b.len()) > max_bytes {
            return None;
        }
        out.extend_from_slice(&b);
    }
    Some(out)
}

pub fn save_icon_cached(icons_dir: &Path, data: &[u8], ext: &str) -> String {
    let mut h = Sha256::new();
    h.update(data);
    let dig = h.finalize();
    let name = format!("{}.{}", crate::hac::hex_encode(&dig[..8]), ext);
    let path = icons_dir.join(&name);
    if !path.is_file() {
        let _ = fs::create_dir_all(icons_dir);
        let _ = crate::storage::atomic_write_bytes(&path, data);
    }
    format!("/api/icon/{name}")
}

fn sanitize_dashes(s: &str) -> String {
    if !s.chars().any(|c| matches!(c, '\u{2012}'..='\u{2015}')) {
        return s.to_string();
    }
    s.chars()
        .map(|c| if matches!(c, '\u{2012}'..='\u{2015}') { '-' } else { c })
        .collect()
}

fn map_catalog_system(cat_name: &str) -> &str {
    match cat_name {
        "BsxCatalogData" => "Satellaview (BS-X)",
        "FdsCatalogData" => "Famicom Disk System",
        "GameBoyCatalogData" => "Game Boy",
        "GameCubeCatalogData" => "Nintendo GameCube",
        "GbaCatalogData" => "Game Boy Advance",
        "GbcCatalogData" => "Game Boy Color",
        "N64CatalogData" => "Nintendo 64",
        "NdsCatalogData" => "Nintendo DS",
        "NesCatalogData" => "NES / Famicom",
        "PokemonMiniCatalogData" => "Pokemon mini",
        "SnesCatalogData" => "SNES / Super Famicom",
        "Switch2CatalogData" => "Nintendo Switch 2",
        "SwitchExtraCatalogData" => "Nintendo Switch",
        "ThreeDsCatalogData" => "Nintendo 3DS",
        "VirtualBoyCatalogData" => "Virtual Boy",
        "WiiCatalogData" => "Wii",
        "WiiUCatalogData" => "Wii U",
        other => other,
    }
}

fn decompress_catalog_blob(raw: &[u8]) -> Option<Vec<u8>> {
    if raw.len() >= 2 && raw[0] == 0x1f && raw[1] == 0x8b {
        let mut gz = GzDecoder::new(raw);
        let mut out = Vec::new();
        gz.read_to_end(&mut out).ok()?;
        Some(out)
    } else if raw.len() >= 4 && raw[..4] == [0x28, 0xb5, 0x2f, 0xfd] {
        zstd::stream::decode_all(std::io::Cursor::new(raw)).ok()
    } else {
        Some(raw.to_vec())
    }
}

fn read_u16_le(buf: &[u8], off: &mut usize) -> Option<u16> {
    let end = off.checked_add(2)?;
    let b: [u8; 2] = buf.get(*off..end)?.try_into().ok()?;
    *off = end;
    Some(u16::from_le_bytes(b))
}

fn read_u32_le(buf: &[u8], off: &mut usize) -> Option<u32> {
    let end = off.checked_add(4)?;
    let b: [u8; 4] = buf.get(*off..end)?.try_into().ok()?;
    *off = end;
    Some(u32::from_le_bytes(b))
}

fn read_i32_le(buf: &[u8], off: &mut usize) -> Option<i32> {
    let end = off.checked_add(4)?;
    let b: [u8; 4] = buf.get(*off..end)?.try_into().ok()?;
    *off = end;
    Some(i32::from_le_bytes(b))
}

fn read_str_u16(buf: &[u8], off: &mut usize) -> Option<String> {
    let len = read_u16_le(buf, off)? as usize;
    if len == 0 {
        return Some(String::new());
    }
    let end = off.checked_add(len)?;
    let slice = buf.get(*off..end)?;
    *off = end;
    Some(sanitize_dashes(&String::from_utf8_lossy(slice)))
}

fn parse_scat_binary(data: &[u8]) -> Option<Vec<LibraryGame>> {
    if data.len() < 8 || &data[..4] != b"SCAT" {
        return None;
    }
    let mut off = 4usize;
    let catalog_count = read_u32_le(data, &mut off)? as usize;
    let mut games = Vec::new();
    for _ in 0..catalog_count {
        let cat_name = read_str_u16(data, &mut off)?;
        let sys_label = map_catalog_system(&cat_name).to_string();
        let entry_count = read_u32_le(data, &mut off)? as usize;
        if entry_count > 2_000_000 {
            return None;
        }
        games.reserve(entry_count.min(65_536));
        for _ in 0..entry_count {
            let title = read_str_u16(data, &mut off)?;
            let genre = read_str_u16(data, &mut off)?;
            let year = read_i32_le(data, &mut off)?;
            let developer = read_str_u16(data, &mut off)?;
            let publisher = read_str_u16(data, &mut off)?;
            let region = read_str_u16(data, &mut off)?;
            let description = read_str_u16(data, &mut off)?;
            let title_id = read_str_u16(data, &mut off)?;
            let edition = read_str_u16(data, &mut off)?;
            let version = read_str_u16(data, &mut off)?;
            let language = read_str_u16(data, &mut off)?;
            if !title.is_empty() {
                games.push(LibraryGame {
                    title_id,
                    name: title,
                    publisher,
                    developer,
                    system: sys_label.clone(),
                    genre,
                    region,
                    edition,
                    version,
                    release_date: if year > 0 { year.to_string() } else { String::new() },
                    language,
                    players: String::new(),
                    description,
                    cover_url: String::new(),
                });
            }
        }
    }
    Some(games)
}

fn builtin_tvg_and_gw_games() -> Vec<LibraryGame> {
    let mut out = Vec::with_capacity(64);
    let tvg: [(&str, &str, &str, &str, &str); 5] = [
        ("TVG-001", "Color TV-Game 6", "Спорт / Pong", "1977-06-01", "Первая в истории игровая приставка от Nintendo со встроенными вариациями классического тенниса."),
        ("TVG-002", "Color TV-Game 15", "Спорт / Pong", "1977-06-08", "Расширенная версия консоли с проводными контроллерами и 15 спортивными играми."),
        ("TVG-003", "Color TV-Game Racing 112", "Гонки", "1978-06-01", "Гоночная приставка с настоящим физическим рулем и рычагом переключения передач от Сигэру Миямото."),
        ("TVG-004", "Color TV-Game Block Kuzushi", "Аркада / Breakout", "1979-04-23", "Аркадный блок-брейкер, дизайн корпуса которого лично разработал Сигэру Миямото."),
        ("TVG-005", "Computer TV-Game", "Стратегия / Отелло", "1980-01-01", "Электронная адаптация популярной настольной игры Реверси / Отелло против искусственного интеллекта."),
    ];
    for (id, name, genre, date, desc) in tvg {
        out.push(LibraryGame {
            title_id: id.into(),
            name: name.into(),
            publisher: "Nintendo".into(),
            developer: "Nintendo R&D2".into(),
            system: "Nintendo Color TV-Game".into(),
            genre: genre.into(),
            region: "JPN".into(),
            edition: "Original Edition".into(),
            version: "1.0".into(),
            release_date: date.into(),
            language: "JA".into(),
            players: if id == "TVG-003" || id == "TVG-004" { "1".into() } else { "1-2".into() },
            description: sanitize_dashes(desc),
            cover_url: String::new(),
        });
    }

    // Complete 59 classic Game & Watch retail releases (GW-001..GW-033 from 9.0.1 + GW-034..GW-059)
    let gw: [(&str, &str, &str, &str, &str); 59] = [
        ("GW-001", "Ball (Toss-Up)", "Silver Series", "1980-04-28", "Самая первая карманная игра от Гумпэя Ёкои с жонглированием шариками."),
        ("GW-002", "Flagman", "Silver Series", "1980-06-05", "Игра на проверку зрительной памяти с показом флажков и цифр."),
        ("GW-003", "Vermin", "Silver Series", "1980-07-10", "Защита лужайки от кротов с двумя молотками."),
        ("GW-004", "Fire", "Silver Series", "1980-07-31", "Спасение прыгающих из горящего здания человечков с помощью натяжного батута."),
        ("GW-005", "Judge", "Silver Series", "1980-10-04", "Игра на реакцию и счет чисел для одного или двоих игроков."),
        ("GW-006", "Manhole", "Gold Series", "1981-01-29", "Закрывание открытых канализационных люков перед идущими пешеходами."),
        ("GW-007", "Helmet", "Gold Series", "1981-02-21", "Уворачивание от падающих инструментов строительной площадки."),
        ("GW-008", "Lion", "Gold Series", "1981-04-29", "Укротители загоняют львов обратно в клетки."),
        ("GW-009", "Parachute", "Wide Screen", "1981-06-19", "Ловля парашютистов в спасательную лодку над кишащими акулами водами."),
        ("GW-010", "Octopus", "Wide Screen", "1981-07-16", "Водолазы спускаются за сокровищами на дно океана, уворачиваясь от щупалец гигантского осьминога."),
        ("GW-011", "Popeye", "Wide Screen", "1981-08-05", "Моряк Попай ловит шпинат и ананасы, спасаясь от Брутуса."),
        ("GW-012", "Chef", "Wide Screen", "1981-09-08", "Повар подбрасывает сосиски, рыбу и стейки на сковороде."),
        ("GW-013", "Mickey Mouse", "Wide Screen", "1981-10-09", "Микки Маус ловит яйца, катящиеся из четырех желобов курятника."),
        ("GW-014", "Egg", "Wide Screen", "1981-10-09", "Классическая ловля яиц волком в корзину."),
        ("GW-015", "Fire Attack", "Wide Screen", "1982-03-26", "Оборона бревенчатого форта от индейцев с горящими факелами."),
        ("GW-016", "Snoopy Tennis", "Wide Screen", "1982-04-28", "Снупи отбивает теннисные мячи ракеткой на ветке дерева."),
        ("GW-017", "Oil Panic", "Multi Screen", "1982-05-28", "Ловля капель масла в ведро на заправочной станции."),
        ("GW-018", "Donkey Kong", "Multi Screen", "1982-06-03", "Легендарная двухэкранная раскладушка, впервые представившая миру крестовину D-Pad."),
        ("GW-019", "Donkey Kong Jr.", "Multi Screen", "1982-10-26", "Малыш Донки Конг спасает отца из клетки Марио."),
        ("GW-020", "Mickey & Donald", "Multi Screen", "1982-11-12", "Микки, Дональд и Гуфи тушат пожар в трехэтажном здании."),
        ("GW-021", "Greenhouse", "Multi Screen", "1982-12-06", "Защита оранжерейных цветов от пауков и червей инсектицидным спреем."),
        ("GW-022", "Donkey Kong II", "Multi Screen", "1983-03-07", "Продолжение аркады с цепями, ключами и электрическими искрами."),
        ("GW-023", "Mario Bros.", "Multi Screen", "1983-03-14", "Марио и Луиджи работают на упаковочной фабрике бутылок в горизонтальной двухэкранной модели."),
        ("GW-024", "Rain Shower", "Multi Screen", "1983-08-10", "Спасение сушащегося белья от внезапно начавшегося дождя."),
        ("GW-025", "Lifeboat", "Multi Screen", "1983-10-25", "Спасение людей с тонущего лайнера на две спасательные шлюпки."),
        ("GW-026", "Pinball", "Multi Screen", "1983-12-05", "Двухэкранный электронный пинбол с флипперами и бамперами."),
        ("GW-027", "Black Jack", "Multi Screen", "1985-02-15", "Карточная игра Блэкджек против электронного крупье."),
        ("GW-028", "Squish", "Multi Screen", "1986-04-17", "Зигзагообразный лабиринт с уворачиванием от сдвигающихся стен."),
        ("GW-029", "Super Mario Bros.", "New Wide Screen", "1986-06-01", "Карманная адаптация приключений Марио через Грибное королевство."),
        ("GW-030", "Climber", "New Wide Screen", "1986-08-08", "Восхождение альпиниста на вершину башни через ледяные блоки."),
        ("GW-031", "Balloon Fight", "Crystal Screen", "1986-11-01", "Полеты на воздушных шариках с кристально прозрачным ЖК-экраном."),
        ("GW-032", "Mario the Juggler", "New Wide Screen", "1991-10-14", "Финальная официальная игра серии Game & Watch с жонглирующим Марио."),
        ("GW-033", "The Legend of Zelda", "Multi Screen", "1989-08-26", "Портативное приключение Линка по подземельям с мечом и щитом против драконов."),
        ("GW-034", "Fire (Wide Screen)", "Wide Screen", "1981-12-04", "Широкоэкранное переиздание классической игры о спасении людей из пожара."),
        ("GW-035", "Turtle Bridge", "Wide Screen", "1982-02-01", "Доставка посылок через реку по спинам ныряющих черепах."),
        ("GW-036", "Bomb Sweeper", "Multi Screen", "1987-06-15", "Двухэкранная головоломка с поиском пути и обезвреживанием динамита."),
        ("GW-037", "Safebuster", "Multi Screen", "1988-01-12", "Охрана банковского хранилища от грабителя с бомбами."),
        ("GW-038", "Gold Cliff", "Multi Screen", "1988-10-19", "Прыжки по разрушающимся скалам в поисках ключей и сокровищ."),
        ("GW-039", "Mario's Cement Factory (New Wide Screen)", "New Wide Screen", "1983-06-16", "Марио управляет цементными бункерами, не давая бетону перелиться."),
        ("GW-040", "Manhole (New Wide Screen)", "New Wide Screen", "1983-08-24", "Обновленная широкоэкранная версия игры с закрыванием люков."),
        ("GW-041", "Donkey Kong Jr. (Table Top)", "Table Top", "1983-04-28", "Настольный цветной мини-автомат со спасением Донки Конга."),
        ("GW-042", "Mario's Cement Factory (Table Top)", "Table Top", "1983-04-28", "Настольный цветной вариант аркады на цементном заводе."),
        ("GW-043", "Snoopy (Table Top)", "Table Top", "1983-07-05", "Настольная версия игры со Снупи и музыкальными нотами."),
        ("GW-044", "Popeye (Table Top)", "Table Top", "1983-08-30", "Настольный цветной бокс Попая против Брутуса."),
        ("GW-045", "Snoopy (Panorama)", "Panorama Screen", "1983-08-30", "Раскладная модель с зеркальной подсветкой и Снупи."),
        ("GW-046", "Popeye (Panorama)", "Panorama Screen", "1983-08-30", "Панорамная версия поединка Попая и Брутуса."),
        ("GW-047", "Donkey Kong Jr. (Panorama)", "Panorama Screen", "1983-10-07", "Панорамное издание с ярким цветным экраном и джунглями."),
        ("GW-048", "Mario's Bombs Away", "Panorama Screen", "1983-11-10", "Марио переносит бомбы через джунгли, избегая факелов и мин."),
        ("GW-049", "Donkey Kong Circus", "Panorama Screen", "1984-09-06", "Донки Конг жонглирует ананасами и уворачивается от огня."),
        ("GW-050", "Spitball Sparky", "Super Color", "1984-02-07", "Вертикальный цветной экран с подбрасыванием шариков вверх."),
        ("GW-051", "Crab Grab", "Super Color", "1984-02-21", "Ловля и толкание крабов на вертикальном цветном дисплее."),
        ("GW-052", "Boxing (Micro Vs.)", "Micro Vs. System", "1984-07-31", "Дуэльный бокс для двоих игроков со съемными контроллерами."),
        ("GW-053", "Donkey Kong 3 (Micro Vs.)", "Micro Vs. System", "1984-08-20", "Соревнование Стэнли и Донки Конга с пчелами и опрыскивателем."),
        ("GW-054", "Donkey Kong Hockey (Micro Vs.)", "Micro Vs. System", "1984-11-13", "Настольный хоккей с Марио и Донки Конгом на двоих."),
        ("GW-055", "Super Mario Bros. (Crystal Screen)", "Crystal Screen", "1986-06-25", "Издание Super Mario Bros. с прозрачным кристальным экраном."),
        ("GW-056", "Climber (Crystal Screen)", "Crystal Screen", "1986-07-04", "Кристально-прозрачный выпуск аркады с восхождением на башню."),
        ("GW-057", "Balloon Fight (New Wide Screen)", "New Wide Screen", "1988-03-01", "Переиздание Balloon Fight в корпусе серии New Wide Screen."),
        ("GW-058", "Tropical Fish", "New Wide Screen", "1985-07-08", "Ловля тропических рыб, выпрыгивающих из аквариумов."),
        ("GW-059", "Super Mario Bros. (Special Edition)", "Special Edition", "1987-08-01", "Редкое призовое желтое издание в футляре Disk-kun для турнира F-1 Grand Prix."),
    ];
    for (id, name, series, date, desc) in gw {
        out.push(LibraryGame {
            title_id: id.into(),
            name: name.into(),
            publisher: "Nintendo".into(),
            developer: "Nintendo R&D1".into(),
            system: "Nintendo Game & Watch".into(),
            genre: "Аркада / Карманная игра".into(),
            region: "WW".into(),
            edition: series.into(),
            version: "1.0".into(),
            release_date: date.into(),
            language: String::new(),
            players: if id == "GW-005" || series == "Micro Vs. System" { "1-2".into() } else { "1".into() },
            description: sanitize_dashes(desc),
            cover_url: String::new(),
        });
    }
    out
}

fn load_all_library_games() -> Vec<LibraryGame> {
    let mut games: Vec<LibraryGame> = builtin_tvg_and_gw_games();
    if let Some(path) = find_db_file("catalogs.zst") {
        if let Ok(raw) = fs::read(path) {
            if let Some(dec) = decompress_catalog_blob(&raw) {
                if let Some(scat) = parse_scat_binary(&dec) {
                    games.extend(scat);
                } else if let Ok(val) = serde_json::from_slice::<Value>(&dec) {
                    if let Some(obj) = val.as_object() {
                        for (sys, arr_val) in obj {
                            if let Some(arr) = arr_val.as_array() {
                                for g in arr {
                                    let name = g.get("name").or_else(|| g.get("title")).and_then(|x| x.as_str()).map(sanitize_dashes).unwrap_or_default();
                                    if name.is_empty() { continue; }
                                    games.push(LibraryGame {
                                        title_id: g.get("id").or_else(|| g.get("titleId")).and_then(|x| x.as_str()).unwrap_or("").to_string(),
                                        name,
                                        publisher: g.get("publisher").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                                        developer: g.get("developer").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                                        system: sys.clone(),
                                        genre: g.get("genre").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                                        region: g.get("region").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                                        edition: g.get("edition").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                                        version: g.get("version").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                                        release_date: g.get("releaseDate").or_else(|| g.get("year")).and_then(|x| x.as_str()).unwrap_or("").to_string(),
                                        language: g.get("language").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                                        players: g.get("players").or_else(|| g.get("numberOfPlayers")).and_then(|x| {
                                            if let Some(n) = x.as_u64() {
                                                if n == 0 { None } else if n == 1 { Some("1".into()) } else { Some(format!("1-{n}")) }
                                            } else {
                                                x.as_str().map(|s| sanitize_dashes(s.trim()))
                                            }
                                        }).unwrap_or_default(),
                                        description: g.get("description").and_then(|x| x.as_str()).map(sanitize_dashes).unwrap_or_default(),
                                        cover_url: g.get("coverUrl").or_else(|| g.get("iconUrl")).and_then(|x| x.as_str()).unwrap_or("").to_string(),
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // Merge all base Switch titles from nutdb.json.zst (~14,000+ titles) matching 9.0.1 EnsureSwitchGamesLoadedAsync
    let mut existing_tids: std::collections::HashSet<String> = games.iter()
        .filter(|g| !g.title_id.is_empty())
        .map(|g| g.title_id.to_ascii_uppercase())
        .collect();
    let mut existing_sw_names: std::collections::HashSet<String> = games.iter()
        .filter(|g| g.system == "Nintendo Switch")
        .map(|g| g.name.to_ascii_lowercase())
        .collect();
    let rich_db = get_titledb_rich_arc();
    for (tid, info) in rich_db.iter() {
        if tid.len() != 16 || !tid.ends_with("000") || info.name.is_empty() { continue; }
        if !existing_tids.insert(tid.clone()) { continue; }
        let low = info.name.to_ascii_lowercase();
        if !existing_sw_names.insert(low) { continue; }
        games.push(LibraryGame {
            title_id: tid.clone(),
            name: info.name.clone(),
            publisher: info.publisher.clone(),
            developer: info.developer.clone(),
            system: "Nintendo Switch".into(),
            genre: info.category.clone(),
            region: info.regions.clone(),
            edition: String::new(),
            version: if info.latest_version_code > 0 { info.latest_version_code.to_string() } else { String::new() },
            release_date: info.release_date.clone(),
            language: info.languages.join(", "),
            players: info.players.clone(),
            description: info.description.clone(),
            cover_url: info.icon_url.clone(),
        });
    }
    games
}

fn find_db_file(name: &str) -> Option<PathBuf> {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            let p = d.join("tools").join("db").join(name);
            if p.is_file() { return Some(p); }
        }
    }
    let p = PathBuf::from("tools").join("db").join(name);
    if p.is_file() {
        return Some(p);
    }
    let p_manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tools").join("db").join(name);
    p_manifest.is_file().then_some(p_manifest)
}

pub fn load_local_titledb_names() -> HashMap<String, (String, String, String, String, u32, String)> {
    (*get_titledb_names_arc()).clone()
}

fn derive_region_from_flag(flag: u32, stem: &str, tdb_region: &str) -> String {
    let up = stem.to_ascii_uppercase();
    if up.contains("[WW]") || up.contains("(WORLD)") { return "WW".into(); }
    if up.contains("[US/EU]") { return "US/EU".into(); }
    if up.contains("[US]") || up.contains("(USA)") { return "US".into(); }
    if up.contains("[EU]") || up.contains("(EUROPE)") { return "EU".into(); }
    if up.contains("[JP]") || up.contains("(JAPAN)") { return "JP".into(); }
    if up.contains("[KR]") { return "KR".into(); }
    if !tdb_region.is_empty() { return tdb_region.to_string(); }
    if flag != 0 {
        let has_us = (flag & 0x03) != 0;
        let has_jp = (flag & 0x04) != 0;
        let has_eu = (flag & 0xF8) != 0;
        if has_us && has_eu && has_jp { return "WW".into(); }
        if has_us && has_eu { return "US/EU".into(); }
        if has_us { return "US".into(); }
        if has_eu { return "EU".into(); }
        if has_jp { return "JP".into(); }
    }
    "WW".into()
}

fn extract_mod_info(stem: &str) -> (bool, String) {
    static MOD_RE: OnceLock<regex::Regex> = OnceLock::new();
    let up = stem.to_ascii_uppercase();
    if up.contains("M. RUS") { return (true, "MOD - M. RUS".into()); }
    if up.contains("РУСИФИКАТОР") || up.contains("ЛОКАЛИЗАЦИЯ") || up.contains("[RUS]") {
        return (true, "MOD - RUS".into());
    }
    if let Some(m) = MOD_RE.get_or_init(|| regex::Regex::new(r"(?i)\+(\d+)M\b").unwrap()).captures(stem) {
        return (true, format!("MOD ({}M)", &m[1]));
    }
    if up.contains("[MOD") {
        if let Some(pos) = stem.find('[').and_then(|_| up.find("[MOD")) {
            let tail = &stem[pos + 1..];
            let end = tail.find(']').unwrap_or(tail.len());
            return (true, sanitize_dashes(tail[..end].trim()));
        }
        return (true, "MOD".into());
    }
    (false, String::new())
}

/// Fetches a cover image on-demand for Game Library or Catalog and caches it locally under `covers_dir`.
pub async fn fetch_and_cache_library_cover(
    sys: &str,
    name: &str,
    tid: &str,
    covers_dir: &Path,
) -> Option<(Vec<u8>, &'static str)> {
    let key_src = if !tid.is_empty() { format!("tid_{}", tid.to_ascii_uppercase()) } else { format!("lib_{sys}_{name}") };
    let mut h = Sha256::new();
    h.update(key_src.as_bytes());
    let dig = h.finalize();
    let stem = crate::hac::hex_encode(&dig[..8]);
    let _ = fs::create_dir_all(covers_dir);
    for (ext, mime) in [("jpg", "image/jpeg"), ("png", "image/png")] {
        let p = covers_dir.join(format!("{stem}.{ext}"));
        if p.is_file() {
            if let Ok(bytes) = fs::read(&p) {
                return Some((bytes, mime));
            }
        }
    }

    const MAX_COVER_BYTES: usize = 16 * 1024 * 1024;
    let neg_cache = COVER_NEG_CACHE.get_or_init(|| RwLock::new(HashMap::new()));
    if let Ok(ng) = neg_cache.read() {
        if let Some(ts) = ng.get(&stem) {
            if ts.elapsed() < std::time::Duration::from_secs(900) {
                return None;
            }
        }
    }
    static COVER_SEM: OnceLock<tokio::sync::Semaphore> = OnceLock::new();
    let sem = COVER_SEM.get_or_init(|| tokio::sync::Semaphore::new(6));
    let _permit = sem.acquire().await.ok()?;
    static COVER_CLIENT: OnceLock<Option<reqwest::Client>> = OnceLock::new();
    let Some(client) = COVER_CLIENT.get_or_init(|| {
        build_safe_https_client(std::time::Duration::from_secs(7)).ok()
    }).as_ref() else {
        return None;
    };
    let mut urls: Vec<String> = Vec::new();
    let tid_up = tid.trim().to_ascii_uppercase();
    if tid_up.len() == 16 && (tid_up.starts_with("0100") || tid_up.starts_with("0400")) {
        if let Some(entry) = cached_titledb_names().get(&tid_up) {
            if !entry.3.is_empty() { urls.push(entry.3.clone()); }
        }
        urls.push(format!("https://tinfoil.media/repo/db/icons/{tid_up}.jpg"));
    }
    let lr_repo = match sys {
        "NES / Famicom" => Some("Nintendo_-_Nintendo_Entertainment_System"),
        "Famicom Disk System" => Some("Nintendo_-_Family_Computer_Disk_System"),
        "Game Boy" => Some("Nintendo_-_Game_Boy"),
        "SNES / Super Famicom" => Some("Nintendo_-_Super_Nintendo_Entertainment_System"),
        "Nintendo 64" => Some("Nintendo_-_Nintendo_64"),
        "Game Boy Color" => Some("Nintendo_-_Game_Boy_Color"),
        "Game Boy Advance" => Some("Nintendo_-_Game_Boy_Advance"),
        "Virtual Boy" => Some("Nintendo_-_Virtual_Boy"),
        "Nintendo GameCube" => Some("Nintendo_-_GameCube"),
        "Nintendo DS" => Some("Nintendo_-_Nintendo_DS"),
        "Wii" => Some("Nintendo_-_Wii"),
        "Nintendo 3DS" => Some("Nintendo_-_Nintendo_3DS"),
        "Wii U" => Some("Nintendo_-_Wii_U"),
        _ => None,
    };
    if let Some(repo) = lr_repo {
        let safe_name = name.replace(['&', '*', '/', ':', '`', '<', '>', '?', '\\', '|', '"'], "_");
        for cand in [
            safe_name.clone(),
            format!("{safe_name} (USA)"),
            format!("{safe_name} (World)"),
            format!("{safe_name} (Europe)"),
            format!("{safe_name} (Japan)"),
        ] {
            let enc = url::form_urlencoded::byte_serialize(cand.as_bytes()).collect::<String>().replace('+', "%20");
            urls.push(format!("https://raw.githubusercontent.com/libretro-thumbnails/{repo}/master/Named_Boxarts/{enc}.png"));
        }
    }
    for u in urls {
        if validate_safe_https_url_async(&u).await.is_err() {
            continue;
        }
        if let Ok(resp) = client.get(&u).send().await {
            if resp.status().is_success() {
                if let Some(bytes) = read_capped_bytes(resp, MAX_COVER_BYTES).await {
                    if bytes.len() > 256 {
                        let is_png = bytes.starts_with(b"\x89PNG");
                        let (ext, mime) = if is_png { ("png", "image/png") } else { ("jpg", "image/jpeg") };
                        let _ = crate::storage::atomic_write_bytes(&covers_dir.join(format!("{stem}.{ext}")), &bytes);
                        return Some((bytes, mime));
                    }
                }
            }
        }
    }
    if (sys.contains("Switch") || tid_up.starts_with("0100") || tid_up.starts_with("0400")) && !name.is_empty() {
        if let Ok(Some(eu_url)) = fetch_eshop_cover(name).await {
            if validate_safe_https_url_async(&eu_url).await.is_ok() {
                if let Ok(resp) = client.get(&eu_url).send().await {
                    if resp.status().is_success() {
                        if let Some(bytes) = read_capped_bytes(resp, MAX_COVER_BYTES).await {
                            if bytes.len() > 256 {
                                let is_png = bytes.starts_with(b"\x89PNG");
                                let (ext, mime) = if is_png { ("png", "image/png") } else { ("jpg", "image/jpeg") };
                                let _ = crate::storage::atomic_write_bytes(&covers_dir.join(format!("{stem}.{ext}")), &bytes);
                                return Some((bytes, mime));
                            }
                        }
                    }
                }
            }
        }
    }
    if let Ok(mut nw) = neg_cache.write() {
        if nw.len() > 8192 {
            nw.retain(|_, ts| ts.elapsed() < std::time::Duration::from_secs(900));
        }
        nw.insert(stem, std::time::Instant::now());
    }
    None
}

pub fn load_nintendo_library(system_filter: Option<&str>, query: Option<&str>, limit: usize) -> Vec<LibraryGame> {
    let all = get_library_arc();
    let sf = system_filter.unwrap_or("").trim();
    let has_sf = !sf.is_empty() && !sf.eq_ignore_ascii_case("all");
    let q = query.unwrap_or("").trim().to_ascii_lowercase();
    let has_q = !q.is_empty();
    let mut games = Vec::new();
    for g in all.iter() {
        if has_sf && !g.system.eq_ignore_ascii_case(sf) {
            continue;
        }
        if has_q
            && !g.name.to_ascii_lowercase().contains(&q)
            && !g.publisher.to_ascii_lowercase().contains(&q)
            && !g.title_id.to_ascii_lowercase().contains(&q)
            && !g.genre.to_ascii_lowercase().contains(&q)
        {
            continue;
        }
        games.push(g.clone());
        if games.len() >= limit {
            break;
        }
    }
    games
}

fn normalize_release_date_sort_key(raw: &str) -> u32 {
    let s = raw.trim();
    if s.is_empty() {
        return 0;
    }
    let date_part = s.split(['T', ' ']).next().unwrap_or(s);
    if date_part.len() == 8 && date_part.bytes().all(|b| b.is_ascii_digit()) {
        if let Ok(v) = date_part.parse::<u32>() {
            return v;
        }
    }
    if date_part.contains('.') {
        let p: Vec<&str> = date_part.split('.').collect();
        if p.len() == 3 {
            if let (Ok(d), Ok(m), Ok(y)) = (p[0].parse::<u32>(), p[1].parse::<u32>(), p[2].parse::<u32>()) {
                if (1900..=2100).contains(&y) && (1..=12).contains(&m) && (1..=31).contains(&d) {
                    return y * 10000 + m * 100 + d;
                }
                if (1900..=2100).contains(&d) && (1..=12).contains(&m) && (1..=31).contains(&y) {
                    return d * 10000 + m * 100 + y;
                }
            }
        }
    }
    if date_part.contains('-') || date_part.contains('/') {
        let sep = if date_part.contains('-') { '-' } else { '/' };
        let p: Vec<&str> = date_part.split(sep).collect();
        if p.len() == 3 {
            if let (Ok(y), Ok(m), Ok(d)) = (p[0].parse::<u32>(), p[1].parse::<u32>(), p[2].parse::<u32>()) {
                if (1900..=2100).contains(&y) && (1..=12).contains(&m) && (1..=31).contains(&d) {
                    return y * 10000 + m * 100 + d;
                }
            }
        } else if p.len() == 2 {
            if let (Ok(y), Ok(m)) = (p[0].parse::<u32>(), p[1].parse::<u32>()) {
                if (1900..=2100).contains(&y) && (1..=12).contains(&m) {
                    return y * 10000 + m * 100;
                }
            }
        }
    }
    if date_part.len() == 4 && date_part.bytes().all(|b| b.is_ascii_digit()) {
        if let Ok(y) = date_part.parse::<u32>() {
            return y * 10000;
        }
    }
    // Extract first 4-digit year as fallback
    for w in s.as_bytes().windows(4) {
        if w.iter().all(|b| b.is_ascii_digit()) {
            if let Ok(y) = std::str::from_utf8(w).unwrap_or("").parse::<u32>() {
                if (1970..=2100).contains(&y) {
                    return y * 10000;
                }
            }
        }
    }
    0
}

#[allow(clippy::too_many_arguments)]
pub fn load_nintendo_library_paged_multi(
    systems: &[String],
    genres_filter: &[String],
    developers_filter: &[String],
    publishers_filter: &[String],
    languages_filter: &[String],
    region_filter: Option<&str>,
    query: Option<&str>,
    sort: &str,
    page: usize,
    page_size: usize,
) -> serde_json::Value {
    let all = get_library_arc();
    let rf = region_filter.unwrap_or("").trim();
    let has_rf = !rf.is_empty() && !rf.eq_ignore_ascii_case("all");
    let q = query.unwrap_or("").trim().to_ascii_lowercase();
    let has_q = !q.is_empty();

    let mut all_systems_set = std::collections::BTreeSet::new();
    let mut genres_set = std::collections::BTreeSet::new();
    let mut devs_set = std::collections::BTreeSet::new();
    let mut pubs_set = std::collections::BTreeSet::new();
    let mut langs_set = std::collections::BTreeSet::new();
    let mut regions_set = std::collections::BTreeSet::new();
    let mut matched: Vec<&LibraryGame> = Vec::new();
    for g in all.iter() {
        if !g.system.is_empty() { all_systems_set.insert(g.system.clone()); }
        if !systems.is_empty() && !systems.iter().any(|s| s.eq_ignore_ascii_case(&g.system)) {
            continue;
        }
        if !g.genre.is_empty() { genres_set.insert(g.genre.clone()); }
        if !g.developer.is_empty() { devs_set.insert(g.developer.clone()); }
        if !g.publisher.is_empty() { pubs_set.insert(g.publisher.clone()); }
        if !g.region.is_empty() { regions_set.insert(g.region.clone()); }
        for part in g.language.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()) {
            langs_set.insert(part.to_string());
        }
        if !genres_filter.is_empty() && !genres_filter.iter().any(|gf| g.genre.eq_ignore_ascii_case(gf)) {
            continue;
        }
        if !developers_filter.is_empty() && !developers_filter.iter().any(|df| g.developer.eq_ignore_ascii_case(df)) {
            continue;
        }
        if !publishers_filter.is_empty() && !publishers_filter.iter().any(|pf| g.publisher.eq_ignore_ascii_case(pf)) {
            continue;
        }
        if !languages_filter.is_empty() && !languages_filter.iter().any(|lf| g.language.to_ascii_lowercase().contains(&lf.to_ascii_lowercase())) {
            continue;
        }
        if has_rf && !g.region.eq_ignore_ascii_case(rf) {
            continue;
        }
        if has_q
            && !g.name.to_ascii_lowercase().contains(&q)
            && !g.publisher.to_ascii_lowercase().contains(&q)
            && !g.developer.to_ascii_lowercase().contains(&q)
            && !g.title_id.to_ascii_lowercase().contains(&q)
            && !g.genre.to_ascii_lowercase().contains(&q)
        {
            continue;
        }
        matched.push(g);
    }
    match sort {
        "date_desc" => matched.sort_by(|a, b| {
            normalize_release_date_sort_key(&b.release_date)
                .cmp(&normalize_release_date_sort_key(&a.release_date))
                .then_with(|| a.name.cmp(&b.name))
        }),
        "date_asc" => matched.sort_by(|a, b| {
            let ka = normalize_release_date_sort_key(&a.release_date);
            let kb = normalize_release_date_sort_key(&b.release_date);
            (ka == 0)
                .cmp(&(kb == 0))
                .then_with(|| ka.cmp(&kb))
                .then_with(|| a.name.cmp(&b.name))
        }),
        "system" => matched.sort_by(|a, b| a.system.cmp(&b.system).then_with(|| a.name.cmp(&b.name))),
        "title_desc" => matched.sort_by(|a, b| b.name.to_lowercase().cmp(&a.name.to_lowercase())),
        _ => matched.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase())),
    }
    let total = matched.len();
    let ps = page_size.clamp(1, 500);
    let total_pages = (total + ps - 1) / ps.max(1);
    let pg = page.clamp(1, total_pages.max(1));
    let start = (pg - 1) * ps;
    let items: Vec<LibraryGame> = matched.into_iter().skip(start).take(ps).cloned().collect();
    serde_json::json!({
        "items": items,
        "total": total,
        "page": pg,
        "pageSize": ps,
        "totalPages": total_pages.max(1),
        "allSystems": all_systems_set.into_iter().collect::<Vec<_>>(),
        "genres": genres_set.into_iter().collect::<Vec<_>>(),
        "developers": devs_set.into_iter().collect::<Vec<_>>(),
        "publishers": pubs_set.into_iter().collect::<Vec<_>>(),
        "languages": langs_set.into_iter().collect::<Vec<_>>(),
        "regions": regions_set.into_iter().collect::<Vec<_>>(),
        "systemTotal": all.len(),
    })
}

pub fn load_nintendo_library_paged(
    system_filter: Option<&str>,
    genre_filter: Option<&str>,
    region_filter: Option<&str>,
    query: Option<&str>,
    sort: &str,
    page: usize,
    page_size: usize,
) -> serde_json::Value {
    let sys = system_filter.filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("all")).map(|s| vec![s.to_string()]).unwrap_or_default();
    let gen = genre_filter.filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("all")).map(|s| vec![s.to_string()]).unwrap_or_default();
    load_nintendo_library_paged_multi(&sys, &gen, &[], &[], &[], region_filter, query, sort, page, page_size)
}

pub fn scan_local_catalog(settings: &AppSettings, keys: &SwitchKeySet, icons_dir: &Path) -> Vec<CatalogItem> {
    scan_local_catalog_incremental(settings, keys, icons_dir, &[], None::<fn(usize, usize, &str)>)
}

pub fn scan_local_catalog_incremental<F>(
    settings: &AppSettings,
    keys: &SwitchKeySet,
    icons_dir: &Path,
    prev_items: &[CatalogItem],
    on_progress: Option<F>,
) -> Vec<CatalogItem>
where
    F: Fn(usize, usize, &str) + Send + Sync,
{
    use std::sync::atomic::{AtomicUsize, Ordering};
    let exts = ["nsp", "nsz", "xci", "xcz", "nup", "3ds", "cci", "cxi", "cia", "zcci", "zcxi", "zcia", "3dsx", "z3dsx"];
    let mut found_files: Vec<(PathBuf, String, u64, u64)> = Vec::new();
    for folder in &settings.catalog_folders {
        let p = Path::new(folder);
        if !p.is_dir() { continue; }
        let recursive = settings.catalog_recursive_folders.iter().any(|r| r.eq_ignore_ascii_case(folder));
        let walker = if recursive { walkdir::WalkDir::new(p) } else { walkdir::WalkDir::new(p).max_depth(1) };
        for entry in walker.into_iter().filter_map(|e| e.ok()) {
            if !entry.file_type().is_file() { continue; }
            let fp = entry.path();
            let ext = fp.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
            if !exts.contains(&ext.as_str()) { continue; }
            let (size, mtime_secs) = entry
                .metadata()
                .map(|m| {
                    let mt = m
                        .modified()
                        .ok()
                        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                        .map(|d| d.as_secs())
                        .unwrap_or(0);
                    (m.len(), mt)
                })
                .unwrap_or((0, 0));
            found_files.push((fp.to_path_buf(), ext, size, mtime_secs));
        }
    }

    let total = found_files.len();
    if let Some(ref cb) = on_progress {
        cb(0, total, "scanning");
    }

    let prev_map: HashMap<String, &CatalogItem> = prev_items
        .iter()
        .map(|it| (it.path.to_ascii_lowercase(), it))
        .collect();

    let titledb_arc = get_titledb_names_arc();
    let titledb = titledb_arc.as_ref();
    let rich_db_arc = get_titledb_rich_arc();
    let rich_db = rich_db_arc.as_ref();
    static DLC_TAG_RE: OnceLock<regex::Regex> = OnceLock::new();
    let dlc_re = DLC_TAG_RE.get_or_init(|| regex::Regex::new(r"(?i)\+(\d+)D\b").unwrap());
    let done_cnt = AtomicUsize::new(0);

    // Bounded thread pool (<= 4 threads) to avoid thrashing NAS / SMB shares like Q:\
    let pool_threads = std::thread::available_parallelism()
        .map(|n| n.get().clamp(1, 4))
        .unwrap_or(2);
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(pool_threads)
        .build()
        .ok();

    let process_one = |(idx, (fp, ext, size, mtime_secs)): (usize, (PathBuf, String, u64, u64))| -> CatalogItem {
        let path_str = fp.to_string_lossy().to_string();
        let path_key = path_str.to_ascii_lowercase();
        let stem = fp.file_stem().unwrap_or_default().to_string_lossy().to_string();
        let mut item = if let Some(cached) = prev_map.get(&path_key) {
            if cached.size == size && cached.mtime_secs == mtime_secs && mtime_secs > 0 && !cached.title_id.is_empty() {
                let mut cloned = (*cached).clone();
                cloned.id = format!("cat_{}", idx + 1);
                cloned
            } else {
                CatalogItem { id: format!("cat_{}", idx + 1), mtime_secs, ..Default::default() }
            }
        } else {
            CatalogItem { id: format!("cat_{}", idx + 1), mtime_secs, ..Default::default() }
        };

        let is_cache_hit = !item.path.is_empty();
        if !is_cache_hit {
            let (is_mod, mod_label) = extract_mod_info(&stem);
            let stem_up = stem.to_ascii_uppercase();
            let has_rus = stem_up.contains("RUS") || stem.contains("Рус") || stem.contains("рус");
            let tag_dlc = dlc_re.captures(&stem).and_then(|c| c.get(1)).and_then(|m| m.as_str().parse::<u32>().ok()).unwrap_or(0);
            let (s_dv, s_tid, s_vc) = extract_storm_filename_meta(&stem);
            let tid_init = if !s_tid.is_empty() { s_tid } else { extract_tid_from_name(&stem) };
            let is_sw2_tid = tid_init.starts_with("0400");
            item = CatalogItem {
                id: format!("cat_{}", idx + 1),
                path: path_str,
                platform: if ["3ds", "cci", "cxi", "cia", "zcci", "zcxi", "zcia", "3dsx", "z3dsx"].contains(&ext.as_str()) {
                    "3ds"
                } else if ext == "nup" || is_sw2_tid {
                    "switch2"
                } else {
                    "switch"
                }.into(),
                format: ext.to_ascii_uppercase(),
                title_id: tid_init,
                title_en: sanitize_dashes(&stem),
                title_ru: String::new(),
                publisher: String::new(),
                version: s_vc.to_string(),
                display_version: if !s_dv.is_empty() { s_dv } else { "1.0.0".into() },
                release_date: String::new(),
                region: "WW".into(),
                dlc_count: tag_dlc,
                dlc_total: 0,
                missing_dlcs: Vec::new(),
                size,
                is_mod,
                mod_label,
                icon_url: String::new(),
                screenshots: Vec::new(),
                available_update_version: String::new(),
                available_update_dlc: 0,
                update_topic_id: String::new(),
                update_skipped: false,
                version_code: s_vc,
                latest_version: String::new(),
                latest_version_code: 0,
                is_outdated: false,
                developer: String::new(),
                category: String::new(),
                languages: Vec::new(),
                description: String::new(),
                has_mod: is_mod,
                has_rus,
                update_source: String::new(),
                mtime_secs,
                ..Default::default()
            };

            if item.platform == "3ds" {
                if let Ok(info) = inspect_3ds_file(&fp) {
                    if info.title_id != 0 { item.title_id = format_title_id(info.title_id); }
                    if !info.title_en.is_empty() { item.title_en = sanitize_dashes(&info.title_en); }
                    if !info.title_ru.is_empty() { item.title_ru = sanitize_dashes(&info.title_ru); }
                    if !info.publisher.is_empty() { item.publisher = info.publisher; }
                    if let Some(png) = info.icon_png {
                        item.icon_url = save_icon_cached(icons_dir, &png, "png");
                    }
                }
            } else if ext == "nup" {
                if let Ok(info) = inspect_nup(&fp) {
                    if let Some(pkg) = info.packages.first() {
                        if pkg.title_id != 0 { item.title_id = format_title_id(pkg.title_id); }
                        if !pkg.title.is_empty() { item.title_en = sanitize_dashes(&pkg.title); }
                        if !pkg.publisher.is_empty() { item.publisher = pkg.publisher.clone(); }
                        if !pkg.display_version.is_empty() { item.display_version = pkg.display_version.clone(); }
                        item.version = pkg.version.to_string();
                        if let Some(ref ic) = pkg.icon {
                            item.icon_url = save_icon_cached(icons_dir, ic, "jpg");
                        }
                    }
                }
            } else if keys.is_valid() {
                enrich_switch_catalog_item(&fp, keys, icons_dir, &settings.language, &mut item);
            }
            if item.title_id.to_ascii_uppercase().starts_with("0400") && item.platform == "switch" {
                item.platform = "switch2".to_string();
            }
        }

        // Enrich missing metadata from local NUTDB (nutdb.json.zst) + online TitleDB overlay
        item.version_code = item.version.parse::<u32>().unwrap_or(item.version_code);
        let mut tdb_reg = String::new();
        if !item.title_id.is_empty() {
            let tid_up = item.title_id.to_ascii_uppercase();
            let base_tid = switch_base_title_id(&tid_up).unwrap_or_else(|| tid_up.clone());
            if let Some((t_name, t_pub, t_rel, t_icon, t_dlc, t_reg)) = titledb.get(&tid_up).or_else(|| titledb.get(&base_tid)) {
                if item.publisher.is_empty() { item.publisher = t_pub.clone(); }
                if item.release_date.is_empty() { item.release_date = t_rel.clone(); }
                if item.dlc_total == 0 { item.dlc_total = *t_dlc; }
                if item.icon_url.is_empty() && !t_icon.is_empty() { item.icon_url = t_icon.clone(); }
                tdb_reg = t_reg.clone();
                if item.title_en == stem && !t_name.is_empty() {
                    item.title_en = sanitize_dashes(t_name);
                }
            }
            if let Some(ri) = rich_db.get(&tid_up).or_else(|| rich_db.get(&base_tid)) {
                if item.developer.is_empty() { item.developer = ri.developer.clone(); }
                if item.category.is_empty() { item.category = ri.category.clone(); }
                if item.languages.is_empty() { item.languages = ri.languages.clone(); }
                if ri.languages.iter().any(|l| l == "RU") { item.has_rus = true; }
                if item.description.is_empty() { item.description = ri.description.clone(); }
                if item.intro.is_empty() && !ri.intro.is_empty() { item.intro = ri.intro.clone(); }
                if item.rating_age.is_empty() && !ri.rating_age.is_empty() { item.rating_age = ri.rating_age.clone(); }
                if item.screenshots.is_empty() { item.screenshots = ri.screenshots.clone(); }
                if ri.latest_version_code > item.latest_version_code {
                    item.latest_version_code = ri.latest_version_code;
                }
            }
            if let Some(sv) = settings.skipped_ru_tracker_updates.get(&base_tid).or_else(|| settings.skipped_ru_tracker_updates.get(&tid_up)) {
                item.update_skipped = !sv.is_empty();
            } else {
                item.update_skipped = false;
            }
            // Display versions are batched after the rayon loop to avoid per-item RwLock/disk writes.
        }
        if !item.title_ru.is_empty() { item.has_rus = true; }
        if !is_cache_hit {
            item.region = derive_region_from_flag(0, &stem, &tdb_reg);
        }

        // Apply per-TitleID / per-path version override before update checks
        apply_version_override(&mut item, &settings.version_overrides);

        // Apply custom user EN/RU rename overrides
        if let Some(ov) = settings.custom_title_overrides.get(&item.path).or_else(|| settings.custom_title_overrides.get(&item.title_id)) {
            if !ov.title_en.is_empty() { item.title_en = sanitize_dashes(&ov.title_en); }
            if !ov.title_ru.is_empty() { item.title_ru = sanitize_dashes(&ov.title_ru); }
        }
        let d = done_cnt.fetch_add(1, Ordering::Relaxed) + 1;
        if let Some(ref cb) = on_progress {
            if d == total || d % 4 == 0 {
                cb(d, total, "scanning");
            }
        }
        item
    };

    let mut items: Vec<CatalogItem> = match pool {
        Some(p) => p.install(|| found_files.into_par_iter().enumerate().map(process_one).collect()),
        None => found_files.into_iter().enumerate().map(process_one).collect(),
    };

    let dv_batch: Vec<(String, u32, String)> = items
        .iter()
        .filter(|it| !it.title_id.is_empty() && it.version_code > 0 && !it.display_version.is_empty() && it.display_version != "1.0.0")
        .map(|it| (it.title_id.clone(), it.version_code, it.display_version.clone()))
        .collect();
    if !dv_batch.is_empty() {
        record_known_display_versions_batch(None, &dv_batch);
    }

    // Aggregate sibling standalone DLC files sharing the same Base TitleID (tid & 0x1FFF >= 0x1000)
    aggregate_sibling_dlc_ids(&mut items);

    if settings.enable_dlc_completeness_check {
        compute_dlc_completeness(&mut items);
    }
    let _ = check_catalog_against_titledb_with_overrides(&mut items, &settings.version_overrides);
    items.sort_by(|a, b| a.title_en.to_lowercase().cmp(&b.title_en.to_lowercase()));
    items
}

fn aggregate_sibling_dlc_ids(items: &mut [CatalogItem]) {
    let mut sibling_dlc_ids: HashMap<String, BTreeSet<String>> = HashMap::new();
    for it in items.iter() {
        let tid_up = it.title_id.trim().to_ascii_uppercase();
        if let Some(base) = switch_base_title_id(&tid_up) {
            if is_switch_dlc_title_id(&tid_up) {
                sibling_dlc_ids.entry(base.clone()).or_default().insert(tid_up);
            }
            for dlc_id in &it.installed_dlc_ids {
                let du = dlc_id.trim().to_ascii_uppercase();
                if is_switch_dlc_title_id(&du) {
                    sibling_dlc_ids.entry(base.clone()).or_default().insert(du);
                }
            }
        }
    }
    if sibling_dlc_ids.is_empty() {
        return;
    }
    for it in items.iter_mut() {
        let tid_up = it.title_id.trim().to_ascii_uppercase();
        if is_switch_dlc_title_id(&tid_up) {
            continue;
        }
        if let Some(base) = switch_base_title_id(&tid_up) {
            if let Some(found) = sibling_dlc_ids.get(&base) {
                let mut merged: BTreeSet<String> = it
                    .installed_dlc_ids
                    .iter()
                    .map(|s| s.trim().to_ascii_uppercase())
                    .filter(|s| !s.is_empty())
                    .collect();
                for f in found {
                    merged.insert(f.clone());
                }
                it.installed_dlc_ids = merged.into_iter().collect();
                let cnt = it.installed_dlc_ids.len() as u32;
                if cnt > it.dlc_count {
                    it.dlc_count = cnt;
                }
            }
        }
    }
}

/// Checks Switch catalog items against exact DLC TitleIDs in `nutdb.json.zst` / online TitleDB
/// (using Horizon bitwise base grouping `tid & 0xFFFF_FFFF_FFFF_E000`).
pub fn compute_dlc_completeness(items: &mut [CatalogItem]) {
    aggregate_sibling_dlc_ids(items);
    let rich_db = get_titledb_rich_arc();
    let lib_arc = get_library_arc();
    let cache_key = (Arc::as_ptr(&rich_db) as usize, Arc::as_ptr(&lib_arc) as usize);
    static DLC_MAP_CACHE: OnceLock<RwLock<Option<((usize, usize), Arc<HashMap<String, HashMap<String, String>>>)>>> = OnceLock::new();
    let dcache = DLC_MAP_CACHE.get_or_init(|| RwLock::new(None));
    let dlc_map_arc: Arc<HashMap<String, HashMap<String, String>>> =
        if let Some(hit) = dcache.read().ok().and_then(|g| g.as_ref().filter(|(k, _)| *k == cache_key).map(|(_, v)| v.clone())) {
            hit
        } else {
            let mut m: HashMap<String, HashMap<String, String>> = HashMap::new();
            for (tid, info) in rich_db.iter() {
                let tid_up = tid.trim().to_ascii_uppercase();
                if is_switch_dlc_title_id(&tid_up) {
                    if let Some(base) = switch_base_title_id(&tid_up) {
                        let clean = if info.name.is_empty() { tid_up.clone() } else { normalize_titledb_text(&info.name) };
                        m.entry(base).or_default().insert(tid_up, clean);
                    }
                }
            }
            for g in lib_arc.iter() {
                let tid_up = g.title_id.trim().to_ascii_uppercase();
                if is_switch_dlc_title_id(&tid_up) {
                    if let Some(base) = switch_base_title_id(&tid_up) {
                        let clean = if g.name.is_empty() { tid_up.clone() } else { normalize_titledb_text(&g.name) };
                        m.entry(base).or_default().entry(tid_up).or_insert(clean);
                    }
                }
            }
            let built = Arc::new(m);
            if let Ok(mut w) = dcache.write() {
                *w = Some((cache_key, built.clone()));
            }
            built
        };
    let dlc_map_by_base = dlc_map_arc.as_ref();
    for it in items.iter_mut() {
        if it.platform != "switch" && it.platform != "switch2" {
            continue;
        }
        let tid_up = it.title_id.trim().to_ascii_uppercase();
        if is_switch_dlc_title_id(&tid_up) {
            continue;
        }
        let Some(base) = switch_base_title_id(&tid_up) else { continue; };
        let Some(known_map) = dlc_map_by_base.get(&base) else { continue; };
        let mut known: Vec<(&String, &String)> = known_map.iter().collect();
        known.sort_by(|a, b| a.0.cmp(b.0));
        let tot = known.len() as u32;
        it.dlc_total = it.dlc_total.max(tot);
        let installed_set: HashSet<String> = it
            .installed_dlc_ids
            .iter()
            .map(|s| s.trim().to_ascii_uppercase())
            .filter(|s| !s.is_empty())
            .collect();
        if !installed_set.is_empty() {
            it.installed_dlc_ids = {
                let mut v: Vec<String> = installed_set.iter().cloned().collect();
                v.sort();
                v
            };
            it.dlc_count = it.dlc_count.max(it.installed_dlc_ids.len() as u32);
            let missing: Vec<(&String, &String)> = known
                .into_iter()
                .filter(|(id, _)| !installed_set.contains(*id))
                .collect();
            it.missing_dlc_ids = missing.iter().map(|(id, _)| (*id).clone()).collect();
            it.missing_dlcs = missing.iter().take(50).map(|(id, name)| format!("{name} ({id})")).collect();
        } else if tot > it.dlc_count {
            let missing: Vec<(&String, &String)> = known
                .into_iter()
                .skip(it.dlc_count as usize)
                .collect();
            it.missing_dlc_ids = missing.iter().map(|(id, _)| (*id).clone()).collect();
            it.missing_dlcs = missing.iter().take(50).map(|(id, name)| format!("{name} ({id})")).collect();
        } else {
            it.missing_dlc_ids.clear();
            it.missing_dlcs.clear();
        }
    }
}

fn extract_nacp_extra_metadata(raw: &[u8]) -> (String, bool, u64) {
    if raw.len() < 0x3090 {
        return (String::new(), false, 0);
    }
    let rating_age = crate::hac::nacp::parse_rating_age(&raw[0x3040..0x3060]);
    // Switch NACP spec (LibHac/Switchbrew): VideoCapture is offset 0x3035 (0=Disable, 1=Manual, 2=Enable/Automatic).
    let video_capture = raw[0x3035] == 2;
    let save_sz = crate::hac::read_u64_le(raw, 0x3080);
    let save_data_size = if save_sz > 0 { save_sz } else { crate::hac::read_u64_le(raw, 0x3088) };
    (rating_age, video_capture, save_data_size)
}

fn extract_dlc_ids_from_tickets(entries: &[(String, Arc<dyn VirtualStorage>)]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for (name, st) in entries {
        if !name.to_ascii_lowercase().ends_with(".tik") {
            continue;
        }
        let len = st.size().min(0x1000) as usize;
        if let Ok(raw) = st.read_vec(0, len) {
            if let Ok(tik) = crate::hac::ticket::TicketInfo::parse(&raw) {
                let tid_num = u64::from_be_bytes(tik.rights_id[..8].try_into().unwrap_or([0; 8]));
                let tid_hex = format_title_id(tid_num);
                if is_switch_dlc_title_id(&tid_hex) {
                    out.insert(tid_hex);
                }
            }
        }
    }
    out
}

fn enrich_switch_catalog_item(fp: &Path, keys: &SwitchKeySet, icons_dir: &Path, prefer_lang: &str, item: &mut CatalogItem) {
    let Ok(fs_st) = FileStorage::open(fp) else { return; };
    let st: Arc<dyn VirtualStorage> = Arc::new(fs_st);
    let ext = fp.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let entries: Vec<(String, Arc<dyn VirtualStorage>)> = if ext == "xci" || ext == "xcz" {
        let Ok(xci) = OpenedXci::open(st) else { return; };
        let Some(sec) = xci.secure_hfs0.as_ref() else { return; };
        sec.entries.iter().map(|e| (e.name.clone(), sec.open_entry(xci.storage.clone(), e))).collect()
    } else {
        let Ok(pfs0) = Pfs0Header::parse(st.as_ref()) else { return; };
        pfs0.entries.iter().map(|e| (e.name.clone(), pfs0.open_entry(st.clone(), e))).collect()
    };
    let mut installed_dlc_ids = extract_dlc_ids_from_tickets(&entries);
    let harvested_keys = crate::hac::ticket::harvest_tickets_into_keys(&entries, keys);
    let keys = &harvested_keys;
    let mut dlc_cnt = 0u32;
    let mut primary_base_tid = u64::from_str_radix(&item.title_id, 16).unwrap_or(0) & 0xFFFF_FFFF_FFFF_E000;
    let mut best_ctrl_rank = -1i32;
    let mut best_flag = 0u32;
    let mut ctrl_candidates: Vec<(u64, crate::hac::nacp::NacpInfo, Option<Vec<u8>>, (String, bool, u64))> = Vec::new();
    let local_screenshots: Vec<String> = Vec::new();
    for (name, est) in entries {
        let low = name.to_ascii_lowercase();
        let nca_st: Option<Arc<dyn VirtualStorage>> = if low.ends_with(".nca") {
            Some(est)
        } else if low.ends_with(".ncz") && est.size() <= 64 * 1024 * 1024 {
            match crate::hac::ncz::inspect_ncz_nca_header(est.as_ref(), keys) {
                Some(ref ph)
                    if matches!(ph.content_type, NcaContentType::Control | NcaContentType::Meta)
                        && ph.content_size <= 64 * 1024 * 1024 =>
                {
                    let mut dec = Vec::new();
                    crate::hac::ncz::decompress_ncz_to_writer_capped(est.as_ref(), &mut dec, 64 * 1024 * 1024, None)
                        .ok()
                        .map(|_| Arc::new(crate::hac::storage::MemoryStorage::new(dec)) as Arc<dyn VirtualStorage>)
                }
                _ => None,
            }
        } else {
            None
        };
        let Some(ns) = nca_st else { continue; };
        let Ok(nca) = OpenedNca::open(ns, keys) else { continue; };
        match nca.header.content_type {
            NcaContentType::Control => {
                if let Ok((nacp, icon, raw_nacp)) = nca.read_control_data_lang_with_extra(prefer_lang) {
                    let extra = extract_nacp_extra_metadata(&raw_nacp);
                    ctrl_candidates.push((nca.header.title_id, nacp, icon, extra));
                }
            }
            NcaContentType::Manual => {
                // Skip giant Manual HTML RomFS extraction during bulk catalog scan (TitleDB supplies official screenshots fast).
            }
            NcaContentType::PublicData => {
                dlc_cnt += 1;
                let nca_tid = format_title_id(nca.header.title_id);
                if is_switch_dlc_title_id(&nca_tid) {
                    installed_dlc_ids.insert(nca_tid);
                } else if nca.header.has_rights_id() {
                    let rid_tid = format_title_id(u64::from_be_bytes(nca.header.rights_id[..8].try_into().unwrap_or([0; 8])));
                    if is_switch_dlc_title_id(&rid_tid) {
                        installed_dlc_ids.insert(rid_tid);
                    }
                }
            }
            NcaContentType::Meta => {
                if let Ok(cnmt) = nca.read_cnmt() {
                    if cnmt.meta_type == 0x80 {
                        primary_base_tid = cnmt.title_id & 0xFFFF_FFFF_FFFF_E000;
                        item.version = cnmt.version.to_string();
                    } else if cnmt.meta_type == 0x81 {
                        if primary_base_tid == 0 {
                            primary_base_tid = cnmt.title_id & 0xFFFF_FFFF_FFFF_E000;
                        }
                        item.version = cnmt.version.to_string();
                    } else if cnmt.meta_type == 0x82 {
                        let aoc_tid = format_title_id(cnmt.title_id);
                        if is_switch_dlc_title_id(&aoc_tid) {
                            installed_dlc_ids.insert(aoc_tid);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    // Filter ticket-derived DLC IDs to match primary base TitleID when known
    if primary_base_tid != 0 {
        let base_hex = format!("{:016X}", primary_base_tid);
        installed_dlc_ids.retain(|id| switch_base_title_id(id).as_deref() == Some(base_hex.as_str()));
    }
    // Rank Control NCAs against container primary Base TitleID (Update 0x800 > Base 0x000 > companion)
    for (ctid, nacp, icon, (rating_age, video_capture, save_data_size)) in ctrl_candidates {
        let rank = if primary_base_tid != 0 && (ctid & 0xFFFF_FFFF_FFFF_E000) == primary_base_tid {
            if (ctid & 0xFFF) == 0x800 { 12 } else { 10 }
        } else {
            1
        };
        if rank > best_ctrl_rank {
            best_ctrl_rank = rank;
            item.title_id = format_title_id(ctid);
            if crate::hac::nacp::is_sane_nacp_text(nacp.primary_title()) { item.title_en = sanitize_dashes(nacp.primary_title()); }
            if crate::hac::nacp::is_sane_nacp_text(nacp.russian_title()) { item.title_ru = sanitize_dashes(nacp.russian_title()); }
            if crate::hac::nacp::is_sane_nacp_text(nacp.primary_publisher()) { item.publisher = nacp.primary_publisher().to_string(); }
            if !nacp.display_version.is_empty() { item.display_version = nacp.display_version; }
            if !rating_age.is_empty() { item.rating_age = rating_age; }
            item.video_capture = video_capture;
            if save_data_size > 0 { item.save_data_size = save_data_size; }
            best_flag = nacp.supported_language_flag;
            if let Some(ic) = icon { item.icon_url = save_icon_cached(icons_dir, &ic, "jpg"); }
        }
    }
    if best_flag != 0 {
        let stem = fp.file_stem().unwrap_or_default().to_string_lossy();
        item.region = derive_region_from_flag(best_flag, &stem, "");
    }
    if !local_screenshots.is_empty() {
        for s_url in local_screenshots {
            if !item.screenshots.contains(&s_url) {
                item.screenshots.push(s_url);
            }
        }
    }
    item.installed_dlc_ids = installed_dlc_ids.into_iter().collect();
    item.dlc_count = dlc_cnt.max(item.installed_dlc_ids.len() as u32);
    if item.title_id.to_ascii_uppercase().starts_with("0400") && item.platform == "switch" {
        item.platform = "switch2".to_string();
    }
}

pub async fn sync_titledb_online(cache_dir: &Path) -> Result<usize> {
    sync_titledb_online_with_progress(cache_dir, None::<fn(u32, &str)>).await
}

pub async fn sync_titledb_online_with_progress<F>(
    cache_dir: &Path,
    on_progress: Option<F>,
) -> Result<usize>
where
    F: Fn(u32, &str) + Send + Sync,
{
    let client = build_safe_https_client(std::time::Duration::from_secs(90))?;
    let _ = fs::create_dir_all(cache_dir);

    async fn fetch_first_ok(
        client: &reqwest::Client,
        urls: &[&str],
        min_len: usize,
        max_len: usize,
    ) -> Result<Vec<u8>> {
        let mut last_err = String::new();
        for u in urls {
            if let Err(e) = validate_safe_https_url(u) {
                last_err = format!("{} blocked: {}", u, e);
                continue;
            }
            match client.get(*u).send().await {
                Ok(resp) if resp.status().is_success() => {
                    if let Some(bytes) = read_capped_bytes(resp, max_len).await {
                        if bytes.len() >= min_len {
                            return Ok(bytes);
                        }
                        last_err = format!("{} returned too few bytes ({})", u, bytes.len());
                    } else {
                        last_err = format!("{} exceeded size cap or failed reading body", u);
                    }
                }
                Ok(resp) => last_err = format!("{} HTTP {}", u, resp.status()),
                Err(e) => last_err = format!("{} error: {}", u, e),
            }
        }
        Err(anyhow::anyhow!("All TitleDB mirrors failed: {last_err}"))
    }

    if let Some(ref cb) = on_progress {
        cb(10, "versions.json");
    }
    let ver_urls = [
        "https://raw.githubusercontent.com/blawar/titledb/master/versions.json",
        "https://cdn.jsdelivr.net/gh/blawar/titledb@master/versions.json",
    ];
    if let Ok(vb) = fetch_first_ok(&client, &ver_urls, 10_000, 32 * 1024 * 1024).await {
        let _ = crate::storage::atomic_write_bytes(&cache_dir.join("versions.json"), &vb);
    }

    if let Some(ref cb) = on_progress {
        cb(40, "US.en.json");
    }
    let main_urls = [
        "https://raw.githubusercontent.com/blawar/titledb/master/US.en.json",
        "https://cdn.jsdelivr.net/gh/blawar/titledb@master/US.en.json",
    ];
    let bytes = fetch_first_ok(&client, &main_urls, 100_000, 96 * 1024 * 1024).await?;
    let val: Value = serde_json::from_slice(&bytes)?;
    let count = val.as_object().map(|o| o.len()).unwrap_or(0);
    if count <= 1000 {
        return Err(anyhow::anyhow!("TitleDB response unexpectedly small ({count} entries)"));
    }
    crate::storage::atomic_write_bytes(&cache_dir.join("titledb.json"), &bytes)?;

    if let Some(ref cb) = on_progress {
        cb(75, "ru.json");
    }
    let ru_urls = [
        "https://raw.githubusercontent.com/blawar/titledb/master/ru.json",
        "https://cdn.jsdelivr.net/gh/blawar/titledb@master/ru.json",
    ];
    if let Ok(rb) = fetch_first_ok(&client, &ru_urls, 50_000, 96 * 1024 * 1024).await {
        if serde_json::from_slice::<Value>(&rb).is_ok() {
            let _ = crate::storage::atomic_write_bytes(&cache_dir.join("titledb_ru.json"), &rb);
        }
    }

    let _ = ONLINE_TITLEDB_CACHE_DIR.set(cache_dir.to_path_buf());
    invalidate_library_cache();
    if let Some(ref cb) = on_progress {
        cb(100, "done");
    }
    Ok(count)
}

fn extract_tid_from_name(stem: &str) -> String {
    static TID_RE: OnceLock<regex::Regex> = OnceLock::new();
    let re = TID_RE.get_or_init(|| regex::Regex::new(r"\[([0-9A-Fa-f]{16})\]").expect("valid tid regex"));
    re.captures(stem).and_then(|c| c.get(1)).map(|m| m.as_str().to_ascii_uppercase()).unwrap_or_default()
}

pub fn lookup_error_codes(query: &str) -> Vec<serde_json::Value> {
    let q = query.trim().to_ascii_lowercase();
    let db = [
        // Nintendo Switch / Horizon OS / Atmosphere
        ("2002-0001", "FS", "fs"),
        ("2002-2060", "FS", "fs"),
        ("2002-3502", "FS", "fs"),
        ("2002-3580", "FS", "fs"),
        ("2002-4058", "FS", "fs"),
        ("2002-4153", "FS", "fs"),
        ("2002-4518", "FS", "keys"),
        ("2005-0003", "NS", "keys"),
        ("2011-0301", "ATMOSPHERE", "keys"),
        ("2016-0641", "FS", "fs"),
        ("2107-0445", "HID", "crash"),
        ("2123-0011", "SSL", "net"),
        ("2123-1502", "SSL", "net"),
        ("2124-4508", "ACCOUNT", "net"),
        ("2144-0001", "QLAUNCH", "crash"),
        ("2155-8007", "NET", "net"),
        ("2162-0002", "AM", "crash"),
        ("2168-0002", "CRASH", "crash"),
        ("2181-4008", "EC", "net"),
        ("2356-0001", "TINFOIL", "keys"),
        // Nintendo 3DS / CTR / Luma3DS / FBI
        ("001-0502", "3DS NET", "3ds"),
        ("002-0102", "3DS BAN", "3ds"),
        ("002-0120", "3DS UPDATE", "3ds"),
        ("003-1099", "3DS WIFI", "3ds"),
        ("005-4270", "3DS ESHOP", "3ds"),
        ("007-2100", "3DS ESHOP", "3ds"),
        ("009-1000", "3DS SYS", "3ds"),
        ("011-3021", "3DS REGION", "3ds"),
        ("022-2634", "3DS NNID", "3ds"),
        ("022-2812", "3DS NNID", "3ds"),
        ("090-0211", "3DS SEED", "3ds"),
        ("0xD8E0806A", "3DS FBI", "3ds"),
        ("0xD900458B", "3DS CTR", "3ds"),
        ("ARM11-ErrDisp", "3DS LUMA", "3ds"),
    ];
    db.iter()
        .filter(|(c, cat, grp)| q.is_empty() || c.to_ascii_lowercase().contains(&q) || cat.to_ascii_lowercase().contains(&q) || grp.contains(&q))
        .map(|(c, cat, grp)| {
            let key_slug = c.to_ascii_lowercase().replace('-', "_");
            serde_json::json!({
                "code": c,
                "category": cat,
                "group": grp,
                "causeKey": format!("ec_{key_slug}_cause"),
                "fixKey": format!("ec_{key_slug}_fix"),
            })
        })
        .collect()
}

#[derive(Debug, Clone, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EshopGameInfo {
    pub title: String,
    pub description: String,
    pub publisher: String,
    pub developer: String,
    pub genres: Vec<String>,
    pub release_date: String,
    pub cover_url: String,
    pub screenshots: Vec<String>,
}

fn clean_eshop_query(raw: &str) -> String {
    let mut out = String::new();
    let mut depth_sq = 0usize;
    let mut depth_pa = 0usize;
    for ch in raw.chars() {
        match ch {
            '[' => depth_sq += 1,
            ']' => depth_sq = depth_sq.saturating_sub(1),
            '(' => depth_pa += 1,
            ')' => depth_pa = depth_pa.saturating_sub(1),
            '®' | '™' | '©' => {}
            _ if depth_sq == 0 && depth_pa == 0 => out.push(ch),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn score_eshop_match(query: &str, candidate: &str) -> f64 {
    let q = query.to_ascii_lowercase();
    let c = candidate.to_ascii_lowercase();
    if q.is_empty() || c.is_empty() { return 0.0; }
    if q == c { return 1.0; }
    if c.contains(&q) || q.contains(&c) {
        return 0.78;
    }
    let qt: std::collections::HashSet<&str> = q.split(|ch: char| !ch.is_alphanumeric()).filter(|s| s.len() >= 2).collect();
    let ct: std::collections::HashSet<&str> = c.split(|ch: char| !ch.is_alphanumeric()).filter(|s| s.len() >= 2).collect();
    if qt.is_empty() || ct.is_empty() { return 0.0; }
    let common = qt.intersection(&ct).count() as f64;
    common / qt.len().max(ct.len()) as f64
}

pub async fn search_eshop_game_info(title: &str) -> Result<Option<EshopGameInfo>> {
    let cleaned = clean_eshop_query(title);
    if cleaned.is_empty() {
        return Ok(None);
    }
    let client = build_safe_https_client(std::time::Duration::from_secs(10))?;
    let url = format!(
        "https://search.nintendo-europe.com/en/select?q={}&fq=type:GAME&rows=5&wt=json",
        url::form_urlencoded::byte_serialize(cleaned.as_bytes()).collect::<String>()
    );
    validate_safe_https_url(&url)?;
    let resp = client.get(url).send().await?;
    let raw = read_capped_bytes(resp, 4 * 1024 * 1024)
        .await
        .ok_or_else(|| anyhow::anyhow!("eShop response exceeded size cap"))?;
    let val: Value = serde_json::from_slice(&raw)?;
    let Some(docs) = val.pointer("/response/docs").and_then(|v| v.as_array()) else {
        return Ok(None);
    };
    let mut best_score = 0.0f64;
    let mut best_doc: Option<&Value> = None;
    for d in docs {
        let t = d.get("title").and_then(|v| v.as_str()).unwrap_or("");
        let sc = score_eshop_match(&cleaned, t);
        if sc > best_score {
            best_score = sc;
            best_doc = Some(d);
        }
    }
    let Some(doc) = best_doc.filter(|_| best_score >= 0.45) else {
        return Ok(None);
    };
    let fix_url = |s: &str| -> String {
        if s.starts_with("//") { format!("https:{s}") } else { s.to_string() }
    };
    let cover_url = doc
        .get("image_url_sq_s")
        .or_else(|| doc.get("image_url"))
        .and_then(|v| v.as_str())
        .map(fix_url)
        .unwrap_or_default();
    let mut screenshots = Vec::new();
    if let Some(arr) = doc.get("screenshot_img_url_list").and_then(|v| v.as_array()) {
        for x in arr {
            if let Some(s) = x.as_str() {
                if !s.is_empty() { screenshots.push(fix_url(s)); }
            }
        }
    }
    for key in ["image_url_h16x9_s", "image_url_h2x1_s", "wishlist_email_banner640w_image_url_s"] {
        if let Some(s) = doc.get(key).and_then(|v| v.as_str()) {
            let u = fix_url(s);
            if !u.is_empty() && !screenshots.contains(&u) {
                screenshots.push(u);
            }
        }
    }
    let genres = doc
        .get("pretty_game_categories_txt")
        .or_else(|| doc.get("game_categories_txt"))
        .and_then(|v| v.as_array())
        .map(|arr| arr.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
        .unwrap_or_default();
    let release_date = doc
        .pointer("/dates_released_dts/0")
        .and_then(|v| v.as_str())
        .map(|iso| {
            let d = iso.split('T').next().unwrap_or("");
            let p: Vec<&str> = d.split('-').collect();
            if p.len() == 3 { format!("{}.{}.{}", p[2], p[1], p[0]) } else { d.to_string() }
        })
        .unwrap_or_default();
    Ok(Some(EshopGameInfo {
        title: sanitize_dashes(doc.get("title").and_then(|v| v.as_str()).unwrap_or("")),
        description: sanitize_dashes(
            doc.get("excerpt")
                .or_else(|| doc.get("product_catalog_description_s"))
                .and_then(|v| v.as_str())
                .unwrap_or(""),
        ),
        publisher: doc.get("publisher").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        developer: doc.get("developer").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        genres,
        release_date,
        cover_url,
        screenshots,
    }))
}

pub async fn fetch_eshop_cover(title: &str) -> Result<Option<String>> {
    Ok(search_eshop_game_info(title).await?.map(|g| g.cover_url).filter(|s| !s.is_empty()))
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CachedGameMedia {
    pub screenshots: Vec<String>,
    pub intro_ru: String,
    pub description_ru: String,
    pub source: String,
    #[serde(default)]
    pub fetched_at_secs: u64,
}

static MEDIA_CACHE: OnceLock<Mutex<HashMap<String, CachedGameMedia>>> = OnceLock::new();
static MEDIA_HTTP_CLIENT: OnceLock<reqwest::Client> = OnceLock::new();

fn media_http_client() -> Result<&'static reqwest::Client> {
    if let Some(c) = MEDIA_HTTP_CLIENT.get() {
        return Ok(c);
    }
    let c = build_safe_https_client(std::time::Duration::from_secs(10))?;
    let _ = MEDIA_HTTP_CLIENT.set(c);
    Ok(MEDIA_HTTP_CLIENT.get().expect("media client initialized"))
}

fn load_media_cache_map(cache_dir: &Path) -> std::sync::MutexGuard<'static, HashMap<String, CachedGameMedia>> {
    let lock = MEDIA_CACHE.get_or_init(|| {
        let path = cache_dir.join("catalog_media_cache.json");
        let map = fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<HashMap<String, CachedGameMedia>>(&s).ok())
            .unwrap_or_default();
        Mutex::new(map)
    });
    lock.lock().unwrap_or_else(|e| e.into_inner())
}

fn save_media_cache_map(cache_dir: &Path, map: &HashMap<String, CachedGameMedia>) {
    let _ = fs::create_dir_all(cache_dir);
    let path = cache_dir.join("catalog_media_cache.json");
    if let Ok(json_str) = serde_json::to_string(map) {
        let tmp = cache_dir.join(format!(".media_cache_{}.tmp", rand::random::<u32>()));
        if fs::write(&tmp, json_str).is_ok() {
            let _ = crate::storage::replace_file_atomically(&tmp, &path);
        }
    }
}

fn has_cyrillic(s: &str) -> bool {
    s.chars().any(|c| ('\u{0400}'..='\u{04FF}').contains(&c))
}

fn cyrillic_count(s: &str) -> usize {
    s.chars().filter(|c| ('\u{0400}'..='\u{04FF}').contains(c)).count()
}

fn strip_edition_suffixes(raw: &str) -> String {
    let mut s = clean_eshop_query(raw);
    for suf in [
        "Gold Edition",
        "Definitive Edition",
        "Deluxe Edition",
        "Complete Edition",
        "Game of the Year Edition",
        "GOTY Edition",
        "Switch 2 Edition",
        "Enhanced Edition",
        "Ultimate Edition",
        "Collectors Edition",
        "Collector's Edition",
        "Remastered",
    ] {
        let low = s.to_ascii_lowercase();
        let sl = suf.to_ascii_lowercase();
        if low.ends_with(&sl) && s.len() > suf.len() + 2 {
            s = s[..s.len() - suf.len()].trim_end_matches(|c: char| c == ' ' || c == '-' || c == ':' || c == ',').to_string();
        }
    }
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn strip_html_tags_and_entities(raw: &str) -> String {
    let mut no_tags = String::with_capacity(raw.len());
    let mut in_tag = false;
    let mut tag_buf = String::new();
    for ch in raw.chars() {
        match ch {
            '<' => {
                in_tag = true;
                tag_buf.clear();
            }
            '>' if in_tag => {
                in_tag = false;
                let tl = tag_buf.trim().to_ascii_lowercase();
                if tl.starts_with("br") || tl.starts_with("/p") || tl.starts_with("li") || tl.starts_with("/h") {
                    no_tags.push('\n');
                }
            }
            _ if in_tag => tag_buf.push(ch),
            _ => no_tags.push(ch),
        }
    }
    no_tags
        .replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&nbsp;", " ")
        .replace("&trade;", "")
        .replace("&reg;", "")
        .replace("&copy;", "")
        .replace("&mdash;", " - ")
        .replace("&ndash;", " - ")
        .replace("&hellip;", "...")
        .replace('\u{00A0}', " ")
}

pub fn polish_russian_game_description(raw: &str) -> String {
    let decoded = strip_html_tags_and_entities(raw);
    let mut cleaned = sanitize_dashes(&decoded)
        .replace('\u{2122}', "")
        .replace('\u{00AE}', "")
        .replace('\u{00A9}', "")
        .replace('\u{2022}', "- ")
        .replace('\u{2026}', "...");
    // Normalize common raw gaming machine-translation artifacts
    for (bad, good) in [
        ("фаталиты", "фаталити"),
        ("игровых режимов и фаталити", "режимов игры и фаталити"),
        ("включить и играть", "запускать и играть"),
        ("Nintendo Switch система", "консоль Nintendo Switch"),
        ("система Nintendo Switch", "консоль Nintendo Switch"),
    ] {
        if cleaned.contains(bad) {
            cleaned = cleaned.replace(bad, good);
        }
    }
    let mut lines = Vec::new();
    for ln in cleaned.lines() {
        let t = ln.split_whitespace().collect::<Vec<_>>().join(" ");
        if !t.is_empty() {
            lines.push(t);
        } else if lines.last().map(|s: &String| !s.is_empty()).unwrap_or(false) {
            lines.push(String::new());
        }
    }
    lines.join("\n").trim().to_string()
}

async fn translate_text_to_target(text: &str, target_lang: &str) -> Option<String> {
    let src = text.trim();
    if src.is_empty() {
        return None;
    }
    let client = media_http_client().ok()?;
    // Chunk by paragraphs so requests stay under ~1400 chars
    let mut chunks: Vec<String> = Vec::new();
    let mut cur = String::new();
    for para in src.split('\n') {
        let p = para.trim();
        if p.is_empty() {
            if !cur.is_empty() {
                cur.push('\n');
            }
            continue;
        }
        if !cur.is_empty() && cur.len() + p.len() + 1 > 1400 {
            chunks.push(std::mem::take(&mut cur));
        }
        if p.len() > 1400 {
            for part in p.as_bytes().chunks(1200) {
                let s = String::from_utf8_lossy(part).to_string();
                chunks.push(s);
            }
        } else {
            if !cur.is_empty() && !cur.ends_with('\n') {
                cur.push('\n');
            }
            cur.push_str(p);
        }
    }
    if !cur.trim().is_empty() {
        chunks.push(cur);
    }
    if chunks.is_empty() {
        return None;
    }
    let mut out_parts = Vec::with_capacity(chunks.len());
    for ch in chunks.into_iter().take(4) {
        let url = format!(
            "https://translate.googleapis.com/translate_a/single?client=gtx&sl=auto&tl={}&dt=t&q={}",
            url::form_urlencoded::byte_serialize(target_lang.as_bytes()).collect::<String>(),
            url::form_urlencoded::byte_serialize(ch.as_bytes()).collect::<String>(),
        );
        if validate_safe_https_url(&url).is_err() {
            return None;
        }
        let resp = client.get(&url).send().await.ok()?;
        if !resp.status().is_success() {
            return None;
        }
        let raw = read_capped_bytes(resp, 512 * 1024).await?;
        let val: Value = serde_json::from_slice(&raw).ok()?;
        let segs = val.get(0)?.as_array()?;
        let mut translated = String::new();
        for seg in segs {
            if let Some(part) = seg.get(0).and_then(|v| v.as_str()) {
                translated.push_str(part);
            }
        }
        if !translated.trim().is_empty() {
            out_parts.push(translated);
        }
    }
    if out_parts.is_empty() {
        None
    } else {
        Some(out_parts.join("\n"))
    }
}

async fn fetch_steam_media_ru(query: &str) -> Option<(f64, Vec<String>, String)> {
    let clean = strip_edition_suffixes(query);
    if clean.len() < 2 {
        return None;
    }
    let client = media_http_client().ok()?;
    let search_url = format!(
        "https://store.steampowered.com/api/storesearch/?term={}&l=english&cc=us",
        url::form_urlencoded::byte_serialize(clean.as_bytes()).collect::<String>()
    );
    validate_safe_https_url(&search_url).ok()?;
    let resp = client.get(&search_url).send().await.ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let raw = read_capped_bytes(resp, 2 * 1024 * 1024).await?;
    let val: Value = serde_json::from_slice(&raw).ok()?;
    let items = val.get("items")?.as_array()?;
    let mut best: Option<(f64, u64)> = None;
    for it in items.iter().take(6) {
        let name = it.get("name").and_then(|v| v.as_str()).unwrap_or("");
        let appid = it.get("id").and_then(|v| v.as_u64()).unwrap_or(0);
        if appid == 0 || name.is_empty() {
            continue;
        }
        let sc = score_eshop_match(&clean, &strip_edition_suffixes(name));
        if sc >= 0.65 && best.map(|(bs, _)| sc > bs).unwrap_or(true) {
            best = Some((sc, appid));
        }
    }
    let (score, appid) = best?;
    let det_url = format!("https://store.steampowered.com/api/appdetails?appids={appid}&l=russian&cc=us");
    validate_safe_https_url(&det_url).ok()?;
    let d_resp = client.get(&det_url).send().await.ok()?;
    if !d_resp.status().is_success() {
        return None;
    }
    let d_raw = read_capped_bytes(d_resp, 4 * 1024 * 1024).await?;
    let d_val: Value = serde_json::from_slice(&d_raw).ok()?;
    let key = appid.to_string();
    let entry = d_val.get(&key)?;
    if !entry.get("success").and_then(|v| v.as_bool()).unwrap_or(false) {
        return None;
    }
    let data = entry.get("data")?;
    let mut shots = Vec::new();
    if let Some(arr) = data.get("screenshots").and_then(|v| v.as_array()) {
        for s in arr.iter().take(8) {
            if let Some(u) = s.get("path_thumbnail").or_else(|| s.get("path_full")).and_then(|v| v.as_str()) {
                if u.starts_with("https://") && validate_safe_https_url(u).is_ok() && !shots.contains(&u.to_string()) {
                    shots.push(u.to_string());
                }
            }
        }
    }
    let desc_raw = data
        .get("short_description")
        .and_then(|v| v.as_str())
        .filter(|s| !s.trim().is_empty())
        .or_else(|| data.get("about_the_game").and_then(|v| v.as_str()))
        .unwrap_or("");
    let desc_ru = polish_russian_game_description(desc_raw);
    Some((score, shots, desc_ru))
}

#[allow(clippy::too_many_arguments)]
pub async fn enrich_catalog_media(
    cache_dir: &Path,
    title_id: &str,
    title_en: &str,
    title_ru: &str,
    existing_shots: &[String],
    existing_intro: &str,
    existing_desc: &str,
    lang: &str,
) -> (CachedGameMedia, bool) {
    let tid_key = title_id.trim().to_ascii_uppercase();
    let cache_key = if !tid_key.is_empty() {
        format!("{tid_key}:{}", lang.trim().to_ascii_lowercase())
    } else {
        format!(
            "{}:{}",
            strip_edition_suffixes(if !title_en.is_empty() { title_en } else { title_ru }).to_ascii_lowercase(),
            lang.trim().to_ascii_lowercase()
        )
    };
    let now_secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    {
        let map = load_media_cache_map(cache_dir);
        if let Some(hit) = map.get(&cache_key) {
            let fresh = now_secs.saturating_sub(hit.fetched_at_secs) < 14 * 86400;
            let good_data = !hit.screenshots.is_empty() || !hit.description_ru.is_empty() || !hit.intro_ru.is_empty();
            if fresh && good_data {
                return (hit.clone(), true);
            }
        }
    }

    let mut shots: Vec<String> = existing_shots
        .iter()
        .filter(|u| u.starts_with("https://") || u.starts_with("/api/"))
        .cloned()
        .collect();
    let mut query_en = strip_edition_suffixes(if !title_en.trim().is_empty() { title_en } else { title_ru });
    if !query_en.is_empty() && has_cyrillic(&query_en) {
        if let Some(tr_en) = translate_text_to_target(&query_en, "en").await {
            let cleaned = strip_edition_suffixes(&tr_en);
            if !cleaned.is_empty() {
                query_en = cleaned;
            }
        }
    }

    let is_ru = lang.trim().is_empty() || lang.trim().to_ascii_lowercase().starts_with("ru") || lang.eq_ignore_ascii_case("auto");
    let mut steam_desc_ru = String::new();
    let mut steam_score = 0.0f64;
    let mut source = String::new();

    if shots.len() < 3 || (is_ru && cyrillic_count(existing_desc) < 40) {
        if let Some((sc, st_shots, st_desc)) = fetch_steam_media_ru(&query_en).await {
            steam_score = sc;
            for u in st_shots {
                if shots.len() < 8 && !shots.contains(&u) {
                    shots.push(u);
                }
            }
            if is_ru && sc >= 0.72 && cyrillic_count(&st_desc) >= 40 {
                steam_desc_ru = st_desc;
            }
        }
    }

    if shots.len() < 2 && !query_en.is_empty() {
        if let Ok(Some(es)) = search_eshop_game_info(&query_en).await {
            for u in es.screenshots {
                if shots.len() < 8 && u.starts_with("https://") && !shots.contains(&u) {
                    shots.push(u);
                }
            }
        }
    }

    let mut intro_ru = if has_cyrillic(existing_intro) {
        polish_russian_game_description(existing_intro)
    } else {
        String::new()
    };
    let mut desc_ru = if cyrillic_count(existing_desc) >= 40 {
        polish_russian_game_description(existing_desc)
    } else {
        String::new()
    };

    if is_ru {
        if !steam_desc_ru.is_empty() && desc_ru.is_empty() {
            desc_ru = steam_desc_ru;
            source = format!("Steam RU ({:.0}%)", steam_score * 100.0);
        } else if desc_ru.is_empty() && !existing_desc.trim().is_empty() {
            if let Some(tr) = translate_text_to_target(existing_desc, "ru").await {
                desc_ru = polish_russian_game_description(&tr);
                if !desc_ru.is_empty() {
                    source = "Перевод RU".to_string();
                }
            }
        }
        if intro_ru.is_empty() && !existing_intro.trim().is_empty() {
            if let Some(tr) = translate_text_to_target(existing_intro, "ru").await {
                intro_ru = polish_russian_game_description(&tr);
                if source.is_empty() && !intro_ru.is_empty() {
                    source = "Перевод RU".to_string();
                }
            }
        }
    }

    let media = CachedGameMedia {
        screenshots: shots,
        intro_ru,
        description_ru: desc_ru,
        source,
        fetched_at_secs: now_secs,
    };
    if !media.screenshots.is_empty() || !media.description_ru.is_empty() || !media.intro_ru.is_empty() {
        let mut map = load_media_cache_map(cache_dir);
        map.insert(cache_key, media.clone());
        save_media_cache_map(cache_dir, &map);
    }
    (media, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn push_str(out: &mut Vec<u8>, s: &str) {
        let b = s.as_bytes();
        out.extend_from_slice(&(b.len() as u16).to_le_bytes());
        out.extend_from_slice(b);
    }

    #[test]
    fn parses_synthetic_scat_and_sanitizes_dashes() {
        let mut buf = Vec::new();
        buf.extend_from_slice(b"SCAT");
        buf.extend_from_slice(&1u32.to_le_bytes());
        push_str(&mut buf, "SwitchExtraCatalogData");
        buf.extend_from_slice(&1u32.to_le_bytes());
        push_str(&mut buf, "Zelda \u{2014} Echoes");
        push_str(&mut buf, "Adventure");
        buf.extend_from_slice(&2024i32.to_le_bytes());
        push_str(&mut buf, "Nintendo");
        push_str(&mut buf, "Nintendo");
        push_str(&mut buf, "WW");
        push_str(&mut buf, "Test \u{2013} Desc");
        push_str(&mut buf, "01008CF01BAAC000");
        push_str(&mut buf, "");
        push_str(&mut buf, "1.0.0");
        push_str(&mut buf, "EN,RU");

        let games = parse_scat_binary(&buf).expect("parse synthetic SCAT");
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].system, "Nintendo Switch");
        assert_eq!(games[0].name, "Zelda - Echoes");
        assert_eq!(games[0].description, "Test - Desc");
        assert_eq!(games[0].release_date, "2024");
        assert_eq!(games[0].title_id, "01008CF01BAAC000");
    }

    static LIB_CACHE_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn loads_real_catalogs_zst_library() {
        let _guard = LIB_CACHE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        assert_eq!(NINTENDO_SYSTEMS.len(), 19);
        assert_eq!(NINTENDO_SYSTEMS[0], "Nintendo Color TV-Game");
        assert_eq!(NINTENDO_SYSTEMS[1], "Nintendo Game & Watch");
        let all = load_nintendo_library(None, None, 60_000);
        assert!(all.len() > 35_000, "expected >35000 games from catalogs.zst, got {}", all.len());
        let tvg = load_nintendo_library(Some("Nintendo Color TV-Game"), None, 50);
        assert_eq!(tvg.len(), 5, "expected 5 Color TV-Game entries, got {}", tvg.len());
        let gw = load_nintendo_library(Some("Nintendo Game & Watch"), None, 200);
        assert!(gw.len() >= 50, "expected >=50 Game & Watch entries, got {}", gw.len());
        let sw_all = load_nintendo_library(Some("Nintendo Switch"), None, 50_000);
        assert!(sw_all.len() > 10_000, "expected >10000 merged Switch titles from nutdb, got {}", sw_all.len());
        let zelda = load_nintendo_library(Some("Nintendo Switch"), Some("Zelda"), 50);
        assert!(!zelda.is_empty(), "expected Switch Zelda games in library");
        assert!(all.iter().all(|g| {
            !g.name.chars().any(|c| matches!(c, '\u{2012}'..='\u{2015}'))
                && !g.description.chars().any(|c| matches!(c, '\u{2012}'..='\u{2015}'))
        }));
    }

    #[test]
    fn invalidate_library_cache_reloads_cleanly() {
        let _guard = LIB_CACHE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let first = get_library_arc();
        assert!(!first.is_empty());
        invalidate_library_cache();
        let second = get_library_arc();
        assert_eq!(first.len(), second.len());
        assert!(!Arc::ptr_eq(&first, &second));
    }

    #[test]
    fn computes_exact_dlc_completeness_with_sibling_aggregation() {
        let mut base = CatalogItem {
            id: "base".into(),
            platform: "switch".into(),
            title_id: "01007EF00011E000".into(),
            title_en: "Zelda BotW".into(),
            ..Default::default()
        };
        let dlc1 = CatalogItem {
            id: "dlc1".into(),
            platform: "switch".into(),
            title_id: "01007EF00011F001".into(),
            title_en: "Zelda BotW DLC 1".into(),
            ..Default::default()
        };
        let mut items = vec![base.clone(), dlc1];
        compute_dlc_completeness(&mut items);
        base = items[0].clone();
        assert!(base.dlc_total >= 2, "expected BotW dlc_total >= 2, got {}", base.dlc_total);
        assert!(base.installed_dlc_ids.contains(&"01007EF00011F001".to_string()));
        assert!(!base.missing_dlc_ids.contains(&"01007EF00011F001".to_string()));
        assert!(base.missing_dlc_ids.contains(&"01007EF00011F002".to_string()));
        assert!(!base.missing_dlcs.is_empty());
    }

    #[test]
    fn applies_version_overrides_during_update_check() {
        let mut items = vec![CatalogItem {
            id: "botw".into(),
            platform: "switch".into(),
            title_id: "01007EF00011E000".into(),
            title_en: "The Legend of Zelda: Breath of the Wild".into(),
            version: "0".into(),
            version_code: 0,
            ..Default::default()
        }];
        let mut overrides = HashMap::new();
        overrides.insert("01007EF00011E000".into(), "1".into());
        let outdated = check_catalog_against_titledb_with_overrides(&mut items, &overrides);
        assert_eq!(items[0].version_code, 1);
        assert_eq!(items[0].version, "1");
        if items[0].latest_version_code > 1 {
            assert!(items[0].is_outdated);
            assert_eq!(outdated, 1);
        }
        overrides.insert("01007EF00011E000".into(), items[0].latest_version_code.max(999_999_999).to_string());
        let outdated_after = check_catalog_against_titledb_with_overrides(&mut items, &overrides);
        assert_eq!(outdated_after, 0);
        assert!(!items[0].is_outdated);
    }

    #[test]
    fn extracts_nacp_extra_metadata_from_raw_bytes() {
        let mut raw = vec![0u8; 0x4000];
        raw[0x3035] = 2; // VideoCapture enabled
        raw[0x3040..0x3060].fill(0xFF);
        raw[0x3043] = 13; // ESRB 13 (index 3)
        raw[0x3046] = 12; // PEGI 12 (index 6)
        raw[0x3080..0x3088].copy_from_slice(&0x0000_0000_0400_0000u64.to_le_bytes());
        let (rating, vc, save) = extract_nacp_extra_metadata(&raw);
        assert_eq!(rating, "PEGI 12 / ESRB 13");
        assert!(vc);
        assert_eq!(save, 0x0400_0000);
    }

    #[test]
    fn lookup_error_codes_returns_3ds_and_switch_codes() {
        let tds = lookup_error_codes("3ds");
        assert!(tds.len() >= 14, "expected >=14 3DS error codes, got {}", tds.len());
        assert!(tds.iter().any(|e| e["code"] == "002-0102"));
        assert!(tds.iter().any(|e| e["code"] == "0xD8E0806A"));
        assert!(tds.iter().any(|e| e["code"] == "ARM11-ErrDisp"));
        let all = lookup_error_codes("");
        assert!(all.len() >= 34);
    }

    #[test]
    fn library_games_populate_players_for_tvg_gw_and_switch() {
        let games = get_library_arc();
        let tvg = games.iter().find(|g| g.title_id == "TVG-001").expect("TVG-001");
        assert_eq!(tvg.players, "1-2");
        let gw_vs = games.iter().find(|g| g.title_id == "GW-052").expect("GW-052");
        assert_eq!(gw_vs.players, "1-2");
        let sw_with_players = games.iter().filter(|g| g.system == "Nintendo Switch" && !g.players.is_empty()).count();
        assert!(sw_with_players > 5000, "expected >5000 Switch titles with players, got {sw_with_players}");
    }

    #[test]
    fn release_date_sort_key_normalizes_formats() {
        assert_eq!(normalize_release_date_sort_key("15.03.2024"), 20240315);
        assert_eq!(normalize_release_date_sort_key("2024-03-15"), 20240315);
        assert_eq!(normalize_release_date_sort_key("20240315"), 20240315);
        assert_eq!(normalize_release_date_sort_key("2024"), 20240000);
        assert!(normalize_release_date_sort_key("01.12.2024") > normalize_release_date_sort_key("25.06.2024"));
        assert!(normalize_release_date_sort_key("2024-01-05") > normalize_release_date_sort_key("31.12.2023"));
    }

    #[test]
    fn validate_safe_https_url_blocks_ssrf_and_non_https() {
        assert!(validate_safe_https_url("http://stormgamesworld.ru/file.nsp").is_err());
        assert!(validate_safe_https_url("https://localhost/file.nsp").is_err());
        assert!(validate_safe_https_url("https://mybox.local/file.nsp").is_err());
        assert!(validate_safe_https_url("https://127.0.0.1/file.nsp").is_err());
        assert!(validate_safe_https_url("https://10.0.0.5/file.nsp").is_err());
        assert!(validate_safe_https_url("https://172.16.5.1/file.nsp").is_err());
        assert!(validate_safe_https_url("https://192.168.1.10/file.nsp").is_err());
        assert!(validate_safe_https_url("https://169.254.169.254/latest").is_err());
        assert!(validate_safe_https_url("https://0.0.0.0/file.nsp").is_err());
        assert!(validate_safe_https_url("https://[::1]/file.nsp").is_err());
        assert!(validate_safe_https_url("https://[fc00::1]/file.nsp").is_err());
        assert!(validate_safe_https_url("https://[fe80::1]/file.nsp").is_err());
        assert!(validate_safe_https_url("https://[::ffff:127.0.0.1]/file.nsp").is_err());
        assert!(validate_safe_https_url("https://1.1.1.1/file.nsp").is_ok());
        assert!(validate_safe_https_url("https://stormgamesworld.ru/file.nsp").is_ok());
    }

    #[test]
    fn polish_russian_game_description_cleans_dashes_and_html() {
        let raw = "<p>Mortal Kombat&trade; 1 \u{2014} новая эра!</p><br/>• Новый режим &amp; фаталиты&nbsp;в системе Nintendo Switch система.";
        let out = polish_russian_game_description(raw);
        assert!(!out.contains("<p>"));
        assert!(!out.contains('\u{2014}'));
        assert!(!out.contains('\u{2122}'));
        assert!(out.contains("Mortal Kombat 1 - новая эра!"));
        assert!(out.contains("фаталити"));
        assert!(out.contains("консоль Nintendo Switch"));
    }

    #[test]
    fn switch_base_title_id_bitwise_isolates_even_and_odd_dlc_groups() {
        assert_eq!(switch_base_title_id("0100000000011001").as_deref(), Some("0100000000010000"));
        assert_eq!(switch_base_title_id("0100000000011000").as_deref(), Some("0100000000010000"));
        assert_eq!(switch_base_title_id("0100000000013001").as_deref(), Some("0100000000012000"));
        assert_ne!(switch_base_title_id("0100000000013001"), switch_base_title_id("0100000000010000"));
    }
}
