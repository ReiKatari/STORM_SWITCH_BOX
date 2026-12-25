> 💡 **Релиз 10.4.0** - *Устранение ошибки каталога WebView2 в `C:\Program Files`, эталонный установщик 1-в-1 с `STORM CONNECT` (Закон 65), исправление усечения файлов при перезаписи `input == output`, реальная отмена задач, 100% паритет Switch 1/2, 3DS (WAV -> BCWAV), RuTracker 10-слотовых сборок, Android-моста и оптимизация потоков/памяти/UI*

---

### 🚀 Ключевые изменения и улучшения

- 🌟 **Исправление ошибки WebView2 в `C:\Program Files`**: разделены чистый `Payload.zip` (без `.portable`) для установщика и `Portable.zip` (с `.portable`); `StormInstaller` при стандартной установке очищает устаревшие маркеры `.portable`/`portable.marker` и легаси `StormSwitchBox.exe`. В `src/storage.rs` добавлена проверка прав записи (`is_dir_writable`), защита `Program Files`, миграция `%LOCALAPPDATA%\StormSwitchBox` -> `%LOCALAPPDATA%\STORM SWITCH BOX` и резервный каталог `webview_dir` в `%TEMP%`.
- 🌟 **Эталонный установщик 1-в-1 с `STORM CONNECT` (Закон 65)**: переведен на `net10.0-windows` (`STORM_SWITCH_BOX_10.4.0_Setup`), удален лишний логотип в теле окна (полная ширина `784px` у радиокнопок), добавлены `RunNetsh` + `RemoveFirewallRules(name)` перед созданием правил, `LegacyUninstallSubKey` с очисткой старых ярлыков, `X509CertificateLoader`, Zip-Slip-защита, все 4 `<supportedOS>` GUID в `app.manifest` и `Global\STORM_SWITCH_BOX_Installer_Mutex`.
- 🌟 **Защита данных и реальная отмена/пауза задач**: исправлен критичный баг усечения файла при `input_path == output_path` в Control Studio (`patch_container_control_in_place_ext`), `execute_task_with_control`, `trim_3ds_rom` и `convert_3ds_format`. Добавлен `TaskControl` с поштучными `cancel_flags` (отмененная задача больше не перезаписывается в `completed`).
- 🌟 **Паритет и потоковая оптимизация Switch 1/2, 3DS и инспектора**: потоковый Solid `.ncz` (без буфера в ОЗУ), `pack_program_nca_streaming` в `pack_game_container`, реальная распаковка `.zst` при `zstd_romfs`, конвертация контейнеров Switch в `.nup`, честный SHA-256 в `verify_switch_container`, парсер NRO `ASET` (иконка, NACP, детерминированный `TitleID`), чистый Rust `WAV -> BCWAV` (`CWAV v2.1.0.0`) для баннеров 3DS, потоковый `decompress_z3ds`, очистка флагов `0x01`/`0x20`/`flags[3]` в `decrypt_ncch_in_place`, явные ошибки 3DS HardPatch с `-exefs`/`-logo`/`-plain`, а также поддержка 3DS, `.ncz` и потокового извлечения в RomFS Inspector.
- 🌟 **RuTracker, облачные провайдеры, Console Sender, Android и UI**: распаковка `.zip`/`.7z`/`.rar` (`7z.exe` с `CREATE_NO_WINDOW`), 10-слотовый `spawn_auto_build_job` с `ru_tracker_max_concurrent_builds`, авто-возобновление очереди торрентов, встроенный редактор метаданных/бейджа/иконки/звука слота, резолверы `yadi.sk`, PixelDrain `/l/`, `gofile.io`, `catbox.moe`, `1fichier.com`, `modsfire.com`, `send.cm`; проверка кодов ответов FTP и `CREATE_NO_WINDOW` в DBI USB; полная проброска `onlyFiles`/`torrentPath`/`startPaused`/`pause_all`/`resume_all`/`torrentLimits` и чтение RSS `/proc/self/statm` на Android; восстановление `restoreUiState()`, сохранение `LogPanelHeight`, дифф-обновление таблицы задач без перерисовки DOM и пауза Canvas при `document.hidden`.

<details>

<summary><b>📋 Полный список изменений (16 языков)</b></summary>

### Deutsch
- Behebt den WebView2-Schreibfehler in `C:\Program Files` durch getrenntes `Payload.zip` ohne `.portable` und Schreibbarkeitspruefung in `storage.rs`.
- `StormInstaller` 1:1 wie `STORM CONNECT` (`net10.0-windows`, `RunNetsh`, `LegacyUninstallSubKey`, `X509CertificateLoader`, 11 Schriften, 16 Sprachen).
- Behebt `input == output`-Dateiabschneidung, echte `TaskControl`-Abbrueche, Streaming-NCZ/`Z3DS`/`pack_program_nca_streaming`, `WAV -> BCWAV`, NRO-`ASET`, 3DS-HardPatch, RuTracker-10-Slot-Builds, 7 neue Cloud-Hoster, FTP-Statuspruefung, vollstaendige Android-Torrent-Bruecke und UI-Diff-Rendering.

