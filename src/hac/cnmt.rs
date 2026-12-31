//! Content Meta (CNMT) reader and builder (Application 0x80, Patch 0x81, AddOnContent 0x82).
use anyhow::{anyhow, Result};

use crate::hac::{hex_encode, read_u16_le, read_u32_le, read_u64_le};

pub const CNMT_TYPE_APPLICATION: u8 = 0x80;
pub const CNMT_TYPE_PATCH: u8 = 0x81;
pub const CNMT_TYPE_ADD_ON_CONTENT: u8 = 0x82;

pub const CONTENT_META: u8 = 0;
pub const CONTENT_PROGRAM: u8 = 1;
pub const CONTENT_DATA: u8 = 2;
pub const CONTENT_PUBLIC_DATA: u8 = 2;
pub const CONTENT_CONTROL: u8 = 3;
pub const CONTENT_HTML_DOC: u8 = 4;
pub const CONTENT_LEGAL_INFO: u8 = 5;
pub const CONTENT_DELTA: u8 = 6;

#[derive(Debug, Clone)]
pub struct CnmtContentRecord {
    pub hash: [u8; 32],
    pub nca_id: [u8; 16],
    pub size: u64, // 6-byte LE
    pub content_type: u8,
    pub id_offset: u8,
}

impl CnmtContentRecord {
    pub fn file_name(&self) -> String {
        let hex = hex_encode(&self.nca_id);
        if self.content_type == CONTENT_META {
            format!("{hex}.cnmt.nca")
        } else {
            format!("{hex}.nca")
        }
    }
}

#[derive(Debug, Clone)]
pub struct CnmtFile {
    pub title_id: u64,
    pub version: u32,
    pub meta_type: u8,
    pub attributes: u8,
    pub patch_or_app_title_id: u64,
    pub required_system_version: u32,
    pub contents: Vec<CnmtContentRecord>,
    pub raw_ext_extra: Vec<u8>,
    pub raw_tail: Vec<u8>,
    pub digest: [u8; 32],
}

impl CnmtFile {
    pub fn parse(data: &[u8]) -> Result<Self> {
        if data.len() < 0x40 {
            return Err(anyhow!("CNMT too small: {} bytes", data.len()));
        }
        let title_id = read_u64_le(data, 0x00);
        let version = read_u32_le(data, 0x08);
        let meta_type = data[0x0C];
        let ext_hdr_sz = read_u16_le(data, 0x0E) as usize;
        let content_cnt = read_u16_le(data, 0x10) as usize;
        let meta_cnt = read_u16_le(data, 0x12) as usize;
        let attributes = data[0x14];

        let mut pos = 0x20usize;
        let (mut patch_or_app, mut req_sys, mut ext_extra) = (0u64, 0u32, Vec::new());
        if pos + ext_hdr_sz <= data.len() {
            let ext = &data[pos..pos + ext_hdr_sz];
            if ext.len() >= 12 {
                patch_or_app = read_u64_le(ext, 0);
                req_sys = read_u32_le(ext, 8);
            }
            if ext.len() > 16 {
                ext_extra = ext[16..].to_vec();
            }
            pos += ext_hdr_sz;
        }

        let mut contents = Vec::with_capacity(content_cnt);
        for _ in 0..content_cnt {
            if pos + 0x38 > data.len() {
                break;
            }
            let r = &data[pos..pos + 0x38];
            let mut hash = [0u8; 32];
            hash.copy_from_slice(&r[0..32]);
            let mut nca_id = [0u8; 16];
            nca_id.copy_from_slice(&r[32..48]);
            let size = (r[48] as u64)
                | ((r[49] as u64) << 8)
                | ((r[50] as u64) << 16)
                | ((r[51] as u64) << 24)
                | ((r[52] as u64) << 32)
                | ((r[53] as u64) << 40);
            let content_type = r[54];
            let id_offset = r[55];
            contents.push(CnmtContentRecord {
                hash,
                nca_id,
                size,
                content_type,
                id_offset,
            });
            pos += 0x38;
        }

        // Preserve meta records & delta tables up to digest (last 0x20 bytes)
        let digest_pos = data.len().saturating_sub(0x20);
        let tail_start = (pos + meta_cnt * 0x10).min(digest_pos);
        let raw_tail = if pos <= digest_pos {
            data[pos..tail_start.max(pos)].to_vec()
        } else {
            Vec::new()
        };
        let mut digest = [0u8; 32];
        if data.len() >= 0x20 {
            digest.copy_from_slice(&data[digest_pos..]);
        }

        Ok(Self {
            title_id,
            version,
            meta_type,
            attributes,
            patch_or_app_title_id: patch_or_app,
            required_system_version: req_sys,
            contents,
            raw_ext_extra: ext_extra,
            raw_tail,
            digest,
        })
    }

