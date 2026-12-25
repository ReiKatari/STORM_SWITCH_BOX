//! Local Catalog Scanner, TitleDB (nutdb.json.zst + online sync), 19-platform Nintendo Library (catalogs.zst),
//! eShop cover lookup, and Switch/Atmosphere Error Codes (2xxx-xxxx).
use std::collections::HashMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use anyhow::Result;
use base64::{engine::general_purpose::STANDARD, Engine};
use flate2::read::GzDecoder;
use serde_json::Value;

use crate::hac::format_title_id;
use crate::hac::keys::SwitchKeySet;
use crate::hac::nca::{NcaContentType, OpenedNca};
use crate::hac::nup::inspect_nup;
use crate::hac::pfs0::Pfs0Header;
use crate::hac::storage::{FileStorage, VirtualStorage};
use crate::hac::xci::OpenedXci;
use crate::models::{AppSettings, CatalogItem, LibraryGame};
use crate::n3ds::formats::inspect_3ds_file;

pub const NINTENDO_SYSTEMS: [&str; 17] = [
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

static CACHED_LIBRARY: OnceLock<Vec<LibraryGame>> = OnceLock::new();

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
        games.reserve(entry_count);
        for _ in 0..entry_count {
            let title = read_str_u16(data, &mut off)?;
            let genre = read_str_u16(data, &mut off)?;
            let year = read_i32_le(data, &mut off)?;
            let _dev = read_str_u16(data, &mut off)?;
            let publisher = read_str_u16(data, &mut off)?;
            let _region = read_str_u16(data, &mut off)?;
            let description = read_str_u16(data, &mut off)?;
            let title_id = read_str_u16(data, &mut off)?;
            let _edition = read_str_u16(data, &mut off)?;
            let _version = read_str_u16(data, &mut off)?;
            let language = read_str_u16(data, &mut off)?;
            if !title.is_empty() {
                games.push(LibraryGame {
                    title_id,
                    name: title,
                    publisher,
                    system: sys_label.clone(),
                    genre,
                    release_date: if year > 0 { year.to_string() } else { String::new() },
                    language,
                    description,
                    cover_url: String::new(),
                });
            }
        }
    }
    Some(games)
}

