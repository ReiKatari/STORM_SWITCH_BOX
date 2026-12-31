//! Background `.tik` Ticket Harvester (extracts Common tickets into `~/.switch/title.keys` and `<data_dir>/keys/title.keys`).
use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use crate::hac::hex_encode;
use crate::hac::pfs0::Pfs0Header;
use crate::hac::storage::{FileStorage, VirtualStorage};
use crate::hac::ticket::TicketInfo;
use crate::hac::xci::OpenedXci;

static PROCESSED_FILES: OnceLock<Mutex<HashSet<PathBuf>>> = OnceLock::new();
static TITLE_KEYS_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

fn processed_set() -> &'static Mutex<HashSet<PathBuf>> {
    PROCESSED_FILES.get_or_init(|| Mutex::new(HashSet::new()))
}

fn title_keys_lock() -> &'static Mutex<()> {
    TITLE_KEYS_LOCK.get_or_init(|| Mutex::new(()))
}

/// Extracts `(rights_id_hex, raw_title_key_hex)` from a raw `.tik` buffer (with fallback deep scan matching 9.0.1).
pub fn extract_common_ticket_hex(raw: &[u8]) -> Option<(String, String)> {
    if raw.len() < 0x100 || raw.len() > 1024 * 1024 {
        return None;
    }
    if let Ok(tik) = TicketInfo::parse(raw) {
        let valid_rid = tik.rights_id.iter().any(|&b| b != 0) && tik.rights_id[8..15].iter().all(|&b| b == 0);
        let valid_key = tik.title_key_block.iter().any(|&b| b != 0);
        if tik.title_key_type == 0 && valid_rid && valid_key {
            return Some((hex_encode(&tik.rights_id), hex_encode(&tik.title_key_block)));
        }
    }
    // Deep scan fallback matching 9.0.1 TicketHarvesterService
    if raw.len() >= 0x170 {
        for off in 0x120..(raw.len().saturating_sub(0x10)) {
            if raw[off] == 0x01 && raw[off + 1] == 0x00 && raw[off - 0x1F] == 0x00 {
                let rid = &raw[off..off + 16];
                let key_start = off - 0x120;
                let key = &raw[key_start..key_start + 16];
                if rid[8..15].iter().all(|&b| b == 0) && rid.iter().any(|&b| b != 0) && key.iter().any(|&b| b != 0) {
                    return Some((hex_encode(rid), hex_encode(key)));
                }
            }
        }
    }
    None
}

pub fn harvest_tickets_from_file(path: &Path) -> Vec<(String, String)> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    if !matches!(ext.as_str(), "nsp" | "nsz" | "xci" | "xcz") || !path.is_file() {
        return Vec::new();
    }
    let Ok(fs) = FileStorage::open(path) else { return Vec::new(); };
    let st: Arc<dyn VirtualStorage> = Arc::new(fs);
    let mut out = Vec::new();

    if ext == "xci" || ext == "xcz" {
        if let Ok(xci) = OpenedXci::open(st) {
            if let Some(sec) = &xci.secure_hfs0 {
                for e in &sec.entries {
                    if e.name.to_ascii_lowercase().ends_with(".tik") && e.size >= 0x100 && e.size <= 1024 * 1024 {
                        let est = sec.open_entry(xci.storage.clone(), e);
                        if let Ok(raw) = est.read_vec(0, e.size as usize) {
                            if let Some(pair) = extract_common_ticket_hex(&raw) {
                                out.push(pair);
                            }
                        }
                    }
                }
            }
        }
    } else if let Ok(pfs0) = Pfs0Header::parse(st.as_ref()) {
        for e in &pfs0.entries {
            if e.name.to_ascii_lowercase().ends_with(".tik") && e.size >= 0x100 && e.size <= 1024 * 1024 {
                let est = pfs0.open_entry(st.clone(), e);
                if let Ok(raw) = est.read_vec(0, e.size as usize) {
                    if let Some(pair) = extract_common_ticket_hex(&raw) {
                        out.push(pair);
                    }
                }
            }
        }
    }
    out
}

