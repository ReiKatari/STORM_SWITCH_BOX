//! Native Rust Nintendo Content Archive (NCA0 / NCA2 / NCA3) parser, mounter, verifier, and crypto converter.
use std::sync::Arc;

use anyhow::{anyhow, Result};
use sha2::{Digest, Sha256};

use crate::hac::bktr::{AesCtrExStorage, IndirectStorage};
use crate::hac::cnmt::CnmtFile;
use crate::hac::ivfc::IvfcHashData;
use crate::hac::keys::{
    aes_ecb_decrypt_block, aes_ecb_encrypt_block, decrypt_aes_xts_sector, encrypt_aes_xts_sector,
    SwitchKeySet,
};
use crate::hac::nacp::NacpInfo;
use crate::hac::pfs0::Pfs0Header;
use crate::hac::romfs::RomFsReader;
use crate::hac::storage::{AesCtrStorage, MemoryStorage, SubStorage, VirtualStorage};
use crate::hac::{read_i32_le, read_i64_le, read_u16_le, read_u32_le, read_u64_le};

pub const NCA_HEADER_SIZE: usize = 0xC00;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NcaFormatVersion {
    Nca0,
    Nca2,
    Nca3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NcaContentType {
    Program = 0,
    Meta = 1,
    Control = 2,
    Manual = 3,
    Data = 4,
    PublicData = 5,
    Unknown = 255,
}

impl NcaContentType {
    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::Program,
            1 => Self::Meta,
            2 => Self::Control,
            3 => Self::Manual,
            4 => Self::Data,
            5 => Self::PublicData,
            _ => Self::Unknown,
        }
    }
}

#[derive(Debug, Clone)]
pub struct NcaFsEntry {
    pub start_sector: u32,
    pub end_sector: u32,
}

impl NcaFsEntry {
    pub fn start_offset(&self) -> u64 {
        (self.start_sector as u64) * 0x200
    }
    pub fn end_offset(&self) -> u64 {
        (self.end_sector as u64) * 0x200
    }
    pub fn size(&self) -> u64 {
        self.end_offset().saturating_sub(self.start_offset())
    }
    pub fn exists(&self) -> bool {
        self.end_sector > self.start_sector
    }
}

#[derive(Debug, Clone)]
pub struct NcaFsHeader {
    pub index: usize,
    pub version: u16,
    pub fs_type: u8,         // 0 = RomFS, 1 = PFS0
    pub hash_type: u8,       // 1 = None, 2 = HierarchicalSha256, 3 = HierarchicalIntegrity
    pub encryption_type: u8, // 1 = None, 2 = AesXts, 3 = AesCtr, 4 = AesCtrEx, 5 = CtrSkip, 6 = CtrExSkip
    pub upper_iv_raw: [u8; 8],
    pub raw: [u8; 0x200],
    // Patch info (0x100..0x140)
    pub indirect_offset: u64,
    pub indirect_size: u64,
    pub indirect_header: [u8; 16],
    pub ctr_ex_offset: u64,
    pub ctr_ex_size: u64,
    pub ctr_ex_header: [u8; 16],
    // Sparse info (0x148..0x178)
    pub sparse_meta_offset: u64,
    pub sparse_meta_size: u64,
    pub sparse_meta_header: [u8; 16],
    pub sparse_physical_offset: u64,
    pub sparse_generation: u16,
}

