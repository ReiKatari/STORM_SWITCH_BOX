> 💡 **Релиз 11.0.0** - *Переход на единую дизайн-систему `STORM PRISM` (5.0.0) с темой по умолчанию `STORM MIDNIGHT` и 5 восстановленными наборами иконок `STORM MONOLITH` (`studio_3d` по умолчанию), новая утвержденная мастер-иконка приложения `studio_sculpture_3d` (Вар. 5, `16/16`, 9-слойный `.ico`), полный аудит `STORM TEAM 13` (`132/132`) и комплексное усиление целостности, стабильности, атомарности и скорости работы для Windows и Android*

---

### 🚀 Ключевые исправления и улучшения (STORM SWITCH BOX 11.0.0)

- 🌟 **Дизайн-система `STORM PRISM` (5.0.0), 5 наборов `STORM MONOLITH` и иконка `studio_sculpture_3d`**: приложение, установщик `StormInstaller` и Android-версия работают на `STORM PRISM` (5.0.0) с темой по умолчанию `STORM MIDNIGHT` (`t03`, `#0a091c`), 13 каноническими темами, 13 акцентами, 5 структурами навигации, **5 восстановленными наборами UI-иконок `STORM MONOLITH`** (`studio_3d` по умолчанию, `minimal`, `neo_enamel`, `vector_ink`, `duotone_pro`, 53 иконки, живой предпросмотр при наведении и `StormModalStack` LIFO `Esc`), 22px оптической сеткой точек (`OpticalDotGrid`), чистым контрастом `#ffffff`/`#000000`, чистой версией `11.0.0` справа от названия и значком `STORM PRISM` строго внутри окна настроек (`DEF-045`). Внедрена утвержденная мастер-иконка `1024x1024` **`studio_sculpture_3d` («Студийная 3D-скульптура», Вар. 5, `16/16`)** без рамки и подложки (`Assets/icon.png` с прозрачным RGBA, 9-слойный `Assets/AppIcon.ico` `16/20/24/32/40/48/64/128/256` и все 11 ресурсов Android `drawable`/`mipmap-*`).
- 🌟 **Криптографическая целостность и защита архивов**: fail-closed проверка ToC и нулевых SHA-256 записей в `src/hac/nup.rs`; полная потоковая проверка `IVFC L0..L5` (`verify_ivfc_full`) и `HierarchicalSha256` (`verify_hierarchical_sha256`) в `src/hac/ivfc.rs` и `src/hac/nca.rs`; потоковая Zstd-проверка `.ncz` с отменой через `TaskControl` в `src/services/tasks.rs`; накопительный лимит `MAX_EXTRACT_BYTES` (`64 GiB`) для RAR, ZIP и 7z в `src/services/archive.rs`.
- 🌟 **Атомарность, многопоточность и производительность**: атомарные записи (`atomic_write_bytes` / `.part` + `sync_all` + `replace_file_atomically`) во всех сервисах и `hacPack`; однопроходный SHA-256 через `HashWriter` в `pack_program_nca_streaming` (`src/hacpack/mod.rs`); вынос всех 30+ сохранений `storage::save_*` из-под `ctrl.inner.lock()` в `tokio::task::spawn_blocking` (`src/ipc.rs`); отмена дочернего PowerShell в `dbi_usb_install_batch_with_control` (`src/services/console_sender.rs`); кэширование `versions.json` и `dlc_map_by_base`, пакетная запись `record_known_display_versions_batch`, fail-closed HTTP-клиенты (`COVER_CLIENT`, `SGW_CLIENT`), лимит `16 MiB` на HTTP-ответы и асинхронный `validate_safe_https_url_async` (`src/services/catalog.rs`, `src/services/rutracker.rs`).
- 🌟 **Интерфейс, установщик, Android и 16 языков**: живая перегидратация иконок при смене пака и `StormSafeHtml.setSafeHtml` (`ui/icons.js`, `ui/app.js`), устранение дубликатов DOM ID в шаблоне `#spAbout`, порционная отрисовка каталога и истории (`>80` элементов), композитные CSS-переходы, полная ширина 7-й плитки в разделе «О программе», строгая CSP `script-src 'self'` в `StormEdgeShield` (`ui/storm_prism_runtime.js`), устранение утечки GDI-хендлов `Font` и 22px `PaintOpticalDotGrid` в `installer/StormInstaller/Program.cs`, вынос тяжёлых операций с UI-потока и очистка WebView в Android, а также перевод 17 новых ключей на 14 языков (`238` записей, всего 16 языков).

---

<details>

<summary><b>🌐 English Changelog (click to expand)</b></summary>

### 🚀 Key Improvements & Fixes (STORM SWITCH BOX 11.0.0)

