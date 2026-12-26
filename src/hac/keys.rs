//! Switch & Switch 2 keyset derivation, auto-discovery, Nintendo AES-128-XTS, and AES-128-CTR.
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use aes::cipher::{BlockDecrypt, BlockEncrypt, KeyInit, KeyIvInit, StreamCipher, StreamCipherSeek};
use aes::Aes128;
use anyhow::{anyhow, Context, Result};
use ctr::Ctr128BE;

use crate::hac::{hex_decode, hex_encode_upper};

pub const MAX_KEY_REV: usize = 0x20;

/// Standard titlekek_source fallback (publicly documented Horizon constant).
pub const DEFAULT_TITLEKEK_SOURCE: [u8; 16] = [
    0x1E, 0xDC, 0x7B, 0x3B, 0x60, 0xE6, 0xB4, 0xD8,
    0x78, 0xB8, 0x17, 0x15, 0x98, 0x5E, 0x62, 0x9B,
];

#[derive(Clone, Default)]
pub struct SwitchKeySet {
    pub raw: HashMap<String, Vec<u8>>,
    pub header_key: Option<[u8; 32]>,
    pub master_keys: [[u8; 16]; MAX_KEY_REV],
    pub has_master_key: [bool; MAX_KEY_REV],
    pub key_area_key_application: [[u8; 16]; MAX_KEY_REV],
    pub has_kaek_app: [bool; MAX_KEY_REV],
    pub key_area_key_ocean: [[u8; 16]; MAX_KEY_REV],
    pub has_kaek_ocean: [bool; MAX_KEY_REV],
    pub key_area_key_system: [[u8; 16]; MAX_KEY_REV],
    pub has_kaek_sys: [bool; MAX_KEY_REV],
    pub titlekeks: [[u8; 16]; MAX_KEY_REV],
    pub has_titlekek: [bool; MAX_KEY_REV],
    pub title_keys: HashMap<[u8; 16], [u8; 16]>,
    pub loaded_from: Option<PathBuf>,
    pub keys_count: usize,
    pub max_key_generation: u8,
}

impl SwitchKeySet {
    pub fn is_valid(&self) -> bool {
        self.header_key.is_some()
    }

    pub fn load_from_files(prod_keys: &Path, title_keys: Option<&Path>) -> Result<Self> {
        let mut ks = Self::default();
        let text = fs::read_to_string(prod_keys)
            .with_context(|| format!("Failed to read keys file: {}", prod_keys.display()))?;
        ks.parse_key_lines(&text, false);
        ks.loaded_from = Some(prod_keys.to_path_buf());

        if let Some(tk_path) = title_keys {
            if tk_path.is_file() {
                if let Ok(tk_text) = fs::read_to_string(tk_path) {
                    ks.parse_key_lines(&tk_text, true);
                }
            }
        } else if let Some(parent) = prod_keys.parent() {
            let sibling_tk = parent.join("title.keys");
            if sibling_tk.is_file() {
                if let Ok(tk_text) = fs::read_to_string(&sibling_tk) {
                    ks.parse_key_lines(&tk_text, true);
                }
            }
        }

        ks.derive_missing_keys();
        Ok(ks)
    }

    pub fn load_from_str(prod_keys_text: &str, title_keys_text: Option<&str>) -> Self {
        let mut ks = Self::default();
        ks.parse_key_lines(prod_keys_text, false);
        if let Some(tk) = title_keys_text {
            ks.parse_key_lines(tk, true);
        }
        ks.derive_missing_keys();
        ks
    }

    fn parse_key_lines(&mut self, text: &str, is_title_keys: bool) {
        let cleaned = text.trim_start_matches('\u{feff}');
        for raw_line in cleaned.lines() {
            let line = raw_line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let key = k.trim().to_ascii_lowercase();
            let val_hex = v.trim();
            if key.is_empty() || val_hex.is_empty() {
                continue;
            }
            let Some(bytes) = hex_decode(val_hex) else {
                continue;
            };
            if is_title_keys || (key.len() == 32 && bytes.len() == 16 && key.chars().all(|c| c.is_ascii_hexdigit())) {
                if key.len() == 32 && bytes.len() == 16 {
                    if let Some(rid_vec) = hex_decode(&key) {
                        if rid_vec.len() == 16 {
                            let mut rid = [0u8; 16];
                            let mut tkey = [0u8; 16];
                            rid.copy_from_slice(&rid_vec);
                            tkey.copy_from_slice(&bytes);
                            self.title_keys.insert(rid, tkey);
                            continue;
                        }
                    }
                }
            }
            self.raw.insert(key, bytes);
        }
        self.keys_count = self.raw.len();
    }