impl NcaFsHeader {
    pub fn parse(index: usize, bytes: &[u8]) -> Self {
        let mut raw = [0u8; 0x200];
        let copy_len = bytes.len().min(0x200);
        raw[..copy_len].copy_from_slice(&bytes[..copy_len]);
        let mut upper_iv_raw = [0u8; 8];
        upper_iv_raw.copy_from_slice(&raw[0x140..0x148]);
        let mut indirect_header = [0u8; 16];
        indirect_header.copy_from_slice(&raw[0x110..0x120]);
        let mut ctr_ex_header = [0u8; 16];
        ctr_ex_header.copy_from_slice(&raw[0x130..0x140]);
        let mut sparse_meta_header = [0u8; 16];
        sparse_meta_header.copy_from_slice(&raw[0x158..0x168]);
        Self {
            index,
            version: read_u16_le(&raw, 0x00),
            fs_type: raw[0x02],
            hash_type: raw[0x03],
            encryption_type: raw[0x04],
            upper_iv_raw,
            raw,
            indirect_offset: read_u64_le(&raw, 0x100),
            indirect_size: read_u64_le(&raw, 0x108),
            indirect_header,
            ctr_ex_offset: read_u64_le(&raw, 0x120),
            ctr_ex_size: read_u64_le(&raw, 0x128),
            ctr_ex_header,
            sparse_meta_offset: read_u64_le(&raw, 0x148),
            sparse_meta_size: read_u64_le(&raw, 0x150),
            sparse_meta_header,
            sparse_physical_offset: read_u64_le(&raw, 0x168),
            sparse_generation: read_u16_le(&raw, 0x170),
        }
    }

    pub fn generation(&self) -> u32 {
        read_u32_le(&self.upper_iv_raw, 0)
    }

    pub fn secure_value(&self) -> u32 {
        read_u32_le(&self.upper_iv_raw, 4)
    }

    pub fn is_bktr(&self) -> bool {
        (self.encryption_type == 4 || self.encryption_type == 6) && self.indirect_size > 0
    }

    pub fn is_sparse(&self) -> bool {
        self.sparse_meta_size > 0 && &self.sparse_meta_header[0..4] == b"BKTR"
    }

    pub fn hierarchical_sha256_pfs0_region(&self) -> Option<(u64, u64)> {
        if self.hash_type != 2 {
            return None;
        }
        // Layer 1 offset/size at FsHeader+0x08 + 0x38 = 0x40
        let off = read_i64_le(&self.raw, 0x40).max(0) as u64;
        let sz = read_i64_le(&self.raw, 0x48).max(0) as u64;
        Some((off, sz))
    }

    pub fn hierarchical_sha256_block_size(&self) -> usize {
        read_i32_le(&self.raw, 0x28).max(0x200) as usize
    }

    pub fn ivfc(&self) -> Result<IvfcHashData> {
        IvfcHashData::parse_from_fs_header(&self.raw)
    }
}

#[derive(Debug, Clone)]
pub struct NcaHeader {
    pub version: NcaFormatVersion,
    pub distribution_type: u8,
    pub content_type: NcaContentType,
    pub key_generation_1: u8,
    pub kaek_index: u8,
    pub content_size: u64,
    pub title_id: u64,
    pub content_index: u32,
    pub sdk_addon_version: u32,
    pub key_generation_2: u8,
    pub rights_id: [u8; 16],
    pub fs_entries: [NcaFsEntry; 4],
    pub fs_headers: Vec<NcaFsHeader>,
    pub encrypted_keys: [[u8; 16]; 4],
    pub raw_decrypted: [u8; NCA_HEADER_SIZE],
}

impl NcaHeader {
    pub fn key_generation(&self) -> u8 {
        self.key_generation_1.max(self.key_generation_2)
    }

    pub fn has_rights_id(&self) -> bool {
        self.rights_id.iter().any(|&b| b != 0)
    }

