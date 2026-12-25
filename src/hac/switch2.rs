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
}

/// Detects whether a directory looks like a Switch 2 / Switch loose dump (`exefs/`, `romfs/`).
pub fn is_dump_directory(path: &Path) -> bool {
    if !path.is_dir() {
        return false;
    }
    let has_exefs = path.join("exefs").is_dir() || path.join("ExeFS").is_dir();
    let has_romfs = path.join("romfs").is_dir() || path.join("RomFS").is_dir();
    if has_exefs || has_romfs {
        return true;
    }
    // Nested base/ subdir
    for entry in fs::read_dir(path).into_iter().flatten().flatten() {
        let p = entry.path();
        if p.is_dir() && (p.join("exefs").is_dir() || p.join("romfs").is_dir()) {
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

        let exefs_dir = if work_dir.join("exefs").is_dir() {
            work_dir.join("exefs")
        } else if work_dir.join("ExeFS").is_dir() {
            work_dir.join("ExeFS")
        } else {
            work_dir.clone()
        };

        let romfs_dir = if work_dir.join("romfs").is_dir() {
            Some(work_dir.join("romfs"))
        } else if work_dir.join("RomFS").is_dir() {
            Some(work_dir.join("RomFS"))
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

        let romfs_files = if let Some(rd) = romfs_dir {
            collect_dir_for_romfs(&rd)?
        } else {
            BTreeMap::new()
        };

        let nacp = build_nacp(
            &opts.title_en,
            opts.title_ru.as_deref(),
            &opts.publisher,
            &opts.display_version,
            opts.title_id,
        );
        let icon_bytes = ["icon_AmericanEnglish.dat", "icon.jpg", "icon.png"]
            .iter()
            .map(|n| work_dir.join(n))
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
        };
        let _ = RomFsInputSource::Bytes(Vec::new());
        hacpack::pack_game_container(&pack_opts, keys, on_progress)
    })();

    let _ = fs::remove_dir_all(&tmp_dir);
    res
}
