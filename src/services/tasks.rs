//! Multi-mode Task Engine supporting Update, Unpack, Pack, Convert, Multi, Homebrew, and Verify
//! across Nintendo Switch, Switch 2 (NUP/Ounce), and Nintendo 3DS.
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use anyhow::{anyhow, Result};
use chrono::Utc;
use sha2::{Digest, Sha256};

use crate::hac::cnmt::{CNMT_TYPE_ADD_ON_CONTENT, CNMT_TYPE_APPLICATION, CNMT_TYPE_PATCH};
use crate::hac::keys::{discover_key_files_ext, SwitchKeySet};
use crate::hac::nca::{NcaContentType, OpenedNca};
use crate::hac::ncz::{compress_container_to_nsz_or_xcz_ext, decompress_nsz_or_xcz_to_container};
use crate::hac::nup::{extract_nup, inspect_nup, pack_directory_to_nup};
use crate::hac::pfs0::{write_pfs0_to_writer, Pfs0Header, Pfs0WriteSource};
use crate::hac::storage::{FileStorage, SubStorage, VirtualStorage};
use crate::hac::switch2::{compile_switch2_to_container, is_dump_directory, Switch2CompileOptions};
use crate::hac::xci::{split_fat32, trim_xci_file, write_xci_to_writer, OpenedXci};
use crate::hacpack::pack_nro_forwarder;
use crate::models::{AppSettings, HistoryEntry, ProcessingTask};
use crate::n3ds::bundle::{extract_3ds_bundle, is_3ds_bundle_extension};
use crate::n3ds::crypto::{decrypt_3ds_container, discover_3ds_key_files, ThreeDsKeySet};
use crate::n3ds::formats::{
    extract_3ds_container, hard_patch_3ds_native, inspect_3ds_file, patch_ncch_banner_audio_in_place,
    patch_ncch_smdh_in_place_ext, trim_3ds_rom,
};
use crate::n3ds::packer::{
    build_cia_streaming, convert_3ds_format, probe_container_partitions, NcchPartitionInput, NcchSource,
};
use crate::n3ds::z3ds::{compress_to_z3ds, is_z3ds_extension};

pub fn resolve_switch_keys(settings: &AppSettings, is_switch2: bool) -> SwitchKeySet {
    let custom = if is_switch2 && !settings.switch2_keys_path.is_empty() {
        Some(Path::new(&settings.switch2_keys_path))
    } else if !settings.keys_path.is_empty() {
        Some(Path::new(&settings.keys_path))
    } else {
        None
    };
    let custom_tk = if is_switch2 && !settings.switch2_title_keys_path.is_empty() {
        Some(Path::new(&settings.switch2_title_keys_path))
    } else {
        None
    };
    let (prod_opt, tk_opt) = discover_key_files_ext(custom, custom_tk, &settings.emulator_directories, is_switch2);
    if let Some(prod) = prod_opt {
        let tk = custom_tk.map(|p| p.to_path_buf()).filter(|p| p.is_file()).or(tk_opt);
        if let Ok(ks) = SwitchKeySet::load_from_files(&prod, tk.as_deref()) {
            return ks;
        }
    }
    SwitchKeySet::default()
}

pub fn resolve_3ds_keys(settings: &AppSettings) -> ThreeDsKeySet {
    let custom = (!settings.keys_path3ds.is_empty()).then(|| Path::new(&settings.keys_path3ds));
    let (aes_or_b9, seeddb) = discover_3ds_key_files(custom);
    ThreeDsKeySet::load(aes_or_b9.as_deref(), seeddb.as_deref())
}

/// Zero-copy streaming `VirtualStorage` overlaying a patched prefix (e.g. `0xC00` NCA header)
/// onto the untouched tail of an underlying storage so multi-GB NCAs never allocate RAM.
struct PrefixOverlayStorage {
    prefix: Vec<u8>,
    tail: SubStorage,
}

impl PrefixOverlayStorage {
    fn new(prefix: Vec<u8>, base: Arc<dyn VirtualStorage>) -> Self {
        let plen = prefix.len() as u64;
        let tail_len = base.size().saturating_sub(plen);
        Self {
            prefix,
            tail: SubStorage::new(base, plen, tail_len),
        }
    }
}

impl VirtualStorage for PrefixOverlayStorage {
    fn size(&self) -> u64 {
        (self.prefix.len() as u64).saturating_add(self.tail.size())
    }

    fn read_at(&self, offset: u64, buf: &mut [u8]) -> Result<usize> {
        let total = self.size();
        if offset >= total || buf.is_empty() {
            return Ok(0);
        }
        let plen = self.prefix.len() as u64;
        let mut written = 0usize;
        let mut cur = offset;
        if cur < plen {
            let start = cur as usize;
            let take = (self.prefix.len() - start).min(buf.len());
            buf[..take].copy_from_slice(&self.prefix[start..start + take]);
            written += take;
            cur += take as u64;
        }
        while written < buf.len() && cur < total {
            let n = self.tail.read_at(cur - plen, &mut buf[written..])?;
            if n == 0 {
                break;
            }
            written += n;
            cur += n as u64;
        }
        Ok(written)
    }
}

fn is_switch_container_file(p: &Path) -> bool {
    p.is_file()
        && p.extension()
            .and_then(|e| e.to_str())
            .map(|s| matches!(s.to_ascii_lowercase().as_str(), "nsp" | "nsz" | "xci" | "xcz"))
            .unwrap_or(false)
}

/// Scores a Switch container to identify the true Base application container:
/// higher score = stronger Base match (Application CNMT / non-BKTR Program NCA > heuristic > Update/DLC).
fn score_switch_base_candidate(path: &Path, keys: &SwitchKeySet) -> (i32, u64) {
    let size = fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    if keys.is_valid() {
        if let Ok(fst) = FileStorage::open(path) {
            let st: Arc<dyn VirtualStorage> = Arc::new(fst);
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
            let entries: Vec<(String, Arc<dyn VirtualStorage>)> = if ext == "xci" || ext == "xcz" {
                OpenedXci::open(st)
                    .ok()
                    .and_then(|x| {
                        let sec = x.secure_hfs0.as_ref()?;
                        Some(sec.entries.iter().map(|e| (e.name.clone(), sec.open_entry(x.storage.clone(), e))).collect())
                    })
                    .unwrap_or_default()
            } else {
                Pfs0Header::parse(st.as_ref())
                    .ok()
                    .map(|p| p.entries.iter().map(|e| (e.name.clone(), p.open_entry(st.clone(), e))).collect())
                    .unwrap_or_default()
            };
            let eff_keys = crate::hac::ticket::harvest_tickets_into_keys(&entries, keys);
            let mut has_app_cnmt = false;
            let mut has_patch_cnmt = false;
            let mut has_dlc_cnmt = false;
            let mut has_base_prog = false;
            let mut has_bktr_prog = false;
            for (name, est) in &entries {
                let low = name.to_ascii_lowercase();
                if low.ends_with(".nca") {
                    if let Ok(nca) = OpenedNca::open(est.clone(), &eff_keys) {
                        match nca.header.content_type {
                            NcaContentType::Meta => {
                                if let Ok(cnmt) = nca.read_cnmt() {
                                    match cnmt.meta_type {
                                        CNMT_TYPE_APPLICATION => has_app_cnmt = true,
                                        CNMT_TYPE_PATCH => has_patch_cnmt = true,
                                        CNMT_TYPE_ADD_ON_CONTENT => has_dlc_cnmt = true,
                                        _ => {}
                                    }
                                }
                            }
                            NcaContentType::Program => {
                                if nca.header.fs_headers.iter().any(|fh| fh.is_bktr()) {
                                    has_bktr_prog = true;
                                } else {
                                    has_base_prog = true;
                                }
                            }
                            _ => {}
                        }
                    }
                } else if low.ends_with(".ncz") {
                    if let Ok(hdr_bytes) = est.read_vec(0, 0x4000) {
                        let mem: Arc<dyn VirtualStorage> = Arc::new(crate::hac::storage::MemoryStorage::new(hdr_bytes));
                        if let Ok(hdr) = crate::hac::nca::NcaHeader::parse_from_storage(mem.as_ref(), &eff_keys) {
                            if hdr.content_type == NcaContentType::Program {
                                if hdr.fs_headers.iter().any(|fh| fh.is_bktr()) {
                                    has_bktr_prog = true;
                                } else {
                                    has_base_prog = true;
                                }
                            }
                        }
                    }
                }
            }
            if has_app_cnmt || has_base_prog {
                return (100, size);
            }
            if has_patch_cnmt || has_bktr_prog {
                return (10, size);
            }
            if has_dlc_cnmt {
                return (0, size);
            }
        }
    }
    let fname = path.file_name().and_then(|n| n.to_str()).unwrap_or("").to_ascii_lowercase();
    let score = if fname.contains("[dlc]") || fname.contains("dlc") {
        5
    } else if fname.contains("[upd]") || fname.contains("update") || fname.contains("patch") || fname.contains("800]") {
        20
    } else {
        50
    };
    (score, size)
}

/// Scans `input_paths` regardless of order to find `(base_container, other_files, mod_dirs)`.
fn detect_switch_base_and_extras(
    input_paths: &[String],
    keys: &SwitchKeySet,
) -> Option<(PathBuf, Vec<PathBuf>, Vec<PathBuf>)> {
    let mut containers = Vec::new();
    let mut other_files = Vec::new();
    let mut mod_dirs = Vec::new();
    for raw in input_paths {
        let p = PathBuf::from(raw);
        if p.is_dir() {
            mod_dirs.push(p);
        } else if is_switch_container_file(&p) {
            containers.push(p);
        } else if p.is_file() {
            other_files.push(p);
        }
    }
    if containers.is_empty() {
        return None;
    }
    let best_idx = if containers.len() == 1 {
        0
    } else {
        containers
            .iter()
            .enumerate()
            .max_by_key(|(_, p)| score_switch_base_candidate(p, keys))
            .map(|(i, _)| i)
            .unwrap_or(0)
    };
    let base = containers.remove(best_idx);
    let mut extras = containers;
    extras.extend(other_files);
    Some((base, extras, mod_dirs))
}

#[derive(Clone, Default)]
pub struct TaskControl {
    pub paused: Arc<AtomicBool>,
    pub cancelled: Arc<AtomicBool>,
}

impl TaskControl {
    pub fn check(&self) -> Result<()> {
        while self.paused.load(Ordering::Relaxed) {
            if self.cancelled.load(Ordering::Relaxed) {
                return Err(anyhow!("Task cancelled by user"));
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        if self.cancelled.load(Ordering::Relaxed) {
            return Err(anyhow!("Task cancelled by user"));
        }
        Ok(())
    }
}

struct TempOutputGuard {
    paths: Vec<PathBuf>,
    armed: bool,
}

impl TempOutputGuard {
    fn new() -> Self {
        Self {
            paths: Vec::new(),
            armed: true,
        }
    }

    fn track(&mut self, path: PathBuf) {
        if !self.paths.contains(&path) {
            self.paths.push(path);
        }
    }

    fn disarm(&mut self) {
        self.armed = false;
    }
}

impl Drop for TempOutputGuard {
    fn drop(&mut self) {
        if !self.armed {
            return;
        }
        for p in self.paths.iter().rev() {
            if p.is_dir() {
                let _ = fs::remove_dir_all(p);
            } else if p.exists() {
                let _ = fs::remove_file(p);
            }
        }
    }
}

pub fn parse_nro_aset(nro_path: &Path) -> (Option<Vec<u8>>, Option<Vec<u8>>, u64) {
    use std::io::{Read, Seek, SeekFrom};
    let mut sha_tid = 0x0500_1000_0000_0000u64;
    if let Ok(mut f) = File::open(nro_path) {
        let mut h = Sha256::new();
        let mut buf = [0u8; 65536];
        let mut total = 0usize;
        while total < 1024 * 1024 {
            match f.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    h.update(&buf[..n]);
                    total += n;
                }
                Err(_) => break,
            }
        }
        let d = h.finalize();
        let raw = u64::from_le_bytes([d[0], d[1], d[2], d[3], d[4], d[5], d[6], d[7]]);
        sha_tid = 0x0500_0000_0000_0000 | (raw & 0x00FF_FFFF_FFFF_F000);

        if f.seek(SeekFrom::Start(0x10)).is_ok() {
            let mut hdr = [0u8; 16];
            if f.read_exact(&mut hdr).is_ok() && &hdr[0..4] == b"NRO0" {
                let nro_size = u32::from_le_bytes([hdr[8], hdr[9], hdr[10], hdr[11]]) as u64;
                if f.seek(SeekFrom::Start(nro_size)).is_ok() {
                    let mut aset = [0u8; 0x38];
                    if f.read_exact(&mut aset).is_ok() && &aset[0..4] == b"ASET" {
                        let icon_off = u64::from_le_bytes(aset[8..16].try_into().unwrap_or([0; 8]));
                        let icon_sz = u64::from_le_bytes(aset[16..24].try_into().unwrap_or([0; 8]));
                        let nacp_off = u64::from_le_bytes(aset[24..32].try_into().unwrap_or([0; 8]));
                        let nacp_sz = u64::from_le_bytes(aset[32..40].try_into().unwrap_or([0; 8]));
                        let icon = if icon_sz > 0 && icon_sz <= 4 * 1024 * 1024 && f.seek(SeekFrom::Start(nro_size + icon_off)).is_ok() {
                            let mut b = vec![0u8; icon_sz as usize];
                            f.read_exact(&mut b).ok().map(|_| b)
                        } else { None };
                        let nacp = if nacp_sz >= 0x4000 && nacp_sz <= 0x8000 && f.seek(SeekFrom::Start(nro_size + nacp_off)).is_ok() {
                            let mut b = vec![0u8; nacp_sz as usize];
                            f.read_exact(&mut b).ok().map(|_| b)
                        } else { None };
                        return (icon, nacp, sha_tid);
                    }
                }
            }
        }
    }
    (None, None, sha_tid)
}