    pub fn decrypt_raw(raw_enc: &[u8], header_key: &[u8; 32]) -> Result<[u8; NCA_HEADER_SIZE]> {
        if raw_enc.len() < NCA_HEADER_SIZE {
            return Err(anyhow!("NCA header buffer too small: {} bytes", raw_enc.len()));
        }
        let mut buf = [0u8; NCA_HEADER_SIZE];
        buf.copy_from_slice(&raw_enc[..NCA_HEADER_SIZE]);

        // Decrypt sectors 0 and 1 first to discover NCA version magic at 0x200
        decrypt_aes_xts_sector(header_key, 0, &mut buf[0x000..0x200])?;
        decrypt_aes_xts_sector(header_key, 1, &mut buf[0x200..0x400])?;

        match &buf[0x200..0x204] {
            b"NCA3" => {
                for s in 2..6 {
                    let off = s * 0x200;
                    decrypt_aes_xts_sector(header_key, s as u64, &mut buf[off..off + 0x200])?;
                }
            }
            b"NCA2" => {
                // NCA2 encrypts each FsHeader (0x400 + i*0x200) independently with sector index 0
                for s in 2..6 {
                    let off = s * 0x200;
                    decrypt_aes_xts_sector(header_key, 0, &mut buf[off..off + 0x200])?;
                }
            }
            b"NCA0" => {
                // NCA0 keeps FsHeaders outside the 0x400 encrypted header region
            }
            other => {
                return Err(anyhow!(
                    "Invalid NCA magic after XTS decrypt (check prod.keys header_key): {:02X?}",
                    other
                ));
            }
        }
        Ok(buf)
    }

    pub fn encrypt_raw(raw_dec: &[u8; NCA_HEADER_SIZE], header_key: &[u8; 32]) -> Result<[u8; NCA_HEADER_SIZE]> {
        let mut buf = *raw_dec;
        let magic = &buf[0x200..0x204];
        match magic {
            b"NCA3" => {
                for s in 0..6 {
                    let off = s * 0x200;
                    encrypt_aes_xts_sector(header_key, s as u64, &mut buf[off..off + 0x200])?;
                }
            }
            b"NCA2" => {
                encrypt_aes_xts_sector(header_key, 0, &mut buf[0x000..0x200])?;
                encrypt_aes_xts_sector(header_key, 1, &mut buf[0x200..0x400])?;
                for s in 2..6 {
                    let off = s * 0x200;
                    encrypt_aes_xts_sector(header_key, 0, &mut buf[off..off + 0x200])?;
                }
            }
            b"NCA0" => {
                encrypt_aes_xts_sector(header_key, 0, &mut buf[0x000..0x200])?;
                encrypt_aes_xts_sector(header_key, 1, &mut buf[0x200..0x400])?;
            }
            _ => return Err(anyhow!("Cannot encrypt unknown NCA magic")),
        }
        Ok(buf)
    }

    pub fn parse_from_storage(storage: &dyn VirtualStorage, keys: &SwitchKeySet) -> Result<Self> {
        let hk = keys
            .header_key
            .as_ref()
            .ok_or_else(|| anyhow!("prod.keys missing header_key"))?;
        if storage.size() < NCA_HEADER_SIZE as u64 {
            return Err(anyhow!("NCA too small: {} bytes", storage.size()));
        }
        let enc = storage.read_vec(0, NCA_HEADER_SIZE)?;
        let dec = Self::decrypt_raw(&enc, hk)?;
        Self::parse_decrypted(dec)
    }