    pub fn derive_missing_keys(&mut self) {
        // Load explicit header_key (32B)
        if let Some(hk) = self.raw.get("header_key") {
            if hk.len() == 32 {
                let mut arr = [0u8; 32];
                arr.copy_from_slice(hk);
                self.header_key = Some(arr);
            }
        }

        // Load master_key_XX
        let mut max_rev: Option<usize> = None;
        for rev in 0..MAX_KEY_REV {
            let name = format!("master_key_{rev:02x}");
            if let Some(mk) = self.raw.get(&name) {
                if mk.len() == 16 {
                    self.master_keys[rev].copy_from_slice(mk);
                    self.has_master_key[rev] = true;
                    max_rev = Some(rev);
                }
            }
            let ka = format!("key_area_key_application_{rev:02x}");
            if let Some(b) = self.raw.get(&ka) {
                if b.len() == 16 {
                    self.key_area_key_application[rev].copy_from_slice(b);
                    self.has_kaek_app[rev] = true;
                }
            }
            let ko = format!("key_area_key_ocean_{rev:02x}");
            if let Some(b) = self.raw.get(&ko) {
                if b.len() == 16 {
                    self.key_area_key_ocean[rev].copy_from_slice(b);
                    self.has_kaek_ocean[rev] = true;
                }
            }
            let ks = format!("key_area_key_system_{rev:02x}");
            if let Some(b) = self.raw.get(&ks) {
                if b.len() == 16 {
                    self.key_area_key_system[rev].copy_from_slice(b);
                    self.has_kaek_sys[rev] = true;
                }
            }
            let tk = format!("titlekek_{rev:02x}");
            if let Some(b) = self.raw.get(&tk) {
                if b.len() == 16 {
                    self.titlekeks[rev].copy_from_slice(b);
                    self.has_titlekek[rev] = true;
                }
            }
        }

        let aes_kek_gen = self.get_16("aes_kek_generation_source");
        let aes_key_gen = self.get_16("aes_key_generation_source");
        let header_kek_src = self.get_16("header_kek_source");
        let header_key_src = self.get_32("header_key_source");
        let titlekek_src = self.get_16("titlekek_source").unwrap_or(DEFAULT_TITLEKEK_SOURCE);
        let kaek_app_src = self.get_16("key_area_key_application_source");
        let kaek_ocean_src = self.get_16("key_area_key_ocean_source");
        let kaek_sys_src = self.get_16("key_area_key_system_source");

        // Derive header_key from master_key_00 if absent
        if self.header_key.is_none() && self.has_master_key[0] {
            if let (Some(kek_gen), Some(key_gen), Some(h_kek_s), Some(h_key_s)) =
                (aes_kek_gen, aes_key_gen, header_kek_src, header_key_src)
            {
                let h_kek = generate_kek(&h_kek_s, &self.master_keys[0], &kek_gen, &key_gen);
                let mut hk = [0u8; 32];
                let mut b0 = [0u8; 16];
                let mut b1 = [0u8; 16];
                b0.copy_from_slice(&h_key_s[0..16]);
                b1.copy_from_slice(&h_key_s[16..32]);
                aes_ecb_decrypt_block(&h_kek, &mut b0);
                aes_ecb_decrypt_block(&h_kek, &mut b1);
                hk[0..16].copy_from_slice(&b0);
                hk[16..32].copy_from_slice(&b1);
                self.header_key = Some(hk);
            }
        }

        // Derive per-revision KAEKs and titlekeks
        for rev in 0..MAX_KEY_REV {
            if !self.has_master_key[rev] {
                continue;
            }
            if !self.has_titlekek[rev] {
                let mut blk = titlekek_src;
                aes_ecb_decrypt_block(&self.master_keys[rev], &mut blk);
                self.titlekeks[rev] = blk;
                self.has_titlekek[rev] = true;
            }
            if let (Some(kek_gen), Some(key_gen)) = (aes_kek_gen, aes_key_gen) {
                if !self.has_kaek_app[rev] {
                    if let Some(src) = kaek_app_src {
                        self.key_area_key_application[rev] =
                            generate_kek(&src, &self.master_keys[rev], &kek_gen, &key_gen);
                        self.has_kaek_app[rev] = true;
                    }
                }
                if !self.has_kaek_ocean[rev] {
                    if let Some(src) = kaek_ocean_src {
                        self.key_area_key_ocean[rev] =
                            generate_kek(&src, &self.master_keys[rev], &kek_gen, &key_gen);
                        self.has_kaek_ocean[rev] = true;
                    }
                }
                if !self.has_kaek_sys[rev] {
                    if let Some(src) = kaek_sys_src {
                        self.key_area_key_system[rev] =
                            generate_kek(&src, &self.master_keys[rev], &kek_gen, &key_gen);
                        self.has_kaek_sys[rev] = true;
                    }
                }
            }
        }

        self.max_key_generation = max_rev.map(|r| (r + 1) as u8).unwrap_or(0);
    }