fn task_wants_control_patch(task: &ProcessingTask) -> bool {
    task.rename_control
        || !task.custom_icon_path.trim().is_empty()
        || !task.badge_preset.trim().is_empty()
        || !task.badge_text.trim().is_empty()
        || !task.audio_path.trim().is_empty()
        || !task.mod_name_romfs.trim().is_empty()
        || !task.mod_name_exefs.trim().is_empty()
}

fn fold_mod_badges(badge_preset: &str, mod_name_romfs: &str, mod_name_exefs: &str) -> Option<String> {
    let mut tokens: Vec<String> = badge_preset
        .split([',', ';'])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .collect();
    if !mod_name_romfs.trim().is_empty() && !tokens.iter().any(|t| t.eq_ignore_ascii_case("MOD")) {
        tokens.push("MOD".to_string());
    }
    if !mod_name_exefs.trim().is_empty() {
        let ex_tok = if mod_name_exefs.to_ascii_lowercase().contains("60") { "60FPS" } else { "EXEFS" };
        if !tokens.iter().any(|t| t.eq_ignore_ascii_case(ex_tok)) {
            tokens.push(ex_tok.to_string());
        }
    }
    (!tokens.is_empty()).then(|| tokens.join(","))
}

pub fn apply_switch_task_control_patch(
    container_path: &Path,
    task: &ProcessingTask,
    keys: &SwitchKeySet,
) -> Result<()> {
    let icon_bytes = if !task.custom_icon_path.trim().is_empty() {
        fs::read(task.custom_icon_path.trim()).ok()
    } else {
        None
    };
    let en = (!task.title_en.trim().is_empty()).then_some(task.title_en.trim());
    let ru = (!task.title_ru.trim().is_empty()).then_some(task.title_ru.trim());
    let pub_s = (!task.publisher.trim().is_empty()).then_some(task.publisher.trim());
    let bp = (!task.badge_preset.trim().is_empty()).then_some(task.badge_preset.trim());
    let bt = (!task.badge_text.trim().is_empty()).then_some(task.badge_text.trim());
    let mr = task.mod_name_romfs.trim();
    let me = task.mod_name_exefs.trim();
    if en.is_none()
        && ru.is_none()
        && pub_s.is_none()
        && icon_bytes.is_none()
        && bp.is_none()
        && bt.is_none()
        && mr.is_empty()
        && me.is_empty()
    {
        return Ok(());
    }
    crate::hacpack::patch_container_control_with_mods(
        container_path,
        container_path,
        en,
        ru,
        pub_s,
        icon_bytes.as_deref(),
        bp,
        bt,
        mr,
        me,
        keys,
    )
}

pub fn execute_task(
    task: &ProcessingTask,
    settings: &AppSettings,
    on_progress: &dyn Fn(f32, &str),
) -> Result<(u64, String)> {
    execute_task_with_control(task, settings, &TaskControl::default(), on_progress)
}

