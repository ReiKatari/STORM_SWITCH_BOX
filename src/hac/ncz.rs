//! Native Rust NCZ compressor & decompressor (Solid Zstd + Block NCZ v2 via rayon)
//! Supports full `NSP <-> NSZ` and `XCI <-> XCZ` with SmartSize Guard.
use std::io::{Read, Seek, SeekFrom, Write};
use std::sync::Arc;

use anyhow::{anyhow, Result};
use rayon::prelude::*;

use crate::hac::keys::{apply_aes_ctr_exact, SwitchKeySet};
use crate::hac::nca::NcaHeader;
use crate::hac::pfs0::{write_pfs0_to_writer, Pfs0Header, Pfs0WriteSource};
use crate::hac::storage::VirtualStorage;
use crate::hac::xci::{write_xci_to_writer, OpenedXci};
use crate::hac::{read_u32_le, read_u64_le};

pub const NCZ_UNCOMPRESSED_PREFIX: usize = 0x4000;
pub const NCZ_DEFAULT_BLOCK_EXP: u8 = 20; // 1 MiB blocks

#[derive(Debug, Clone)]
pub struct NczSection {
    pub offset: u64,
    pub size: u64,
    pub crypto_type: u64, // 1 = plain, 3 = AES-128-CTR, 4 = AES-128-CTR-Ex (BKTR)
    pub key: [u8; 16],
    pub ctr: [u8; 16],
}

impl NczSection {
    pub fn to_bytes(&self) -> [u8; 0x40] {
        let mut b = [0u8; 0x40];
        b[0x00..0x08].copy_from_slice(&self.offset.to_le_bytes());
        b[0x08..0x10].copy_from_slice(&self.size.to_le_bytes());
        b[0x10..0x18].copy_from_slice(&self.crypto_type.to_le_bytes());
        // 0x18..0x20 reserved 0
        b[0x20..0x30].copy_from_slice(&self.key);
        b[0x30..0x40].copy_from_slice(&self.ctr);
        b
    }

    pub fn from_bytes(b: &[u8]) -> Self {
        let mut key = [0u8; 16];
        let mut ctr = [0u8; 16];
        key.copy_from_slice(&b[0x20..0x30]);
        ctr.copy_from_slice(&b[0x30..0x40]);
        Self {
            offset: read_u64_le(b, 0x00),
            size: read_u64_le(b, 0x08),
            crypto_type: read_u64_le(b, 0x10),
            key,
            ctr,
        }
    }
}

pub fn build_ncz_sections_for_nca(nca_st: &dyn VirtualStorage, keys: &SwitchKeySet) -> Result<Vec<NczSection>> {
    let total = nca_st.size();
    let hdr = NcaHeader::parse_from_storage(nca_st, keys)?;
    let has_encrypted = hdr.fs_headers.iter().any(|fh| {
        let s = hdr.fs_entries[fh.index].start_offset().max(NCZ_UNCOMPRESSED_PREFIX as u64);
        let e = hdr.fs_entries[fh.index].end_offset().min(total);
        e > s && matches!(fh.encryption_type, 3 | 4 | 5 | 6)
    });
    let plain_key = if has_encrypted {
        hdr.resolve_content_key(keys)?
    } else {
        [0u8; 16]
    };
    let mut sections: Vec<NczSection> = Vec::new();
    let mut cursor = NCZ_UNCOMPRESSED_PREFIX as u64;

    let mut fs_sorted: Vec<_> = hdr
        .fs_headers
        .iter()
        .map(|fh| (hdr.fs_entries[fh.index].start_offset(), hdr.fs_entries[fh.index].end_offset(), fh))
        .collect();
    fs_sorted.sort_by_key(|(s, _, _)| *s);

    for (start, end, fh) in fs_sorted {
        let s = start.max(NCZ_UNCOMPRESSED_PREFIX as u64);
        let e = end.min(total);
        if e <= s {
            continue;
        }
        if s > cursor {
            sections.push(NczSection {
                offset: cursor,
                size: s - cursor,
                crypto_type: 1,
                key: [0u8; 16],
                ctr: [0u8; 16],
            });
        }
        let mut ctr = [0u8; 16];
        for i in 0..8 {
            ctr[i] = fh.upper_iv_raw[7 - i];
        }
        let crypto_type = match fh.encryption_type {
            3 | 5 => 3,
            4 | 6 => 3, // BKTR body encrypted section stored as crypto_type=3 for universal Eden/Yuzu/Ryujinx compatibility
            _ => 1,
        };
        sections.push(NczSection {
            offset: s,
            size: e - s,
            crypto_type,
            key: if crypto_type == 1 { [0u8; 16] } else { plain_key },
            ctr: if crypto_type == 1 { [0u8; 16] } else { ctr },
        });
        cursor = e;
    }

    if cursor < total {
        sections.push(NczSection {
            offset: cursor,
            size: total - cursor,
            crypto_type: 1,
            key: [0u8; 16],
            ctr: [0u8; 16],
        });
    }
    Ok(sections)
}

