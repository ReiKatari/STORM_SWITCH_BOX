> 💡 **Релиз 10.6.0** - *Полный паритет с 9.0.1: поштучное управление задачами, CLI-флаги, автозапуск Watch Folder, патчер Switch 2, нативные 3DS HardPatch и многораздельный CIA с SMDH, все 19 систем Библиотеки игр, точный дифф DLC по TitleID, интерактивный симулятор группировки и 100% обновление всех модалок, RuTracker и Android*

---

### 🚀 Ключевые изменения и улучшения

- 🌟 **Задачи, CLI, Watch Folder и Switch 2**: поштучные `Пауза`/`Продолжить`/`Отменить` на строке задачи, кликабельное окно списка файлов с удалением отдельных входов, контекстное меню строки (`BuildMode`, студия, инспектор, папка, повтор), переключаемые колонки `RomFS`/`ExeFS`/`Saves` и сохранение ширин столбцов; разбор `--action`/`--format` и пересылка нескольких файлов через `/api/open-arg`; Watch Folder с архивами `.zip`/`.7z`/`.rar`, действием `compress`, форматом `nup` и автозапуском очереди; патчер эмулятора Switch 2 (`19.2 -> 31.25 MHz`), восстановление `.bak`, авто-поиск ключей Switch 2, 11 пресетов прошивки `RsvCap` и быстрое открытие папок обложек/логов/патчей.
- 🌟 **Нативный 3DS-движок и Switch-конвейер**: многораздельный `build_cia_from_ncchs` с секцией Meta `0x3AC0` (`SMDH`), потоковые патчеры `SMDH`/`BCWAV` с автоматическим расширением `ExeFS` и сдвигом `RomFS`, чистый Rust `hard_patch_3ds_native` с пересборкой `IVFC` (работает на Android без `.exe`), структурированная распаковка Switch (`basedata/exefs`, `basedata/romfs`, `control`, `dlcdata`), удаление всех `input_paths` в мульти-контенте, комбинируемые мульти-бейджи, поля `ModNameRomFs`/`ModNameExeFs` и NACP `rating_age`/`video_capture` (`0x3035 == 2`)/`save_data_size`.
- 🌟 **Библиотека игр (19 систем), Каталог и Диалоги**: добавлены `Nintendo Color TV-Game` (5) и `Nintendo Game & Watch` (59), кнопки `Сбросить фильтры` и `Обновить базу`, размеры страницы `192` и `Все` с чанкованной отрисовкой, точный дифф установленных и недостающих DLC по TitleID (`0xFFFF_FFFF_FFFF_E000`), `version_overrides`, контекстное меню карточки каталога и копирование обложки в буфер обмена (`CF_DIB`); в модалках - фильтры `Control`/`Container` и пакетное извлечение в Inspector, выбор папки и `Quick Trim and Decrypt` в Auditor, режим `XCI`/`XCZ` в Multi-Cart, категории в Кодах ошибок и drag-and-drop симулятор группировки в Инструкции.
- 🌟 **RuTracker, Android и 16 языков**: ручные `extra_links` на слот, дерево категорий (`CategoryGroups`), `StitchDlcUnlocker`, `AppendAutoTags`, `Auto-split games`, свернуть/развернуть все слоты, перестановка очереди вверх/вниз, `Оставить всё на раздаче`, живой `AutoHeadroom` по `observed_peak_bps`; на Android - восстановление раздач при старте, асинхронный `METADATA_RECEIVED` для `onlyFiles` на magnet, резерв полосы пропускания и JNI-мост `AndroidArchiveExtractor` (7-Zip-JBinding) для `.7z`/`.rar`; синхронизация 16 языков (`588` ключей в каждом).

<details>

<summary><b>📋 Полный список изменений (16 языков)</b></summary>

### Deutsch
- Volle 9.0.1-Paritaet: Aufgaben-Einzelsteuerung (Pause/Fortsetzen/Abbrechen), klickbare Dateiliste, Kontextmenue, Spaltenbreiten, CLI `--action`/`--format`, Watch-Folder-Autostart inkl. `.zip`/`.7z`/`.rar`, Switch-2-Emulator-Patcher (`19.2 -> 31.25 MHz`) und 11 `RsvCap`-Presets.
- Natives 3DS-HardPatch mit `IVFC`-Rebuild, Mehrpartitions-CIA mit `0x3AC0`-SMDH-Meta, Streaming-Patcher mit `ExeFS`-Erweiterung, strukturiertes Switch-Entpacken, Multi-Badges und NACP-Metadaten (`0x3035 == 2`).
- Bibliothek mit allen 19 Systemen (inkl. TVG und Game and Watch), Reset/Refresh-DB, `192`/`Alle`, exakter DLC-TitleID-Diff, Catalog-Kontextmenue, Inspector-Bulk-Extrakt, Auditor-Quick-Fix, Multi-Cart `XCI`/`XCZ`, Fehlercode-Kategorien und Drag-and-Drop-Simulator.
- RuTracker (`extra_links`, Kategorienbaum, `Auto-split`, Queue-Sortierung, Live-`AutoHeadroom`), Android-Seeding-Wiederherstellung, `METADATA_RECEIVED`-`onlyFiles`, JNI-7-Zip-Bridge und 16 Sprachen (`588` Schluessel).

