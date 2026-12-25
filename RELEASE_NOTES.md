> 💡 **Релиз 10.3.0** - *Полный редизайн установщика StormInstaller (Законы 62 и 65, 11 встроенных шрифтов, hover-preview), полный паритет ядра Rust и всех 21 настроек, нативный 3DS (распаковка, дешифровка, иконки/бейджи, баннер CBMD/BCWAV), онлайн-ключи Switch, облачные провайдеры MEGA/Mail.ru/GitHub, Android Legacy APK (minSdk 21) с libtorrent4j и 7-Zip-JBinding, вкладка О программе (Закон 66) и глубокая оптимизация UI*

---

### 🚀 Ключевые изменения и улучшения

- 🌟 **Новый установщик StormInstaller (Законы 62 и 65)**: полная переработка на 1-колоночной базе `STORM LIMITS` с `StormTextBox` (`656x32`), 60 FPS `StormProgressBar` с анимированной молнией, `StormComboBox` с hover-preview (`cmbLang`, `cmbTheme`, `cmbAccent`, `cmbFont`), 11 встроенными шрифтами (`Century Gothic` по умолчанию), автовыбором языка ОС (16 языков, RTL), непрозрачным `bodyPanel` и логотипом `STORM SOFT`.
- 🌟 **Полный паритет Rust и 21 активная настройка**: явное ветвление `build_mode` (`Smart`/`MultiContent`/`HardPatch`), потоковый `hard_patch_game_ext` (NSP/NSZ/XCI/XCZ, мульти-обновления, 60 FPS патчи, фильтр языков, `pack_program_nca_streaming`), `convert_to_standard_crypto`, все 12 опций `switch2_*` (вкл. `pack_dlc_unlocker_nsp`), `used_cores`, `sdmc_archive_folder`, `complex_folders`, фоновый `TicketHarvester` и снятие `Zone.Identifier`.
- 🌟 **Нативный 3DS и студия метаданных**: чистая Rust-распаковка NCCH/NCSD/CIA/Z3DS без `ctrtool.exe`, дешифровка 3DS (`Decrypt 3DS`), нативная конвертация `CCI/3DS <-> CIA` и `Z3DS`/`B3DS`, кодирование иконок/бейджей `SMDH` и запись `CBMD/BCWAV` звука с проверкой ошибок, справочник 16 + 3 форматов 3DS.
- 🌟 **RuTracker, консоль, библиотека и оптимизация**: резолверы MEGA (AES-CTR), Mail.ru и GitHub Releases, реальный `reannounce`, персистентное сидирование `rutracker_seeding_state.json`, 10-слотовый `rtFootBuild`, `AutoHeadroom` (`reserve_mbps`), стриминг `serve_range_file` без обрезки 8 MiB, DBI `5: MicroSD` / `6: NAND` и сброс на SD/USB, `SupersededUpdate` + `UnmergedSet` + удаление старых патчей, онлайн-ключи Switch (`23.0.0..19.0.1` + 6 ячеек), 19 чипов систем, мульти-фильтры, галерея скриншотов, eShop поиск, вкладка `О программе` (Закон 66), 34 встроенных шрифта WOFF2 и оптимизация Canvas/SSE.
- 🌟 **Android Modern + Legacy APK (minSdk 21)**: восстановлена сборка `STORM_SWITCH_BOX_10.3.0_LEGACY.apk` (`armeabi-v7a`, `x86`, защита API 21-24), добавлены встроенные `libtorrent4j` (`AndroidTorrentEngine`) и `7-Zip-JBinding-4Android` (`AndroidArchiveExtractor`).

<details>

<summary><b>📋 Полный список изменений (16 языков)</b></summary>

