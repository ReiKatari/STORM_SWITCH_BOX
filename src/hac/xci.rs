//! NX Cartridge Image (XCI) reader, builder (single & multi-game), trimmer, and FAT32 splitter.
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{anyhow, Result};
use sha2::{Digest, Sha256};

use crate::hac::hfs0::{build_empty_hfs0, build_hfs0_header, compute_hfs0_entry_hash, Hfs0Header};
use crate::hac::pfs0::Pfs0WriteSource;
use crate::hac::storage::{SubStorage, VirtualStorage};
use crate::hac::{align_up, read_u32_le, read_u64_le};

pub const XCI_ROOT_HFS0_OFFSET: u64 = 0xF000;
pub const XCI_SECURE_AREA_OFFSET: u64 = 0x10000;
pub const FAT32_SPLIT_CHUNK: u64 = 0xFFFF_0000; // 4 GiB - 64 KiB (Horizon standard)

#[derive(Debug, Clone)]
pub struct XciHeader {
    pub secure_area_start_page: u32,
    pub game_card_size_code: u8,
    pub package_id: u64,
    pub valid_data_end_page: u32,
    pub hfs_offset: u64,
    pub hfs_header_size: u64,
    pub hfs_header_sha256: [u8; 32],
    pub normal_area_end_page: u32,
    pub has_key_area_prefix: bool,
}

impl XciHeader {
    pub fn parse(storage: &dyn VirtualStorage) -> Result<(Self, u64)> {
        if storage.size() < 0x200 {
            return Err(anyhow!("XCI file too small"));
        }
        // Check standard offset 0x000 or key-area-prefixed offset 0x1000
        let mut prefix = 0u64;
        let m0 = storage.read_vec(0x100, 4)?;
        if &m0 != b"HEAD" {
            if storage.size() >= 0x1200 {
                let m1 = storage.read_vec(0x1100, 4)?;
                if &m1 == b"HEAD" {
                    prefix = 0x1000;
                } else {
                    return Err(anyhow!("Invalid XCI HEAD magic"));
                }
            } else {
                return Err(anyhow!("Invalid XCI HEAD magic"));
            }
        }
        let hdr = storage.read_vec(prefix, 0x200)?;
        let mut sha = [0u8; 32];
        sha.copy_from_slice(&hdr[0x140..0x160]);
        Ok((
            Self {
                secure_area_start_page: read_u32_le(&hdr, 0x104),
                game_card_size_code: hdr[0x10D],
                package_id: read_u64_le(&hdr, 0x110),
                valid_data_end_page: read_u32_le(&hdr, 0x118),
                hfs_offset: read_u64_le(&hdr, 0x130),
                hfs_header_size: read_u64_le(&hdr, 0x138),
                hfs_header_sha256: sha,
                normal_area_end_page: read_u32_le(&hdr, 0x18C),
                has_key_area_prefix: prefix == 0x1000,
            },
            prefix,
        ))
    }

    pub fn valid_data_end_bytes(&self) -> u64 {
        (self.valid_data_end_page as u64 + 1) * 0x200
    }

    pub fn nominal_card_size_bytes(&self) -> u64 {
        match self.game_card_size_code {
            0xFA => 1024 * 1024 * 1024,
            0xF8 => 2 * 1024 * 1024 * 1024,
            0xF0 => 4 * 1024 * 1024 * 1024,
            0xE0 => 8 * 1024 * 1024 * 1024,
            0xE1 => 16 * 1024 * 1024 * 1024,
            0xE2 => 32 * 1024 * 1024 * 1024,
            _ => 0,
        }
    }
}

pub fn pick_gamecard_size_code(total_bytes: u64) -> u8 {
    let gb = 1024u64 * 1024 * 1024;
    if total_bytes <= gb {
        0xFA
    } else if total_bytes <= 2 * gb {
        0xF8
    } else if total_bytes <= 4 * gb {
        0xF0
    } else if total_bytes <= 8 * gb {
        0xE0
    } else if total_bytes <= 16 * gb {
        0xE1
    } else {
        0xE2
    }
}

pub struct OpenedXci {
    pub header: XciHeader,
    pub prefix: u64,
    pub root_hfs0: Hfs0Header,
    pub secure_hfs0: Option<Hfs0Header>,
    pub secure_offset: u64,
    pub storage: Arc<dyn VirtualStorage>,
}

impl OpenedXci {
    pub fn open(storage: Arc<dyn VirtualStorage>) -> Result<Self> {
        let (header, prefix) = XciHeader::parse(storage.as_ref())?;
        let root_off = prefix + header.hfs_offset;
        let root_hfs0 = Hfs0Header::parse(storage.as_ref(), root_off)?;
        let (secure_hfs0, secure_offset) = if let Some(sec) = root_hfs0.find("secure") {
            let abs = root_hfs0.data_offset + sec.offset;
            (Some(Hfs0Header::parse(storage.as_ref(), abs)?), abs)
        } else {
            (None, 0)
        };
        Ok(Self {
            header,
            prefix,
            root_hfs0,
            secure_hfs0,
            secure_offset,
            storage,
        })
    }

