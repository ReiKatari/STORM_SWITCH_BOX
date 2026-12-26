//! Switch 2 (Ounce / NVN2) Dump Compiler: turns loose dump folders or NUP v1.0 containers
//! into standard NCA3 NSP/NSZ/XCI/XCZ packages using our native Rust hacPack pipeline.
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{anyhow, Result};

use crate::hac::keys::SwitchKeySet;
use crate::hac::nacp::build_nacp;
use crate::hac::npdm::normalize_switch2_npdm_for_nca3;
use crate::hac::nup::{extract_nup, inspect_nup};
use crate::hac::romfs::{collect_dir_for_romfs, RomFsInputSource};
use crate::hacpack::{self, PackGameOptions};

#[derive(Debug, Clone)]
pub struct Switch2CompileOptions {
    pub input_path: std::path::PathBuf,
    pub output_path: std::path::PathBuf,
    pub title_id: u64,
    pub title_en: String,
    pub title_ru: Option<String>,
    pub publisher: String,
    pub display_version: String,
    pub version_num: u32,
    pub key_generation: u8,
    pub output_format: String, // "nsp", "nsz", "xci", "xcz"
    pub compress_level: i32,
    pub patch_min_required_os: bool,
    pub inject_dlc_unlocker: bool,
    pub strip_personalized_tickets: bool,
    pub normalize_npdm: bool,
    pub block_compression: bool,
    pub block_size_mb: i32,
    pub threads: i32,
    pub smart_shrink: bool,
    pub zstd_romfs: bool,
    pub auto_inject_mods: bool,
    pub mods_folder: Option<std::path::PathBuf>,
}

impl Default for Switch2CompileOptions {
    fn default() -> Self {
        Self {
            input_path: std::path::PathBuf::new(),
            output_path: std::path::PathBuf::new(),
            title_id: 0x0400_0000_0000_0000,
            title_en: String::new(),
            title_ru: None,
            publisher: String::new(),
            display_version: "1.0.0".into(),
            version_num: 0,
            key_generation: 19,
            output_format: "nsz".into(),
            compress_level: 18,
            patch_min_required_os: false,
            inject_dlc_unlocker: false,
            strip_personalized_tickets: true,
            normalize_npdm: true,
            block_compression: true,
            block_size_mb: 1,
            threads: 0,
            smart_shrink: true,
            zstd_romfs: true,
            auto_inject_mods: false,
            mods_folder: None,
        }
    }
}

fn has_exefs_or_romfs(dir: &Path) -> bool {
    dir.join("exefs").is_dir()
        || dir.join("ExeFS").is_dir()
        || dir.join("romfs").is_dir()
        || dir.join("RomFS").is_dir()
}

fn resolve_dump_root(work_dir: &Path) -> std::path::PathBuf {
    if has_exefs_or_romfs(work_dir) {
        return work_dir.to_path_buf();
    }
    for name in ["base", "basedata", "Base", "BaseData"] {
        let sub = work_dir.join(name);
        if sub.is_dir() && has_exefs_or_romfs(&sub) {
            return sub;
        }
    }
    if let Ok(rd) = fs::read_dir(work_dir) {
        let mut subs: Vec<std::path::PathBuf> = rd
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.is_dir() && has_exefs_or_romfs(p))
            .collect();
        subs.sort();
        if let Some(first) = subs.into_iter().next() {
            return first;
        }
    }
    work_dir.to_path_buf()
}

/// Detects whether a directory looks like a Switch 2 / Switch loose dump (`exefs/`, `romfs/`).
pub fn is_dump_directory(path: &Path) -> bool {
    if !path.is_dir() {
        return false;
    }
    if has_exefs_or_romfs(path) {
        return true;
    }
    // Nested base/ or basedata/ or immediate subdir
    for entry in fs::read_dir(path).into_iter().flatten().flatten() {
        let p = entry.path();
        if p.is_dir() && has_exefs_or_romfs(&p) {
            return true;
        }
    }
    false
}