    pub fn build(&self) -> Vec<u8> {
        let ext_sz = 16usize + self.raw_ext_extra.len();
        let mut out = Vec::with_capacity(0x20 + ext_sz + self.contents.len() * 0x38 + self.raw_tail.len() + 0x20);
        out.extend_from_slice(&self.title_id.to_le_bytes());
        out.extend_from_slice(&self.version.to_le_bytes());
        out.push(self.meta_type);
        out.push(0);
        out.extend_from_slice(&(ext_sz as u16).to_le_bytes());
        out.extend_from_slice(&(self.contents.len() as u16).to_le_bytes());
        let meta_cnt = (self.raw_tail.len() / 0x10).min(u16::MAX as usize) as u16;
        out.extend_from_slice(&meta_cnt.to_le_bytes()); // meta_cnt
        out.push(self.attributes);
        out.extend_from_slice(&[0u8; 11]);

        // Extended header
        out.extend_from_slice(&self.patch_or_app_title_id.to_le_bytes());
        out.extend_from_slice(&self.required_system_version.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&self.raw_ext_extra);

        for c in &self.contents {
            out.extend_from_slice(&c.hash);
            out.extend_from_slice(&c.nca_id);
            let sb = c.size.to_le_bytes();
            out.extend_from_slice(&sb[0..6]);
            out.push(c.content_type);
            out.push(c.id_offset);
        }
        out.extend_from_slice(&self.raw_tail);
        out.extend_from_slice(&self.digest);
        out
    }

    pub fn cap_rsv(&mut self, rsv_cap: u32) {
        if self.required_system_version > rsv_cap {
            self.required_system_version = rsv_cap;
        }
    }

    pub fn strip_delta_contents(&mut self) {
        self.contents.retain(|c| c.content_type != CONTENT_DELTA);
    }

    pub fn xml_filename(&self) -> String {
        let kind = match self.meta_type {
            CNMT_TYPE_APPLICATION => "Application",
            CNMT_TYPE_PATCH => "Patch",
            CNMT_TYPE_ADD_ON_CONTENT => "AddOnContent",
            _ => "ContentMeta",
        };
        format!("{kind}_{:016x}.cnmt", self.title_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cnmt_build_parse_roundtrip() {
        let cnmt = CnmtFile {
            title_id: 0x0100_1234_5678_0000,
            version: 65536,
            meta_type: CNMT_TYPE_APPLICATION,
            attributes: 0,
            patch_or_app_title_id: 0x0100_1234_5678_0800,
            required_system_version: 268435656,
            contents: vec![CnmtContentRecord {
                hash: [0x11; 32],
                nca_id: [0x22; 16],
                size: 0x123456,
                content_type: CONTENT_PROGRAM,
                id_offset: 0,
            }],
            raw_ext_extra: Vec::new(),
            raw_tail: Vec::new(),
            digest: [0xAA; 32],
        };
        let raw = cnmt.build();
        let parsed = CnmtFile::parse(&raw).unwrap();
        assert_eq!(parsed.title_id, 0x0100_1234_5678_0000);
        assert_eq!(parsed.version, 65536);
        assert_eq!(parsed.contents.len(), 1);
        assert_eq!(parsed.contents[0].size, 0x123456);
        assert_eq!(parsed.digest, [0xAA; 32]);
    }
}