### English
- Fixes the `C:\Program Files\STORM SWITCH BOX\data\WebView2Rust\EBWebView` error by splitting clean `Payload.zip` (no `.portable`) from `Portable.zip`, deleting stale `.portable` markers on Standard installs, adding writeability probing and `%LOCALAPPDATA%\STORM SWITCH BOX` migration in `storage.rs`, and fallback `webview_dir` in `%TEMP%`.
- Rebuilds `StormInstaller` strictly 1-to-1 with canonical `STORM CONNECT` (`net10.0-windows`, no body logo, `784px` radio buttons, `RunNetsh` + `RemoveFirewallRules`, `LegacyUninstallSubKey`, `X509CertificateLoader`, Zip-Slip guard, 4 Windows `<supportedOS>` GUIDs, single-instance mutex).
- Fixes critical `input == output` truncation in Control Studio and converters, adds real per-task `TaskControl` cancellation, streaming solid NCZ and `decompress_z3ds`, `pack_program_nca_streaming` in `pack_game_container`, real Switch 2 `.zst` unwrapping and container-to-`NUP` conversion, NRO `ASET` icon/NACP/TitleID parser, pure-Rust `WAV -> BCWAV` (`CWAV v2.1.0.0`) banner audio, proper 3DS NCCH decrypt flags and HardPatch errors, and 3DS/`.ncz`/streaming extraction in RomFS Inspector.
- Wires `.zip`/`.7z`/`.rar` extraction and 10-slot `spawn_auto_build_job` with `ru_tracker_max_concurrent_builds`, queued torrent auto-resume, in-modal slot studio editor, 7 new cloud resolvers (`yadi.sk`, PixelDrain `/l/`, `gofile.io`, `catbox.moe`, `1fichier`, `modsfire`, `send.cm`), strict FTP status checking, `CREATE_NO_WINDOW` fixes, complete Android torrent bridge (`onlyFiles`/`torrentPath`/`startPaused`/`torrentLimits`/`/proc/self/statm` RSS), `restoreUiState()`, `LogPanelHeight` persistence, in-place task table DOM diffing, and hidden-tab Canvas pause.

### Español
- Corrige el error de escritura de WebView2 en `C:\Program Files` (`Payload.zip` limpio sin `.portable` y verificacion de permisos en `storage.rs`).
- `StormInstaller` 1-a-1 con `STORM CONNECT` (`net10.0-windows`, `RunNetsh`, `LegacyUninstallSubKey`, `X509CertificateLoader`, 16 idiomas).
- Proteccion contra truncamiento `input == output`, cancelacion real `TaskControl`, NCZ/`Z3DS` en streaming, `WAV -> BCWAV`, parser NRO `ASET`, RuTracker de 10 ranuras, nuevos proveedores en la nube, verificacion FTP, puente Android completo y optimizacion UI.

### Français
- Corrige l'erreur WebView2 dans `C:\Program Files` (`Payload.zip` propre sans `.portable`, verification d'ecriture et migration dans `storage.rs`).
- `StormInstaller` 1-pour-1 avec `STORM CONNECT` (`net10.0-windows`, `RunNetsh`, `LegacyUninstallSubKey`, `X509CertificateLoader`, 16 langues).
- Protection `input == output`, annulation `TaskControl` reelle, streaming NCZ/`Z3DS`, `WAV -> BCWAV`, NRO `ASET`, RuTracker 10 emplacements, nouveaux hebergeurs cloud, verification FTP, pont Android complet et optimisation du rendu UI.

### Italiano
- Risolve l'errore WebView2 in `C:\Program Files` (`Payload.zip` pulito senza `.portable`, controllo permessi e migrazione in `storage.rs`).
- `StormInstaller` 1-a-1 con `STORM CONNECT` (`net10.0-windows`, `RunNetsh`, `LegacyUninstallSubKey`, `X509CertificateLoader`, 16 lingue).
- Protezione `input == output`, annullamento reale `TaskControl`, streaming NCZ/`Z3DS`, `WAV -> BCWAV`, NRO `ASET`, RuTracker 10 slot, nuovi host cloud, controllo FTP, bridge Android completo e rendering UI ottimizzato.