pub fn execute_task_with_control(
    task: &ProcessingTask,
    settings: &AppSettings,
    ctl: &TaskControl,
    on_progress: &dyn Fn(f32, &str),
) -> Result<(u64, String)> {
    ctl.check()?;
    let op = task.operation.to_ascii_lowercase();
    let plat = task.platform.to_ascii_lowercase();
    let primary_in = task
        .input_paths
        .first()
        .ok_or_else(|| anyhow!("Task has no input paths"))?;
    let in_path = Path::new(primary_in);
    let tgt_low = task.target_format.trim().to_ascii_lowercase();
    let wants_3ds_bundle = plat == "3ds"
        && op != "unpack"
        && op != "verify"
        && (is_3ds_bundle_extension(&tgt_low)
            || ((op == "multi" || op == "update") && task.input_paths.len() >= 2 && !settings.hard_patch3ds));
    let normalized_final_out: PathBuf = if wants_3ds_bundle {
        let b_ext = if is_3ds_bundle_extension(&tgt_low) {
            tgt_low.as_str()
        } else {
            "bcci"
        };
        let raw_p = PathBuf::from(&task.output_path);
        if raw_p
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case(b_ext))
            .unwrap_or(false)
        {
            raw_p
        } else {
            raw_p.with_extension(b_ext)
        }
    } else {
        PathBuf::from(&task.output_path)
    };
    let final_out_path = normalized_final_out.as_path();
    let dual_exts: Option<(&str, &str)> = match tgt_low.as_str() {
        "nsp + nsz" => Some(("nsp", "nsz")),
        "xci + xcz" => Some(("xci", "xcz")),
        "3ds + cia" => Some(("3ds", "cia")),
        "3ds + zcci" => Some(("3ds", "zcci")),
        _ => None,
    };
    let needs_temp_swap = op != "verify"
        && op != "unpack"
        && task.input_paths.iter().map(Path::new).any(|cand| {
            cand.is_file()
                && if let Some((ext1, ext2)) = dual_exts {
                    let p1 = final_out_path.with_extension(ext1);
                    let p2 = final_out_path.with_extension(ext2);
                    crate::storage::same_disk_path(cand, &p1)
                        || crate::storage::same_disk_path(cand, &p2)
                        || crate::storage::same_disk_path(cand, final_out_path)
                } else {
                    crate::storage::same_disk_path(cand, final_out_path)
                }
        });
    let nonce = rand::random::<u32>();
    let temp_swap_path = needs_temp_swap.then(|| {
        let stem = final_out_path
            .file_stem()
            .and_then(|s| s.to_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("storm_out");
        let ext = final_out_path.extension().and_then(|e| e.to_str()).unwrap_or("bin");
        final_out_path.with_file_name(format!("{stem}.storm_work_{nonce}.{ext}"))
    });
    let out_path: &Path = temp_swap_path.as_deref().unwrap_or(final_out_path);

    let mut out_guard = TempOutputGuard::new();
    if op != "verify" && op != "unpack" {
        if let Some((ext1, ext2)) = dual_exts {
            out_guard.track(out_path.with_extension(ext1));
            out_guard.track(out_path.with_extension(ext2));
        } else if let Some(ref swp) = temp_swap_path {
            out_guard.track(swp.clone());
        } else if !final_out_path.exists() {
            out_guard.track(final_out_path.to_path_buf());
        }
    }

    if let Some(p) = out_path.parent() {
        if !p.as_os_str().is_empty() {
            let _ = fs::create_dir_all(p);
        }
    }

    let mut log = String::new();
    let on_prog_ctl = |pct: f32, msg: &str| {
        on_progress(pct, msg);
    };

    let has_switch_container = task.input_paths.iter().any(|p| is_switch_container_file(Path::new(p)));
    let work_res: Result<()> = (|| {
    ctl.check()?;
    if plat == "3ds" {
        execute_3ds_task(task, settings, ctl, in_path, out_path, &mut log, &on_prog_ctl)?;
    } else if plat == "switch2"
        || in_path.extension().and_then(|e| e.to_str()).map(|s| s.eq_ignore_ascii_case("nup")).unwrap_or(false)
        || (!has_switch_container && is_dump_directory(in_path))
    {
        let keys = resolve_switch_keys(settings, true);
        execute_switch2_task(task, settings, ctl, &keys, in_path, out_path, &mut log, &on_prog_ctl)?;
    } else {
        let mut append = |msg: &str| {
            if !log.is_empty() { log.push('\n'); }
            log.push_str(msg);
            on_progress(50.0, &log);
        };
        let keys = resolve_switch_keys(settings, false);
        match op.as_str() {
            "verify" => {
                on_progress(10.0, "Verifying Switch container integrity...");
                let (ok, report) = verify_switch_container_with_control(in_path, &keys, ctl)?;
                log.push_str(&report);
                if !ok {
                    return Err(anyhow!("Verification failed:\n{report}"));
                }
            }
            "unpack" => {
                append(&format!("Unpacking {} -> {}", in_path.display(), out_path.display()));
                let count = unpack_switch_container_with_control(in_path, out_path, &keys, ctl)?;
                append(&format!("Extracted {count} entries successfully."));
            }
            "homebrew" => {
                append("Building NRO->NSP forwarder natively...");
                let (nro_icon, nro_nacp, derived_tid) = parse_nro_aset(in_path);
                let tid = u64::from_str_radix(task.title_id.trim_start_matches("0x"), 16)
                    .ok()
                    .filter(|&v| v != 0)
                    .unwrap_or(derived_tid);
                let mut title_en = if task.title_en.is_empty() { task.name.clone() } else { task.title_en.clone() };
                let mut publisher = if task.publisher.is_empty() { "STORM TEAM".to_string() } else { task.publisher.clone() };
                if let Some(ref nb) = nro_nacp {
                    if let Ok(info) = crate::hac::nacp::NacpInfo::parse(nb) {
                        if task.title_en.is_empty() && !info.primary_title().is_empty() {
                            title_en = info.primary_title().to_string();
                        }
                        if task.publisher.is_empty() {
                            if let Some(p) = info.publishers.iter().find(|x| !x.is_empty()) {
                                publisher = p.clone();
                            }
                        }
                    }
                }
                let fwd_dir = find_forwarder_dir();
                pack_nro_forwarder(
                    &format!("/switch/{}", in_path.file_name().unwrap_or_default().to_string_lossy()),
                    tid,
                    &title_en,
                    (!task.title_ru.is_empty()).then_some(task.title_ru.as_str()),
                    &publisher,
                    nro_icon,
                    settings.key_generation.clamp(1, 32) as u8,
                    &fwd_dir,
                    out_path,
                    &keys,
                )?;
                // Wire settings.sdmc_archive_folder: package companion SDMC staging zip if extra dirs/overlays provided
                let sdmc_extras: Vec<PathBuf> = task.input_paths.iter().skip(1).map(PathBuf::from).filter(|p| p.is_dir()).collect();
                if !sdmc_extras.is_empty() || !settings.sdmc_archive_folder.trim().is_empty() {
                    let sdmc_base = if !settings.sdmc_archive_folder.trim().is_empty() {
                        PathBuf::from(settings.sdmc_archive_folder.trim())
                    } else {
                        final_out_path.parent().filter(|p| !p.as_os_str().is_empty()).map(|p| p.to_path_buf()).unwrap_or_else(std::env::temp_dir)
                    };
                    let _ = fs::create_dir_all(&sdmc_base);
                    let stem = out_path.file_stem().and_then(|s| s.to_str()).unwrap_or("homebrew");
                    let zip_p = sdmc_base.join(format!("{stem}_[SDMC].zip"));
                    if let Ok(zf) = File::create(&zip_p) {
                        let mut zw = zip::ZipWriter::new(zf);
                        let zopt = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
                        if in_path.is_file() {
                            let nro_name = in_path.file_name().unwrap_or_default().to_string_lossy();
                            let _ = zw.start_file(format!("switch/{nro_name}"), zopt);
                            if let Ok(mut rf) = File::open(in_path) {
                                let _ = std::io::copy(&mut rf, &mut zw);
                            }
                        }
                        for d in &sdmc_extras {
                            for e in walkdir::WalkDir::new(d).into_iter().filter_map(|x| x.ok()) {
                                ctl.check()?;
                                if !e.file_type().is_file() { continue; }
                                if let Ok(rel) = e.path().strip_prefix(d) {
                                    let entry_name = rel.to_string_lossy().replace('\\', "/");
                                    if zw.start_file(entry_name, zopt).is_ok() {
                                        if let Ok(mut rf) = File::open(e.path()) {
                                            let _ = std::io::copy(&mut rf, &mut zw);
                                        }
                                    }
                                }
                            }
                        }
                        let _ = zw.finish();
                        append(&format!("Created SDMC archive: {}", zip_p.display()));
                    }
                }
                append("Forwarder NSP built successfully.");
            }
            "convert" | "pack" | "update" | "multi" => {
                let tgt = task.target_format.to_ascii_lowercase();
                let resolved_inputs = detect_switch_base_and_extras(&task.input_paths, &keys);
                let active_in: PathBuf = resolved_inputs
                    .as_ref()
                    .map(|(b, _, _)| b.clone())
                    .unwrap_or_else(|| in_path.to_path_buf());
                let in_ext = active_in.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
                let effective_mode = if !task.build_mode.trim().is_empty() {
                    task.build_mode.trim().to_ascii_lowercase()
                } else {
                    settings.multi_content_build_mode.trim().to_ascii_lowercase()
                };
                let cores = settings.used_cores.max(0) as u32;
                let has_mods = task.input_paths.iter().any(|p| Path::new(p).is_dir());
                let want_hp_features = settings.auto_inject_60fps_patches || !settings.keep_languages.is_empty();
                on_progress(10.0, &format!("Processing {in_ext} -> {tgt} (mode={effective_mode}, cores={cores})"));

                let use_hardpatch = resolved_inputs.is_some()
                    && (effective_mode == "hardpatch"
                        || (effective_mode == "smart" && ((op == "update" || op == "multi" || op == "pack") && has_mods && task.input_paths.len() >= 2))
                        || (effective_mode == "smart" && want_hp_features && matches!(in_ext.as_str(), "nsp" | "nsz" | "xci" | "xcz")));
                let use_multicontent = !use_hardpatch
                    && (effective_mode == "multicontent" || op == "multi" || op == "update")
                    && task.input_paths.len() >= 2
                    && task.input_paths.iter().all(|p| Path::new(p).is_file());

                if use_hardpatch {
                    let (base_p, upd_files, mod_dirs) = resolved_inputs.unwrap();
                    crate::hacpack::hard_patch_game_ext(
                        &base_p,
                        &upd_files,
                        &mod_dirs,
                        out_path,
                        &tgt,
                        &crate::hacpack::HardPatchOptions {
                            optimize_mods: settings.optimize_mod_assets,
                            auto_inject_60fps: settings.auto_inject_60fps_patches,
                            keep_languages: &settings.keep_languages,
                            strip_titlerights: settings.remove_titlerights,
                            rsv_cap: settings.enable_rsv_cap.then_some(settings.rsv_cap as u32),
                            compress_level: settings.compression_level,
                            block_compression: !settings.solid_compression,
                            block_size_mb: 1,
                            threads: cores,
                            patch_search_dirs: &[],
                        },
                        &keys,
                        None,
                    )?;
                    if task_wants_control_patch(task) {
                        ctl.check()?;
                        apply_switch_task_control_patch(out_path, task, &keys)?;
                        append("Applied custom internal title/icon/badge to HardPatch output.");
                    }
                    append(&format!("HardPatch ({effective_mode}) rebuilt container with streaming NCA packer."));
                } else if use_multicontent {
                    let inputs: Vec<PathBuf> = task.input_paths.iter().map(PathBuf::from).collect();
                    let cnt = bundle_multi_content_switch_with_control(&inputs, out_path, &tgt, settings, &keys, Some(task), ctl)?;
                    append(&format!("Bundled {cnt} entries into {} (mode={effective_mode}, delta_strip={}, rsv_cap={}).", tgt.to_ascii_uppercase(), settings.remove_delta_nca, settings.enable_rsv_cap));
                } else if matches!(tgt.as_str(), "nsp" | "xci" | "nsz" | "xcz") && in_ext == tgt && op == "pack" && (task_wants_control_patch(task) || !task.title_en.is_empty() || !task.title_ru.is_empty() || !task.publisher.is_empty()) {
                    let icon_bytes = (!task.custom_icon_path.trim().is_empty()).then(|| fs::read(task.custom_icon_path.trim()).ok()).flatten();
                    crate::hacpack::patch_container_control_with_mods(
                        &active_in,
                        out_path,
                        (!task.title_en.is_empty()).then_some(task.title_en.as_str()),
                        (!task.title_ru.is_empty()).then_some(task.title_ru.as_str()),
                        (!task.publisher.is_empty()).then_some(task.publisher.as_str()),
                        icon_bytes.as_deref(),
                        (!task.badge_preset.trim().is_empty()).then_some(task.badge_preset.trim()),
                        (!task.badge_text.trim().is_empty()).then_some(task.badge_text.trim()),
                        task.mod_name_romfs.trim(),
                        task.mod_name_exefs.trim(),
                        &keys,
                    )?;
                    append("Updated Control NCA (NACP/icon/badge/mods) and Meta CNMT in-place without recompressing Program NCA.");
                } else if tgt == "nsp + nsz" || tgt == "xci + xcz" {
                    let is_xci = tgt.starts_with("xci");
                    let raw_out = out_path.with_extension(if is_xci { "xci" } else { "nsp" });
                    let comp_out = out_path.with_extension(if is_xci { "xcz" } else { "nsz" });
                    let level = settings.compression_level.clamp(1, 22);
                    ctl.check()?;
                    if in_ext == "nsz" || in_ext == "xcz" {
                        decompress_nsz_or_xcz_to_container(&active_in, &raw_out, is_xci, None)?;
                    } else {
                        convert_nsp_xci_direct(&active_in, &raw_out, is_xci, settings, &keys, Some(ctl))?;
                    }
                    ctl.check()?;
                    if task_wants_control_patch(task) {
                        apply_switch_task_control_patch(&raw_out, task, &keys)?;
                        append("Applied custom internal title/icon/badge before compression.");
                    }
                    ctl.check()?;
                    compress_container_to_nsz_or_xcz_ext(&raw_out, &comp_out, &keys, is_xci, level, !settings.solid_compression, 1, cores, true, None)?;
                    append(&format!("Dual output created: {} and {}", raw_out.display(), comp_out.display()));
                } else if tgt == "nsz" || tgt == "xcz" {
                    let level = settings.compression_level.clamp(1, 22);
                    let block = !settings.solid_compression;
                    let want_patch = task_wants_control_patch(task);
                    let want_transform = settings.remove_titlerights
                        || settings.enable_rsv_cap
                        || settings.remove_delta_nca;
                    if in_ext == "nsz" || in_ext == "xcz" || want_patch || want_transform {
                        let tmp = out_path.with_extension(if tgt == "xcz" { "xci.tmp" } else { "nsp.tmp" });
                        let mut stage_guard = TempOutputGuard::new();
                        stage_guard.track(tmp.clone());
                        ctl.check()?;
                        if in_ext == "nsz" || in_ext == "xcz" {
                            decompress_nsz_or_xcz_to_container(&active_in, &tmp, tgt == "xcz", None)?;
                            if want_transform {
                                let tmp2 = out_path.with_extension(if tgt == "xcz" { "xci.tr.tmp" } else { "nsp.tr.tmp" });
                                stage_guard.track(tmp2.clone());
                                convert_nsp_xci_direct(&tmp, &tmp2, tgt == "xcz", settings, &keys, Some(ctl))?;
                                crate::storage::replace_file_atomically(&tmp2, &tmp)?;
                            }
                        } else {
                            convert_nsp_xci_direct(&active_in, &tmp, tgt == "xcz", settings, &keys, Some(ctl))?;
                        }
                        ctl.check()?;
                        if want_patch {
                            apply_switch_task_control_patch(&tmp, task, &keys)?;
                            append("Applied custom internal title/icon/badge into Control NCA before NSZ/XCZ compression.");
                        }
                        ctl.check()?;
                        compress_container_to_nsz_or_xcz_ext(&tmp, out_path, &keys, tgt == "xcz", level, block, 1, cores, true, None)?;
                    } else {
                        ctl.check()?;
                        compress_container_to_nsz_or_xcz_ext(&active_in, out_path, &keys, tgt == "xcz", level, block, 1, cores, true, None)?;
                    }
                    append(&format!("Compressed to {} (level={level}, block={block}, threads={cores}).", tgt.to_ascii_uppercase()));
                } else if tgt == "nsp" || tgt == "xci" {
                    let want_transform = settings.remove_titlerights
                        || settings.enable_rsv_cap
                        || settings.remove_delta_nca;
                    ctl.check()?;
                    if in_ext == "nsz" || in_ext == "xcz" {
                        if want_transform {
                            let tmp = out_path.with_extension(if tgt == "xci" { "xci.dec.tmp" } else { "nsp.dec.tmp" });
                            let mut stage_guard = TempOutputGuard::new();
                            stage_guard.track(tmp.clone());
                            decompress_nsz_or_xcz_to_container(&active_in, &tmp, tgt == "xci", None)?;
                            convert_nsp_xci_direct(&tmp, out_path, tgt == "xci", settings, &keys, Some(ctl))?;
                        } else {
                            decompress_nsz_or_xcz_to_container(&active_in, out_path, tgt == "xci", None)?;
                        }
                        append(&format!("Decompressed to {}.", tgt.to_ascii_uppercase()));
                    } else if in_ext == "xci" && tgt == "xci" && settings.trim_xci && !want_transform {
                        let saved = trim_xci_file(&active_in, out_path)?;
                        append(&format!("Trimmed XCI (saved {saved} bytes)."));
                    } else {
                        convert_nsp_xci_direct(&active_in, out_path, tgt == "xci", settings, &keys, Some(ctl))?;
                        append(&format!("Converted {in_ext} -> {tgt}."));
                    }
                    ctl.check()?;
                    if task_wants_control_patch(task) {
                        apply_switch_task_control_patch(out_path, task, &keys)?;
                        append("Applied custom internal title/icon/badge to output.");
                    }
                } else if tgt == "nup" {
                    let tid = u64::from_str_radix(task.title_id.trim_start_matches("0x"), 16).unwrap_or(0);
                    ctl.check()?;
                    if in_path.is_dir() {
                        pack_directory_to_nup(in_path, out_path, tid, 0, &task.name, &task.publisher, "1.0.0", None, settings.compression_level.clamp(1, 19))?;
                        append("Packed directory into Switch 2 NUP v1.0.");
                    } else if matches!(in_ext.as_str(), "nsp" | "nsz" | "xci" | "xcz") {
                        let tmp_dir = std::env::temp_dir().join(format!("STORM_TMP_NUP_{}", rand::random::<u32>()));
                        let mut stage_guard = TempOutputGuard::new();
                        stage_guard.track(tmp_dir.clone());
                        fs::create_dir_all(&tmp_dir)?;
                        let _ = unpack_switch_container_with_control(in_path, &tmp_dir, &keys, ctl)?;
                        ctl.check()?;
                        pack_directory_to_nup(&tmp_dir, out_path, tid, 0, &task.name, &task.publisher, "1.0.0", None, settings.compression_level.clamp(1, 19))?;
                        append("Converted Switch container into Switch 2 NUP v1.0.");
                    } else {
                        return Err(anyhow!("Unsupported input for NUP target: {in_ext}"));
                    }
                } else {
                    return Err(anyhow!("Unsupported target format: {tgt}"));
                }
            }
            _ => return Err(anyhow!("Unknown operation: {op}")),
        }
    }
    Ok(())
    })();

    work_res?;
    ctl.check()?;

    if needs_temp_swap {
        if let Some((ext1, ext2)) = dual_exts {
            for ext in [ext1, ext2] {
                let stage_p = out_path.with_extension(ext);
                let final_p = final_out_path.with_extension(ext);
                if stage_p.exists() {
                    crate::storage::replace_file_atomically(&stage_p, &final_p)?;
                }
            }
        } else if let Some(ref swp) = temp_swap_path {
            if swp.exists() {
                crate::storage::replace_file_atomically(swp, final_out_path)?;
            }
        }
    }
    out_guard.disarm();

    // Run FAT32 split strictly AFTER atomic rename to final_out_path (P1-010)
    if plat != "3ds"
        && matches!(op.as_str(), "convert" | "pack" | "update" | "multi")
        && settings.split_fat32
        && final_out_path.is_file()
    {
        ctl.check()?;
        let parts = split_fat32(
            final_out_path,
            &final_out_path.with_extension("split"),
            tgt_low == "xci" || tgt_low == "xcz",
        )?;
        if parts.len() > 1 {
            if !log.is_empty() {
                log.push('\n');
            }
            log.push_str(&format!("FAT32 split into {} parts.", parts.len()));
        }
    }

    let out_size = if let Some((ext1, ext2)) = dual_exts {
        let p1 = final_out_path.with_extension(ext1);
        let p2 = final_out_path.with_extension(ext2);
        fs::metadata(&p1).map(|m| m.len()).unwrap_or(0)
            + fs::metadata(&p2).map(|m| m.len()).unwrap_or(0)
    } else if final_out_path.is_file() {
        fs::metadata(final_out_path)?.len()
    } else if final_out_path.is_dir() {
        dir_size(final_out_path)
    } else {
        0
    };

    if task.delete_source && out_size > 0 {
        let protected: Vec<PathBuf> = if let Some((ext1, ext2)) = dual_exts {
            vec![final_out_path.with_extension(ext1), final_out_path.with_extension(ext2)]
        } else {
            vec![final_out_path.to_path_buf()]
        };
        let (deleted_cnt, skipped_cnt) = delete_task_sources_excluding(&task.input_paths, &protected);
        if deleted_cnt > 0 {
            log.push_str(&format!("\nDeleted {deleted_cnt} source file(s) after verified completion."));
        }
        if skipped_cnt > 0 {
            log.push_str(&format!("\nSkipped {skipped_cnt} source file(s) matching output path."));
        }
    }

    on_progress(100.0, &log);
    Ok((out_size, log))
}