    pub fn parse_decrypted(dec: [u8; NCA_HEADER_SIZE]) -> Result<Self> {
        let version = match &dec[0x200..0x204] {
            b"NCA3" => NcaFormatVersion::Nca3,
            b"NCA2" => NcaFormatVersion::Nca2,
            b"NCA0" => NcaFormatVersion::Nca0,
            _ => return Err(anyhow!("Invalid decrypted NCA header magic")),
        };
        let mut rights_id = [0u8; 16];
        rights_id.copy_from_slice(&dec[0x230..0x240]);

        let fs_entries: [NcaFsEntry; 4] = std::array::from_fn(|i| {
            let o = 0x240 + i * 16;
            NcaFsEntry {
                start_sector: read_u32_le(&dec, o),
                end_sector: read_u32_le(&dec, o + 4),
            }
        });
        let mut encrypted_keys = [[0u8; 16]; 4];
        for i in 0..4 {
            let o = 0x300 + i * 16;
            encrypted_keys[i].copy_from_slice(&dec[o..o + 16]);
        }
        let mut fs_headers = Vec::new();
        for i in 0..4 {
            if fs_entries[i].exists() {
                let off = 0x400 + i * 0x200;
                fs_headers.push(NcaFsHeader::parse(i, &dec[off..off + 0x200]));
            }
        }
        Ok(Self {
            version,
            distribution_type: dec[0x204],
            content_type: NcaContentType::from_u8(dec[0x205]),
            key_generation_1: dec[0x206],
            kaek_index: dec[0x207],
            content_size: read_u64_le(&dec, 0x208),
            title_id: read_u64_le(&dec, 0x210),
            content_index: read_u32_le(&dec, 0x218),
            sdk_addon_version: read_u32_le(&dec, 0x21C),
            key_generation_2: dec[0x220],
            rights_id,
            fs_entries,
            fs_headers,
            encrypted_keys,
            raw_decrypted: dec,
        })
    }

    /// Resolves the 16-byte AES-128-CTR content decryption key (Slot 2) using TitleKey or KeyAreaKey.
    pub fn resolve_content_key(&self, keys: &SwitchKeySet) -> Result<[u8; 16]> {
        if self.has_rights_id() {
            let kg = self.key_generation().max(self.rights_id[15]);
            return keys
                .decrypt_title_key(&self.rights_id, kg)
                .ok_or_else(|| {
                    anyhow!(
                        "Missing titlekey for RightsId {:02X?} (keygen {kg})",
                        &self.rights_id[..8]
                    )
                });
        }
        let kaek = keys
            .key_area_key(self.kaek_index, self.key_generation())
            .ok_or_else(|| {
                anyhow!(
                    "Missing key_area_key (idx={}, keygen={})",
                    self.kaek_index,
                    self.key_generation()
                )
            })?;
        let mut out = self.encrypted_keys[2];
        aes_ecb_decrypt_block(&kaek, &mut out);
        Ok(out)
    }

    /// Updates `raw_decrypted` FsHeader hash table (`0x280..0x300`) for section `idx`.
    pub fn refresh_fs_header_hash(&mut self, idx: usize) {
        if idx >= 4 {
            return;
        }
        let off = 0x400 + idx * 0x200;
        let digest: [u8; 32] = Sha256::digest(&self.raw_decrypted[off..off + 0x200]).into();
        let h_off = 0x280 + idx * 0x20;
        self.raw_decrypted[h_off..h_off + 0x20].copy_from_slice(&digest);
    }

    /// Strips RightsId and re-wraps content key using StandardCrypto KeyAreaKey.
    pub fn convert_to_standard_crypto(
        &mut self,
        plain_content_key: &[u8; 16],
        keys: &SwitchKeySet,
        target_keygen: Option<u8>,
    ) -> Result<()> {
        let kg = target_keygen.unwrap_or_else(|| self.key_generation());
        let kaek = keys
            .key_area_key(self.kaek_index, kg)
            .ok_or_else(|| anyhow!("Missing key_area_key for target keygen {kg}"))?;
        let mut enc_key = *plain_content_key;
        aes_ecb_encrypt_block(&kaek, &mut enc_key);
        self.raw_decrypted[0x230..0x240].fill(0);
        self.rights_id = [0u8; 16];
        // Fill key area slots 0..3
        for s in 0..4 {
            let o = 0x300 + s * 16;
            self.raw_decrypted[o..o + 16].copy_from_slice(&enc_key);
            self.encrypted_keys[s] = enc_key;
        }
        // Apply key_generation encoding
        if kg <= 2 {
            self.raw_decrypted[0x206] = kg;
            self.raw_decrypted[0x220] = 0;
            self.key_generation_1 = kg;
            self.key_generation_2 = 0;
        } else {
            self.raw_decrypted[0x206] = 2;
            self.raw_decrypted[0x220] = kg;
            self.key_generation_1 = 2;
            self.key_generation_2 = kg;
        }
        Ok(())
    }
}