    fn get_16(&self, name: &str) -> Option<[u8; 16]> {
        let v = self.raw.get(name)?;
        if v.len() != 16 {
            return None;
        }
        let mut a = [0u8; 16];
        a.copy_from_slice(v);
        Some(a)
    }

    fn get_32(&self, name: &str) -> Option<[u8; 32]> {
        let v = self.raw.get(name)?;
        if v.len() != 32 {
            return None;
        }
        let mut a = [0u8; 32];
        a.copy_from_slice(v);
        Some(a)
    }

    pub fn key_area_key(&self, kaek_index: u8, key_gen: u8) -> Option<[u8; 16]> {
        let rev = key_gen_to_master_rev(key_gen);
        if rev >= MAX_KEY_REV {
            return None;
        }
        match kaek_index {
            0 => self.has_kaek_app[rev].then_some(self.key_area_key_application[rev]),
            1 => self.has_kaek_ocean[rev].then_some(self.key_area_key_ocean[rev]),
            2 => self.has_kaek_sys[rev].then_some(self.key_area_key_system[rev]),
            _ => None,
        }
    }

    pub fn decrypt_title_key(&self, rights_id: &[u8; 16], key_gen: u8) -> Option<[u8; 16]> {
        let enc_tk = self.title_keys.get(rights_id)?;
        let rev = key_gen_to_master_rev(key_gen);
        if rev >= MAX_KEY_REV || !self.has_titlekek[rev] {
            return None;
        }
        let mut out = *enc_tk;
        aes_ecb_decrypt_block(&self.titlekeks[rev], &mut out);
        Some(out)
    }

    pub fn add_title_key(&mut self, rights_id: [u8; 16], encrypted_title_key: [u8; 16]) {
        self.title_keys.insert(rights_id, encrypted_title_key);
    }

    pub fn title_key_count(&self) -> usize {
        self.title_keys.len()
    }

    pub fn summary(&self) -> String {
        format!(
            "header_key={}, raw_keys={}, title_keys={}, max_keygen={}",
            self.header_key.is_some(),
            self.raw.len(),
            self.title_keys.len(),
            self.max_key_generation
        )
    }

    pub fn save_clean_title_keys(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut lines = Vec::with_capacity(self.title_keys.len());
        let mut pairs: Vec<_> = self.title_keys.iter().collect();
        pairs.sort_by_key(|(k, _)| *k);
        for (rid, tk) in pairs {
            lines.push(format!("{}={}", hex_encode_upper(rid), hex_encode_upper(tk)));
        }
        fs::write(path, lines.join("\n"))?;
        Ok(())
    }
}

/// Maps Horizon `key_generation` byte (0..32) to `master_key_XX` revision index.
pub fn key_gen_to_master_rev(key_gen: u8) -> usize {
    if key_gen <= 1 {
        0
    } else {
        (key_gen - 1) as usize
    }
}

/// Horizon KEK derivation chain:
/// `kek = AES-128-ECB-Dec(master_key, aes_kek_gen)`
/// `src_kek = AES-128-ECB-Dec(kek, src)`
/// `dst = AES-128-ECB-Dec(src_kek, aes_key_gen)`
pub fn generate_kek(src: &[u8; 16], master_key: &[u8; 16], aes_kek_gen: &[u8; 16], aes_key_gen: &[u8; 16]) -> [u8; 16] {
    let mut kek = *aes_kek_gen;
    aes_ecb_decrypt_block(master_key, &mut kek);
    let mut src_kek = *src;
    aes_ecb_decrypt_block(&kek, &mut src_kek);
    let mut dst = *aes_key_gen;
    aes_ecb_decrypt_block(&src_kek, &mut dst);
    dst
}