### English
- Full 9.0.1 parity: per-task Pause/Resume/Cancel, clickable file list with per-file removal, row context menu, `RomFS`/`ExeFS`/`Saves` columns and saved widths, CLI `--action`/`--format` multi-file forwarding, Watch Folder archives and auto-start, Switch 2 emulator patcher (`19.2 -> 31.25 MHz`), `.bak` restore, key auto-detect, and 11 FW `RsvCap` presets.
- Native 3DS multi-partition CIA (`0x3AC0` SMDH Meta), streaming SMDH/BCWAV patchers with `ExeFS` growth, pure-Rust `hard_patch_3ds_native` (`IVFC` rebuild), structured Switch unpack, multi-input `delete_source`, combinable multi-badges, `ModNameRomFs`/`ModNameExeFs`, and NACP `rating_age`/`video_capture` (`0x3035 == 2`)/`save_data_size`.
- Library with all 19 Nintendo systems (incl. Color TV-Game and Game and Watch), Reset/Refresh DB, `192`/`All` chunked paging, exact Horizon DLC TitleID diff, `version_overrides`, Catalog context menu and `CF_DIB` cover copy, Inspector `Control`/`Container` bulk extract, Auditor folder browse and Quick Trim and Decrypt, Multi-Cart `XCI`/`XCZ`, Error Codes categories, and interactive Guide Grouping Simulator.
- RuTracker (`extra_links`, `CategoryGroups`, `StitchDlcUnlocker`, `AppendAutoTags`, Auto-split, collapse/expand, Move Up/Down, Keep all seeding, live `AutoHeadroom`), Android persisted seeding restore, async `METADATA_RECEIVED` `onlyFiles`, JNI `AndroidArchiveExtractor` bridge, and 16-language parity (`588` keys each).

### Español
- Paridad total con 9.0.1: controles por tarea, menu contextual, CLI `--action`/`--format`, inicio automatico en Watch Folder, parche Switch 2 (`19.2 -> 31.25 MHz`) y 11 presets `RsvCap`.
- CIA multiparticion con Meta SMDH `0x3AC0`, parcheadores en streaming y `hard_patch_3ds_native`, extraccion estructurada Switch, multi-insignias y campos NACP (`0x3035 == 2`).
- Biblioteca con 19 sistemas, Reset/Refresh DB, `192`/`Todos`, diff exacto de DLC por TitleID, menu contextual de Catalogo, Inspector masivo, Auditor rapido, Multi-Cart `XCI`/`XCZ`, filtros de errores y simulador interactivo.
- RuTracker avanzado, restauracion de seed y `onlyFiles` en Android, puente JNI 7-Zip y 16 idiomas (`588` claves).

### Français
- Parite complete 9.0.1 : controles par tache, menu contextuel, CLI `--action`/`--format`, demarrage auto Watch Folder, patch Switch 2 (`19.2 -> 31.25 MHz`) et 11 presets `RsvCap`.
- CIA multipartitions avec Meta SMDH `0x3AC0`, patchers streaming et `hard_patch_3ds_native`, extraction Switch structuree, multi-badges et metadonnees NACP (`0x3035 == 2`).
- Bibliotheque 19 systemes, Reset/Refresh DB, `192`/`Tous`, diff DLC exact par TitleID, menu contextuel Catalogue, extraction groupee Inspector, Auditor rapide, Multi-Cart `XCI`/`XCZ`, filtres erreurs et simulateur interactif.
- RuTracker complet, reprise seed et `onlyFiles` Android, pont JNI 7-Zip et 16 langues (`588` cles).

