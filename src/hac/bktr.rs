//! Horizon BucketTree (`BKTR`), IndirectStorage (base+patch overlay), AesCtrExStorage, and SparseStorage.
use std::sync::Arc;

use anyhow::{anyhow, Result};

use crate::hac::keys::apply_aes_ctr_exact;
use crate::hac::storage::{VirtualStorage, ZeroStorage};
use crate::hac::{read_i32_le, read_i64_le, read_u32_le};

pub const BKTR_NODE_SIZE: u64 = 0x4000;

#[derive(Debug, Clone)]
pub struct BucketTreeHeader {
    pub entry_count: i32,
}

impl BucketTreeHeader {
    pub fn parse(data: &[u8]) -> Result<Self> {
        if data.len() < 0x10 {
            return Err(anyhow!("BKTR header too small"));
        }
        if &data[0..4] != b"BKTR" {
            return Err(anyhow!("Invalid BKTR magic"));
        }
        let ver = read_u32_le(data, 4);
        if ver != 1 {
            return Err(anyhow!("Unsupported BKTR version: {ver}"));
        }
        let entry_count = read_i32_le(data, 8);
        if entry_count < 0 {
            return Err(anyhow!("Negative BKTR entry count"));
        }
        Ok(Self { entry_count })
    }
}

#[derive(Debug, Clone, Copy)]
pub struct IndirectEntry {
    pub virtual_offset: i64,
    pub physical_offset: i64,
    pub storage_index: i32, // 0 = base, 1 = patch
}

#[derive(Debug, Clone, Copy)]
pub struct AesCtrExEntry {
    pub offset: i64,
    pub encryption: u8, // 0 = encrypted, 1 = plain
    pub generation: i32,
}

pub fn query_entry_set_count(node_size: u64, entry_size: u64, entry_count: i32) -> u64 {
    if entry_count <= 0 {
        return 0;
    }
    let per_node = (node_size - 0x10) / entry_size;
    ((entry_count as u64) + per_node - 1) / per_node
}

pub fn query_node_storage_size(node_size: u64, entry_size: u64, entry_count: i32) -> u64 {
    let entry_sets = query_entry_set_count(node_size, entry_size, entry_count);
    if entry_sets == 0 {
        return node_size;
    }
    let offsets_per_node = (node_size - 0x10) / 8;
    if entry_sets <= offsets_per_node {
        node_size
    } else {
        let l2 = (entry_sets + offsets_per_node - 1) / offsets_per_node;
        (1 + l2) * node_size
    }
}

/// Loads all flat entries from a BucketTree table storage (node_size = 0x4000).
pub fn parse_bktr_entries<T, F>(
    table_storage: &dyn VirtualStorage,
    entry_count: i32,
    entry_size: usize,
    parse_one: F,
) -> Result<(Vec<T>, i64)>
where
    F: Fn(&[u8]) -> T,
{
    if entry_count <= 0 {
        return Ok((Vec::new(), 0));
    }
    let node_size = BKTR_NODE_SIZE;
    let node_storage_sz = query_node_storage_size(node_size, entry_size as u64, entry_count);
    let entry_set_cnt = query_entry_set_count(node_size, entry_size as u64, entry_count);
    if node_storage_sz + entry_set_cnt * node_size > table_storage.size() {
        return Err(anyhow!("BKTR table exceeds storage bounds"));
    }

    let mut out = Vec::with_capacity(entry_count as usize);
    let mut end_offset = 0i64;
    let mut remaining = entry_count as usize;
    let mut node_buf = vec![0u8; node_size as usize];

    for set_idx in 0..entry_set_cnt {
        let off = node_storage_sz + set_idx * node_size;
        table_storage.read_exact_at(off, &mut node_buf)?;
        let count_in_node = read_i32_le(&node_buf, 4).max(0) as usize;
        end_offset = read_i64_le(&node_buf, 8);
        let take = count_in_node.min(remaining);
        for i in 0..take {
            let s = 0x10 + i * entry_size;
            if s + entry_size > node_buf.len() {
                break;
            }
            out.push(parse_one(&node_buf[s..s + entry_size]));
        }
        remaining = remaining.saturating_sub(take);
    }

    Ok((out, end_offset))
}

