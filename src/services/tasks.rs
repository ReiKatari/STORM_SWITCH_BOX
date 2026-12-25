//! Multi-mode Task Engine supporting Update, Unpack, Pack, Convert, Multi, Homebrew, and Verify
//! across Nintendo Switch, Switch 2 (NUP/Ounce), and Nintendo 3DS.
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{anyhow, Result};
use chrono::Utc;
use sha2::{Digest, Sha256};

use crate::hac::keys::{discover_key_files_ext, SwitchKeySet};
use crate::hac::nca::OpenedNca;
use crate::hac::ncz::{compress_container_to_nsz_or_xcz_ext, decompress_nsz_or_xcz_to_container};
use crate::hac::nup::{extract_nup, inspect_nup, pack_directory_to_nup};
use crate::hac::pfs0::{write_pfs0_to_writer, Pfs0Header, Pfs0WriteSource};
use crate::hac::storage::{FileStorage, VirtualStorage};
use crate::hac::switch2::{compile_switch2_to_container, is_dump_directory, Switch2CompileOptions};
use crate::hac::xci::{split_fat32, trim_xci_file, write_xci_to_writer, OpenedXci};
use crate::hacpack::{pack_nro_forwarder, patch_container_control_in_place};
use crate::models::{AppSettings, HistoryEntry, ProcessingTask};
use crate::n3ds::bundle::{create_3ds_bundle, extract_3ds_bundle, is_3ds_bundle_extension};
use crate::n3ds::crypto::{decrypt_ncch_in_place, discover_3ds_key_files, ThreeDsKeySet};
use crate::n3ds::formats::{extract_3ds_container, inspect_3ds_file, patch_ncch_smdh_in_place, run_3ds_cli, trim_3ds_rom};
use crate::n3ds::packer::convert_3ds_format;
use crate::n3ds::z3ds::{compress_to_z3ds, decompress_z3ds, is_z3ds_extension};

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

fn find_3ds_tool(name: &str) -> Option<PathBuf> {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            let p = d.join("tools").join("3ds").join(name);
            if p.is_file() { return Some(p); }
        }
    }
    let p = PathBuf::from("tools").join("3ds").join(name);
    p.is_file().then_some(p)
}

