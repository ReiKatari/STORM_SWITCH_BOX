> 💡 **Релиз 10.5.0** - *Полный сквозной сценарий RuTracker -> переименование внутреннего имени + имя итогового файла -> скачивание с раздачей -> блочный NSZ, мульти-Control NCA патчинг и «Применить сейчас» для готовых файлов, обновление Каталога («Информация») с TitleDB/NUTDB, слияние 14 000+ игр Switch в Библиотеку игр, богатые плашки и исправление наезда панели инструментов при 1280px*

---

### 🚀 Ключевые изменения и улучшения

- 🌟 **Полный сценарий RuTracker -> Переименование -> Раздача -> Блочный NSZ**: исправлены все 5 разрывов - `RuTrackerSlotPlan` принимает `camelCase` и `PascalCase` (включая `outputFilename`, `titleEn`, `titleRu`, `publisher`, `iconPath`, `badgePreset`, `audioPath`), добавлено отдельное поле имени итогового файла на карточке слота, `fileSlotMap` сопоставляется по индексу, имени и полному пути, каждая раздача скачивается в изолированную подпапку (оставленные на раздаче игры не смешиваются), а `task.rename_control` автоматически патчит `NACP`/иконку/бейдж перед сжатием в блочный `NSZ`/`XCZ` (`NCZBLOCK` v2).
- 🌟 **Мульти-Control NCA и работа с уже готовыми файлами**: `patch_container_control_in_place_ext` теперь патчит все Control NCA и обновляет все соответствующие Meta CNMT NCA, определяет формат выходного контейнера по расширению `output_path` и убирает двойное наложение бейджей. В параметрах задач добавлена кнопка «Применить сейчас» (`apply_task_control_now`), в Control Studio - автозагрузка метаданных и иконки (`read_control_metadata`) с живым предпросмотром бейджа, добавлена поддержка `.cia` и `Z3DS` (`.zcci`/`.zcxi`/`.zcia`) в переименовании и патчере.
- 🌟 **Информация (Каталог) и Библиотека игр**: в `load_all_library_games` добавлено слияние всех базовых игр Switch из `nutdb.json.zst` (~14 000+ записей поверх `catalogs.zst`), `sync_titledb_online` теперь скачивает `versions.json` для реального сравнения `version_code`, добавлены парсинг `+ND` DLC-тегов, расширенный `extract_display_version` (`[1.2.3]`, `+ 5 DLC`), нормализованное сопоставление имен, синхронизация Пропуск/Снять пропуск по Base TitleID, кнопка «Применить версию», плашки `RUS`/`MOD`/релиз/обновление/`+N DLC`, раскрываемый список недостающих DLC с копированием, скриншоты, кнопки «Сохранить обложку», «Копировать данные», «В очередь», «DBI», и отметки `OWNED`/`UPD` в Библиотеке игр.
- 🌟 **Полировка UI и нулевые предупреждения**: устранен наезд выпадающего списка `NSZ` на кнопку `(?)` при ширине `1280px` (кнопка справки 3DS скрыта для Switch/Switch 2, `.storm-select-wrap` получил `flex-shrink: 0` и точные ширины), добавлены все 15 форматов 3DS, плашка `SAVES` в задачах, иконки/экономия/удаление и повтор по исходным `input_paths` в Истории, кастомные контролы в калькуляторе Инструкции, валидация `.ncz` в режиме Проверки и устранены все 7 предупреждений компиляции Rust под Android.

<details>

<summary><b>📋 Полный список изменений (16 языков)</b></summary>

### Deutsch
- Vollstaendiger RuTracker-Workflow (`Umbenennen -> Seeden -> Block-NSZ`): `camelCase`/`PascalCase` `RuTrackerSlotPlan`, eigenes `outputFilename`-Feld, isolierte Download-Unterordner, Index+Dateiname-`fileSlotMap`, `NACP`-Patch vor der `NSZ`/`XCZ`-Komprimierung.
- Multi-Control-NCA-Patching, Live-Metadaten-Vorschau im Control Studio, `.cia`/`Z3DS`-Unterstuetzung, `apply_task_control_now` fuer bestehende Dateien, kein doppeltes Badge.
- Katalog & Bibliothek: Merge aller Basis-Switch-Titel aus `nutdb.json.zst`, `versions.json`-Versionspruefung, `+ND`-DLC-Tags, Synchronisierung von Skip/Unskip, Badges (`RUS`, `MOD`, `OWNED`, `UPD`, `+N DLC`), fehlende DLC-Liste, Screenshots, Toolbar-Fix bei `1280px`, alle 15 3DS-Formate, Verlaufs-Icons/Loeschen, NCZ-Verifizierung und 0 Rust-Warnungen.

