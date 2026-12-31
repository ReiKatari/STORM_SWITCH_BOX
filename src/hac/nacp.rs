//! Nintendo Application Control Property (NACP, 0x4000 bytes) reader, builder, and in-place patcher.
use anyhow::{anyhow, Result};

use crate::hac::read_u64_le;

pub const NACP_SIZE: usize = 0x4000;
pub const NACP_LANG_COUNT: usize = 16;
pub const NACP_LANG_AMERICAN_ENGLISH: usize = 0;
pub const NACP_LANG_BRITISH_ENGLISH: usize = 1;
pub const NACP_LANG_JAPANESE: usize = 2;
pub const NACP_LANG_RUSSIAN: usize = 11;

pub const NACP_LANG_CODES: [&str; 16] = [
    "en-US", "en-GB", "ja", "fr", "de", "es-419", "es", "it",
    "nl", "fr-CA", "pt", "ru", "ko", "zh-Hant", "zh-Hans", "pt-BR",
];

#[derive(Debug, Clone, Default)]
pub struct NacpInfo {
    pub titles: Vec<String>,
    pub publishers: Vec<String>,
    pub display_version: String,
    pub presence_group_id: u64,
    pub add_on_content_base_id: u64,
    pub save_data_owner_id: u64,
    pub supported_language_flag: u32,
    pub rating_age: String,
    pub video_capture: bool,
    pub save_data_size: u64,
}

/// Parses NACP RatingAge bytes (`0x3040..0x3060`) into readable text such as
/// `"PEGI 12 / ESRB 13"`, `"12+"`, `"16+"`, or `"18+"` when non-zero and non-`0xFF`.
pub fn parse_rating_age(rating_bytes: &[u8]) -> String {
    let valid = |idx: usize| -> Option<u8> {
        rating_bytes.get(idx).copied().filter(|&b| b != 0 && b != 0xFF)
    };
    let mut parts = Vec::new();
    if let Some(pegi) = valid(6) {
        parts.push(format!("PEGI {pegi}"));
    }
    if let Some(esrb) = valid(3) {
        parts.push(format!("ESRB {esrb}"));
    }
    if !parts.is_empty() {
        return parts.join(" / ");
    }
    if let Some(rars) = valid(9) {
        return format!("{rars}+");
    }
    if let Some(usk) = valid(5) {
        return format!("USK {usk}");
    }
    if let Some(cero) = valid(0) {
        return format!("CERO {cero}");
    }
    if let Some(max_age) = rating_bytes.iter().copied().filter(|&b| b != 0 && b != 0xFF).max() {
        return format!("{max_age}+");
    }
    String::new()
}

fn read_cstr(slice: &[u8]) -> String {
    let end = slice.iter().position(|&b| b == 0).unwrap_or(slice.len());
    String::from_utf8_lossy(&slice[..end]).trim().to_string()
}

fn write_cstr(dst: &mut [u8], s: &str) {
    dst.fill(0);
    let bytes = s.as_bytes();
    let max_len = dst.len().saturating_sub(1);
    let mut take = bytes.len().min(max_len);
    // Keep UTF-8 boundary intact
    while take > 0 && !s.is_char_boundary(take) {
        take -= 1;
    }
    dst[..take].copy_from_slice(&bytes[..take]);
}

pub fn is_sane_nacp_text(s: &str) -> bool {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return false;
    }
    let mut bad = 0usize;
    let mut total = 0usize;
    for ch in trimmed.chars() {
        total += 1;
        if ch == '\u{FFFD}' || ((ch as u32) < 0x20 && ch != '\t') || ch == '\x7f' {
            bad += 1;
        }
    }
    bad == 0 && total > 0
}

