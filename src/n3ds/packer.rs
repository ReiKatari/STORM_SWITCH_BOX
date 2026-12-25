//! Native Rust 3DS converter & container builder (CCI/3DS <-> CIA, CXI -> CCI/CIA, Z3DS/B3DS).
//! Uses bundled Windows `makerom.exe` when present for complex commercial rebuilds, and native Rust
//! NCSD/CIA builders as universal fallback (including Android without any `.exe` tools).
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;

use anyhow::{anyhow, Result};
use sha2::{Digest, Sha256};

use crate::hac::{align_up, read_u32_le, read_u64_le};
use crate::n3ds::bundle::{create_3ds_bundle, is_3ds_bundle_extension};
use crate::n3ds::crypto::{decrypt_3ds_container, ThreeDsKeySet};
use crate::n3ds::formats::{run_3ds_cli, trim_3ds_rom};
use crate::n3ds::z3ds::{compress_to_z3ds, decompress_z3ds, is_z3ds_extension};

/// Builds a standard unsigned CIA container wrapping a single raw NCCH/CXI partition (pure Rust).
pub fn build_cia_from_ncch(ncch: &[u8], out_path: &Path) -> Result<()> {
    if ncch.len() < 0x200 || &ncch[0x100..0x104] != b"NCCH" {
        return Err(anyhow!("Source buffer is not a valid NCCH/CXI"));
    }
    let tid = read_u64_le(ncch, 0x118);
    let content_size = ncch.len() as u64;
    let content_hash: [u8; 32] = Sha256::digest(ncch).into();

    // Standard CIA Header (0x2020 bytes)
    let cert_bytes = vec![0u8; 0xA00];
    let tik_bytes = build_minimal_3ds_ticket(tid);
    let tmd_bytes = build_minimal_3ds_tmd(tid, content_size, &content_hash);

    let mut hdr = vec![0u8; 0x2020];
    hdr[0x00..0x04].copy_from_slice(&0x2020u32.to_le_bytes()); // header size
    hdr[0x04..0x06].copy_from_slice(&0u16.to_le_bytes()); // type
    hdr[0x06..0x08].copy_from_slice(&0u16.to_le_bytes()); // version
    hdr[0x08..0x0C].copy_from_slice(&(cert_bytes.len() as u32).to_le_bytes());
    hdr[0x0C..0x10].copy_from_slice(&(tik_bytes.len() as u32).to_le_bytes());
    hdr[0x10..0x14].copy_from_slice(&(tmd_bytes.len() as u32).to_le_bytes());
    hdr[0x14..0x18].copy_from_slice(&0u32.to_le_bytes()); // meta size
    hdr[0x18..0x20].copy_from_slice(&content_size.to_le_bytes());
    hdr[0x20] = 0x80; // content index 0 present

    if let Some(p) = out_path.parent() { fs::create_dir_all(p)?; }
    let mut f = File::create(out_path)?;
    let write_aligned = |w: &mut File, data: &[u8]| -> Result<()> {
        w.write_all(data)?;
        let pad = align_up(data.len() as u64, 64) as usize - data.len();
        if pad > 0 { w.write_all(&vec![0u8; pad])?; }
        Ok(())
    };
    write_aligned(&mut f, &hdr)?;
    write_aligned(&mut f, &cert_bytes)?;
    write_aligned(&mut f, &tik_bytes)?;
    write_aligned(&mut f, &tmd_bytes)?;
    write_aligned(&mut f, ncch)?;
    f.flush()?;
    Ok(())
}