pub struct OpenedNca {
    pub header: NcaHeader,
    pub storage: Arc<dyn VirtualStorage>,
    pub content_key: Option<[u8; 16]>,
}

impl OpenedNca {
    pub fn open(storage: Arc<dyn VirtualStorage>, keys: &SwitchKeySet) -> Result<Self> {
        let header = NcaHeader::parse_from_storage(storage.as_ref(), keys)?;
        let content_key = header.resolve_content_key(keys).ok();
        Ok(Self {
            header,
            storage,
            content_key,
        })
    }

    pub fn fs_header(&self, index: usize) -> Option<&NcaFsHeader> {
        self.header.fs_headers.iter().find(|h| h.index == index)
    }

    /// Opens decrypted raw section storage (without stripping IVFC/HierarchicalSha256 wrapper).
    pub fn open_raw_section(
        &self,
        index: usize,
        base_nca: Option<&OpenedNca>,
    ) -> Result<Arc<dyn VirtualStorage>> {
        if index >= 4 || !self.header.fs_entries[index].exists() {
            return Err(anyhow!("NCA section {index} does not exist"));
        }
        let fs_entry = &self.header.fs_entries[index];
        let fs_hdr = self
            .fs_header(index)
            .ok_or_else(|| anyhow!("Missing FsHeader for section {index}"))?;
        let start = fs_entry.start_offset();
        let size = fs_entry.size();
        let raw_sub: Arc<dyn VirtualStorage> = Arc::new(SubStorage::new(self.storage.clone(), start, size));

        // Handle Sparse wrapper first if present
        let physical: Arc<dyn VirtualStorage> = if fs_hdr.is_sparse() {
            let key = self
                .content_key
                .ok_or_else(|| anyhow!("Sparse NCA section requires content key"))?;
            let meta_abs = fs_hdr.sparse_physical_offset + fs_hdr.sparse_meta_offset;
            let meta_enc = Arc::new(SubStorage::new(self.storage.clone(), meta_abs, fs_hdr.sparse_meta_size));
            let mut upper = [0u8; 8];
            let sec_val = fs_hdr.secure_value();
            let gen_shifted = (fs_hdr.sparse_generation as u32) << 16;
            upper[0..4].copy_from_slice(&gen_shifted.to_le_bytes());
            upper[4..8].copy_from_slice(&sec_val.to_le_bytes());
            let meta_dec = AesCtrStorage::new(meta_enc, key, upper, meta_abs);
            let ind = IndirectStorage::from_sparse(raw_sub, &meta_dec, &fs_hdr.sparse_meta_header)?;
            Arc::new(ind)
        } else {
            raw_sub
        };

        match fs_hdr.encryption_type {
            1 => Ok(physical),
            3 | 5 => {
                let key = self
                    .content_key
                    .ok_or_else(|| anyhow!("Encrypted NCA section {index} requires content key"))?;
                Ok(Arc::new(AesCtrStorage::new(
                    physical,
                    key,
                    fs_hdr.upper_iv_raw,
                    start,
                )))
            }
            4 | 6 => {
                let key = self
                    .content_key
                    .ok_or_else(|| anyhow!("BKTR NCA section {index} requires content key"))?;
                // Decrypt CTR-Ex table using standard section CTR
                let ctr_plain = Arc::new(AesCtrStorage::new(
                    physical.clone(),
                    key,
                    fs_hdr.upper_iv_raw,
                    start,
                ));
                let dec_patch: Arc<dyn VirtualStorage> = if fs_hdr.ctr_ex_size > 0 && &fs_hdr.ctr_ex_header[0..4] == b"BKTR" {
                    let table_sub = SubStorage::new(ctr_plain.clone(), fs_hdr.ctr_ex_offset, fs_hdr.ctr_ex_size);
                    let ex = AesCtrExStorage::from_table(
                        physical,
                        key,
                        fs_hdr.secure_value(),
                        start,
                        &table_sub,
                        &fs_hdr.ctr_ex_header,
                    )?;
                    Arc::new(ex)
                } else {
                    ctr_plain.clone()
                };

                if fs_hdr.is_bktr() {
                    if let Some(base) = base_nca {
                        let base_sec = base.open_raw_section(index, None)?;
                        let ind_tbl = SubStorage::new(dec_patch.clone(), fs_hdr.indirect_offset, fs_hdr.indirect_size);
                        let merged = IndirectStorage::from_table(
                            base_sec,
                            dec_patch,
                            &ind_tbl,
                            &fs_hdr.indirect_header,
                        )?;
                        return Ok(Arc::new(merged));
                    }
                }
                Ok(dec_patch)
            }
            other => Err(anyhow!("Unsupported NCA encryption type: {other}")),
        }
    }