impl NacpInfo {
    pub fn parse(data: &[u8]) -> Result<Self> {
        if data.len() < NACP_SIZE {
            return Err(anyhow!("NACP too small: {} bytes (expected 0x4000)", data.len()));
        }
        let mut titles = Vec::with_capacity(NACP_LANG_COUNT);
        let mut publishers = Vec::with_capacity(NACP_LANG_COUNT);
        // Switchbrew [21.0.0+]: TitlesDataFormat is at offset 0x3215 (0x302A is AddOnContentRegistrationType!).
        let titles_fmt = data[0x3215];
        let raw_table = if titles_fmt == 1 {
            decompress_nacp_v2_titles(data).map(|(raw, _)| raw)
        } else {
            let probe = read_cstr(&data[0..0x200]);
            if !probe.is_empty() && !is_sane_nacp_text(&probe) {
                decompress_nacp_v2_titles(data)
                    .filter(|(raw, _)| {
                        let first = read_cstr(&raw[0..0x200]);
                        is_sane_nacp_text(&first)
                    })
                    .map(|(raw, _)| raw)
            } else {
                None
            }
        };
        let src: &[u8] = raw_table.as_deref().unwrap_or(data);
        for i in 0..NACP_LANG_COUNT {
            let base = i * 0x300;
            if base + 0x300 <= src.len() {
                titles.push(read_cstr(&src[base..base + 0x200]));
                publishers.push(read_cstr(&src[base + 0x200..base + 0x300]));
            } else {
                titles.push(String::new());
                publishers.push(String::new());
            }
        }
        // Switchbrew/LibHac spec: 0x3035 VideoCapture (0 = Disable, 1 = Manual, 2 = Enable).
        let video_capture = data[0x3035] == 2;
        let supported_language_flag = u32::from_le_bytes([data[0x302C], data[0x302D], data[0x302E], data[0x302F]]);
        let presence_group_id = read_u64_le(data, 0x3038);
        let rating_age = parse_rating_age(&data[0x3040..0x3060]);
        let display_version = read_cstr(&data[0x3060..0x3070]);
        let add_on_content_base_id = read_u64_le(data, 0x3070);
        let save_data_owner_id = read_u64_le(data, 0x3078);
        let save_data_size = read_u64_le(data, 0x3080).saturating_add(read_u64_le(data, 0x3088));
        Ok(Self {
            titles,
            publishers,
            display_version,
            presence_group_id,
            add_on_content_base_id,
            save_data_owner_id,
            supported_language_flag,
            rating_age,
            video_capture,
            save_data_size,
        })
    }

    pub fn primary_title(&self) -> &str {
        for idx in [NACP_LANG_AMERICAN_ENGLISH, NACP_LANG_BRITISH_ENGLISH, NACP_LANG_JAPANESE, NACP_LANG_RUSSIAN] {
            if let Some(t) = self.titles.get(idx) {
                if is_sane_nacp_text(t) {
                    return t;
                }
            }
        }
        self.titles.iter().find(|t| is_sane_nacp_text(t)).map(|s| s.as_str()).unwrap_or("")
    }

    pub fn russian_title(&self) -> &str {
        self.titles
            .get(NACP_LANG_RUSSIAN)
            .filter(|t| is_sane_nacp_text(t))
            .map(|s| s.as_str())
            .unwrap_or("")
    }

    pub fn primary_publisher(&self) -> &str {
        for idx in [NACP_LANG_AMERICAN_ENGLISH, NACP_LANG_BRITISH_ENGLISH, NACP_LANG_RUSSIAN, NACP_LANG_JAPANESE] {
            if let Some(p) = self.publishers.get(idx) {
                if is_sane_nacp_text(p) {
                    return p;
                }
            }
        }
        self.publishers.iter().find(|p| is_sane_nacp_text(p)).map(|s| s.as_str()).unwrap_or("")
    }
}

pub fn build_nacp(
    title_en: &str,
    title_ru: Option<&str>,
    publisher: &str,
    display_version: &str,
    title_id: u64,
) -> Vec<u8> {
    let mut data = vec![0u8; NACP_SIZE];
    let ru = title_ru.filter(|s| !s.trim().is_empty()).unwrap_or(title_en);
    for i in 0..NACP_LANG_COUNT {
        let base = i * 0x300;
        let t = if i == NACP_LANG_RUSSIAN { ru } else { title_en };
        write_cstr(&mut data[base..base + 0x200], t);
        write_cstr(&mut data[base + 0x200..base + 0x300], publisher);
    }
    data[0x302C..0x3030].copy_from_slice(&0xFFFFu32.to_le_bytes()); // all langs
    data[0x3038..0x3040].copy_from_slice(&title_id.to_le_bytes());
    write_cstr(&mut data[0x3060..0x3070], display_version);
    let aoc_base = title_id.saturating_add(0x1000);
    data[0x3070..0x3078].copy_from_slice(&aoc_base.to_le_bytes());
    data[0x3078..0x3080].copy_from_slice(&title_id.to_le_bytes());
    data[0x3080..0x3088].copy_from_slice(&0x0000_0000_0040_0000u64.to_le_bytes()); // 4 MiB save
    data[0x3088..0x3090].copy_from_slice(&0x0000_0000_0040_0000u64.to_le_bytes()); // 4 MiB journal
    data
}

