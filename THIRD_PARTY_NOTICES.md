# Third-Party Notices and Licenses

STORM SWITCH BOX is licensed under the MIT License (see `LICENSE`).
Starting with release `10.9.0`, all archive extraction (`.zip`, `.7z`, `.rar`), PNG optimization, and Nintendo Switch / Switch 2 / 3DS container processing (`PFS0`, `HFS0`, `XCI`, `NCA`, `NCZ`, `NUP`, `NCSD`, `NCCH`, `CIA`, `CXI`, `SMDH`, `Z3DS`, `BCCI`/`BCXI`/`BCIA`, BLZ/IPS/BPS) run 100% natively inside the Rust core (`storm_switch_core`), with zero external third-party `.exe` or `.dll` CLI executables bundled in `tools/`.

The binary distributions (`Setup.exe`, `Portable.zip`, and Android `.apk` packages) statically link or bundle the following open-source libraries:

## Bundled Android Libraries (`android/`)

- **libtorrent4j (`org.libtorrent4j:libtorrent4j` and native ABI artifacts)**
  - License: MIT License (wrapping Boost Software License 1.0 `libtorrent-rasterbar`)
  - Source / Upstream: https://github.com/aldenml/libtorrent4j

- **7-Zip-JBinding-4Android (`com.github.omicronapps:7-Zip-JBinding-4Android`)**
  - License: GNU LGPL-2.1 + unRAR license restriction
  - Source / Upstream: https://github.com/omicronapps/7-Zip-JBinding-4Android
  - Note: Kept solely as an Android fallback alongside the native Rust archive engine.

## Rust Crates (`Cargo.toml`)

STORM SWITCH BOX statically links open-source Rust crates from crates.io under permissive / documented open-source licenses:

- Web and async runtime: `axum` (MIT), `tokio` (MIT), `futures-util` (MIT / Apache-2.0), `reqwest` (MIT / Apache-2.0), `url` (MIT / Apache-2.0), `local-ip-address` (MIT / Apache-2.0)
- Desktop shell and system integration: `tao` (Apache-2.0), `wry` (MIT / Apache-2.0), `rfd` (MIT), `open` (MIT), `windows-sys` (MIT / Apache-2.0), `winres` (MIT)
- BitTorrent and Android JNI: `librqbit` (Apache-2.0), `jni` (MIT / Apache-2.0)
- Native archive and PNG optimization engines: `zip` (MIT), `sevenz-rust2` (Apache-2.0), `unrar` / `unrar_sys` (MIT / Apache-2.0 Rust wrapper over unRAR source license), `oxipng` (MIT)
- Compression, crypto, serialization, and media: `zstd` (MIT), `zstd-sys` (MIT / Apache-2.0, wrapping libzstd under BSD-3-Clause / GPL-2.0 dual license), `flate2` (MIT / Apache-2.0), `tar` (MIT / Apache-2.0), `lz4_flex` (MIT), `aes` (MIT / Apache-2.0), `ctr` (MIT / Apache-2.0), `cbc` (MIT / Apache-2.0), `sha2` (MIT / Apache-2.0), `sha1` (MIT / Apache-2.0), `serde` (MIT / Apache-2.0), `serde_json` (MIT / Apache-2.0), `chrono` (MIT / Apache-2.0), `encoding_rs` (MIT / Apache-2.0), `image` (MIT / Apache-2.0), `qrcode` (MIT / Apache-2.0), `walkdir` (MIT / Unlicense), `rayon` (MIT / Apache-2.0), `anyhow` (MIT / Apache-2.0), `bytes` (MIT), `regex` (MIT / Apache-2.0), `rand` (MIT / Apache-2.0), `base64` (MIT / Apache-2.0)
