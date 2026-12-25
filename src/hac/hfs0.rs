//! Hierarchical File System 0 (HFS0) reader and builder (used inside XCI containers).
use std::io::Write;
use std::sync::Arc;

use anyhow::{anyhow, Result};
use sha2::{Digest, Sha256};

use crate::hac::pfs0::Pfs0WriteSource;
use crate::hac::storage::{SubStorage, VirtualStorage};
use crate::hac::{align_up, read_u32_le, read_u64_le};

#[derive(Debug, Clone)]
pub struct Hfs0Entry {
    pub name: String,
    pub offset: u64,
    pub size: u64,
    pub hashed_size: u32,
    pub sha256: [u8; 32],
}

#[derive(Debug, Clone)]
pub struct Hfs0Header {
    pub raw_header_size: u64,
    pub data_offset: u64,
    pub entries: Vec<Hfs0Entry>,
}

impl Hfs0Header {
    pub fn parse(storage: &dyn VirtualStorage, base_offset: u64) -> Result<Self> {
        if base_offset + 0x10 > storage.size() {
            return Err(anyhow!("HFS0 offset out of bounds"));
        }
        let hdr = storage.read_vec(base_offset, 0x10)?;
        if &hdr[0..4] != b"HFS0" {
            return Err(anyhow!("Invalid HFS0 magic at 0x{base_offset:X}"));
        }
        let count = read_u32_le(&hdr, 4) as usize;
        let str_tbl_sz = read_u32_le(&hdr, 8) as usize;
        if count > 65536 || str_tbl_sz > 16 * 1024 * 1024 {
            return Err(anyhow!("HFS0 dimensions out of range"));
        }
        let entries_off = base_offset + 0x10;
        let entries_sz = count * 0x40;
        let str_off = entries_off + entries_sz as u64;
        let raw_header_size = 0x10 + entries_sz as u64 + str_tbl_sz as u64;
        let data_offset = base_offset + raw_header_size;
        if data_offset > storage.size() {
            return Err(anyhow!("HFS0 header exceeds storage size"));
        }
        let entry_bytes = storage.read_vec(entries_off, entries_sz)?;
        let str_bytes = storage.read_vec(str_off, str_tbl_sz)?;
        let mut entries = Vec::with_capacity(count);
        for i in 0..count {
            let b = &entry_bytes[i * 0x40..(i + 1) * 0x40];
            let offset = read_u64_le(b, 0);
            let size = read_u64_le(b, 8);
            let name_off = read_u32_le(b, 16) as usize;
            let hashed_size = read_u32_le(b, 20);
            let mut sha256 = [0u8; 32];
            sha256.copy_from_slice(&b[32..64]);
            let name = if name_off < str_bytes.len() {
                let end = str_bytes[name_off..]
                    .iter()
                    .position(|&c| c == 0)
                    .map(|p| name_off + p)
                    .unwrap_or(str_bytes.len());
                String::from_utf8_lossy(&str_bytes[name_off..end]).to_string()
            } else {
                String::new()
            };
            entries.push(Hfs0Entry {
                name,
                offset,
                size,
                hashed_size,
                sha256,
            });
        }
        Ok(Self {
            raw_header_size,
            data_offset,
            entries,
        })
    }

    pub fn find(&self, name: &str) -> Option<&Hfs0Entry> {
        self.entries.iter().find(|e| e.name.eq_ignore_ascii_case(name))
    }

    pub fn open_entry(&self, storage: Arc<dyn VirtualStorage>, entry: &Hfs0Entry) -> Arc<dyn VirtualStorage> {
        Arc::new(SubStorage::new(storage, self.data_offset + entry.offset, entry.size))
    }
}

/// Computes SHA-256 of the first `hashed_size` bytes of a `Pfs0WriteSource` (capped at 0x200).
pub fn compute_hfs0_entry_hash(src: &Pfs0WriteSource) -> Result<(u32, [u8; 32])> {
    let sz = src.size();
    let hashed_size = sz.min(0x200) as usize;
    let mut head = vec![0u8; hashed_size];
    if hashed_size > 0 {
        match src {
            Pfs0WriteSource::Bytes(_, d) => head.copy_from_slice(&d[..hashed_size]),
            Pfs0WriteSource::File(_, path, _) => {
                use std::io::Read;
                let mut f = std::fs::File::open(path)?;
                f.read_exact(&mut head)?;
            }
            Pfs0WriteSource::Storage(_, st) => {
                st.read_exact_at(0, &mut head)?;
            }
        }
    }
    let mut h = Sha256::new();
    h.update(&head);
    let digest: [u8; 32] = h.finalize().into();
    Ok((hashed_size as u32, digest))
}

