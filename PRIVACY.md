# Privacy Notice - STORM SWITCH BOX

**STORM SWITCH BOX** is designed for **100% local processing by default**. It does not collect analytics, behavioral telemetry, crash reports, usage metrics, or advertising identifiers.

## 1. Local Processing and Data Storage

- **Game Containers, Keys, and Mods**: All NSP, NSZ, XCI, XCZ, NUP, 3DS, CCI, CIA, CXI, and Z3DS inspection, compression, patching, and conversion operations happen strictly locally on your device. Cryptographic keys (`prod.keys`, `title.keys`, `boot9.bin`, `seeddb.bin`) never leave your machine.
- **Local Settings and Indexes**: Application configuration, task history, TitleDB caches, and offline indexes are stored locally inside your user data directory (`%LOCALAPPDATA%\STORM SWITCH BOX` on Windows, `.portable`/`data/` in Portable mode, or app-private storage on Android).
- **Credential Protection**: Optional RuTracker credentials and session cookies (`bb_session`, `cf_clearance`) are stored locally and encrypted at rest using **Windows DPAPI** (`CryptProtectData` bound to the current Windows user) on Windows and **Android Keystore AES-GCM** on Android.

## 2. Ecosystem Appearance Sync (`ecosystem_profile.json`)

- To keep a consistent visual appearance across STORM desktop utilities, the application and installer (`StormInstaller`) can read and write `%AppData%\STORM\ecosystem_profile.json`.
- This file stores **appearance preferences only** (theme, accent color, font family, and UI language preference such as `auto` or an explicit language code). It never contains keys, file paths, downloads, or credentials.

## 3. Optional Network Features (User-Initiated Only)

Network requests are performed **only** when you explicitly invoke an online action or enable an optional network feature:

- **DNS-over-HTTPS (DoH)**: Optional mirror resolution queries to Cloudflare (`1.1.1.1` / `cloudflare-dns.com`) or Google (`dns.google`) when resolving RuTracker mirrors.
- **RuTracker Integration and Embedded Browser Sign-In**: Direct HTTP requests to configured RuTracker mirrors and optional WebView sign-in only when searching, inspecting topics, or logging in.
- **BitTorrent Engine (`librqbit` / `libtorrent4j`)**: Peer-to-peer BitTorrent/DHT traffic occurs only when you start downloading or seeding a torrent. Note that standard BitTorrent protocols expose your IP address to peers in the swarm.
- **Cloud Mod Host Resolvers**: Outbound HTTPS requests to supported hosts (Yandex Disk, Google Drive, MEGA, MediaFire, Dropbox, PixelDrain, Cloud Mail.ru, WDfiles, WorkUpload, GitHub, Gofile, Catbox, 1fichier, ModsFire, Send.cm) occur only when you queue a cloud link.
- **Catalog, Cover Sync, and Update Checks**: Optional connections to GitHub Releases (for version update checks) and TitleDB/eShop cover endpoints occur only when you check for updates or trigger catalog/cover sync.
- **Local Console Transfer**: HTTP Range server and FTP client/transfer operate only on your local LAN or USB (`DBI MTP`) when you initiate a transfer to your console.

## 4. Third-Party Components

Bundled tools and open-source libraries are documented in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

## 5. Contact and Security Reporting

For security or privacy questions, see [SECURITY.md](SECURITY.md) or open an issue on the official GitHub repository (`https://github.com/ReiKatari/STORM_SWITCH_BOX`).