fn decompress_nacp_v2_titles(data: &[u8]) -> Option<(Vec<u8>, bool)> {
    let comp_len = u16::from_le_bytes([data[0], data[1]]) as usize;
    let comp_end = (2 + comp_len).min(0x3000);
    if comp_len == 0 || comp_end <= 2 {
        return None;
    }
    let comp_slice = &data[2..comp_end];
    let mut raw = Vec::new();
    let mut ddec = flate2::read::DeflateDecoder::new(comp_slice);
    if std::io::Read::read_to_end(&mut ddec, &mut raw).is_ok() && raw.len() >= 0x3000 {
        // Preserve full decompressed payload (e.g. 0x6000 for 32 languages) so recompression keeps extra slots
        return Some((raw, false));
    }
    raw.clear();
    let mut zdec = flate2::read::ZlibDecoder::new(comp_slice);
    if std::io::Read::read_to_end(&mut zdec, &mut raw).is_ok() && raw.len() >= 0x3000 {
        return Some((raw, true));
    }
    None
}

fn compress_nacp_v2_titles(raw_titles: &[u8], use_zlib: bool) -> Result<Vec<u8>> {
    use std::io::Write;
    let mut out = Vec::new();
    if use_zlib {
        let mut enc = flate2::write::ZlibEncoder::new(&mut out, flate2::Compression::best());
        enc.write_all(raw_titles)?;
        enc.finish()?;
    } else {
        let mut enc = flate2::write::DeflateEncoder::new(&mut out, flate2::Compression::best());
        enc.write_all(raw_titles)?;
        enc.finish()?;
    }
    Ok(out)
}

fn apply_title_publisher_edits(
    table: &mut [u8],
    title_en: Option<&str>,
    title_ru: Option<&str>,
    publisher: Option<&str>,
) {
    if let Some(en) = title_en {
        if !en.trim().is_empty() {
            for i in 0..NACP_LANG_COUNT {
                if i == NACP_LANG_RUSSIAN && title_ru.is_some() {
                    continue;
                }
                let base = i * 0x300;
                write_cstr(&mut table[base..base + 0x200], en.trim());
            }
        }
    }
    if let Some(ru) = title_ru {
        if !ru.trim().is_empty() {
            let base = NACP_LANG_RUSSIAN * 0x300;
            write_cstr(&mut table[base..base + 0x200], ru.trim());
        }
    }
    if let Some(pub_name) = publisher {
        if !pub_name.trim().is_empty() {
            for i in 0..NACP_LANG_COUNT {
                let base = i * 0x300;
                write_cstr(&mut table[base + 0x200..base + 0x300], pub_name.trim());
            }
        }
    }
}

