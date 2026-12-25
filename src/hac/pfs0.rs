//! Partition File System 0 (PFS0) reader and streaming builder (NSP, ExeFS, Meta, Logo).
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use std::sync::Arc;

use anyhow::{anyhow, Result};

use crate::hac::storage::{SubStorage, VirtualStorage};
use crate::hac::{align_up, read_u32_le, read_u64_le};

#[derive(Debug, Clone)]
pub struct Pfs0Entry {
    pub name: String,
    pub offset: u64, // relative to data_offset
    pub size: u64,
}

#[derive(Debug, Clone)]
pub struct Pfs0Header {
    pub data_offset: u64,
    pub entries: Vec<Pfs0Entry>,
}

impl Pfs0Header {
    pub fn parse(storage: &dyn VirtualStorage) -> Result<Self> {
        if storage.size() < 0x10 {
            return Err(anyhow!("PFS0 too small: {} bytes", storage.size()));
        }
        let hdr = storage.read_vec(0, 0x10)?;
        if &hdr[0..4] != b"PFS0" {
            return Err(anyhow!("Invalid PFS0 magic: {:?}", &hdr[0..4]));
        }
        let count = read_u32_le(&hdr, 4) as usize;
        let str_tbl_sz = read_u32_le(&hdr, 8) as usize;
        if count > 65536 || str_tbl_sz > 16 * 1024 * 1024 {
            return Err(anyhow!("PFS0 header dimensions out of range: count={count}, str={str_tbl_sz}"));
        }
        let entries_off = 0x10u64;
        let entries_sz = count * 0x18;
        let str_off = entries_off + entries_sz as u64;
        let data_offset = str_off + str_tbl_sz as u64;
        if data_offset > storage.size() {
            return Err(anyhow!("PFS0 header exceeds storage size"));
        }
        let entry_bytes = storage.read_vec(entries_off, entries_sz)?;
        let str_bytes = storage.read_vec(str_off, str_tbl_sz)?;
        let mut entries = Vec::with_capacity(count);
        for i in 0..count {
            let b = &entry_bytes[i * 0x18..(i + 1) * 0x18];
            let offset = read_u64_le(b, 0);
            let size = read_u64_le(b, 8);
            let name_off = read_u32_le(b, 16) as usize;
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
            entries.push(Pfs0Entry { name, offset, size });
        }
        Ok(Self { data_offset, entries })
    }

    pub fn find(&self, name: &str) -> Option<&Pfs0Entry> {
        self.entries.iter().find(|e| e.name.eq_ignore_ascii_case(name))
    }

    pub fn open_entry(&self, storage: Arc<dyn VirtualStorage>, entry: &Pfs0Entry) -> Arc<dyn VirtualStorage> {
        Arc::new(SubStorage::new(storage, self.data_offset + entry.offset, entry.size))
    }
}

pub enum Pfs0WriteSource {
    Bytes(String, Vec<u8>),
    File(String, std::path::PathBuf, u64),
    Storage(String, Arc<dyn VirtualStorage>),
}

impl Pfs0WriteSource {
    pub fn name(&self) -> &str {
        match self {
            Self::Bytes(n, _) | Self::File(n, _, _) | Self::Storage(n, _) => n,
        }
    }

    pub fn size(&self) -> u64 {
        match self {
            Self::Bytes(_, d) => d.len() as u64,
            Self::File(_, _, sz) => *sz,
            Self::Storage(_, s) => s.size(),
        }
    }

    pub fn from_file(name: impl Into<String>, path: impl AsRef<Path>) -> Result<Self> {
        let p = path.as_ref().to_path_buf();
        let sz = std::fs::metadata(&p)?.len();
        Ok(Self::File(name.into(), p, sz))
    }
}

/// Builds the PFS0 header bytes aligned to `align` (0x20 standard for NSP/ExeFS).
pub fn build_pfs0_header(items: &[(String, u64)], align: u64) -> Vec<u8> {
    let mut str_table = Vec::new();
    let mut str_offsets = Vec::with_capacity(items.len());
    for (name, _) in items {
        str_offsets.push(str_table.len() as u32);
        str_table.extend_from_slice(name.as_bytes());
        str_table.push(0);
    }
    let raw_hdr_len = 0x10 + items.len() * 0x18 + str_table.len();
    let padded_hdr_len = align_up(raw_hdr_len as u64, align) as usize;
    let padded_str_len = padded_hdr_len - (0x10 + items.len() * 0x18);
    str_table.resize(padded_str_len, 0);

    let mut hdr = Vec::with_capacity(padded_hdr_len);
    hdr.extend_from_slice(b"PFS0");
    hdr.extend_from_slice(&(items.len() as u32).to_le_bytes());
    hdr.extend_from_slice(&(padded_str_len as u32).to_le_bytes());
    hdr.extend_from_slice(&0u32.to_le_bytes());

    let mut cur_off = 0u64;
    for (i, (_, sz)) in items.iter().enumerate() {
        hdr.extend_from_slice(&cur_off.to_le_bytes());
        hdr.extend_from_slice(&sz.to_le_bytes());
        hdr.extend_from_slice(&str_offsets[i].to_le_bytes());
        hdr.extend_from_slice(&0u32.to_le_bytes());
        cur_off += sz;
    }
    hdr.extend_from_slice(&str_table);
    hdr
}

pub fn build_pfs0_bytes(items: &[(String, Vec<u8>)]) -> Vec<u8> {
    let meta: Vec<(String, u64)> = items.iter().map(|(n, d)| (n.clone(), d.len() as u64)).collect();
    let mut out = build_pfs0_header(&meta, 0x20);
    for (_, d) in items {
        out.extend_from_slice(d);
    }
    out
}

pub fn write_pfs0_to_writer<W: Write>(
    writer: &mut W,
    sources: &[Pfs0WriteSource],
    on_progress: Option<&dyn Fn(u64, u64)>,
) -> Result<u64> {
    let meta: Vec<(String, u64)> = sources.iter().map(|s| (s.name().to_string(), s.size())).collect();
    let hdr = build_pfs0_header(&meta, 0x20);
    let total_data: u64 = meta.iter().map(|(_, s)| *s).sum();
    let total = hdr.len() as u64 + total_data;
    writer.write_all(&hdr)?;
    let mut done = hdr.len() as u64;
    let mut buf = vec![0u8; 4 * 1024 * 1024];

    for src in sources {
        match src {
            Pfs0WriteSource::Bytes(_, d) => {
                writer.write_all(d)?;
                done += d.len() as u64;
                if let Some(cb) = on_progress {
                    cb(done, total);
                }
            }
            Pfs0WriteSource::File(_, path, _) => {
                let mut f = File::open(path)?;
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
    fn pfs0_roundtrip() {
        let items = vec![
            ("alpha.nca".to_string(), b"hello world".to_vec()),
            ("beta.tik".to_string(), vec![0xAA; 128]),
        ];
        let raw = build_pfs0_bytes(&items);
        let st = Arc::new(MemoryStorage::new(raw));
        let hdr = Pfs0Header::parse(st.as_ref()).unwrap();
        assert_eq!(hdr.entries.len(), 2);
        let a = hdr.find("alpha.nca").unwrap();
        let data = hdr.open_entry(st.clone(), a).read_vec(0, a.size as usize).unwrap();
        assert_eq!(data, b"hello world");
    }
}
