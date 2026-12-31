//! 3DS AES-128 KeyScrambler, SeedDB SHA-256 KeyY1, and CTR partition decryption.
use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use aes::cipher::{KeyIvInit, StreamCipher, StreamCipherSeek};
use aes::Aes128;
use anyhow::{anyhow, Result};
use ctr::Ctr128BE;
use sha2::{Digest, Sha256};

use crate::hac::{align_up, hex_decode, read_u32_le, read_u64_le};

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

    /// Parses standard 64 KiB ARM9 `boot9.bin` (protected half at `0x8000`) and 32 KiB
    /// `boot9_prot.bin` (protected half at `0x0000`) retail key slots when present.
    pub fn load_boot9(&mut self, data: &[u8]) {
        let prot_off = if data.len() >= 0x10000 {
            0x8000usize
        } else if data.len() >= 0x8000 {
            0x0000usize
        } else {
            return;
        };
        // Retail boot9 key area sits at protected offset 0x59D0 (0xD9D0 in full 64 KiB boot9.bin)
        let base = prot_off + 0x59D0usize;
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

pub fn apply_ncch_ctr_at(
    key: &[u8; 16],
    partition_id: u64,
    section_type: u8,
    byte_offset: usize,
    data: &mut [u8],
) {
    if data.is_empty() {
        return;
    }
    let iv = build_ncch_ctr(partition_id, section_type);
    let mut cipher = Ctr128BE::<Aes128>::new(key.into(), (&iv).into());
    if byte_offset > 0 {
        cipher.seek(byte_offset);
    }
    cipher.apply_keystream(data);
}

/// Decrypts an NCCH header's ExHeader, ExeFS, and RomFS in-place if key is available (fail-closed).
pub fn decrypt_ncch_in_place(ncch: &mut [u8], keys: &ThreeDsKeySet) -> Result<bool> {
    if ncch.len() < 0x200 || &ncch[0x100..0x104] != b"NCCH" {
        return Ok(false);
    }
    let flags7 = ncch[0x18F];
    if flags7 & 0x04 != 0 {
        return Ok(false); // Already decrypted (NoCrypto)
    }
    let is_fixed = (flags7 & 0x01) != 0;
    let uses_seed = (flags7 & 0x20) != 0;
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
        let &kx = keys.slot_keys_x.get(&0x2C).ok_or_else(|| {
            anyhow!("Missing 3DS primary KeyX slot 0x2C in aes_keys.txt / boot9.bin")
        })?;
        derive_normal_key(kx, u128::from_be_bytes(key_y))
    };

    let slot_sec = ThreeDsKeySet::secondary_key_slot(ncch[0x18B]);
    let key1 = if is_fixed {
        [0u8; 16]
    } else {
        let key_y_sec = if uses_seed {
            keys.compute_seed_key_y(prog_id, &key_y).ok_or_else(|| {
                anyhow!("Missing 3DS seed in seeddb.bin for ProgramID {prog_id:016X}")
            })?
        } else {
            key_y
        };
        if ncch[0x18B] != 0 {
            let &kx = keys.slot_keys_x.get(&slot_sec).ok_or_else(|| {
                anyhow!("Missing 3DS secondary KeyX slot 0x{slot_sec:02X} in aes_keys.txt / boot9.bin")
            })?;
            derive_normal_key(kx, u128::from_be_bytes(key_y_sec))
        } else if uses_seed {
            let &kx0 = keys.slot_keys_x.get(&0x2C).ok_or_else(|| {
                anyhow!("Missing 3DS primary KeyX slot 0x2C in aes_keys.txt / boot9.bin")
            })?;
            derive_normal_key(kx0, u128::from_be_bytes(key_y_sec))
        } else {
            key0
        }
    };

    if exhdr_sz > 0 && 0x200 + 0x800 <= ncch.len() {
        apply_ncch_ctr(&key0, part_id, 1, &mut ncch[0x200..0x200 + 0x800]);
    }
    if exefs_sz >= 0x200 && exefs_off.saturating_add(exefs_sz) <= ncch.len() {
        if key1 == key0 {
            apply_ncch_ctr(&key0, part_id, 2, &mut ncch[exefs_off..exefs_off + exefs_sz]);
        } else {
            // Per 3DS NCCH spec: ExeFS header + non-.code files use key0; .code uses key1
            apply_ncch_ctr(&key0, part_id, 2, &mut ncch[exefs_off..exefs_off + 0x200]);
            let mut hdr_copy = [0u8; 0x200];
            hdr_copy.copy_from_slice(&ncch[exefs_off..exefs_off + 0x200]);
            for i in 0..10 {
                let eo = i * 16;
                let name = std::str::from_utf8(&hdr_copy[eo..eo + 8])
                    .unwrap_or("")
                    .trim_end_matches('\0');
                if name.is_empty() {
                    continue;
                }
                let file_off = read_u32_le(&hdr_copy, eo + 8) as usize;
                let file_sz = read_u32_le(&hdr_copy, eo + 12) as usize;
                if file_sz == 0 {
                    continue;
                }
                let rel = 0x200usize.saturating_add(file_off);
                let aligned_sz = align_up(file_sz as u64, 0x200) as usize;
                let end_rel = rel.saturating_add(aligned_sz).min(exefs_sz);
                if rel < exefs_sz && end_rel > rel {
                    let k = if name == ".code" { &key1 } else { &key0 };
                    apply_ncch_ctr_at(
                        k,
                        part_id,
                        2,
                        rel,
                        &mut ncch[exefs_off + rel..exefs_off + end_rel],
                    );
                }
            }
        }
    }
    if romfs_sz > 0 && romfs_off.saturating_add(romfs_sz) <= ncch.len() {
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

pub fn tmd_hdr_off_from_sig(sig: u32) -> usize {
    match sig {
        0x0001_0000 | 0x0001_0003 => 0x240,
        0x0001_0001 | 0x0001_0004 => 0x140,
        0x0001_0002 | 0x0001_0005 => 0x80,
        _ => 0x140,
    }
}

fn stream_xor_ctr_in_file(
    file: &mut File,
    abs_start: u64,
    byte_len: u64,
    key: &[u8; 16],
    partition_id: u64,
    section_type: u8,
    initial_ctr_byte_offset: u64,
    buf: &mut [u8],
) -> Result<()> {
    if byte_len == 0 {
        return Ok(());
    }
    let iv = build_ncch_ctr(partition_id, section_type);
    let mut cipher = Ctr128BE::<Aes128>::new(key.into(), (&iv).into());
    if initial_ctr_byte_offset > 0 {
        cipher.seek(initial_ctr_byte_offset);
    }
    let mut done = 0u64;
    while done < byte_len {
        let want = (byte_len - done).min(buf.len() as u64) as usize;
        let pos = abs_start + done;
        file.seek(SeekFrom::Start(pos))?;
        file.read_exact(&mut buf[..want])?;
        cipher.apply_keystream(&mut buf[..want]);
        file.seek(SeekFrom::Start(pos))?;
        file.write_all(&buf[..want])?;
        done += want as u64;
    }
    Ok(())
}

fn sha256_file_span(file: &mut File, start: u64, len: u64, buf: &mut [u8]) -> Result<[u8; 32]> {
    file.seek(SeekFrom::Start(start))?;
    let mut hasher = Sha256::new();
    let mut left = len;
    while left > 0 {
        let want = (left as usize).min(buf.len());
        file.read_exact(&mut buf[..want])?;
        hasher.update(&buf[..want]);
        left -= want as u64;
    }
    Ok(hasher.finalize().into())
}

/// Streams NCCH decryption in-place inside `file` at `[base_off .. base_off + size]` using bounded RAM.
pub fn decrypt_ncch_file_slice(
    file: &mut File,
    base_off: u64,
    size: u64,
    keys: &ThreeDsKeySet,
    buf: &mut [u8],
) -> Result<bool> {
    if size < 0x200 {
        return Ok(false);
    }
    let mut hdr = [0u8; 0x200];
    file.seek(SeekFrom::Start(base_off))?;
    file.read_exact(&mut hdr)?;
    if &hdr[0x100..0x104] != b"NCCH" {
        return Ok(false);
    }
    let flags7 = hdr[0x18F];
    if flags7 & 0x04 != 0 {
        return Ok(false); // Already decrypted (NoCrypto)
    }
    let is_fixed = (flags7 & 0x01) != 0;
    let uses_seed = (flags7 & 0x20) != 0;
    let part_id = read_u64_le(&hdr, 0x108);
    let prog_id = read_u64_le(&hdr, 0x118);
    let exhdr_sz = read_u32_le(&hdr, 0x180) as u64;
    let exefs_off = (read_u32_le(&hdr, 0x1A0) as u64).saturating_mul(0x200);
    let exefs_sz = (read_u32_le(&hdr, 0x1A4) as u64).saturating_mul(0x200);
    let romfs_off = (read_u32_le(&hdr, 0x1B0) as u64).saturating_mul(0x200);
    let romfs_sz = (read_u32_le(&hdr, 0x1B4) as u64).saturating_mul(0x200);

    let mut key_y = [0u8; 16];
    key_y.copy_from_slice(&hdr[0x00..0x10]);

    let key0 = if is_fixed {
        [0u8; 16]
    } else {
        let &kx = keys.slot_keys_x.get(&0x2C).ok_or_else(|| {
            anyhow!("Missing 3DS primary KeyX slot 0x2C in aes_keys.txt / boot9.bin")
        })?;
        derive_normal_key(kx, u128::from_be_bytes(key_y))
    };

    let slot_sec = ThreeDsKeySet::secondary_key_slot(hdr[0x18B]);
    let key1 = if is_fixed {
        [0u8; 16]
    } else {
        let key_y_sec = if uses_seed {
            keys.compute_seed_key_y(prog_id, &key_y).ok_or_else(|| {
                anyhow!("Missing 3DS seed in seeddb.bin for ProgramID {prog_id:016X}")
            })?
        } else {
            key_y
        };
        if hdr[0x18B] != 0 {
            let &kx = keys.slot_keys_x.get(&slot_sec).ok_or_else(|| {
                anyhow!("Missing 3DS secondary KeyX slot 0x{slot_sec:02X} in aes_keys.txt / boot9.bin")
            })?;
            derive_normal_key(kx, u128::from_be_bytes(key_y_sec))
        } else if uses_seed {
            let &kx0 = keys.slot_keys_x.get(&0x2C).ok_or_else(|| {
                anyhow!("Missing 3DS primary KeyX slot 0x2C in aes_keys.txt / boot9.bin")
            })?;
            derive_normal_key(kx0, u128::from_be_bytes(key_y_sec))
        } else {
            key0
        }
    };

    if exhdr_sz > 0 && 0x200 + 0x800 <= size {
        stream_xor_ctr_in_file(file, base_off + 0x200, 0x800, &key0, part_id, 1, 0, buf)?;
    }
    if exefs_sz >= 0x200 && exefs_off.saturating_add(exefs_sz) <= size {
        if key1 == key0 {
            stream_xor_ctr_in_file(file, base_off + exefs_off, exefs_sz, &key0, part_id, 2, 0, buf)?;
        } else {
            // Decrypt 0x200 ExeFS header with key0, then .code with key1 and other files with key0
            let mut exefs_hdr = [0u8; 0x200];
            file.seek(SeekFrom::Start(base_off + exefs_off))?;
            file.read_exact(&mut exefs_hdr)?;
            apply_ncch_ctr(&key0, part_id, 2, &mut exefs_hdr);
            file.seek(SeekFrom::Start(base_off + exefs_off))?;
            file.write_all(&exefs_hdr)?;
            for i in 0..10 {
                let eo = i * 16;
                let name = std::str::from_utf8(&exefs_hdr[eo..eo + 8])
                    .unwrap_or("")
                    .trim_end_matches('\0');
                if name.is_empty() {
                    continue;
                }
                let file_off = read_u32_le(&exefs_hdr, eo + 8) as u64;
                let file_sz = read_u32_le(&exefs_hdr, eo + 12) as u64;
                if file_sz == 0 {
                    continue;
                }
                let rel = 0x200u64.saturating_add(file_off);
                let aligned_sz = align_up(file_sz, 0x200);
                let end_rel = rel.saturating_add(aligned_sz).min(exefs_sz);
                if rel < exefs_sz && end_rel > rel {
                    let k = if name == ".code" { &key1 } else { &key0 };
                    stream_xor_ctr_in_file(
                        file,
                        base_off + exefs_off + rel,
                        end_rel - rel,
                        k,
                        part_id,
                        2,
                        rel,
                        buf,
                    )?;
                }
            }
        }
    }
    if romfs_sz > 0 && romfs_off.saturating_add(romfs_sz) <= size {
        stream_xor_ctr_in_file(file, base_off + romfs_off, romfs_sz, &key1, part_id, 3, 0, buf)?;
    }

    hdr[0x18F] &= !(0x01 | 0x20);
    hdr[0x18F] |= 0x04;
    hdr[0x18B] = 0;
    file.seek(SeekFrom::Start(base_off))?;
    file.write_all(&hdr)?;
    Ok(true)
}

/// Decrypts `.cxi`/`.ncch`, `.3ds`/`.cci` (all NCSD partitions), or `.cia` content NCCHs into `dst`
/// using constant-RAM streaming file I/O (never loads multi-GB ROMs into RAM).
pub fn decrypt_3ds_container(src: &Path, dst: &Path, keys: &ThreeDsKeySet) -> Result<DecryptSummary> {
    if let Some(p) = dst.parent() {
        if !p.as_os_str().is_empty() {
            fs::create_dir_all(p)?;
        }
    }
    let same = crate::storage::same_disk_path(src, dst);
    let work_dst = if same {
        dst.with_extension(format!("storm_dec_work.{}", rand::random::<u32>()))
    } else {
        dst.to_path_buf()
    };

    // Stream copy src -> work_dst in 1 MiB chunks
    {
        let mut r = File::open(src)?;
        let mut w = File::create(&work_dst)?;
        let mut copy_buf = vec![0u8; 1024 * 1024];
        loop {
            let n = r.read(&mut copy_buf)?;
            if n == 0 {
                break;
            }
            w.write_all(&copy_buf[..n])?;
        }
        w.flush()?;
    }

    let res = (|| -> Result<DecryptSummary> {
        let mut file = OpenOptions::new().read(true).write(true).open(&work_dst)?;
        let file_len = file.metadata()?.len();
        let mut head = vec![0u8; file_len.min(0x2020) as usize];
        file.read_exact(&mut head)?;
        let mut buf = vec![0u8; 1024 * 1024];
        let mut summary = DecryptSummary::default();

        if head.len() >= 0x200 && &head[0x100..0x104] == b"NCCH" {
            summary.format = "NCCH".into();
            summary.partitions_total = 1;
            if decrypt_ncch_file_slice(&mut file, 0, file_len, keys, &mut buf)? {
                summary.decrypted_sections += 1;
            }
        } else if head.len() >= 0x200 && &head[0x100..0x104] == b"NCSD" {
            summary.format = "NCSD".into();
            for p in 0..8 {
                let off = (read_u32_le(&head, 0x120 + p * 8) as u64).saturating_mul(0x200);
                let sz = (read_u32_le(&head, 0x124 + p * 8) as u64).saturating_mul(0x200);
                if sz < 0x200 || off.saturating_add(sz) > file_len {
                    continue;
                }
                let mut magic = [0u8; 4];
                file.seek(SeekFrom::Start(off + 0x100))?;
                if file.read_exact(&mut magic).is_ok() && &magic == b"NCCH" {
                    summary.partitions_total += 1;
                    if decrypt_ncch_file_slice(&mut file, off, sz, keys, &mut buf)? {
                        summary.decrypted_sections += 1;
                    }
                }
            }
        } else if head.len() >= 0x2020 && read_u32_le(&head, 0x00) == 0x2020 {
            summary.format = "CIA".into();
            let hdr_sz = read_u32_le(&head, 0x00) as u64;
            let cert_sz = read_u32_le(&head, 0x08) as u64;
            let tik_sz = read_u32_le(&head, 0x0C) as u64;
            let tmd_sz = read_u32_le(&head, 0x10) as u64;
            let mut off = align_up(hdr_sz, 64);
            off = align_up(off + cert_sz, 64);
            off = align_up(off + tik_sz, 64);
            let tmd_off = off;
            let content_off = align_up(tmd_off + tmd_sz, 64);
            if tmd_sz >= 4 && tmd_sz <= 16 * 1024 * 1024 && tmd_off.saturating_add(tmd_sz) <= file_len {
                let mut tmd = vec![0u8; tmd_sz as usize];
                file.seek(SeekFrom::Start(tmd_off))?;
                file.read_exact(&mut tmd)?;
                let sig = u32::from_be_bytes([tmd[0], tmd[1], tmd[2], tmd[3]]);
                let tmd_hdr = tmd_hdr_off_from_sig(sig);
                let chunks_start = tmd_hdr + 0xC4 + 0x900;
                if tmd_hdr + 0xA0 <= tmd.len() {
                    let count = u16::from_be_bytes([tmd[tmd_hdr + 0x9E], tmd[tmd_hdr + 0x9F]]) as usize;
                    let mut cursor = content_off;
                    let mut any_chunk_updated = false;
                    for i in 0..count {
                        let rec = chunks_start + i * 0x30;
                        if rec + 0x30 > tmd.len() {
                            break;
                        }
                        let mut sz_b = [0u8; 8];
                        sz_b.copy_from_slice(&tmd[rec + 0x08..rec + 0x10]);
                        let c_sz = u64::from_be_bytes(sz_b);
                        if cursor.saturating_add(c_sz) <= file_len && c_sz >= 0x200 {
                            let mut magic = [0u8; 4];
                            file.seek(SeekFrom::Start(cursor + 0x100))?;
                            if file.read_exact(&mut magic).is_ok() && &magic == b"NCCH" {
                                summary.partitions_total += 1;
                                if decrypt_ncch_file_slice(&mut file, cursor, c_sz, keys, &mut buf)? {
                                    summary.decrypted_sections += 1;
                                    any_chunk_updated = true;
                                }
                                let t = u16::from_be_bytes([tmd[rec + 0x06], tmd[rec + 0x07]]) & !0x0001;
                                tmd[rec + 0x06..rec + 0x08].copy_from_slice(&t.to_be_bytes());
                                let chunk_sha = sha256_file_span(&mut file, cursor, c_sz, &mut buf)?;
                                tmd[rec + 0x10..rec + 0x30].copy_from_slice(&chunk_sha);
                            }
                        }
                        cursor = cursor.saturating_add(align_up(c_sz, 64));
                    }
                    if any_chunk_updated && chunks_start + count * 0x30 <= tmd.len() {
                        let info_off = tmd_hdr + 0xC4;
                        let chunks_hash: [u8; 32] = Sha256::digest(&tmd[chunks_start..chunks_start + count * 0x30]).into();
                        tmd[info_off + 0x04..info_off + 0x24].copy_from_slice(&chunks_hash);
                        let info_hash: [u8; 32] = Sha256::digest(&tmd[info_off..info_off + 0x900]).into();
                        tmd[tmd_hdr + 0xA4..tmd_hdr + 0xC4].copy_from_slice(&info_hash);
                        file.seek(SeekFrom::Start(tmd_off))?;
                        file.write_all(&tmd)?;
                    }
                }
            }
        } else {
            return Err(anyhow!("Unrecognized 3DS format for decryption"));
        }
        file.flush()?;
        Ok(summary)
    })();

    match res {
        Ok(summary) => {
            if same {
                if let Err(e) = crate::storage::replace_file_atomically(&work_dst, dst) {
                    let _ = fs::remove_file(&work_dst);
                    return Err(e);
                }
            }
            Ok(summary)
        }
        Err(e) => {
            let _ = fs::remove_file(&work_dst);
            Err(e)
        }
    }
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
    fn load_boot9_accepts_32kib_prot_and_64kib_full_identically() {
        let mut full = vec![0u8; 0x10000];
        full[0xD9D0..0xD9E0].fill(0x2C);
        full[0xD9E0..0xD9F0].fill(0x25);
        full[0xD9F0..0xDA00].fill(0x18);
        full[0xDA00..0xDA10].fill(0x1B);

        let prot = full[0x8000..0x10000].to_vec();
        assert_eq!(prot.len(), 0x8000);

        let mut ks_full = ThreeDsKeySet::default();
        ks_full.load_boot9(&full);
        let mut ks_prot = ThreeDsKeySet::default();
        ks_prot.load_boot9(&prot);

        assert_eq!(ks_full.slot_keys_x, ks_prot.slot_keys_x);
        for slot in [0x2Cu8, 0x25, 0x18, 0x1B] {
            assert_eq!(ks_prot.slot_keys_x.get(&slot), Some(&u128::from_be_bytes([slot; 16])));
        }

        // Buffers smaller than 32 KiB must be safely ignored
        let mut ks_small = ThreeDsKeySet::default();
        ks_small.load_boot9(&prot[..0x4000]);
        assert!(!ks_small.is_valid());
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

    #[test]
    fn decrypt_ncch_fail_closed_missing_seed_and_secondary_slot() {
        let mut ks = ThreeDsKeySet::default();
        ks.slot_keys_x.insert(0x2C, 0x1111_2222_3333_4444_5555_6666_7777_8888);

        let mut ncch_seed = vec![0u8; 0x400];
        ncch_seed[0x100..0x104].copy_from_slice(b"NCCH");
        ncch_seed[0x118..0x120].copy_from_slice(&0x0004_0000_0099_9900u64.to_le_bytes());
        ncch_seed[0x18F] = 0x20; // SeedCrypto without FixedCryptoKey
        ncch_seed[0x200..0x210].fill(0xAA);
        let orig_seed = ncch_seed.clone();
        assert!(decrypt_ncch_in_place(&mut ncch_seed, &ks).is_err());
        assert_eq!(ncch_seed, orig_seed);

        let mut ncch_sec = vec![0u8; 0x400];
        ncch_sec[0x100..0x104].copy_from_slice(b"NCCH");
        ncch_sec[0x18B] = 0x0A; // requires slot 0x18
        ncch_sec[0x18F] = 0x00;
        let orig_sec = ncch_sec.clone();
        assert!(decrypt_ncch_in_place(&mut ncch_sec, &ks).is_err());
        assert_eq!(ncch_sec, orig_sec);
    }

    #[test]
    fn decrypt_ncch_exefs_splits_key0_and_key1_for_code() {
        let mut ks = ThreeDsKeySet::default();
        let kx0 = 0x0102_0304_0506_0708_090A_0B0C_0D0E_0F10u128;
        let kx1 = 0x100F_0E0D_0C0B_0A09_0807_0605_0403_0201u128;
        ks.slot_keys_x.insert(0x2C, kx0);
        ks.slot_keys_x.insert(0x18, kx1);

        let key_y = [0x55u8; 16];
        let key0 = derive_normal_key(kx0, u128::from_be_bytes(key_y));
        let key1 = derive_normal_key(kx1, u128::from_be_bytes(key_y));

        let part_id = 0x0004_0000_0012_3400u64;
        let mut ncch = vec![0u8; 0xA00];
        ncch[0x00..0x10].copy_from_slice(&key_y);
        ncch[0x100..0x104].copy_from_slice(b"NCCH");
        ncch[0x108..0x110].copy_from_slice(&part_id.to_le_bytes());
        ncch[0x118..0x120].copy_from_slice(&part_id.to_le_bytes());
        ncch[0x18B] = 0x0A; // slot 0x18
        ncch[0x18F] = 0x00; // encrypted
        ncch[0x1A0..0x1A4].copy_from_slice(&2u32.to_le_bytes()); // exefs_off = 0x400
        ncch[0x1A4..0x1A8].copy_from_slice(&3u32.to_le_bytes()); // exefs_sz = 0x600

        // ExeFS header at 0x400: entry 0 = ".code" (off 0, len 0x200), entry 1 = "icon" (off 0x200, len 0x200)
        ncch[0x400..0x405].copy_from_slice(b".code");
        ncch[0x408..0x40C].copy_from_slice(&0u32.to_le_bytes());
        ncch[0x40C..0x410].copy_from_slice(&0x200u32.to_le_bytes());
        ncch[0x410..0x414].copy_from_slice(b"icon");
        ncch[0x418..0x41C].copy_from_slice(&0x200u32.to_le_bytes());
        ncch[0x41C..0x420].copy_from_slice(&0x200u32.to_le_bytes());

        let code_plain = vec![0xCAu8; 0x200];
        let icon_plain = vec![0x77u8; 0x200];
        ncch[0x600..0x800].copy_from_slice(&code_plain);
        ncch[0x800..0xA00].copy_from_slice(&icon_plain);

        // Encrypt per NCCH spec: header with key0, .code with key1 at rel=0x200, icon with key0 at rel=0x400
        apply_ncch_ctr(&key0, part_id, 2, &mut ncch[0x400..0x600]);
        apply_ncch_ctr_at(&key1, part_id, 2, 0x200, &mut ncch[0x600..0x800]);
        apply_ncch_ctr_at(&key0, part_id, 2, 0x400, &mut ncch[0x800..0xA00]);

        assert!(decrypt_ncch_in_place(&mut ncch, &ks).unwrap());
        assert_eq!(&ncch[0x600..0x800], code_plain.as_slice());
        assert_eq!(&ncch[0x800..0xA00], icon_plain.as_slice());
    }
}
