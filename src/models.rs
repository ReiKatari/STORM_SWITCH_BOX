//! Shared data models for STORM SWITCH BOX 11.0.0 (with seamless legacy settings migration).
use std::collections::HashMap;
use serde::{Deserialize, Serialize};

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct SnapMaxRect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub visible: bool,
}

impl SnapMaxRect {
    pub fn contains_client_point(&self, px: i32, py: i32) -> bool {
        self.visible
            && self.w > 0
            && self.h > 0
            && px >= self.x
            && px < self.x + self.w
            && py >= self.y
            && py < self.y + self.h
    }
}

pub const CANONICAL_THEMES: &[&str] = &[
    "day",
    "night",
    "midnight",
    "dream",
    "elements",
    "gothic",
    "energy",
    "blade",
    "electro",
    "fantasy",
    "cyberpunk_2077",
    "warhammer_40k",
    "city",
];

pub fn normalize_theme_id(raw: &str) -> &'static str {
    let low = raw.trim().to_ascii_lowercase();
    match low.as_str() {
        "t01" | "storm day" | "day" | "light" => "day",
        "t02" | "storm night" | "night" | "oled" | "storm dark" | "dark" => "night",
        "t03" | "storm midnight" | "midnight" => "midnight",
        "t04" | "storm dream" | "dream" => "dream",
        "t05" | "storm elements" | "elements" | "storm elemental" | "elemental" => "elements",
        "t06" | "storm gothic" | "gothic" => "gothic",
        "t07" | "storm energy" | "energy" | "storm" | "storm aurora" | "aurora" => "energy",
        "t08" | "storm blade" | "blade" => "blade",
        "t09" | "storm electro" | "electro" => "electro",
        "t10" | "storm fantasy" | "fantasy" => "fantasy",
        "t11" | "storm cyberpunk 2077" | "storm cyberpunk" | "cyberpunk_2077" | "cyberpunk 2077" | "cyberpunk" => "cyberpunk_2077",
        "t12" | "storm warhammer 40k" | "storm warhammer" | "warhammer_40k" | "warhammer 40k" | "warhammer" => "warhammer_40k",
        "t13" | "storm city" | "city" => "city",
        _ => "midnight",
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct AppSettings {
    pub version: String,
    #[serde(rename = "SchemaVersion", default)]
    pub schema_version: u32,
    pub language: String,
    pub window_width: i32,
    pub window_height: i32,
    pub window_x: Option<i32>,
    pub window_y: Option<i32>,
    pub window_maximized: bool,
    #[serde(rename = "AppFont", alias = "Font")]
    pub app_font: String,
    #[serde(rename = "AppTheme", alias = "Theme")]
    pub app_theme: String,
    #[serde(rename = "AccentColorTheme", alias = "Accent")]
    pub accent_color_theme: String,
    #[serde(rename = "NavStructure", alias = "NavigationStructure", default = "default_nav_structure")]
    pub nav_structure: String,
    #[serde(rename = "IconPack", default = "default_icon_pack")]
    pub icon_pack: String,
    #[serde(rename = "LayoutView", default = "default_layout_view")]
    pub layout_view: String,
    #[serde(rename = "IconOnlyNav", alias = "SidebarIconOnly", default = "default_false")]
    pub icon_only_nav: bool,
    #[serde(rename = "ReducedMotion", default = "default_false")]
    pub reduced_motion: bool,
    #[serde(rename = "FrostedGlass", default = "default_true")]
    pub frosted_glass: bool,
    #[serde(rename = "OpticalDotGrid", default = "default_true")]
    pub optical_dot_grid: bool,
    #[serde(rename = "GlassBlur", default = "default_glass_blur")]
    pub glass_blur: i32,
    pub sync_ecosystem_profile: bool,
    pub enable_sound_notifications: bool,
    pub minimize_to_tray_on_close: bool,
    pub ui_scale: String,
    pub sidebar_collapsed: bool,
    pub sidebar_width: i32,
    pub settings_modal_w: i32,
    pub settings_modal_h: i32,
    pub skipped_app_update_version: String,
    pub emulator_directories: Vec<String>,
    // Switch settings
    pub compression_level: i32,
    pub key_generation: i32,
    pub rsv_cap: i64,
    pub enable_rsv_cap: bool,
    pub complex_folders: bool,
    pub smart_processing: bool,
    pub multi_content_build_mode: String,
    pub delete_source_on_success: bool,
    pub trim_xci: bool,
    pub remove_titlerights: bool,
    pub remove_delta_nca: bool,
    #[serde(default, rename = "UnpackStitched")]
    pub unpack_stitched: bool,
    pub optimize_mod_assets: bool,
    pub split_fat32: bool,
    pub solid_compression: bool,
    pub auto_inject_60fps_patches: bool,
    pub enable_dlc_completeness_check: bool,
    pub keep_languages: Vec<String>,
    pub used_cores: i32,
    pub concurrent_tasks: i32,
    pub keys_version: String,
    pub keys_path: String,
    // Switch 2 settings
    pub switch2_keys_path: String,
    pub switch2_title_keys_path: String,
    pub switch2_output_format: String,
    pub switch2_block_compression: bool,
    pub switch2_compression_level: i32,
    pub switch2_block_size_mb: i32,
    pub switch2_threads: i32,
    pub switch2_smart_shrink: bool,
    pub switch2_auto_stitch_multi_content: bool,
    pub switch2_hard_patch_romfs: bool,
    pub switch2_zstd_romfs: bool,
    pub switch2_auto_inject_mods: bool,
    pub switch2_mods_folder: String,
    pub switch2_dlc_unlocker: bool,
    pub switch2_strip_personalized_tickets: bool,
    pub switch2_patch_min_required_os: bool,
    pub switch2_verify_integrity_after_build: bool,
    pub switch2_delete_source_on_success: bool,
    pub output_folder_switch2: String,
    pub switch2_downloads_folder: String,
    // 3DS settings
    pub keys_path3ds: String,
    pub default_format3ds: String,
    pub hard_patch3ds: bool,
    #[serde(default, skip_serializing_if = "is_zero_i32")]
    pub selected_format_index3ds: i32,
    pub watch_folder3ds: String,
    pub enable_watch_folder3ds: bool,
    pub watch_folder_action3ds: String,
    pub watch_folder_format3ds: String,
    pub output_folder3ds: String,
    // Platform & navigation
    #[serde(default, skip_serializing_if = "is_zero_i32")]
    pub selected_platform_index: i32,
    #[serde(default, skip_serializing_if = "is_zero_i32")]
    pub selected_settings_tab: i32,
    pub watch_folder_switch: String,
    pub enable_watch_folder_switch: bool,
    pub watch_folder_action_switch: String,
    pub watch_folder_format_switch: String,
    pub auto_download_covers: bool,
    #[serde(default, skip_serializing_if = "is_zero_i32")]
    pub selected_format_index: i32,
    pub output_folder: String,
    pub sdmc_archive_folder: String,
    // Catalog
    pub catalog_folders: Vec<String>,
    pub catalog_recursive_folders: Vec<String>,
    #[serde(default, rename = "LibraryEnabled")]
    pub library_enabled: bool,
    #[serde(default)]
    pub version_overrides: HashMap<String, String>,
    pub skipped_ru_tracker_updates: HashMap<String, String>,
    pub custom_title_overrides: HashMap<String, CustomTitleOverride>,
    // UI state
    pub task_panel_visible: bool,
    pub log_panel_height: i32,
    pub column_visibility: HashMap<String, bool>,
    #[serde(default)]
    pub column_widths: HashMap<String, i32>,
    #[serde(default)]
    pub last_out_paths: HashMap<String, String>,
    // RuTracker
    pub ru_tracker_mirror: String,
    pub ru_tracker_use_doh: bool,
    pub ru_tracker_proxy: String,
    pub ru_tracker_username: String,
    pub ru_tracker_cookie: String, // DPAPI encrypted on Windows
    pub ru_tracker_cf_clearance: String, // DPAPI encrypted on Windows
    pub ru_tracker_user_agent: String,
    pub ru_tracker_download_folder: String,
    pub ru_tracker_auto_build_task: bool,
    #[serde(default = "default_false")]
    pub ru_tracker_delete_source_on_success: bool,
    pub ru_tracker_speed_limit_mode: String,
    #[serde(default, alias = "RuTrackerDownloadSpeedLimitMb")]
    pub ru_tracker_global_speed_limit_mb_per_sec: f64,
    pub ru_tracker_reserve_mbps: f32,
    pub ru_tracker_max_download_mbps: i32,
    pub ru_tracker_max_upload_mbps: i32,
    pub ru_tracker_max_concurrent_downloads: i32,
    pub ru_tracker_max_concurrent_builds: i32,
    pub ru_tracker_auto_seed: bool,
    #[serde(rename = "RuTrackerModalW", default = "default_rt_modal_w")]
    pub ru_tracker_modal_w: i32,
    #[serde(rename = "RuTrackerModalH", default = "default_rt_modal_h")]
    pub ru_tracker_modal_h: i32,
}

fn default_false() -> bool { false }
fn default_true() -> bool { true }
fn default_glass_blur() -> i32 { 18 }
fn is_zero_i32(v: &i32) -> bool { *v == 0 }
fn default_rt_modal_w() -> i32 { 1240 }
fn default_rt_modal_h() -> i32 { 800 }
fn default_nav_structure() -> String { "s1".to_string() }
fn default_icon_pack() -> String { "sculpted_toy_hd".to_string() }
fn default_layout_view() -> String { "flagship".to_string() }

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct CustomTitleOverride {
    pub title_en: String,
    pub title_ru: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            version: APP_VERSION.to_string(),
            schema_version: 11,
            language: "auto".to_string(),
            window_width: 1280,
            window_height: 800,
            window_x: None,
            window_y: None,
            window_maximized: false,
            app_font: "century".to_string(),
            app_theme: "midnight".to_string(),
            accent_color_theme: "violet".to_string(),
            nav_structure: "s1".to_string(),
            icon_pack: "sculpted_toy_hd".to_string(),
            layout_view: "flagship".to_string(),
            icon_only_nav: false,
            reduced_motion: false,
            frosted_glass: true,
            optical_dot_grid: true,
            glass_blur: 18,
            sync_ecosystem_profile: true,
            enable_sound_notifications: false,
            minimize_to_tray_on_close: true,
            ui_scale: "auto".to_string(),
            sidebar_collapsed: false,
            sidebar_width: 224,
            settings_modal_w: 920,
            settings_modal_h: 650,
            skipped_app_update_version: String::new(),
            emulator_directories: Vec::new(),
            compression_level: 19,
            key_generation: 19,
            rsv_cap: 268_435_656,
            enable_rsv_cap: false,
            complex_folders: true,
            smart_processing: true,
            multi_content_build_mode: "Smart".to_string(),
            delete_source_on_success: false,
            trim_xci: true,
            remove_titlerights: false,
            remove_delta_nca: true,
            unpack_stitched: false,
            optimize_mod_assets: false,
            split_fat32: false,
            solid_compression: false,
            auto_inject_60fps_patches: false,
            enable_dlc_completeness_check: true,
            keep_languages: Vec::new(),
            used_cores: 4,
            concurrent_tasks: 2,
            keys_version: String::new(),
            keys_path: String::new(),
            switch2_keys_path: String::new(),
            switch2_title_keys_path: String::new(),
            switch2_output_format: "nsz".to_string(),
            switch2_block_compression: true,
            switch2_compression_level: 18,
            switch2_block_size_mb: 1,
            switch2_threads: 4,
            switch2_smart_shrink: true,
            switch2_auto_stitch_multi_content: true,
            switch2_hard_patch_romfs: true,
            switch2_zstd_romfs: true,
            switch2_auto_inject_mods: true,
            switch2_mods_folder: String::new(),
            switch2_dlc_unlocker: false,
            switch2_strip_personalized_tickets: true,
            switch2_patch_min_required_os: false,
            switch2_verify_integrity_after_build: true,
            switch2_delete_source_on_success: false,
            output_folder_switch2: String::new(),
            switch2_downloads_folder: String::new(),
            keys_path3ds: String::new(),
            default_format3ds: "zcci".to_string(),
            hard_patch3ds: false,
            selected_format_index3ds: 0,
            watch_folder3ds: String::new(),
            enable_watch_folder3ds: false,
            watch_folder_action3ds: "convert".to_string(),
            watch_folder_format3ds: "zcci".to_string(),
            output_folder3ds: String::new(),
            selected_platform_index: 0,
            selected_settings_tab: 0,
            watch_folder_switch: String::new(),
            enable_watch_folder_switch: false,
            watch_folder_action_switch: "convert".to_string(),
            watch_folder_format_switch: "nsz".to_string(),
            auto_download_covers: true,
            selected_format_index: 0,
            output_folder: String::new(),
            sdmc_archive_folder: String::new(),
            catalog_folders: Vec::new(),
            catalog_recursive_folders: Vec::new(),
            library_enabled: false,
            version_overrides: HashMap::new(),
            skipped_ru_tracker_updates: HashMap::new(),
            custom_title_overrides: HashMap::new(),
            task_panel_visible: true,
            log_panel_height: 190,
            column_visibility: HashMap::new(),
            column_widths: HashMap::new(),
            last_out_paths: HashMap::new(),
            ru_tracker_mirror: "https://rutracker.org".to_string(),
            ru_tracker_use_doh: true,
            ru_tracker_proxy: String::new(),
            ru_tracker_username: String::new(),
            ru_tracker_cookie: String::new(),
            ru_tracker_cf_clearance: String::new(),
            ru_tracker_user_agent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36".to_string(),
            ru_tracker_download_folder: String::new(),
            ru_tracker_auto_build_task: true,
            ru_tracker_delete_source_on_success: false,
            ru_tracker_speed_limit_mode: "AutoHeadroom".to_string(),
            ru_tracker_global_speed_limit_mb_per_sec: 0.0,
            ru_tracker_reserve_mbps: 2.0,
            ru_tracker_max_download_mbps: 0,
            ru_tracker_max_upload_mbps: 0,
            ru_tracker_max_concurrent_downloads: 4,
            ru_tracker_max_concurrent_builds: 2,
            ru_tracker_auto_seed: false,
            ru_tracker_modal_w: 1240,
            ru_tracker_modal_h: 800,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProcessingTask {
    pub id: String,
    pub name: String,
    pub platform: String,      // "switch" | "switch2" | "3ds"
    pub operation: String,     // "update" | "unpack" | "pack" | "convert" | "multi" | "homebrew" | "verify"
    pub input_paths: Vec<String>,
    pub output_path: String,
    pub source_format: String,
    pub target_format: String,
    pub status: String,        // "pending" | "running" | "paused" | "completed" | "failed" | "cancelled"
    pub progress: f32,         // 0..100
    pub input_size: u64,
    pub output_size: u64,
    pub logs: String,
    pub title_en: String,
    pub title_ru: String,
    pub publisher: String,
    pub title_id: String,
    pub icon_base64: String,
    pub build_mode: String,    // "Smart" | "HardPatch" | "MultiContent"
    pub delete_source: bool,
    pub created_at: String,
    #[serde(default)]
    pub mod_paths: Vec<String>,
    #[serde(default)]
    pub speed_bps: u64,
    #[serde(default)]
    pub eta_secs: u64,
    #[serde(default)]
    pub files_count: u32,
    #[serde(default)]
    pub has_romfs: bool,
    #[serde(default)]
    pub has_exefs: bool,
    #[serde(default)]
    pub compression_label: String,
    #[serde(default)]
    pub display_version: String,
    #[serde(default)]
    pub verify_ok: Option<bool>,
    #[serde(default)]
    pub verify_type: String,
    #[serde(default)]
    pub verify_structure: String,
    #[serde(default)]
    pub verify_detail: String,
    #[serde(default)]
    pub has_saves: bool,
    #[serde(default)]
    pub custom_icon_path: String,
    #[serde(default)]
    pub badge_preset: String,
    #[serde(default)]
    pub badge_text: String,
    #[serde(default)]
    pub audio_path: String,
    #[serde(default)]
    pub mod_name_romfs: String,
    #[serde(default)]
    pub mod_name_exefs: String,
    #[serde(default)]
    pub rename_control: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RuTrackerTransfer {
    pub id: String,
    pub info_hash: String,
    pub title: String,
    pub stage: String, // "queued" | "metadata" | "downloading" | "seeding" | "paused" | "completed" | "failed"
    pub progress: f32,
    pub downloaded: u64,
    pub total: u64,
    pub down_bps: u64,
    pub up_bps: u64,
    pub uploaded: u64,
    pub ratio: f32,
    pub seeds: u32,
    pub peers: u32,
    pub paused: bool,
    pub seeding: bool,
    pub delete_source: bool,
    pub save_dir: String,
    pub is_cloud: bool,
    pub error: String,
    #[serde(default)]
    pub auto_build: bool,
    #[serde(default)]
    pub auto_built: bool,
    #[serde(default)]
    pub target_format: String,
    #[serde(default)]
    pub cloud_paths: Vec<String>,
    #[serde(default)]
    pub local_paths: Vec<String>,
    #[serde(default)]
    pub slots_json: String,
    #[serde(default)]
    pub file_slot_map: HashMap<String, usize>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct RuTrackerSlotPlan {
    #[serde(alias = "index", alias = "slotIndex")]
    pub index: usize,
    #[serde(alias = "enabled")]
    pub enabled: bool,
    #[serde(alias = "title")]
    pub title: String,
    #[serde(alias = "outputFilename", alias = "output_filename")]
    pub output_filename: String,
    #[serde(alias = "titleEn", alias = "title_en")]
    pub title_en: String,
    #[serde(alias = "titleRu", alias = "title_ru")]
    pub title_ru: String,
    #[serde(rename = "titleId", alias = "TitleId", alias = "title_id")]
    pub title_id: String,
    #[serde(rename = "displayVersion", alias = "DisplayVersion", alias = "display_version", alias = "version")]
    pub display_version: String,
    #[serde(rename = "internalVersion", alias = "InternalVersion", alias = "internal_version")]
    pub internal_version: u32,
    #[serde(alias = "publisher")]
    pub publisher: String,
    #[serde(alias = "format")]
    pub format: String,
    #[serde(alias = "buildMode", alias = "build_mode")]
    pub build_mode: String,
    #[serde(alias = "iconBase64", alias = "icon_base64")]
    pub icon_base64: String,
    #[serde(alias = "iconPath", alias = "icon_path")]
    pub icon_path: String,
    #[serde(alias = "badgePreset", alias = "badge_preset")]
    pub badge_preset: String,
    #[serde(alias = "badgeText", alias = "badge_text")]
    pub badge_text: String,
    #[serde(alias = "audioWavBase64", alias = "audio_wav_base64")]
    pub audio_wav_base64: String,
    #[serde(alias = "audioPath", alias = "audio_path")]
    pub audio_path: String,
    #[serde(default, alias = "modNameRomFs", alias = "mod_name_romfs", alias = "customModTitle", alias = "CustomModTitle")]
    pub mod_name_romfs: String,
    #[serde(default, alias = "modNameExeFs", alias = "mod_name_exefs")]
    pub mod_name_exefs: String,
    #[serde(default, alias = "extraLinks", alias = "extra_links")]
    pub extra_links: Vec<String>,
    #[serde(default, alias = "stitchDlcUnlocker", alias = "stitch_dlc_unlocker")]
    pub stitch_dlc_unlocker: bool,
    #[serde(default, alias = "appendAutoTags", alias = "append_auto_tags")]
    pub append_auto_tags: bool,
    #[serde(default, rename = "dlcNames", alias = "DlcNames", alias = "dlc_names")]
    pub dlc_names: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct PersistedSeedingRecord {
    pub info_hash: String,
    pub display_title: String,
    pub topic_id: String,
    pub topic_title: String,
    pub content_dir: String,
    pub torrent_file_path: String,
    pub magnet_link: String,
    pub selected_relative_paths: Vec<String>,
    pub total_size_bytes: u64,
    pub total_uploaded_bytes: u64,
    pub added_at: String,
    pub is_paused: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: String,
    pub name: String,
    pub platform: String,
    pub operation: String,
    pub source_format: String,
    pub target_format: String,
    pub input_size: u64,
    pub output_size: u64,
    pub status: String,
    pub output_path: String,
    pub logs: String,
    pub finished_at: String,
    #[serde(default)]
    pub icon_base64: String,
    #[serde(default)]
    pub has_log: bool,
    #[serde(default)]
    pub input_paths: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CatalogItem {
    pub id: String,
    pub path: String,
    pub platform: String, // "switch" | "switch2" | "3ds"
    pub format: String,
    pub title_id: String,
    pub title_en: String,
    pub title_ru: String,
    pub publisher: String,
    pub version: String,
    pub display_version: String,
    pub release_date: String,
    pub region: String,
    pub dlc_count: u32,
    pub dlc_total: u32,
    #[serde(default)]
    pub missing_dlcs: Vec<String>,
    pub size: u64,
    pub is_mod: bool,
    pub mod_label: String,
    pub icon_url: String,
    pub screenshots: Vec<String>,
    pub available_update_version: String,
    pub available_update_dlc: u32,
    pub update_topic_id: String,
    pub update_skipped: bool,
    #[serde(default)]
    pub version_code: u32,
    #[serde(default)]
    pub latest_version: String,
    #[serde(default)]
    pub latest_version_code: u32,
    #[serde(default)]
    pub is_outdated: bool,
    #[serde(default)]
    pub developer: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub languages: Vec<String>,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub has_mod: bool,
    #[serde(default)]
    pub has_rus: bool,
    #[serde(default)]
    pub update_source: String,
    #[serde(default)]
    pub rating_age: String,
    #[serde(default)]
    pub video_capture: bool,
    #[serde(default)]
    pub save_data_size: u64,
    #[serde(default)]
    pub intro: String,
    #[serde(default)]
    pub installed_dlc_ids: Vec<String>,
    #[serde(default)]
    pub missing_dlc_ids: Vec<String>,
    #[serde(default)]
    pub mtime_secs: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LibraryGame {
    pub title_id: String,
    pub name: String,
    pub publisher: String,
    #[serde(default)]
    pub developer: String,
    pub system: String,
    pub genre: String,
    #[serde(default)]
    pub region: String,
    #[serde(default)]
    pub edition: String,
    #[serde(default)]
    pub version: String,
    pub release_date: String,
    pub language: String,
    #[serde(default)]
    pub players: String,
    pub description: String,
    pub cover_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditFinding {
    pub path: String,
    pub category: String, // "Encrypted3ds" | "UntrimmedCartridge" | "UncompressedContainer" | "SupersededUpdate" | "UnmergedSet"
    pub detail: String,
    pub size: u64,
    pub est_savings: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RuTrackerTopic {
    pub topic_id: String,
    pub info_hash: String,
    pub seeds: u32,
    pub size_bytes: u64,
    pub reg_time: i64,
    pub title: String,
    pub game_name: String,
    pub title_id: String,
    pub display_version: String,
    #[serde(default)]
    pub internal_version: u32,
    pub has_rus: bool,
    pub files: Vec<RuTrackerFile>,
    pub cloud_links: Vec<CloudLink>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuTrackerFile {
    pub path: String,
    pub size: u64,
    pub title_id: String,
    pub kind: String, // "BASE" | "UPDATE" | "DLC" | "MOD" | "OTHER"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloudLink {
    pub provider: String,
    pub url: String,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateInfo {
    pub current_version: String,
    pub latest_version: String,
    pub has_update: bool,
    pub title: String,
    pub notes: String,
    pub download_url: String,
    pub source: String,
    pub asset_name: String,
    pub checked_at: String,
    pub published_at: String,
    pub asset_size: u64,
    pub release_url: String,
    pub sgw_download_url: String,
    pub sgw_asset_name: String,
    pub sgw_asset_size: u64,
    pub sgw_release_url: String,
    #[serde(default)]
    pub sgw_sha256: String,
    pub github_download_url: String,
    pub github_asset_name: String,
    pub github_asset_size: u64,
    pub github_release_url: String,
    #[serde(default)]
    pub github_sha256: String,
    pub error: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrayThemeColors {
    pub bg: u32,
    pub hover: u32,
    pub border: u32,
    pub text: u32,
    pub accent: u32,
    pub danger: u32,
}

fn rgb(r: u8, g: u8, b: u8) -> u32 {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

pub fn theme_tray_colors(theme: &str, accent: &str) -> TrayThemeColors {
    let accent_col = match accent {
        "cyan" => rgb(0x06, 0xB6, 0xD4),
        "emerald" => rgb(0x10, 0xB9, 0x81),
        "amber" => rgb(0xF5, 0x9E, 0x0B),
        "rose" => rgb(0xF4, 0x3F, 0x5E),
        "blue" => rgb(0x3B, 0x82, 0xF6),
        "gold" => rgb(0xD4, 0xAF, 0x37),
        "pink" => rgb(0xFF, 0x00, 0x7F),
        _ => rgb(0x8B, 0x5C, 0xF6),
    };
    if theme == "day" {
        TrayThemeColors {
            bg: rgb(0xFF, 0xFF, 0xFF),
            hover: rgb(0xE3, 0xE9, 0xF5),
            border: rgb(0xCB, 0xD5, 0xE1),
            text: rgb(0x11, 0x18, 0x27),
            accent: accent_col,
            danger: rgb(0xBE, 0x12, 0x3C),
        }
    } else {
        TrayThemeColors {
            bg: rgb(0x14, 0x10, 0x26),
            hover: rgb(0x2E, 0x26, 0x52),
            border: rgb(0x4C, 0x3E, 0x7A),
            text: rgb(0xF8, 0xFA, 0xFC),
            accent: accent_col,
            danger: rgb(0xFB, 0x71, 0x85),
        }
    }
}

#[derive(Debug, Clone)]
pub enum UserEvent {
    PushState(Box<serde_json::Value>),
    Toast { kind: String, text: String },
    TaskProgress { id: String, progress: f32, status: String, log_tail: String },
    UpdateCheckDone(UpdateInfo),
    UpdateDownloadProgress { downloaded: u64, total: u64, percent: f32, status: String },
    SetFullscreen(bool),
    TrayOpen,
    TrayStartAll,
    TrayPauseAll,
    TrayCheckUpdates,
    TrayExit,
    FilesDropped(Vec<String>),
    OpenArg(String),
    OpenTurnstile(String),
    EvalJs(String),
}
