//! 3DS AES-128 KeyScrambler, SeedDB SHA-256 KeyY1, and CTR partition decryption.
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use aes::cipher::{KeyIvInit, StreamCipher};
use aes::Aes128;
use anyhow::{anyhow, Result};
use ctr::Ctr128BE;
use sha2::{Digest, Sha256};

use crate::hac::{hex_decode, read_u32_le, read_u64_le};

const SCRAMBLER_CONST: u128 = 0x1FF9_E9AA_C5FE_0408_0245_91DC_5D52_768A;

pub fn derive_normal_key(key_x: u128, key_y: u128) -> [u8; 16] {
    let x_rot = key_x.rotate_left(2);
    let xored = x_rot ^ key_y;
    let added = xored.wrapping_add(SCRAMBLER_CONST);
    added.rotate_left(87).to_be_bytes()
}

pub struct ThreeDsKeySet {
    pub slot_keys_x: HashMap<u8, u128>,
    pub common_keys: HashMap<u8, [u8; 16]>,
    pub seeds: HashMap<u64, [u8; 16]>,
}

impl Default for ThreeDsKeySet {
    fn default() -> Self {
        Self {
            slot_keys_x: HashMap::new(),
            common_keys: HashMap::new(),
            seeds: HashMap::new(),
        }
    }
}

impl ThreeDsKeySet {
    pub fn is_valid(&self) -> bool {
        !self.slot_keys_x.is_empty() || !self.common_keys.is_empty()
    }

    pub fn summary(&self) -> String {
        format!("KeyX: {}, Common: {}, Seeds: {}", self.slot_keys_x.len(), self.common_keys.len(), self.seeds.len())
    }

    /// Parses standard 64 KiB ARM9 boot9.bin retail key slots when present.
    pub fn load_boot9(&mut self, data: &[u8]) {
        if data.len() < 0x10000 { return; }
        // Retail boot9 key area sits at 0xD9D0.. (or 0x59D0.. for 32 KiB unprotected dump)
        let base = if data.len() >= 0x10000 { 0xD9D0usize } else { return; };
        let try_slot = |map: &mut HashMap<u8, u128>, slot: u8, off: usize| {
            if off + 16 <= data.len() {
                let mut arr = [0u8; 16];
                arr.copy_from_slice(&data[off..off + 16]);
                if arr != [0u8; 16] {
                    map.entry(slot).or_insert_with(|| u128::from_be_bytes(arr));
                }
            }
        };
        try_slot(&mut self.slot_keys_x, 0x2C, base + 0x00);
        try_slot(&mut self.slot_keys_x, 0x25, base + 0x10);
        try_slot(&mut self.slot_keys_x, 0x18, base + 0x20);
        try_slot(&mut self.slot_keys_x, 0x1B, base + 0x30);
    }

    pub fn load(aes_keys_path: Option<&Path>, seeddb_path: Option<&Path>) -> Self {
        let mut ks = Self::default();
        if let Some(p) = aes_keys_path {
            let fname = p.file_name().and_then(|n| n.to_str()).unwrap_or("").to_ascii_lowercase();
            if fname.contains("boot9") {
                if let Ok(raw) = fs::read(p) {
                    ks.load_boot9(&raw);
                }
            } else if let Ok(txt) = fs::read_to_string(p) {
                for line in txt.lines() {
                    let clean = line.split('#').next().unwrap_or("").trim();
                    let Some((k, v)) = clean.split_once('=') else { continue };
                    let kl = k.trim().to_ascii_lowercase();
                    let Some(bytes) = hex_decode(v.trim()) else { continue };
                    if bytes.len() != 16 { continue; }
                    let mut arr = [0u8; 16];
                    arr.copy_from_slice(&bytes);
                    if let Some(rest) = kl.strip_prefix("slot0x") {
                        if let Some(slot_hex) = rest.strip_suffix("keyx") {
                            if let Ok(slot) = u8::from_str_radix(slot_hex, 16) {
                                ks.slot_keys_x.insert(slot, u128::from_be_bytes(arr));
                            }
                        }
                    } else if let Some(rest) = kl.strip_prefix("commonkey") {
                        if let Ok(idx) = rest.parse::<u8>() {
                            ks.common_keys.insert(idx, arr);
                        }
                    }
                }
            }
        }
        if let Some(sp) = seeddb_path {
            if let Ok(data) = fs::read(sp) {
                ks.parse_seeddb(&data);
            }
        }
        ks
    }