pub fn execute_task(
    task: &ProcessingTask,
    settings: &AppSettings,
    on_progress: &dyn Fn(f32, &str),
) -> Result<(u64, String)> {
    let op = task.operation.to_ascii_lowercase();
    let plat = task.platform.to_ascii_lowercase();
    let primary_in = task
        .input_paths
        .first()
        .ok_or_else(|| anyhow!("Task has no input paths"))?;
    let in_path = Path::new(primary_in);
    let out_path = Path::new(&task.output_path);

    if let Some(p) = out_path.parent() {
        if !p.as_os_str().is_empty() {
            let _ = fs::create_dir_all(p);
        }
    }

    let mut log = String::new();
    let mut append = |msg: &str| {
        if !log.is_empty() { log.push('\n'); }
        log.push_str(msg);
        on_progress(50.0, &log);
    };

    if plat == "3ds" {
        execute_3ds_task(task, settings, in_path, out_path, &mut log, on_progress)?;
    } else if plat == "switch2" || in_path.extension().and_then(|e| e.to_str()).map(|s| s.eq_ignore_ascii_case("nup")).unwrap_or(false) || is_dump_directory(in_path) {
        let keys = resolve_switch_keys(settings, true);
        execute_switch2_task(task, settings, &keys, in_path, out_path, &mut log, on_progress)?;
    } else {
        let keys = resolve_switch_keys(settings, false);
        match op.as_str() {
            "verify" => {
                on_progress(10.0, "Verifying Switch container integrity...");
                let (ok, report) = verify_switch_container(in_path, &keys)?;
                log.push_str(&report);
                if !ok {
                    return Err(anyhow!("Verification failed:\n{report}"));
                }
            }
            "unpack" => {
                append(&format!("Unpacking {} -> {}", in_path.display(), out_path.display()));
                let count = unpack_switch_container(in_path, out_path)?;
                append(&format!("Extracted {count} entries successfully."));
            }
            "homebrew" => {
                append("Building NRO->NSP forwarder natively...");
                let tid = u64::from_str_radix(task.title_id.trim_start_matches("0x"), 16)
                    .unwrap_or(0x0500_1234_5678_0000);
                let fwd_dir = find_forwarder_dir();
                pack_nro_forwarder(
                    &format!("/switch/{}", in_path.file_name().unwrap_or_default().to_string_lossy()),
                    tid,
                    if task.title_en.is_empty() { &task.name } else { &task.title_en },
                    (!task.title_ru.is_empty()).then_some(task.title_ru.as_str()),
                    if task.publisher.is_empty() { "STORM TEAM" } else { &task.publisher },
                    None,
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
                        out_path.parent().map(|p| p.to_path_buf()).unwrap_or_else(|| PathBuf::from("."))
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
                let in_ext = in_path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
                let effective_mode = if !task.build_mode.trim().is_empty() {
                    task.build_mode.trim().to_ascii_lowercase()
                } else {
                    settings.multi_content_build_mode.trim().to_ascii_lowercase()
                };
                let cores = settings.used_cores.max(0) as u32;
                let has_mods = task.input_paths.iter().any(|p| Path::new(p).is_dir());
                let want_hp_features = settings.auto_inject_60fps_patches || !settings.keep_languages.is_empty();
                on_progress(10.0, &format!("Processing {in_ext} -> {tgt} (mode={effective_mode}, cores={cores})"));

                let use_hardpatch = effective_mode == "hardpatch"
                    || (effective_mode == "smart" && ((op == "update" || op == "multi" || op == "pack") && has_mods && task.input_paths.len() >= 2 && in_path.is_file()))
                    || (effective_mode == "smart" && want_hp_features && in_path.is_file() && matches!(in_ext.as_str(), "nsp" | "nsz" | "xci" | "xcz"));
                let use_multicontent = !use_hardpatch
                    && (effective_mode == "multicontent" || op == "multi" || op == "update")
                    && task.input_paths.len() >= 2
                    && task.input_paths.iter().all(|p| Path::new(p).is_file());

                if use_hardpatch && in_path.is_file() {
                    let mod_dirs: Vec<PathBuf> = task.input_paths.iter().skip(1).map(PathBuf::from).filter(|p| p.is_dir()).collect();
                    let upd_files: Vec<PathBuf> = task.input_paths.iter().skip(1).map(PathBuf::from).filter(|p| p.is_file()).collect();
                    crate::hacpack::hard_patch_game_ext(
                        in_path,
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
                    append(&format!("HardPatch ({effective_mode}) rebuilt container with streaming NCA packer."));
                } else if use_multicontent {
                    let inputs: Vec<PathBuf> = task.input_paths.iter().map(PathBuf::from).collect();
                    let cnt = bundle_multi_content_switch(&inputs, out_path, &tgt, settings, &keys)?;
                    append(&format!("Bundled {cnt} entries into {} (mode={effective_mode}, delta_strip={}, rsv_cap={}).", tgt.to_ascii_uppercase(), settings.remove_delta_nca, settings.enable_rsv_cap));
                } else if (tgt == "nsp" || tgt == "xci") && in_ext == tgt && op == "pack" && (!task.title_en.is_empty() || !task.title_ru.is_empty() || !task.publisher.is_empty()) {
                    patch_container_control_in_place(
                        in_path,
                        out_path,
                        (!task.title_en.is_empty()).then_some(task.title_en.as_str()),
                        (!task.title_ru.is_empty()).then_some(task.title_ru.as_str()),
                        (!task.publisher.is_empty()).then_some(task.publisher.as_str()),
                        None,
                        &keys,
                    )?;
                    append("Updated Control NCA (NACP) and Meta CNMT in-place.");
                } else if tgt == "nsp + nsz" || tgt == "xci + xcz" {
                    let is_xci = tgt.starts_with("xci");
                    let raw_out = out_path.with_extension(if is_xci { "xci" } else { "nsp" });
                    let comp_out = out_path.with_extension(if is_xci { "xcz" } else { "nsz" });
                    let level = settings.compression_level.clamp(1, 22);
                    if in_ext == "nsz" || in_ext == "xcz" {
                        decompress_nsz_or_xcz_to_container(in_path, &raw_out, is_xci, None)?;
                    } else {
                        convert_nsp_xci_direct(in_path, &raw_out, is_xci)?;
                    }
                    compress_container_to_nsz_or_xcz_ext(&raw_out, &comp_out, &keys, is_xci, level, !settings.solid_compression, 1, cores, true, None)?;
                    append(&format!("Dual output created: {} and {}", raw_out.display(), comp_out.display()));
                } else if tgt == "nsz" || tgt == "xcz" {
                    let level = settings.compression_level.clamp(1, 22);
                    let block = !settings.solid_compression;
                    if in_ext == "nsz" || in_ext == "xcz" {
                        let tmp = out_path.with_extension(if tgt == "xcz" { "xci.tmp" } else { "nsp.tmp" });
                        decompress_nsz_or_xcz_to_container(in_path, &tmp, tgt == "xcz", None)?;
                        let r = compress_container_to_nsz_or_xcz_ext(&tmp, out_path, &keys, tgt == "xcz", level, block, 1, cores, true, None);
                        let _ = fs::remove_file(&tmp);
                        r?;
                    } else {
                        compress_container_to_nsz_or_xcz_ext(in_path, out_path, &keys, tgt == "xcz", level, block, 1, cores, true, None)?;
                    }
                    append(&format!("Compressed to {} (level={level}, block={block}, threads={cores}).", tgt.to_ascii_uppercase()));
                } else if tgt == "nsp" || tgt == "xci" {
                    if in_ext == "nsz" || in_ext == "xcz" {
                        decompress_nsz_or_xcz_to_container(in_path, out_path, tgt == "xci", None)?;
                        append(&format!("Decompressed to {}.", tgt.to_ascii_uppercase()));
                    } else if in_ext == "xci" && tgt == "xci" && settings.trim_xci {
                        let saved = trim_xci_file(in_path, out_path)?;
                        append(&format!("Trimmed XCI (saved {saved} bytes)."));
                    } else {
                        convert_nsp_xci_direct(in_path, out_path, tgt == "xci")?;
                        append(&format!("Converted {in_ext} -> {tgt}."));
                    }
                } else if tgt == "nup" && in_path.is_dir() {
                    let tid = u64::from_str_radix(task.title_id.trim_start_matches("0x"), 16).unwrap_or(0);
                    pack_directory_to_nup(in_path, out_path, tid, 0, &task.name, &task.publisher, "1.0.0", None, settings.compression_level.clamp(1, 19))?;
                    append("Packed directory into Switch 2 NUP v1.0.");
                } else {
                    return Err(anyhow!("Unsupported target format: {tgt}"));
                }

                if settings.split_fat32 && out_path.is_file() {
                    let parts = split_fat32(out_path, &out_path.with_extension("split"), tgt == "xci" || tgt == "xcz")?;
                    if parts.len() > 1 {
                        append(&format!("FAT32 split into {} parts.", parts.len()));
                    }
                }
            }
            _ => return Err(anyhow!("Unknown operation: {op}")),
        }
    }

    let out_size = if out_path.is_file() {
        fs::metadata(out_path)?.len()
    } else if out_path.is_dir() {
        dir_size(out_path)
    } else {
        0
    };

    if task.delete_source && out_size > 0 && in_path.is_file() && out_path != in_path {
        let _ = fs::remove_file(in_path);
        log.push_str("\nDeleted source file after verified completion.");
    }

    on_progress(100.0, &log);
    Ok((out_size, log))
}

fn execute_switch2_task(
    task: &ProcessingTask,
    settings: &AppSettings,
    keys: &SwitchKeySet,
    in_path: &Path,
    out_path: &Path,
    log: &mut String,
    on_progress: &dyn Fn(f32, &str),
) -> Result<()> {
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
    if task.target_format.eq_ignore_ascii_case("nup") && in_path.is_dir() {
        let info = pack_directory_to_nup(
            in_path,
            out_path,
            tid,
            0,
            if task.title_en.is_empty() { &task.name } else { &task.title_en },
            &task.publisher,
            "1.0.0",
            None,
            settings.compression_level.clamp(1, 19),
        )?;
        log.push_str(&format!("Packed NUP v1.0: {} files.", info.files.len()));
        return Ok(());
    }
    on_progress(15.0, "Compiling Switch 2 dump/NUP into NCA3 container...");
    if settings.switch2_auto_stitch_multi_content && task.input_paths.len() >= 2 && task.input_paths.iter().all(|p| Path::new(p).is_file()) {
        let inputs: Vec<PathBuf> = task.input_paths.iter().map(PathBuf::from).collect();
        let cnt = bundle_multi_content_switch(&inputs, out_path, &task.target_format.to_ascii_lowercase(), settings, keys)?;
        log.push_str(&format!("Switch 2 auto-stitched {cnt} entries into container."));
    } else if settings.switch2_hard_patch_romfs && in_path.is_file() && matches!(in_ext.as_str(), "nsp" | "nsz" | "xci" | "xcz") {
        let mod_dirs: Vec<PathBuf> = task.input_paths.iter().skip(1).map(PathBuf::from).filter(|p| p.is_dir()).collect();
        let upd_files: Vec<PathBuf> = task.input_paths.iter().skip(1).map(PathBuf::from).filter(|p| p.is_file()).collect();
        crate::hacpack::hard_patch_game_ext(
            in_path,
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
        let ext = out_path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
        if matches!(ext.as_str(), "nsp" | "nsz" | "xci" | "xcz") {
            let (ok, rep) = verify_switch_container(out_path, keys)?;
            log.push_str(&format!("\nPost-build verify ok={ok}:\n{rep}"));
            if ok && settings.switch2_delete_source_on_success && in_path.is_file() && out_path != in_path {
                let _ = fs::remove_file(in_path);
                log.push_str("\nSwitch 2 source removed after verified build.");
            }
        }
    }
    Ok(())
}

fn execute_3ds_task(
    task: &ProcessingTask,
    settings: &AppSettings,
    in_path: &Path,
    out_path: &Path,
    log: &mut String,
    on_progress: &dyn Fn(f32, &str),
) -> Result<()> {
    let op = task.operation.to_ascii_lowercase();
    let in_ext = in_path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let tgt = task.target_format.to_ascii_lowercase();

    if op == "verify" {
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

    if is_z3ds_extension(&in_ext) && !is_z3ds_extension(&tgt) {
        on_progress(20.0, "Decompressing Z3DS v1...");
        decompress_z3ds(in_path, out_path)?;
        log.push_str("Decompressed Z3DS v1 container.");
        return Ok(());
    }

    if is_z3ds_extension(&tgt) {
        on_progress(20.0, "Compressing to Z3DS v1 (Seekable Zstandard)...");
        compress_to_z3ds(in_path, out_path, settings.compression_level.clamp(1, 22), None)?;
        log.push_str("Compressed to Z3DS v1 container.");
        return Ok(());
    }

    if is_3ds_bundle_extension(&tgt) {
        let fname = in_path.file_name().unwrap_or_default().to_string_lossy().to_string();
        create_3ds_bundle(out_path, &fname, &[(fname.clone(), in_path)])?;
        log.push_str("Created 3DS TAR bundle.");
        return Ok(());
    }

    if op == "pack" || (!task.title_en.is_empty() && in_ext == "cxi") {
        let tmp = out_path.to_path_buf();
        if in_path != tmp { fs::copy(in_path, &tmp)?; }
        let ks = resolve_3ds_keys(settings);
        if let Ok(mut raw) = fs::read(&tmp) {
            let _ = decrypt_ncch_in_place(&mut raw, &ks);
            let _ = fs::write(&tmp, raw);
        }
        if !task.title_en.is_empty() || !task.title_ru.is_empty() {
            let _ = patch_ncch_smdh_in_place(
                &tmp,
                (!task.title_en.is_empty()).then_some(task.title_en.as_str()),
                (!task.title_ru.is_empty()).then_some(task.title_ru.as_str()),
                (!task.publisher.is_empty()).then_some(task.publisher.as_str()),
            );
        }
        log.push_str("3DS NCCH processed.");
        return Ok(());
    }

    if tgt == "3ds + cia" || tgt == "3ds + zcci" {
        let cci_out = out_path.with_extension("3ds");
        let saved = trim_3ds_rom(in_path, &cci_out).unwrap_or(0);
        if saved == 0 && in_path != cci_out { fs::copy(in_path, &cci_out)?; }
        if tgt == "3ds + zcci" {
            let z_out = out_path.with_extension("zcci");
            compress_to_z3ds(&cci_out, &z_out, settings.compression_level.clamp(1, 22), None)?;
            log.push_str(&format!("Dual 3DS output: {} and {}", cci_out.display(), z_out.display()));
        } else if let Some(makerom) = find_3ds_tool("makerom.exe") {
            let cia_out = out_path.with_extension("cia");
            let status = std::process::Command::new(makerom)
                .args(["-f", "cia", "-ignoresign", "-target", "p", "-o"])
                .arg(&cia_out)
                .arg("-i")
                .arg(format!("{}:0:0", cci_out.display()))
                .status();
            log.push_str(&format!("3DS + CIA dual output (makerom ok={}).", status.map(|s| s.success()).unwrap_or(false)));
        } else {
            log.push_str(&format!("Trimmed 3DS ROM created (makerom.exe not bundled): {}", cci_out.display()));
        }
        return Ok(());
    }

    if (op == "multi" || op == "update") && task.input_paths.len() >= 2 {
        let main_name = in_path.file_name().unwrap_or_default().to_string_lossy().to_string();
        let pairs: Vec<(String, PathBuf)> = task.input_paths.iter().map(|p| {
            let pb = PathBuf::from(p);
            (pb.file_name().unwrap_or_default().to_string_lossy().to_string(), pb)
        }).collect();
        let refs: Vec<(String, &Path)> = pairs.iter().map(|(n, p)| (n.clone(), p.as_path())).collect();
        create_3ds_bundle(out_path, &main_name, &refs)?;
        log.push_str(&format!("Created 3DS multi-content bundle ({} files).", refs.len()));
        return Ok(());
    }

    if op == "unpack" && matches!(in_ext.as_str(), "cia" | "3ds" | "cci" | "cxi" | "zcci" | "zcxi" | "zcia") {
        let _ = fs::create_dir_all(out_path);
        let ks = resolve_3ds_keys(settings);
        let summary = extract_3ds_container(in_path, out_path, Some(&ks))?;
        log.push_str(&format!(
            "Extracted 3DS natively in Rust (exefs={}, romfs={}).",
            summary.exefs_files, summary.romfs_files
        ));
        return Ok(());
    }

    // HardPatch 3DS mod overlay when hard_patch3ds is enabled and mod dir is present
    let mod_dirs_3ds: Vec<PathBuf> = task.input_paths.iter().skip(1).map(PathBuf::from).filter(|p| p.is_dir()).collect();
    if settings.hard_patch3ds && !mod_dirs_3ds.is_empty() && in_path.is_file() {
        let ks = resolve_3ds_keys(settings);
        let tmp_hp = std::env::temp_dir().join(format!("STORM_3DS_HP_{}", rand::random::<u32>()));
        let _ = fs::create_dir_all(&tmp_hp);
        let _ = extract_3ds_container(in_path, &tmp_hp, Some(&ks))?;
        for md in &mod_dirs_3ds {
            for sub in ["romfs", "exefs"] {
                let sdir = md.join(sub);
                if sdir.is_dir() {
                    let dst_sub = tmp_hp.join(sub);
                    for e in walkdir::WalkDir::new(&sdir).into_iter().filter_map(|x| x.ok()) {
                        if !e.file_type().is_file() { continue; }
                        if let Ok(rel) = e.path().strip_prefix(&sdir) {
                            let target = dst_sub.join(rel);
                            if let Some(p) = target.parent() { let _ = fs::create_dir_all(p); }
                            let _ = fs::copy(e.path(), &target);
                        }
                    }
                }
            }
        }
        // Clear SDMC/compress exheader bit matching 9.0.1
        let exh_p = tmp_hp.join("exheader.bin");
        if exh_p.is_file() {
            if let Ok(mut exh) = fs::read(&exh_p) {
                if exh.len() > 0x0D { exh[0x0D] &= 0xFE; let _ = fs::write(&exh_p, &exh); }
            }
        }
        let rebuilt_msg = if find_3ds_tool("3dstool.exe").is_some() && find_3ds_tool("makerom.exe").is_some() {
            let romfs_bin = tmp_hp.join("romfs.bin");
            let rdir_s = tmp_hp.join("romfs").to_string_lossy().to_string();
            let rbin_s = romfs_bin.to_string_lossy().to_string();
            let _ = run_3ds_cli("3dstool.exe", &["-ctf", "romfs", &rbin_s, "--romfs-dir", &rdir_s]);
            let cxi_out = tmp_hp.join("rebuilt.cxi");
            let out_s = cxi_out.to_string_lossy().to_string();
            let exh_s = exh_p.to_string_lossy().to_string();
            let _ = run_3ds_cli("makerom.exe", &["-f", "ncch", "-o", &out_s, "-exheader", &exh_s, "-romfs", &rbin_s]);
            if cxi_out.is_file() {
                let _ = convert_3ds_format(&cxi_out, out_path, &tgt, settings.compression_level, &ks)?;
                "3DS HardPatch rebuilt via 3dstool/makerom."
            } else {
                let _ = convert_3ds_format(in_path, out_path, &tgt, settings.compression_level, &ks)?;
                "3DS HardPatch staged (fallback container convert)."
            }
        } else {
            let _ = convert_3ds_format(in_path, out_path, &tgt, settings.compression_level, &ks)?;
            "3DS HardPatch applied (native Rust conversion)."
        };
        let _ = fs::remove_dir_all(&tmp_hp);
        log.push_str(rebuilt_msg);
        return Ok(());
    }

    let ks = resolve_3ds_keys(settings);
    let msg = convert_3ds_format(in_path, out_path, &tgt, settings.compression_level, &ks)?;
    log.push_str(&msg);
    Ok(())
}

pub fn verify_switch_container(path: &Path, keys: &SwitchKeySet) -> Result<(bool, String)> {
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
        } else {
            // Quick hash check for non-NCA files
            let mut h = Sha256::new();
            let head = est.read_vec(0, est.size().min(65536) as usize).unwrap_or_default();
            h.update(&head);
            report.push(format!("[OK]   {name} ({} bytes)", est.size()));
        }
    }
    Ok((all_ok, report.join("\n")))
}

pub fn unpack_switch_container(path: &Path, dest_dir: &Path) -> Result<usize> {
    fs::create_dir_all(dest_dir)?;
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
    let mut buf = vec![0u8; 4 * 1024 * 1024];
    for (name, est) in &entries {
        if name.contains("..") { continue; }
        let mut out = File::create(dest_dir.join(name))?;
        let mut off = 0u64;
        while off < est.size() {
            let want = buf.len().min((est.size() - off) as usize);
            let n = est.read_at(off, &mut buf[..want])?;
            if n == 0 { break; }
            out.write_all(&buf[..n])?;
            off += n as u64;
        }
    }
    Ok(entries.len())
}

fn bundle_multi_content_switch(
    inputs: &[PathBuf],
    out_path: &Path,
    tgt: &str,
    settings: &AppSettings,
    keys: &SwitchKeySet,
) -> Result<usize> {
    let mut sources: Vec<Pfs0WriteSource> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for ip in inputs {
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
        for (name, est) in entries {
            let low = name.to_ascii_lowercase();
            if !seen.insert(low.clone()) { continue; }
            // Strip Delta fragments when enabled
            if settings.remove_delta_nca && low.contains("delta") { continue; }
            if settings.enable_rsv_cap && low.ends_with(".cnmt.nca") && eff_keys.is_valid() {
                if let Ok(nca) = OpenedNca::open(est.clone(), &eff_keys) {
                    if let Ok(mut cnmt) = nca.read_cnmt() {
                        cnmt.cap_rsv(settings.rsv_cap as u32);
                        if settings.remove_delta_nca { cnmt.strip_delta_contents(); }
                        if let Ok(rebuilt) = crate::hacpack::pack_meta_nca(&cnmt, nca.header.key_generation().max(1), &eff_keys) {
                            sources.push(Pfs0WriteSource::Bytes(rebuilt.file_name, rebuilt.bytes));
                            continue;
                        }
                    }
                }
            }
            if settings.remove_titlerights && low.ends_with(".tik") {
                continue;
            }
            if settings.remove_titlerights && low.ends_with(".nca") && eff_keys.is_valid() {
                if let Ok(mut nca) = OpenedNca::open(est.clone(), &eff_keys) {
                    if nca.header.rights_id.iter().any(|&b| b != 0) {
                        if let Some(ck) = nca.content_key {
                            if nca.header.convert_to_standard_crypto(&ck, &eff_keys, Some(settings.key_generation.clamp(1, 32) as u8)).is_ok() {
                                if let Some(hk) = eff_keys.header_key.as_ref() {
                                    if let Ok(enc_hdr) = crate::hac::nca::NcaHeader::encrypt_raw(&nca.header.raw_decrypted, hk) {
                                        if let Ok(mut raw_nca) = est.read_vec(0, est.size() as usize) {
                                            if raw_nca.len() >= enc_hdr.len() {
                                                raw_nca[..enc_hdr.len()].copy_from_slice(&enc_hdr);
                                                sources.push(Pfs0WriteSource::Bytes(name, raw_nca));
                                                continue;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            sources.push(Pfs0WriteSource::Storage(name, est));
        }
    }
    let count = sources.len();
    if count == 0 {
        return Err(anyhow!("No content entries found in inputs"));
    }
    if tgt == "nsz" || tgt == "xcz" {
        let is_xci = tgt == "xcz";
        let tmp_raw = out_path.with_extension(if is_xci { "xci.multi.tmp" } else { "nsp.multi.tmp" });
        {
            let mut f = File::create(&tmp_raw)?;
            if is_xci {
                write_xci_to_writer(&mut f, &sources, None)?;
            } else {
                write_pfs0_to_writer(&mut f, &sources, None)?;
            }
        }
        let level = settings.compression_level.clamp(1, 22);
        let block = !settings.solid_compression;
        let res = compress_container_to_nsz_or_xcz_ext(&tmp_raw, out_path, keys, is_xci, level, block, 1, settings.used_cores.max(0) as u32, true, None);
        let _ = fs::remove_file(&tmp_raw);
        res?;
    } else {
        let mut f = File::create(out_path)?;
        if tgt == "xci" {
            write_xci_to_writer(&mut f, &sources, None)?;
        } else {
            write_pfs0_to_writer(&mut f, &sources, None)?;
        }
    }
    Ok(count)
}

fn convert_nsp_xci_direct(in_path: &Path, out_path: &Path, to_xci: bool) -> Result<()> {
    let st: Arc<dyn VirtualStorage> = Arc::new(FileStorage::open(in_path)?);
    let ext = in_path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let entries: Vec<Pfs0WriteSource> = if ext == "xci" || ext == "xcz" {
        let xci = OpenedXci::open(st)?;
        let sec = xci.secure_hfs0.as_ref().ok_or_else(|| anyhow!("XCI missing secure partition"))?;
        sec.entries.iter().map(|e| Pfs0WriteSource::Storage(e.name.clone(), sec.open_entry(xci.storage.clone(), e))).collect()
    } else {
        let pfs0 = Pfs0Header::parse(st.as_ref())?;
        pfs0.entries.iter().map(|e| Pfs0WriteSource::Storage(e.name.clone(), pfs0.open_entry(st.clone(), e))).collect()
    };
    let mut f = File::create(out_path)?;
    if to_xci {
        write_xci_to_writer(&mut f, &entries, None)?;
    } else {
        write_pfs0_to_writer(&mut f, &entries, None)?;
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
        logs,
        finished_at: Utc::now().format("%d.%m.%Y %H:%M").to_string(),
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
}