    /// Opens the logical filesystem storage inside section `index` (strips HierarchicalSha256 or IVFC layers).
    pub fn open_fs_storage(
        &self,
        index: usize,
        base_nca: Option<&OpenedNca>,
    ) -> Result<Arc<dyn VirtualStorage>> {
        let fs_hdr = self
            .fs_header(index)
            .ok_or_else(|| anyhow!("Missing FsHeader for section {index}"))?;
        let raw = self.open_raw_section(index, base_nca)?;
        match fs_hdr.hash_type {
            1 => Ok(raw),
            2 => {
                let (off, sz) = fs_hdr
                    .hierarchical_sha256_pfs0_region()
                    .ok_or_else(|| anyhow!("Invalid HierarchicalSha256 region"))?;
                Ok(Arc::new(SubStorage::new(raw, off, sz)))
            }
            3 => {
                let ivfc = fs_hdr.ivfc()?;
                let off = ivfc.data_level_offset();
                let sz = ivfc.data_level_size();
                Ok(Arc::new(SubStorage::new(raw, off, sz)))
            }
            _ => Ok(raw),
        }
    }

    pub fn open_pfs0(&self, index: usize) -> Result<(Pfs0Header, Arc<dyn VirtualStorage>)> {
        let st = self.open_fs_storage(index, None)?;
        let hdr = Pfs0Header::parse(st.as_ref())?;
        Ok((hdr, st))
    }

    pub fn open_romfs(&self, index: usize, base_nca: Option<&OpenedNca>) -> Result<RomFsReader> {
        // Fail fast if FsHeader SHA-256 does not match NCA header (guards against wrong-key/Switch 2 garbage)
        if let Some(fs_hdr) = self.fs_header(index) {
            if 0x2A0 + index * 0x20 <= self.header.raw_decrypted.len() {
                let expected_h =
                    &self.header.raw_decrypted[0x280 + index * 0x20..0x2A0 + index * 0x20];
                let got_h: [u8; 32] = Sha256::digest(&fs_hdr.raw).into();
                if expected_h != got_h {
                    return Err(anyhow!("NCA section {index} FsHeader SHA-256 mismatch"));
                }
            }
        }
        let st = self.open_fs_storage(index, base_nca)?;
        RomFsReader::open(st)
    }

    /// Reads CNMT from a Meta NCA.
    pub fn read_cnmt(&self) -> Result<CnmtFile> {
        let (pfs0, st) = self.open_pfs0(0)?;
        let entry = pfs0
            .entries
            .iter()
            .find(|e| e.name.to_ascii_lowercase().ends_with(".cnmt"))
            .ok_or_else(|| anyhow!("No .cnmt file found in Meta NCA"))?;
        let data = pfs0.open_entry(st, entry).read_vec(0, entry.size as usize)?;
        CnmtFile::parse(&data)
    }