fn transform_section_slice(sections: &[NczSection], abs_off: u64, buf: &mut [u8]) {
    let mut pos = 0usize;
    while pos < buf.len() {
        let cur = abs_off + pos as u64;
        let sec = sections.iter().find(|s| cur >= s.offset && cur < s.offset + s.size);
        let Some(sec) = sec else {
            break;
        };
        let sec_end = sec.offset + sec.size;
        let take = (buf.len() - pos).min((sec_end - cur) as usize);
        if sec.crypto_type == 3 || sec.crypto_type == 4 {
            let mut iv = sec.ctr;
            iv[8..16].copy_from_slice(&(cur >> 4).to_be_bytes());
            let skip = (cur & 0xF) as usize;
            apply_aes_ctr_exact(&sec.key, &iv, skip, &mut buf[pos..pos + take]);
        }
        pos += take;
    }
}

/// Compresses an NCA storage into an NCZ byte stream (block NCZ v2 or solid Zstd).
pub fn compress_nca_to_ncz_writer<W: Write>(
    nca_st: &dyn VirtualStorage,
    keys: &SwitchKeySet,
    out: &mut W,
    level: i32,
    block_mode: bool,
    smart_size_guard: bool,
    on_progress: Option<&dyn Fn(u64, u64)>,
) -> Result<bool> {
    compress_nca_to_ncz_writer_ext(nca_st, keys, out, level, block_mode, 1, 0, smart_size_guard, on_progress)
}

/// Streams an NCA into a seekable NCZ writer (`File` / `Cursor`) without holding all compressed
/// blocks in RAM, backpatching the NCZBLOCK v2 size table in-place.
#[allow(clippy::too_many_arguments)]
pub fn compress_nca_to_ncz_seekable<W: Write + Seek>(
    nca_st: &dyn VirtualStorage,
    keys: &SwitchKeySet,
    out: &mut W,
    level: i32,
    block_mode: bool,
    block_size_mb: u32,
    threads: u32,
    smart_size_guard: bool,
    on_progress: Option<&dyn Fn(u64, u64)>,
) -> Result<bool> {
    if !block_mode {
        return compress_nca_to_ncz_writer_ext(
            nca_st,
            keys,
            out,
            level,
            false,
            block_size_mb,
            threads,
            smart_size_guard,
            on_progress,
        );
    }
    let total = nca_st.size();
    if total <= (NCZ_UNCOMPRESSED_PREFIX as u64) + 1024 {
        return Ok(false);
    }
    let sections = build_ncz_sections_for_nca(nca_st, keys)?;
    let prefix = nca_st.read_vec(0, NCZ_UNCOMPRESSED_PREFIX)?;
    let body_size = total - NCZ_UNCOMPRESSED_PREFIX as u64;

    let clamped_mb = block_size_mb.clamp(1, 64).next_power_of_two();
    let block_exp = ((clamped_mb as u64) * 1024 * 1024).trailing_zeros() as u8;
    let block_exp = block_exp.clamp(14, 26);
    let block_size = 1usize << block_exp;
    let num_blocks = ((body_size + block_size as u64 - 1) / block_size as u64) as usize;

    let start_pos = out.stream_position()?;
    out.write_all(&prefix)?;
    out.write_all(b"NCZSECTN")?;
    out.write_all(&(sections.len() as u64).to_le_bytes())?;
    for s in &sections {
        out.write_all(&s.to_bytes())?;
    }
    out.write_all(b"NCZBLOCK")?;
    out.write_all(&[2, 1, 0, block_exp])?;
    out.write_all(&(num_blocks as u32).to_le_bytes())?;
    out.write_all(&body_size.to_le_bytes())?;
    let sz_table_pos = out.stream_position()?;
    // Reserve placeholder u32 size table (4 bytes per block)
    let zero_chunk = [0u8; 4096];
    let mut rem_tbl = num_blocks * 4;
    while rem_tbl > 0 {
        let w = rem_tbl.min(zero_chunk.len());
        out.write_all(&zero_chunk[..w])?;
        rem_tbl -= w;
    }

    let low_ram = is_low_ram_or_32bit();
    let eff_level = if low_ram { level.clamp(1, 9) } else { level.clamp(1, 22) };
    let eff_threads = if low_ram {
        if threads == 0 { 2 } else { threads.clamp(1, 2) }
    } else {
        threads
    };

    let pool_opt = if eff_threads > 0 {
        rayon::ThreadPoolBuilder::new().num_threads(eff_threads as usize).build().ok()
    } else {
        None
    };

    let mut block_sizes: Vec<u32> = Vec::with_capacity(num_blocks);
    let mut total_written = NCZ_UNCOMPRESSED_PREFIX as u64
        + 16
        + (sections.len() as u64) * 0x40
        + 24
        + (num_blocks as u64) * 4;

    let batch_blocks = if low_ram {
        2usize
    } else if block_size >= 4 * 1024 * 1024 {
        4usize
    } else {
        16usize
    };
    let mut done_blocks = 0usize;
    while done_blocks < num_blocks {
        let end_block = (done_blocks + batch_blocks).min(num_blocks);
        let mut raw_batch: Vec<Vec<u8>> = Vec::with_capacity(end_block - done_blocks);
        for b in done_blocks..end_block {
            let abs = NCZ_UNCOMPRESSED_PREFIX as u64 + (b as u64) * (block_size as u64);
            let len = (total - abs).min(block_size as u64) as usize;
            let mut raw = nca_st.read_vec(abs, len)?;
            transform_section_slice(&sections, abs, &mut raw);
            raw_batch.push(raw);
        }
        let compress_one = |raw: Vec<u8>| -> Vec<u8> {
            let c = zstd::bulk::compress(&raw, eff_level).unwrap_or_else(|_| raw.clone());
            if c.len() < raw.len() { c } else { raw }
        };
        let compressed: Vec<Vec<u8>> = match pool_opt {
            Some(ref p) => p.install(|| raw_batch.into_par_iter().map(compress_one).collect()),
            None => raw_batch.into_par_iter().map(compress_one).collect(),
        };
        for cb in compressed {
            block_sizes.push(cb.len() as u32);
            total_written = total_written.saturating_add(cb.len() as u64);
            out.write_all(&cb)?;
        }
        done_blocks = end_block;
        if let Some(cb) = on_progress {
            cb((done_blocks as u64 * block_size as u64).min(body_size), body_size);
        }
        if smart_size_guard && total_written >= total {
            out.seek(SeekFrom::Start(start_pos))?;
            return Ok(false);
        }
    }

    if smart_size_guard && total_written >= total {
        out.seek(SeekFrom::Start(start_pos))?;
        return Ok(false);
    }

    let end_pos = out.stream_position()?;
    out.seek(SeekFrom::Start(sz_table_pos))?;
    let mut tbl_buf = Vec::with_capacity(block_sizes.len() * 4);
    for sz in &block_sizes {
        tbl_buf.extend_from_slice(&sz.to_le_bytes());
    }
    out.write_all(&tbl_buf)?;
    out.seek(SeekFrom::Start(end_pos))?;
    Ok(true)
}