    pub fn parse_seeddb(&mut self, data: &[u8]) {
        if data.len() < 16 { return; }
        let count = read_u32_le(data, 0) as usize;
        let mut pos = 16usize;
        for _ in 0..count {
            if pos + 32 > data.len() { break; }
            let title_id = read_u64_le(data, pos);
            let mut seed = [0u8; 16];
            seed.copy_from_slice(&data[pos + 8..pos + 24]);
            self.seeds.insert(title_id, seed);
            pos += 32;
        }
    }

    pub fn compute_seed_key_y(&self, program_id: u64, orig_key_y: &[u8; 16]) -> Option<[u8; 16]> {
        let seed = self.seeds.get(&program_id)?;
        let mut h = Sha256::new();
        h.update(orig_key_y);
        h.update(seed);
        let d = h.finalize();
        let mut out = [0u8; 16];
        out.copy_from_slice(&d[..16]);
        Some(out)
    }

    pub fn secondary_key_slot(flag3: u8) -> u8 {
        match flag3 {
            0x01 => 0x25,
            0x0A => 0x18,
            0x0B => 0x1B,
            _ => 0x2C,
        }
    }
}

/// Builds 16-byte NCCH CTR IV: `[PartitionId BE u64][section_type][0; 7]`
pub fn build_ncch_ctr(partition_id: u64, section_type: u8) -> [u8; 16] {
    let mut iv = [0u8; 16];
    iv[0..8].copy_from_slice(&partition_id.to_be_bytes());
    iv[8] = section_type; // 1 = ExHeader, 2 = ExeFS, 3 = RomFS
    iv
}

pub fn apply_ncch_ctr(key: &[u8; 16], partition_id: u64, section_type: u8, data: &mut [u8]) {
    let iv = build_ncch_ctr(partition_id, section_type);
    let mut cipher = Ctr128BE::<Aes128>::new(key.into(), (&iv).into());
    cipher.apply_keystream(data);
}

/// Decrypts an NCCH header's ExHeader, ExeFS, and RomFS in-place if key is available.
pub fn decrypt_ncch_in_place(ncch: &mut [u8], keys: &ThreeDsKeySet) -> Result<bool> {
    if ncch.len() < 0x200 || &ncch[0x100..0x104] != b"NCCH" {
        return Ok(false);
    }
    let flags7 = ncch[0x18F];
    if flags7 & 0x04 != 0 {
        return Ok(false); // Already decrypted (NoCrypto)
    }
    let is_fixed = (flags7 & 0x01) != 0;
    let part_id = read_u64_le(ncch, 0x108);
    let prog_id = read_u64_le(ncch, 0x118);
    let exhdr_sz = read_u32_le(ncch, 0x180) as usize;
    let exefs_off = (read_u32_le(ncch, 0x1A0) as usize) * 0x200;
    let exefs_sz = (read_u32_le(ncch, 0x1A4) as usize) * 0x200;
    let romfs_off = (read_u32_le(ncch, 0x1B0) as usize) * 0x200;
    let romfs_sz = (read_u32_le(ncch, 0x1B4) as usize) * 0x200;

    let mut key_y = [0u8; 16];
    key_y.copy_from_slice(&ncch[0x00..0x10]);

    let key0 = if is_fixed {
        [0u8; 16]
    } else {
        let Some(&kx) = keys.slot_keys_x.get(&0x2C) else { return Ok(false); };
        derive_normal_key(kx, u128::from_be_bytes(key_y))
    };

    let key_y_sec = if (flags7 & 0x20) != 0 {
        keys.compute_seed_key_y(prog_id, &key_y).unwrap_or(key_y)
    } else {
        key_y
    };
    let slot_sec = ThreeDsKeySet::secondary_key_slot(ncch[0x18B]);
    let key1 = if is_fixed {
        [0u8; 16]
    } else if let Some(&kx) = keys.slot_keys_x.get(&slot_sec) {
        derive_normal_key(kx, u128::from_be_bytes(key_y_sec))
    } else {
        key0
    };

    if exhdr_sz > 0 && 0x200 + 0x800 <= ncch.len() {
        apply_ncch_ctr(&key0, part_id, 1, &mut ncch[0x200..0x200 + 0x800]);
    }
    if exefs_sz > 0 && exefs_off + exefs_sz <= ncch.len() {
        apply_ncch_ctr(&key1, part_id, 2, &mut ncch[exefs_off..exefs_off + exefs_sz]);
    }
    if romfs_sz > 0 && romfs_off + romfs_sz <= ncch.len() {
        apply_ncch_ctr(&key1, part_id, 3, &mut ncch[romfs_off..romfs_off + romfs_sz]);
    }
    // Mark NoCrypto flag, clear FixedCryptoKey (0x01) & SeedCrypto (0x20), and zero secondary key slot
    ncch[0x18F] &= !(0x01 | 0x20);
    ncch[0x18F] |= 0x04;
    ncch[0x18B] = 0;
    Ok(true)
}