/// Virtual storage redirecting reads between `base` (index 0) and `patch` (index 1) via BKTR Indirect entries.
pub struct IndirectStorage {
    base: Arc<dyn VirtualStorage>,
    patch: Arc<dyn VirtualStorage>,
    entries: Vec<IndirectEntry>,
    end_offset: u64,
}

impl IndirectStorage {
    pub fn new(
        base: Arc<dyn VirtualStorage>,
        patch: Arc<dyn VirtualStorage>,
        entries: Vec<IndirectEntry>,
        end_offset: i64,
    ) -> Self {
        Self {
            base,
            patch,
            entries,
            end_offset: end_offset.max(0) as u64,
        }
    }

    pub fn from_table(
        base: Arc<dyn VirtualStorage>,
        patch: Arc<dyn VirtualStorage>,
        table_storage: &dyn VirtualStorage,
        header_bytes: &[u8],
    ) -> Result<Self> {
        let hdr = BucketTreeHeader::parse(header_bytes)?;
        let (entries, end_off) = parse_bktr_entries(table_storage, hdr.entry_count, 20, |b| IndirectEntry {
            virtual_offset: read_i64_le(b, 0),
            physical_offset: read_i64_le(b, 8),
            storage_index: read_i32_le(b, 16),
        })?;
        Ok(Self::new(base, patch, entries, end_off))
    }

    pub fn from_sparse(
        physical: Arc<dyn VirtualStorage>,
        table_storage: &dyn VirtualStorage,
        header_bytes: &[u8],
    ) -> Result<Self> {
        let hdr = BucketTreeHeader::parse(header_bytes)?;
        let (entries, end_off) = parse_bktr_entries(table_storage, hdr.entry_count, 20, |b| IndirectEntry {
            virtual_offset: read_i64_le(b, 0),
            physical_offset: read_i64_le(b, 8),
            storage_index: read_i32_le(b, 16),
        })?;
        let zero = Arc::new(ZeroStorage::new(end_off.max(0) as u64));
        // For sparse storage: storage_index 0 = physical data, 1 = zero fill
        Ok(Self::new(physical, zero, entries, end_off))
    }

    pub fn entries(&self) -> &[IndirectEntry] {
        &self.entries
    }
}

impl VirtualStorage for IndirectStorage {
    fn size(&self) -> u64 {
        self.end_offset
    }

    fn read_at(&self, offset: u64, buf: &mut [u8]) -> Result<usize> {
        if self.entries.is_empty() || offset >= self.end_offset || buf.is_empty() {
            return Ok(0);
        }
        let mut written = 0usize;
        let mut cur_voff = offset;
        let max_voff = self.end_offset.min(offset + buf.len() as u64);

        while cur_voff < max_voff {
            let idx = match self.entries.binary_search_by_key(&(cur_voff as i64), |e| e.virtual_offset) {
                Ok(i) => i,
                Err(0) => break,
                Err(i) => i - 1,
            };
            let entry = self.entries[idx];
            let next_voff = self
                .entries
                .get(idx + 1)
                .map(|e| e.virtual_offset.max(0) as u64)
                .unwrap_or(self.end_offset);
            if next_voff <= cur_voff {
                break;
            }
            let delta = cur_voff - entry.virtual_offset.max(0) as u64;
            let chunk = (max_voff - cur_voff).min(next_voff - cur_voff) as usize;
            let target = if entry.storage_index == 0 {
                &self.base
            } else {
                &self.patch
            };
            let phys = (entry.physical_offset.max(0) as u64) + delta;
            let dst = &mut buf[written..written + chunk];
            if phys >= target.size() {
                dst.fill(0);
            } else {
                let mut got = 0usize;
                while got < chunk {
                    let n = target.read_at(phys + got as u64, &mut dst[got..])?;
                    if n == 0 {
                        dst[got..].fill(0);
                        break;
                    }
                    got += n;
                }
            }
            written += chunk;
            cur_voff += chunk as u64;
        }
        Ok(written)
    }
}

/// BKTR AES-128-CTR-Ex storage (per-subsection generation counter).
pub struct AesCtrExStorage {
    base: Arc<dyn VirtualStorage>,
    key: [u8; 16],
    secure_value: u32,
    counter_offset_base: u64,
    entries: Vec<AesCtrExEntry>,
    end_offset: u64,
}

