//! Streaming RomFS reader and builder (with directory build, hash table buckets, and HardPatch overlay).
use std::collections::{BTreeMap, HashSet};
use std::fs::{self, File};
use std::io::{Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{anyhow, Result};

use crate::hac::storage::{SubStorage, VirtualStorage};
use crate::hac::{align_up, align_up_usize, read_u32_le, read_u64_le};

const ROMFS_EMPTY_ENTRY: u32 = 0xFFFF_FFFF;
const MAX_ROMFS_META_BYTES: u64 = 64 * 1024 * 1024;
const MAX_ROMFS_FILES: usize = 250_000;
const MAX_ROMFS_DIRS: usize = 100_000;
const MAX_ROMFS_PATH_BYTES: usize = 4096;

#[derive(Debug, Clone)]
pub struct RomFsFileInfo {
    pub path: String, // forward-slash normalized, no leading slash
    pub offset: u64,  // relative to file_part_off
    pub size: u64,
}

#[derive(Clone)]
pub struct RomFsReader {
    storage: Arc<dyn VirtualStorage>,
    dir_meta_off: u64,
    dir_meta_sz: u64,
    file_meta_off: u64,
    file_meta_sz: u64,
    file_part_off: u64,
}

impl RomFsReader {
    pub fn open(storage: Arc<dyn VirtualStorage>) -> Result<Self> {
        if storage.size() < 0x50 {
            return Err(anyhow!("RomFS too small: {} bytes", storage.size()));
        }
        let hdr = storage.read_vec(0, 0x50)?;
        let hdr_sz = read_u64_le(&hdr, 0);
        if hdr_sz != 0x50 {
            return Err(anyhow!("Invalid RomFS header size: 0x{hdr_sz:X}"));
        }
        let dir_meta_off = read_u64_le(&hdr, 0x18);
        let dir_meta_sz = read_u64_le(&hdr, 0x20);
        let file_meta_off = read_u64_le(&hdr, 0x38);
        let file_meta_sz = read_u64_le(&hdr, 0x40);
        let file_part_off = read_u64_le(&hdr, 0x48);
        let dir_end = dir_meta_off
            .checked_add(dir_meta_sz)
            .ok_or_else(|| anyhow!("RomFS dir table offset overflow"))?;
        let file_end = file_meta_off
            .checked_add(file_meta_sz)
            .ok_or_else(|| anyhow!("RomFS file table offset overflow"))?;
        if dir_meta_sz > MAX_ROMFS_META_BYTES || file_meta_sz > MAX_ROMFS_META_BYTES {
            return Err(anyhow!(
                "RomFS metadata table exceeds safety limit ({dir_meta_sz} / {file_meta_sz} bytes)"
            ));
        }
        if dir_end > storage.size()
            || file_end > storage.size()
            || file_part_off > storage.size()
        {
            return Err(anyhow!("RomFS table offsets exceed storage size"));
        }
        Ok(Self {
            storage,
            dir_meta_off,
            dir_meta_sz,
            file_meta_off,
            file_meta_sz,
            file_part_off,
        })
    }

    pub fn list_files(&self) -> Result<Vec<RomFsFileInfo>> {
        let dir_tbl = self.storage.read_vec(self.dir_meta_off, self.dir_meta_sz as usize)?;
        let file_tbl = self.storage.read_vec(self.file_meta_off, self.file_meta_sz as usize)?;
        let mut results = Vec::new();
        if dir_tbl.len() < 0x18 {
            return Ok(results);
        }
        let mut stack: Vec<(u32, String)> = vec![(0, String::new())];
        let mut visited_dirs: HashSet<u32> = HashSet::new();
        let mut visited_files: HashSet<u32> = HashSet::new();
        visited_dirs.insert(0);
        let mut visited_count = 0usize;
        while let Some((dir_off, prefix)) = stack.pop() {
            visited_count += 1;
            if visited_count > MAX_ROMFS_DIRS || results.len() >= MAX_ROMFS_FILES {
                break;
            }
            let d = dir_off as usize;
            let Some(d_end) = d.checked_add(0x18) else { continue; };
            if d_end > dir_tbl.len() {
                continue;
            }
            let child_dir = read_u32_le(&dir_tbl, d + 0x08);
            let mut file_off = read_u32_le(&dir_tbl, d + 0x0C);
            while file_off != ROMFS_EMPTY_ENTRY && results.len() < MAX_ROMFS_FILES {
                if !visited_files.insert(file_off) {
                    break;
                }
                let f = file_off as usize;
                let Some(f_hdr_end) = f.checked_add(0x20) else { break; };
                if f_hdr_end > file_tbl.len() {
                    break;
                }
                let sibling = read_u32_le(&file_tbl, f + 0x04);
                let data_off = read_u64_le(&file_tbl, f + 0x08);
                let data_sz = read_u64_le(&file_tbl, f + 0x10);
                let name_len = read_u32_le(&file_tbl, f + 0x1C) as usize;
                let Some(name_end) = f_hdr_end.checked_add(name_len) else { break; };
                if name_end <= file_tbl.len() && name_len <= MAX_ROMFS_PATH_BYTES {
                    let name = String::from_utf8_lossy(&file_tbl[f_hdr_end..name_end]).to_string();
                    if prefix.len().saturating_add(1).saturating_add(name.len()) <= MAX_ROMFS_PATH_BYTES {
                        let full_path = if prefix.is_empty() {
                            name
                        } else {
                            format!("{prefix}/{name}")
                        };
                        results.push(RomFsFileInfo {
                            path: full_path,
                            offset: data_off,
                            size: data_sz,
                        });
                    }
                }
                file_off = sibling;
            }
            let mut cdir = child_dir;
            while cdir != ROMFS_EMPTY_ENTRY && visited_dirs.len() < MAX_ROMFS_DIRS {
                if !visited_dirs.insert(cdir) {
                    break;
                }
                let cd = cdir as usize;
                let Some(cd_hdr_end) = cd.checked_add(0x18) else { break; };
                if cd_hdr_end > dir_tbl.len() {
                    break;
                }
                let sibling = read_u32_le(&dir_tbl, cd + 0x04);
                let name_len = read_u32_le(&dir_tbl, cd + 0x14) as usize;
                let Some(name_end) = cd_hdr_end.checked_add(name_len) else { break; };
                if name_end <= dir_tbl.len() && name_len <= MAX_ROMFS_PATH_BYTES {
                    let name = String::from_utf8_lossy(&dir_tbl[cd_hdr_end..name_end]).to_string();
                    if prefix.len().saturating_add(1).saturating_add(name.len()) <= MAX_ROMFS_PATH_BYTES {
                        let next_prefix = if prefix.is_empty() {
                            name
                        } else {
                            format!("{prefix}/{name}")
                        };
                        stack.push((cdir, next_prefix));
                    }
                }
                cdir = sibling;
            }
        }
        results.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(results)
    }

    pub fn open_file(&self, info: &RomFsFileInfo) -> Arc<dyn VirtualStorage> {
        Arc::new(SubStorage::new(
            self.storage.clone(),
            self.file_part_off.saturating_add(info.offset),
            info.size,
        ))
    }

    pub fn read_file_by_path(&self, rel_path: &str) -> Result<Vec<u8>> {
        let norm = rel_path.trim_start_matches('/').replace('\\', "/");
        let files = self.list_files()?;
        let found = files
            .into_iter()
            .find(|f| f.path.eq_ignore_ascii_case(&norm))
            .ok_or_else(|| anyhow!("File not found in RomFS: {norm}"))?;
        if found.size > MAX_ROMFS_META_BYTES {
            return Err(anyhow!(
                "RomFS file exceeds in-memory read limit ({} > {} bytes): {}",
                found.size,
                MAX_ROMFS_META_BYTES,
                found.path
            ));
        }
        let st = self.open_file(&found);
        st.read_vec(0, found.size as usize)
    }

    pub fn extract_all(&self, dest_dir: &Path) -> Result<usize> {
        fs::create_dir_all(dest_dir)?;
        let canon_dest = fs::canonicalize(dest_dir).unwrap_or_else(|_| dest_dir.to_path_buf());
        let files = self.list_files()?;
        let mut buf = vec![0u8; 4 * 1024 * 1024];
        let mut count = 0usize;
        for info in &files {
            let rel = sanitize_romfs_rel_path(&info.path)
                .ok_or_else(|| anyhow!("Unsafe RomFS entry path rejected: {}", info.path))?;
            let target = dest_dir.join(&rel);
            if !target.starts_with(dest_dir) {
                return Err(anyhow!("RomFS entry escapes destination directory: {}", info.path));
            }
            if let Some(p) = target.parent() {
                fs::create_dir_all(p)?;
                if let Ok(canon_parent) = fs::canonicalize(p) {
                    if !canon_parent.starts_with(&canon_dest) {
                        return Err(anyhow!("RomFS entry parent escapes destination directory: {}", info.path));
                    }
                }
            }
            let mut out = File::create(&target)?;
            let st = self.open_file(info);
            let mut off = 0u64;
            while off < info.size {
                let want = buf.len().min((info.size - off) as usize);
                let n = st.read_at(off, &mut buf[..want])?;
                if n == 0 {
                    break;
                }
                out.write_all(&buf[..n])?;
                off += n as u64;
            }
            count += 1;
        }
        Ok(count)
    }
}

/// Strictly validates a RomFS relative path using `Component::Normal` only,
/// rejecting leading `/` or `\`, `..`, `.`, drive prefixes (`C:`), NTFS ADS (`:`), and NUL bytes.
pub fn sanitize_romfs_rel_path(raw: &str) -> Option<PathBuf> {
    use std::path::Component;
    if raw.is_empty() || raw.contains('\0') || raw.starts_with('/') || raw.starts_with('\\') {
        return None;
    }
    if raw.as_bytes().get(1) == Some(&b':') {
        return None;
    }
    let norm = raw.replace('\\', "/");
    let mut clean = PathBuf::new();
    for seg in norm.split('/') {
        if seg.is_empty() || seg == "." || seg == ".." || seg.contains(':') {
            return None;
        }
        clean.push(seg);
    }
    if clean.as_os_str().is_empty() {
        return None;
    }
    for comp in clean.components() {
        if !matches!(comp, Component::Normal(_)) {
            return None;
        }
    }
    Some(clean)
}

pub enum RomFsInputSource {
    Bytes(Vec<u8>),
    File(PathBuf, u64),
    Storage(Arc<dyn VirtualStorage>),
}

impl RomFsInputSource {
    pub fn size(&self) -> u64 {
        match self {
            Self::Bytes(d) => d.len() as u64,
            Self::File(_, s) => *s,
            Self::Storage(s) => s.size(),
        }
    }
}

fn calc_hash_bucket_count(mut entries: usize) -> usize {
    if entries < 3 {
        return 3;
    }
    if entries < 19 {
        return entries | 1;
    }
    let primes = [2, 3, 5, 7, 11, 13, 17];
    loop {
        if primes.iter().all(|p| entries % p != 0) {
            return entries;
        }
        entries += 1;
    }
}

fn calc_path_hash(parent_off: u32, name: &[u8]) -> u32 {
    let mut hash = parent_off ^ 123_456_789u32;
    for &b in name {
        hash = hash.rotate_right(5) ^ (b as u32);
    }
    hash
}

struct DirNode {
    name: String,
    parent_idx: usize,
    meta_off: u32,
    children: BTreeMap<String, usize>,
    files: BTreeMap<String, usize>,
}

struct FileNode {
    name: String,
    parent_idx: usize,
    meta_off: u32,
    data_off: u64,
    data_size: u64,
    src: RomFsInputSource,
}

fn build_romfs_layout(files: BTreeMap<String, RomFsInputSource>) -> (Vec<u8>, Vec<FileNode>, u64) {
    let mut dirs: Vec<DirNode> = vec![DirNode {
        name: String::new(),
        parent_idx: 0,
        meta_off: 0,
        children: BTreeMap::new(),
        files: BTreeMap::new(),
    }];
    let mut file_nodes: Vec<FileNode> = Vec::with_capacity(files.len());

    for (raw_path, src) in files {
        let norm = raw_path.replace('\\', "/");
        let parts: Vec<&str> = norm.split('/').filter(|s| !s.is_empty()).collect();
        if parts.is_empty() {
            continue;
        }
        let mut cur_dir = 0usize;
        for &seg in &parts[..parts.len() - 1] {
            if let Some(&next) = dirs[cur_dir].children.get(seg) {
                cur_dir = next;
            } else {
                let idx = dirs.len();
                dirs.push(DirNode {
                    name: seg.to_string(),
                    parent_idx: cur_dir,
                    meta_off: 0,
                    children: BTreeMap::new(),
                    files: BTreeMap::new(),
                });
                dirs[cur_dir].children.insert(seg.to_string(), idx);
                cur_dir = idx;
            }
        }
        let fname = parts[parts.len() - 1].to_string();
        let f_idx = file_nodes.len();
        let data_size = src.size();
        file_nodes.push(FileNode {
            name: fname.clone(),
            parent_idx: cur_dir,
            meta_off: 0,
            data_off: 0,
            data_size,
            src,
        });
        dirs[cur_dir].files.insert(fname, f_idx);
    }

    // Assign metadata offsets
    let mut dir_tbl_sz = 0usize;
    for d in &mut dirs {
        d.meta_off = dir_tbl_sz as u32;
        dir_tbl_sz += 0x18 + align_up_usize(d.name.len(), 4);
    }
    let mut file_tbl_sz = 0usize;
    let mut cur_data_off = 0u64;
    for f in &mut file_nodes {
        f.meta_off = file_tbl_sz as u32;
        file_tbl_sz += 0x20 + align_up_usize(f.name.len(), 4);
        cur_data_off = align_up(cur_data_off, 0x10);
        f.data_off = cur_data_off;
        cur_data_off += f.data_size;
    }

    let dir_hash_cnt = calc_hash_bucket_count(dirs.len());
    let file_hash_cnt = calc_hash_bucket_count(file_nodes.len());
    let mut dir_hash = vec![ROMFS_EMPTY_ENTRY; dir_hash_cnt];
    let mut file_hash = vec![ROMFS_EMPTY_ENTRY; file_hash_cnt];

    let mut dir_tbl = vec![0u8; dir_tbl_sz];
    for (i, d) in dirs.iter().enumerate() {
        let parent_off = dirs[d.parent_idx].meta_off;
        // Find sibling inside parent
        let mut sibling_off = ROMFS_EMPTY_ENTRY;
        if i != 0 {
            let sibs: Vec<usize> = dirs[d.parent_idx].children.values().copied().collect();
            if let Some(pos) = sibs.iter().position(|&x| x == i) {
                if pos + 1 < sibs.len() {
                    sibling_off = dirs[sibs[pos + 1]].meta_off;
                }
            }
        }
        let child_off = d.children.values().next().map(|&c| dirs[c].meta_off).unwrap_or(ROMFS_EMPTY_ENTRY);
        let file_off = d.files.values().next().map(|&f| file_nodes[f].meta_off).unwrap_or(ROMFS_EMPTY_ENTRY);
        let h = calc_path_hash(parent_off, d.name.as_bytes()) as usize % dir_hash_cnt;
        let next_hash = dir_hash[h];
        dir_hash[h] = d.meta_off;

        let o = d.meta_off as usize;
        dir_tbl[o..o + 4].copy_from_slice(&parent_off.to_le_bytes());
        dir_tbl[o + 4..o + 8].copy_from_slice(&sibling_off.to_le_bytes());
        dir_tbl[o + 8..o + 12].copy_from_slice(&child_off.to_le_bytes());
        dir_tbl[o + 12..o + 16].copy_from_slice(&file_off.to_le_bytes());
        dir_tbl[o + 16..o + 20].copy_from_slice(&next_hash.to_le_bytes());
        dir_tbl[o + 20..o + 24].copy_from_slice(&(d.name.len() as u32).to_le_bytes());
        dir_tbl[o + 24..o + 24 + d.name.len()].copy_from_slice(d.name.as_bytes());
    }

    let mut file_tbl = vec![0u8; file_tbl_sz];
    for (i, f) in file_nodes.iter().enumerate() {
        let parent_off = dirs[f.parent_idx].meta_off;
        let mut sibling_off = ROMFS_EMPTY_ENTRY;
        let sibs: Vec<usize> = dirs[f.parent_idx].files.values().copied().collect();
        if let Some(pos) = sibs.iter().position(|&x| x == i) {
            if pos + 1 < sibs.len() {
                sibling_off = file_nodes[sibs[pos + 1]].meta_off;
            }
        }
        let h = calc_path_hash(parent_off, f.name.as_bytes()) as usize % file_hash_cnt;
        let next_hash = file_hash[h];
        file_hash[h] = f.meta_off;

        let o = f.meta_off as usize;
        file_tbl[o..o + 4].copy_from_slice(&parent_off.to_le_bytes());
        file_tbl[o + 4..o + 8].copy_from_slice(&sibling_off.to_le_bytes());
        file_tbl[o + 8..o + 16].copy_from_slice(&f.data_off.to_le_bytes());
        file_tbl[o + 16..o + 24].copy_from_slice(&f.data_size.to_le_bytes());
        file_tbl[o + 24..o + 28].copy_from_slice(&next_hash.to_le_bytes());
        file_tbl[o + 28..o + 32].copy_from_slice(&(f.name.len() as u32).to_le_bytes());
        file_tbl[o + 32..o + 32 + f.name.len()].copy_from_slice(f.name.as_bytes());
    }

    // Horizon RomFS layout: 0x50 hdr, then file data (0x10-aligned), then dir_hash, dir_tbl, file_hash, file_tbl
    // Wait: Horizon accepts either tables-after-header or tables-after-data; hacPack places header -> dir_hash -> dir_tbl -> file_hash -> file_tbl -> file_data (0x10 aligned).
    let dir_hash_sz = (dir_hash_cnt * 4) as u64;
    let file_hash_sz = (file_hash_cnt * 4) as u64;
    let dir_hash_off = 0x50u64;
    let dir_meta_off = dir_hash_off + dir_hash_sz;
    let file_hash_off = dir_meta_off + dir_tbl.len() as u64;
    let file_meta_off = file_hash_off + file_hash_sz;
    let file_part_off = align_up(file_meta_off + file_tbl.len() as u64, 0x10);

    let mut prefix = Vec::with_capacity(file_part_off as usize);
    let mut push_u64 = |v: u64| prefix.extend_from_slice(&v.to_le_bytes());
    push_u64(0x50);
    push_u64(dir_hash_off);
    push_u64(dir_hash_sz);
    push_u64(dir_meta_off);
    push_u64(dir_tbl.len() as u64);
    push_u64(file_hash_off);
    push_u64(file_hash_sz);
    push_u64(file_meta_off);
    push_u64(file_tbl.len() as u64);
    push_u64(file_part_off);
    for b in &dir_hash {
        prefix.extend_from_slice(&b.to_le_bytes());
    }
    prefix.extend_from_slice(&dir_tbl);
    for b in &file_hash {
        prefix.extend_from_slice(&b.to_le_bytes());
    }
    prefix.extend_from_slice(&file_tbl);
    prefix.resize(file_part_off as usize, 0);

    (prefix, file_nodes, file_part_off + cur_data_off)
}

pub fn build_romfs_bytes(files: BTreeMap<String, RomFsInputSource>) -> Result<Vec<u8>> {
    let (mut out, file_nodes, total) = build_romfs_layout(files);
    let data_base = out.len() as u64;
    out.reserve((total - data_base) as usize);
    let mut buf = vec![0u8; 1024 * 1024];
    for f in &file_nodes {
        let target_len = (data_base + f.data_off) as usize;
        if out.len() < target_len {
            out.resize(target_len, 0);
        }
        match &f.src {
            RomFsInputSource::Bytes(d) => out.extend_from_slice(d),
            RomFsInputSource::File(p, _) => {
                let mut file = File::open(p)?;
                file.read_to_end(&mut out)?;
            }
            RomFsInputSource::Storage(st) => {
                let mut off = 0u64;
                while off < f.data_size {
                    let want = buf.len().min((f.data_size - off) as usize);
                    let n = st.read_at(off, &mut buf[..want])?;
                    if n == 0 {
                        break;
                    }
                    out.extend_from_slice(&buf[..n]);
                    off += n as u64;
                }
            }
        }
    }
    Ok(out)
}

/// Streams a RomFS image to `writer` (returns total bytes written).
pub fn write_romfs_streaming<W: Write + Seek>(
    writer: &mut W,
    files: BTreeMap<String, RomFsInputSource>,
) -> Result<u64> {
    let (prefix, file_nodes, total) = build_romfs_layout(files);
    let data_base = prefix.len() as u64;
    writer.write_all(&prefix)?;
    let mut cur = data_base;
    let mut buf = vec![0u8; 4 * 1024 * 1024];
    for f in &file_nodes {
        let target = data_base + f.data_off;
        if target > cur {
            let pad = (target - cur) as usize;
            writer.write_all(&vec![0u8; pad])?;
            cur = target;
        }
        match &f.src {
            RomFsInputSource::Bytes(d) => {
                writer.write_all(d)?;
                cur += d.len() as u64;
            }
            RomFsInputSource::File(p, _) => {
                let mut file = File::open(p)?;
                loop {
                    let n = file.read(&mut buf)?;
                    if n == 0 {
                        break;
                    }
                    writer.write_all(&buf[..n])?;
                    cur += n as u64;
                }
            }
            RomFsInputSource::Storage(st) => {
                let mut off = 0u64;
                while off < f.data_size {
                    let want = buf.len().min((f.data_size - off) as usize);
                    let n = st.read_at(off, &mut buf[..want])?;
                    if n == 0 {
                        break;
                    }
                    writer.write_all(&buf[..n])?;
                    off += n as u64;
                    cur += n as u64;
                }
            }
        }
    }
    let _ = total;
    Ok(cur)
}

/// Collects all files recursively from a host directory into a `BTreeMap` for `RomFsBuilder`.
pub fn collect_dir_for_romfs(dir: &Path) -> Result<BTreeMap<String, RomFsInputSource>> {
    let mut map = BTreeMap::new();
    for entry in walkdir::WalkDir::new(dir).into_iter().filter_map(|e| e.ok()) {
        if !entry.file_type().is_file() {
            continue;
        }
        let rel = entry
            .path()
            .strip_prefix(dir)?
            .to_string_lossy()
            .replace('\\', "/");
        let sz = entry.metadata()?.len();
        map.insert(rel, RomFsInputSource::File(entry.path().to_path_buf(), sz));
    }
    Ok(map)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hac::storage::MemoryStorage;

    #[test]
    fn romfs_build_and_read_roundtrip() {
        let mut files = BTreeMap::new();
        files.insert("control.nacp".into(), RomFsInputSource::Bytes(vec![0xAB; 0x4000]));
        files.insert("sub/data.bin".into(), RomFsInputSource::Bytes(b"STORM_ROMFS_OK".to_vec()));
        let raw = build_romfs_bytes(files).unwrap();
        let reader = RomFsReader::open(Arc::new(MemoryStorage::new(raw))).unwrap();
        let list = reader.list_files().unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(reader.read_file_by_path("sub/data.bin").unwrap(), b"STORM_ROMFS_OK");
        assert_eq!(reader.read_file_by_path("control.nacp").unwrap().len(), 0x4000);
    }

    #[test]
    fn sanitize_romfs_rel_path_blocks_traversal_and_drive_prefixes() {
        for bad in ["", "/etc/passwd", "\\windows\\win.ini", "../escape", "a/../b", "C:\\evil.bin", "C:/evil.bin", "a:ads", "a\0b"] {
            assert!(sanitize_romfs_rel_path(bad).is_none(), "expected rejection for {bad:?}");
        }
        assert_eq!(sanitize_romfs_rel_path("sub/data.bin"), Some(PathBuf::from("sub").join("data.bin")));
    }

    #[test]
    fn romfs_list_files_rejects_cyclic_dir_and_file_tables_without_oom() {
        let mut raw = vec![0u8; 0x100];
        // Valid 0x50 RomFS header
        raw[0x00..0x08].copy_from_slice(&0x50u64.to_le_bytes());
        raw[0x18..0x20].copy_from_slice(&0x50u64.to_le_bytes()); // dir_meta_off
        raw[0x20..0x28].copy_from_slice(&0x20u64.to_le_bytes()); // dir_meta_sz
        raw[0x38..0x40].copy_from_slice(&0x70u64.to_le_bytes()); // file_meta_off
        raw[0x40..0x48].copy_from_slice(&0x30u64.to_le_bytes()); // file_meta_sz
        raw[0x48..0x50].copy_from_slice(&0xA0u64.to_le_bytes()); // file_part_off
        // Dir entry at 0x50 pointing to itself as child_dir (0) and file_off (0)
        raw[0x50 + 0x00..0x50 + 0x04].copy_from_slice(&0u32.to_le_bytes());
        raw[0x50 + 0x04..0x50 + 0x08].copy_from_slice(&0u32.to_le_bytes());
        raw[0x50 + 0x08..0x50 + 0x0C].copy_from_slice(&0u32.to_le_bytes());
        raw[0x50 + 0x0C..0x50 + 0x10].copy_from_slice(&0u32.to_le_bytes());
        raw[0x50 + 0x14..0x50 + 0x18].copy_from_slice(&1u32.to_le_bytes());
        raw[0x50 + 0x18] = b'd';
        // File entry at 0x70 pointing to itself as sibling (0)
        raw[0x70 + 0x04..0x70 + 0x08].copy_from_slice(&0u32.to_le_bytes());
        raw[0x70 + 0x1C..0x70 + 0x20].copy_from_slice(&4u32.to_le_bytes());
        raw[0x70 + 0x20..0x70 + 0x24].copy_from_slice(b"loop");

        let reader = RomFsReader::open(Arc::new(MemoryStorage::new(raw))).unwrap();
        let files = reader.list_files().unwrap();
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].path, "loop");
    }
}