    pub fn open_secure_file(&self, name: &str) -> Option<(u64, Arc<dyn VirtualStorage>)> {
        let sec = self.secure_hfs0.as_ref()?;
        let entry = sec.find(name)?;
        let abs = sec.data_offset + entry.offset;
        Some((entry.size, Arc::new(SubStorage::new(self.storage.clone(), abs, entry.size))))
    }

    pub fn is_untrimmed(&self) -> bool {
        let valid_end = self.prefix + self.header.valid_data_end_bytes();
        self.storage.size() > valid_end.saturating_add(4 * 1024 * 1024)
    }
}

/// Builds a valid trimmed XCI container holding `secure_sources` (single or multi-game cartridge).
pub fn write_xci_to_writer<W: Write + Seek>(
    writer: &mut W,
    secure_sources: &[Pfs0WriteSource],
    on_progress: Option<&dyn Fn(u64, u64)>,
) -> Result<u64> {
    let empty_update = build_empty_hfs0();
    let empty_normal = build_empty_hfs0();

    let mut sec_meta = Vec::with_capacity(secure_sources.len());
    for s in secure_sources {
        let (hsz, sha) = compute_hfs0_entry_hash(s)?;
        sec_meta.push((s.name().to_string(), s.size(), hsz, sha));
    }
    let (sec_hdr, _) = build_hfs0_header(&sec_meta, 0x200);
    let sec_data_size: u64 = secure_sources.iter().map(|s| s.size()).sum();
    let sec_total_size = sec_hdr.len() as u64 + sec_data_size;

    // Layout: 0x000..0xF000 header/cert zero region, 0xF000 root HFS0 header, update, normal, then secure >= 0x10000
    let update_sha: [u8; 32] = Sha256::digest(&empty_update).into();
    let normal_sha: [u8; 32] = Sha256::digest(&empty_normal).into();
    let sec_hdr_sha: [u8; 32] = Sha256::digest(&sec_hdr[..sec_hdr.len().min(0x200)]).into();

    // Pad root HFS0 header + update + normal so secure starts at 0x10000
    let root_entries = vec![
        ("update".to_string(), empty_update.len() as u64, empty_update.len() as u32, update_sha),
        ("normal".to_string(), empty_normal.len() as u64, empty_normal.len() as u32, normal_sha),
        ("secure".to_string(), sec_total_size, sec_hdr.len().min(0x200) as u32, sec_hdr_sha),
    ];
    let (mut root_hdr, _) = build_hfs0_header(&root_entries, 0x200);
    // Calculate where update/normal sit
    let mut after_root = XCI_ROOT_HFS0_OFFSET + root_hdr.len() as u64;
    let update_abs = after_root;
    after_root += empty_update.len() as u64;
    let normal_abs = after_root;
    after_root += empty_normal.len() as u64;
    let secure_abs = align_up(after_root.max(XCI_SECURE_AREA_OFFSET), 0x200);
    let pad_before_secure = secure_abs - after_root;

    // Recompute root entry offsets accurately relative to root_hdr.len()
    let upd_rel = 0u64;
    let nrm_rel = empty_update.len() as u64;
    let sec_rel = secure_abs - (XCI_ROOT_HFS0_OFFSET + root_hdr.len() as u64);
    for (idx, rel) in [upd_rel, nrm_rel, sec_rel].iter().enumerate() {
        let pos = 0x10 + idx * 0x40;
        root_hdr[pos..pos + 8].copy_from_slice(&rel.to_le_bytes());
    }
    let root_hdr_sha: [u8; 32] = Sha256::digest(&root_hdr).into();

    let total_size = secure_abs + sec_total_size;
    let valid_end_page = ((total_size.saturating_sub(1)) / 0x200) as u32;
    let secure_start_page = (secure_abs / 0x200) as u32;
    let normal_end_page = (secure_abs / 0x200).saturating_sub(1) as u32;

    let mut card_hdr = vec![0u8; 0x200];
    card_hdr[0x100..0x104].copy_from_slice(b"HEAD");
    card_hdr[0x104..0x108].copy_from_slice(&secure_start_page.to_le_bytes());
    card_hdr[0x108..0x10C].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
    card_hdr[0x10C] = 0;
    card_hdr[0x10D] = pick_gamecard_size_code(total_size);
    card_hdr[0x10E] = 0x01; // card header version
    card_hdr[0x10F] = 0;
    card_hdr[0x110..0x118].copy_from_slice(&0x0000_0001_0000_0001u64.to_le_bytes());
    card_hdr[0x118..0x11C].copy_from_slice(&valid_end_page.to_le_bytes());
    card_hdr[0x130..0x138].copy_from_slice(&XCI_ROOT_HFS0_OFFSET.to_le_bytes());
    card_hdr[0x138..0x140].copy_from_slice(&(root_hdr.len() as u64).to_le_bytes());
    card_hdr[0x140..0x160].copy_from_slice(&root_hdr_sha);
    card_hdr[0x18C..0x190].copy_from_slice(&normal_end_page.to_le_bytes());

    // Write header & padding
    writer.write_all(&card_hdr)?;
    writer.write_all(&vec![0u8; (XCI_ROOT_HFS0_OFFSET - 0x200) as usize])?;
    writer.write_all(&root_hdr)?;
    debug_assert_eq!(update_abs, XCI_ROOT_HFS0_OFFSET + root_hdr.len() as u64);
    writer.write_all(&empty_update)?;
    debug_assert_eq!(normal_abs, update_abs + empty_update.len() as u64);
    writer.write_all(&empty_normal)?;
    if pad_before_secure > 0 {
        writer.write_all(&vec![0u8; pad_before_secure as usize])?;
    }
    writer.write_all(&sec_hdr)?;

    let mut done = secure_abs + sec_hdr.len() as u64;
    let mut buf = vec![0u8; 4 * 1024 * 1024];
    for s in secure_sources {
        match s {
            Pfs0WriteSource::Bytes(_, d) => {
                writer.write_all(d)?;
                done += d.len() as u64;
                if let Some(cb) = on_progress {
                    cb(done, total_size);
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
                        cb(done, total_size);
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
                        cb(done, total_size);
                    }
                }
            }
        }
    }
    Ok(done)
}