### Deutsch
- Neuer `StormInstaller` (Gesetze 62/65), 11 eingebettete Schriften, `Century Gothic`, 60-FPS-Fortschrittsbalken, Hover-Preview-Auswahlfelder, `StormLogo`, Einzelinstanz-Mutex.
- Vollstaendiger Rust-Kern: `build_mode`, Streaming-`hard_patch_game_ext` (NSP/NSZ/XCI/XCZ), alle 21 Einstellungen inkl. `switch2_*`, `TicketHarvester`, `Zone.Identifier`.
- Natives 3DS-Entpacken, Entschluesseln, `CCI <-> CIA`, `SMDH`-Icons/Badges, `CBMD/BCWAV`-Banner-Audio, 16+3-Formatguide.
- RuTracker MEGA/Mail.ru/GitHub, echtes `reannounce`, persistentes Seeding, 10-Slot-Build, Online-Switch-Keys, DBI MicroSD/NAND + SD/USB, Auditor-Bereinigung, 19 System-Chips, Mehrfachfilter, Screenshots, Law-66-Info-Tab.
- Android `modern` + `legacy` (`minSdk 21`) mit `libtorrent4j` und `7-Zip-JBinding-4Android`.

### English
- Rebuilt `StormInstaller` (Laws 62/65): single-column `STORM LIMITS` layout, `StormTextBox` (`656x32`), 60 FPS `StormProgressBar`, hover-preview `StormComboBox` grid, 11 embedded fonts (`Century Gothic` default), OS-auto 16 languages, opaque `bodyPanel`, single-instance mutex.
- Complete Rust core parity and all 21 wired settings: explicit `build_mode`, streaming `hard_patch_game_ext` (NSP/NSZ/XCI/XCZ, multi-update, 60 FPS auto-patches, language filter), `convert_to_standard_crypto`, all 12 `switch2_*` options (`pack_dlc_unlocker_nsp`), `used_cores`, `sdmc_archive_folder`, `complex_folders`, background `TicketHarvester`, startup `Zone.Identifier` unblocking.
- Native 3DS unpack/decrypt/convert (`CCI/3DS <-> CIA`, `Z3DS`/`B3DS`), `SMDH` icon/badge encoding, `CBMD/BCWAV` audio patching with error reporting, and 16+3 format guide modal.
- RuTracker MEGA (AES-CTR), Mail.ru and GitHub Releases resolvers, real `reannounce`, persistent seeding (`rutracker_seeding_state.json`), 10-slot payloads, `AutoHeadroom` (`reserve_mbps`), full non-Range HTTP streaming, DBI `5: MicroSD` / `6: NAND` + SD/USB copy, Auditor `SupersededUpdate`/`UnmergedSet` + 1-click delete, online Switch keys (`23.0.0..19.0.1` + 6-cell boxes), 19 system chips, searchable multi-select filters, fullscreen screenshots, eShop lookup, Law 66 About tab, 34 embedded WOFF2 fonts, and Canvas/SSE optimizations.
- Android `modern` + `legacy` (`minSdk 21`, `armeabi-v7a`, `x86`) with `libtorrent4j` and `7-Zip-JBinding-4Android`.

### Español
- Nuevo `StormInstaller` (Leyes 62/65), 11 fuentes integradas, barra 60 FPS, vista previa al pasar el cursor, 16 idiomas automaticos y `StormLogo`.
- Nucleo Rust completo con las 21 opciones activas (`build_mode`, `hard_patch_game_ext` streaming, `switch2_*`, `TicketHarvester`, `Zone.Identifier`).
- 3DS nativo: extraccion, descifrado, `CCI <-> CIA`, iconos/insignias `SMDH`, audio `CBMD/BCWAV` y guia 16+3.
- RuTracker MEGA/Mail.ru/GitHub, `reannounce` real, seeding persistente, claves online, DBI MicroSD/NAND + SD/USB, limpieza de parches antiguos, 19 chips de sistema, galeria de capturas, pestana Acerca de (Ley 66) y mejoras de fluidez.
- Android `modern` + `legacy` (`minSdk 21`) con `libtorrent4j` y `7-Zip-JBinding-4Android`.

