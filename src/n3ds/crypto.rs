//! 3DS AES-128 KeyScrambler, SeedDB SHA-256 KeyY1, and CTR partition decryption.
use std::collections::HashMap;
use std::fs;
use std::path::Path;

use aes::cipher::{KeyIvInit, StreamCipher};
use aes::Aes128;
use anyhow::Result;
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
    pub fn load(aes_keys_path: Option<&Path>, seeddb_path: Option<&Path>) -> Self {
        let mut ks = Self::default();
        if let Some(p) = aes_keys_path {
            if let Ok(txt) = fs::read_to_string(p) {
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
                        } else if let Some(slot_hex) = rest.strip_suffix("keyy") {
                            let _ = slot_hex;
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
    // Mark NoCrypto flag
    ncch[0x18F] |= 0x04;
    Ok(true)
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
}
