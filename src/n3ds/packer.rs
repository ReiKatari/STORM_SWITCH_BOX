//! 100% Native Rust 3DS converter and streaming container builder (CCI/3DS <-> CIA, CXI -> CCI/CIA,
//! multi-partition NCSD/CIA, Z3DS v1, B3DS bundles) with zero external `.exe` dependencies.
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use anyhow::{anyhow, Result};
use sha2::{Digest, Sha256};

use crate::hac::{align_up, read_u16_le, read_u32_le, read_u64_le};
use crate::n3ds::bundle::is_3ds_bundle_extension;
use crate::n3ds::crypto::{decrypt_3ds_container, tmd_hdr_off_from_sig, ThreeDsKeySet};
use crate::n3ds::formats::trim_3ds_rom;
use crate::n3ds::z3ds::{compress_to_z3ds, decompress_z3ds, is_z3ds_extension};

const PACK_STREAM_BUF: usize = 1024 * 1024;

/// Streaming or in-memory source for an NCCH partition.
#[derive(Debug, Clone)]
pub enum NcchSource<'a> {
    Bytes(&'a [u8]),
    FileSlice {
        path: PathBuf,
        offset: u64,
        size: u64,
    },
}

impl<'a> NcchSource<'a> {
    pub fn size(&self) -> u64 {
        match self {
            NcchSource::Bytes(b) => b.len() as u64,
            NcchSource::FileSlice { size, .. } => *size,
        }
    }

    fn read_exact_at(&self, rel_off: u64, dst: &mut [u8]) -> Result<()> {
        if rel_off.saturating_add(dst.len() as u64) > self.size() {
            return Err(anyhow!("NCCH read out of bounds (off=0x{rel_off:X}, len={})", dst.len()));
        }
        match self {
            NcchSource::Bytes(b) => {
                let s = rel_off as usize;
                dst.copy_from_slice(&b[s..s + dst.len()]);
                Ok(())
            }
            NcchSource::FileSlice { path, offset, .. } => {
                let mut f = File::open(path)?;
                f.seek(SeekFrom::Start(offset + rel_off))?;
                f.read_exact(dst)?;
                Ok(())
            }
        }
    }

    fn sha256_streaming(&self, buf: &mut [u8]) -> Result<[u8; 32]> {
        match self {
            NcchSource::Bytes(b) => Ok(Sha256::digest(b).into()),
            NcchSource::FileSlice { path, offset, size } => {
                let mut f = File::open(path)?;
                f.seek(SeekFrom::Start(*offset))?;
                let mut hasher = Sha256::new();
                let mut left = *size;
                while left > 0 {
                    let want = buf.len().min(left as usize);
                    f.read_exact(&mut buf[..want])?;
                    hasher.update(&buf[..want]);
                    left -= want as u64;
                }
                Ok(hasher.finalize().into())
            }
        }
    }

    fn copy_to_writer(&self, w: &mut File, buf: &mut [u8]) -> Result<()> {
        match self {
            NcchSource::Bytes(b) => {
                w.write_all(b)?;
                Ok(())
            }
            NcchSource::FileSlice { path, offset, size } => {
                let mut f = File::open(path)?;
                f.seek(SeekFrom::Start(*offset))?;
                let mut left = *size;
                while left > 0 {
                    let want = buf.len().min(left as usize);
                    f.read_exact(&mut buf[..want])?;
                    w.write_all(&buf[..want])?;
                    left -= want as u64;
                }
                Ok(())
            }
        }
    }
}

/// Partition descriptor preserving NCSD slot / CIA content_index and content_id.
#[derive(Debug, Clone)]
pub struct NcchPartitionInput<'a> {
    pub slot_index: u16,
    pub content_id: u32,
    pub source: NcchSource<'a>,
}

/// Preserved CIA/TMD/ExHeader metadata propagated across container conversions.
#[derive(Debug, Clone, Default)]
pub struct CiaMetadata {
    pub title_id: Option<u64>,
    pub title_version: u16,
    pub save_data_size: u32,
}

fn extract_smdh_from_ncch_source(src: &NcchSource<'_>, ncch_hdr: &[u8; 0x200]) -> Option<[u8; 0x36C0]> {
    if &ncch_hdr[0x100..0x104] != b"NCCH" || (ncch_hdr[0x18F] & 0x04) == 0 {
        return None;
    }
    let exefs_off = (read_u32_le(ncch_hdr, 0x1A0) as u64).checked_mul(0x200)?;
    let exefs_sz = (read_u32_le(ncch_hdr, 0x1A4) as u64).checked_mul(0x200)?;
    if exefs_off == 0 || exefs_sz < 0x200 || exefs_off.checked_add(exefs_sz)? > src.size() {
        return None;
    }
    let mut exefs_hdr = [0u8; 0x200];
    src.read_exact_at(exefs_off, &mut exefs_hdr).ok()?;
    for i in 0..10 {
        let eo = i * 16;
        let name = std::str::from_utf8(&exefs_hdr[eo..eo + 8]).unwrap_or("").trim_end_matches('\0');
        let off = read_u32_le(&exefs_hdr, eo + 8) as u64;
        let sz = read_u32_le(&exefs_hdr, eo + 12) as u64;
        if name == "icon" && sz >= 0x36C0 {
            let abs = exefs_off.checked_add(0x200)?.checked_add(off)?;
            let mut smdh = [0u8; 0x36C0];
            if src.read_exact_at(abs, &mut smdh).is_ok() && &smdh[0..4] == b"SMDH" {
                return Some(smdh);
            }
        }
    }
    None
}

fn extract_exheader_save_and_deps(src: &NcchSource<'_>, ncch_hdr: &[u8; 0x200]) -> (u32, Option<[u8; 0x180]>) {
    let exhdr_sz = read_u32_le(ncch_hdr, 0x180) as u64;
    if exhdr_sz < 0x200 || (ncch_hdr[0x18F] & 0x04) == 0 || 0x200 + 0x200 > src.size() {
        return (0, None);
    }
    let mut sci = [0u8; 0x200];
    if src.read_exact_at(0x200, &mut sci).is_err() {
        return (0, None);
    }
    let save_sz = (read_u64_le(&sci, 0x1C0) & 0xFFFF_FFFF) as u32;
    let mut deps = [0u8; 0x180];
    deps.copy_from_slice(&sci[0x40..0x1C0]);
    (save_sz, Some(deps))
}

