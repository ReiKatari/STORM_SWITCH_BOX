//! Watch Folder background service monitoring Switch and 3DS drop directories with stability checks.
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::ipc::AppController;

const SWITCH_EXTS: &[&str] = &["nsp", "nsz", "xci", "xcz", "nup"];
const THREE_DS_EXTS: &[&str] = &["3ds", "cci", "cxi", "cia", "3dsx", "zcci", "zcxi", "zcia", "z3dsx", "bcci", "bcxi", "bcia"];

pub fn spawn_watch_folder_loop(ctrl: AppController) {
    let rt = ctrl.rt.clone();
    rt.spawn(async move {
        let mut seen_sizes: HashMap<PathBuf, (u64, u8)> = HashMap::new();
        let mut processed: HashMap<PathBuf, Instant> = HashMap::new();
        loop {
            tokio::time::sleep(Duration::from_secs(2)).await;
            let now = Instant::now();
            processed.retain(|_, t| now.duration_since(*t) < Duration::from_secs(180));

            let (sw_on, sw_dir, sw_op, sw_fmt, d3_on, d3_dir, d3_op, d3_fmt, out_sw, out_3ds) = {
                let g = ctrl.inner.lock().unwrap_or_else(|e| e.into_inner());
                let s = &g.settings;
                (
                    s.enable_watch_folder_switch,
                    s.watch_folder_switch.clone(),
                    s.watch_folder_action_switch.clone(),
                    s.watch_folder_format_switch.clone(),
                    s.enable_watch_folder3ds,
                    s.watch_folder3ds.clone(),
                    s.watch_folder_action3ds.clone(),
                    s.watch_folder_format3ds.clone(),
                    s.output_folder.clone(),
                    s.output_folder3ds.clone(),
                )
            };

            let mut ready_sw = Vec::new();
            if sw_on && !sw_dir.is_empty() {
                scan_ready(Path::new(&sw_dir), Path::new(&out_sw), SWITCH_EXTS, &mut seen_sizes, &mut processed, &mut ready_sw);
            }
            if !ready_sw.is_empty() {
                let op = if sw_op.is_empty() { "convert" } else { &sw_op };
                let fmt = if sw_fmt.is_empty() { "nsz" } else { &sw_fmt };
                ctrl.add_paths_as_tasks(ready_sw, op, fmt, Some("switch"));
            }

            let mut ready_3ds = Vec::new();
            if d3_on && !d3_dir.is_empty() {
                scan_ready(Path::new(&d3_dir), Path::new(&out_3ds), THREE_DS_EXTS, &mut seen_sizes, &mut processed, &mut ready_3ds);
            }
            if !ready_3ds.is_empty() {
                let op = if d3_op.is_empty() { "convert" } else { &d3_op };
                let fmt = if d3_fmt.is_empty() { "zcci" } else { &d3_fmt };
                ctrl.add_paths_as_tasks(ready_3ds, op, fmt, Some("3ds"));
            }
        }
    });
}

fn scan_ready(
    dir: &Path,
    out_dir: &Path,
    exts: &[&str],
    seen: &mut HashMap<PathBuf, (u64, u8)>,
    processed: &mut HashMap<PathBuf, Instant>,
    out_ready: &mut Vec<String>,
) {
    if !dir.is_dir() {
        return;
    }
    if !out_dir.as_os_str().is_empty() && dir == out_dir {
        return;
    }
    let Ok(rd) = fs::read_dir(dir) else { return; };
    for entry in rd.filter_map(|e| e.ok()) {
        let p = entry.path();
        if !p.is_file() { continue; }
        let name = p.file_name().unwrap_or_default().to_string_lossy().to_ascii_lowercase();
        if name.ends_with(".tmp") || name.contains(".storm_tmp") || name.ends_with(".part") {
            continue;
        }
        let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
        if !exts.contains(&ext.as_str()) { continue; }
        if processed.contains_key(&p) { continue; }
        let Ok(sz) = entry.metadata().map(|m| m.len()) else { continue; };
        if sz == 0 { continue; }
        let ent = seen.entry(p.clone()).or_insert((sz, 0));
        if ent.0 == sz {
            ent.1 = ent.1.saturating_add(1);
            if ent.1 >= 2 {
                // Verify file is not exclusively locked by a writer
                if fs::OpenOptions::new().read(true).open(&p).is_ok() {
                    processed.insert(p.clone(), Instant::now());
                    seen.remove(&p);
                    out_ready.push(p.to_string_lossy().to_string());
                }
            }
        } else {
            *ent = (sz, 0);
        }
    }
}
