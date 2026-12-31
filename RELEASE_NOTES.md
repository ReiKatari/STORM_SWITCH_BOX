> 💡 **Релиз 11.0.0** - *Переход на единую дизайн-систему `STORM PRISM` (5.0.0) с темой по умолчанию `STORM MIDNIGHT` и 8 наборами объёмных иконок, новая мастер-иконка приложения `pbr_miniature_3d` (Вар. 3, `16/16`), полный аудит `STORM TEAM 13` (`132/132`) и комплексное усиление целостности, стабильности, атомарности и скорости работы для Windows и Android*

---

### 🚀 Ключевые исправления и улучшения (STORM SWITCH BOX 11.0.0)

- 🌟 **Дизайн-система `STORM PRISM` (5.0.0) и новая иконка `pbr_miniature_3d`**: приложение, установщик `StormInstaller` и Android-версия переведены на `STORM PRISM` (5.0.0) с темой по умолчанию `STORM MIDNIGHT` (`t03`, `#0a091c`), 13 каноническими темами, 13 акцентами, 5 структурами навигации, 8 наборами объёмных анимированных иконок (`prism_crystal_3d` по умолчанию, 32+ иконки, 0 inline `<linearGradient id=...>`), 22px оптической сеткой точек (`OpticalDotGrid`), чистым контрастом `#ffffff`/`#000000`, чистой версией `11.0.0` справа от названия и значком `STORM PRISM` строго внутри окна настроек (`DEF-045`). Внедрена новая мастер-иконка `1024x1024` `pbr_miniature_3d` (`Assets/icon.png`, мультислойный `Assets/AppIcon.ico` 16..256 и все ресурсы Android `drawable`/`mipmap-*`).
- 🌟 **Криптографическая целостность и защита архивов**: fail-closed проверка ToC и нулевых SHA-256 записей в `src/hac/nup.rs`; полная потоковая проверка `IVFC L0..L5` (`verify_ivfc_full`) и `HierarchicalSha256` (`verify_hierarchical_sha256`) в `src/hac/ivfc.rs` и `src/hac/nca.rs`; потоковая Zstd-проверка `.ncz` с отменой через `TaskControl` в `src/services/tasks.rs`; накопительный лимит `MAX_EXTRACT_BYTES` (`64 GiB`) для RAR, ZIP и 7z в `src/services/archive.rs`.
- 🌟 **Атомарность, многопоточность и производительность**: атомарные записи (`atomic_write_bytes` / `.part` + `sync_all` + `replace_file_atomically`) во всех сервисах и `hacPack`; однопроходный SHA-256 через `HashWriter` в `pack_program_nca_streaming` (`src/hacpack/mod.rs`); вынос всех 30+ сохранений `storage::save_*` из-под `ctrl.inner.lock()` в `tokio::task::spawn_blocking` (`src/ipc.rs`); отмена дочернего PowerShell в `dbi_usb_install_batch_with_control` (`src/services/console_sender.rs`); кэширование `versions.json` и `dlc_map_by_base`, пакетная запись `record_known_display_versions_batch`, fail-closed HTTP-клиенты (`COVER_CLIENT`, `SGW_CLIENT`), лимит `16 MiB` на HTTP-ответы и асинхронный `validate_safe_https_url_async` (`src/services/catalog.rs`, `src/services/rutracker.rs`).
- 🌟 **Интерфейс, установщик, Android и 16 языков**: живая перегидратация иконок при смене пака и `StormSafeHtml.setSafeHtml` (`ui/icons.js`, `ui/app.js`), устранение дубликатов DOM ID в шаблоне `#spAbout`, порционная отрисовка каталога и истории (`>80` элементов), композитные CSS-переходы, полная ширина 7-й плитки в разделе «О программе», строгая CSP `script-src 'self'` в `StormEdgeShield` (`ui/storm_prism_runtime.js`), устранение утечки GDI-хендлов `Font` и 22px `PaintOpticalDotGrid` в `installer/StormInstaller/Program.cs`, вынос тяжёлых операций с UI-потока и очистка WebView в Android, а также перевод 17 новых ключей на 14 языков (`238` записей, всего 16 языков).

---

<details>

<summary><b>🌐 English Changelog (click to expand)</b></summary>

### 🚀 Key Improvements & Fixes (STORM SWITCH BOX 11.0.0)