/// Probes a 3DS container file (`.cxi`/`.ncch`, `.3ds`/`.cci`, `.cia`) using header-only I/O,
/// returning `(vec![(slot_or_content_index, content_id, abs_offset, byte_len)], CiaMetadata)`.
pub fn probe_container_partitions(path: &Path) -> Result<(Vec<(u16, u32, u64, u64)>, CiaMetadata)> {
    let mut f = File::open(path)?;
    let file_len = f.metadata()?.len();
    let mut head = vec![0u8; file_len.min(0x4000) as usize];
    f.read_exact(&mut head)?;

    if head.len() >= 0x200 && &head[0x100..0x104] == b"NCCH" {
        let mut hdr = [0u8; 0x200];
        hdr.copy_from_slice(&head[..0x200]);
        let src = NcchSource::FileSlice {
            path: path.to_path_buf(),
            offset: 0,
            size: file_len,
        };
        let (save_sz, _) = extract_exheader_save_and_deps(&src, &hdr);
        let meta = CiaMetadata {
            title_id: Some(read_u64_le(&hdr, 0x118)),
            title_version: read_u16_le(&hdr, 0x112),
            save_data_size: save_sz,
        };
        return Ok((vec![(0, 0, 0, file_len)], meta));
    }

    if head.len() >= 0x200 && &head[0x100..0x104] == b"NCSD" {
        let mut parts = Vec::new();
        let mut meta = CiaMetadata::default();
        for slot in 0..8usize {
            let entry_off = 0x120 + slot * 8;
            let off = (read_u32_le(&head, entry_off) as u64).saturating_mul(0x200);
            let sz = (read_u32_le(&head, entry_off + 4) as u64).saturating_mul(0x200);
            if sz < 0x200 || off.saturating_add(sz) > file_len {
                continue;
            }
            let mut nh = [0u8; 0x200];
            f.seek(SeekFrom::Start(off))?;
            if f.read_exact(&mut nh).is_ok() && &nh[0x100..0x104] == b"NCCH" {
                if parts.is_empty() {
                    let src = NcchSource::FileSlice {
                        path: path.to_path_buf(),
                        offset: off,
                        size: sz,
                    };
                    let (save_sz, _) = extract_exheader_save_and_deps(&src, &nh);
                    meta.title_id = Some(read_u64_le(&nh, 0x118));
                    meta.title_version = read_u16_le(&nh, 0x112);
                    if meta.title_version == 0 && head.len() >= 0x312 {
                        meta.title_version = read_u16_le(&head, 0x310);
                    }
                    meta.save_data_size = save_sz;
                }
                parts.push((slot as u16, slot as u32, off, sz));
            }
        }
        if !parts.is_empty() {
            return Ok((parts, meta));
        }
        return Err(anyhow!("No valid NCCH partitions found in NCSD"));
    }

    if head.len() >= 0x2020 && read_u32_le(&head, 0x00) == 0x2020 {
        let hdr_sz = read_u32_le(&head, 0x00) as u64;
        let cert_sz = read_u32_le(&head, 0x08) as u64;
        let tik_sz = read_u32_le(&head, 0x0C) as u64;
        let tmd_sz = read_u32_le(&head, 0x10) as u64;
        let mut off = align_up(hdr_sz, 64);
        off = align_up(off + cert_sz, 64);
        off = align_up(off + tik_sz, 64);
        let tmd_off = off;
        let content_off = align_up(tmd_off + tmd_sz, 64);
        if tmd_sz >= 0x140 && tmd_sz <= 16 * 1024 * 1024 && tmd_off.saturating_add(tmd_sz) <= file_len {
            let mut tmd = vec![0u8; tmd_sz as usize];
            f.seek(SeekFrom::Start(tmd_off))?;
            f.read_exact(&mut tmd)?;
            let sig = u32::from_be_bytes([tmd[0], tmd[1], tmd[2], tmd[3]]);
            let tmd_hdr = tmd_hdr_off_from_sig(sig);
            let chunks_start = tmd_hdr + 0xC4 + 0x900;
            let mut meta = CiaMetadata::default();
            if tmd_hdr + 0xA0 <= tmd.len() {
                let tid = u64::from_be_bytes(tmd[tmd_hdr + 0x4C..tmd_hdr + 0x54].try_into().unwrap_or([0; 8]));
                if tid != 0 {
                    meta.title_id = Some(tid);
                }
                meta.save_data_size = read_u32_le(&tmd, tmd_hdr + 0x5A);
                meta.title_version = u16::from_be_bytes([tmd[tmd_hdr + 0x9C], tmd[tmd_hdr + 0x9D]]);
                let count = u16::from_be_bytes([tmd[tmd_hdr + 0x9E], tmd[tmd_hdr + 0x9F]]) as usize;
                let mut cursor = content_off;
                let mut parts = Vec::new();
                for i in 0..count {
                    let co = chunks_start + i * 0x30;
                    if co + 0x30 > tmd.len() {
                        break;
                    }
                    let cid = u32::from_be_bytes(tmd[co..co + 4].try_into().unwrap_or([0; 4]));
                    let cidx = u16::from_be_bytes([tmd[co + 4], tmd[co + 5]]);
                    let csz = u64::from_be_bytes(tmd[co + 8..co + 16].try_into().unwrap_or([0; 8]));
                    if csz >= 0x200 && cursor.saturating_add(csz) <= file_len {
                        let mut nh = [0u8; 0x200];
                        f.seek(SeekFrom::Start(cursor))?;
                        if f.read_exact(&mut nh).is_ok() && &nh[0x100..0x104] == b"NCCH" {
                            if parts.is_empty() && meta.save_data_size == 0 {
                                let src = NcchSource::FileSlice {
                                    path: path.to_path_buf(),
                                    offset: cursor,
                                    size: csz,
                                };
                                let (save_sz, _) = extract_exheader_save_and_deps(&src, &nh);
                                meta.save_data_size = save_sz;
                            }
                            parts.push((cidx, cid, cursor, csz));
                        }
                    }
                    cursor = cursor.saturating_add(align_up(csz, 64));
                }
                if !parts.is_empty() {
                    return Ok((parts, meta));
                }
            }
        }
    }

    Err(anyhow!("Unrecognized 3DS container or encrypted CIA (decrypt first)"))
}

fn container_has_encrypted_partition(path: &Path) -> bool {
    let Ok((parts, _)) = probe_container_partitions(path) else {
        return true;
    };
    let Ok(mut f) = File::open(path) else {
        return false;
    };
    for (_, _, off, _) in parts {
        let mut nh = [0u8; 0x200];
        if f.seek(SeekFrom::Start(off)).is_ok()
            && f.read_exact(&mut nh).is_ok()
            && &nh[0x100..0x104] == b"NCCH"
            && (nh[0x18F] & 0x04) == 0
        {
            return true;
        }
    }
    false
}