### Français
- Nouveau `StormInstaller` (Lois 62/65), 11 polices embarquees, barre 60 FPS, apercu au survol et 16 langues.
- Coeur Rust complet avec les 21 parametres actifs (`build_mode`, `hard_patch_game_ext` streaming, `switch2_*`, `TicketHarvester`).
- 3DS natif: extraction, dechiffrement, `CCI <-> CIA`, icones/badges `SMDH`, audio `CBMD/BCWAV` et guide 16+3.
- RuTracker MEGA/Mail.ru/GitHub, `reannounce` reel, seeding persistant, cles en ligne, DBI MicroSD/NAND + SD/USB, suppression des anciens patchs, onglet A propos (Loi 66) et optimisations UI.
- Android `modern` + `legacy` (`minSdk 21`) avec `libtorrent4j` et `7-Zip-JBinding-4Android`.

### Italiano
- Nuovo `StormInstaller` (Leggi 62/65), 11 font incorporati, barra 60 FPS e anteprima al passaggio.
- Core Rust completo con tutte le 21 impostazioni attive (`build_mode`, `hard_patch_game_ext` streaming, `switch2_*`, `TicketHarvester`).
- 3DS nativo: estrazione, decifratura, `CCI <-> CIA`, icone `SMDH`, audio `CBMD/BCWAV` e guida 16+3.
- RuTracker MEGA/Mail.ru/GitHub, `reannounce` reale, seeding persistente, chiavi online, DBI MicroSD/NAND + SD/USB, galleria screenshot, scheda Info (Legge 66) e ottimizzazioni UI.
- Android `modern` + `legacy` (`minSdk 21`) con `libtorrent4j` e `7-Zip-JBinding-4Android`.

### Português (Brasil)
- Novo `StormInstaller` (Leis 62/65), 11 fontes integradas, barra 60 FPS e previa ao passar o mouse.
- Nucleo Rust completo com todas as 21 configuracoes ativas, 3DS nativo (`SMDH`/`CBMD/BCWAV`/extracao/descriptografia), resolvedores MEGA/Mail.ru/GitHub, chaves online, DBI MicroSD/NAND + SD/USB, 19 sistemas, aba Sobre (Lei 66) e Android `legacy` (`minSdk 21`) com `libtorrent4j` e `7-Zip-JBinding-4Android`.

### Tiếng Việt
- `StormInstaller` moi (Luat 62/65), 11 phong chu nhung, thanh tien trinh 60 FPS, xem truoc khi re chuot.
- Nhan Rust day du voi 21 thiet lap hoat dong, 3DS goc (`SMDH`/`CBMD/BCWAV`/giai ma/chuyen doi), MEGA/Mail.ru/GitHub, khoa truc tuyen, DBI MicroSD/NAND + SD/USB, 19 chip he may, anh chup man hinh, tab Gioi thieu (Luat 66) va Android `legacy` (`minSdk 21`) voi `libtorrent4j` va `7-Zip-JBinding-4Android`.

### Беларуская
- Новы `StormInstaller` (Законы 62 і 65), 11 убудаваных шрыфтоў, прагрэс-бар 60 FPS, поўны парытэт ядра Rust і 21 налады, натыўны 3DS, MEGA/Mail.ru/GitHub, онлайн-ключы, DBI MicroSD/NAND і Android `legacy` (`minSdk 21`).

### Українська
- Новий `StormInstaller` (Закони 62 і 65), 11 вбудованих шрифтів, прогрес-бар 60 FPS, повний паритет ядра Rust і 21 налаштування, нативний 3DS, MEGA/Mail.ru/GitHub, онлайн-ключі, DBI MicroSD/NAND та Android `legacy` (`minSdk 21`).

### اردو
- نیا `StormInstaller`، 11 ایمبیڈڈ فونٹس، مکمل Rust کور، 21 فعال ترتیبات، مقامی 3DS ٹولز، MEGA/Mail.ru/GitHub، آن لائن کلیدیں، DBI MicroSD/NAND اور Android `legacy` (`minSdk 21`)۔

### العربية
- مثبت `StormInstaller` جديد (القانونان 62 و65)، 11 خطا مدمجا، شريط 60 FPS، نواة Rust كاملة مع 21 اعدادا نشطا، دعم 3DS اصلي، MEGA/Mail.ru/GitHub، مفاتيح عبر الإنترنت، DBI MicroSD/NAND وAndroid `legacy` (`minSdk 21`).