### English
- Complete RuTracker -> Rename -> Keep Seeding -> Block NSZ pipeline: `RuTrackerSlotPlan` accepts both `camelCase` and `PascalCase` (incl. `outputFilename`, `titleEn`, `titleRu`, `publisher`, `iconPath`, `badgePreset`, `audioPath`), isolated per-torrent download subfolders, index+filename `fileSlotMap` matching, and automatic Control NCA patching before block `NSZ`/`XCZ` compression.
- Existing-file rename & metadata upgrades: multi-Control NCA and matching Meta CNMT updating, `output_path`-based container header format, single-pass badge overlay, `read_control_metadata` auto-load with live badge preview in Control Studio, `apply_task_control_now` in Tasks, and `.cia`/Z3DS (`.zcci`/`.zcxi`/`.zcia`) rename/patch support.
- Catalog & Game Library upgrades: merges ~14,000+ base Switch titles from `nutdb.json.zst` into `CACHED_LIBRARY`, downloads `versions.json` for real `version_code` outdated detection, parses `+ND` DLC tags and bracketed versions/DLC counts in RuTracker, syncs Skip/Unskip by Base TitleID without losing badges, adds rich badges (`RUS`, `MOD`, release date, `OWNED`, `UPD`, `+N DLC`), missing DLC list copy, screenshots, Save Cover, Copy Details, Queue and DBI buttons.
- UI & quality polish: fixes `1280px` toolbar `NSZ`/`(?)` overlap (hides 3DS guide on Switch/Switch 2, `flex-shrink: 0` on `.storm-select-wrap`), expands 3DS format list to all 15 formats, adds `SAVES` pill, History icons/savings/delete/original `input_paths` re-run, styled Guide estimator controls, `.ncz` verification check, and clears all 7 non-Windows Android Rust warnings.

### Español
- Flujo completo RuTracker -> Renombrar -> Compartir -> NSZ por bloques (`camelCase`/`PascalCase`, `outputFilename`, subcarpetas por torrent, parche `NACP` antes de comprimir).
- Parche multi-Control NCA, vista previa en Control Studio, soporte `.cia`/`Z3DS`, `apply_task_control_now` y sin doble insignia.
- Catalogo y Biblioteca mejorados (merge de `nutdb.json.zst`, `versions.json`, etiquetas `+ND`, `RUS`/`MOD`/`OWNED`/`UPD`, lista de DLC faltantes, fix de barra a `1280px`, 15 formatos 3DS, verificacion `.ncz`, 0 advertencias Rust).

### Français
- Flux RuTracker complet -> Renommer -> Seeder -> NSZ par blocs (`camelCase`/`PascalCase`, `outputFilename`, sous-dossiers isoles, patch `NACP` avant compression).
- Patch multi-Control NCA, chargement auto et apercu badge dans Control Studio, support `.cia`/`Z3DS`, `apply_task_control_now`.
- Catalogue et Bibliotheque enrichis (fusion `nutdb.json.zst`, `versions.json`, badges `RUS`/`MOD`/`OWNED`/`UPD`/`+N DLC`, liste DLC manquants, correctif barre `1280px`, 15 formats 3DS, verification `.ncz`, 0 avertissement Rust).

### Italiano
- Flusso RuTracker completo -> Rinomina -> Seed -> NSZ a blocchi (`camelCase`/`PascalCase`, `outputFilename`, sottocartelle isolate, patch `NACP` prima della compressione).
- Patch multi-Control NCA, anteprima badge in Control Studio, supporto `.cia`/`Z3DS`, `apply_task_control_now`.
- Catalogo e Libreria potenziati (`nutdb.json.zst`, `versions.json`, badge `RUS`/`MOD`/`OWNED`/`UPD`/`+N DLC`, DLC mancanti, fix toolbar `1280px`, 15 formati 3DS, verifica `.ncz`, 0 avvisi Rust).