pub fn aes_ecb_decrypt_block(key: &[u8; 16], block: &mut [u8; 16]) {
    let cipher = Aes128::new(key.into());
    cipher.decrypt_block(block.into());
}

pub fn aes_ecb_encrypt_block(key: &[u8; 16], block: &mut [u8; 16]) {
    let cipher = Aes128::new(key.into());
    cipher.encrypt_block(block.into());
}

/// Computes Nintendo AES-XTS initial tweak block for a 0x200-byte sector index.
/// Tweak input is big-endian u64 sector index placed in bytes 8..16.
fn nintendo_xts_tweak(key2: &Aes128, sector_index: u64) -> [u8; 16] {
    let mut tweak = [0u8; 16];
    tweak[8..16].copy_from_slice(&sector_index.to_be_bytes());
    key2.encrypt_block((&mut tweak).into());
    tweak
}

/// Multiplies a 128-bit tweak by x in GF(2^128) (little-endian shift, carry XOR 0x87 into byte 0).
#[inline]
fn gf128_mul_x(tweak: &mut [u8; 16]) {
    let mut carry = 0u8;
    for b in tweak.iter_mut() {
        let next_carry = (*b >> 7) & 1;
        *b = (*b << 1) | carry;
        carry = next_carry;
    }
    if carry != 0 {
        tweak[0] ^= 0x87;
    }
}

/// Decrypts a single 0x200-byte sector using Nintendo AES-128-XTS.
pub fn decrypt_aes_xts_sector(header_key: &[u8; 32], sector_index: u64, data: &mut [u8]) -> Result<()> {
    if data.len() % 16 != 0 {
        return Err(anyhow!("AES-XTS sector length must be multiple of 16, got {}", data.len()));
    }
    let mut k1 = [0u8; 16];
    let mut k2 = [0u8; 16];
    k1.copy_from_slice(&header_key[0..16]);
    k2.copy_from_slice(&header_key[16..32]);
    let c1 = Aes128::new((&k1).into());
    let c2 = Aes128::new((&k2).into());
    let mut tweak = nintendo_xts_tweak(&c2, sector_index);
    for chunk in data.chunks_exact_mut(16) {
        let mut blk = [0u8; 16];
        for i in 0..16 {
            blk[i] = chunk[i] ^ tweak[i];
        }
        c1.decrypt_block((&mut blk).into());
        for i in 0..16 {
            chunk[i] = blk[i] ^ tweak[i];
        }
        gf128_mul_x(&mut tweak);
    }
    Ok(())
}

/// Encrypts a single 0x200-byte sector using Nintendo AES-128-XTS.
pub fn encrypt_aes_xts_sector(header_key: &[u8; 32], sector_index: u64, data: &mut [u8]) -> Result<()> {
    if data.len() % 16 != 0 {
        return Err(anyhow!("AES-XTS sector length must be multiple of 16, got {}", data.len()));
    }
    let mut k1 = [0u8; 16];
    let mut k2 = [0u8; 16];
    k1.copy_from_slice(&header_key[0..16]);
    k2.copy_from_slice(&header_key[16..32]);
    let c1 = Aes128::new((&k1).into());
    let c2 = Aes128::new((&k2).into());
    let mut tweak = nintendo_xts_tweak(&c2, sector_index);
    for chunk in data.chunks_exact_mut(16) {
        let mut blk = [0u8; 16];
        for i in 0..16 {
            blk[i] = chunk[i] ^ tweak[i];
        }
        c1.encrypt_block((&mut blk).into());
        for i in 0..16 {
            chunk[i] = blk[i] ^ tweak[i];
        }
        gf128_mul_x(&mut tweak);
    }
    Ok(())
}

/// Builds the 16-byte AES-128-CTR IV for a Nintendo NCA section.
/// `upper_iv` is the 8 bytes from `FsHeader[0x140..0x148]` (reversed into IV[0..8]).
/// `abs_nca_offset` is the absolute byte offset within the NCA file.
pub fn build_section_ctr_iv(upper_iv_raw: &[u8; 8], abs_nca_offset: u64) -> [u8; 16] {
    let mut iv = [0u8; 16];
    for i in 0..8 {
        iv[i] = upper_iv_raw[7 - i];
    }
    let ctr_low = abs_nca_offset >> 4;
    iv[8..16].copy_from_slice(&ctr_low.to_be_bytes());
    iv
}

