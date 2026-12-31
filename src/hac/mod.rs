//! Native Rust reimplementation of LibHac 0.18 + NCZ + Switch 2 NUP v1.0.
//! Zero external Switch CLI dependencies (no hactoolnet, no yanu-cli, no Python nsz).

pub mod keys;
pub mod storage;
pub mod pfs0;
pub mod hfs0;
pub mod xci;
pub mod ivfc;
pub mod bktr;
pub mod romfs;
pub mod cnmt;
pub mod nacp;
pub mod npdm;
pub mod ticket;
pub mod nca;
pub mod ncz;
pub mod nup;
pub mod switch2;

pub fn align_up(value: u64, align: u64) -> u64 {
    if align == 0 {
        return value;
    }
    let rem = value % align;
    if rem == 0 { value } else { value + (align - rem) }
}

pub fn align_up_usize(value: usize, align: usize) -> usize {
    if align == 0 {
        return value;
    }
    let rem = value % align;
    if rem == 0 { value } else { value + (align - rem) }
}

pub fn read_u16_le(buf: &[u8], off: usize) -> u16 {
    buf.get(off..off.saturating_add(2))
        .and_then(|s| s.try_into().ok())
        .map(u16::from_le_bytes)
        .unwrap_or(0)
}

pub fn read_u32_le(buf: &[u8], off: usize) -> u32 {
    buf.get(off..off.saturating_add(4))
        .and_then(|s| s.try_into().ok())
        .map(u32::from_le_bytes)
        .unwrap_or(0)
}

pub fn read_u64_le(buf: &[u8], off: usize) -> u64 {
    buf.get(off..off.saturating_add(8))
        .and_then(|s| s.try_into().ok())
        .map(u64::from_le_bytes)
        .unwrap_or(0)
}

pub fn read_i32_le(buf: &[u8], off: usize) -> i32 {
    buf.get(off..off.saturating_add(4))
        .and_then(|s| s.try_into().ok())
        .map(i32::from_le_bytes)
        .unwrap_or(0)
}

pub fn read_i64_le(buf: &[u8], off: usize) -> i64 {
    buf.get(off..off.saturating_add(8))
        .and_then(|s| s.try_into().ok())
        .map(i64::from_le_bytes)
        .unwrap_or(0)
}

pub fn hex_encode(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

pub fn hex_encode_upper(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02X}"));
    }
    s
}

pub fn hex_decode(s: &str) -> Option<Vec<u8>> {
    let s = s.trim();
    if s.len() % 2 != 0 {
        return None;
    }
    let mut out = Vec::with_capacity(s.len() / 2);
    let bytes = s.as_bytes();
    for i in (0..bytes.len()).step_by(2) {
        let hi = (bytes[i] as char).to_digit(16)?;
        let lo = (bytes[i + 1] as char).to_digit(16)?;
        out.push(((hi << 4) | lo) as u8);
    }
    Some(out)
}

pub fn normalize_base_title_id(title_id: u64) -> u64 {
    title_id & 0xFFFF_FFFF_FFFF_E000
}

pub fn normalize_base_title_id_hex(hex: &str) -> String {
    let clean = hex.trim().to_ascii_uppercase();
    if clean.len() == 16 {
        if let Ok(v) = u64::from_str_radix(&clean, 16) {
            return format!("{:016X}", normalize_base_title_id(v));
        }
    }
    clean
}

pub fn format_title_id(title_id: u64) -> String {
    format!("{title_id:016X}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_readers_handle_short_buffers_without_panicking() {
        assert_eq!(read_u16_le(&[1], 0), 0);
        assert_eq!(read_u32_le(&[1, 2, 3], 0), 0);
        assert_eq!(read_u64_le(&[1, 2, 3, 4, 5, 6, 7], 0), 0);
        assert_eq!(read_u64_le(&[1, 2, 3, 4, 5, 6, 7, 8], 2), 0);
        assert_eq!(read_u64_le(&[1, 0, 0, 0, 0, 0, 0, 0], 0), 1);
    }
}