impl AesCtrExStorage {
    pub fn from_table(
        base: Arc<dyn VirtualStorage>,
        key: [u8; 16],
        secure_value: u32,
        counter_offset_base: u64,
        table_storage: &dyn VirtualStorage,
        header_bytes: &[u8],
    ) -> Result<Self> {
        let hdr = BucketTreeHeader::parse(header_bytes)?;
        let (entries, end_off) = parse_bktr_entries(table_storage, hdr.entry_count, 16, |b| AesCtrExEntry {
            offset: read_i64_le(b, 0),
            encryption: b[8],
            generation: read_i32_le(b, 12),
        })?;
        let base_sz = base.size();
        Ok(Self {
            base,
            key,
            secure_value,
            counter_offset_base,
            entries,
            end_offset: (end_off.max(0) as u64).min(base_sz),
        })
    }

    pub fn entries(&self) -> &[AesCtrExEntry] {
        &self.entries
    }
}

impl VirtualStorage for AesCtrExStorage {
    fn size(&self) -> u64 {
        self.base.size()
    }

    fn read_at(&self, offset: u64, buf: &mut [u8]) -> Result<usize> {
        if offset >= self.base.size() || buf.is_empty() {
            return Ok(0);
        }
        let max_len = ((self.base.size() - offset) as usize).min(buf.len());
        if self.entries.is_empty() {
            return self.base.read_at(offset, &mut buf[..max_len]);
        }

        let mut written = 0usize;
        let mut cur = offset;
        let limit = offset + max_len as u64;

        while cur < limit {
            let idx = match self.entries.binary_search_by_key(&(cur as i64), |e| e.offset) {
                Ok(i) => i,
                Err(0) => {
                    let end = (self.entries[0].offset.max(0) as u64).min(limit);
                    let Some(chunk_u64) = end.checked_sub(cur) else { break; };
                    let chunk = chunk_u64 as usize;
                    if chunk == 0 { break; }
                    let n = self.base.read_at(cur, &mut buf[written..written + chunk])?;
                    written += n;
                    cur += n as u64;
                    if n == 0 { break; }
                    continue;
                }
                Err(i) => i - 1,
            };
            let entry = self.entries[idx];
            let next_off = self
                .entries
                .get(idx + 1)
                .map(|e| e.offset.max(0) as u64)
                .unwrap_or(self.end_offset.max(limit));
            let chunk = (limit - cur).min(next_off.saturating_sub(cur)) as usize;
            if chunk == 0 {
                break;
            }
            let n = self.base.read_at(cur, &mut buf[written..written + chunk])?;
            if n == 0 {
                break;
            }
            if entry.encryption == 0 {
                // IV[0..4] = BE(secure_value), IV[4..8] = BE(generation), IV[8..16] = BE(abs >> 4)
                let abs = self.counter_offset_base + cur;
                let mut iv = [0u8; 16];
                iv[0..4].copy_from_slice(&self.secure_value.to_be_bytes());
                iv[4..8].copy_from_slice(&(entry.generation as u32).to_be_bytes());
                iv[8..16].copy_from_slice(&(abs >> 4).to_be_bytes());
                let skip = (abs & 0xF) as usize;
                apply_aes_ctr_exact(&self.key, &iv, skip, &mut buf[written..written + n]);
            }
            written += n;
            cur += n as u64;
        }
        Ok(written)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hac::storage::MemoryStorage;

    #[test]
    fn indirect_storage_merges_base_and_patch() {
        let base = Arc::new(MemoryStorage::new(b"AAAAAAAABBBBBBBB".to_vec()));
        let patch = Arc::new(MemoryStorage::new(b"XXXXXXXX".to_vec()));
        let entries = vec![
            IndirectEntry { virtual_offset: 0, physical_offset: 0, storage_index: 0 },
            IndirectEntry { virtual_offset: 4, physical_offset: 0, storage_index: 1 },
            IndirectEntry { virtual_offset: 12, physical_offset: 12, storage_index: 0 },
        ];
        let ind = IndirectStorage::new(base, patch, entries, 16);
        let out = ind.read_vec(0, 16).unwrap();
        assert_eq!(&out, b"AAAAXXXXXXXXBBBB");
    }
}