    /// Reads `control.nacp` and primary icon JPEG from a Control NCA (supports Russian priority and `/Acd_1/`).
    pub fn read_control_data(&self) -> Result<(NacpInfo, Option<Vec<u8>>)> {
        self.read_control_data_lang("en")
    }

    pub fn read_control_data_lang(&self, prefer_lang: &str) -> Result<(NacpInfo, Option<Vec<u8>>)> {
        let (nacp, icon, _) = self.read_control_data_lang_with_extra(prefer_lang)?;
        Ok((nacp, icon))
    }

    /// Reads `control.nacp`, preferred icon JPEG, and raw NACP bytes with a single RomFS listing pass.
    pub fn read_control_data_lang_with_extra(
        &self,
        prefer_lang: &str,
    ) -> Result<(NacpInfo, Option<Vec<u8>>, Vec<u8>)> {
        let romfs = self.open_romfs(0, None)?;
        let files = romfs.list_files()?;
        let nacp_entry = files
            .iter()
            .find(|f| f.path.eq_ignore_ascii_case("control.nacp"))
            .or_else(|| {
                files
                    .iter()
                    .find(|f| f.path.eq_ignore_ascii_case("Acd_1/control.nacp"))
            })
            .ok_or_else(|| anyhow!("control.nacp not found in Control NCA RomFS"))?;
        if nacp_entry.size > 1024 * 1024 {
            return Err(anyhow!("control.nacp exceeds 1 MiB safety limit: {}", nacp_entry.size));
        }
        let nacp_bytes = romfs.open_file(nacp_entry).read_vec(0, nacp_entry.size as usize)?;
        let nacp = NacpInfo::parse(&nacp_bytes)?;
        let find_icon = |name: &str| {
            let low = name.to_ascii_lowercase();
            files.iter().find(|f| {
                let pl = f.path.to_ascii_lowercase();
                pl == low || pl.ends_with(&format!("/{low}"))
            })
        };
        let icon_file = (if prefer_lang == "ru" { find_icon("icon_Russian.dat") } else { None })
            .or_else(|| find_icon("icon_AmericanEnglish.dat"))
            .or_else(|| find_icon("icon_BritishEnglish.dat"))
            .or_else(|| files.iter().find(|f| {
                let pl = f.path.to_ascii_lowercase();
                let fn_part = pl.rsplit('/').next().unwrap_or(&pl);
                fn_part.starts_with("icon_") && fn_part.ends_with(".dat")
            }));
        let icon = if let Some(inf) = icon_file {
            if inf.size <= 4 * 1024 * 1024 {
                romfs.open_file(inf).read_vec(0, inf.size as usize).ok()
            } else {
                None
            }
        } else {
            None
        };
        Ok((nacp, icon, nacp_bytes))
    }

    /// Performs integrity verification of FS header hashes and section master hashes.
    pub fn verify_integrity(&self) -> Result<(bool, Vec<String>)> {
        let mut issues = Vec::new();
        for fs_hdr in &self.header.fs_headers {
            let expected_h = &self.header.raw_decrypted[0x280 + fs_hdr.index * 0x20..0x2A0 + fs_hdr.index * 0x20];
            let got_h: [u8; 32] = Sha256::digest(&fs_hdr.raw).into();
            if expected_h != got_h {
                issues.push(format!("Section {} FsHeader SHA-256 mismatch", fs_hdr.index));
                continue;
            }
            if self.content_key.is_none() && fs_hdr.encryption_type != 1 {
                issues.push(format!("Section {} skipped (missing title/area key)", fs_hdr.index));
                continue;
            }
            if fs_hdr.hash_type == 2 {
                match self.open_raw_section(fs_hdr.index, None) {
                    Ok(raw) => {
                        if !crate::hac::ivfc::verify_hierarchical_sha256(raw.as_ref(), &fs_hdr.raw).unwrap_or(false) {
                            issues.push(format!("Section {} HierarchicalSha256 verification failed", fs_hdr.index));
                        }
                    }
                    Err(e) => issues.push(format!("Section {} open error: {e}", fs_hdr.index)),
                }
            } else if fs_hdr.hash_type == 3 && !fs_hdr.is_bktr() {
                match (self.open_raw_section(fs_hdr.index, None), fs_hdr.ivfc()) {
                    (Ok(raw), Ok(ivfc)) => {
                        if !crate::hac::ivfc::verify_ivfc_full(raw.as_ref(), &ivfc).unwrap_or(false) {
                            issues.push(format!("Section {} IVFC full hash chain mismatch", fs_hdr.index));
                        }
                    }
                    (Err(e), _) => issues.push(format!("Section {} open error: {e}", fs_hdr.index)),
                    (_, Err(e)) => issues.push(format!("Section {} invalid IVFC header: {e}", fs_hdr.index)),
                }
            }
        }
        Ok((issues.is_empty(), issues))
    }

