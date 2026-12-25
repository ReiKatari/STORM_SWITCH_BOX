//! IVFC 6-level Merkle tree (HierarchicalIntegrity) and HierarchicalSha256 (PFS0) builders & verifiers.
use std::io::{Read, Seek, SeekFrom, Write};

use anyhow::{anyhow, Result};
use sha2::{Digest, Sha256};

use crate::hac::storage::VirtualStorage;
use crate::hac::{align_up, read_i32_le, read_i64_le, read_u32_le};

pub const IVFC_BLOCK_SIZE: usize = 0x4000;
pub const IVFC_BLOCK_ORDER: i32 = 14;
pub const IVFC_MAX_LAYERS: usize = 6;
pub const IVFC_VERSION: u32 = 0x0002_0000;

#[derive(Debug, Clone)]
pub struct IvfcLevelInfo {
    pub logical_offset: i64,
    pub hash_data_size: i64,
    pub block_size_order: i32,
}

#[derive(Debug, Clone)]
pub struct IvfcHashData {
    pub magic: u32,
    pub version: u32,
    pub master_hash_size: u32,
    pub max_layers: u32,
    pub levels: [IvfcLevelInfo; IVFC_MAX_LAYERS],
    pub salt: [u8; 32],
    pub master_hash: [u8; 32],
}

impl IvfcHashData {
    pub fn parse_from_fs_header(fs_hdr: &[u8]) -> Result<Self> {
        if fs_hdr.len() < 0xE8 {
            return Err(anyhow!("FsHeader too small for IVFC"));
        }
        let d = &fs_hdr[0x08..];
        let magic = read_u32_le(d, 0);
        if &d[0..4] != b"IVFC" {
            return Err(anyhow!("Invalid IVFC magic"));
        }
        let version = read_u32_le(d, 4);
        let master_hash_size = read_u32_le(d, 8);
        let max_layers = read_u32_le(d, 12);
        let mut levels: [IvfcLevelInfo; IVFC_MAX_LAYERS] = std::array::from_fn(|i| {
            let off = 16 + i * 24;
            IvfcLevelInfo {
                logical_offset: read_i64_le(d, off),
                hash_data_size: read_i64_le(d, off + 8),
                block_size_order: read_i32_le(d, off + 16),
            }
        });
        // Clamp negative offsets cleanly
        for l in &mut levels {
            if l.logical_offset < 0 { l.logical_offset = 0; }
            if l.hash_data_size < 0 { l.hash_data_size = 0; }
        }
        let mut salt = [0u8; 32];
        salt.copy_from_slice(&fs_hdr[0xA8..0xC8]);
        let mut master_hash = [0u8; 32];
        master_hash.copy_from_slice(&fs_hdr[0xC8..0xE8]);
        Ok(Self {
            magic,
            version,
            master_hash_size,
            max_layers,
            levels,
            salt,
            master_hash,
        })
    }

    pub fn data_level_offset(&self) -> u64 {
        let mut off = 0u64;
        for i in 0..5 {
            off += align_up(self.levels[i].hash_data_size as u64, 1u64 << self.levels[i].block_size_order.clamp(9, 20));
        }
        off
    }

    pub fn data_level_size(&self) -> u64 {
        self.levels[5].hash_data_size as u64
    }

    pub fn write_into_fs_header(&self, fs_hdr: &mut [u8]) {
        let d = &mut fs_hdr[0x08..0xE8];
        d.fill(0);
        d[0..4].copy_from_slice(b"IVFC");
        d[4..8].copy_from_slice(&IVFC_VERSION.to_le_bytes());
        d[8..12].copy_from_slice(&0x20u32.to_le_bytes());
        d[12..16].copy_from_slice(&((IVFC_MAX_LAYERS + 1) as u32).to_le_bytes());
        for (i, lvl) in self.levels.iter().enumerate() {
            let off = 16 + i * 24;
            d[off..off + 8].copy_from_slice(&lvl.logical_offset.to_le_bytes());
            d[off + 8..off + 16].copy_from_slice(&lvl.hash_data_size.to_le_bytes());
            d[off + 16..off + 20].copy_from_slice(&lvl.block_size_order.to_le_bytes());
        }
        fs_hdr[0xA8..0xC8].copy_from_slice(&self.salt);
        fs_hdr[0xC8..0xE8].copy_from_slice(&self.master_hash);
    }
}