#[derive(Debug, Clone, Default)]
pub struct DecryptSummary {
    pub format: String,
    pub partitions_total: usize,
    pub decrypted_sections: usize,
}

/// Decrypts `.cxi`/`.ncch`, `.3ds`/`.cci` (all NCSD partitions), or `.cia` content NCCHs into `dst`.
pub fn decrypt_3ds_container(src: &Path, dst: &Path, keys: &ThreeDsKeySet) -> Result<DecryptSummary> {
    let mut raw = fs::read(src)?;
    let mut summary = DecryptSummary::default();

    if raw.len() >= 0x200 && &raw[0x100..0x104] == b"NCCH" {
        summary.format = "NCCH".into();
        summary.partitions_total = 1;
        if decrypt_ncch_in_place(&mut raw, keys)? {
            summary.decrypted_sections += 1;
        }
    } else if raw.len() >= 0x200 && &raw[0x100..0x104] == b"NCSD" {
        summary.format = "NCSD".into();
        for p in 0..8 {
            let off = (read_u32_le(&raw, 0x120 + p * 8) as usize) * 0x200;
            let sz = (read_u32_le(&raw, 0x124 + p * 8) as usize) * 0x200;
            if sz < 0x200 || off + sz > raw.len() { continue; }
            if &raw[off + 0x100..off + 0x104] == b"NCCH" {
                summary.partitions_total += 1;
                if decrypt_ncch_in_place(&mut raw[off..off + sz], keys)? {
                    summary.decrypted_sections += 1;
                }
            }
        }
    } else if raw.len() >= 0x2020 && read_u32_le(&raw, 0x00) == 0x2020 {
        summary.format = "CIA".into();
        let hdr_sz = 0x2020usize;
        let cert_sz = read_u32_le(&raw, 0x08) as usize;
        let tik_sz = read_u32_le(&raw, 0x0C) as usize;
        let tmd_sz = read_u32_le(&raw, 0x10) as usize;
        let align64 = |n: usize| (n + 63) & !63;
        let mut off = align64(hdr_sz);
        off = align64(off + cert_sz);
        off = align64(off + tik_sz);
        let tmd_off = off;
        off = align64(off + tmd_sz);
        // Clear encrypted flag (bit 0) on TMD chunk records when NCCH decrypts cleanly
        if tmd_sz >= 0x140 + 0xC4 + 0x900 + 0x30 {
            let cnt_off = tmd_off + 0x140 + 0x9E;
            let count = u16::from_be_bytes([raw[cnt_off], raw[cnt_off + 1]]) as usize;
            let mut cursor = off;
            for i in 0..count {
                let rec = tmd_off + 0x140 + 0xC4 + 0x900 + i * 0x30;
                if rec + 0x30 > raw.len() { break; }
                let mut sz_b = [0u8; 8];
                sz_b.copy_from_slice(&raw[rec + 0x08..rec + 0x10]);
                let c_sz = u64::from_be_bytes(sz_b) as usize;
                if cursor + c_sz <= raw.len() && c_sz >= 0x200 && &raw[cursor + 0x100..cursor + 0x104] == b"NCCH" {
                    summary.partitions_total += 1;
                    if decrypt_ncch_in_place(&mut raw[cursor..cursor + c_sz], keys)? {
                        summary.decrypted_sections += 1;
                    }
                    // Clear TMD encrypted flag bit (0x0001)
                    let t = u16::from_be_bytes([raw[rec + 0x06], raw[rec + 0x07]]) & !0x0001;
                    raw[rec + 0x06..rec + 0x08].copy_from_slice(&t.to_be_bytes());
                }
                cursor += c_sz;
            }
        }
    } else {
        return Err(anyhow!("Unrecognized 3DS format for decryption"));
    }

    if let Some(p) = dst.parent() { fs::create_dir_all(p)?; }
    fs::write(dst, &raw)?;
    Ok(summary)
}