fn execute_switch2_task(
    task: &ProcessingTask,
    settings: &AppSettings,
    ctl: &TaskControl,
    keys: &SwitchKeySet,
    in_path: &Path,
    out_path: &Path,
    log: &mut String,
    on_progress: &dyn Fn(f32, &str),
) -> Result<()> {
    ctl.check()?;
    let op = task.operation.to_ascii_lowercase();
    let in_ext = in_path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    if op == "verify" && in_ext == "nup" {
        let info = inspect_nup(in_path)?;
        log.push_str(&format!(
            "NUP v1.0: packages={}, files={}, toc_sha256_valid={}",
            info.packages.len(),
            info.files.len(),
            info.toc_hash_valid
        ));
        if !info.toc_hash_valid {
            return Err(anyhow!("NUP TOC SHA-256 mismatch!"));
        }
        return Ok(());
    }
    if op == "unpack" && in_ext == "nup" {
        let n = extract_nup(in_path, out_path)?;
        log.push_str(&format!("Extracted {n} files from NUP v1.0."));
        return Ok(());
    }
    let tid = u64::from_str_radix(task.title_id.trim_start_matches("0x"), 16).unwrap_or(0x0400_0000_0000_0000);
    if task.target_format.eq_ignore_ascii_case("nup") {
        let title_str = if task.title_en.is_empty() { &task.name } else { &task.title_en };
        if in_path.is_dir() {
            let info = pack_directory_to_nup(
                in_path, out_path, tid, 0, title_str, &task.publisher, "1.0.0", None, settings.compression_level.clamp(1, 19),
            )?;
            log.push_str(&format!("Packed NUP v1.0: {} files.", info.files.len()));
            return Ok(());
        } else if matches!(in_ext.as_str(), "nsp" | "nsz" | "xci" | "xcz") {
            let tmp_dir = std::env::temp_dir().join(format!("STORM_TMP_S2NUP_{}", rand::random::<u32>()));
            let mut stage_guard = TempOutputGuard::new();
            stage_guard.track(tmp_dir.clone());
            fs::create_dir_all(&tmp_dir)?;
            let _ = unpack_switch_container_with_control(in_path, &tmp_dir, keys, ctl)?;
            ctl.check()?;
            let info = pack_directory_to_nup(
                &tmp_dir, out_path, tid, 0, title_str, &task.publisher, "1.0.0", None, settings.compression_level.clamp(1, 19),
            )?;
            log.push_str(&format!("Converted {in_ext} -> NUP v1.0 ({} files).", info.files.len()));
            return Ok(());
        }
    }
    on_progress(15.0, "Compiling Switch 2 dump/NUP into NCA3 container...");
    ctl.check()?;
    let s2_resolved = detect_switch_base_and_extras(&task.input_paths, keys);
    if settings.switch2_auto_stitch_multi_content && task.input_paths.len() >= 2 && task.input_paths.iter().all(|p| Path::new(p).is_file()) {
        let inputs: Vec<PathBuf> = task.input_paths.iter().map(PathBuf::from).collect();
        let cnt = bundle_multi_content_switch_with_control(&inputs, out_path, &task.target_format.to_ascii_lowercase(), settings, keys, Some(task), ctl)?;
        log.push_str(&format!("Switch 2 auto-stitched {cnt} entries into container."));
    } else if settings.switch2_hard_patch_romfs && s2_resolved.is_some() {
        let (base_p, upd_files, mod_dirs) = s2_resolved.unwrap();
        crate::hacpack::hard_patch_game_ext(
            &base_p,
            &upd_files,
            &mod_dirs,
            out_path,
            &task.target_format.to_ascii_lowercase(),
            &crate::hacpack::HardPatchOptions {
                optimize_mods: settings.optimize_mod_assets,
                auto_inject_60fps: settings.auto_inject_60fps_patches,
                keep_languages: &settings.keep_languages,
                strip_titlerights: settings.switch2_strip_personalized_tickets,
                rsv_cap: settings.switch2_patch_min_required_os.then_some(268_435_656),
                compress_level: settings.switch2_compression_level.clamp(1, 22),
                block_compression: settings.switch2_block_compression,
                block_size_mb: settings.switch2_block_size_mb.max(1) as u32,
                threads: settings.switch2_threads.max(0) as u32,
                patch_search_dirs: &[],
            },
            keys,
            None,
        )?;
        if task_wants_control_patch(task) {
            ctl.check()?;
            apply_switch_task_control_patch(out_path, task, keys)?;
            log.push_str(" Applied custom control metadata to Switch 2 HardPatch output.");
        }
        log.push_str("Switch 2 HardPatch RomFS completed.");
    } else {
        let mods_dir = (!settings.switch2_mods_folder.trim().is_empty()).then(|| PathBuf::from(settings.switch2_mods_folder.trim()));
        let ver_info = compile_switch2_to_container(
            &Switch2CompileOptions {
                input_path: in_path.to_path_buf(),
                output_path: out_path.to_path_buf(),
                title_id: tid,
                title_en: if task.title_en.is_empty() { task.name.clone() } else { task.title_en.clone() },
                title_ru: (!task.title_ru.is_empty()).then(|| task.title_ru.clone()),
                publisher: task.publisher.clone(),
                display_version: if task.display_version.is_empty() { "1.0.0".into() } else { task.display_version.clone() },
                version_num: 0,
                key_generation: settings.key_generation.clamp(1, 32) as u8,
                output_format: task.target_format.to_ascii_lowercase(),
                compress_level: settings.switch2_compression_level.clamp(1, 22),
                patch_min_required_os: settings.switch2_patch_min_required_os,
                inject_dlc_unlocker: settings.switch2_dlc_unlocker,
                strip_personalized_tickets: settings.switch2_strip_personalized_tickets,
                normalize_npdm: true,
                block_compression: settings.switch2_block_compression,
                block_size_mb: settings.switch2_block_size_mb.max(1),
                threads: settings.switch2_threads.max(0),
                smart_shrink: settings.switch2_smart_shrink,
                zstd_romfs: settings.switch2_zstd_romfs,
                auto_inject_mods: settings.switch2_auto_inject_mods,
                mods_folder: mods_dir,
            },
            keys,
            None,
        );
        ver_info?;
        log.push_str("Switch 2 container compiled successfully.");
    }
    if settings.switch2_verify_integrity_after_build && out_path.is_file() {
        ctl.check()?;
        let ext = out_path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
        if matches!(ext.as_str(), "nsp" | "nsz" | "xci" | "xcz") {
            let (ok, rep) = verify_switch_container_with_control(out_path, keys, ctl)?;
            log.push_str(&format!("\nPost-build verify ok={ok}:\n{rep}"));
            if !ok {
                return Err(anyhow!("Switch 2 post-build verification failed:\n{rep}"));
            }
        }
    }
    Ok(())
}