fn load_all_library_games() -> Vec<LibraryGame> {
    let Some(path) = find_db_file("catalogs.zst") else {
        return Vec::new();
    };
    let Ok(raw) = fs::read(path) else {
        return Vec::new();
    };
    let Some(dec) = decompress_catalog_blob(&raw) else {
        return Vec::new();
    };
    if let Some(games) = parse_scat_binary(&dec) {
        return games;
    }
    // Fallback for JSON format if a custom catalog is supplied
    let mut games = Vec::new();
    if let Ok(val) = serde_json::from_slice::<Value>(&dec) {
        if let Some(obj) = val.as_object() {
            for (sys, arr_val) in obj {
                if let Some(arr) = arr_val.as_array() {
                    for g in arr {
                        let name = g
                            .get("name")
                            .or_else(|| g.get("title"))
                            .and_then(|x| x.as_str())
                            .map(sanitize_dashes)
                            .unwrap_or_default();
                        if name.is_empty() {
                            continue;
                        }
                        games.push(LibraryGame {
                            title_id: g.get("id").or_else(|| g.get("titleId")).and_then(|x| x.as_str()).unwrap_or("").to_string(),
                            name,
                            publisher: g.get("publisher").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                            system: sys.clone(),
                            genre: g.get("genre").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                            release_date: g.get("releaseDate").or_else(|| g.get("year")).and_then(|x| x.as_str()).unwrap_or("").to_string(),
                            language: g.get("language").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                            description: g.get("description").and_then(|x| x.as_str()).map(sanitize_dashes).unwrap_or_default(),
                            cover_url: g.get("coverUrl").or_else(|| g.get("iconUrl")).and_then(|x| x.as_str()).unwrap_or("").to_string(),
                        });
                    }
                }
            }
        }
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

pub fn load_local_titledb_names() -> HashMap<String, (String, String, String)> {
    let mut map = HashMap::new();
    let Some(path) = find_db_file("nutdb.json.zst") else { return map; };
    let Ok(raw) = fs::read(path) else { return map; };
    let Ok(dec) = zstd::stream::decode_all(std::io::Cursor::new(raw)) else { return map; };
    let Ok(val) = serde_json::from_slice::<Value>(&dec) else { return map; };
    if let Some(obj) = val.as_object() {
        for (k, v) in obj {
            let tid = v.get("id").and_then(|x| x.as_str()).unwrap_or(k).to_ascii_uppercase();
            let name = v.get("name").and_then(|x| x.as_str()).unwrap_or("").to_string();
            let publisher = v.get("publisher").and_then(|x| x.as_str()).unwrap_or("").to_string();
            let rel = v.get("releaseDate").and_then(|x| x.as_i64()).map(|d| {
                let s = d.to_string();
                if s.len() == 8 { format!("{}.{}.{}", &s[6..8], &s[4..6], &s[0..4]) } else { s }
            }).unwrap_or_default();
            if !tid.is_empty() && !name.is_empty() {
                map.insert(tid, (name, publisher, rel));
            }
        }
    }
    map
}

pub fn load_nintendo_library(system_filter: Option<&str>, query: Option<&str>, limit: usize) -> Vec<LibraryGame> {
    let all = CACHED_LIBRARY.get_or_init(load_all_library_games);
    let sf = system_filter.unwrap_or("").trim();
    let has_sf = !sf.is_empty() && !sf.eq_ignore_ascii_case("all");
    let q = query.unwrap_or("").trim().to_ascii_lowercase();
    let has_q = !q.is_empty();
    let mut games = Vec::new();
    for g in all {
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

pub fn scan_local_catalog(settings: &AppSettings, keys: &SwitchKeySet) -> Vec<CatalogItem> {
    let mut items = Vec::new();
    let exts = ["nsp", "nsz", "xci", "xcz", "nup", "3ds", "cci", "cxi", "cia", "zcci", "zcxi", "zcia", "3dsx", "z3dsx"];
    let mut idx = 0usize;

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
            let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
            let stem = fp.file_stem().unwrap_or_default().to_string_lossy().to_string();
            let is_mod = stem.to_ascii_uppercase().contains("[MOD") || stem.to_ascii_uppercase().contains("M. RUS") || stem.to_ascii_uppercase().contains("[RUS]");
            idx += 1;

            let mut item = CatalogItem {
                id: format!("cat_{idx}"),
                path: fp.to_string_lossy().to_string(),
                platform: if ["3ds", "cci", "cxi", "cia", "zcci", "zcxi", "zcia", "3dsx", "z3dsx"].contains(&ext.as_str()) {
                    "3ds"
                } else if ext == "nup" {
                    "switch2"
                } else {
                    "switch"
                }.into(),
                format: ext.to_ascii_uppercase(),
                title_id: extract_tid_from_name(&stem),
                title_en: stem.clone(),
                title_ru: String::new(),
                publisher: String::new(),
                version: "0".into(),
                display_version: "1.0.0".into(),
                release_date: String::new(),
                region: "WW".into(),
                dlc_count: 0,
                dlc_total: 0,
                size,
                is_mod,
                mod_label: if is_mod { "MOD".into() } else { String::new() },
                icon_url: String::new(),
                screenshots: Vec::new(),
                available_update_version: String::new(),
                available_update_dlc: 0,
                update_topic_id: String::new(),
                update_skipped: false,
            };

            if item.platform == "3ds" {
                if let Ok(info) = inspect_3ds_file(fp) {
                    if info.title_id != 0 { item.title_id = format_title_id(info.title_id); }
                    if !info.title_en.is_empty() { item.title_en = info.title_en; }
                    if !info.title_ru.is_empty() { item.title_ru = info.title_ru; }
                    if !info.publisher.is_empty() { item.publisher = info.publisher; }
                    if let Some(png) = info.icon_png {
                        item.icon_url = format!("data:image/png;base64,{}", STANDARD.encode(png));
                    }
                }
            } else if item.platform == "switch2" {
                if let Ok(info) = inspect_nup(fp) {
                    if let Some(pkg) = info.packages.first() {
                        if pkg.title_id != 0 { item.title_id = format_title_id(pkg.title_id); }
                        if !pkg.title.is_empty() { item.title_en = pkg.title.clone(); }
                        if !pkg.publisher.is_empty() { item.publisher = pkg.publisher.clone(); }
                        if !pkg.display_version.is_empty() { item.display_version = pkg.display_version.clone(); }
                        item.version = pkg.version.to_string();
                        if let Some(ref ic) = pkg.icon {
                            item.icon_url = format!("data:image/jpeg;base64,{}", STANDARD.encode(ic));
                        }
                    }
                }
            } else if keys.is_valid() {
                enrich_switch_catalog_item(fp, keys, &mut item);
            }

            // Apply custom user EN/RU rename overrides
            if let Some(ov) = settings.custom_title_overrides.get(&item.path).or_else(|| settings.custom_title_overrides.get(&item.title_id)) {
                if !ov.title_en.is_empty() { item.title_en = ov.title_en.clone(); }
                if !ov.title_ru.is_empty() { item.title_ru = ov.title_ru.clone(); }
            }
            if let Some(sv) = settings.skipped_ru_tracker_updates.get(&item.title_id) {
                if !sv.is_empty() { item.update_skipped = true; }
            }
            items.push(item);
        }
    }
    items.sort_by(|a, b| a.title_en.to_lowercase().cmp(&b.title_en.to_lowercase()));
    items
}

fn enrich_switch_catalog_item(fp: &Path, keys: &SwitchKeySet, item: &mut CatalogItem) {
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
    let harvested_keys = crate::hac::ticket::harvest_tickets_into_keys(&entries, keys);
    let keys = &harvested_keys;
    let mut dlc_cnt = 0u32;
    for (name, est) in entries {
        if !name.to_ascii_lowercase().ends_with(".nca") { continue; }
        let Ok(nca) = OpenedNca::open(est, keys) else { continue; };
        match nca.header.content_type {
            NcaContentType::Control => {
                item.title_id = format_title_id(nca.header.title_id);
                if let Ok((nacp, icon)) = nca.read_control_data() {
                    if !nacp.primary_title().is_empty() { item.title_en = nacp.primary_title().to_string(); }
                    if !nacp.russian_title().is_empty() { item.title_ru = nacp.russian_title().to_string(); }
                    if !nacp.primary_publisher().is_empty() { item.publisher = nacp.primary_publisher().to_string(); }
                    if !nacp.display_version.is_empty() { item.display_version = nacp.display_version; }
                    if let Some(ic) = icon {
                        item.icon_url = format!("data:image/jpeg;base64,{}", STANDARD.encode(ic));
                    }
                }
            }
            NcaContentType::PublicData => dlc_cnt += 1,
            NcaContentType::Meta => {
                if let Ok(cnmt) = nca.read_cnmt() {
                    if cnmt.meta_type == 0x80 || cnmt.meta_type == 0x81 {
                        item.version = cnmt.version.to_string();
                    }
                }
            }
            _ => {}
        }
    }
    item.dlc_count = dlc_cnt;
}

fn extract_tid_from_name(stem: &str) -> String {
    static TID_RE: OnceLock<regex::Regex> = OnceLock::new();
    let re = TID_RE.get_or_init(|| regex::Regex::new(r"\[([0-9A-Fa-f]{16})\]").expect("valid tid regex"));
    re.captures(stem).and_then(|c| c.get(1)).map(|m| m.as_str().to_ascii_uppercase()).unwrap_or_default()
}

pub fn lookup_error_codes(query: &str) -> Vec<serde_json::Value> {
    let q = query.trim().to_ascii_lowercase();
    let db = [
        ("2002-0001", "FS", "File system error / corrupted NCA or invalid keys"),
        ("2002-2060", "FS", "Game card / SD card read error or FAT32 corruption"),
        ("2002-3580", "FS", "MMC / eMMC read failure"),
        ("2002-4058", "FS", "Invalid save data or save owner mismatch"),
        ("2002-4153", "FS", "Missing base game or incompatible update version"),
        ("2002-4518", "FS", "Corrupted NSP/XCI signature or missing prod.keys"),
        ("2005-0003", "NS", "Failed to open content; missing sigpatches or ticket"),
        ("2011-0301", "ATMOSPHERE", "Outdated Atmosphere or mismatched firmware keys"),
        ("2107-0445", "HID", "Controller / applet firmware mismatch"),
        ("2123-0011", "SSL", "Nintendo server SSL verification failed (DNS/90DNS)"),
        ("2123-1502", "SSL", "Blocked Nintendo telemetry endpoint (normal on emuMMC)"),
        ("2124-4508", "ACCOUNT", "Console restricted from Nintendo online services"),
        ("2144-0001", "QLAUNCH", "HOME menu crash (incompatible theme or sysmodule)"),
        ("2155-8007", "NET", "Network/DNS connection error (check incognito/90DNS)"),
        ("2162-0002", "AM", "Application crashed (bad RomFS/ExeFS mod or version mismatch)"),
        ("2168-0002", "CRASH", "Data abort exception (mod / cheat / 60FPS patch incompatibility)"),
        ("2181-4008", "EC", "eShop access denied"),
        ("2356-0001", "TINFOIL", "Missing titlekeys or sigpatches for installation"),
    ];
    db.iter()
        .filter(|(c, cat, desc)| q.is_empty() || c.to_ascii_lowercase().contains(&q) || cat.to_ascii_lowercase().contains(&q) || desc.to_ascii_lowercase().contains(&q))
        .map(|(c, cat, desc)| serde_json::json!({"code": c, "category": cat, "description": desc}))
        .collect()
}

pub async fn fetch_eshop_cover(title: &str) -> Result<Option<String>> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(12))
        .build()?;
    let url = format!(
        "https://search.nintendo-europe.com/en/select?q={}&fq=type:GAME&rows=3&wt=json",
        url::form_urlencoded::byte_serialize(title.as_bytes()).collect::<String>()
    );
    let val: Value = client.get(url).send().await?.json().await?;
    let doc = val.pointer("/response/docs/0");
    let img = doc
        .and_then(|d| d.get("image_url_sq_s").or_else(|| d.get("image_url")))
        .and_then(|v| v.as_str())
        .map(|s| if s.starts_with("//") { format!("https:{s}") } else { s.to_string() });
    Ok(img)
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

    #[test]
    fn loads_real_catalogs_zst_library() {
        let all = load_nintendo_library(None, None, 50_000);
        assert!(all.len() > 35_000, "expected >35000 games from catalogs.zst, got {}", all.len());
        let zelda = load_nintendo_library(Some("Nintendo Switch"), Some("Zelda"), 50);
        assert!(!zelda.is_empty(), "expected Switch Zelda games in library");
        assert!(all.iter().all(|g| !g.name.chars().any(|c| matches!(c, '\u{2012}'..='\u{2015}'))));
    }
}