### हिन्दी
- नया `StormInstaller` (नियम 62 और 65), 11 एम्बेडेड फ़ॉन्ट, 60 FPS प्रगति पट्टी, पूर्ण Rust कोर, 21 सक्रिय सेटिंग्स, देशी 3DS, MEGA/Mail.ru/GitHub, ऑनलाइन कुंजियाँ, DBI MicroSD/NAND और Android `legacy` (`minSdk 21`)।

### বাংলা
- নতুন `StormInstaller` (আইন 62 ও 65), 11টি এমবেডেড ফন্ট, সম্পূর্ণ Rust কোর, 21টি সক্রিয় সেটিং, নেটিভ 3DS, MEGA/Mail.ru/GitHub, অনলাইন কী, DBI MicroSD/NAND ও Android `legacy` (`minSdk 21`)।

### 日本語
- 新設計 `StormInstaller` (法則62/65)、11種の内蔵フォント、60 FPSプログレスバー、全21設定連動のRustコア、ネイティブ3DS処理、MEGA/Mail.ru/GitHub対応、オンラインキー取得、DBI MicroSD/NAND + SD/USB、19機種チップ、Law 66概要タブ、Android `legacy` (`minSdk 21`) + `libtorrent4j` / `7-Zip-JBinding-4Android`。

### 简体中文
- 全新 `StormInstaller` (规范62/65)，11款内置字体、60 FPS进度条、悬停预览、全21项设置生效的Rust核心、原生3DS解包/解密/转换、MEGA/Mail.ru/GitHub解析、在线密钥下载、DBI MicroSD/NAND与SD/USB复制、19平台筛选芯片、Law 66关于页、Android `legacy` (`minSdk 21`) 及 `libtorrent4j` / `7-Zip-JBinding-4Android`。

</details>

<details>

<summary><b>🌐 English Changelog (click to expand)</b></summary>

- 🔸 Rebuilt `StormInstaller` 1-to-1 with `STORM LIMITS` (`StormTextBox`, `StormProgressBar`, `StormComboBox` hover preview, 11 embedded TTF fonts, OS-auto 16 languages, `StormLogo`, single-instance mutex).
- 🔸 Wired explicit `build_mode`, streaming `hard_patch_game_ext`, all 12 `switch2_*` options (`pack_dlc_unlocker_nsp`), `TicketHarvester`, `Zone.Identifier` unblocking, native 3DS unpack/decrypt/convert/`SMDH`/`CBMD/BCWAV`.
- 🔸 Added MEGA (AES-CTR), Mail.ru and GitHub Releases resolvers, real `reannounce`, persistent seeding, 10-slot payloads, full non-Range HTTP streaming, DBI MicroSD/NAND + SD/USB copy, Auditor `SupersededUpdate`/`UnmergedSet` + 1-click delete, online Switch keys (`23.0.0..19.0.1` + 6-cell version boxes), 19 system chips, searchable multi-select filters, fullscreen screenshots, eShop info lookup, Law 66 About tab, 34 embedded WOFF2 fonts, and Canvas/SSE optimizations.
- 🔸 Added Android `legacy` APK (`minSdk 21`, `armeabi-v7a`, `x86`) with `libtorrent4j` and `7-Zip-JBinding-4Android` plus API 21-24 guards.

</details>

<details>

<summary><b>📦 Файлы и вложения к релизу (нажмите, чтобы развернуть)</b></summary>

- 📁 **Прикреплённые файлы**: `STORM_SWITCH_BOX_10.3.0_Setup.exe`, `STORM_SWITCH_BOX_10.3.0_Portable.zip`, `STORM_SWITCH_BOX_10.3.0.apk` (Android 8+, arm64-v8a / x86_64) и `STORM_SWITCH_BOX_10.3.0_LEGACY.apk` (Android 5.0+, armeabi-v7a / x86) доступны в секции **Assets** ниже.
- 🛡️ **Контроль целостности**: Все бинарные файлы собраны из официального исходного кода, подписаны сертификатом `CN=STORM TEAM` и проверены перед публикацией.
- 💻 **Установка**: Скачайте соответствующий архив, инсталлятор или APK из списка Assets и следуйте стандартным инструкциям.

</details>