pub fn patch_nacp_in_place(
    data: &mut [u8],
    title_en: Option<&str>,
    title_ru: Option<&str>,
    publisher: Option<&str>,
    display_version: Option<&str>,
    keep_lang_mask: Option<u32>,
) -> Result<()> {
    if data.len() < NACP_SIZE {
        return Err(anyhow!("NACP buffer smaller than 0x4000"));
    }
    let has_text_edits = title_en.map(|s| !s.trim().is_empty()).unwrap_or(false)
        || title_ru.map(|s| !s.trim().is_empty()).unwrap_or(false)
        || publisher.map(|s| !s.trim().is_empty()).unwrap_or(false);

    if has_text_edits {
        if data[0x3215] == 1 {
            // NACP v2 (SDK 21+ / Switch 2): TitlesDataFormat at 0x3215, decompress full title table, patch, recompress
            let (mut table, used_zlib) = decompress_nacp_v2_titles(data)
                .ok_or_else(|| anyhow!("Failed to decompress NACP v2 title table"))?;
            apply_title_publisher_edits(&mut table, title_en, title_ru, publisher);
            let comp = compress_nacp_v2_titles(&table, used_zlib)?;
            if 2 + comp.len() <= 0x3000 && comp.len() <= u16::MAX as usize {
                data[0..0x3000].fill(0);
                data[0..2].copy_from_slice(&(comp.len() as u16).to_le_bytes());
                data[2..2 + comp.len()].copy_from_slice(&comp);
                data[0x3215] = 1;
            } else {
                // Safe fallback to uncompressed v1 format if compressed payload exceeds 0x2FFE
                data[0..0x3000].copy_from_slice(&table[..0x3000]);
                data[0x3215] = 0;
            }
        } else {
            apply_title_publisher_edits(&mut data[0..0x3000], title_en, title_ru, publisher);
        }
    }
    if let Some(ver) = display_version {
        if !ver.trim().is_empty() {
            write_cstr(&mut data[0x3060..0x3070], ver.trim());
        }
    }
    if let Some(mask) = keep_lang_mask {
        data[0x302C..0x3030].copy_from_slice(&mask.to_le_bytes());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nacp_build_and_patch() {
        let mut raw = build_nacp("Zelda", Some("Зельда"), "Nintendo", "1.0.0", 0x0100_0000_0001_0000);
        patch_nacp_in_place(&mut raw, None, Some("Легенда о Зельде"), None, Some("1.2.1"), None).unwrap();
        let parsed = NacpInfo::parse(&raw).unwrap();
        assert_eq!(parsed.primary_title(), "Zelda");
        assert_eq!(parsed.russian_title(), "Легенда о Зельде");
        assert_eq!(parsed.display_version, "1.2.1");
        assert_eq!(parsed.primary_publisher(), "Nintendo");
        assert_eq!(parsed.rating_age, "");
        assert!(!parsed.video_capture);
        assert_eq!(parsed.save_data_size, 0x0080_0000);
    }

    #[test]
    fn nacp_parses_rating_video_capture_and_save_size() {
        let mut raw = build_nacp("Action Game", None, "Pub", "1.0.0", 0x0100_0000_0002_0000);
        raw[0x3035] = 2; // VideoCapture enabled (Switchbrew spec)
        raw[0x3040..0x3060].fill(0xFF);
        raw[0x3043] = 13; // ESRB 13
        raw[0x3046] = 12; // PEGI 12
        raw[0x3080..0x3088].copy_from_slice(&0x0020_0000u64.to_le_bytes());
        raw[0x3088..0x3090].copy_from_slice(&0x0010_0000u64.to_le_bytes());
        let parsed = NacpInfo::parse(&raw).unwrap();
        assert_eq!(parsed.rating_age, "PEGI 12 / ESRB 13");
        assert!(parsed.video_capture);
        assert_eq!(parsed.save_data_size, 0x0030_0000);

        // Single RARS rating (Russia) -> "16+"
        raw[0x3040..0x3060].fill(0);
        raw[0x3049] = 16;
        assert_eq!(NacpInfo::parse(&raw).unwrap().rating_age, "16+");

        // Unknown agency index fallback -> "18+"
        raw[0x3040..0x3060].fill(0xFF);
        raw[0x304C] = 18;
        assert_eq!(NacpInfo::parse(&raw).unwrap().rating_age, "18+");

        // AttributeFlag byte 1 (0x3029) must not falsely enable video_capture
        raw[0x3035] = 0;
        raw[0x3029] = 1;
        assert!(!NacpInfo::parse(&raw).unwrap().video_capture);
    }

    #[test]
    fn nacp_v2_compressed_patch_in_place_preserves_compression_and_other_langs() {
        let mut raw_v1 = build_nacp("Switch2 Base", Some("База"), "Nintendo", "1.0.0", 0x0400_0000_0001_0000);
        // Set distinct Japanese title at slot 2 so we verify untouched slots survive v2 re-pack
        let jp_base = NACP_LANG_JAPANESE * 0x300;
        write_cstr(&mut raw_v1[jp_base..jp_base + 0x200], "スイッチ2タイトル");

        let comp = compress_nacp_v2_titles(&raw_v1[..0x3000], false).unwrap();
        let mut v2 = raw_v1.clone();
        v2[0..0x3000].fill(0);
        v2[0..2].copy_from_slice(&(comp.len() as u16).to_le_bytes());
        v2[2..2 + comp.len()].copy_from_slice(&comp);
        v2[0x3215] = 1; // Switchbrew [21.0.0+] TitlesDataFormat = Format1 (Deflate compressed)

        // Patch only RU title + publisher + version (EN and JP titles must remain intact!)
        patch_nacp_in_place(&mut v2, None, Some("Свитч 2 Рус"), Some("STORM TEAM"), Some("2.0.0"), None).unwrap();
        assert_eq!(v2[0x3215], 1);

        let parsed = NacpInfo::parse(&v2).unwrap();
        assert_eq!(parsed.primary_title(), "Switch2 Base");
        assert_eq!(parsed.russian_title(), "Свитч 2 Рус");
        assert_eq!(parsed.titles[NACP_LANG_JAPANESE], "スイッチ2タイトル");
        assert_eq!(parsed.primary_publisher(), "STORM TEAM");
        assert_eq!(parsed.display_version, "2.0.0");

        // Regression test: v1 NACP with AddOnContentRegistrationType (0x302A) == 1 must stay v1 and patch cleanly!
        let mut v1_aoc = build_nacp("LN3 Original", Some("LN3 Ориг"), "Bandai", "1.2.1", 0x0100_6610_1A55_A000);
        v1_aoc[0x302A] = 1;
        assert_eq!(v1_aoc[0x3215], 0);
        patch_nacp_in_place(&mut v1_aoc, Some("Little Nightmares III"), Some("Маленькие кошмары III"), None, None, None).unwrap();
        let p_aoc = NacpInfo::parse(&v1_aoc).unwrap();
        assert_eq!(p_aoc.primary_title(), "Little Nightmares III");
        assert_eq!(p_aoc.russian_title(), "Маленькие кошмары III");
    }
}