#[allow(clippy::too_many_arguments)]
pub fn compress_nca_to_ncz_writer_ext<W: Write>(
    nca_st: &dyn VirtualStorage,
    keys: &SwitchKeySet,
    out: &mut W,
    level: i32,
    block_mode: bool,
    block_size_mb: u32,
    threads: u32,
    smart_size_guard: bool,
    on_progress: Option<&dyn Fn(u64, u64)>,
) -> Result<bool> {
    let total = nca_st.size();
    if total <= (NCZ_UNCOMPRESSED_PREFIX as u64) + 1024 {
        return Ok(false);
    }
    let sections = build_ncz_sections_for_nca(nca_st, keys)?;
    let prefix = nca_st.read_vec(0, NCZ_UNCOMPRESSED_PREFIX)?;
    let body_size = total - NCZ_UNCOMPRESSED_PREFIX as u64;

    if block_mode {
        // Stream block-compressed NCZ v2 through a seekable temp file so multi-GB NCAs never hold
        // all compressed blocks in RAM (`Vec<Vec<u8>>`).
        let tmp_path = std::env::temp_dir().join(format!("STORM_TMP_NCZBLK_{}.tmp", rand::random::<u32>()));
        let mut tmp_f = std::fs::File::create(&tmp_path)?;
        let res = (|| -> Result<bool> {
            let ok = compress_nca_to_ncz_seekable(
                nca_st,
                keys,
                &mut tmp_f,
                level,
                true,
                block_size_mb,
                threads,
                smart_size_guard,
                on_progress,
            )?;
            if !ok {
                return Ok(false);
            }
            tmp_f.flush()?;
            drop(tmp_f);
            let mut rf = std::fs::File::open(&tmp_path)?;
            let mut copy_buf = vec![0u8; 4 * 1024 * 1024];
            loop {
                let n = rf.read(&mut copy_buf)?;
                if n == 0 {
                    break;
                }
                out.write_all(&copy_buf[..n])?;
            }
            Ok(true)
        })();
        let _ = std::fs::remove_file(&tmp_path);
        return res;
    } else {
        // Stream solid NCZ directly to a temp file (or straight to writer) to avoid multi-GB RAM buffering.
        let (solid_level, solid_threads, chunk_cap) =
            effective_solid_ncz_params(level, threads, is_low_ram_or_32bit());
        if !smart_size_guard {
            out.write_all(&prefix)?;
            out.write_all(b"NCZSECTN")?;
            out.write_all(&(sections.len() as u64).to_le_bytes())?;
            for s in &sections {
                out.write_all(&s.to_bytes())?;
            }
            let mut enc = zstd::stream::write::Encoder::new(out, solid_level)?;
            if solid_threads > 0 {
                let _ = enc.multithread(solid_threads);
            }
            let mut chunk = vec![0u8; chunk_cap];
            let mut off = NCZ_UNCOMPRESSED_PREFIX as u64;
            while off < total {
                let want = chunk.len().min((total - off) as usize);
                let n = nca_st.read_at(off, &mut chunk[..want])?;
                if n == 0 {
                    break;
                }
                transform_section_slice(&sections, off, &mut chunk[..n]);
                enc.write_all(&chunk[..n])?;
                off += n as u64;
                if let Some(cb) = on_progress {
                    cb(off - NCZ_UNCOMPRESSED_PREFIX as u64, body_size);
                }
            }
            enc.finish()?;
            return Ok(true);
        }

        let tmp_path = std::env::temp_dir().join(format!("STORM_NCZ_SOLID_{}.tmp", rand::random::<u32>()));
        let mut tmp_f = std::fs::File::create(&tmp_path)?;
        let res = (|| -> Result<bool> {
            tmp_f.write_all(&prefix)?;
            tmp_f.write_all(b"NCZSECTN")?;
            tmp_f.write_all(&(sections.len() as u64).to_le_bytes())?;
            for s in &sections {
                tmp_f.write_all(&s.to_bytes())?;
            }
            {
                let mut enc = zstd::stream::write::Encoder::new(&mut tmp_f, solid_level)?;
                if solid_threads > 0 {
                    let _ = enc.multithread(solid_threads);
                }
                let mut chunk = vec![0u8; chunk_cap];
                let mut off = NCZ_UNCOMPRESSED_PREFIX as u64;
                while off < total {
                    let want = chunk.len().min((total - off) as usize);
                    let n = nca_st.read_at(off, &mut chunk[..want])?;
                    if n == 0 {
                        break;
                    }
                    transform_section_slice(&sections, off, &mut chunk[..n]);
                    enc.write_all(&chunk[..n])?;
                    off += n as u64;
                    if let Some(cb) = on_progress {
                        cb(off - NCZ_UNCOMPRESSED_PREFIX as u64, body_size);
                    }
                }
                enc.finish()?;
            }
            tmp_f.flush()?;
            let comp_len = tmp_f.metadata()?.len();
            if comp_len >= total {
                return Ok(false);
            }
            drop(tmp_f);
            let mut rf = std::fs::File::open(&tmp_path)?;
            let mut copy_buf = vec![0u8; chunk_cap];
            loop {
                let n = rf.read(&mut copy_buf)?;
                if n == 0 {
                    break;
                }
                out.write_all(&copy_buf[..n])?;
            }
            Ok(true)
        })();
        let _ = std::fs::remove_file(&tmp_path);
        res
    }
}