fn execute_3ds_task(
    task: &ProcessingTask,
    settings: &AppSettings,
    ctl: &TaskControl,
    in_path: &Path,
    out_path: &Path,
    log: &mut String,
    on_progress: &dyn Fn(f32, &str),
) -> Result<()> {
    ctl.check()?;
    let op = task.operation.to_ascii_lowercase();
    let in_ext = in_path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let tgt = task.target_format.to_ascii_lowercase();

    if op == "verify" {
        if is_3ds_bundle_extension(&in_ext) {
            let tmp_v = std::env::temp_dir().join(format!("STORM_3DS_VRFY_{}", rand::random::<u32>()));
            let res = extract_3ds_bundle(in_path, &tmp_v);
            let _ = fs::remove_dir_all(&tmp_v);
            let (meta, files) = res?;
            let main_f = meta
                .get("mainfile")
                .map(|b| String::from_utf8_lossy(b).to_string())
                .unwrap_or_default();
            log.push_str(&format!(
                "3DS Bundle OK: format={}, entries={}, mainfile={}, has_titleinfo={}",
                in_ext.to_ascii_uppercase(),
                files.len(),
                main_f,
                meta.contains_key("titleinfo")
            ));
            return Ok(());
        }
        let info = inspect_3ds_file(in_path)?;
        log.push_str(&format!(
            "3DS OK: format={}, title_id={:016X}, title={}, encrypted={}, untrimmed={}",
            info.format, info.title_id, info.title_en, info.is_encrypted, info.is_untrimmed
        ));
        return Ok(());
    }

    if is_3ds_bundle_extension(&in_ext) && op == "unpack" {
        let (_, files) = extract_3ds_bundle(in_path, out_path)?;
        log.push_str(&format!("Extracted {} entries from 3DS bundle.", files.len()));
        return Ok(());
    }

    let ks = resolve_3ds_keys(settings);
    let apply_task_3ds_control = |target_file: &Path, log_buf: &mut String| -> Result<()> {
        if !task_wants_control_patch(task) {
            return Ok(());
        }
        let icon_bytes = (!task.custom_icon_path.trim().is_empty())
            .then(|| fs::read(task.custom_icon_path.trim()).ok())
            .flatten();
        let folded_badges = fold_mod_badges(&task.badge_preset, &task.mod_name_romfs, &task.mod_name_exefs);
        let _ = patch_ncch_smdh_in_place_ext(
            target_file,
            (!task.title_en.trim().is_empty()).then_some(task.title_en.trim()),
            (!task.title_ru.trim().is_empty()).then_some(task.title_ru.trim()),
            (!task.publisher.trim().is_empty()).then_some(task.publisher.trim()),
            icon_bytes.as_deref(),
            folded_badges.as_deref(),
            (!task.badge_text.trim().is_empty()).then_some(task.badge_text.trim()),
        )?;
        if !task.audio_path.trim().is_empty() {
            let wav = fs::read(task.audio_path.trim())?;
            patch_ncch_banner_audio_in_place(target_file, &wav)?;
        }
        log_buf.push_str("\nApplied custom 3DS SMDH/icon/audio metadata.");
        Ok(())
    };

    // Smart Azahar/STORM 3DS bundle creation (.bcci/.bcxi/.bcia) for both single and multi-input tasks
    let wants_bundle = is_3ds_bundle_extension(&tgt)
        || ((op == "multi" || op == "update") && task.input_paths.len() >= 2 && !settings.hard_patch3ds);
    if wants_bundle && op != "unpack" {
        let bundle_ext = if is_3ds_bundle_extension(&tgt) { tgt.as_str() } else { "bcci" };
        on_progress(20.0, &format!("Packing smart 3DS bundle ({})...", bundle_ext.to_ascii_uppercase()));
        let mut tmp_patched: Option<PathBuf> = None;
        let effective_main: PathBuf = if task_wants_control_patch(task) && in_path.is_file() {
            let p = std::env::temp_dir().join(format!(
                "STORM_3DS_BMAIN_{}.{}",
                rand::random::<u32>(),
                if in_ext.is_empty() { "cci" } else { in_ext.as_str() }
            ));
            fs::copy(in_path, &p)?;
            apply_task_3ds_control(&p, log)?;
            tmp_patched = Some(p.clone());
            p
        } else {
            in_path.to_path_buf()
        };
        let dep_bufs: Vec<PathBuf> = task
            .input_paths
            .iter()
            .skip(1)
            .map(PathBuf::from)
            .filter(|p| p.is_file())
            .collect();
        let dep_refs: Vec<&Path> = dep_bufs.iter().map(|p| p.as_path()).collect();
        let bundle_res = crate::n3ds::bundle::create_3ds_bundle_smart(
            out_path,
            &effective_main,
            &dep_refs,
            bundle_ext,
            settings.compression_level,
            &ks,
        );
        if let Some(tp) = tmp_patched {
            let _ = fs::remove_file(tp);
        }
        let cnt = bundle_res?;
        log.push_str(&format!(
            "Created smart 3DS {} bundle ({} Z3DS entries, titleinfo + maxframesize).",
            bundle_ext.to_ascii_uppercase(),
            cnt
        ));
        return Ok(());
    }

    if op == "pack" {
        let tmp = out_path.to_path_buf();
        let ks = resolve_3ds_keys(settings);
        // Stream 3DS decryption directly from in_path -> tmp (zero full-ROM RAM read; propagate errors)
        let _ = decrypt_3ds_container(in_path, &tmp, &ks)?;
        if task_wants_control_patch(task) || !task.title_en.is_empty() || !task.title_ru.is_empty() || !task.publisher.is_empty() {
            let icon_bytes = (!task.custom_icon_path.trim().is_empty())
                .then(|| fs::read(task.custom_icon_path.trim()).ok())
                .flatten();
            let folded_badges = fold_mod_badges(&task.badge_preset, &task.mod_name_romfs, &task.mod_name_exefs);
            let _ = patch_ncch_smdh_in_place_ext(
                &tmp,
                (!task.title_en.trim().is_empty()).then_some(task.title_en.trim()),
                (!task.title_ru.trim().is_empty()).then_some(task.title_ru.trim()),
                (!task.publisher.trim().is_empty()).then_some(task.publisher.trim()),
                icon_bytes.as_deref(),
                folded_badges.as_deref(),
                (!task.badge_text.trim().is_empty()).then_some(task.badge_text.trim()),
            )?;
            if !task.audio_path.trim().is_empty() {
                let wav = fs::read(task.audio_path.trim())?;
                patch_ncch_banner_audio_in_place(&tmp, &wav)?;
            }
        }
        log.push_str("3DS NCCH processed with extended SMDH/icon/badge/audio patching.");
        return Ok(());
    }

    if tgt == "3ds + cia" || tgt == "3ds + zcci" {
        ctl.check()?;
        let cci_out = out_path.with_extension("3ds");
        let saved = trim_3ds_rom(in_path, &cci_out).unwrap_or(0);
        if saved == 0 && !crate::storage::same_disk_path(in_path, &cci_out) {
            fs::copy(in_path, &cci_out)?;
        }
        ctl.check()?;
        apply_task_3ds_control(&cci_out, log)?;
        ctl.check()?;
        if tgt == "3ds + zcci" {
            let z_out = out_path.with_extension("zcci");
            compress_to_z3ds(&cci_out, &z_out, settings.compression_level.clamp(1, 22), None)?;
            log.push_str(&format!("Dual 3DS output: {} and {}", cci_out.display(), z_out.display()));
        } else {
            let cia_out = out_path.with_extension("cia");
            let (probed, meta) = probe_container_partitions(&cci_out)?;
            let inputs: Vec<NcchPartitionInput<'_>> = probed
                .into_iter()
                .map(|(slot_index, content_id, offset, size)| NcchPartitionInput {
                    slot_index,
                    content_id,
                    source: NcchSource::FileSlice {
                        path: cci_out.clone(),
                        offset,
                        size,
                    },
                })
                .collect();
            build_cia_streaming(&inputs, &meta, &cia_out)?;
            log.push_str(&format!(
                "3DS + CIA dual output built natively ({} partition(s), streaming): {} and {}",
                inputs.len(),
                cci_out.display(),
                cia_out.display()
            ));
        }
        return Ok(());
    }

    if op == "unpack" && matches!(in_ext.as_str(), "cia" | "3ds" | "cci" | "cxi" | "zcci" | "zcxi" | "zcia") {
        let _ = fs::create_dir_all(out_path);
        let ks = resolve_3ds_keys(settings);
        let summary = extract_3ds_container(in_path, out_path, Some(&ks))?;
        log.push_str(&format!(
            "Extracted 3DS natively in Rust (partitions={}, exefs={}, romfs={}).",
            summary.partitions, summary.exefs_files, summary.romfs_files
        ));
        return Ok(());
    }

    // 100% Native Rust HardPatch 3DS mod overlay when hard_patch3ds is enabled and mod dir is present
    let base_3ds_in = task.input_paths.iter().map(PathBuf::from).find(|p| p.is_file());
    let mod_dirs_3ds: Vec<PathBuf> = task.input_paths.iter().map(PathBuf::from).filter(|p| p.is_dir()).collect();
    if settings.hard_patch3ds && !mod_dirs_3ds.is_empty() && base_3ds_in.is_some() {
        let base_3ds = base_3ds_in.unwrap();
        let base_ext = base_3ds.extension().and_then(|e| e.to_str()).unwrap_or("cci").to_ascii_lowercase();
        let ks = resolve_3ds_keys(settings);
        struct TempDirGuard(PathBuf);
        impl Drop for TempDirGuard {
            fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
        }
        let tmp_hp = TempDirGuard(std::env::temp_dir().join(format!("STORM_3DS_HP_{}", rand::random::<u32>())));
        fs::create_dir_all(&tmp_hp.0)?;
        let dec_tmp = tmp_hp.0.join(format!("dec_in.{base_ext}"));
        let mut cur_in = if crate::n3ds::crypto::decrypt_3ds_container(&base_3ds, &dec_tmp, &ks)
            .map(|s| s.decrypted_sections > 0)
            .unwrap_or(false)
        {
            dec_tmp
        } else {
            base_3ds
        };
        let mut native_msgs = Vec::new();
        for (idx, md) in mod_dirs_3ds.iter().enumerate() {
            ctl.check()?;
            let stage_out = tmp_hp.0.join(format!("native_hp_{idx}.{base_ext}"));
            let msg = hard_patch_3ds_native(&cur_in, md, &stage_out)?;
            native_msgs.push(msg);
            cur_in = stage_out;
        }
        ctl.check()?;
        let _ = convert_3ds_format(&cur_in, out_path, &tgt, settings.compression_level, &ks)?;
        log.push_str(&format!("3DS HardPatch rebuilt 100% natively in Rust ({}).", native_msgs.join("; ")));
        if task_wants_control_patch(task) {
            let icon_bytes = (!task.custom_icon_path.trim().is_empty())
                .then(|| fs::read(task.custom_icon_path.trim()).ok())
                .flatten();
            let folded_badges = fold_mod_badges(&task.badge_preset, &task.mod_name_romfs, &task.mod_name_exefs);
            let _ = patch_ncch_smdh_in_place_ext(
                out_path,
                (!task.title_en.trim().is_empty()).then_some(task.title_en.trim()),
                (!task.title_ru.trim().is_empty()).then_some(task.title_ru.trim()),
                (!task.publisher.trim().is_empty()).then_some(task.publisher.trim()),
                icon_bytes.as_deref(),
                folded_badges.as_deref(),
                (!task.badge_text.trim().is_empty()).then_some(task.badge_text.trim()),
            )?;
            if !task.audio_path.trim().is_empty() {
                let wav = fs::read(task.audio_path.trim())?;
                patch_ncch_banner_audio_in_place(out_path, &wav)?;
            }
        }
        return Ok(());
    }

    on_progress(20.0, &format!("Converting 3DS ({in_ext} -> {tgt})..."));
    if is_z3ds_extension(&tgt) && task_wants_control_patch(task) {
        // Convert to intermediate raw container, patch SMDH/icon/audio, then compress to Z3DS so Z3DS metadata matches!
        let raw_tgt = match tgt.as_str() {
            "zcci" | "z3ds" => "cci",
            "zcxi" => "cxi",
            "zcia" => "cia",
            "z3dsx" => "3dsx",
            _ => "cci",
        };
        let stage = std::env::temp_dir().join(format!("STORM_3DS_ZSTAGE_{}.{raw_tgt}", rand::random::<u32>()));
        let stage_res = (|| -> Result<String> {
            let m1 = convert_3ds_format(in_path, &stage, raw_tgt, settings.compression_level, &ks)?;
            apply_task_3ds_control(&stage, log)?;
            compress_to_z3ds(&stage, out_path, settings.compression_level.clamp(1, 22), None)?;
            Ok(format!("{m1} -> Compressed to {tgt} (Z3DS v1 with patched SMDH)."))
        })();
        let _ = fs::remove_file(&stage);
        log.push_str(&stage_res?);
        return Ok(());
    }
    let msg = convert_3ds_format(in_path, out_path, &tgt, settings.compression_level, &ks)?;
    log.push_str(&msg);
    apply_task_3ds_control(out_path, log)?;
    Ok(())
}

pub fn verify_switch_container(path: &Path, keys: &SwitchKeySet) -> Result<(bool, String)> {
    verify_switch_container_with_control(path, keys, &TaskControl::default())
}

fn verify_switch_container_with_control(path: &Path, keys: &SwitchKeySet, ctl: &TaskControl) -> Result<(bool, String)> {
    ctl.check()?;
    let st: Arc<dyn VirtualStorage> = Arc::new(FileStorage::open(path)?);
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let entries: Vec<(String, Arc<dyn VirtualStorage>)> = if ext == "xci" || ext == "xcz" {
        let xci = OpenedXci::open(st)?;
        let sec = xci.secure_hfs0.as_ref().ok_or_else(|| anyhow!("XCI missing secure partition"))?;
        sec.entries.iter().map(|e| (e.name.clone(), sec.open_entry(xci.storage.clone(), e))).collect()
    } else {
        let pfs0 = Pfs0Header::parse(st.as_ref())?;
        pfs0.entries.iter().map(|e| (e.name.clone(), pfs0.open_entry(st.clone(), e))).collect()
    };

    let harvested_keys = crate::hac::ticket::harvest_tickets_into_keys(&entries, keys);
    let keys = &harvested_keys;
    let mut report = Vec::new();
    let mut all_ok = true;
    for (name, est) in entries {
        ctl.check()?;
        if name.to_ascii_lowercase().ends_with(".nca") && keys.is_valid() {
            match OpenedNca::open(est.clone(), keys) {
                Ok(nca) => {
                    let (ok, issues) = nca.verify_integrity()?;
                    if !ok {
                        all_ok = false;
                        report.push(format!("[FAIL] {name}: {}", issues.join("; ")));
                    } else {
                        report.push(format!("[OK]   {name} ({:?})", nca.header.content_type));
                    }
                }
                Err(e) => {
                    all_ok = false;
                    report.push(format!("[WARN] {name}: {e}"));
                }
            }
        } else if name.to_ascii_lowercase().ends_with(".ncz") {
            let sectn = est.read_vec(0x4000, 16).unwrap_or_default();
            if sectn.len() >= 8 && &sectn[0..8] == b"NCZSECTN" {
                let hdr_ok = if keys.is_valid() {
                    let prefix = est.read_vec(0, 0x4000).unwrap_or_default();
                    let st_p: Arc<dyn VirtualStorage> = Arc::new(crate::hac::storage::MemoryStorage::new(prefix));
                    crate::hac::nca::NcaHeader::parse_from_storage(st_p.as_ref(), keys).is_ok()
                } else {
                    true
                };
                if hdr_ok {
                    struct CancelCountSink<'a> {
                        ctl: &'a TaskControl,
                        bytes: u64,
                        since_chk: u64,
                    }
                    impl<'a> Write for CancelCountSink<'a> {
                        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
                            self.since_chk += buf.len() as u64;
                            if self.since_chk >= 4 * 1024 * 1024 {
                                self.since_chk = 0;
                                if let Err(e) = self.ctl.check() {
                                    return Err(std::io::Error::new(std::io::ErrorKind::Interrupted, e.to_string()));
                                }
                            }
                            self.bytes += buf.len() as u64;
                            Ok(buf.len())
                        }
                        fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
                    }
                    let mut sink = CancelCountSink { ctl, bytes: 0, since_chk: 0 };
                    match crate::hac::ncz::decompress_ncz_to_writer(est.as_ref(), &mut sink, None) {
                        Ok(dec_sz) => {
                            report.push(format!("[OK]   {name} (NCZ verified stream, {dec_sz} bytes decompressed)"));
                        }
                        Err(e) if e.downcast_ref::<std::io::Error>().map(|io| io.kind()) == Some(std::io::ErrorKind::Interrupted) || ctl.cancelled.load(std::sync::atomic::Ordering::Relaxed) => {
                            return Err(e);
                        }
                        Err(e) => {
                            ctl.check()?;
                            all_ok = false;
                            report.push(format!("[FAIL] {name}: NCZ payload verification failed: {e}"));
                        }
                    }
                } else {
                    all_ok = false;
                    report.push(format!("[FAIL] {name}: invalid encrypted NCA3/NCA2 header inside NCZ"));
                }
            } else {
                all_ok = false;
                report.push(format!("[FAIL] {name}: missing NCZSECTN magic at 0x4000"));
            }
        } else {
            // Streaming SHA-256 hash check for non-NCA files
            let mut h = Sha256::new();
            let total_sz = est.size();
            let mut off = 0u64;
            let chunk_sz = 256 * 1024usize;
            while off < total_sz {
                ctl.check()?;
                let want = chunk_sz.min((total_sz - off) as usize);
                match est.read_vec(off, want) {
                    Ok(buf) if !buf.is_empty() => {
                        h.update(&buf);
                        off += buf.len() as u64;
                    }
                    _ => break,
                }
            }
            let digest = h.finalize();
            let short_hex = crate::hac::hex_encode(&digest[..4]);
            report.push(format!("[OK]   {name} ({total_sz} bytes, sha256={short_hex}..)"));
        }
    }
    Ok((all_ok, report.join("\n")))
}

fn delete_task_sources_excluding(input_paths: &[String], protected_outputs: &[PathBuf]) -> (usize, usize) {
    let mut deleted = 0usize;
    let mut skipped = 0usize;
    let mut seen = std::collections::HashSet::new();
    for raw in input_paths {
        let p = Path::new(raw);
        if !p.is_file() {
            continue;
        }
        let key = fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
        if !seen.insert(key) {
            continue;
        }
        if protected_outputs.iter().any(|op| crate::storage::same_disk_path(p, op)) {
            skipped += 1;
            continue;
        }
        if fs::remove_file(p).is_ok() {
            deleted += 1;
        }
    }
    (deleted, skipped)
}

/// Deletes every input file in `input_paths` except any path resolving to `out_path`.
/// Returns `(deleted_count, skipped_same_as_output_count)`.
pub fn delete_task_sources(input_paths: &[String], out_path: &Path) -> (usize, usize) {
    delete_task_sources_excluding(input_paths, &[out_path.to_path_buf()])
}

