//! Nintendo Process Descriptor Metadata (NPDM) parser, TitleID patcher, and Switch 2 normalizer.
use anyhow::{anyhow, Result};

use crate::hac::{read_u32_le, read_u64_le};

#[derive(Debug, Clone)]
pub struct NpdmInfo {
    pub name: String,
    pub aci0_offset: usize,
    pub aci0_size: usize,
    pub acid_offset: usize,
    pub acid_size: usize,
    pub title_id: u64,
    pub is_switch2_rsa3072: bool,
}

impl NpdmInfo {
    pub fn parse(data: &[u8]) -> Result<Self> {
        if data.len() < 0x80 || &data[0..4] != b"META" {
            return Err(anyhow!("Invalid NPDM magic or size"));
        }
        let name_end = data[0x10..0x20].iter().position(|&b| b == 0).unwrap_or(0x10);
        let name = String::from_utf8_lossy(&data[0x10..0x10 + name_end]).to_string();
        let aci0_offset = read_u32_le(data, 0x70) as usize;
        let aci0_size = read_u32_le(data, 0x74) as usize;
        let acid_offset = read_u32_le(data, 0x78) as usize;
        let acid_size = read_u32_le(data, 0x7C) as usize;
        if aci0_offset + 0x18 > data.len() || acid_offset + 0x20 > data.len() {
            return Err(anyhow!("NPDM ACI0/ACID offsets out of bounds"));
        }
        let title_id = if &data[aci0_offset..aci0_offset + 4] == b"ACI0" {
            read_u64_le(data, aci0_offset + 0x10)
        } else {
            0
        };
        let is_switch2_rsa3072 = acid_offset + 0x304 <= data.len()
            && &data[acid_offset + 0x300..acid_offset + 0x304] == b"ACID";
        Ok(Self {
            name,
            aci0_offset,
            aci0_size,
            acid_offset,
            acid_size,
            title_id,
            is_switch2_rsa3072,
        })
    }
}

/// Patches Program/TitleID in both `ACI0` and `ACID` (supports both Switch 1 RSA-2048 and Switch 2 RSA-3072).
pub fn patch_npdm_title_id(data: &mut [u8], base_title_id: u64) -> Result<()> {
    let info = NpdmInfo::parse(data)?;
    if &data[info.aci0_offset..info.aci0_offset + 4] == b"ACI0" && info.aci0_offset + 0x18 <= data.len() {
        data[info.aci0_offset + 0x10..info.aci0_offset + 0x18].copy_from_slice(&base_title_id.to_le_bytes());
    }
    let acid_body = if info.is_switch2_rsa3072 {
        info.acid_offset + 0x300
    } else {
        info.acid_offset + 0x200
    };
    if acid_body + 0x20 <= data.len() && &data[acid_body..acid_body + 4] == b"ACID" {
        data[acid_body + 0x10..acid_body + 0x18].copy_from_slice(&base_title_id.to_le_bytes());
        data[acid_body + 0x18..acid_body + 0x20].copy_from_slice(&base_title_id.to_le_bytes());
    }
    Ok(())
}

/// Normalizes a Switch 2 RSA-3072 NPDM (`ACID` at +0x300) into standard NCA3 RSA-2048 (`ACID` at +0x200).
pub fn normalize_switch2_npdm_for_nca3(data: &[u8]) -> Result<Vec<u8>> {
    let info = NpdmInfo::parse(data)?;
    if !info.is_switch2_rsa3072 {
        return Ok(data.to_vec());
    }
    let acid_start = info.acid_offset;
    let body_start = acid_start + 0x300;
    let mut out = Vec::with_capacity(data.len().saturating_sub(0x100));
    // Keep META..ACID header start
    out.extend_from_slice(&data[..acid_start]);
    // Replace 0x300 RSA-3072 sig/key block with 0x200 RSA-2048 zero block
    out.extend_from_slice(&vec![0u8; 0x200]);
    out.extend_from_slice(&data[body_start..]);
    // Adjust ACID size & ACI0 offset if ACI0 comes after ACID
    let new_acid_size = info.acid_size.saturating_sub(0x100) as u32;
    out[0x7C..0x80].copy_from_slice(&new_acid_size.to_le_bytes());
    if info.aci0_offset > acid_start {
        let new_aci0_off = info.aci0_offset.saturating_sub(0x100) as u32;
        out[0x70..0x74].copy_from_slice(&new_aci0_off.to_le_bytes());
    }
    Ok(out)
}