### Português (Brasil)
- Corrige o erro WebView2 em `C:\Program Files` (`Payload.zip` limpo sem `.portable`, teste de gravacao e migracao em `storage.rs`).
- `StormInstaller` 1-para-1 com `STORM CONNECT` (`net10.0-windows`, `RunNetsh`, `LegacyUninstallSubKey`, `X509CertificateLoader`, 16 idiomas).
- Correcao de truncamento `input == output`, cancelamento real `TaskControl`, streaming NCZ/`Z3DS`, `WAV -> BCWAV`, NRO `ASET`, RuTracker 10 slots, novos provedores cloud, validacao FTP, integracao Android completa e otimizacao UI.

### Tiếng Việt
- Sua loi ghi WebView2 trong `C:\Program Files` (`Payload.zip` sach khong co `.portable`, kiem tra quyen ghi trong `storage.rs`).
- `StormInstaller` 1-1 voi `STORM CONNECT` (`net10.0-windows`, `RunNetsh`, `LegacyUninstallSubKey`, `X509CertificateLoader`, 16 ngon ngu).
- Sua loi ghi de `input == output`, huy tac vu `TaskControl` thuc su, streaming NCZ/`Z3DS`, `WAV -> BCWAV`, NRO `ASET`, RuTracker 10 slot, them cloud host, kiem tra ma FTP, ket noi Android day du va toi uu UI.

### Беларуская
- Выпраўлена памылка WebView2 у `C:\Program Files` (чысты `Payload.zip` без `.portable`, праверка запісу ў `storage.rs`).
- `StormInstaller` 1-у-1 з `STORM CONNECT` (`net10.0-windows`, `RunNetsh`, `LegacyUninstallSubKey`, `X509CertificateLoader`, 16 моў).
- Абарона ад абразання `input == output`, рэальная адмена `TaskControl`, струменевы NCZ/`Z3DS`, `WAV -> BCWAV`, NRO `ASET`, 10-слотавы RuTracker, новыя воблачныя правайдэры, праверка FTP, поўны мост Android і аптымізацыя UI.

### Українська
- Виправлено помилку WebView2 у `C:\Program Files` (чистий `Payload.zip` без `.portable`, перевірка запису в `storage.rs`).
- `StormInstaller` 1-в-1 із `STORM CONNECT` (`net10.0-windows`, `RunNetsh`, `LegacyUninstallSubKey`, `X509CertificateLoader`, 16 мов).
- Захист від обрізання `input == output`, реальне скасування `TaskControl`, потоковий NCZ/`Z3DS`, `WAV -> BCWAV`, NRO `ASET`, 10-слотовий RuTracker, нові хмарні сервіси, перевірка FTP, повний міст Android і оптимізація UI.

### اردو
- `C:\Program Files` میں WebView2 کی خرابی درست کر دی گئی (`Payload.zip` بغیر `.portable` اور `storage.rs` میں لکھنے کی جانچ)۔
- `StormInstaller` کو `STORM CONNECT` کے مطابق 1-to-1 بنایا گیا (`net10.0-windows`, `RunNetsh`, `LegacyUninstallSubKey`)۔
- `input == output` کی حفاظت، حقیقی منسوخی `TaskControl`، اسٹریمنگ NCZ/`Z3DS`، `WAV -> BCWAV`، Android مکمل ربط اور UI بہتر بنایا گیا۔

### العربية
- اصلاح خطا WebView2 في `C:\Program Files` عبر فصل `Payload.zip` النظيف بدون `.portable` وفحص الصلاحيات في `storage.rs`.
- اعادة بناء `StormInstaller` مطابقا لـ `STORM CONNECT` (`net10.0-windows`, `RunNetsh`, `LegacyUninstallSubKey`, 16 لغة).
- حماية `input == output`، الغاء `TaskControl` الحقيقي، بث NCZ/`Z3DS`، `WAV -> BCWAV`، RuTracker بـ 10 خانات، ربط Android الكامل وتحسين اداء الواجهة.

### हिन्दी
- `C:\Program Files` में WebView2 त्रुटि ठीक की गई (बिना `.portable` का साफ़ `Payload.zip` और `storage.rs` में लिखने की जांच)।
- `StormInstaller` को `STORM CONNECT` के 1-to-1 मानक पर बनाया गया (`net10.0-windows`, `RunNetsh`, `LegacyUninstallSubKey`)।
- `input == output` सुरक्षा, वास्तविक रद्दीकरण `TaskControl`, स्ट्रीमिंग NCZ/`Z3DS`, `WAV -> BCWAV`, RuTracker 10-स्लॉट, पूर्ण Android ब्रिज और UI अनुकूलन।