pub(crate) fn effective_solid_ncz_params(level: i32, threads: u32, low_ram: bool) -> (i32, u32, usize) {
    if low_ram {
        let eff_level = level.clamp(1, 9);
        let eff_threads = if threads == 0 { 2 } else { threads.clamp(1, 2) };
        (eff_level, eff_threads, 1024 * 1024)
    } else {
        (level.clamp(1, 22), threads, 4 * 1024 * 1024)
    }
}

struct StorageReader<'a> {
    storage: &'a dyn VirtualStorage,
    pos: u64,
    end: u64,
    progress: Option<std::sync::Arc<std::sync::atomic::AtomicU64>>,
}

impl<'a> std::io::Read for StorageReader<'a> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.pos >= self.end || buf.is_empty() {
            return Ok(0);
        }
        let avail = (self.end - self.pos) as usize;
        let to_read = buf.len().min(avail);
        let got = self
            .storage
            .read_at(self.pos, &mut buf[..to_read])
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        self.pos += got as u64;
        if let Some(ref counter) = self.progress {
            counter.fetch_add(got as u64, std::sync::atomic::Ordering::Relaxed);
        }
        Ok(got)
    }
}

/// Returns true on 32-bit targets or when Android Low-RAM mode is active.
pub fn is_low_ram_or_32bit() -> bool {
    if cfg!(target_pointer_width = "32") {
        return true;
    }
    #[cfg(target_os = "android")]
    {
        if crate::android::is_android_low_ram() {
            return true;
        }
    }
    std::env::var("STORM_LOW_RAM").ok().as_deref() == Some("1")
}

/// Hard-capped `Write` wrapper preventing crafted Zstd/NCZ bombs from OOM-aborting RAM buffers.
pub struct LimitedWriter<W: Write> {
    inner: W,
    written: u64,
    max_bytes: u64,
}

impl<W: Write> LimitedWriter<W> {
    pub fn new(inner: W, max_bytes: u64) -> Self {
        Self { inner, written: 0, max_bytes }
    }
    pub fn into_inner(self) -> W {
        self.inner
    }
}

impl<W: Write> Write for LimitedWriter<W> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let next = self.written.saturating_add(buf.len() as u64);
        if next > self.max_bytes {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("NCZ decompressed size exceeds cap of {} bytes", self.max_bytes),
            ));
        }
        let n = self.inner.write(buf)?;
        self.written = self.written.saturating_add(n as u64);
        Ok(n)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}