/// Transforms bytes in-place with AES-128-CTR given a base 16-byte IV and byte offset within the stream.
/// Handles unaligned starts cleanly by seeking to `(offset & !0xF)` and discarding leading pad bytes.
pub fn apply_aes_ctr_at(key: &[u8; 16], base_iv: &[u8; 16], abs_offset: u64, data: &mut [u8]) {
    if data.is_empty() {
        return;
    }
    let block_offset = abs_offset >> 4;
    let skip = (abs_offset & 0xF) as usize;
    let mut iv = *base_iv;
    // Update low 64-bit big-endian counter with block_offset
    let base_low = u64::from_be_bytes([iv[8], iv[9], iv[10], iv[11], iv[12], iv[13], iv[14], iv[15]]);
    let new_low = base_low.wrapping_add(block_offset);
    iv[8..16].copy_from_slice(&new_low.to_be_bytes());
    let mut cipher = Ctr128BE::<Aes128>::new(key.into(), (&iv).into());
    if skip > 0 {
        let mut dummy = [0u8; 16];
        cipher.apply_keystream(&mut dummy[..skip]);
    }
    cipher.apply_keystream(data);
}

/// Transforms bytes in-place using an exact 16-byte counter block + byte skip (0..15).
pub fn apply_aes_ctr_exact(key: &[u8; 16], iv: &[u8; 16], skip: usize, data: &mut [u8]) {
    if data.is_empty() {
        return;
    }
    let mut cipher = Ctr128BE::<Aes128>::new(key.into(), iv.into());
    if skip > 0 {
        cipher.seek(skip);
    }
    cipher.apply_keystream(data);
}

/// Auto-discovers standard `prod.keys` / `title.keys` / `ounce.keys` locations on Windows and Android.
pub fn discover_key_files(custom_prod: Option<&Path>, is_switch2: bool) -> (Option<PathBuf>, Option<PathBuf>) {
    discover_key_files_ext(custom_prod, None, &[], is_switch2)
}

/// Extended discovery scanning explicit paths, emulator directories, legacy AppData folders, and standalone `title.keys`.
pub fn discover_key_files_ext(
    custom_prod: Option<&Path>,
    custom_title: Option<&Path>,
    emu_dirs: &[String],
    is_switch2: bool,
) -> (Option<PathBuf>, Option<PathBuf>) {
    let mut candidates: Vec<PathBuf> = Vec::new();
    let mut tk_candidates: Vec<PathBuf> = Vec::new();

    if let Some(tk) = custom_title {
        if !tk.as_os_str().is_empty() && tk.is_file() {
            tk_candidates.push(tk.to_path_buf());
        }
    }

    let names: &[&str] = if is_switch2 {
        &["prod_s2.keys", "switch2.keys", "ounce.keys", "prod.keys", "keys.txt"]
    } else {
        &["prod.keys", "keys.txt"]
    };
    let tk_names: &[&str] = if is_switch2 {
        &["title_s2.keys", "title.keys", "title.keys.txt"]
    } else {
        &["title.keys", "title.keys.txt"]
    };

    let push_dir = |cands: &mut Vec<PathBuf>, tk_cands: &mut Vec<PathBuf>, dir: &Path| {
        for n in names {
            cands.push(dir.join(n));
        }
        for tn in tk_names {
            tk_cands.push(dir.join(tn));
        }
    };

    if let Some(p) = custom_prod {
        if !p.as_os_str().is_empty() && p.is_file() {
            if let Some(d) = p.parent() {
                for tn in tk_names {
                    tk_candidates.push(d.join(tn));
                }
            }
            let tk = find_first_existing(&tk_candidates);
            return (Some(p.to_path_buf()), tk);
        }
    }

    // Configured emulator directories
    for ed in emu_dirs {
        let base = PathBuf::from(ed);
        for sub in ["user/keys", "keys", "system", ""] {
            let d = if sub.is_empty() { base.clone() } else { base.join(sub) };
            push_dir(&mut candidates, &mut tk_candidates, &d);
        }
    }

    #[cfg(target_os = "windows")]
    {
        if let Ok(profile) = std::env::var("USERPROFILE") {
            let base = PathBuf::from(&profile).join(".switch");
            push_dir(&mut candidates, &mut tk_candidates, &base);
        }
        if let Ok(appdata) = std::env::var("APPDATA") {
            for emu in ["eden", "citron", "sudachi", "yuzu", "suyu", "torzu", "Ryujinx", "STORM_SWITCH", "STORM SWITCH", "StormSwitchBox"] {
                let root = PathBuf::from(&appdata).join(emu);
                for sub in ["keys", "system", "user/keys"] {
                    push_dir(&mut candidates, &mut tk_candidates, &root.join(sub));
                }
            }
        }
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            let base = PathBuf::from(&local).join("StormSwitchBox");
            push_dir(&mut candidates, &mut tk_candidates, &base.join("keys"));
            push_dir(&mut candidates, &mut tk_candidates, &base.join("user_profile").join(".switch"));
        }
    }

    #[cfg(target_os = "android")]
    {
        for root in [
            "/storage/emulated/0/STORM SWITCH BOX/keys",
            "/storage/emulated/0/Switch/keys",
            "/storage/emulated/0/Eden/keys",
            "/storage/emulated/0/Citron/keys",
            "/storage/emulated/0/yuzu/keys",
            "/storage/emulated/0/Download",
        ] {
            push_dir(&mut candidates, &mut tk_candidates, &PathBuf::from(root));
        }
    }

    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            for sub in ["keys", "tools", "tools/keys", ""] {
                let d = if sub.is_empty() { dir.to_path_buf() } else { dir.join(sub) };
                push_dir(&mut candidates, &mut tk_candidates, &d);
            }
        }
    }

    let prod = find_first_existing(&candidates);
    if let Some(ref p) = prod {
        if let Some(d) = p.parent() {
            for tn in tk_names {
                let beside = d.join(tn);
                if beside.is_file() {
                    return (prod, Some(beside));
                }
            }
        }
    }
    let tk = find_first_existing(&tk_candidates);
    (prod, tk)
}