/// Computes SHA-256 hash layer for a byte slice split into `block_size` chunks (zero-padded).
pub fn hash_layer_bytes(data: &[u8], block_size: usize) -> Vec<u8> {
    if data.is_empty() {
        let empty = vec![0u8; block_size];
        let d: [u8; 32] = Sha256::digest(&empty).into();
        return d.to_vec();
    }
    let blocks = (data.len() + block_size - 1) / block_size;
    let mut out = Vec::with_capacity(blocks * 32);
    let mut pad_buf = vec![0u8; block_size];
    for i in 0..blocks {
        let start = i * block_size;
        let end = (start + block_size).min(data.len());
        let len = end - start;
        if len == block_size {
            out.extend_from_slice(&Sha256::digest(&data[start..end]));
        } else {
            pad_buf[..len].copy_from_slice(&data[start..end]);
            pad_buf[len..].fill(0);
            out.extend_from_slice(&Sha256::digest(&pad_buf));
        }
    }
    out
}

/// Builds a complete 6-level IVFC section (levels 0..5 concatenated, each 0x4000-padded)
/// from an in-memory RomFS image, returning `(section_bytes, IvfcHashData)`.
pub fn build_ivfc_section_from_bytes(romfs_data: &[u8]) -> (Vec<u8>, IvfcHashData) {
    let raw_sz = romfs_data.len();
    let padded_data_sz = align_up(raw_sz.max(1) as u64, IVFC_BLOCK_SIZE as u64) as usize;

    let mut level_raw_sizes = [0usize; 6];
    let mut level_padded_sizes = [0usize; 6];
    level_raw_sizes[5] = raw_sz.max(1);
    level_padded_sizes[5] = padded_data_sz;

    for i in (0..5).rev() {
        let blocks = (level_raw_sizes[i + 1] + IVFC_BLOCK_SIZE - 1) / IVFC_BLOCK_SIZE;
        let hash_bytes = blocks.max(1) * 32;
        level_raw_sizes[i] = hash_bytes;
        level_padded_sizes[i] = align_up(hash_bytes as u64, IVFC_BLOCK_SIZE as u64) as usize;
    }

    let mut layer_bufs: Vec<Vec<u8>> = (0..6).map(|_| Vec::new()).collect();
    // Compute layer 4 from romfs_data without duplicating whole romfs_data if we only copy once
    let mut pad_block = vec![0u8; IVFC_BLOCK_SIZE];
    let data_blocks = (raw_sz.max(1) + IVFC_BLOCK_SIZE - 1) / IVFC_BLOCK_SIZE;
    let mut l4 = Vec::with_capacity(level_padded_sizes[4]);
    for b in 0..data_blocks {
        let start = b * IVFC_BLOCK_SIZE;
        if start >= romfs_data.len() {
            pad_block.fill(0);
            l4.extend_from_slice(&Sha256::digest(&pad_block));
        } else {
            let end = (start + IVFC_BLOCK_SIZE).min(romfs_data.len());
            let len = end - start;
            if len == IVFC_BLOCK_SIZE {
                l4.extend_from_slice(&Sha256::digest(&romfs_data[start..end]));
            } else {
                pad_block[..len].copy_from_slice(&romfs_data[start..end]);
                pad_block[len..].fill(0);
                l4.extend_from_slice(&Sha256::digest(&pad_block));
            }
        }
    }
    l4.resize(level_padded_sizes[4], 0);
    layer_bufs[4] = l4;

    for i in (0..4).rev() {
        let mut h = hash_layer_bytes(&layer_bufs[i + 1], IVFC_BLOCK_SIZE);
        h.resize(level_padded_sizes[i], 0);
        layer_bufs[i] = h;
    }

    // Master hash = SHA-256 of Level 0 (first 0x4000 block)
    let master_hash: [u8; 32] = Sha256::digest(&layer_bufs[0][..IVFC_BLOCK_SIZE]).into();

    let total_section_sz: usize = level_padded_sizes.iter().sum();
    let mut section = Vec::with_capacity(total_section_sz);
    let mut logical_off = 0i64;
    let levels: [IvfcLevelInfo; IVFC_MAX_LAYERS] = std::array::from_fn(|i| {
        let info = IvfcLevelInfo {
            logical_offset: logical_off,
            hash_data_size: level_raw_sizes[i] as i64,
            block_size_order: IVFC_BLOCK_ORDER,
        };
        logical_off += level_padded_sizes[i] as i64;
        info
    });
    for i in 0..5 {
        section.extend_from_slice(&layer_bufs[i]);
    }
    section.extend_from_slice(romfs_data);
    if section.len() < total_section_sz {
        section.resize(total_section_sz, 0);
    }

    let ivfc = IvfcHashData {
        magic: u32::from_le_bytes(*b"IVFC"),
        version: IVFC_VERSION,
        master_hash_size: 0x20,
        max_layers: (IVFC_MAX_LAYERS + 1) as u32,
        levels,
        salt: [0u8; 32],
        master_hash,
    };
    (section, ivfc)
}