/// Reads and parses only the uncompressed `0x4000` NCA header prefix of an NCZ entry without decompressing body.
pub fn inspect_ncz_nca_header(ncz_st: &dyn VirtualStorage, keys: &SwitchKeySet) -> Option<NcaHeader> {
    if ncz_st.size() < NCZ_UNCOMPRESSED_PREFIX as u64 {
        return None;
    }
    let prefix = ncz_st.read_vec(0, NCZ_UNCOMPRESSED_PREFIX).ok()?;
    let mem = crate::hac::storage::MemoryStorage::new(prefix);
    NcaHeader::parse_from_storage(&mem, keys).ok()
}

/// Decompresses an NCZ stream with a strict upper bound on total decompressed output bytes.
pub fn decompress_ncz_to_writer_capped<W: Write>(
    ncz_st: &dyn VirtualStorage,
    out: &mut W,
    max_bytes: u64,
    on_progress: Option<&dyn Fn(u64, u64)>,
) -> Result<u64> {
    let mut lim = LimitedWriter::new(out, max_bytes);
    decompress_ncz_to_writer(ncz_st, &mut lim, on_progress)
}

/// Decompresses an NCZ stream back into an exact byte-identical encrypted NCA stream.
pub fn decompress_ncz_to_writer<W: Write>(
    ncz_st: &dyn VirtualStorage,
    out: &mut W,
    on_progress: Option<&dyn Fn(u64, u64)>,
) -> Result<u64> {
    if ncz_st.size() < (NCZ_UNCOMPRESSED_PREFIX as u64) + 16 {
        return Err(anyhow!("NCZ too small"));
    }
    let prefix = ncz_st.read_vec(0, NCZ_UNCOMPRESSED_PREFIX)?;
    let sectn_hdr = ncz_st.read_vec(NCZ_UNCOMPRESSED_PREFIX as u64, 16)?;
    if &sectn_hdr[0..8] != b"NCZSECTN" {
        return Err(anyhow!("Missing NCZSECTN magic"));
    }
    const MAX_NCZ_SECTIONS: usize = 65_536;
    const MAX_NCZ_BLOCKS: usize = 4_000_000;
    let count_u64 = read_u64_le(&sectn_hdr, 8);
    if count_u64 > MAX_NCZ_SECTIONS as u64 {
        return Err(anyhow!("NCZ section count out of bounds: {count_u64}"));
    }
    let count = count_u64 as usize;
    let mut pos = (NCZ_UNCOMPRESSED_PREFIX as u64) + 16;
    let sec_len = count.checked_mul(0x40).ok_or_else(|| anyhow!("NCZ section table overflow"))?;
    if pos.saturating_add(sec_len as u64) > ncz_st.size() {
        return Err(anyhow!("NCZ section table exceeds container size"));
    }
    let sec_bytes = ncz_st.read_vec(pos, sec_len)?;
    pos += sec_len as u64;
    let sections: Vec<NczSection> = (0..count)
        .map(|i| NczSection::from_bytes(&sec_bytes[i * 0x40..(i + 1) * 0x40]))
        .collect();

    out.write_all(&prefix)?;
    let mut written = prefix.len() as u64;
    let mut abs_off = NCZ_UNCOMPRESSED_PREFIX as u64;

    let peek = ncz_st.read_vec(pos, 8.min((ncz_st.size() - pos) as usize))?;
    if peek == b"NCZBLOCK" {
        let bhdr = ncz_st.read_vec(pos, 24)?;
        pos += 24;
        let block_exp = bhdr[11];
        if !(14..=24).contains(&block_exp) {
            return Err(anyhow!("Invalid or unsafe NCZBLOCK block exponent: {block_exp} (allowed 14..=24)"));
        }
        let block_size = 1usize << block_exp;
        let num_blocks = read_u32_le(&bhdr, 12) as usize;
        if num_blocks > MAX_NCZ_BLOCKS {
            return Err(anyhow!("NCZBLOCK block count out of bounds: {num_blocks}"));
        }
        let decomp_size = read_u64_le(&bhdr, 16);
        let sz_tbl_len = num_blocks.checked_mul(4).ok_or_else(|| anyhow!("NCZBLOCK table overflow"))?;
        if pos.saturating_add(sz_tbl_len as u64) > ncz_st.size() {
            return Err(anyhow!("NCZBLOCK size table exceeds container size"));
        }
        let sz_tbl_bytes = ncz_st.read_vec(pos, sz_tbl_len)?;
        pos += sz_tbl_len as u64;

        let mut remaining = decomp_size;
        for i in 0..num_blocks {
            let comp_sz = read_u32_le(&sz_tbl_bytes, i * 4) as usize;
            let raw_expected = remaining.min(block_size as u64) as usize;
            let max_comp = raw_expected.saturating_mul(2).max(16 * 1024 * 1024);
            if comp_sz > max_comp || pos.saturating_add(comp_sz as u64) > ncz_st.size() {
                return Err(anyhow!("NCZBLOCK #{i} size out of bounds ({comp_sz} bytes)"));
            }
            let comp_buf = ncz_st.read_vec(pos, comp_sz)?;
            pos += comp_sz as u64;
            let mut plain = if comp_sz == raw_expected {
                comp_buf
            } else {
                {
                    let mut dec = zstd::stream::read::Decoder::new(std::io::Cursor::new(&comp_buf))?;
                    let mut lw = LimitedWriter::new(Vec::with_capacity(raw_expected.min(1024 * 1024)), raw_expected as u64);
                    std::io::copy(&mut dec, &mut lw)?;
                    let out_vec = lw.into_inner();
                    if out_vec.len() != raw_expected {
                        return Err(anyhow!("NCZBLOCK #{i} decompressed length mismatch: expected {raw_expected}, got {}", out_vec.len()));
                    }
                    out_vec
                }
            };
            transform_section_slice(&sections, abs_off, &mut plain);
            out.write_all(&plain)?;
            abs_off += plain.len() as u64;
            written += plain.len() as u64;
            remaining = remaining.saturating_sub(plain.len() as u64);
            if let Some(cb) = on_progress {
                cb(abs_off - NCZ_UNCOMPRESSED_PREFIX as u64, decomp_size);
            }
        }
    } else {
        // Solid Zstd stream (streaming via StorageReader without loading full stream into RAM)
        let stream_start = pos;
        let stream_end = ncz_st.size();
        let stream_len = stream_end.saturating_sub(stream_start);
        let progress_counter = on_progress.map(|_| std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0)));
        let reader = StorageReader {
            storage: ncz_st,
            pos: stream_start,
            end: stream_end,
            progress: progress_counter.clone(),
        };
        let mut decoder = zstd::stream::read::Decoder::new(reader)?;
        let mut buf = vec![0u8; 4 * 1024 * 1024];
        loop {
            let n = decoder.read(&mut buf)?;
            if n == 0 {
                break;
            }
            transform_section_slice(&sections, abs_off, &mut buf[..n]);
            out.write_all(&buf[..n])?;
            abs_off += n as u64;
            written += n as u64;
            if let (Some(cb), Some(ref counter)) = (on_progress, &progress_counter) {
                cb(
                    counter.load(std::sync::atomic::Ordering::Relaxed).min(stream_len),
                    stream_len,
                );
            }
        }
    }
    Ok(written)
}