pub fn discover_3ds_key_files(custom_path: Option<&Path>) -> (Option<PathBuf>, Option<PathBuf>) {
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Some(p) = custom_path {
        if !p.as_os_str().is_empty() {
            if p.is_dir() { dirs.push(p.to_path_buf()); }
            else if let Some(parent) = p.parent() { dirs.push(parent.to_path_buf()); }
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            dirs.push(d.join("tools").join("3ds"));
            dirs.push(d.join("tools"));
            dirs.push(d.join("keys"));
        }
    }
    dirs.push(PathBuf::from("tools").join("3ds"));
    dirs.push(PathBuf::from("tools"));
    #[cfg(target_os = "windows")]
    {
        if let Ok(prof) = std::env::var("USERPROFILE") {
            dirs.push(PathBuf::from(prof).join(".3ds"));
        }
        if let Ok(app) = std::env::var("APPDATA") {
            for emu in ["Citra", "Lime3DS", "Azahar", "STORM 3DS"] {
                dirs.push(PathBuf::from(&app).join(emu).join("sysdata"));
            }
        }
        if let Ok(loc) = std::env::var("LOCALAPPDATA") {
            dirs.push(PathBuf::from(loc).join("StormSwitchBox").join("keys"));
        }
    }
    #[cfg(target_os = "android")]
    {
        for root in ["/storage/emulated/0/STORM SWITCH BOX/keys", "/storage/emulated/0/citra-emu/sysdata", "/storage/emulated/0/Azahar/sysdata"] {
            dirs.push(PathBuf::from(root));
        }
    }

    let mut aes_or_b9 = custom_path.filter(|p| p.is_file()).map(|p| p.to_path_buf());
    let mut seeddb = None;
    for d in &dirs {
        if aes_or_b9.is_none() {
            for name in ["aes_keys.txt", "boot9.bin", "boot9_prot.bin"] {
                let c = d.join(name);
                if c.is_file() { aes_or_b9 = Some(c); break; }
            }
        }
        if seeddb.is_none() {
            let s = d.join("seeddb.bin");
            if s.is_file() { seeddb = Some(s); }
        }
    }
    (aes_or_b9, seeddb)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_scrambler_deterministic() {
        let k1 = derive_normal_key(0x0123_4567_89AB_CDEF_FEDC_BA98_7654_3210, 0x0F1E_2D3C_4B5A_6978_8796_A5B4_C3D2_E1F0);
        let k2 = derive_normal_key(0x0123_4567_89AB_CDEF_FEDC_BA98_7654_3210, 0x0F1E_2D3C_4B5A_6978_8796_A5B4_C3D2_E1F0);
        assert_eq!(k1, k2);
        assert_ne!(k1, [0u8; 16]);
    }

    #[test]
    fn seeddb_and_boot9_parse_ok() {
        let mut sdb = vec![0u8; 16 + 32];
        sdb[0..4].copy_from_slice(&1u32.to_le_bytes());
        sdb[16..24].copy_from_slice(&0x0004000000123400u64.to_le_bytes());
        sdb[24..40].fill(0xAB);
        let mut ks = ThreeDsKeySet::default();
        ks.parse_seeddb(&sdb);
        assert_eq!(ks.seeds.get(&0x0004000000123400), Some(&[0xAB; 16]));
        assert!(ks.is_valid() == false);
        let mut b9 = vec![0u8; 0x10000];
        b9[0xD9D0..0xD9E0].fill(0x55);
        ks.load_boot9(&b9);
        assert!(ks.slot_keys_x.contains_key(&0x2C));
        assert!(ks.is_valid());
    }

    #[test]
    fn decrypt_ncch_clears_fixed_and_seed_flags() {
        let mut ncch = vec![0u8; 0x400];
        ncch[0x100..0x104].copy_from_slice(b"NCCH");
        ncch[0x18B] = 0x0A; // secondary slot
        ncch[0x18F] = 0x01 | 0x20; // FixedCryptoKey | SeedCrypto
        let ks = ThreeDsKeySet::default();
        assert!(decrypt_ncch_in_place(&mut ncch, &ks).unwrap());
        assert_eq!(ncch[0x18F] & 0x04, 0x04);
        assert_eq!(ncch[0x18F] & (0x01 | 0x20), 0);
        assert_eq!(ncch[0x18B], 0);
    }
}