### Italiano
- Parita completa 9.0.1: controlli per attivita, menu contestuale, CLI `--action`/`--format`, avvio automatico Watch Folder, patch Switch 2 (`19.2 -> 31.25 MHz`) e 11 preset `RsvCap`.
- CIA multipartizione con Meta SMDH `0x3AC0`, patcher streaming e `hard_patch_3ds_native`, estrazione Switch strutturata, multi-badge e NACP (`0x3035 == 2`).
- Libreria a 19 sistemi, Reset/Refresh DB, `192`/`Tutti`, diff DLC esatto per TitleID, menu contestuale Catalogo, estrazione massiva Inspector, Auditor rapido, Multi-Cart `XCI`/`XCZ`, categorie errori e simulatore drag-and-drop.
- RuTracker completo, ripristino seed e `onlyFiles` su Android, bridge JNI 7-Zip e 16 lingue (`588` chiavi).

### Português (Brasil)
- Paridade total com 9.0.1: controle por tarefa, menu de contexto, CLI `--action`/`--format`, inicio automatico Watch Folder, patch Switch 2 (`19.2 -> 31.25 MHz`) e 11 presets `RsvCap`.
- CIA multiparticao com Meta SMDH `0x3AC0`, patchers streaming e `hard_patch_3ds_native`, extracao Switch estruturada, multi-selos e NACP (`0x3035 == 2`).
- Biblioteca com 19 sistemas, Reset/Refresh DB, `192`/`Todos`, diff exato de DLC por TitleID, menu de contexto no Catalogo, extracao em lote no Inspector, Auditor rapido, Multi-Cart `XCI`/`XCZ`, filtros de erro e simulador interativo.
- RuTracker completo, retomada de seed e `onlyFiles` no Android, ponte JNI 7-Zip e 16 idiomas (`588` chaves).

### Tiếng Việt
- Tuong dong day du voi 9.0.1: dieu khien tung tac vu, menu ngu canh, CLI `--action`/`--format`, tu chay Watch Folder, patch Switch 2 (`19.2 -> 31.25 MHz`) va 11 preset `RsvCap`.
- CIA da phan vung kem Meta SMDH `0x3AC0`, patcher streaming va `hard_patch_3ds_native`, giai nen Switch co cau truc, da huy hieu va NACP (`0x3035 == 2`).
- Thu vien 19 he may, Reset/Refresh DB, `192`/`Tat ca`, doi chieu DLC chinh xac theo TitleID, menu Catalog, trich xuat hang loat Inspector, Auditor nhanh, Multi-Cart `XCI`/`XCZ`, bo loc ma loi va trinh mo phong keo tha.
- RuTracker nang cao, khoi phuc seed va `onlyFiles` Android, cau JNI 7-Zip va 16 ngon ngu (`588` khoa).

### Беларуская
- Поўны парытэт з 9.0.1: паштучнае кіраванне задачамі, кантэкстнае меню, CLI `--action`/`--format`, аўтазапуск Watch Folder, патчар Switch 2 (`19.2 -> 31.25 MHz`) і 11 прэсетаў `RsvCap`.
- Шматпадзельны CIA з Meta `0x3AC0` (`SMDH`), паточныя патчары і `hard_patch_3ds_native`, структураваная распакоўка Switch, мульты-бэйджу і NACP (`0x3035 == 2`).
- Бібліятэка на 19 сістэм, Скід/Абнаўленне базы, `192`/`Усе`, дакладны дыф DLC па TitleID, кантэкстнае меню Каталога, пакетны Inspector, хуткі Auditor, Multi-Cart `XCI`/`XCZ`, катэгорыі памылак і інтэрактыўны сімулятар.
- RuTracker, аднаўленне раздач і `onlyFiles` на Android, JNI-мост 7-Zip і 16 моў (`588` ключоў).

### Українська
- Повний паритет з 9.0.1: поштучне керування задачами, контекстне меню, CLI `--action`/`--format`, автозапуск Watch Folder, патчер Switch 2 (`19.2 -> 31.25 MHz`) і 11 пресетів `RsvCap`.
- Багатороздільний CIA з Meta `0x3AC0` (`SMDH`), потокові патчери та `hard_patch_3ds_native`, структурована розпаковка Switch, мульти-бейджі і NACP (`0x3035 == 2`).
- Бібліотека на 19 систем, Скинути/Оновити базу, `192`/`Всі`, точний диф DLC за TitleID, контекстне меню Каталогу, пакетний Inspector, швидкий Auditor, Multi-Cart `XCI`/`XCZ`, категорії помилок та інтерактивний симулятор.
- RuTracker, відновлення роздач і `onlyFiles` на Android, JNI-міст 7-Zip і 16 мов (`588` ключів).