/// Checks if an NCA header fits minimum size for compression (skip `.cnmt.nca` and tiny NCAs).
pub fn should_compress_entry(name: &str, size: u64) -> bool {
    let low = name.to_ascii_lowercase();
    low.ends_with(".nca") && !low.ends_with(".cnmt.nca") && size > (NCZ_UNCOMPRESSED_PREFIX as u64 + 65536)
}

/// Converts an NSP/XCI container into NSZ/XCZ using native Rust Zstd + AES-CTR.
pub fn compress_container_to_nsz_or_xcz(
    input_path: &std::path::Path,
    output_path: &std::path::Path,
    keys: &SwitchKeySet,
    output_is_xcz: bool,
    level: i32,
    block_mode: bool,
    smart_size_guard: bool,
    on_progress: Option<&dyn Fn(u64, u64)>,
) -> Result<()> {
    compress_container_to_nsz_or_xcz_ext(
        input_path,
        output_path,
        keys,
        output_is_xcz,
        level,
        block_mode,
        1,
        0,
        smart_size_guard,
        on_progress,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn compress_container_to_nsz_or_xcz_ext(
    input_path: &std::path::Path,
    output_path: &std::path::Path,
    keys: &SwitchKeySet,
    output_is_xcz: bool,
    level: i32,
    block_mode: bool,
    block_size_mb: u32,
    threads: u32,
    smart_size_guard: bool,
    on_progress: Option<&dyn Fn(u64, u64)>,
) -> Result<()> {
    let st: Arc<dyn VirtualStorage> = Arc::new(crate::hac::storage::FileStorage::open(input_path)?);
    let in_ext = input_path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let entries: Vec<(String, Arc<dyn VirtualStorage>)> = if in_ext == "xci" || in_ext == "xcz" {
        let xci = OpenedXci::open(st)?;
        let sec = xci.secure_hfs0.as_ref().ok_or_else(|| anyhow!("XCI missing secure partition"))?;
        sec.entries
            .iter()
            .map(|e| (e.name.clone(), sec.open_entry(xci.storage.clone(), e)))
            .collect()
    } else {
        let pfs0 = Pfs0Header::parse(st.as_ref())?;
        pfs0.entries
            .iter()
            .map(|e| (e.name.clone(), pfs0.open_entry(st.clone(), e)))
            .collect()
    };
    let harvested_keys = crate::hac::ticket::harvest_tickets_into_keys(&entries, keys);
    let keys = &harvested_keys;

    let tmp_dir = std::env::temp_dir().join(format!("STORM_TMP_NCZ_{}", rand::random::<u32>()));
    std::fs::create_dir_all(&tmp_dir)?;
    let mut sources: Vec<Pfs0WriteSource> = Vec::with_capacity(entries.len());

    let res = (|| -> Result<()> {
        for (idx, (name, est)) in entries.iter().enumerate() {
            if let Some(cb) = on_progress {
                cb(idx as u64, entries.len() as u64);
            }
            if should_compress_entry(name, est.size()) {
                let ncz_name = format!("{}.ncz", &name[..name.len() - 4]);
                let tmp_ncz = tmp_dir.join(&ncz_name);
                let mut f = std::fs::File::create(&tmp_ncz)?;
                let ok = compress_nca_to_ncz_seekable(est.as_ref(), keys, &mut f, level, block_mode, block_size_mb, threads, smart_size_guard, None)?;
                drop(f);
                if ok {
                    sources.push(Pfs0WriteSource::from_file(ncz_name, &tmp_ncz)?);
                    continue;
                }
                let _ = std::fs::remove_file(&tmp_ncz);
            }
            sources.push(Pfs0WriteSource::Storage(name.clone(), est.clone()));
        }
        if let Some(p) = output_path.parent() {
            std::fs::create_dir_all(p)?;
        }
        let mut out_f = std::fs::File::create(output_path)?;
        if output_is_xcz {
            write_xci_to_writer(&mut out_f, &sources, None)?;
        } else {
            write_pfs0_to_writer(&mut out_f, &sources, None)?;
        }
        Ok(())
    })();

    let _ = std::fs::remove_dir_all(&tmp_dir);
    res
}

/// Decompresses an NSZ/XCZ container back into NSP/XCI.
pub fn decompress_nsz_or_xcz_to_container(
    input_path: &std::path::Path,
    output_path: &std::path::Path,
    output_is_xci: bool,
    on_progress: Option<&dyn Fn(u64, u64)>,
) -> Result<()> {
    let st: Arc<dyn VirtualStorage> = Arc::new(crate::hac::storage::FileStorage::open(input_path)?);
    let in_ext = input_path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let entries: Vec<(String, Arc<dyn VirtualStorage>)> = if in_ext == "xcz" || in_ext == "xci" {
        let xci = OpenedXci::open(st)?;
        let sec = xci.secure_hfs0.as_ref().ok_or_else(|| anyhow!("XCZ missing secure partition"))?;
        sec.entries
            .iter()
            .map(|e| (e.name.clone(), sec.open_entry(xci.storage.clone(), e)))
            .collect()
    } else {
        let pfs0 = Pfs0Header::parse(st.as_ref())?;
        pfs0.entries
            .iter()
            .map(|e| (e.name.clone(), pfs0.open_entry(st.clone(), e)))
            .collect()
    };

    let tmp_dir = std::env::temp_dir().join(format!("STORM_TMP_DEC_{}", rand::random::<u32>()));
    std::fs::create_dir_all(&tmp_dir)?;
    let mut sources: Vec<Pfs0WriteSource> = Vec::with_capacity(entries.len());

    let res = (|| -> Result<()> {
        for (idx, (name, est)) in entries.iter().enumerate() {
            if let Some(cb) = on_progress {
                cb(idx as u64, entries.len() as u64);
            }
            if name.to_ascii_lowercase().ends_with(".ncz") {
                let nca_name = format!("{}.nca", &name[..name.len() - 4]);
                let tmp_nca = tmp_dir.join(&nca_name);
                let mut f = std::fs::File::create(&tmp_nca)?;
                decompress_ncz_to_writer(est.as_ref(), &mut f, None)?;
                drop(f);
                sources.push(Pfs0WriteSource::from_file(nca_name, &tmp_nca)?);
            } else {
                sources.push(Pfs0WriteSource::Storage(name.clone(), est.clone()));
            }
        }
        if let Some(p) = output_path.parent() {
            std::fs::create_dir_all(p)?;
        }
        let mut out_f = std::fs::File::create(output_path)?;
        if output_is_xci {
            write_xci_to_writer(&mut out_f, &sources, None)?;
        } else {
            write_pfs0_to_writer(&mut out_f, &sources, None)?;
        }
        Ok(())
    })();

    let _ = std::fs::remove_dir_all(&tmp_dir);
    res
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hac::nca::{NcaContentType, NcaFsHeader, OpenedNca, NCA_HEADER_SIZE};
    use crate::hac::storage::MemoryStorage;

    #[test]
    fn ncz_block_and_solid_roundtrip() {
        let mut ks = SwitchKeySet::default();
        let hk = [0x12u8; 32];
        ks.header_key = Some(hk);
        ks.has_kaek_app[0] = true;
        ks.key_area_key_application[0] = [0x34u8; 16];

        let payload: Vec<u8> = (0..120_000).map(|i| (i % 17) as u8).collect();
        let mut fh = [0u8; 0x200];
        fh[0..5].copy_from_slice(&[2, 0, 1, 1, 1]); // plaintext
        let (hdr, raw_st) = OpenedNca::build_mock_decrypted(
            NcaContentType::Program,
            0x0100_0000_0000_1000,
            vec![(NcaFsHeader::parse(0, &fh), payload)],
        );
        let mut full = raw_st.read_vec(0, raw_st.size() as usize).unwrap();
        let enc_hdr = NcaHeader::encrypt_raw(&hdr.raw_decrypted, &hk).unwrap();
        full[..NCA_HEADER_SIZE].copy_from_slice(&enc_hdr);
        let nca_st = MemoryStorage::new(full.clone());

        for block_mode in [true, false] {
            let mut ncz_buf = Vec::new();
            let did = compress_nca_to_ncz_writer(&nca_st, &ks, &mut ncz_buf, 3, block_mode, true, None).unwrap();
            assert!(did, "block_mode={block_mode} should compress repetitive data");
            let mut restored = Vec::new();
            decompress_ncz_to_writer(&MemoryStorage::new(ncz_buf), &mut restored, None).unwrap();
            assert_eq!(restored, full, "block_mode={block_mode} roundtrip mismatch");
        }
    }

    #[test]
    fn build_ncz_sections_fails_closed_when_encrypted_key_missing() {
        let mut ks_full = SwitchKeySet::default();
        let hk = [0x12u8; 32];
        ks_full.header_key = Some(hk);
        ks_full.has_kaek_app[0] = true;
        ks_full.key_area_key_application[0] = [0x34u8; 16];

        let payload = vec![0x5Au8; 0x5000];
        let mut fh = [0u8; 0x200];
        fh[0..5].copy_from_slice(&[2, 0, 1, 1, 3]); // encryption_type = 3 (AesCtr)
        let (hdr, raw_st) = OpenedNca::build_mock_decrypted(
            NcaContentType::Program,
            0x0100_0000_0000_1000,
            vec![(NcaFsHeader::parse(0, &fh), payload)],
        );
        let mut full = raw_st.read_vec(0, raw_st.size() as usize).unwrap();
        let enc_hdr = NcaHeader::encrypt_raw(&hdr.raw_decrypted, &hk).unwrap();
        full[..NCA_HEADER_SIZE].copy_from_slice(&enc_hdr);
        let nca_st = MemoryStorage::new(full);

        // Header key present, but KAEK missing -> must return Err (fail-closed)
        let mut ks_missing_kaek = SwitchKeySet::default();
        ks_missing_kaek.header_key = Some(hk);
        assert!(build_ncz_sections_for_nca(&nca_st, &ks_missing_kaek).is_err());
        assert!(build_ncz_sections_for_nca(&nca_st, &ks_full).is_ok());
    }

    #[test]
    fn storage_reader_streams_chunked_and_clamps_end() {
        use std::io::Read;
        let data: Vec<u8> = (0..100u8).collect();
        let st = MemoryStorage::new(data.clone());
        let counter = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
        let mut reader = StorageReader {
            storage: &st,
            pos: 10,
            end: 35,
            progress: Some(counter.clone()),
        };
        let mut out = Vec::new();
        let mut buf = [0u8; 7];
        loop {
            let n = reader.read(&mut buf).unwrap();
            if n == 0 {
                break;
            }
            out.extend_from_slice(&buf[..n]);
        }
        assert_eq!(out, &data[10..35]);
        assert_eq!(counter.load(std::sync::atomic::Ordering::Relaxed), 25);
    }

    #[test]
    fn limited_writer_rejects_oversized_decompression_bomb() {
        let mut sink = Vec::new();
        {
            let mut lw = LimitedWriter::new(&mut sink, 16);
            assert!(lw.write_all(&[1u8; 12]).is_ok());
            let err = lw.write_all(&[2u8; 8]).unwrap_err();
            assert_eq!(err.kind(), std::io::ErrorKind::InvalidData);
        }
        assert_eq!(sink.len(), 12);
    }

    #[test]
    fn solid_ncz_params_clamp_level_threads_and_chunk_on_low_ram() {
        assert_eq!(effective_solid_ncz_params(22, 0, true), (9, 2, 1024 * 1024));
        assert_eq!(effective_solid_ncz_params(19, 8, true), (9, 2, 1024 * 1024));
        assert_eq!(effective_solid_ncz_params(5, 1, true), (5, 1, 1024 * 1024));
        assert_eq!(effective_solid_ncz_params(22, 8, false), (22, 8, 4 * 1024 * 1024));
    }

    #[test]
    fn nczblock_rejects_oversized_block_exponent_30() {
        let mut buf = Vec::new();
        buf.extend_from_slice(&[0u8; NCZ_UNCOMPRESSED_PREFIX]);
        buf.extend_from_slice(b"NCZSECTN");
        buf.extend_from_slice(&0u64.to_le_bytes()); // 0 sections
        buf.extend_from_slice(b"NCZBLOCK");
        buf.extend_from_slice(&[2, 1, 0, 30]); // block_exp = 30 (1 GiB -> rejected)
        buf.extend_from_slice(&1u32.to_le_bytes());
        buf.extend_from_slice(&64u64.to_le_bytes());
        buf.extend_from_slice(&16u32.to_le_bytes());
        let st = crate::hac::storage::MemoryStorage::new(buf);
        let mut out = Vec::new();
        assert!(decompress_ncz_to_writer(&st, &mut out, None).is_err());
    }
}