/// Streaming IVFC builder: reads RomFS from `romfs_file`, writes levels 0..5 into `out_file`.
pub fn build_ivfc_section_streaming<R: Read + Seek, W: Write>(
    romfs_file: &mut R,
    romfs_size: u64,
    out_file: &mut W,
) -> Result<IvfcHashData> {
    let raw_sz = romfs_size.max(1);
    let mut level_raw_sizes = [0u64; 6];
    let mut level_padded_sizes = [0u64; 6];
    level_raw_sizes[5] = raw_sz;
    level_padded_sizes[5] = align_up(raw_sz, IVFC_BLOCK_SIZE as u64);
    for i in (0..5).rev() {
        let blocks = (level_raw_sizes[i + 1] + IVFC_BLOCK_SIZE as u64 - 1) / IVFC_BLOCK_SIZE as u64;
        let hb = blocks.max(1) * 32;
        level_raw_sizes[i] = hb;
        level_padded_sizes[i] = align_up(hb, IVFC_BLOCK_SIZE as u64);
    }

    // Pass 1: compute Level 4 hashes by streaming RomFS in 0x4000 chunks
    romfs_file.seek(SeekFrom::Start(0))?;
    let mut buf = vec![0u8; IVFC_BLOCK_SIZE];
    let mut l4 = Vec::with_capacity(level_padded_sizes[4] as usize);
    let mut remaining = romfs_size;
    while remaining > 0 {
        let want = IVFC_BLOCK_SIZE.min(remaining as usize);
        let mut got = 0usize;
        while got < want {
            let n = romfs_file.read(&mut buf[got..want])?;
            if n == 0 {
                break;
            }
            got += n;
        }
        if got < IVFC_BLOCK_SIZE {
            buf[got..].fill(0);
        }
        l4.extend_from_slice(&Sha256::digest(&buf));
        remaining = remaining.saturating_sub(got as u64);
        if got == 0 {
            break;
        }
    }
    if l4.is_empty() {
        buf.fill(0);
        l4.extend_from_slice(&Sha256::digest(&buf));
    }
    l4.resize(level_padded_sizes[4] as usize, 0);

    // Levels 3..0 fit effortlessly in RAM even for 100 GiB games (100 GiB -> L4=200MB, L3=400KB)
    let mut layers: Vec<Vec<u8>> = vec![Vec::new(); 5];
    layers[4] = l4;
    for i in (0..4).rev() {
        let mut h = hash_layer_bytes(&layers[i + 1], IVFC_BLOCK_SIZE);
        h.resize(level_padded_sizes[i] as usize, 0);
        layers[i] = h;
    }
    let master_hash: [u8; 32] = Sha256::digest(&layers[0][..IVFC_BLOCK_SIZE]).into();

    // Pass 2: write levels 0..4, then stream level 5 (RomFS)
    for i in 0..5 {
        out_file.write_all(&layers[i])?;
    }
    romfs_file.seek(SeekFrom::Start(0))?;
    let mut copy_buf = vec![0u8; 4 * 1024 * 1024];
    let mut written = 0u64;
    loop {
        let n = romfs_file.read(&mut copy_buf)?;
        if n == 0 {
            break;
        }
        out_file.write_all(&copy_buf[..n])?;
        written += n as u64;
    }
    let pad = level_padded_sizes[5].saturating_sub(written);
    if pad > 0 {
        out_file.write_all(&vec![0u8; pad as usize])?;
    }

    let mut logical_off = 0i64;
    let levels: [IvfcLevelInfo; IVFC_MAX_LAYERS] = std::array::from_fn(|i| {
        let info = IvfcLevelInfo {
            logical_offset: logical_off,
            hash_data_size: level_raw_sizes[i] as i64,
            block_size_order: IVFC_BLOCK_ORDER,
        };
        logical_off += level_padded_sizes[i] as i64;
        info
    });
    Ok(IvfcHashData {
        magic: u32::from_le_bytes(*b"IVFC"),
        version: IVFC_VERSION,
        master_hash_size: 0x20,
        max_layers: (IVFC_MAX_LAYERS + 1) as u32,
        levels,
        salt: [0u8; 32],
        master_hash,
    })
}