- **STORM PRISM (5.0.0) design system, 5 restored `STORM MONOLITH` icon packs, and `studio_sculpture_3d` app icon**: Desktop UI, `StormInstaller`, and Android run on `STORM PRISM` (5.0.0) with `STORM MIDNIGHT` (`t03`, `#0a091c`) default theme, 13 themes, 13 accents, 5 navigation structures, **5 restored `STORM MONOLITH` UI icon packs** (`studio_3d` default, `minimal`, `neo_enamel`, `vector_ink`, `duotone_pro`, 53 icons, real-time hover/focus live preview, and `StormModalStack` LIFO `Escape`), 22px `OpticalDotGrid`, pure `#ffffff`/`#000000` contrast, clean `11.0.0` version badge right of the titlebar name, and `STORM PRISM` badge scoped strictly inside Settings (`DEF-045`). Deployed the approved unboxed **`studio_sculpture_3d` (Var 5, `16/16`)** master icon across transparent RGBA `Assets/icon.png`, 9-layer `Assets/AppIcon.ico` (`16/20/24/32/40/48/64/128/256`), and all 11 Android `drawable`/`mipmap-*` resources.
- **Container integrity and archive safety**: fail-closed NUP ToC and zero-SHA verification (`src/hac/nup.rs`), full streaming `IVFC L0..L5` and `HierarchicalSha256` checks (`src/hac/ivfc.rs`, `src/hac/nca.rs`), streaming Zstd `.ncz` verification with `TaskControl` cancellation (`src/services/tasks.rs`), and cumulative `MAX_EXTRACT_BYTES` (`64 GiB`) cap for native RAR, ZIP, and 7z extraction (`src/services/archive.rs`).
- **Atomicity, concurrency, and performance**: atomic writes across all services and `hacPack`; single-pass inline SHA-256 via `HashWriter` in `pack_program_nca_streaming`; moved all 30+ `storage::save_*` calls outside `ctrl.inner.lock()` into `tokio::task::spawn_blocking`; added `TaskControl` cancellation to `dbi_usb_install_batch_with_control`; cached `versions.json` overlay and `dlc_map_by_base`, batched `record_known_display_versions_batch`, fail-closed HTTP clients (`COVER_CLIENT`, `SGW_CLIENT`), `16 MiB` response caps, and async DNS SSRF validation (`src/services/catalog.rs`, `src/services/rutracker.rs`).
- **UI polish, installer, Android, and 16-language localization**: fixed live icon-pack switching (`StormPrismIcons.render` 3-arg call + `hydrate`) and `StormSafeHtml.setSafeHtml`, removed duplicate `#spAbout` template IDs, added chunked rendering (`>80` items) for Catalog and History, replaced `transition: all` with composited transitions, widened the 7th About KPI tile to full width, hardened `StormEdgeShield` CSP to `script-src 'self'`, fixed GDI `Font` handle leak and added 22px `PaintOpticalDotGrid` in `StormInstaller`, offloaded heavy Android tasks off the UI thread with Turnstile WebView cleanup, and natively translated 17 new keys across all 14 non-EN/RU locales (`238` entries, 16 languages total).

</details>

---

<details>

<summary><b>📦 Файлы и вложения к релизу (нажмите, чтобы развернуть)</b></summary>

| Файл | Размер | SHA-256 |
| --- | --- | --- |
| `STORM_SWITCH_BOX_11.0.0_Setup.exe` | 76.47 MB | `7051d4cf718e84d3288fa04ac226f6ec032d31e8b4b97e2ab6625d934d9979af` |
| `STORM_SWITCH_BOX_11.0.0_Portable.zip` | 25.29 MB | `01d7ddb02203f39d2eb80c937eb1142faf27ee86850850d1d94d94c9802a55aa` |
| `STORM_SWITCH_BOX_11.0.0.apk` | 30.20 MB | `66075324a12202f7488c5ba6e11836fac25903fcf640177564f8b03fc830d96c` |
| `STORM_SWITCH_BOX_11.0.0_LEGACY.apk` | 29.69 MB | `b1e8abffb52b3f207476415ef2254dad0618f29a639cb1d21afcb6ab94c55201` |
| `SHA256SUMS.txt` | 402 B | Контрольные суммы всех артефактов |

- 💻 **Windows (Установка)**: скачайте `STORM_SWITCH_BOX_11.0.0_Setup.exe` и запустите мастер установки (подписан `CN=STORM TEAM`).
- 📁 **Windows (Портативная версия)**: распакуйте `STORM_SWITCH_BOX_11.0.0_Portable.zip` и запустите `STORM SWITCH BOX.exe`.
- 📱 **Android**: установите `STORM_SWITCH_BOX_11.0.0.apk` (Android 8.0+, `arm64-v8a` / `x86_64`) или `STORM_SWITCH_BOX_11.0.0_LEGACY.apk` (Android 5.0+, `armeabi-v7a` / `x86`).

</details>