### বাংলা
- `C:\Program Files`-এ WebView2 ত্রুটি ঠিক করা হয়েছে (`.portable` ছাড়া পরিষ্কার `Payload.zip` ও `storage.rs`-এ লেখার অনুমতি যাচাই)।
- `StormInstaller` তৈরি `STORM CONNECT`-এর সাথে 1-to-1 (`net10.0-windows`, `RunNetsh`, `LegacyUninstallSubKey`)।
- `input == output` সুরক্ষা, প্রকৃত বাতিলকরণ `TaskControl`, স্ট্রিমিং NCZ/`Z3DS`, `WAV -> BCWAV`, RuTracker 10-স্লট, পূর্ণ Android ব্রিজ ও UI অপটিমাইজেশন।

### 日本語
- `C:\Program Files` での WebView2 書き込みエラーを解消（`.portable` を除外した `Payload.zip` 分離と `storage.rs` の書き込み権限検証・移行処理）。
- `StormInstaller` を `STORM CONNECT` と完全1対1準拠で再構築（`net10.0-windows`、`RunNetsh`、`LegacyUninstallSubKey`、`X509CertificateLoader`、16言語）。
- `input == output` ファイル破損防止、`TaskControl` 実キャンセル、NCZ/`Z3DS` ストリーミング、`WAV -> BCWAV`、NRO `ASET`、RuTracker 10スロット構築、新クラウド対応、FTP応答検証、Android トレント連携完全化、UI描画最適化。

### 简体中文
- 修复 `C:\Program Files` 下 WebView2 写入错误（拆分不含 `.portable` 的纯净 `Payload.zip`，并在 `storage.rs` 增加可写性检测、旧目录迁移与临时目录回退）。
- `StormInstaller` 严格 1:1 对齐 `STORM CONNECT`（`net10.0-windows`、`RunNetsh`、`LegacyUninstallSubKey`、`X509CertificateLoader`、16 种语言）。
- 修复 `input == output` 截断风险，新增 `TaskControl` 实时取消、流式 NCZ/`Z3DS`、`pack_program_nca_streaming`、`WAV -> BCWAV`、NRO `ASET` 解析、3DS/NCZ 检查器、RuTracker 10 槽位自动构建、7 个新网盘解析器、FTP 状态码校验、Android 完整桥接及 UI 局部刷新与后台暂停优化。

</details>

<details>

<summary><b>🌐 English Changelog (click to expand)</b></summary>

- 🔸 Fixed the `C:\Program Files\STORM SWITCH BOX\data\WebView2Rust\EBWebView` permission error by separating clean `Payload.zip` (no `.portable`) from `Portable.zip`, removing stale `.portable` markers on Standard installs, adding writeability probing and `%LOCALAPPDATA%\STORM SWITCH BOX` migration, and falling back to `%TEMP%\STORM_SWITCH_BOX_WebView2` when needed.
- 🔸 Rebuilt `StormInstaller` 1-to-1 with `STORM CONNECT` (`net10.0-windows`, `784px` radio buttons without body logo, `RunNetsh` + `RemoveFirewallRules`, `LegacyUninstallSubKey`, `X509CertificateLoader`, Zip-Slip guard, 4 Windows `<supportedOS>` GUIDs, single-instance mutex).
- 🔸 Fixed `input == output` truncation across Control Studio and converters, added real `TaskControl` cancellation, streaming solid NCZ and `decompress_z3ds`, `pack_program_nca_streaming` in `pack_game_container`, real `.zst` unwrapping and Switch-to-`NUP` conversion, NRO `ASET` icon/NACP/TitleID parsing, pure-Rust `WAV -> BCWAV`, proper 3DS NCCH decrypt flags and HardPatch errors, and 3DS/`.ncz`/streaming extraction in RomFS Inspector.
- 🔸 Wired `.zip`/`.7z`/`.rar` extraction, 10-slot `spawn_auto_build_job` with `ru_tracker_max_concurrent_builds`, queued torrent auto-resume, in-modal slot studio editor, 7 new cloud resolvers, strict FTP status checking, `CREATE_NO_WINDOW` fixes, complete Android torrent bridge (`onlyFiles`/`torrentPath`/`startPaused`/`torrentLimits`/`/proc/self/statm` RSS), `restoreUiState()`, `LogPanelHeight` persistence, task table DOM diffing, and hidden-tab Canvas pause.

</details>

<details>

<summary><b>📦 Файлы и вложения к релизу (нажмите, чтобы развернуть)</b></summary>

- 📁 **Прикреплённые файлы**: Исполняемые файлы, инсталляторы и архивы доступны в секции **Assets** ниже.
- 🛡️ **Контроль целостности**: Все бинарные файлы собраны из официального исходного кода и проверены перед публикацией.
- 💻 **Установка**: Скачайте соответствующий архив/инсталлятор из списка Assets и следуйте стандартным инструкциям.

</details>