/// Compiles a Switch 2 dump folder or `.nup` container into NSP/NSZ/XCI/XCZ via native Rust hacPack.
pub fn compile_switch2_to_container(
    opts: &Switch2CompileOptions,
    keys: &SwitchKeySet,
    on_progress: Option<&dyn Fn(u64, u64)>,
) -> Result<()> {
    let tmp_dir = std::env::temp_dir().join(format!("STORM_SW2_{}", rand::random::<u32>()));
    fs::create_dir_all(&tmp_dir)?;

    let res = (|| -> Result<()> {
        let work_dir = if opts.input_path.is_file()
            && opts.input_path.extension().and_then(|e| e.to_str()).map(|s| s.eq_ignore_ascii_case("nup")).unwrap_or(false)
        {
            let info = inspect_nup(&opts.input_path)?;
            let ex = tmp_dir.join("nup_extracted");
            extract_nup(&opts.input_path, &ex)?;
            // If icon was stored in NUP TLV, save it for Control NCA
            if let Some(pkg) = info.packages.first() {
                if let Some(ref ic) = pkg.icon {
                    let _ = fs::write(ex.join("icon_AmericanEnglish.dat"), ic);
                }
            }
            ex
        } else if opts.input_path.is_dir() {
            opts.input_path.clone()
        } else {
            return Err(anyhow!("Unsupported Switch 2 input: {}", opts.input_path.display()));
        };

        let dump_root = resolve_dump_root(&work_dir);

        let exefs_dir = if dump_root.join("exefs").is_dir() {
            dump_root.join("exefs")
        } else if dump_root.join("ExeFS").is_dir() {
            dump_root.join("ExeFS")
        } else {
            dump_root.clone()
        };

        let romfs_dir = if dump_root.join("romfs").is_dir() {
            Some(dump_root.join("romfs"))
        } else if dump_root.join("RomFS").is_dir() {
            Some(dump_root.join("RomFS"))
        } else {
            None
        };

        let mut exefs_files = BTreeMap::new();
        if exefs_dir.is_dir() {
            for e in fs::read_dir(&exefs_dir)? {
                let e = e?;
                if e.file_type()?.is_file() {
                    let name = e.file_name().to_string_lossy().to_string();
                    let mut data = fs::read(e.path())?;
                    if opts.normalize_npdm && name.eq_ignore_ascii_case("main.npdm") {
                        if let Ok(norm) = normalize_switch2_npdm_for_nca3(&data) {
                            data = norm;
                        }
                    }
                    exefs_files.insert(name, data);
                }
            }
        }

        let mut romfs_files = if let Some(rd) = romfs_dir {
            collect_dir_for_romfs(&rd)?
        } else {
            BTreeMap::new()
        };

        // Real Zstd RomFS handling: stream-decompress .zst frames inside tmp_dir (never mutating input)
        if opts.zstd_romfs {
            let zst_dir = tmp_dir.join("_unzst");
            let zst_entries: Vec<(String, std::path::PathBuf)> = romfs_files
                .iter()
                .filter(|(k, _)| k.to_ascii_lowercase().ends_with(".zst"))
                .filter_map(|(k, v)| match v {
                    RomFsInputSource::File(p, _) => Some((k.clone(), p.clone())),
                    _ => None,
                })
                .collect();
            for (idx, (k, p)) in zst_entries.into_iter().enumerate() {
                if let Ok(mut rf) = fs::File::open(&p) {
                    use std::io::Read;
                    let mut magic = [0u8; 4];
                    if rf.read_exact(&mut magic).is_ok() && magic == [0x28, 0xB5, 0x2F, 0xFD] {
                        let _ = fs::create_dir_all(&zst_dir);
                        let out_p = zst_dir.join(format!("asset_{idx}.bin"));
                        if let Ok(src_f) = fs::File::open(&p) {
                            if let (Ok(mut dec), Ok(mut dst_f)) = (
                                zstd::stream::read::Decoder::new(std::io::BufReader::new(src_f)),
                                fs::File::create(&out_p),
                            ) {
                                if let Ok(written) = std::io::copy(&mut dec, &mut dst_f) {
                                    let new_key = k[..k.len() - 4].to_string();
                                    romfs_files.remove(&k);
                                    romfs_files.insert(new_key, RomFsInputSource::File(out_p, written));
                                }
                            }
                        }
                    }
                }
            }
        }

        // Optional Switch 2 auto-inject mods folder ({mods_folder}/{TitleID}/)
        if opts.auto_inject_mods {
            if let Some(ref mroot) = opts.mods_folder {
                let tid_dir = mroot.join(format!("{:016X}", opts.title_id));
                let target_dir = if tid_dir.is_dir() { tid_dir } else { mroot.clone() };
                if target_dir.is_dir() {
                    let mod_rfs = target_dir.join("romfs");
                    if mod_rfs.is_dir() {
                        if let Ok(extra) = collect_dir_for_romfs(&mod_rfs) {
                            for (k, v) in extra {
                                romfs_files.insert(k, v);
                            }
                        }
                    }
                    let mod_exe = target_dir.join("exefs");
                    if mod_exe.is_dir() {
                        for e in fs::read_dir(&mod_exe).into_iter().flatten().flatten() {
                            if e.file_type().map(|t| t.is_file()).unwrap_or(false) {
                                let name = e.file_name().to_string_lossy().to_string();
                                if let Ok(data) = fs::read(e.path()) {
                                    exefs_files.insert(name, data);
                                }
                            }
                        }
                    }
                }
            }
        }

        // Optional Switch 2 Smart Shrink: prune temp/junk entries before packing
        if opts.smart_shrink {
            romfs_files.retain(|k, _| {
                let low = k.to_ascii_lowercase();
                !low.ends_with(".bak") && !low.ends_with(".tmp") && !low.ends_with(".orig")
                    && !low.ends_with("/thumbs.db") && !low.ends_with("/.ds_store")
            });
        }

        let nacp = build_nacp(
            &opts.title_en,
            opts.title_ru.as_deref(),
            &opts.publisher,
            &opts.display_version,
            opts.title_id,
        );
        let icon_bytes = [
            dump_root.join("icon_AmericanEnglish.dat"),
            dump_root.join("control").join("icon_AmericanEnglish.dat"),
            dump_root.join("icon.jpg"),
            dump_root.join("icon.png"),
            work_dir.join("icon_AmericanEnglish.dat"),
            work_dir.join("icon.jpg"),
            work_dir.join("icon.png"),
        ]
        .into_iter()
        .find(|p| p.is_file())
        .and_then(|p| fs::read(p).ok());

        let pack_opts = PackGameOptions {
            title_id: opts.title_id,
            version: opts.version_num,
            key_generation: opts.key_generation,
            exefs_files,
            romfs_files,
            nacp_bytes: nacp,
            icon_bytes,
            output_path: opts.output_path.clone(),
            output_format: opts.output_format.clone(),
            compress_level: opts.compress_level,
            rsv_cap: opts.patch_min_required_os.then_some(268_435_656),
            strip_titlerights: opts.strip_personalized_tickets,
            block_compression: opts.block_compression,
            block_size_mb: opts.block_size_mb.max(1) as u32,
            threads: opts.threads.max(0) as u32,
        };
        hacpack::pack_game_container(&pack_opts, keys, on_progress)?;

        // Wire pack_dlc_unlocker_nsp when requested (companion DLC unlocker NSP for base TitleID)
        if opts.inject_dlc_unlocker && opts.title_id != 0 {
            let dlc_tid = (opts.title_id & !0xFFF) + 0x1001;
            let stem = opts.output_path.file_stem().and_then(|s| s.to_str()).unwrap_or("game");
            let dlc_out = opts.output_path.with_file_name(format!("{stem}_[DLC_Unlocker].nsp"));
            let _ = hacpack::pack_dlc_unlocker_nsp(
                dlc_tid,
                opts.title_id & !0xFFF,
                opts.key_generation,
                &dlc_out,
                keys,
            );
        }
        Ok(())
    })();

    let _ = fs::remove_dir_all(&tmp_dir);
    res
}
