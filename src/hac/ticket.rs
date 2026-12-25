//! Horizon Ticket (`.tik`) parser, harvester, TitleKey extractor, and common `.tik`/`.cert` synthesizer.
use anyhow::{anyhow, Result};

use crate::hac::{hex_encode, read_u32_le};

#[derive(Debug, Clone)]
pub struct TicketInfo {
    pub sig_type: u32,
    pub body_offset: usize,
    pub title_key_block: [u8; 16],
    pub title_key_type: u8, // 0 = common, 1 = personalized
    pub key_generation: u8,
    pub rights_id: [u8; 16],
}

impl TicketInfo {
    pub fn parse(data: &[u8]) -> Result<Self> {
        if data.len() < 0x180 {
            return Err(anyhow!("Ticket too small: {} bytes", data.len()));
        }
        let sig_type = read_u32_le(data, 0);
        let body_offset = match sig_type {
            0x010000 | 0x010003 => 0x240,
            0x010001 | 0x010004 => 0x140,
            0x010002 | 0x010005 => 0x80,
            _ => return Err(anyhow!("Unknown ticket signature type: 0x{sig_type:06X}")),
        };
        if body_offset + 0x170 > data.len() {
            return Err(anyhow!("Ticket body truncated"));
        }
        let body = &data[body_offset..];
        let mut title_key_block = [0u8; 16];
        title_key_block.copy_from_slice(&body[0x40..0x50]);
        let title_key_type = body[0x141];
        let mut key_generation = body[0x145];
        let mut rights_id = [0u8; 16];
        rights_id.copy_from_slice(&body[0x160..0x170]);
        if key_generation == 0 && rights_id[15] != 0 {
            key_generation = rights_id[15];
        }
        Ok(Self {
            sig_type,
            body_offset,
            title_key_block,
            title_key_type,
            key_generation,
            rights_id,
        })
    }

    pub fn filename_base(&self) -> String {
        hex_encode(&self.rights_id)
    }
}

/// Builds a minimal unsigned common ticket (RSA-2048 placeholder) for Standard/RightsId NSP packing.
pub fn build_common_ticket(rights_id: [u8; 16], encrypted_title_key: [u8; 16], key_generation: u8) -> Vec<u8> {
    let mut out = vec![0u8; 0x2C0];
    // RSA-2048 SHA-256 sig type
    out[0..4].copy_from_slice(&0x0001_0004u32.to_le_bytes());
    let body = &mut out[0x140..];
    let issuer = b"Root-CA00000003-XS00000020";
    body[0..issuer.len()].copy_from_slice(issuer);
    body[0x40..0x50].copy_from_slice(&encrypted_title_key);
    body[0x140] = 2; // format version
    body[0x141] = 0; // common ticket
    body[0x145] = key_generation;
    body[0x160..0x170].copy_from_slice(&rights_id);
    out
}

/// Builds a minimal standard `.cert` placeholder matching the ticket issuer.
pub fn build_common_cert() -> Vec<u8> {
    vec![0u8; 0x700]
}

/// Harvests all `.tik` entries from a container into a cloned `SwitchKeySet` so encrypted NCAs
/// open cleanly even when `title.keys` is incomplete.
pub fn harvest_tickets_into_keys(
    entries: &[(String, std::sync::Arc<dyn crate::hac::storage::VirtualStorage>)],
    base_keys: &crate::hac::keys::SwitchKeySet,
) -> crate::hac::keys::SwitchKeySet {
    let mut keys = base_keys.clone();
    for (name, st) in entries {
        if !name.to_ascii_lowercase().ends_with(".tik") {
            continue;
        }
        let len = st.size().min(0x1000) as usize;
        if let Ok(raw) = st.read_vec(0, len) {
            if let Ok(tik) = TicketInfo::parse(&raw) {
                if tik.rights_id.iter().any(|&b| b != 0) && tik.title_key_block.iter().any(|&b| b != 0) {
                    keys.add_title_key(tik.rights_id, tik.title_key_block);
                }
            }
        }
    }
    keys
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use crate::hac::keys::SwitchKeySet;
    use crate::hac::storage::MemoryStorage;

    #[test]
    fn harvest_tickets_populates_title_keys() {
        let rid = [0x11u8; 16];
        let tk = [0x22u8; 16];
        let raw = build_common_ticket(rid, tk, 10);
        let entries = vec![("0100.tik".to_string(), Arc::new(MemoryStorage::new(raw)) as Arc<dyn crate::hac::storage::VirtualStorage>)];
        let base = SwitchKeySet::default();
        let harvested = harvest_tickets_into_keys(&entries, &base);
        assert_eq!(harvested.title_keys.get(&rid), Some(&tk));
    }
}