pub fn build_hfs0_header(
    entries: &[(String, u64, u32, [u8; 32])],
    align: u64,
) -> (Vec<u8>, Vec<u64>) {
    let mut str_table = Vec::new();
    let mut str_offsets = Vec::with_capacity(entries.len());
    for (name, _, _, _) in entries {
        str_offsets.push(str_table.len() as u32);
        str_table.extend_from_slice(name.as_bytes());
        str_table.push(0);
    }
    let raw_hdr_len = 0x10 + entries.len() * 0x40 + str_table.len();
    let padded_hdr_len = align_up(raw_hdr_len as u64, align) as usize;
    let padded_str_len = padded_hdr_len - (0x10 + entries.len() * 0x40);
    str_table.resize(padded_str_len, 0);

    let mut hdr = Vec::with_capacity(padded_hdr_len);
    hdr.extend_from_slice(b"HFS0");
    hdr.extend_from_slice(&(entries.len() as u32).to_le_bytes());
    hdr.extend_from_slice(&(padded_str_len as u32).to_le_bytes());
    hdr.extend_from_slice(&0u32.to_le_bytes());

    let mut offsets = Vec::with_capacity(entries.len());
    let mut cur_off = 0u64;
    for (i, (_, sz, hsz, sha)) in entries.iter().enumerate() {
        offsets.push(cur_off);
        hdr.extend_from_slice(&cur_off.to_le_bytes());
        hdr.extend_from_slice(&sz.to_le_bytes());
        hdr.extend_from_slice(&str_offsets[i].to_le_bytes());
        hdr.extend_from_slice(&hsz.to_le_bytes());
        hdr.extend_from_slice(&0u64.to_le_bytes());
        hdr.extend_from_slice(sha);
        cur_off += sz;
    }
    hdr.extend_from_slice(&str_table);
    (hdr, offsets)
}

pub fn build_empty_hfs0() -> Vec<u8> {
    let (hdr, _) = build_hfs0_header(&[], 0x200);
    hdr
}

pub fn write_hfs0_to_writer<W: Write>(
    writer: &mut W,
    sources: &[Pfs0WriteSource],
    align: u64,
    on_progress: Option<&dyn Fn(u64, u64)>,
) -> Result<u64> {
    let mut meta = Vec::with_capacity(sources.len());
    for s in sources {
        let (hsz, sha) = compute_hfs0_entry_hash(s)?;
        meta.push((s.name().to_string(), s.size(), hsz, sha));
    }
    let (hdr, _) = build_hfs0_header(&meta, align);
    let total = hdr.len() as u64 + sources.iter().map(|s| s.size()).sum::<u64>();
    writer.write_all(&hdr)?;
    let mut done = hdr.len() as u64;
    let mut buf = vec![0u8; 4 * 1024 * 1024];
    for s in sources {
        match s {
            Pfs0WriteSource::Bytes(_, d) => {
                writer.write_all(d)?;
                done += d.len() as u64;
                if let Some(cb) = on_progress {
                    cb(done, total);
                }
            }
            Pfs0WriteSource::File(_, path, _) => {
                use std::io::Read;
                let mut f = std::fs::File::open(path)?;
                loop {
                    let n = f.read(&mut buf)?;
                    if n == 0 {
                        break;
                    }
                    writer.write_all(&buf[..n])?;
                    done += n as u64;
                    if let Some(cb) = on_progress {
                        cb(done, total);
                    }
                }
            }
            Pfs0WriteSource::Storage(_, st) => {
                let mut off = 0u64;
                let sz = st.size();
                while off < sz {
                    let want = buf.len().min((sz - off) as usize);
                    let n = st.read_at(off, &mut buf[..want])?;
                    if n == 0 {
                        break;
                    }
                    writer.write_all(&buf[..n])?;
                    off += n as u64;
                    done += n as u64;
                    if let Some(cb) = on_progress {
                        cb(done, total);
                    }
                }
            }
        }
    }
    Ok(done)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hac::storage::MemoryStorage;

    #[test]
    fn hfs0_roundtrip_and_hash() {
        let srcs = vec![
            Pfs0WriteSource::Bytes("test.nca".into(), vec![0x55; 1024]),
        ];
        let mut out = Vec::new();
        write_hfs0_to_writer(&mut out, &srcs, 0x200, None).unwrap();
        let st = Arc::new(MemoryStorage::new(out));
        let hdr = Hfs0Header::parse(st.as_ref(), 0).unwrap();
        assert_eq!(hdr.entries.len(), 1);
        assert_eq!(hdr.entries[0].hashed_size, 0x200);
        let expected_sha: [u8; 32] = Sha256::digest(&vec![0x55u8; 0x200]).into();
        assert_eq!(hdr.entries[0].sha256, expected_sha);
    }
}