fn find_first_existing(paths: &[PathBuf]) -> Option<PathBuf> {
    paths.iter().find(|p| p.is_file()).cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xts_roundtrip_multiple_sectors() {
        let key: [u8; 32] = [
            0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef,
            0x10, 0x32, 0x54, 0x76, 0x98, 0xba, 0xdc, 0xfe,
            0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff, 0x00, 0x11,
            0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99,
        ];
        let orig: Vec<u8> = (0..0x200).map(|i| (i * 37 + 13) as u8).collect();
        for sector in [0u64, 1, 5, 42] {
            let mut buf = orig.clone();
            encrypt_aes_xts_sector(&key, sector, &mut buf).unwrap();
            assert_ne!(buf, orig);
            decrypt_aes_xts_sector(&key, sector, &mut buf).unwrap();
            assert_eq!(buf, orig);
        }
    }

    #[test]
    fn ctr_unaligned_matches_aligned() {
        let key = [0x42u8; 16];
        let iv = build_section_ctr_iv(&[0x01, 0x02, 0x03, 0x04, 0, 0, 0, 0], 0);
        let plain: Vec<u8> = (0..256).map(|i| i as u8).collect();
        let mut full = plain.clone();
        apply_aes_ctr_at(&key, &iv, 0, &mut full);
        let mut slice = full[13..117].to_vec();
        apply_aes_ctr_at(&key, &iv, 13, &mut slice);
        assert_eq!(slice, plain[13..117]);
    }

    #[test]
    fn kek_chain_and_key_gen_mapping() {
        assert_eq!(key_gen_to_master_rev(0), 0);
        assert_eq!(key_gen_to_master_rev(1), 0);
        assert_eq!(key_gen_to_master_rev(2), 1);
        assert_eq!(key_gen_to_master_rev(19), 18);
        assert_eq!(key_gen_to_master_rev(21), 20);
        let master = [0x11u8; 16];
        let src = [0x22u8; 16];
        let kek_gen = [0x33u8; 16];
        let key_gen = [0x44u8; 16];
        let k1 = generate_kek(&src, &master, &kek_gen, &key_gen);
        let k2 = generate_kek(&src, &master, &kek_gen, &key_gen);
        assert_eq!(k1, k2);
        assert_ne!(k1, master);
    }
}