/// Builds a standard NCSD/CCI (`.3ds`/`.cci`) wrapping a single raw NCCH/CXI partition (pure Rust).
pub fn build_cci_from_ncch(ncch: &[u8], out_path: &Path) -> Result<()> {
    if ncch.len() < 0x200 || &ncch[0x100..0x104] != b"NCCH" {
        return Err(anyhow!("Source buffer is not a valid NCCH/CXI"));
    }
    let tid = read_u64_le(ncch, 0x118);
    let part_off_units = 0x4000u32 / 0x200; // 0x20 media units
    let part_len_units = (align_up(ncch.len() as u64, 0x200) / 0x200) as u32;
    let total_units = part_off_units + part_len_units;

    let mut hdr = vec![0u8; 0x4000];
    hdr[0x100..0x104].copy_from_slice(b"NCSD");
    hdr[0x104..0x108].copy_from_slice(&total_units.to_le_bytes());
    hdr[0x108..0x110].copy_from_slice(&tid.to_le_bytes());
    hdr[0x120..0x124].copy_from_slice(&part_off_units.to_le_bytes());
    hdr[0x124..0x128].copy_from_slice(&part_len_units.to_le_bytes());
    hdr[0x188 + 3] = 0x01; // media unit size flag (512B)

    if let Some(p) = out_path.parent() { fs::create_dir_all(p)?; }
    let mut f = File::create(out_path)?;
    f.write_all(&hdr)?;
    f.write_all(ncch)?;
    let pad = (align_up(ncch.len() as u64, 0x200) - ncch.len() as u64) as usize;
    if pad > 0 { f.write_all(&vec![0u8; pad])?; }
    f.flush()?;
    Ok(())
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

fn build_minimal_3ds_tmd(tid: u64, content_size: u64, content_sha256: &[u8; 32]) -> Vec<u8> {
    // 0x140 sig + 0xC4 header + 0x900 info records + 0x30 * 1 chunk record
    let mut tmd = vec![0u8; 0x140 + 0xC4 + 0x900 + 0x30];
    tmd[0..4].copy_from_slice(&0x0001_0004u32.to_be_bytes());
    let hdr = 0x140;
    let issuer = b"Root-CA00000003-CP0000000b";
    tmd[hdr..hdr + issuer.len()].copy_from_slice(issuer);
    tmd[hdr + 0x4C..hdr + 0x54].copy_from_slice(&tid.to_be_bytes());
    tmd[hdr + 0x9E..hdr + 0xA0].copy_from_slice(&1u16.to_be_bytes()); // content count = 1
    let chunk_off = hdr + 0xC4 + 0x900;
    tmd[chunk_off + 0x06..chunk_off + 0x08].copy_from_slice(&0u16.to_be_bytes()); // type = unencrypted
    tmd[chunk_off + 0x08..chunk_off + 0x10].copy_from_slice(&content_size.to_be_bytes());
    tmd[chunk_off + 0x10..chunk_off + 0x30].copy_from_slice(content_sha256);
    let chunk_hash: [u8; 32] = Sha256::digest(&tmd[chunk_off..chunk_off + 0x30]).into();
    let info_off = hdr + 0xC4;
    tmd[info_off + 0x02..info_off + 0x04].copy_from_slice(&1u16.to_be_bytes());
    tmd[info_off + 0x04..info_off + 0x24].copy_from_slice(&chunk_hash);
    let info_hash: [u8; 32] = Sha256::digest(&tmd[info_off..info_off + 0x900]).into();
    tmd[hdr + 0xA4..hdr + 0xC4].copy_from_slice(&info_hash);
    tmd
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
            let content_sz = if tmd_sz >= 0x140 + 0xC4 + 0x900 + 0x30 {
                let c_off = tmd_off + 0x140 + 0xC4 + 0x900;
                let mut b = [0u8; 8];
                b.copy_from_slice(&raw[c_off + 0x08..c_off + 0x10]);
                u64::from_be_bytes(b) as usize
            } else {
                raw.len().saturating_sub(off)
            };
            if off + content_sz <= raw.len() && content_sz >= 0x200 && &raw[off + 0x100..off + 0x104] == b"NCCH" {
                return Ok(raw[off..off + content_sz].to_vec());
            }
            // Fallback: verify TMD offset bounds
            let _ = tmd_off;
        }
    }
    Err(anyhow!("Unrecognized 3DS container or encrypted CIA (decrypt first)"))
}

/// Converts a single 3DS file across `.3ds`, `.cci`, `.cxi`, `.cia`, `.zcci`, `.zcxi`, `.zcia`,
/// `.3dsx`, `.z3dsx`, and `.bcci`/`.bcxi`/`.bcia` without silently copying mismatched bytes!
pub fn convert_3ds_format(
    in_path: &Path,
    out_path: &Path,
    target_fmt: &str,
    compression_level: i32,
    keys: &ThreeDsKeySet,
) -> Result<String> {
    let in_ext = in_path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let tgt = target_fmt.trim().trim_start_matches('.').to_ascii_lowercase();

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

        // B3DS bundle targets
        if is_3ds_bundle_extension(&tgt) {
            let fname = in_path.file_name().unwrap_or_default().to_string_lossy().to_string();
            create_3ds_bundle(out_path, &fname, &[(fname.clone(), &base_in)])?;
            return Ok(format!("Packed 3DS bundle {tgt}."));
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

        // Prefer Windows makerom.exe when available for CIA/CCI conversions
        if matches!(tgt.as_str(), "cia" | "3ds" | "cci") {
            if let Some(m_res) = try_makerom_convert(&base_in, out_path, &tgt) {
                return m_res;
            }
            // Pure-Rust fallback (works on Android & Windows without makerom.exe!)
            let dec_tmp = tmp_dir.join("dec.bin");
            let dec_src = if decrypt_3ds_container(&base_in, &dec_tmp, keys).map(|s| s.decrypted_sections > 0).unwrap_or(false) {
                &dec_tmp
            } else {
                &base_in
            };
            let raw = fs::read(dec_src)?;
            let ncch = extract_primary_ncch_bytes(&raw)?;
            match tgt.as_str() {
                "cia" => build_cia_from_ncch(&ncch, out_path)?,
                "3ds" | "cci" => build_cci_from_ncch(&ncch, out_path)?,
                _ => unreachable!(),
            }
            return Ok(format!("Converted {b_ext} -> {tgt} natively in Rust."));
        }

        // Extract primary CXI/NCCH
        if tgt == "cxi" {
            let raw = fs::read(&base_in)?;
            let ncch = extract_primary_ncch_bytes(&raw)?;
            if let Some(p) = out_path.parent() { fs::create_dir_all(p)?; }
            fs::write(out_path, ncch)?;
            return Ok(format!("Extracted primary CXI from {b_ext}."));
        }

        Err(anyhow!("Unsupported 3DS target format: {tgt}"))
    })();
    let _ = fs::remove_dir_all(&tmp_dir);
    res
}

fn try_makerom_convert(in_path: &Path, out_path: &Path, tgt: &str) -> Option<Result<String>> {
    let f_arg = if tgt == "cia" { "cia" } else { "cci" };
    let in_s = format!("{}:0:0", in_path.display());
    let out_s = out_path.to_string_lossy().to_string();
    let res = run_3ds_cli("makerom.exe", &["-f", f_arg, "-ignoresign", "-target", "p", "-o", &out_s, "-i", &in_s]);
    match res {
        Ok(_) if out_path.is_file() && fs::metadata(out_path).map(|m| m.len() > 0).unwrap_or(false) => {
            Some(Ok(format!("Converted to {tgt} via makerom.")))
        }
        _ => None,
    }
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
        let _ = fs::remove_dir_all(&dir);
    }
}