pub fn merge_title_keys_into_file(target: &Path, pairs: &[(String, String)]) -> usize {
    if pairs.is_empty() {
        return 0;
    }
    if let Some(parent) = target.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let existing_text = fs::read_to_string(target).unwrap_or_default();
    let mut known: HashSet<String> = existing_text
        .lines()
        .filter_map(|line| {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') { return None; }
            trimmed.split('=').next().map(|k| k.trim().to_ascii_lowercase())
        })
        .collect();

    let mut to_add = Vec::new();
    for (rid, key) in pairs {
        let rid_low = rid.to_ascii_lowercase();
        if known.insert(rid_low.clone()) {
            to_add.push(format!("{rid_low} = {}", key.to_ascii_lowercase()));
        }
    }
    if to_add.is_empty() {
        return 0;
    }
    let needs_nl = !existing_text.is_empty() && !existing_text.ends_with('\n');
    let mut f = match OpenOptions::new().create(true).append(true).open(target) {
        Ok(file) => file,
        Err(e) => {
            eprintln!("[ticket_harvester] open failed for {}: {e}", target.display());
            return 0;
        }
    };
    if needs_nl {
        if let Err(e) = f.write_all(b"\n") {
            eprintln!("[ticket_harvester] newline write failed: {e}");
            return 0;
        }
    }
    let mut written = 0usize;
    for line in &to_add {
        if let Err(e) = writeln!(f, "{line}") {
            eprintln!("[ticket_harvester] write failed: {e}");
            break;
        }
        written += 1;
    }
    written
}

pub fn harvest_tickets_background(paths: Vec<PathBuf>, data_keys_dir: PathBuf) {
    harvest_tickets_background_ext(paths, data_keys_dir, false);
}

pub fn harvest_tickets_background_ext(paths: Vec<PathBuf>, data_keys_dir: PathBuf, is_portable: bool) {
    let todo: Vec<PathBuf> = {
        let Ok(mut set) = processed_set().lock() else { return; };
        if set.len() > 10_000 {
            set.retain(|p| p.is_file());
            if set.len() > 10_000 {
                set.clear();
            }
        }
        paths
            .into_iter()
            .filter(|p| {
                let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
                matches!(ext.as_str(), "nsp" | "nsz" | "xci" | "xcz") && p.is_file() && set.insert(p.clone())
            })
            .collect()
    };
    if todo.is_empty() {
        return;
    }
    std::thread::spawn(move || {
        let mut all_pairs = Vec::new();
        for p in todo {
            all_pairs.extend(harvest_tickets_from_file(&p));
        }
        if all_pairs.is_empty() {
            return;
        }
        let Ok(_guard) = title_keys_lock().lock() else { return; };
        let _ = merge_title_keys_into_file(&data_keys_dir.join("title.keys"), &all_pairs);
        if !is_portable {
            if let Some(home) = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")) {
                let switch_tk = PathBuf::from(home).join(".switch").join("title.keys");
                let _ = merge_title_keys_into_file(&switch_tk, &all_pairs);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hac::ticket::build_common_ticket;

    #[test]
    fn ticket_harvester_extracts_and_merges_deduped() {
        let mut rid = [0u8; 16];
        rid[0] = 0x01;
        rid[1] = 0x00;
        rid[15] = 0x10;
        let tk = [0xAAu8; 16];
        let raw = build_common_ticket(rid, tk, 0x10);
        let (rhex, khex) = extract_common_ticket_hex(&raw).expect("common ticket");
        assert_eq!(rhex.len(), 32);
        assert_eq!(khex, "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa");

        let tmp = std::env::temp_dir().join(format!("ssb_tik_test_{}.keys", rand::random::<u32>()));
        let added1 = merge_title_keys_into_file(&tmp, &[(rhex.clone(), khex.clone())]);
        let added2 = merge_title_keys_into_file(&tmp, &[(rhex, khex)]);
        assert_eq!(added1, 1);
        assert_eq!(added2, 0);
        let _ = fs::remove_file(&tmp);
    }
}