fn sanitize_unpack_rel_path(raw: &str) -> Option<PathBuf> {
    let mut out = PathBuf::new();
    for comp in Path::new(&raw.replace('\\', "/")).components() {
        match comp {
            std::path::Component::Normal(s) => out.push(s),
            std::path::Component::CurDir => {}
            _ => return None,
        }
    }
    (!out.as_os_str().is_empty()).then_some(out)
}

fn write_storage_to_file(st: &dyn VirtualStorage, dst: &Path) -> Result<()> {
    write_storage_to_file_with_control(st, dst, &TaskControl::default())
}

fn write_storage_to_file_with_control(st: &dyn VirtualStorage, dst: &Path, ctl: &TaskControl) -> Result<()> {
    if let Some(p) = dst.parent() {
        fs::create_dir_all(p)?;
    }
    let mut out = File::create(dst)?;
    let mut buf = vec![0u8; 4 * 1024 * 1024];
    let mut off = 0u64;
    let total = st.size();
    while off < total {
        ctl.check()?;
        let want = buf.len().min((total - off) as usize);
        let n = st.read_at(off, &mut buf[..want])?;
        if n == 0 {
            break;
        }
        out.write_all(&buf[..n])?;
        off += n as u64;
    }
    out.flush()?;
    Ok(())
}

fn extract_romfs_to_dir_with_control(romfs: &crate::hac::romfs::RomFsReader, dir: &Path, ctl: &TaskControl) -> Result<usize> {
    fs::create_dir_all(dir)?;
    let mut count = 0usize;
    for f in romfs.list_files()? {
        ctl.check()?;
        let Some(rel) = sanitize_unpack_rel_path(&f.path) else {
            continue;
        };
        let dst = dir.join(rel);
        let st = romfs.open_file(&f);
        write_storage_to_file_with_control(st.as_ref(), &dst, ctl)?;
        count += 1;
    }
    Ok(count)
}

fn extract_pfs0_to_dir_with_control(pfs: &Pfs0Header, st: Arc<dyn VirtualStorage>, dir: &Path, ctl: &TaskControl) -> Result<usize> {
    fs::create_dir_all(dir)?;
    let mut count = 0usize;
    for e in &pfs.entries {
        ctl.check()?;
        let Some(rel) = sanitize_unpack_rel_path(&e.name) else {
            continue;
        };
        let dst = dir.join(rel);
        let est = pfs.open_entry(st.clone(), e);
        write_storage_to_file_with_control(est.as_ref(), &dst, ctl)?;
        count += 1;
    }
    Ok(count)
}

pub fn unpack_switch_container(path: &Path, dest_dir: &Path) -> Result<usize> {
    unpack_switch_container_with_keys(path, dest_dir, &SwitchKeySet::default())
}

/// Unpacks Switch NSP/NSZ/XCI/XCZ into structured `basedata/exefs`, `basedata/romfs`, `control`,
/// and `dlcdata` directories (matching 9.0.1 `SwitchFormatService.cs`), gracefully falling back to
/// dumping raw `.nca`/`.ncz`/`.tik`/`.cert` files when keys for an NCA are missing.
pub fn unpack_switch_container_with_keys(
    path: &Path,
    dest_dir: &Path,
    keys: &SwitchKeySet,
) -> Result<usize> {
    unpack_switch_container_with_control(path, dest_dir, keys, &TaskControl::default())
}

fn unpack_switch_container_with_control(
    path: &Path,
    dest_dir: &Path,
    keys: &SwitchKeySet,
    ctl: &TaskControl,
) -> Result<usize> {
    use crate::hac::nca::NcaContentType;
    ctl.check()?;
    let base_data_dir = dest_dir.join("basedata");
    let control_dir = dest_dir.join("control");
    let dlc_data_dir = dest_dir.join("dlcdata");
    fs::create_dir_all(&base_data_dir)?;

    let st: Arc<dyn VirtualStorage> = Arc::new(FileStorage::open(path)?);
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let entries: Vec<(String, Arc<dyn VirtualStorage>)> = if ext == "xci" || ext == "xcz" {
        let xci = OpenedXci::open(st)?;
        let sec = xci.secure_hfs0.as_ref().ok_or_else(|| anyhow!("XCI missing secure partition"))?;
        sec.entries.iter().map(|e| (e.name.clone(), sec.open_entry(xci.storage.clone(), e))).collect()
    } else {
        let pfs0 = Pfs0Header::parse(st.as_ref())?;
        pfs0.entries.iter().map(|e| (e.name.clone(), pfs0.open_entry(st.clone(), e))).collect()
    };

    let eff_keys = crate::hac::ticket::harvest_tickets_into_keys(&entries, keys);
    struct TempDirGuard(PathBuf);
    impl Drop for TempDirGuard {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    let tmp_guard = TempDirGuard(std::env::temp_dir().join(format!("STORM_UNPACK_SW_{}", rand::random::<u32>())));
    let mut extracted = 0usize;

    let mut base_progs: Vec<(String, Arc<dyn VirtualStorage>, OpenedNca)> = Vec::new();
    let mut patch_progs: Vec<(String, Arc<dyn VirtualStorage>, OpenedNca)> = Vec::new();
    let mut controls: Vec<(String, Arc<dyn VirtualStorage>, OpenedNca)> = Vec::new();
    let mut dlcs: Vec<(String, Arc<dyn VirtualStorage>, OpenedNca)> = Vec::new();

    for (name, est) in entries {
        ctl.check()?;
        let Some(rel) = sanitize_unpack_rel_path(&name) else {
            continue;
        };
        let low = name.to_ascii_lowercase();
        if low.ends_with(".tik") || low.ends_with(".cert") {
            let tickets_dir = base_data_dir.join("tickets");
            write_storage_to_file_with_control(est.as_ref(), &tickets_dir.join(rel), ctl)?;
            extracted += 1;
            continue;
        }
        if !low.ends_with(".nca") && !low.ends_with(".ncz") {
            write_storage_to_file_with_control(est.as_ref(), &base_data_dir.join(rel), ctl)?;
            extracted += 1;
            continue;
        }
        if !eff_keys.is_valid() {
            write_storage_to_file_with_control(est.as_ref(), &base_data_dir.join(rel), ctl)?;
            extracted += 1;
            continue;
        }

        let nca_st: Option<Arc<dyn VirtualStorage>> = if low.ends_with(".nca") {
            Some(est.clone())
        } else {
            let _ = fs::create_dir_all(&tmp_guard.0);
            let tmp_nca = tmp_guard.0.join(format!("dec_{}_{}.nca", extracted, rand::random::<u32>()));
            let dec_ok = File::create(&tmp_nca)
                .ok()
                .and_then(|mut w| crate::hac::ncz::decompress_ncz_to_writer(est.as_ref(), &mut w, None).ok())
                .is_some();
            if dec_ok {
                FileStorage::open(&tmp_nca).ok().map(|f| Arc::new(f) as Arc<dyn VirtualStorage>)
            } else {
                let _ = fs::remove_file(&tmp_nca);
                None
            }
        };

        let Some(ns) = nca_st else {
            write_storage_to_file(est.as_ref(), &base_data_dir.join(rel))?;
            extracted += 1;
            continue;
        };

        match OpenedNca::open(ns, &eff_keys) {
            Ok(nca) => match nca.header.content_type {
                NcaContentType::Program => {
                    let is_patch = nca.header.fs_headers.iter().any(|fh| fh.is_bktr());
                    if is_patch {
                        patch_progs.push((name, est, nca));
                    } else {
                        base_progs.push((name, est, nca));
                    }
                }
                NcaContentType::Control => controls.push((name, est, nca)),
                NcaContentType::PublicData | NcaContentType::Data => dlcs.push((name, est, nca)),
                _ => {
                    write_storage_to_file(est.as_ref(), &base_data_dir.join(rel))?;
                    extracted += 1;
                }
            },
            Err(_) => {
                write_storage_to_file(est.as_ref(), &base_data_dir.join(rel))?;
                extracted += 1;
            }
        }
    }

    // Extract Program NCAs into basedata/exefs and basedata/romfs
    if !patch_progs.is_empty() {
        let (pname, pest, pnca) = &patch_progs[patch_progs.len() - 1];
        // When unpacking a standalone Update NSP/NSZ without embedded Base, search sibling folder for matching Base Program NCA
        let mut sibling_base: Option<OpenedNca> = None;
        if base_progs.is_empty() {
            let want_base_tid = pnca.header.title_id & 0xFFFF_FFFF_FFFF_E000;
            if let Some(parent_dir) = path.parent() {
                if let Ok(rd) = fs::read_dir(parent_dir) {
                    'sib: for entry in rd.filter_map(|e| e.ok()) {
                        let cand = entry.path();
                        if !cand.is_file() || crate::storage::same_disk_path(&cand, path) {
                            continue;
                        }
                        let cext = cand.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
                        if !matches!(cext.as_str(), "nsp" | "nsz" | "xci" | "xcz") {
                            continue;
                        }
                        let Ok(fst) = FileStorage::open(&cand) else { continue; };
                        let st_c: Arc<dyn VirtualStorage> = Arc::new(fst);
                        let c_entries: Vec<(String, Arc<dyn VirtualStorage>)> = if cext == "xci" || cext == "xcz" {
                            OpenedXci::open(st_c).ok().and_then(|x| {
                                let sec = x.secure_hfs0.as_ref()?;
                                Some(sec.entries.iter().map(|e| (e.name.clone(), sec.open_entry(x.storage.clone(), e))).collect())
                            }).unwrap_or_default()
                        } else {
                            Pfs0Header::parse(st_c.as_ref()).ok().map(|pf| {
                                pf.entries.iter().map(|e| (e.name.clone(), pf.open_entry(st_c.clone(), e))).collect()
                            }).unwrap_or_default()
                        };
                        let c_keys = crate::hac::ticket::harvest_tickets_into_keys(&c_entries, &eff_keys);
                        for (cn, cest) in c_entries {
                            let cl = cn.to_ascii_lowercase();
                            let ns_opt: Option<Arc<dyn VirtualStorage>> = if cl.ends_with(".nca") {
                                Some(cest)
                            } else if cl.ends_with(".ncz") {
                                let _ = fs::create_dir_all(&tmp_guard.0);
                                let tmp_b = tmp_guard.0.join(format!("sib_base_{}.nca", rand::random::<u32>()));
                                File::create(&tmp_b).ok()
                                    .and_then(|mut w| crate::hac::ncz::decompress_ncz_to_writer(cest.as_ref(), &mut w, None).ok())
                                    .and_then(|_| FileStorage::open(&tmp_b).ok())
                                    .map(|f| Arc::new(f) as Arc<dyn VirtualStorage>)
                            } else {
                                None
                            };
                            let Some(ns) = ns_opt else { continue; };
                            if let Ok(nca) = OpenedNca::open(ns, &c_keys) {
                                if nca.header.content_type == NcaContentType::Program
                                    && !nca.header.fs_headers.iter().any(|fh| fh.is_bktr())
                                    && (nca.header.title_id & 0xFFFF_FFFF_FFFF_E000) == want_base_tid
                                {
                                    sibling_base = Some(nca);
                                    break 'sib;
                                }
                            }
                        }
                    }
                }
            }
        }
        let base_ref = base_progs.first().map(|(_, _, n)| n).or(sibling_base.as_ref());
        let mut any_section = false;
        for fh in &pnca.header.fs_headers {
            ctl.check()?;
            if fh.fs_type == 1 {
                if let Ok((pfs, pst)) = pnca.open_pfs0(fh.index) {
                    if let Ok(n) = extract_pfs0_to_dir_with_control(&pfs, pst, &base_data_dir.join("exefs"), ctl) {
                        extracted += n;
                        any_section = true;
                    }
                }
            } else if fh.fs_type == 0 {
                if let Some(b) = base_ref {
                    if let Ok(rfs) = pnca.open_romfs(fh.index, Some(b)) {
                        if let Ok(n) = extract_romfs_to_dir_with_control(&rfs, &base_data_dir.join("romfs"), ctl) {
                            extracted += n;
                            any_section = true;
                        }
                    }
                }
            }
        }
        if !any_section || base_ref.is_none() {
            if let Some(rel) = sanitize_unpack_rel_path(pname) {
                write_storage_to_file_with_control(pest.as_ref(), &base_data_dir.join(rel), ctl)?;
                extracted += 1;
            }
        }
    } else if let Some((bname, best, bnca)) = base_progs.first() {
        let mut any_section = false;
        for fh in &bnca.header.fs_headers {
            ctl.check()?;
            if fh.fs_type == 1 {
                if let Ok((pfs, pst)) = bnca.open_pfs0(fh.index) {
                    if let Ok(n) = extract_pfs0_to_dir_with_control(&pfs, pst, &base_data_dir.join("exefs"), ctl) {
                        extracted += n;
                        any_section = true;
                    }
                }
            } else if fh.fs_type == 0 {
                if let Ok(rfs) = bnca.open_romfs(fh.index, None) {
                    if let Ok(n) = extract_romfs_to_dir_with_control(&rfs, &base_data_dir.join("romfs"), ctl) {
                        extracted += n;
                        any_section = true;
                    }
                }
            }
        }
        if !any_section {
            if let Some(rel) = sanitize_unpack_rel_path(bname) {
                write_storage_to_file_with_control(best.as_ref(), &base_data_dir.join(rel), ctl)?;
                extracted += 1;
            }
        }
    }

    // Extract Control NCAs into basedata/control/ (9.0.1 parity) and mirror to control/ for compatibility
    if !controls.is_empty() {
        ctl.check()?;
        let (cname, cest, cnca) = &controls[controls.len() - 1];
        let basedata_ctrl = base_data_dir.join("control");
        match cnca.open_romfs(0, None).and_then(|rfs| {
            let n1 = extract_romfs_to_dir_with_control(&rfs, &basedata_ctrl, ctl)?;
            let _ = extract_romfs_to_dir_with_control(&rfs, &control_dir, ctl);
            Ok(n1)
        }) {
            Ok(n) if n > 0 => extracted += n,
            _ => {
                if let Some(rel) = sanitize_unpack_rel_path(cname) {
                    write_storage_to_file_with_control(cest.as_ref(), &base_data_dir.join(rel), ctl)?;
                    extracted += 1;
                }
            }
        }
    }

    // Extract DLC NCAs into dlcdata/<TID_HEX>/
    for (dname, dest, dnca) in dlcs {
        ctl.check()?;
        let tid_dir = dlc_data_dir.join(format!("{:016X}", dnca.header.title_id));
        match dnca.open_romfs(0, None).and_then(|rfs| extract_romfs_to_dir_with_control(&rfs, &tid_dir, ctl)) {
            Ok(n) if n > 0 => extracted += n,
            _ => {
                if let Some(rel) = sanitize_unpack_rel_path(&dname) {
                    write_storage_to_file_with_control(dest.as_ref(), &dlc_data_dir.join(rel), ctl)?;
                    extracted += 1;
                }
            }
        }
    }

    // Release any open temp NCZ-decompressed file handles before tmp_guard cleans up on Windows.
    drop(base_progs);
    drop(patch_progs);
    drop(controls);
    drop(tmp_guard);

    Ok(extracted)
}