### Português (Brasil)
- Fluxo completo RuTracker -> Renomear -> Semear -> NSZ em blocos (`camelCase`/`PascalCase`, `outputFilename`, subpastas isoladas, patch `NACP` antes de compactar).
- Patch multi-Control NCA, pre-visualizacao no Control Studio, suporte `.cia`/`Z3DS`, `apply_task_control_now`.
- Catalogo e Biblioteca aprimorados (`nutdb.json.zst`, `versions.json`, selos `RUS`/`MOD`/`OWNED`/`UPD`/`+N DLC`, lista de DLCs faltantes, ajuste `1280px`, 15 formatos 3DS, verificacao `.ncz`, 0 avisos Rust).

### Tiếng Việt
- Hoan thien quy trinh RuTracker -> Doi ten -> Seed -> NSZ theo khoi (`camelCase`/`PascalCase`, `outputFilename`, thu muc con rieng, patch `NACP` truoc khi nen).
- Patch da Control NCA, xem truoc badge trong Control Studio, ho tro `.cia`/`Z3DS`, `apply_task_control_now`.
- Nang cap Danh muc va Thu vien (`nutdb.json.zst`, `versions.json`, huy hieu `RUS`/`MOD`/`OWNED`/`UPD`/`+N DLC`, danh sach DLC thieu, sua thanh cong cu `1280px`, 15 dinh dang 3DS, kiem tra `.ncz`, 0 canh bao Rust).

### Беларуская
- Поўны сцэнар RuTracker -> перайменаванне -> раздача -> блокавы NSZ (ізаляваныя падпапкі, `outputFilename`, патч `NACP` перад сціскам).
- Мульты-Control NCA, аўтазагрузка і перадпрагляд бейджа ў Control Studio, падтрымка `.cia`/`Z3DS`, `apply_task_control_now`.
- Аб'яднанне `nutdb.json.zst` у Бібліятэку, праверка версій `versions.json`, плашкі `RUS`/`MOD`/`OWNED`/`UPD`/`+N DLC`, выпраўленне тулбара `1280px`, 15 фарматаў 3DS, 0 папярэджанняў Rust.

### Українська
- Повний сценарій RuTracker -> перейменування -> роздача -> блочний NSZ (ізольовані підпапки, `outputFilename`, патч `NACP` перед стисненням).
- Мульти-Control NCA, автозавантаження і попередній перегляд бейджа в Control Studio, підтримка `.cia`/`Z3DS`, `apply_task_control_now`.
- Об'єднання `nutdb.json.zst` у Бібліотеку, перевірка версій `versions.json`, плашки `RUS`/`MOD`/`OWNED`/`UPD`/`+N DLC`, виправлення тулбара `1280px`, 15 форматів 3DS, 0 попереджень Rust.

### اردو
- مکمل RuTracker -> نام تبدیل -> سیڈنگ -> بلاک NSZ ورک فلو (`outputFilename`، الگ ذیلی فولڈرز، کمپریشن سے پہلے `NACP` پیچ)۔
- ملٹی Control NCA، Control Studio لائیو پیش نظارہ، `.cia`/`Z3DS` سپورٹ اور `apply_task_control_now`۔
- `nutdb.json.zst` انضمام، `versions.json` اپڈیٹ چیک، `RUS`/`MOD`/`OWNED`/`UPD` بیجز اور `1280px` ٹول بار کی درستگی۔

### العربية
- مسار RuTracker الكامل -> اعادة التسمية -> المشاركة -> NSZ بالكتل (`outputFilename`، مجلدات فرعية معزولة، تعديل `NACP` قبل الضغط).
- دعم multi-Control NCA، معاينة فورية في Control Studio، دعم `.cia`/`Z3DS` و`apply_task_control_now`.
- دمج `nutdb.json.zst` في المكتبة، فحص `versions.json`، شارات `RUS`/`MOD`/`OWNED`/`UPD`/`+N DLC`، واصلاح شريط `1280px` مع 0 تحذيرات Rust.

### हिन्दी
- पूर्ण RuTracker -> नाम बदलें -> सीडिंग -> ब्लॉक NSZ फ़्लो (`outputFilename`, अलग सबफ़ोल्डर, संपीड़न से पहले `NACP` पैच)।
- मल्टी-Control NCA, Control Studio लाइव प्रीव्यू, `.cia`/`Z3DS` सपोर्ट और `apply_task_control_now`।
- `nutdb.json.zst` मर्ज, `versions.json` अपडेट जांच, `RUS`/`MOD`/`OWNED`/`UPD`/`+N DLC` बैज, `1280px` टूलबार सुधार और 0 Rust चेतावनियां।