/// Trims trailing padding from an XCI file into `dst` (returns bytes saved).
pub fn trim_xci_file(src: &Path, dst: &Path) -> Result<u64> {
    let f = File::open(src)?;
    let orig_size = f.metadata()?.len();
    let st = Arc::new(crate::hac::storage::FileStorage::from_file(f)?);
    let (hdr, prefix) = XciHeader::parse(st.as_ref())?;
    let valid_end = (prefix + hdr.valid_data_end_bytes()).min(orig_size);
    if orig_size <= valid_end {
        return Ok(0);
    }
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut reader = File::open(src)?;
    let mut writer = File::create(dst)?;
    let mut buf = vec![0u8; 4 * 1024 * 1024];
    let mut left = valid_end;
    while left > 0 {
        let want = buf.len().min(left as usize);
        let n = reader.read(&mut buf[..want])?;
        if n == 0 {
            break;
        }
        writer.write_all(&buf[..n])?;
        left -= n as u64;
    }
    writer.flush()?;
    Ok(orig_size.saturating_sub(valid_end))
}

/// Splits a large NSP/NSZ into a FAT32 archive directory (`00`, `01`, ...) or XCI into `.xc0`, `.xc1`, ...
pub fn split_fat32(src: &Path, out_path: &Path, is_xci: bool) -> Result<Vec<PathBuf>> {
    let mut f = File::open(src)?;
    let total = f.metadata()?.len();
    if total <= FAT32_SPLIT_CHUNK {
        return Ok(vec![src.to_path_buf()]);
    }
    let mut parts = Vec::new();
    let mut buf = vec![0u8; 4 * 1024 * 1024];
    let mut idx = 0usize;
    let mut remaining = total;
    if !is_xci {
        fs::create_dir_all(out_path)?;
    }
    while remaining > 0 {
        let part_path = if is_xci {
            out_path.with_extension(format!("xc{idx}"))
        } else {
            out_path.join(format!("{idx:02}"))
        };
        if let Some(p) = part_path.parent() {
            fs::create_dir_all(p)?;
        }
        let mut out = File::create(&part_path)?;
        let mut chunk_left = remaining.min(FAT32_SPLIT_CHUNK);
        while chunk_left > 0 {
            let want = buf.len().min(chunk_left as usize);
            let n = f.read(&mut buf[..want])?;
            if n == 0 {
                break;
            }
            out.write_all(&buf[..n])?;
            chunk_left -= n as u64;
            remaining -= n as u64;
        }
        out.flush()?;
        parts.push(part_path);
        idx += 1;
    }
    f.seek(SeekFrom::Start(0))?;
    Ok(parts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;
    use crate::hac::storage::MemoryStorage;

    #[test]
    fn xci_roundtrip_and_secure_lookup() {
        let srcs = vec![
            Pfs0WriteSource::Bytes("game.nca".into(), vec![0x77; 2048]),
            Pfs0WriteSource::Bytes("meta.cnmt.nca".into(), vec![0x33; 1024]),
        ];
        let mut cur = Cursor::new(Vec::new());
        write_xci_to_writer(&mut cur, &srcs, None).unwrap();
        let st = Arc::new(MemoryStorage::new(cur.into_inner()));
        let xci = OpenedXci::open(st).unwrap();
        assert!(xci.secure_hfs0.is_some());
        let (sz, file_st) = xci.open_secure_file("game.nca").unwrap();
        assert_eq!(sz, 2048);
        assert_eq!(file_st.read_vec(0, 16).unwrap(), vec![0x77; 16]);
        assert!(!xci.is_untrimmed());
    }
}