#[allow(dead_code)]
fn bundle_multi_content_switch(
    inputs: &[PathBuf],
    out_path: &Path,
    tgt: &str,
    settings: &AppSettings,
    keys: &SwitchKeySet,
    task_meta: Option<&ProcessingTask>,
) -> Result<usize> {
    bundle_multi_content_switch_with_control(inputs, out_path, tgt, settings, keys, task_meta, &TaskControl::default())
}

fn maybe_transform_switch_entry(
    name: String,
    est: Arc<dyn VirtualStorage>,
    settings: &AppSettings,
    eff_keys: &SwitchKeySet,
) -> Option<Pfs0WriteSource> {
    let low = name.to_ascii_lowercase();
    if settings.remove_delta_nca && low.contains("delta") {
        return None;
    }
    if (settings.enable_rsv_cap || settings.remove_delta_nca) && low.ends_with(".cnmt.nca") && eff_keys.is_valid() {
        if let Ok(nca) = OpenedNca::open(est.clone(), eff_keys) {
            if let Ok(mut cnmt) = nca.read_cnmt() {
                if settings.enable_rsv_cap {
                    cnmt.cap_rsv(settings.rsv_cap as u32);
                }
                if settings.remove_delta_nca {
                    cnmt.strip_delta_contents();
                }
                if let Ok(rebuilt) = crate::hacpack::pack_meta_nca(&cnmt, nca.header.key_generation().max(1), eff_keys) {
                    return Some(Pfs0WriteSource::Bytes(rebuilt.file_name, rebuilt.bytes));
                }
            }
        }
    }
    if settings.remove_titlerights && low.ends_with(".tik") {
        return None;
    }
    if settings.remove_titlerights && low.ends_with(".nca") && eff_keys.is_valid() {
        if let Ok(mut nca) = OpenedNca::open(est.clone(), eff_keys) {
            if nca.header.rights_id.iter().any(|&b| b != 0) {
                if let Some(ck) = nca.content_key {
                    if nca
                        .header
                        .convert_to_standard_crypto(&ck, eff_keys, Some(settings.key_generation.clamp(1, 32) as u8))
                        .is_ok()
                    {
                        if let Some(hk) = eff_keys.header_key.as_ref() {
                            if let Ok(enc_hdr) = crate::hac::nca::NcaHeader::encrypt_raw(&nca.header.raw_decrypted, hk) {
                                if est.size() >= enc_hdr.len() as u64 {
                                    // Stream patched 0xC00 header + untouched tail without reading whole NCA into RAM!
                                    let overlaid: Arc<dyn VirtualStorage> =
                                        Arc::new(PrefixOverlayStorage::new(enc_hdr.to_vec(), est));
                                    return Some(Pfs0WriteSource::Storage(name, overlaid));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    Some(Pfs0WriteSource::Storage(name, est))
}

fn bundle_multi_content_switch_with_control(
    inputs: &[PathBuf],
    out_path: &Path,
    tgt: &str,
    settings: &AppSettings,
    keys: &SwitchKeySet,
    task_meta: Option<&ProcessingTask>,
    ctl: &TaskControl,
) -> Result<usize> {
    let tmp_ncz_dir = std::env::temp_dir().join(format!("STORM_MULTI_NCZ_{}", rand::random::<u32>()));
    let mut ncz_guard = TempOutputGuard::new();
    let mut ncz_dir_created = false;
    let mut ncz_seq = 0usize;

    let mut sources: Vec<Pfs0WriteSource> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for ip in inputs {
        ctl.check()?;
        let st: Arc<dyn VirtualStorage> = Arc::new(FileStorage::open(ip)?);
        let ext = ip.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
        let entries: Vec<(String, Arc<dyn VirtualStorage>)> = if ext == "xci" || ext == "xcz" {
            let xci = OpenedXci::open(st)?;
            let sec = xci.secure_hfs0.as_ref().ok_or_else(|| anyhow!("XCI missing secure partition"))?;
            sec.entries.iter().map(|e| (e.name.clone(), sec.open_entry(xci.storage.clone(), e))).collect()
        } else {
            let pfs0 = Pfs0Header::parse(st.as_ref())?;
            pfs0.entries.iter().map(|e| (e.name.clone(), pfs0.open_entry(st.clone(), e))).collect()
        };
        let eff_keys = crate::hac::ticket::harvest_tickets_into_keys(&entries, keys);
        for (raw_name, raw_est) in entries {
            ctl.check()?;
            let raw_low = raw_name.to_ascii_lowercase();
            // Always decompress .ncz entries to .nca when bundling into NSP/XCI (or staging raw container for NSZ/XCZ)
            let (name, est) = if raw_low.ends_with(".ncz") {
                let nca_name = format!("{}.nca", &raw_name[..raw_name.len() - 4]);
                let norm_low = nca_name.to_ascii_lowercase();
                if !seen.insert(norm_low) {
                    continue;
                }
                if !ncz_dir_created {
                    fs::create_dir_all(&tmp_ncz_dir)?;
                    ncz_guard.track(tmp_ncz_dir.clone());
                    ncz_dir_created = true;
                }
                ncz_seq += 1;
                let dec_path = tmp_ncz_dir.join(format!("dec_{ncz_seq}.nca"));
                {
                    let mut dec_f = File::create(&dec_path)?;
                    crate::hac::ncz::decompress_ncz_to_writer(raw_est.as_ref(), &mut dec_f, None)?;
                    dec_f.flush()?;
                }
                let dec_st: Arc<dyn VirtualStorage> = Arc::new(FileStorage::open(&dec_path)?);
                (nca_name, dec_st)
            } else {
                if !seen.insert(raw_low) {
                    continue;
                }
                (raw_name, raw_est)
            };

            if let Some(src) = maybe_transform_switch_entry(name, est, settings, &eff_keys) {
                sources.push(src);
            }
        }
    }
    let count = sources.len();
    if count == 0 {
        return Err(anyhow!("No content entries found in inputs"));
    }
    if tgt == "nsz" || tgt == "xcz" {
        let is_xci = tgt == "xcz";
        let tmp_raw = out_path.with_extension(if is_xci { "xci.multi.tmp" } else { "nsp.multi.tmp" });
        let mut stage_guard = TempOutputGuard::new();
        stage_guard.track(tmp_raw.clone());
        ctl.check()?;
        {
            let mut f = File::create(&tmp_raw)?;
            if is_xci {
                write_xci_to_writer(&mut f, &sources, None)?;
            } else {
                write_pfs0_to_writer(&mut f, &sources, None)?;
            }
        }
        drop(sources);
        ctl.check()?;
        if let Some(t) = task_meta.filter(|t| task_wants_control_patch(t)) {
            apply_switch_task_control_patch(&tmp_raw, t, keys)?;
        }
        ctl.check()?;
        let level = settings.compression_level.clamp(1, 22);
        let block = !settings.solid_compression;
        compress_container_to_nsz_or_xcz_ext(&tmp_raw, out_path, keys, is_xci, level, block, 1, settings.used_cores.max(0) as u32, true, None)?;
    } else {
        let mut tmp_out = out_path.with_extension(format!("storm_b_{}.tmp", rand::random::<u32>()));
        if tgt == "xci" {
            tmp_out.set_extension(format!("storm_b_{}.xci", rand::random::<u32>()));
        }
        let mut f = File::create(&tmp_out)?;
        let wr = if tgt == "xci" {
            write_xci_to_writer(&mut f, &sources, None)
        } else {
            write_pfs0_to_writer(&mut f, &sources, None)
        };
        drop(f);
        drop(sources);
        if let Err(e) = wr {
            let _ = fs::remove_file(&tmp_out);
            return Err(e);
        }
        if let Some(t) = task_meta.filter(|t| task_wants_control_patch(t)) {
            if let Err(e) = apply_switch_task_control_patch(&tmp_out, t, keys) {
                let _ = fs::remove_file(&tmp_out);
                return Err(e);
            }
        }
        if let Err(e) = crate::storage::replace_file_atomically(&tmp_out, out_path) {
            let _ = fs::remove_file(&tmp_out);
            return Err(e);
        }
    }
    drop(ncz_guard);
    Ok(count)
}

fn convert_nsp_xci_direct(
    in_path: &Path,
    out_path: &Path,
    to_xci: bool,
    settings: &AppSettings,
    keys: &SwitchKeySet,
    ctl: Option<&TaskControl>,
) -> Result<()> {
    if let Some(c) = ctl { c.check()?; }
    let st: Arc<dyn VirtualStorage> = Arc::new(FileStorage::open(in_path)?);
    let ext = in_path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let raw_entries: Vec<(String, Arc<dyn VirtualStorage>)> = if ext == "xci" || ext == "xcz" {
        let xci = OpenedXci::open(st)?;
        let sec = xci.secure_hfs0.as_ref().ok_or_else(|| anyhow!("XCI missing secure partition"))?;
        sec.entries.iter().map(|e| (e.name.clone(), sec.open_entry(xci.storage.clone(), e))).collect()
    } else {
        let pfs0 = Pfs0Header::parse(st.as_ref())?;
        pfs0.entries.iter().map(|e| (e.name.clone(), pfs0.open_entry(st.clone(), e))).collect()
    };
    if let Some(c) = ctl { c.check()?; }
    let eff_keys = crate::hac::ticket::harvest_tickets_into_keys(&raw_entries, keys);
    let entries: Vec<Pfs0WriteSource> = raw_entries
        .into_iter()
        .filter_map(|(name, est)| maybe_transform_switch_entry(name, est, settings, &eff_keys))
        .collect();
    let tmp_out = out_path.with_extension(format!("storm_c_{}.tmp", rand::random::<u32>()));
    let mut f = File::create(&tmp_out)?;
    let wr = if to_xci {
        write_xci_to_writer(&mut f, &entries, None)
    } else {
        write_pfs0_to_writer(&mut f, &entries, None)
    };
    drop(f);
    if let Err(e) = wr {
        let _ = fs::remove_file(&tmp_out);
        return Err(e);
    }
    if let Err(e) = crate::storage::replace_file_atomically(&tmp_out, out_path) {
        let _ = fs::remove_file(&tmp_out);
        return Err(e);
    }
    Ok(())
}

pub fn make_history_entry(task: &ProcessingTask, status: &str, out_size: u64, logs: String) -> HistoryEntry {
    HistoryEntry {
        id: task.id.clone(),
        name: task.name.clone(),
        platform: task.platform.clone(),
        operation: task.operation.clone(),
        source_format: task.source_format.clone(),
        target_format: task.target_format.clone(),
        input_size: task.input_size,
        output_size: out_size,
        status: status.to_string(),
        output_path: task.output_path.clone(),
        has_log: !logs.is_empty(),
        logs,
        finished_at: Utc::now().format("%d.%m.%Y %H:%M").to_string(),
        icon_base64: task.icon_base64.clone(),
        input_paths: task.input_paths.clone(),
    }
}

pub fn find_forwarder_dir() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            let p = d.join("tools").join("forwarder");
            if p.is_dir() { return p; }
        }
    }
    PathBuf::from("tools").join("forwarder")
}

fn dir_size(path: &Path) -> u64 {
    walkdir::WalkDir::new(path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| e.metadata().ok())
        .map(|m| m.len())
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn make_history_entry_uses_regional_date_format() {
        let t = ProcessingTask {
            id: "1".into(),
            name: "Game.nsp".into(),
            platform: "switch".into(),
            operation: "convert".into(),
            source_format: "NSP".into(),
            target_format: "NSZ".into(),
            input_size: 100,
            ..Default::default()
        };
        let h = make_history_entry(&t, "completed", 50, "ok".into());
        assert_eq!(h.finished_at.len(), 16);
        assert_eq!(&h.finished_at[2..3], ".");
        assert_eq!(&h.finished_at[5..6], ".");
        assert_eq!(&h.finished_at[13..14], ":");
    }

    #[test]
    fn task_control_reports_cancellation() {
        let ctl = TaskControl::default();
        assert!(ctl.check().is_ok());
        ctl.cancelled.store(true, Ordering::Relaxed);
        assert!(ctl.check().is_err());
    }

    #[test]
    fn parse_nro_aset_extracts_icon_and_deterministic_tid() {
        let p = std::env::temp_dir().join(format!("storm_nro_aset_{}.nro", rand::random::<u32>()));
        let mut buf = vec![0u8; 0x200];
        buf[0x10..0x14].copy_from_slice(b"NRO0");
        buf[0x18..0x1C].copy_from_slice(&(0x100u32).to_le_bytes()); // nro_size = 0x100
        buf[0x100..0x104].copy_from_slice(b"ASET");
        buf[0x108..0x110].copy_from_slice(&(0x40u64).to_le_bytes()); // icon_off
        buf[0x110..0x118].copy_from_slice(&(4u64).to_le_bytes()); // icon_sz
        buf[0x140..0x144].copy_from_slice(b"JPEG");
        fs::write(&p, &buf).unwrap();
        let (icon, _nacp, tid1) = parse_nro_aset(&p);
        let (_, _, tid2) = parse_nro_aset(&p);
        assert_eq!(icon.as_deref(), Some(&b"JPEG"[..]));
        assert_eq!(tid1, tid2);
        assert_eq!(tid1 & 0xFF00_0000_0000_0000, 0x0500_0000_0000_0000);
        let _ = fs::remove_file(&p);
    }

    #[test]
    fn delete_task_sources_deletes_all_inputs_except_output() {
        let dir = std::env::temp_dir().join(format!("storm_delsrc_{}", rand::random::<u32>()));
        fs::create_dir_all(&dir).unwrap();
        let in1 = dir.join("base.nsp");
        let in2 = dir.join("update.nsp");
        let out = dir.join("merged.nsp");
        fs::write(&in1, b"1").unwrap();
        fs::write(&in2, b"2").unwrap();
        fs::write(&out, b"out").unwrap();

        let inputs = vec![
            in1.to_string_lossy().to_string(),
            in2.to_string_lossy().to_string(),
            out.to_string_lossy().to_string(),
            in1.to_string_lossy().to_string(), // duplicate ignored
        ];
        let (deleted, skipped) = delete_task_sources(&inputs, &out);
        assert_eq!(deleted, 2);
        assert_eq!(skipped, 1);
        assert!(!in1.exists());
        assert!(!in2.exists());
        assert!(out.exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn unpack_switch_container_structured_and_raw_fallback() {
        let mut ks = SwitchKeySet::default();
        ks.header_key = Some([0x21u8; 32]);
        ks.has_kaek_app[0] = true;
        ks.key_area_key_application[0] = [0x43u8; 16];

        let dir = std::env::temp_dir().join(format!("storm_unp_sw_{}", rand::random::<u32>()));
        fs::create_dir_all(&dir).unwrap();
        let nsp = dir.join("game.nsp");
        let mut exefs = std::collections::BTreeMap::new();
        exefs.insert("main".into(), b"MAIN_BIN".to_vec());
        let mut romfs = std::collections::BTreeMap::new();
        romfs.insert("data/msg.txt".into(), crate::hac::romfs::RomFsInputSource::Bytes(b"HI".to_vec()));
        let nacp = crate::hac::nacp::build_nacp("Unpack Test", None, "STORM", "1.0.0", 0x0100_5555_6666_0000);
        crate::hacpack::pack_game_container(
            &crate::hacpack::PackGameOptions {
                title_id: 0x0100_5555_6666_0000,
                version: 0,
                key_generation: 1,
                exefs_files: exefs,
                romfs_files: romfs,
                nacp_bytes: nacp,
                icon_bytes: Some(b"JPG".to_vec()),
                output_path: nsp.clone(),
                output_format: "nsp".into(),
                compress_level: 3,
                rsv_cap: None,
                strip_titlerights: true,
                block_compression: true,
                block_size_mb: 1,
                threads: 0,
            },
            &ks,
            None,
        )
        .unwrap();

        // With keys -> structured basedata/exefs, basedata/romfs, control
        let out_struct = dir.join("out_struct");
        let n_struct = unpack_switch_container_with_keys(&nsp, &out_struct, &ks).unwrap();
        assert!(n_struct >= 4);
        assert_eq!(fs::read(out_struct.join("basedata/exefs/main")).unwrap(), b"MAIN_BIN");
        assert_eq!(fs::read(out_struct.join("basedata/romfs/data/msg.txt")).unwrap(), b"HI");
        assert!(out_struct.join("basedata/control/control.nacp").is_file());
        assert!(out_struct.join("control/control.nacp").is_file());
        assert!(out_struct.join("control/icon_AmericanEnglish.dat").is_file());

        // Without keys -> graceful raw NCA fallback under basedata/
        let out_raw = dir.join("out_raw");
        let n_raw = unpack_switch_container(&nsp, &out_raw).unwrap();
        assert_eq!(n_raw, 3);
        let raw_ncas: Vec<_> = fs::read_dir(out_raw.join("basedata"))
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().and_then(|x| x.to_str()) == Some("nca"))
            .collect();
        assert_eq!(raw_ncas.len(), 3);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn temp_output_guard_cleans_armed_and_preserves_disarmed() {
        let dir = std::env::temp_dir().join(format!("storm_tog_{}", rand::random::<u32>()));
        fs::create_dir_all(&dir).unwrap();
        let p_armed = dir.join("partial.tmp");
        let p_kept = dir.join("final.nsp");
        fs::write(&p_armed, b"partial").unwrap();
        fs::write(&p_kept, b"done").unwrap();
        {
            let mut g = TempOutputGuard::new();
            g.track(p_armed.clone());
        }
        assert!(!p_armed.exists());
        {
            let mut g = TempOutputGuard::new();
            g.track(p_kept.clone());
            g.disarm();
        }
        assert!(p_kept.exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn prefix_overlay_storage_streams_across_header_boundary() {
        let orig = vec![0xAAu8; 0x1000];
        let base: Arc<dyn VirtualStorage> = Arc::new(crate::hac::storage::MemoryStorage::new(orig));
        let prefix = vec![0x55u8; 0xC00];
        let overlaid = PrefixOverlayStorage::new(prefix, base);
        assert_eq!(overlaid.size(), 0x1000);

        let span = overlaid.read_vec(0xBF0, 0x20).unwrap();
        assert_eq!(&span[..0x10], &[0x55u8; 0x10]);
        assert_eq!(&span[0x10..], &[0xAAu8; 0x10]);
        assert_eq!(overlaid.read_vec(0x000, 4).unwrap(), vec![0x55u8; 4]);
        assert_eq!(overlaid.read_vec(0xFF0, 16).unwrap(), vec![0xAAu8; 16]);
    }

    #[test]
    fn detect_switch_base_and_extras_picks_base_when_mod_dir_is_first() {
        let dir = std::env::temp_dir().join(format!("storm_hp_base_{}", rand::random::<u32>()));
        let mod_dir = dir.join("mod_pack");
        fs::create_dir_all(mod_dir.join("romfs")).unwrap();
        let upd = dir.join("game_[UPD].nsp");
        let base = dir.join("game_base.nsp");
        fs::write(&upd, vec![0u8; 100]).unwrap();
        fs::write(&base, vec![0u8; 500]).unwrap();

        let inputs = vec![
            mod_dir.to_string_lossy().to_string(),
            upd.to_string_lossy().to_string(),
            base.to_string_lossy().to_string(),
        ];
        let ks = SwitchKeySet::default();
        let (picked_base, extras, mods) = detect_switch_base_and_extras(&inputs, &ks).unwrap();
        assert_eq!(picked_base, base);
        assert_eq!(extras, vec![upd]);
        assert_eq!(mods, vec![mod_dir]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn multi_content_decompresses_ncz_inputs_into_valid_nsp_and_direct_convert_caps_rsv() {
        let mut ks = SwitchKeySet::default();
        ks.header_key = Some([0x21u8; 32]);
        ks.has_kaek_app[0] = true;
        ks.key_area_key_application[0] = [0x43u8; 16];

        let dir = std::env::temp_dir().join(format!("storm_mc_ncz_{}", rand::random::<u32>()));
        fs::create_dir_all(&dir).unwrap();
        let nsp_in = dir.join("base.nsp");
        let nsz_in = dir.join("base.nsz");
        let bundled_nsp = dir.join("bundled.nsp");
        let xci_capped = dir.join("capped.xci");

        let tid = 0x0100_8888_9999_0000u64;
        let mut romfs = std::collections::BTreeMap::new();
        romfs.insert("data/big.bin".into(), crate::hac::romfs::RomFsInputSource::Bytes(b"ABCDE".repeat(4000)));
        let nacp = crate::hac::nacp::build_nacp("NCZ Bundle", None, "STORM", "1.0.0", tid);
        crate::hacpack::pack_game_container(
            &crate::hacpack::PackGameOptions {
                title_id: tid,
                version: 0,
                key_generation: 1,
                exefs_files: std::collections::BTreeMap::new(),
                romfs_files: romfs,
                nacp_bytes: nacp,
                icon_bytes: None,
                output_path: nsp_in.clone(),
                output_format: "nsp".into(),
                compress_level: 3,
                rsv_cap: Some(900_000_000),
                strip_titlerights: true,
                block_compression: true,
                block_size_mb: 1,
                threads: 0,
            },
            &ks,
            None,
        )
        .unwrap();

        // Compress to NSZ, then bundle NSZ into uncompressed NSP: must NOT leave raw .ncz inside .nsp!
        compress_container_to_nsz_or_xcz_ext(&nsp_in, &nsz_in, &ks, false, 3, true, 1, 0, false, None).unwrap();
        let mut settings = AppSettings::default();
        settings.enable_rsv_cap = true;
        settings.rsv_cap = 268_435_656;
        let cnt = bundle_multi_content_switch_with_control(
            &[nsz_in.clone()],
            &bundled_nsp,
            "nsp",
            &settings,
            &ks,
            None,
            &TaskControl::default(),
        )
        .unwrap();
        assert_eq!(cnt, 3);
        let st: Arc<dyn VirtualStorage> = Arc::new(FileStorage::open(&bundled_nsp).unwrap());
        let pfs = Pfs0Header::parse(st.as_ref()).unwrap();
        assert!(pfs.entries.iter().all(|e| !e.name.to_ascii_lowercase().ends_with(".ncz")));
        assert!(pfs.entries.iter().any(|e| e.name.to_ascii_lowercase().ends_with(".nca")));

        // Verify convert_nsp_xci_direct respects enable_rsv_cap
        convert_nsp_xci_direct(&nsp_in, &xci_capped, true, &settings, &ks, None).unwrap();
        let xst: Arc<dyn VirtualStorage> = Arc::new(FileStorage::open(&xci_capped).unwrap());
        let xci = OpenedXci::open(xst).unwrap();
        let sec = xci.secure_hfs0.as_ref().unwrap();
        let mut saw_capped = false;
        for e in &sec.entries {
            if e.name.ends_with(".cnmt.nca") {
                let nca = OpenedNca::open(sec.open_entry(xci.storage.clone(), e), &ks).unwrap();
                let cnmt = nca.read_cnmt().unwrap();
                assert_eq!(cnmt.required_system_version, 268_435_656);
                saw_capped = true;
            }
        }
        assert!(saw_capped);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn fold_mod_badges_and_task_wants_control_patch_include_mod_names() {
        let mut t = ProcessingTask::default();
        assert!(!task_wants_control_patch(&t));
        t.mod_name_romfs = "Russian Mod".into();
        assert!(task_wants_control_patch(&t));
        assert_eq!(fold_mod_badges("", "Russian Mod", "").as_deref(), Some("MOD"));
        assert_eq!(fold_mod_badges("RUS", "Russian Mod", "60FPS Patch").as_deref(), Some("RUS,MOD,60FPS"));
        assert_eq!(fold_mod_badges("RUS,MOD", "Russian Mod", "NoOutline Patch").as_deref(), Some("RUS,MOD,EXEFS"));
    }
}