### বাংলা
- সম্পূর্ণ RuTracker -> রিনেম -> সিডিং -> ব্লক NSZ প্রবাহ (`outputFilename`, আলাদা সাবফোল্ডার, কম্প্রেশনের আগে `NACP` প্যাচ)।
- মাল্টি-Control NCA, Control Studio লাইভ প্রিভিউ, `.cia`/`Z3DS` সমর্থন এবং `apply_task_control_now`।
- `nutdb.json.zst` মার্জ, `versions.json` ভার্সন যাচাই, `RUS`/`MOD`/`OWNED`/`UPD`/`+N DLC` ব্যাজ, `1280px` টুলবার ফিক্স ও 0 Rust সতর্কবার্তা।

### 日本語
- RuTracker -> 内部名変更/出力ファイル名指定 -> シード維持 -> ブロックNSZ変換を完全連携（`camelCase`/`PascalCase`、`outputFilename`、トレント別サブフォルダ、圧縮前`NACP`パッチ）。
- マルチControl NCA対応、Control Studio自動読込とライブバッジプレビュー、`.cia`/`Z3DS`対応、`apply_task_control_now`。
- `nutdb.json.zst`のSwitch全タイトル統合、`versions.json`による実バージョン比較、`RUS`/`MOD`/`OWNED`/`UPD`/`+N DLC`バッジ、不足DLC一覧、`1280px`ツールバー修正、3DS全15形式、`.ncz`検証、Rust警告0件。

### 简体中文
- 打通 RuTracker -> 修改内部名称与输出文件名 -> 保持做种 -> 块压缩 NSZ 完整流程（兼容 `camelCase`/`PascalCase`、`outputFilename`、按种子隔离目录、压缩前自动应用 `NACP` 补丁）。
- 支持多 Control NCA 与对应 Meta CNMT 同步更新，Control Studio 自动读取元数据并实时预览徽章，支持 `.cia`/`Z3DS` 与 `apply_task_control_now`，修复双重徽章叠加。
- 游戏库合并 `nutdb.json.zst` 全部 Switch 基础游戏，接入 `versions.json` 版本检查，强化 `RUS`/`MOD`/`OWNED`/`UPD`/`+N DLC` 徽章与缺失 DLC 列表，修复 `1280px` 工具栏重叠，补齐 15 种 3DS 格式与 `.ncz` 校验，清零 Rust 警告。

</details>

<details>

<summary><b>🌐 English Changelog (click to expand)</b></summary>

- 🔸 Fixed the complete RuTracker -> internal rename + custom output filename -> keep seeding -> block NSZ flow (`camelCase`/`PascalCase` `RuTrackerSlotPlan`, `outputFilename` field, isolated per-torrent subfolders, index+filename `fileSlotMap`, automatic Control NCA patching prior to block `NSZ`/`XCZ` compression).
- 🔸 Upgraded existing-file metadata editing: multi-Control NCA & matching Meta CNMT updates, `output_path`-aware container headers, single-pass badge overlay, Control Studio auto-load + live badge preview, `apply_task_control_now` in Tasks, and `.cia`/Z3DS rename/patch support.
- 🔸 Upgraded Catalog & Game Library: merged ~14,000+ base Switch games from `nutdb.json.zst`, added `versions.json` outdated detection, `+ND` DLC tag & bracketed version/DLC parsing, Base TitleID Skip/Unskip sync, rich badges (`RUS`, `MOD`, `OWNED`, `UPD`, `+N DLC`), missing DLC list copy, screenshots, Save Cover, Copy Details, Queue and DBI buttons.
- 🔸 Fixed `1280px` toolbar `NSZ`/`(?)` overlap, added all 15 3DS formats, `SAVES` pill, History icons/savings/delete/original `input_paths` re-run, styled Guide controls, `.ncz` verification, and cleared all 7 non-Windows Android Rust warnings.

</details>

<details>

<summary><b>📦 Файлы и вложения к релизу (нажмите, чтобы развернуть)</b></summary>

- 📁 **Прикреплённые файлы**: Исполняемые файлы, инсталляторы и архивы доступны в секции **Assets** ниже.
- 🛡️ **Контроль целостности**: Все бинарные файлы собраны из официального исходного кода и проверены перед публикацией.
- 💻 **Установка**: Скачайте соответствующий архив/инсталлятор из списка Assets и следуйте стандартным инструкциям.

</details>
