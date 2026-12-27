# Third-Party Notices and Licenses

STORM SWITCH BOX is licensed under the MIT License (see `LICENSE`).
The binary distributions (`Setup.exe`, `Portable.zip`, and Android `.apk` packages) bundle or link against the following third-party open-source software components:

## Bundled Windows CLI Tools (`tools/`)

- **7-Zip (`tools/7z.exe`, `tools/7z.dll`)**
  - Author: Igor Pavlov
  - License: GNU LGPL-2.1 + unRAR license restriction
  - Source / Upstream: https://www.7-zip.org/
  - Note: Used as an external command-line utility for archive extraction and packaging.

- **oxipng (`tools/oxipng.exe`)**
  - License: MIT License
  - Source / Upstream: https://github.com/shssoichiro/oxipng

- **makerom (`tools/3ds/makerom.exe`)**
  - Authors: 3DSGuy / Project_CTR contributors
  - License: MIT License
  - Source / Upstream: https://github.com/3DSGuy/Project_CTR

- **ctrtool (`tools/3ds/ctrtool.exe`)**
  - Authors: 3DSGuy / Project_CTR contributors
  - License: MIT License
  - Source / Upstream: https://github.com/3DSGuy/Project_CTR

- **3dstool (`tools/3ds/3dstool.exe`)**
  - Author: dnasdw
  - License: MIT License
  - Source / Upstream: https://github.com/dnasdw/3dstool

## Bundled Android Libraries (`android/`)

- **libtorrent4j (`org.libtorrent4j:libtorrent4j` and native ABI artifacts)**
  - License: MIT License (wrapping Boost Software License 1.0 `libtorrent-rasterbar`)
  - Source / Upstream: https://github.com/aldenml/libtorrent4j

- **7-Zip-JBinding-4Android (`com.github.omicronapps:7-Zip-JBinding-4Android`)**
  - License: GNU LGPL-2.1 + unRAR license restriction
  - Source / Upstream: https://github.com/omicronapps/7-Zip-JBinding-4Android

## Rust Crates (`Cargo.toml`)

STORM SWITCH BOX statically links open-source Rust crates from crates.io under permissive licenses (MIT, Apache-2.0, BSD, and Zlib):

- Web and async runtime: `axum` (MIT), `tokio` (MIT), `futures-util` (MIT / Apache-2.0), `reqwest` (MIT / Apache-2.0), `url` (MIT / Apache-2.0), `local-ip-address` (MIT / Apache-2.0)
- Desktop shell and system integration: `tao` (Apache-2.0), `wry` (MIT / Apache-2.0), `rfd` (MIT), `open` (MIT), `windows-sys` (MIT / Apache-2.0), `winres` (MIT)
- BitTorrent and Android JNI: `librqbit` (Apache-2.0), `jni` (MIT / Apache-2.0)
- Compression, crypto, serialization, and media: `zstd` (MIT), `zstd-sys` (MIT / Apache-2.0, wrapping libzstd under BSD-3-Clause / GPL-2.0 dual license), `flate2` (MIT / Apache-2.0), `zip` (MIT), `tar` (MIT / Apache-2.0), `lz4_flex` (MIT), `aes` (MIT / Apache-2.0), `ctr` (MIT / Apache-2.0), `cbc` (MIT / Apache-2.0), `sha2` (MIT / Apache-2.0), `sha1` (MIT / Apache-2.0), `serde` (MIT / Apache-2.0), `serde_json` (MIT / Apache-2.0), `chrono` (MIT / Apache-2.0), `encoding_rs` (MIT / Apache-2.0), `image` (MIT / Apache-2.0), `qrcode` (MIT / Apache-2.0), `walkdir` (MIT / Unlicense), `rayon` (MIT / Apache-2.0), `anyhow` (MIT / Apache-2.0), `bytes` (MIT), `regex` (MIT / Apache-2.0), `rand` (MIT / Apache-2.0), `base64` (MIT / Apache-2.0)