- **STORM PRISM (5.0.0) design system and new `pbr_miniature_3d` app icon**: migrated Desktop UI, `StormInstaller`, and Android to `STORM PRISM` (5.0.0) with `STORM MIDNIGHT` (`t03`, `#0a091c`) default theme, 13 themes, 13 accents, 5 navigation structures, 8 volumetric animated icon packs (`prism_crystal_3d` default, 32+ icons, 0 inline `<linearGradient id=...>`), 22px `OpticalDotGrid`, pure `#ffffff`/`#000000` contrast, clean `11.0.0` version badge right of the titlebar name, and `STORM PRISM` badge scoped strictly inside Settings (`DEF-045`). Deployed the new `1024x1024` `pbr_miniature_3d` (Var 3) master icon across `Assets/icon.png`, 6-size `Assets/AppIcon.ico` (16..256), and all Android `drawable`/`mipmap-*` resources.
- **Container integrity and archive safety**: fail-closed NUP ToC and zero-SHA verification (`src/hac/nup.rs`), full streaming `IVFC L0..L5` and `HierarchicalSha256` checks (`src/hac/ivfc.rs`, `src/hac/nca.rs`), streaming Zstd `.ncz` verification with `TaskControl` cancellation (`src/services/tasks.rs`), and cumulative `MAX_EXTRACT_BYTES` (`64 GiB`) cap for native RAR, ZIP, and 7z extraction (`src/services/archive.rs`).
- **Atomicity, concurrency, and performance**: atomic writes across all services and `hacPack`; single-pass inline SHA-256 via `HashWriter` in `pack_program_nca_streaming`; moved all 30+ `storage::save_*` calls outside `ctrl.inner.lock()` into `tokio::task::spawn_blocking`; added `TaskControl` cancellation to `dbi_usb_install_batch_with_control`; cached `versions.json` overlay and `dlc_map_by_base`, batched `record_known_display_versions_batch`, fail-closed HTTP clients (`COVER_CLIENT`, `SGW_CLIENT`), `16 MiB` response caps, and async DNS SSRF validation (`src/services/catalog.rs`, `src/services/rutracker.rs`).
- **UI polish, installer, Android, and 16-language localization**: fixed live icon-pack switching (`StormPrismIcons.render` 3-arg call + `hydrate`) and `StormSafeHtml.setSafeHtml`, removed duplicate `#spAbout` template IDs, added chunked rendering (`>80` items) for Catalog and History, replaced `transition: all` with composited transitions, widened the 7th About KPI tile to full width, hardened `StormEdgeShield` CSP to `script-src 'self'`, fixed GDI `Font` handle leak and added 22px `PaintOpticalDotGrid` in `StormInstaller`, offloaded heavy Android tasks off the UI thread with Turnstile WebView cleanup, and natively translated 17 new keys across all 14 non-EN/RU locales (`238` entries, 16 languages total).

</details>

---

<details>

<summary><b>📦 Файлы и вложения к релизу (нажмите, чтобы развернуть)</b></summary>

| Файл | Размер | SHA-256 |
| --- | --- | --- |
| `STORM_SWITCH_BOX_11.0.0_Setup.exe` | 78.92 MB | `c4026b443b3fc0b23421cfab35848d80e79e271d90ea0197d57064859f8931c7` |
| `STORM_SWITCH_BOX_11.0.0_Portable.zip` | 27.06 MB | `1cdb738822b930a4f7d72a1f39601581c8511c8d596ecacf1e1831463581d0cf` |
| `STORM_SWITCH_BOX_11.0.0.apk` | 31.51 MB | `dca5f7ddf73b8c55aa5ce4967433cc3570ae1b6172e26672c7f400a3f51ec9d8` |
| `STORM_SWITCH_BOX_11.0.0_LEGACY.apk` | 31.00 MB | `021021924740e428f9426e6e485def64d639cee7293ca800d54d73f5146f061d` |
| `SHA256SUMS.txt` | 402 B | Контрольные суммы всех артефактов |

- 💻 **Windows (Установка)**: скачайте `STORM_SWITCH_BOX_11.0.0_Setup.exe` и запустите мастер установки (подписан `CN=STORM TEAM`).
- 📁 **Windows (Портативная версия)**: распакуйте `STORM_SWITCH_BOX_11.0.0_Portable.zip` и запустите `STORM SWITCH BOX.exe`.
- 📱 **Android**: установите `STORM_SWITCH_BOX_11.0.0.apk` (Android 8.0+, `arm64-v8a` / `x86_64`) или `STORM_SWITCH_BOX_11.0.0_LEGACY.apk` (Android 5.0+, `armeabi-v7a` / `x86`).

</details>