/// Builds a standard unsigned CIA container streaming directly from one or more NCCH sources,
/// preserving `title_id`, `title_version`, `save_data_size`, `content_id`, and `content_index`.
pub fn build_cia_streaming(
    partitions: &[NcchPartitionInput<'_>],
    meta_in: &CiaMetadata,
    out_path: &Path,
) -> Result<()> {
    if partitions.is_empty() {
        return Err(anyhow!("At least one NCCH partition is required to build a CIA"));
    }

    let mut p0_hdr = [0u8; 0x200];
    let mut chunks: Vec<(u32, u16, u64, [u8; 32])> = Vec::with_capacity(partitions.len());
    let mut content_size = 0u64;
    let mut buf = vec![0u8; PACK_STREAM_BUF];

    for (idx, part) in partitions.iter().enumerate() {
        let sz = part.source.size();
        if sz < 0x200 {
            return Err(anyhow!("Partition {idx} is too small to be a valid NCCH/CXI"));
        }
        let mut nh = [0u8; 0x200];
        part.source.read_exact_at(0, &mut nh)?;
        if &nh[0x100..0x104] != b"NCCH" {
            return Err(anyhow!("Partition {idx} is not a valid NCCH/CXI"));
        }
        if idx == 0 {
            p0_hdr = nh;
        }
        if (part.slot_index as usize) >= 0x2000 * 8 {
            return Err(anyhow!("CIA content_index out of range: {}", part.slot_index));
        }
        let sha = part.source.sha256_streaming(&mut buf)?;
        chunks.push((part.content_id, part.slot_index, sz, sha));
        content_size = content_size
            .checked_add(align_up(sz, 64))
            .ok_or_else(|| anyhow!("CIA content size overflow"))?;
    }

    let tid = meta_in
        .title_id
        .filter(|&t| t != 0)
        .unwrap_or_else(|| read_u64_le(&p0_hdr, 0x118));
    let (exh_save_sz, exh_deps) = extract_exheader_save_and_deps(&partitions[0].source, &p0_hdr);
    let title_version = if meta_in.title_version != 0 {
        meta_in.title_version
    } else {
        read_u16_le(&p0_hdr, 0x112)
    };
    let save_data_size = if meta_in.save_data_size != 0 {
        meta_in.save_data_size
    } else {
        exh_save_sz
    };

    let meta_bytes = extract_smdh_from_ncch_source(&partitions[0].source, &p0_hdr).map(|smdh| {
        let mut meta = vec![0u8; 0x3AC0];
        if let Some(deps) = exh_deps {
            meta[0x00..0x180].copy_from_slice(&deps);
        }
        meta[0x400..0x3AC0].copy_from_slice(&smdh);
        meta
    });
    let meta_size = meta_bytes.as_ref().map(|m| m.len() as u32).unwrap_or(0);

    // Standard CIA Header (0x2020 bytes)
    let cert_bytes = vec![0u8; 0xA00];
    let tik_bytes = build_minimal_3ds_ticket(tid);
    let tmd_bytes = build_minimal_3ds_tmd(tid, title_version, save_data_size, &chunks);

    let mut hdr = vec![0u8; 0x2020];
    hdr[0x00..0x04].copy_from_slice(&0x2020u32.to_le_bytes()); // header size
    hdr[0x04..0x06].copy_from_slice(&0u16.to_le_bytes()); // type
    hdr[0x06..0x08].copy_from_slice(&0u16.to_le_bytes()); // version
    hdr[0x08..0x0C].copy_from_slice(&(cert_bytes.len() as u32).to_le_bytes());
    hdr[0x0C..0x10].copy_from_slice(&(tik_bytes.len() as u32).to_le_bytes());
    hdr[0x10..0x14].copy_from_slice(&(tmd_bytes.len() as u32).to_le_bytes());
    hdr[0x14..0x18].copy_from_slice(&meta_size.to_le_bytes());
    hdr[0x18..0x20].copy_from_slice(&content_size.to_le_bytes());
    for &(_, content_index, _, _) in &chunks {
        let ci = content_index as usize;
        hdr[0x20 + (ci / 8)] |= 0x80 >> (ci % 8);
    }

    if let Some(p) = out_path.parent() {
        if !p.as_os_str().is_empty() {
            fs::create_dir_all(p)?;
        }
    }
    let mut f = File::create(out_path)?;
    let write_aligned = |w: &mut File, data: &[u8]| -> Result<()> {
        w.write_all(data)?;
        let pad = align_up(data.len() as u64, 64) as usize - data.len();
        if pad > 0 {
            w.write_all(&vec![0u8; pad])?;
        }
        Ok(())
    };
    write_aligned(&mut f, &hdr)?;
    write_aligned(&mut f, &cert_bytes)?;
    write_aligned(&mut f, &tik_bytes)?;
    write_aligned(&mut f, &tmd_bytes)?;
    for part in partitions {
        part.source.copy_to_writer(&mut f, &mut buf)?;
        let part_sz = part.source.size();
        let part_pad = (align_up(part_sz, 64) - part_sz) as usize;
        if part_pad > 0 {
            f.write_all(&vec![0u8; part_pad])?;
        }
    }
    if let Some(ref meta) = meta_bytes {
        write_aligned(&mut f, meta)?;
    }
    f.flush()?;
    Ok(())
}

/// Builds a standard unsigned CIA container wrapping one or more raw NCCH/CXI slices (pure Rust).
pub fn build_cia_from_ncchs(partitions: &[&[u8]], out_path: &Path) -> Result<()> {
    let inputs: Vec<NcchPartitionInput<'_>> = partitions
        .iter()
        .enumerate()
        .map(|(idx, &ncch)| NcchPartitionInput {
            slot_index: idx as u16,
            content_id: idx as u32,
            source: NcchSource::Bytes(ncch),
        })
        .collect();
    build_cia_streaming(&inputs, &CiaMetadata::default(), out_path)
}

/// Builds a standard unsigned CIA container wrapping a single raw NCCH/CXI partition (pure Rust).
pub fn build_cia_from_ncch(ncch: &[u8], out_path: &Path) -> Result<()> {
    build_cia_from_ncchs(&[ncch], out_path)
}

/// Builds a multi-partition NCSD/CCI (`.3ds`/`.cci`) streaming directly from NCCH sources,
/// supporting slots `0..8` (0=Game, 1=Manual, 2=DLP, 6=N3DS Update, 7=Update) and writing the
/// full `0x4000`-byte NCSD header + Card Info Header (`0x200..0x4000`).
pub fn build_cci_streaming(partitions: &[NcchPartitionInput<'_>], out_path: &Path) -> Result<()> {
    if partitions.is_empty() {
        return Err(anyhow!("At least one NCCH partition is required to build a CCI/3DS"));
    }

    // Assign partitions to NCSD slots 0..8
    let mut slot_map: [Option<(usize, [u8; 0x200], u64)>; 8] = [None, None, None, None, None, None, None, None];
    for (idx, part) in partitions.iter().enumerate() {
        let sz = part.source.size();
        if sz < 0x200 {
            return Err(anyhow!("Partition {idx} is too small to be a valid NCCH/CXI"));
        }
        let mut nh = [0u8; 0x200];
        part.source.read_exact_at(0, &mut nh)?;
        if &nh[0x100..0x104] != b"NCCH" {
            return Err(anyhow!("Partition {idx} is not a valid NCCH/CXI"));
        }
        let preferred = part.slot_index as usize;
        let chosen_slot = if preferred < 8 && slot_map[preferred].is_none() {
            preferred
        } else if let Some(free) = slot_map.iter().position(|s| s.is_none()) {
            free
        } else {
            return Err(anyhow!("Too many NCCH partitions for 8-slot NCSD/CCI container"));
        };
        slot_map[chosen_slot] = Some((idx, nh, sz));
    }

    let primary_slot = if slot_map[0].is_some() {
        0usize
    } else {
        slot_map
            .iter()
            .position(|s| s.is_some())
            .ok_or_else(|| anyhow!("No valid partitions to pack into NCSD"))?
    };
    let (_, p0_hdr, _) = slot_map[primary_slot]
        .ok_or_else(|| anyhow!("Missing primary NCCH partition slot"))?;
    let media_id = read_u64_le(&p0_hdr, 0x118);
    let title_ver = read_u16_le(&p0_hdr, 0x112);

    let mut hdr = vec![0u8; 0x4000];
    hdr[0x100..0x104].copy_from_slice(b"NCSD");
    hdr[0x108..0x110].copy_from_slice(&media_id.to_le_bytes());
    hdr[0x188 + 3] = 0x01; // MediaTypeIndex = Cart, MediaUnitSize = 0 (512B)

    // Populate NCSD partition table (0x120..0x160) and partition ID table (0x190..0x1D0)
    let mut cur_units = 0x4000u32 / 0x200; // 0x20 media units
    let mut ordered_slots: Vec<(usize, u64)> = Vec::new();
    for slot in 0..8usize {
        if let Some((part_idx, nh, sz)) = slot_map[slot] {
            let aligned_sz = align_up(sz, 0x200);
            let len_units = (aligned_sz / 0x200) as u32;
            let entry_off = 0x120 + slot * 8;
            hdr[entry_off..entry_off + 4].copy_from_slice(&cur_units.to_le_bytes());
            hdr[entry_off + 4..entry_off + 8].copy_from_slice(&len_units.to_le_bytes());

            let part_id = read_u64_le(&nh, 0x108);
            let pid_off = 0x190 + slot * 8;
            hdr[pid_off..pid_off + 8].copy_from_slice(&part_id.to_le_bytes());

            cur_units = cur_units
                .checked_add(len_units)
                .ok_or_else(|| anyhow!("NCSD media unit size overflow"))?;
            ordered_slots.push((part_idx, aligned_sz));
        }
    }
    hdr[0x104..0x108].copy_from_slice(&cur_units.to_le_bytes());

    // Populate NCSD Card Info Header (0x200..0x4000)
    hdr[0x200..0x204].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes()); // Card1 writable address (none)
    hdr[0x310..0x312].copy_from_slice(&title_ver.to_le_bytes());
    // Copy partition 0 NCCH header into Card Info Header at 0x1000..0x1200 (per 3dbrew NCSD spec)
    hdr[0x1000..0x1200].copy_from_slice(&p0_hdr);

    if let Some(p) = out_path.parent() {
        if !p.as_os_str().is_empty() {
            fs::create_dir_all(p)?;
        }
    }
    let mut f = File::create(out_path)?;
    f.write_all(&hdr)?;
    let mut buf = vec![0u8; PACK_STREAM_BUF];
    for (part_idx, aligned_sz) in ordered_slots {
        let src = &partitions[part_idx].source;
        src.copy_to_writer(&mut f, &mut buf)?;
        let pad = (aligned_sz - src.size()) as usize;
        if pad > 0 {
            f.write_all(&vec![0u8; pad])?;
        }
    }
    f.flush()?;
    Ok(())
}

/// Builds a multi-partition NCSD/CCI (`.3ds`/`.cci`) from raw NCCH slices assigned to slots `0..N`.
pub fn build_cci_from_ncchs(partitions: &[&[u8]], out_path: &Path) -> Result<()> {
    let inputs: Vec<NcchPartitionInput<'_>> = partitions
        .iter()
        .enumerate()
        .map(|(idx, &ncch)| NcchPartitionInput {
            slot_index: idx as u16,
            content_id: idx as u32,
            source: NcchSource::Bytes(ncch),
        })
        .collect();
    build_cci_streaming(&inputs, out_path)
}

/// Builds a multi-partition NCSD/CCI (`.3ds`/`.cci`) from explicit `(slot_index, ncch_bytes)` pairs
/// (e.g., 0=Game, 1=Manual, 2=DLP, 7=Update).
pub fn build_cci_from_slots(partitions: &[(u16, &[u8])], out_path: &Path) -> Result<()> {
    let inputs: Vec<NcchPartitionInput<'_>> = partitions
        .iter()
        .map(|&(slot, ncch)| NcchPartitionInput {
            slot_index: slot,
            content_id: slot as u32,
            source: NcchSource::Bytes(ncch),
        })
        .collect();
    build_cci_streaming(&inputs, out_path)
}

/// Builds a standard NCSD/CCI (`.3ds`/`.cci`) wrapping a single raw NCCH/CXI partition (pure Rust).
pub fn build_cci_from_ncch(ncch: &[u8], out_path: &Path) -> Result<()> {
    build_cci_from_ncchs(&[ncch], out_path)
}

fn build_minimal_3ds_ticket(tid: u64) -> Vec<u8> {
    let mut tik = vec![0u8; 0x350];
    tik[0..4].copy_from_slice(&0x0001_0004u32.to_be_bytes());
    let body = 0x140;
    let issuer = b"Root-CA00000003-XS0000000c";
    tik[body..body + issuer.len()].copy_from_slice(issuer);
    tik[body + 0x9C..body + 0xA4].copy_from_slice(&tid.to_be_bytes());
    tik
}

fn build_minimal_3ds_tmd(
    tid: u64,
    title_version: u16,
    save_data_size: u32,
    chunks: &[(u32, u16, u64, [u8; 32])],
) -> Vec<u8> {
    // 0x140 sig + 0xC4 header + 0x900 info records + 0x30 * N chunk records
    let count = chunks.len();
    let chunks_start = 0x140 + 0xC4 + 0x900;
    let mut tmd = vec![0u8; chunks_start + 0x30 * count];
    tmd[0..4].copy_from_slice(&0x0001_0004u32.to_be_bytes());
    let hdr = 0x140;
    let issuer = b"Root-CA00000003-CP0000000b";
    tmd[hdr..hdr + issuer.len()].copy_from_slice(issuer);
    tmd[hdr + 0x4C..hdr + 0x54].copy_from_slice(&tid.to_be_bytes());
    tmd[hdr + 0x5A..hdr + 0x5E].copy_from_slice(&save_data_size.to_le_bytes());
    tmd[hdr + 0x9C..hdr + 0x9E].copy_from_slice(&title_version.to_be_bytes());
    tmd[hdr + 0x9E..hdr + 0xA0].copy_from_slice(&(count as u16).to_be_bytes());
    for (i, &(content_id, content_index, content_size, ref content_sha256)) in chunks.iter().enumerate() {
        let co = chunks_start + i * 0x30;
        tmd[co + 0x00..co + 0x04].copy_from_slice(&content_id.to_be_bytes());
        tmd[co + 0x04..co + 0x06].copy_from_slice(&content_index.to_be_bytes());
        tmd[co + 0x06..co + 0x08].copy_from_slice(&0u16.to_be_bytes()); // type = unencrypted
        tmd[co + 0x08..co + 0x10].copy_from_slice(&content_size.to_be_bytes());
        tmd[co + 0x10..co + 0x30].copy_from_slice(content_sha256);
    }
    let chunk_hash: [u8; 32] = Sha256::digest(&tmd[chunks_start..chunks_start + 0x30 * count]).into();
    let info_off = hdr + 0xC4;
    tmd[info_off + 0x00..info_off + 0x02].copy_from_slice(&0u16.to_be_bytes());
    tmd[info_off + 0x02..info_off + 0x04].copy_from_slice(&(count as u16).to_be_bytes());
    tmd[info_off + 0x04..info_off + 0x24].copy_from_slice(&chunk_hash);
    let info_hash: [u8; 32] = Sha256::digest(&tmd[info_off..info_off + 0x900]).into();
    tmd[hdr + 0xA4..hdr + 0xC4].copy_from_slice(&info_hash);
    tmd
}

/// Extracts all non-empty NCCH partitions from NCSD/CCI (up to 8 entries in `0x120..0x160`),
/// falling back to single/multi content extraction for `.cxi`/`.cia`.
pub fn extract_all_ncch_partitions(raw: &[u8]) -> Result<Vec<Vec<u8>>> {
    if raw.len() >= 0x200 && &raw[0x100..0x104] == b"NCCH" {
        return Ok(vec![raw.to_vec()]);
    }
    if raw.len() >= 0x200 && &raw[0x100..0x104] == b"NCSD" {
        let mut parts = Vec::new();
        for i in 0..8 {
            let entry_off = 0x120 + i * 8;
            let off = (read_u32_le(raw, entry_off) as usize).saturating_mul(0x200);
            let sz = (read_u32_le(raw, entry_off + 4) as usize).saturating_mul(0x200);
            if sz == 0 {
                continue;
            }
            if sz >= 0x200 && off.saturating_add(sz) <= raw.len() && &raw[off + 0x100..off + 0x104] == b"NCCH" {
                parts.push(raw[off..off + sz].to_vec());
            }
        }
        if !parts.is_empty() {
            return Ok(parts);
        }
        return Err(anyhow!("No valid NCCH partitions found in NCSD"));
    }
    if raw.len() >= 0x2020 && read_u32_le(raw, 0x00) == 0x2020 {
        let hdr_sz = read_u32_le(raw, 0x00) as usize;
        let cert_sz = read_u32_le(raw, 0x08) as usize;
        let tik_sz = read_u32_le(raw, 0x0C) as usize;
        let tmd_sz = read_u32_le(raw, 0x10) as usize;
        let mut off = align_up(hdr_sz as u64, 64) as usize;
        off = align_up((off + cert_sz) as u64, 64) as usize;
        off = align_up((off + tik_sz) as u64, 64) as usize;
        let tmd_off = off;
        off = align_up((off + tmd_sz) as u64, 64) as usize;
        if tmd_off + 4 <= raw.len() && tmd_off + tmd_sz <= raw.len() {
            let sig = u32::from_be_bytes([raw[tmd_off], raw[tmd_off + 1], raw[tmd_off + 2], raw[tmd_off + 3]]);
            let tmd_hdr = tmd_off + tmd_hdr_off_from_sig(sig);
            let chunks_start = tmd_hdr + 0xC4 + 0x900;
            if tmd_hdr + 0xA0 <= raw.len() {
                let count = u16::from_be_bytes([raw[tmd_hdr + 0x9E], raw[tmd_hdr + 0x9F]]) as usize;
                let mut cursor = off;
                let mut parts = Vec::new();
                for i in 0..count {
                    let co = chunks_start + i * 0x30;
                    if co + 0x30 > tmd_off + tmd_sz || co + 0x30 > raw.len() {
                        break;
                    }
                    let mut b = [0u8; 8];
                    b.copy_from_slice(&raw[co + 0x08..co + 0x10]);
                    let csz = u64::from_be_bytes(b) as usize;
                    if csz >= 0x200
                        && cursor.saturating_add(csz) <= raw.len()
                        && &raw[cursor + 0x100..cursor + 0x104] == b"NCCH"
                    {
                        parts.push(raw[cursor..cursor + csz].to_vec());
                    }
                    cursor = cursor.saturating_add(align_up(csz as u64, 64) as usize);
                }
                if !parts.is_empty() {
                    return Ok(parts);
                }
            }
        }
    }
    Ok(vec![extract_primary_ncch_bytes(raw)?])
}

/// Extracts partition 0 NCCH bytes from `.3ds`/`.cci`, `.cia`, or `.cxi`/`.ncch`.
pub fn extract_primary_ncch_bytes(raw: &[u8]) -> Result<Vec<u8>> {
    if raw.len() >= 0x200 && &raw[0x100..0x104] == b"NCCH" {
        return Ok(raw.to_vec());
    }
    if raw.len() >= 0x200 && &raw[0x100..0x104] == b"NCSD" {
        let off = (read_u32_le(raw, 0x120) as usize) * 0x200;
        let sz = (read_u32_le(raw, 0x124) as usize) * 0x200;
        if sz == 0 || off + sz > raw.len() {
            return Err(anyhow!("Invalid NCSD partition 0 bounds"));
        }
        return Ok(raw[off..off + sz].to_vec());
    }
    if raw.len() >= 0x2020 {
        let hdr_sz = read_u32_le(raw, 0x00) as usize;
        if hdr_sz == 0x2020 {
            let cert_sz = read_u32_le(raw, 0x08) as usize;
            let tik_sz = read_u32_le(raw, 0x0C) as usize;
            let tmd_sz = read_u32_le(raw, 0x10) as usize;
            let mut off = align_up(hdr_sz as u64, 64) as usize;
            off = align_up((off + cert_sz) as u64, 64) as usize;
            off = align_up((off + tik_sz) as u64, 64) as usize;
            let tmd_off = off;
            off = align_up((off + tmd_sz) as u64, 64) as usize;
            let tmd_hdr_off = if tmd_off + 4 <= raw.len() {
                let sig = u32::from_be_bytes([raw[tmd_off], raw[tmd_off + 1], raw[tmd_off + 2], raw[tmd_off + 3]]);
                tmd_hdr_off_from_sig(sig)
            } else {
                0x140
            };
            let content_sz = if tmd_sz >= tmd_hdr_off + 0xC4 + 0x900 + 0x30 {
                let c_off = tmd_off + tmd_hdr_off + 0xC4 + 0x900;
                let mut b = [0u8; 8];
                b.copy_from_slice(&raw[c_off + 0x08..c_off + 0x10]);
                u64::from_be_bytes(b) as usize
            } else {
                raw.len().saturating_sub(off)
            };
            if off + content_sz <= raw.len() && content_sz >= 0x200 && &raw[off + 0x100..off + 0x104] == b"NCCH" {
                return Ok(raw[off..off + content_sz].to_vec());
            }
        }
    }
    Err(anyhow!("Unrecognized 3DS container or encrypted CIA (decrypt first)"))
}

/// Converts a single 3DS file across `.3ds`, `.cci`, `.cxi`, `.cia`, `.zcci`, `.zcxi`, `.zcia`,
/// `.3dsx`, `.z3dsx`, and `.bcci`/`.bcxi`/`.bcia` 100% natively in Rust (streaming I/O, zero `.exe`).
pub fn convert_3ds_format(
    in_path: &Path,
    out_path: &Path,
    target_fmt: &str,
    compression_level: i32,
    keys: &ThreeDsKeySet,
) -> Result<String> {
    let in_ext = in_path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let tgt = target_fmt.trim().trim_start_matches('.').to_ascii_lowercase();

    // B3DS bundle targets: embed valid matching Z3DS/Z3DSX inputs directly without decompress+recompress roundtrip
    if is_3ds_bundle_extension(&tgt) {
        let cnt = crate::n3ds::bundle::create_3ds_bundle_smart(
            out_path,
            in_path,
            &[],
            &tgt,
            compression_level,
            keys,
        )?;
        return Ok(format!("Packed smart 3DS bundle {tgt} ({cnt} Z3DS entry)."));
    }

    // Unwrap Z3DS source transparently if needed
    let tmp_dir = std::env::temp_dir().join(format!("STORM_3DS_CONV_{}", rand::random::<u32>()));
    fs::create_dir_all(&tmp_dir)?;
    let res = (|| -> Result<String> {
        let base_in = if is_z3ds_extension(&in_ext) {
            let dec_ext = match in_ext.as_str() {
                "zcci" | "z3ds" => "cci",
                "zcxi" => "cxi",
                "zcia" => "cia",
                "z3dsx" => "3dsx",
                _ => "cci",
            };
            let p = tmp_dir.join(format!("unwrapped.{dec_ext}"));
            decompress_z3ds(in_path, &p)?;
            p
        } else {
            in_path.to_path_buf()
        };
        let b_ext = base_in.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();

        // Direct Z3DS targets
        if is_z3ds_extension(&tgt) {
            let raw_tgt = match tgt.as_str() {
                "zcci" | "z3ds" => "cci",
                "zcxi" => "cxi",
                "zcia" => "cia",
                "z3dsx" => "3dsx",
                _ => "cci",
            };
            let stage = if b_ext == raw_tgt || (b_ext == "3ds" && raw_tgt == "cci") {
                base_in.clone()
            } else {
                let s = tmp_dir.join(format!("stage.{raw_tgt}"));
                let _ = convert_3ds_format(&base_in, &s, raw_tgt, compression_level, keys)?;
                s
            };
            compress_to_z3ds(&stage, out_path, compression_level.clamp(1, 22), None)?;
            return Ok(format!("Converted {in_ext} -> {tgt} (Z3DS v1)."));
        }

        // 3DSX guard: only real 3DSX can convert to 3DSX
        if tgt == "3dsx" {
            if b_ext == "3dsx" {
                fs::copy(&base_in, out_path)?;
                return Ok("Converted 3DSX.".into());
            }
            return Err(anyhow!("Cannot convert commercial {b_ext} directly into homebrew 3DSX executable."));
        }

        // Same format trim/copy (safe when input == output)
        if (b_ext == "3ds" || b_ext == "cci") && (tgt == "3ds" || tgt == "cci") {
            let saved = trim_3ds_rom(&base_in, out_path).unwrap_or(0);
            if saved == 0 && !crate::storage::same_disk_path(&base_in, out_path) {
                fs::copy(&base_in, out_path)?;
            }
            return Ok(format!("Trimmed {tgt} (saved {saved} bytes)."));
        }
        if b_ext == tgt {
            if !crate::storage::same_disk_path(&base_in, out_path) {
                fs::copy(&base_in, out_path)?;
            }
            return Ok(format!("Copied {tgt}."));
        }

        // 100% Native streaming CIA / CCI / 3DS builder (zero makerom.exe)
        if matches!(tgt.as_str(), "cia" | "3ds" | "cci") {
            let dec_tmp = tmp_dir.join("dec.bin");
            let dec_src: &Path = if container_has_encrypted_partition(&base_in) {
                if !keys.is_valid() {
                    return Err(anyhow!("3DS container is encrypted; provide valid aes_keys.txt/boot9.bin before converting to {tgt}"));
                }
                let stats = decrypt_3ds_container(&base_in, &dec_tmp, keys)
                    .map_err(|e| anyhow!("Failed to decrypt 3DS container before {tgt} conversion: {e}"))?;
                if stats.decrypted_sections == 0 {
                    return Err(anyhow!("3DS decryption produced 0 decrypted sections; refusing to pack encrypted payload as unencrypted {tgt}"));
                }
                &dec_tmp
            } else {
                &base_in
            };
            let (probed, meta) = probe_container_partitions(dec_src)?;
            let part_inputs: Vec<NcchPartitionInput<'_>> = probed
                .into_iter()
                .map(|(slot_index, content_id, offset, size)| NcchPartitionInput {
                    slot_index,
                    content_id,
                    source: NcchSource::FileSlice {
                        path: dec_src.to_path_buf(),
                        offset,
                        size,
                    },
                })
                .collect();
            match tgt.as_str() {
                "cia" => build_cia_streaming(&part_inputs, &meta, out_path)?,
                "3ds" | "cci" => build_cci_streaming(&part_inputs, out_path)?,
                _ => unreachable!(),
            }
            return Ok(format!(
                "Converted {b_ext} -> {tgt} natively in Rust ({} partition(s), streaming).",
                part_inputs.len()
            ));
        }

        // Extract primary CXI/NCCH streaming (constant RAM)
        if tgt == "cxi" {
            let (probed, _) = probe_container_partitions(&base_in)?;
            let (_, _, off, sz) = probed[0];
            if let Some(p) = out_path.parent() {
                if !p.as_os_str().is_empty() {
                    fs::create_dir_all(p)?;
                }
            }
            let src = NcchSource::FileSlice {
                path: base_in.clone(),
                offset: off,
                size: sz,
            };
            let mut out_f = File::create(out_path)?;
            let mut buf = vec![0u8; PACK_STREAM_BUF];
            src.copy_to_writer(&mut out_f, &mut buf)?;
            out_f.flush()?;
            return Ok(format!("Extracted primary CXI from {b_ext} natively (streaming)."));
        }

        Err(anyhow!("Unsupported 3DS target format: {tgt}"))
    })();
    let _ = fs::remove_dir_all(&tmp_dir);
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_rust_cxi_to_cia_and_cci_roundtrip() {
        let mut ncch = vec![0u8; 0x1000];
        ncch[0x100..0x104].copy_from_slice(b"NCCH");
        ncch[0x118..0x120].copy_from_slice(&0x0004_0000_0005_5D00u64.to_le_bytes());
        ncch[0x18F] = 0x04; // NoCrypto

        let dir = std::env::temp_dir().join(format!("ssb_3ds_pack_{}", rand::random::<u32>()));
        fs::create_dir_all(&dir).unwrap();
        let cia_p = dir.join("game.cia");
        let cci_p = dir.join("game.cci");
        build_cia_from_ncch(&ncch, &cia_p).unwrap();
        build_cci_from_ncch(&ncch, &cci_p).unwrap();

        let cia_bytes = fs::read(&cia_p).unwrap();
        let extracted_from_cia = extract_primary_ncch_bytes(&cia_bytes).unwrap();
        assert_eq!(&extracted_from_cia[0x100..0x104], b"NCCH");

        let cci_bytes = fs::read(&cci_p).unwrap();
        let extracted_from_cci = extract_primary_ncch_bytes(&cci_bytes).unwrap();
        assert_eq!(&extracted_from_cci[0x100..0x104], b"NCCH");

        // Cross-format Z3DS <-> CIA conversion test (.zcci -> .cia and .cia -> .zcci)
        let zcci_p = dir.join("game.zcci");
        let cia_from_zcci = dir.join("from_zcci.cia");
        let zcci_from_cia = dir.join("from_cia.zcci");
        let ks = ThreeDsKeySet::default();
        convert_3ds_format(&cci_p, &zcci_p, "zcci", 3, &ks).unwrap();
        convert_3ds_format(&zcci_p, &cia_from_zcci, "cia", 3, &ks).unwrap();
        let cia2_raw = fs::read(&cia_from_zcci).unwrap();
        assert_eq!(crate::hac::read_u32_le(&cia2_raw, 0), 0x2020);
        assert_eq!(&extract_primary_ncch_bytes(&cia2_raw).unwrap()[0x100..0x104], b"NCCH");

        convert_3ds_format(&cia_p, &zcci_from_cia, "zcci", 3, &ks).unwrap();
        let zh = crate::n3ds::z3ds::read_z3ds_header(&zcci_from_cia).unwrap();
        assert_eq!(&zh.underlying_magic, b"NCSD");
        assert!(zh.metadata.contains_key("titleinfo"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn multi_partition_cia_sets_meta_and_tmd_count() {
        let mut p0 = vec![0u8; 0x4400];
        let p0_units = (p0.len() / 0x200) as u32;
        p0[0x100..0x104].copy_from_slice(b"NCCH");
        p0[0x104..0x108].copy_from_slice(&p0_units.to_le_bytes());
        p0[0x118..0x120].copy_from_slice(&0x0004_0000_0012_3400u64.to_le_bytes());
        p0[0x18F] = 0x04; // NoCrypto
        // ExeFS at 0x400, size 0x3A00 (header 0x200 + aligned SMDH 0x3800)
        p0[0x1A0..0x1A4].copy_from_slice(&2u32.to_le_bytes());
        p0[0x1A4..0x1A8].copy_from_slice(&(0x3A00u32 / 0x200).to_le_bytes());
        p0[0x1A8..0x1AC].copy_from_slice(&1u32.to_le_bytes());
        p0[0x400..0x404].copy_from_slice(b"icon");
        p0[0x408..0x40C].copy_from_slice(&0u32.to_le_bytes());
        p0[0x40C..0x410].copy_from_slice(&0x36C0u32.to_le_bytes());
        p0[0x600..0x604].copy_from_slice(b"SMDH");

        let mut p1 = vec![0u8; 0x800];
        let p1_units = (p1.len() / 0x200) as u32;
        p1[0x100..0x104].copy_from_slice(b"NCCH");
        p1[0x104..0x108].copy_from_slice(&p1_units.to_le_bytes());
        p1[0x118..0x120].copy_from_slice(&0x0004_0000_0012_3400u64.to_le_bytes());
        p1[0x18F] = 0x04;

        let p0_off = 0x4000usize;
        let p1_off = p0_off + p0.len();
        let mut ncsd = vec![0u8; p1_off + p1.len()];
        ncsd[0x100..0x104].copy_from_slice(b"NCSD");
        ncsd[0x120..0x124].copy_from_slice(&((p0_off / 0x200) as u32).to_le_bytes());
        ncsd[0x124..0x128].copy_from_slice(&((p0.len() / 0x200) as u32).to_le_bytes());
        ncsd[0x128..0x12C].copy_from_slice(&((p1_off / 0x200) as u32).to_le_bytes());
        ncsd[0x12C..0x130].copy_from_slice(&((p1.len() / 0x200) as u32).to_le_bytes());
        ncsd[p0_off..p0_off + p0.len()].copy_from_slice(&p0);
        ncsd[p1_off..p1_off + p1.len()].copy_from_slice(&p1);

        let extracted = extract_all_ncch_partitions(&ncsd).unwrap();
        assert_eq!(extracted.len(), 2);

        let dir = std::env::temp_dir().join(format!("ssb_3ds_multi_{}", rand::random::<u32>()));
        fs::create_dir_all(&dir).unwrap();
        let cia_p = dir.join("multi.cia");
        let refs: Vec<&[u8]> = extracted.iter().map(|v| v.as_slice()).collect();
        build_cia_from_ncchs(&refs, &cia_p).unwrap();

        let cia = fs::read(&cia_p).unwrap();
        assert_eq!(read_u32_le(&cia, 0x14), 0x3AC0);
        assert_eq!(cia[0x20], 0xC0);
        assert_eq!(read_u64_le(&cia, 0x18), (p0.len() + p1.len()) as u64);

        let cert_sz = read_u32_le(&cia, 0x08) as usize;
        let tik_sz = read_u32_le(&cia, 0x0C) as usize;
        let tmd_sz = read_u32_le(&cia, 0x10) as usize;
        let off_tmd = align_up(align_up(align_up(0x2020, 64) + cert_sz as u64, 64) + tik_sz as u64, 64) as usize;
        let content_count = u16::from_be_bytes([cia[off_tmd + 0x140 + 0x9E], cia[off_tmd + 0x140 + 0x9F]]);
        assert_eq!(content_count, 2);

        let off_content = align_up((off_tmd + tmd_sz) as u64, 64) as usize;
        let off_meta = align_up((off_content + p0.len() + p1.len()) as u64, 64) as usize;
        assert_eq!(&cia[off_meta + 0x400..off_meta + 0x404], b"SMDH");

        let cia_parts = extract_all_ncch_partitions(&cia).unwrap();
        assert_eq!(cia_parts.len(), 2);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn streaming_multi_partition_cci_and_cia_preserve_slots_and_tmd_metadata() {
        let make_ncch = |part_id: u64, prog_id: u64, ver: u16, save_sz: u64| -> Vec<u8> {
            let mut n = vec![0u8; 0xC00];
            let n_units = (n.len() / 0x200) as u32;
            n[0x100..0x104].copy_from_slice(b"NCCH");
            n[0x104..0x108].copy_from_slice(&n_units.to_le_bytes());
            n[0x108..0x110].copy_from_slice(&part_id.to_le_bytes());
            n[0x112..0x114].copy_from_slice(&ver.to_le_bytes());
            n[0x118..0x120].copy_from_slice(&prog_id.to_le_bytes());
            n[0x180..0x184].copy_from_slice(&0x400u32.to_le_bytes()); // ExHeader size
            n[0x18F] = 0x04; // NoCrypto
            n[0x200 + 0x1C0..0x200 + 0x1C8].copy_from_slice(&save_sz.to_le_bytes());
            n
        };

        let tid = 0x0004_0000_00AB_CD00u64;
        let p0 = make_ncch(tid, tid, 0x0420, 0x0008_0000); // Game (slot 0)
        let p1 = make_ncch(tid + 1, tid, 0, 0); // Manual (slot 1)
        let p2 = make_ncch(tid + 2, tid, 0, 0); // DLP (slot 2)
        let p7 = make_ncch(tid + 7, tid, 0, 0); // Update (slot 7)

        let dir = std::env::temp_dir().join(format!("ssb_3ds_slots_{}", rand::random::<u32>()));
        fs::create_dir_all(&dir).unwrap();
        let cci_p = dir.join("multi.cci");
        let cia_p = dir.join("multi.cia");
        let cci2_p = dir.join("roundtrip.cci");

        build_cci_from_slots(&[(0, &p0), (1, &p1), (2, &p2), (7, &p7)], &cci_p).unwrap();

        let cci_raw = fs::read(&cci_p).unwrap();
        assert_eq!(&cci_raw[0x100..0x104], b"NCSD");
        // Verify slots 0, 1, 2, 7 populated and slot 3..6 empty
        assert!(read_u32_le(&cci_raw, 0x124) > 0);
        assert!(read_u32_le(&cci_raw, 0x12C) > 0);
        assert!(read_u32_le(&cci_raw, 0x134) > 0);
        assert_eq!(read_u32_le(&cci_raw, 0x13C), 0);
        assert!(read_u32_le(&cci_raw, 0x15C) > 0);
        // Verify NCSD Card Info Header copy of NCCH0 header at 0x1000..0x1200 and version at 0x310
        assert_eq!(&cci_raw[0x1100..0x1104], b"NCCH");
        assert_eq!(read_u16_le(&cci_raw, 0x310), 0x0420);
        // Verify partition ID table at 0x190 + slot*8
        assert_eq!(read_u64_le(&cci_raw, 0x190 + 7 * 8), tid + 7);

        // Convert multi-partition CCI -> CIA natively and verify TMD metadata + content_index preservation
        let ks = ThreeDsKeySet::default();
        convert_3ds_format(&cci_p, &cia_p, "cia", 3, &ks).unwrap();
        let (cia_parts, cia_meta) = probe_container_partitions(&cia_p).unwrap();
        assert_eq!(cia_meta.title_id, Some(tid));
        assert_eq!(cia_meta.title_version, 0x0420);
        assert_eq!(cia_meta.save_data_size, 0x0008_0000);
        let indices: Vec<u16> = cia_parts.iter().map(|p| p.0).collect();
        assert_eq!(indices, vec![0, 1, 2, 7]);

        // Verify CIA header content index bitmask has bits 0, 1, 2, and 7 set (0b1110_0001 = 0xE1)
        let cia_raw = fs::read(&cia_p).unwrap();
        assert_eq!(cia_raw[0x20], 0xE1);

        // Convert CIA -> CCI back natively and verify all 4 slots survive roundtrip!
        convert_3ds_format(&cia_p, &cci2_p, "cci", 3, &ks).unwrap();
        let (cci2_parts, cci2_meta) = probe_container_partitions(&cci2_p).unwrap();
        let slots2: Vec<u16> = cci2_parts.iter().map(|p| p.0).collect();
        assert_eq!(slots2, vec![0, 1, 2, 7]);
        assert_eq!(cci2_meta.title_version, 0x0420);
        assert_eq!(cci2_meta.save_data_size, 0x0008_0000);

        let _ = fs::remove_dir_all(&dir);
    }
}