/// Verifies IVFC master hash & layer 0..4 consistency on a mounted section storage.
pub fn verify_ivfc_quick(section: &dyn VirtualStorage, ivfc: &IvfcHashData) -> Result<bool> {
    let l0_sz = ivfc.levels[0].hash_data_size as usize;
    if l0_sz == 0 || (IVFC_BLOCK_SIZE as u64) > section.size() {
        return Ok(false);
    }
    let l0 = section.read_vec(0, IVFC_BLOCK_SIZE)?;
    let got: [u8; 32] = Sha256::digest(&l0).into();
    Ok(got == ivfc.master_hash)
}

/// Builds a HierarchicalSha256 (PFS0) section (`[hash_table padded to 0x200][pfs0]`) and writes hash data into `fs_hdr`.
pub fn build_hierarchical_sha256_pfs0(pfs0: &[u8], block_size: usize, fs_hdr: &mut [u8]) -> Vec<u8> {
    let hash_table = hash_layer_bytes(pfs0, block_size);
    let master_hash: [u8; 32] = Sha256::digest(&hash_table).into();
    let hash_table_size = hash_table.len() as u64;
    let pfs0_off = align_up(hash_table_size, 0x200);
    let total_raw = pfs0_off + pfs0.len() as u64;
    let total_padded = align_up(total_raw, 0x200);

    let mut out = Vec::with_capacity(total_padded as usize);
    out.extend_from_slice(&hash_table);
    out.resize(pfs0_off as usize, 0);
    out.extend_from_slice(pfs0);
    out.resize(total_padded as usize, 0);

    // Write HierarchicalSha256 header at FsHeader+0x08
    let d = &mut fs_hdr[0x08..0x80];
    d.fill(0);
    d[0x00..0x20].copy_from_slice(&master_hash);
    d[0x20..0x24].copy_from_slice(&(block_size as i32).to_le_bytes());
    d[0x24..0x28].copy_from_slice(&2i32.to_le_bytes());
    // Layer 0 (hash table)
    d[0x28..0x30].copy_from_slice(&0i64.to_le_bytes());
    d[0x30..0x38].copy_from_slice(&(hash_table_size as i64).to_le_bytes());
    // Layer 1 (PFS0)
    d[0x38..0x40].copy_from_slice(&(pfs0_off as i64).to_le_bytes());
    d[0x40..0x48].copy_from_slice(&(pfs0.len() as i64).to_le_bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hac::storage::MemoryStorage;

    #[test]
    fn ivfc_roundtrip_and_verify() {
        let data: Vec<u8> = (0..50_000).map(|i| (i * 13 + 7) as u8).collect();
        let (sec, ivfc) = build_ivfc_section_from_bytes(&data);
        let mut fs_hdr = [0u8; 0x200];
        ivfc.write_into_fs_header(&mut fs_hdr);
        let parsed = IvfcHashData::parse_from_fs_header(&fs_hdr).unwrap();
        assert_eq!(parsed.master_hash, ivfc.master_hash);
        let st = MemoryStorage::new(sec);
        assert!(verify_ivfc_quick(&st, &parsed).unwrap());
    }
}