### اردو
- 9.0.1 کے ساتھ مکمل مطابقت: فی ٹاسک کنٹرول، کانٹیکسٹ مینو، CLI `--action`/`--format`، Watch Folder آٹو اسٹارٹ، Switch 2 پیچر (`19.2 -> 31.25 MHz`) اور 11 `RsvCap` پری سیٹس۔
- ملٹی پارٹیشن CIA (`0x3AC0` SMDH Meta)، اسٹریمنگ پیچرز، `hard_patch_3ds_native`، منظم Switch ان پیک اور NACP (`0x3035 == 2`)۔
- 19 سسٹمز کی لائبریری، ری سیٹ/ریفریش ڈی بی، `192`/`سب`، درست DLC TitleID موازنہ، کیٹلاگ مینو، Inspector بیچ ایکسٹریکٹ، Auditor کوئیک فکس، Multi-Cart `XCI`/`XCZ` اور سمیولیٹر۔
- RuTracker اپ گریڈ، Android سیڈنگ بحالی، `onlyFiles`، JNI 7-Zip برج اور 16 زبانیں (`588` کلیدیں)۔

### العربية
- تطابق كامل مع 9.0.1: تحكم بكل مهمة، قائمة سياق، معاملات CLI `--action`/`--format`، تشغيل تلقائي لـ Watch Folder، باتش Switch 2 (`19.2 -> 31.25 MHz`) و11 اعداد `RsvCap`.
- ملفات CIA متعددة الاقسام مع Meta `0x3AC0` (`SMDH`)، تعديل متدفق و`hard_patch_3ds_native`، فك Switch منظم، شارات متعددة وبيانات NACP (`0x3035 == 2`).
- مكتبة بـ 19 نظاما، اعادة تعيين/تحديث القاعدة، `192`/`الكل`، مقارنة DLC الدقيقة عبر TitleID، قائمة الكتالوج، استخراج جماعي Inspector، Auditor سريع، Multi-Cart `XCI`/`XCZ` ومحاكي التجميع.
- ميزات RuTracker الكاملة، استئناف البذر و`onlyFiles` على Android، جسر JNI 7-Zip و16 لغة (`588` مفتاحا).

### हिन्दी
- 9.0.1 के साथ पूर्ण समानता: प्रति-कार्य नियंत्रण, कॉन्टेक्स्ट मेनू, CLI `--action`/`--format`, Watch Folder ऑटो-स्टार्ट, Switch 2 पैचर (`19.2 -> 31.25 MHz`) और 11 `RsvCap` प्रीसेट।
- मल्टी-पार्टीशन CIA (`0x3AC0` SMDH Meta), स्ट्रीमिंग पैचर, `hard_patch_3ds_native`, संरचित Switch अनपैक और NACP (`0x3035 == 2`)।
- 19 सिस्टम लाइब्रेरी, रीसेट/रीफ्रेश DB, `192`/`सभी`, सटीक DLC TitleID तुलना, कैटलॉग मेनू, बैच Inspector, त्वरित Auditor, Multi-Cart `XCI`/`XCZ` और ड्रैग-एंड-ड्रॉप सिमुलेटर।
- RuTracker, Android सीडिंग पुनर्स्थापना, `onlyFiles`, JNI 7-Zip ब्रिज और 16 भाषाएं (`588` कुंजियां)।

### বাংলা
- 9.0.1-এর সাথে পূর্ণ সামঞ্জস্য: প্রতিটি কাজের নিয়ন্ত্রণ, কনটেক্সট মেনু, CLI `--action`/`--format`, Watch Folder অটো-স্টার্ট, Switch 2 প্যাচার (`19.2 -> 31.25 MHz`) ও 11টি `RsvCap` প্রিসেট।
- মাল্টি-পার্টিশন CIA (`0x3AC0` SMDH Meta), স্ট্রিমিং প্যাচার, `hard_patch_3ds_native`, সাজানো Switch আনপ্যাক ও NACP (`0x3035 == 2`)।
- 19টি সিস্টেম লাইব্রেরি, রিসেট/রিফ্রেশ DB, `192`/`সব`, সঠিক DLC TitleID তুলনা, ক্যাটালগ মেনু, ব্যাচ Inspector, দ্রুত Auditor, Multi-Cart `XCI`/`XCZ` ও সিমুলেটর।
- RuTracker, Android সিডিং পুনরুদ্ধার, `onlyFiles`, JNI 7-Zip ব্রিজ এবং 16টি ভাষা (`588`টি কী)।