    /// Re-encrypts header only for fast in-memory metadata checks.
    pub fn build_mock_decrypted(content_type: NcaContentType, title_id: u64, sections: Vec<(NcaFsHeader, Vec<u8>)>) -> (NcaHeader, Arc<dyn VirtualStorage>) {
        let mut raw = [0u8; NCA_HEADER_SIZE];
        raw[0x200..0x204].copy_from_slice(b"NCA3");
        raw[0x205] = content_type as u8;
        raw[0x210..0x218].copy_from_slice(&title_id.to_le_bytes());
        let mut body = Vec::new();
        let mut cur_sector = (NCA_HEADER_SIZE / 0x200) as u32;
        for (idx, (mut fs_hdr, data)) in sections.into_iter().enumerate().take(4) {
            let padded_len = crate::hac::align_up(data.len() as u64, 0x200) as usize;
            let end_sector = cur_sector + (padded_len / 0x200) as u32;
            let o = 0x240 + idx * 16;
            raw[o..o + 4].copy_from_slice(&cur_sector.to_le_bytes());
            raw[o + 4..o + 8].copy_from_slice(&end_sector.to_le_bytes());
            fs_hdr.index = idx;
            let fh_off = 0x400 + idx * 0x200;
            raw[fh_off..fh_off + 0x200].copy_from_slice(&fs_hdr.raw);
            let h: [u8; 32] = Sha256::digest(&fs_hdr.raw).into();
            raw[0x280 + idx * 0x20..0x2A0 + idx * 0x20].copy_from_slice(&h);
            body.extend_from_slice(&data);
            body.resize(body.len() + padded_len - data.len(), 0);
            cur_sector = end_sector;
        }
        let total = NCA_HEADER_SIZE + body.len();
        raw[0x208..0x210].copy_from_slice(&(total as u64).to_le_bytes());
        let mut full = Vec::with_capacity(total);
        full.extend_from_slice(&raw);
        full.extend_from_slice(&body);
        let header = NcaHeader::parse_decrypted(raw).unwrap();
        (header, Arc::new(MemoryStorage::new(full)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nca_header_encrypt_decrypt_v2_v3() {
        let hk = [0x5Au8; 32];
        for magic in [b"NCA3", b"NCA2"] {
            let mut dec = [0u8; NCA_HEADER_SIZE];
            dec[0x200..0x204].copy_from_slice(magic);
            dec[0x205] = 2; // Control
            dec[0x210..0x218].copy_from_slice(&0x0100_ABCD_EF01_0000u64.to_le_bytes());
            dec[0x400..0x404].copy_from_slice(&[2, 0, 0, 3]);
            let enc = NcaHeader::encrypt_raw(&dec, &hk).unwrap();
            assert_ne!(&enc[0x200..0x204], magic);
            let back = NcaHeader::decrypt_raw(&enc, &hk).unwrap();
            assert_eq!(back, dec);
        }
    }
}
