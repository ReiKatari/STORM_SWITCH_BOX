//! Composable virtual random-access storage primitives matching LibHac `IStorage`.
use std::fs::File;
use std::path::Path;
use std::sync::Arc;

use anyhow::{anyhow, Result};

use crate::hac::keys::apply_aes_ctr_exact;

pub trait VirtualStorage: Send + Sync {
    fn size(&self) -> u64;
    fn read_at(&self, offset: u64, buf: &mut [u8]) -> Result<usize>;

    fn read_exact_at(&self, offset: u64, buf: &mut [u8]) -> Result<()> {
        let mut total = 0usize;
        while total < buf.len() {
            let n = self.read_at(offset + total as u64, &mut buf[total..])?;
            if n == 0 {
                return Err(anyhow!(
                    "Unexpected EOF reading storage at offset 0x{:X} (wanted {} bytes, got {})",
                    offset,
                    buf.len(),
                    total
                ));
            }
            total += n;
        }
        Ok(())
    }

    fn read_vec(&self, offset: u64, len: usize) -> Result<Vec<u8>> {
        let mut buf = vec![0u8; len];
        self.read_exact_at(offset, &mut buf)?;
        Ok(buf)
    }
}

pub struct MemoryStorage {
    data: Vec<u8>,
}

impl MemoryStorage {
    pub fn new(data: Vec<u8>) -> Self {
        Self { data }
    }
}

impl VirtualStorage for MemoryStorage {
    fn size(&self) -> u64 {
        self.data.len() as u64
    }

    fn read_at(&self, offset: u64, buf: &mut [u8]) -> Result<usize> {
        if offset >= self.data.len() as u64 {
            return Ok(0);
        }
        let start = offset as usize;
        let avail = self.data.len() - start;
        let n = avail.min(buf.len());
        buf[..n].copy_from_slice(&self.data[start..start + n]);
        Ok(n)
    }
}

pub struct ZeroStorage {
    len: u64,
}

impl ZeroStorage {
    pub fn new(len: u64) -> Self {
        Self { len }
    }
}

impl VirtualStorage for ZeroStorage {
    fn size(&self) -> u64 {
        self.len
    }

    fn read_at(&self, offset: u64, buf: &mut [u8]) -> Result<usize> {
        if offset >= self.len {
            return Ok(0);
        }
        let n = ((self.len - offset) as usize).min(buf.len());
        buf[..n].fill(0);
        Ok(n)
    }
}

pub struct FileStorage {
    file: File,
    len: u64,
}

impl FileStorage {
    pub fn open(path: &Path) -> Result<Self> {
        let f = File::open(path)?;
        let len = f.metadata()?.len();
        Ok(Self { file: f, len })
    }

    pub fn from_file(file: File) -> Result<Self> {
        let len = file.metadata()?.len();
        Ok(Self { file, len })
    }
}

impl VirtualStorage for FileStorage {
    fn size(&self) -> u64 {
        self.len
    }

    fn read_at(&self, offset: u64, buf: &mut [u8]) -> Result<usize> {
        if offset >= self.len || buf.is_empty() {
            return Ok(0);
        }
        let max_len = ((self.len - offset) as usize).min(buf.len());
        #[cfg(windows)]
        {
            use std::os::windows::fs::FileExt;
            let n = self.file.seek_read(&mut buf[..max_len], offset)?;
            Ok(n)
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::FileExt;
            let n = self.file.read_at(&mut buf[..max_len], offset)?;
            Ok(n)
        }
        #[cfg(not(any(windows, unix)))]
        {
            use std::io::{Read, Seek, SeekFrom};
            let mut f = self.file.try_clone()?;
            f.seek(SeekFrom::Start(offset))?;
            let n = f.read(&mut buf[..max_len])?;
            Ok(n)
        }
    }
}

pub struct SubStorage {
    base: Arc<dyn VirtualStorage>,
    offset: u64,
    len: u64,
}

impl SubStorage {
    pub fn new(base: Arc<dyn VirtualStorage>, offset: u64, len: u64) -> Self {
        let clamped_off = offset.min(base.size());
        let clamped_len = len.min(base.size().saturating_sub(clamped_off));
        Self {
            base,
            offset: clamped_off,
            len: clamped_len,
        }
    }
}

impl VirtualStorage for SubStorage {
    fn size(&self) -> u64 {
        self.len
    }

    fn read_at(&self, offset: u64, buf: &mut [u8]) -> Result<usize> {
        if offset >= self.len || buf.is_empty() {
            return Ok(0);
        }
        let to_read = ((self.len - offset) as usize).min(buf.len());
        self.base.read_at(self.offset + offset, &mut buf[..to_read])
    }
}

pub struct AesCtrStorage {
    base: Arc<dyn VirtualStorage>,
    key: [u8; 16],
    upper_iv_raw: [u8; 8],
    counter_offset_base: u64,
}

impl AesCtrStorage {
    /// `counter_offset_base` is the byte offset inside the NCA where `base` byte 0 resides.
    pub fn new(
        base: Arc<dyn VirtualStorage>,
        key: [u8; 16],
        upper_iv_raw: [u8; 8],
        counter_offset_base: u64,
    ) -> Self {
        Self {
            base,
            key,
            upper_iv_raw,
            counter_offset_base,
        }
    }
}

impl VirtualStorage for AesCtrStorage {
    fn size(&self) -> u64 {
        self.base.size()
    }

    fn read_at(&self, offset: u64, buf: &mut [u8]) -> Result<usize> {
        let n = self.base.read_at(offset, buf)?;
        if n == 0 {
            return Ok(0);
        }
        let abs = self.counter_offset_base + offset;
        let mut iv = [0u8; 16];
        for i in 0..8 {
            iv[i] = self.upper_iv_raw[7 - i];
        }
        iv[8..16].copy_from_slice(&(abs >> 4).to_be_bytes());
        let skip = (abs & 0xF) as usize;
        apply_aes_ctr_exact(&self.key, &iv, skip, &mut buf[..n]);
        Ok(n)
    }
}

pub struct ConcatStorage {
    parts: Vec<(u64, Arc<dyn VirtualStorage>)>, // (start_offset, storage)
    total_len: u64,
}

impl ConcatStorage {
    pub fn new(storages: Vec<Arc<dyn VirtualStorage>>) -> Self {
        let mut parts = Vec::with_capacity(storages.len());
        let mut cur = 0u64;
        for s in storages {
            let l = s.size();
            parts.push((cur, s));
            cur += l;
        }
        Self { parts, total_len: cur }
    }
}

impl VirtualStorage for ConcatStorage {
    fn size(&self) -> u64 {
        self.total_len
    }

    fn read_at(&self, offset: u64, buf: &mut [u8]) -> Result<usize> {
        if offset >= self.total_len || buf.is_empty() {
            return Ok(0);
        }
        let mut written = 0usize;
        let mut cur_off = offset;
        while written < buf.len() && cur_off < self.total_len {
            let idx = match self.parts.binary_search_by_key(&cur_off, |(s, _)| *s) {
                Ok(i) => i,
                Err(0) => break,
                Err(i) => i - 1,
            };
            let (start, ref st) = self.parts[idx];
            let local = cur_off - start;
            if local >= st.size() {
                break;
            }
            let want = (buf.len() - written).min((st.size() - local) as usize);
            let n = st.read_at(local, &mut buf[written..written + want])?;
            if n == 0 {
                break;
            }
            written += n;
            cur_off += n as u64;
        }
        Ok(written)
    }
}