### 日本語
- 9.0.1との完全パリティ実装：個別タスク制御、右クリックメニュー、CLI `--action`/`--format`、Watch Folder自動開始、Switch 2エミュレータパッチ（`19.2 -> 31.25 MHz`）、11種`RsvCap`プリセット。
- マルチパーティションCIA（`0x3AC0` SMDH Meta）、ストリーミングSMDH/BCWAVパッチ、`hard_patch_3ds_native`（`IVFC`再構築）、構造化Switch展開、複数バッジ、NACP（`0x3035 == 2`）。
- 19機種ライブラリ（TVG/Game and Watch追加）、リセット/DB再読込、`192`/`すべて`表示、DLC TitleID厳密差分、カタログ右クリック、Inspector一括抽出、Auditorクイック修正、Multi-Cart `XCI`/`XCZ`、エラーコード分類、D&Dグルーピングシミュレータ。
- RuTracker強化、Androidシード自動復元、`onlyFiles`非同期適用、JNI 7-Zipブリッジ、16言語（各`588`キー）。

### 简体中文
- 实现与 9.0.1 的完整功能对齐：单任务暂停/继续/取消、任务右键菜单与文件列表弹窗、CLI `--action`/`--format` 多文件转发、监视文件夹自动压缩启动、Switch 2 模拟器补丁（`19.2 -> 31.25 MHz`）及 11 个 `RsvCap` 预设。
- 原生多分区 CIA 构建（含 `0x3AC0` SMDH Meta）、流式 SMDH/BCWAV 补丁及 ExeFS 自动扩容、纯 Rust `hard_patch_3ds_native`（含 IVFC 重建）、结构化 Switch 解包、组合多徽章及 NACP 扩展字段（`0x3035 == 2`）。
- 19 大任天堂系统游戏库（补全 TVG 与 Game and Watch）、重置筛选与刷新数据库、`192`/`全部` 分块渲染、精确 DLC TitleID 差异比对、目录右键菜单与剪贴板复制封面、Inspector 批量提取、Auditor 一键修剪解密、Multi-Cart `XCI`/`XCZ`、错误码分类筛选与拖拽分组模拟器。
- RuTracker 增强（`extra_links`、分类树、自动拆分、队列排序、实时 `AutoHeadroom`）、Android 持久化做种恢复、磁力 `onlyFiles` 异步应用、JNI 7-Zip 解压桥及 16 种语言完整同步（各 `588` 键）。

</details>

<details>

<summary><b>🌐 English Changelog (click to expand)</b></summary>

- 🔸 Full 9.0.1 parity across Tasks, CLI `--action`/`--format` forwarding, Watch Folder archives and auto-start, Switch 2 emulator `.exe` timer patcher (`19.2 -> 31.25 MHz`), `.bak` restore, key auto-detection, and 11 FW `RsvCap` presets.
- 🔸 Native 3DS multi-partition CIA (`0x3AC0` SMDH Meta), streaming SMDH/BCWAV patchers with `ExeFS` growth, pure-Rust `hard_patch_3ds_native` (`IVFC` rebuild), structured Switch unpack, multi-input safe `delete_source`, combinable multi-badges, `ModNameRomFs`/`ModNameExeFs`, and NACP `rating_age`/`video_capture` (`0x3035 == 2`)/`save_data_size`.
- 🔸 Game Library expanded to all 19 Nintendo systems (incl. Color TV-Game and Game and Watch) with Reset Filters, Refresh DB, and `192`/`All` chunked paging; exact Horizon DLC TitleID completeness; `version_overrides`; Catalog context menu and `CF_DIB` cover copy; upgraded Inspector, Auditor, Multi-Cart (`XCI`/`XCZ`), Error Codes, and interactive Guide Grouping Simulator.
- 🔸 Full RuTracker parity (`extra_links`, `CategoryGroups`, `StitchDlcUnlocker`, `AppendAutoTags`, Auto-split, collapse/expand, Move Up/Down, Keep all seeding, live `AutoHeadroom`), Android persisted seeding restore, async `METADATA_RECEIVED` `onlyFiles`, JNI `AndroidArchiveExtractor` bridge, and 16-language parity (`588` keys each).

</details>

<details>

<summary><b>📦 Файлы и вложения к релизу (нажмите, чтобы развернуть)</b></summary>

- 📁 **Прикреплённые файлы**: Исполняемые файлы, инсталляторы и архивы доступны в секции **Assets** ниже.
- 🛡️ **Контроль целостности**: Все бинарные файлы собраны из официального исходного кода и проверены перед публикацией.
- 💻 **Установка**: Скачайте соответствующий архив/инсталлятор из списка Assets и следуйте стандартным инструкциям.

</details>
