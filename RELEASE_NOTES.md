> 💡 **Релиз 10.6.1** - *Завершение 100% паритета с 9.0.1: автозапуск сидирования на Android, коды ошибок 3DS на 16 языках, умные 3DS-бандлы BCCI/BCXI/BCIA с titleinfo и корректный Z3DS <-> CIA, полноценный NSO0 .pchtxt с @nsobid-/LZ4/SHA-256, локальные скриншоты из Manual/Control NCA, поле Игроки, удаление слотов RuTracker, таргетированный Drag-and-Drop, пакетный DBI USB и LastOutPaths*

---

### 🚀 Ключевые изменения и улучшения

- 🌟 **3DS Z3DS <-> CIA и умные бандлы BCCI/BCXI/BCIA**: переработан конвейер `execute_3ds_task` для корректной кросс-конвертации `.zcci`/`.zcxi`/`.zcia` <-> `.cia`/`.3ds`/`.cci`/`.cxi` с патчингом SMDH/иконки/аудио до сжатия; `compress_to_z3ds` автоматически записывает 24-байтовый `titleinfo` и `smdh`; `create_3ds_bundle_smart` субконвертирует игру и обновления/DLC в `.zcci`/`.zcxi`/`.zcia` и формирует метаданные Azahar / STORM 3DS (`titleinfo`, `maxframesize`, `mainfile`, `bundler`, `date`).
- 🌟 **Полноценный патчер `.pchtxt` для NSO0, распаковка BkTR и мульти-пакетный NUP**: `apply_pchtxt_to_nso0` проверяет `@nsobid-` по `ModuleId` (`0x40..0x60`), распаковывает LZ4-сегменты (`.text`/`.rodata`/`.data`), корректно применяет `@flag offset_shift` (`+0x100`), `@stop` и пересчитывает SHA-256 сегментов (`0xA0`/`0xC0`/`0xE0`); распаковка Switch автоматически находит базовый контейнер в соседней папке для Update BkTR и сохраняет `basedata/control/`; Switch 2 `NUP` поддерживает многопакетную упаковку (`base/`, `updates/`, `dlc/`/`dlcdata/`) с общей SHA-256 дедупликацией; в 3DS Control Studio учитываются `ModNameRomFs`/`ModNameExeFs`.
- 🌟 **Скриншоты из NCA, Игроки в Библиотеке и 14 кодов ошибок 3DS**: сканер каталога извлекает до 5 локальных скриншотов из `Manual`/`Control` NCA RomFS; в `LibraryGame` и UI добавлено поле `Игроки` (`numberOfPlayers` для 11 124 игр Switch + TVG + Game & Watch); добавлены 14 кодов ошибок Nintendo 3DS / Luma3DS / FBI (`001-0502`..`ARM11-ErrDisp`) с полной локализацией на всех 16 языках (`618` ключей).
- 🌟 **Авто-старт сидирования Android, RuTracker, пакетный DBI USB и Drag-and-Drop**: `MainActivity.onCreate()` в фоне запускает `AndroidTorrentEngine.ensureStarted()` для автоматического восстановления раздач при старте, добавлено периодическое сохранение `TotalUploadedBytes` (Android + Windows), `seeding_dht.state` и DHT `get_peers` при `reannounce`; добавлена кнопка удаления слота RuTracker, таргетированный Drag-and-Drop на поля папки вывода (`#tpOutDir`), имени файла (`#tpOutFile`, слоты RuTracker) и локальных файлов, пакетная отправка всех файлов в DBI USB MTP и FTP, а также применение `LastOutPaths` в `add_paths_as_tasks`.

<details>

<summary><b>📋 Полный список изменений (16 языков)</b></summary>

### Deutsch
- Natives 3DS Z3DS <-> CIA Routing mit SMDH-Patch vor Z3DS-Komprimierung, 24B `titleinfo`/`smdh` und smarte `BCCI`/`BCXI`/`BCIA`-Bundles mit `titleinfo`/`maxframesize`.
- Vollstaendiger NSO0-`.pchtxt`-Patcher (`@nsobid-`, LZ4-Dekomprimierung, `+0x100`, SHA-256), BkTR-Basis-Suche im Ordner und Multi-Paket-NUP.
- Lokale Switch-Screenshots aus `Manual`/`Control` NCA RomFS, Feld `Spieler` in der Bibliothek und 14 3DS-/Luma3DS-/FBI-Fehlercodes in 16 Sprachen (`618` Schluessel).
- Android-Autostart fuer Seeding, RuTracker-Slot-Loeschen, gezieltes Drag-and-Drop auf Zielordner/Dateiname, Batch-DBI-USB/FTP und `LastOutPaths` in `add_paths_as_tasks`.

### English
- Native 3DS Z3DS <-> CIA conversion with pre-compression SMDH/icon/audio patching, 24-byte `titleinfo`/`smdh`, and smart `BCCI`/`BCXI`/`BCIA` bundles with `titleinfo`/`maxframesize`.
- Complete NSO0 `.pchtxt` patcher (`@nsobid-`, LZ4 segment decompression, `+0x100` offset shift, segment SHA-256 recomputation), sibling-folder Base search for Switch BkTR unpack, multi-package Switch 2 NUP packing, and 3DS `ModNameRomFs`/`ModNameExeFs` folding.
- Local Switch screenshots extracted from `Manual`/`Control` NCA RomFS, `Players` field in Game Library (11,124 Switch titles + TVG + Game and Watch), and 14 Nintendo 3DS / Luma3DS / FBI error codes across all 16 languages (`618` keys).
- Android startup seeding auto-resume from `MainActivity.onCreate()`, periodic `TotalUploadedBytes` flush, Windows `seeding_dht.state` + DHT `reannounce`, RuTracker per-slot delete button, targeted Drag-and-Drop onto output folder/filename inputs, batch DBI USB and FTP sending, and `LastOutPaths` in `add_paths_as_tasks`.

### Español
- Conversion nativa 3DS Z3DS <-> CIA con parcheo SMDH previo, `titleinfo`/`smdh` y paquetes `BCCI`/`BCXI`/`BCIA` con `titleinfo`/`maxframesize`.
- Parcheador NSO0 `.pchtxt` completo (`@nsobid-`, LZ4, `+0x100`, SHA-256), busqueda de Base en carpeta para BkTR y NUP multipaquete.
- Capturas locales desde `Manual`/`Control` NCA RomFS, campo `Jugadores` y 14 codigos de error 3DS/Luma3DS/FBI en 16 idiomas (`618` claves).
- Inicio automatico de seed en Android, boton eliminar ranura RuTracker, Drag-and-Drop directo en campos de salida, envio por lotes DBI USB/FTP y `LastOutPaths`.

### Français
- Conversion native 3DS Z3DS <-> CIA avec patch SMDH pre-compression, `titleinfo`/`smdh` et bundles `BCCI`/`BCXI`/`BCIA` avec `titleinfo`/`maxframesize`.
- Patcheur NSO0 `.pchtxt` complet (`@nsobid-`, LZ4, `+0x100`, SHA-256), recherche de Base voisine pour BkTR et NUP multi-paquets.
- Captures locales depuis `Manual`/`Control` NCA RomFS, champ `Joueurs` et 14 codes d'erreur 3DS/Luma3DS/FBI en 16 langues (`618` cles).
- Reprise automatique du seed sur Android, suppression de slot RuTracker, glisser-deposer cible sur dossier/nom de sortie, envoi par lots DBI USB/FTP et `LastOutPaths`.

### Italiano
- Conversione nativa 3DS Z3DS <-> CIA con patch SMDH prima della compressione, `titleinfo`/`smdh` e bundle `BCCI`/`BCXI`/`BCIA` con `titleinfo`/`maxframesize`.
- Patcher NSO0 `.pchtxt` completo (`@nsobid-`, LZ4, `+0x100`, SHA-256), ricerca Base nella cartella per BkTR e NUP multi-pacchetto.
- Screenshot locali da `Manual`/`Control` NCA RomFS, campo `Giocatori` e 14 codici errore 3DS/Luma3DS/FBI in 16 lingue (`618` chiavi).
- Ripresa automatica seed su Android, rimozione slot RuTracker, Drag-and-Drop su cartella/nome output, invio batch DBI USB/FTP e `LastOutPaths`.

### Português (Brasil)
- Conversao nativa 3DS Z3DS <-> CIA com patch SMDH antes da compressao, `titleinfo`/`smdh` e bundles `BCCI`/`BCXI`/`BCIA` com `titleinfo`/`maxframesize`.
- Patcher NSO0 `.pchtxt` completo (`@nsobid-`, LZ4, `+0x100`, SHA-256), busca de Base na pasta para BkTR e NUP multipacote.
- Capturas locais de `Manual`/`Control` NCA RomFS, campo `Jogadores` e 14 codigos de erro 3DS/Luma3DS/FBI em 16 idiomas (`618` chaves).
- Retomada automatica de seed no Android, remocao de slot RuTracker, Drag-and-Drop em campos de saida, envio em lote DBI USB/FTP e `LastOutPaths`.

### Tiếng Việt
- Chuyen doi 3DS Z3DS <-> CIA chuan voi patch SMDH truoc khi nen, `titleinfo`/`smdh` va goi `BCCI`/`BCXI`/`BCIA` kem `titleinfo`/`maxframesize`.
- Trinh va NSO0 `.pchtxt` day du (`@nsobid-`, LZ4, `+0x100`, SHA-256), tim Base cung thu muc cho BkTR va NUP da goi.
- Anh chup cuc bo tu `Manual`/`Control` NCA RomFS, truong `Nguoi choi` va 14 ma loi 3DS/Luma3DS/FBI tren 16 ngon ngu (`618` khoa).
- Tu dong tiep tuc seed tren Android, nut xoa khe RuTracker, keo tha vao thu muc/ten tep dau ra, gui hang loat DBI USB/FTP va `LastOutPaths`.

### Беларуская
- Натыўная канвертацыя 3DS Z3DS <-> CIA з патчам SMDH да сціску, `titleinfo`/`smdh` і разумныя бандлы `BCCI`/`BCXI`/`BCIA` з `titleinfo`/`maxframesize`.
- Поўны патчар NSO0 `.pchtxt` (`@nsobid-`, LZ4, `+0x100`, SHA-256), пошук Base у суседняй папцы для BkTR і шматпакетны NUP.
- Лакальныя скрыншоты з `Manual`/`Control` NCA RomFS, поле `Гульцы` і 14 кодаў памылак 3DS/Luma3DS/FBI на 16 мовах (`618` ключоў).
- Аўтазапуск раздач на Android, выдаленне слота RuTracker, таргетаваны Drag-and-Drop, пакетны DBI USB/FTP і `LastOutPaths`.

### Українська
- Нативна конвертація 3DS Z3DS <-> CIA з патчем SMDH до стискання, `titleinfo`/`smdh` та розумні бандли `BCCI`/`BCXI`/`BCIA` з `titleinfo`/`maxframesize`.
- Повноцінний патчер NSO0 `.pchtxt` (`@nsobid-`, LZ4, `+0x100`, SHA-256), пошук Base у папці для BkTR і багатопакетний NUP.
- Локальні скріншоти з `Manual`/`Control` NCA RomFS, поле `Гравці` та 14 кодів помилок 3DS/Luma3DS/FBI 16 мовами (`618` ключів).
- Автостарт сидування на Android, видалення слота RuTracker, цільовий Drag-and-Drop, пакетна відправка DBI USB/FTP та `LastOutPaths`.

### اردو
- مکمل 3DS Z3DS <-> CIA کنورژن (SMDH پیچ سمیت)، `titleinfo`/`smdh` اور `BCCI`/`BCXI`/`BCIA` بنڈلز۔
- مکمل NSO0 `.pchtxt` پیچر (`@nsobid-`، LZ4، `+0x100`، SHA-256)، BkTR بیس تلاش اور ملٹی پیکج NUP۔
- `Manual`/`Control` NCA RomFS سے مقامی اسکرین شاٹس، لائبریری میں `کھلاڑی` اور 16 زبانوں میں 14 3DS ایرر کوڈز (`618` کلیدیں)۔
- Android پر آٹو سیڈنگ، RuTracker سلاٹ حذف کرنا، ہدف شدہ Drag-and-Drop، بیچ DBI USB/FTP اور `LastOutPaths`۔

### العربية
- تحويل 3DS Z3DS <-> CIA مع تعديل SMDH قبل الضغط وبيانات `titleinfo`/`smdh` وحزم `BCCI`/`BCXI`/`BCIA`.
- باتش NSO0 `.pchtxt` كامل (`@nsobid-` وLZ4 و`+0x100` وSHA-256) والبحث التلقائي عن اللعبة الاساسية لـ BkTR وحزم NUP متعددة.
- استخراج لقطات شاشة محلية من `Manual`/`Control` NCA وحقل `اللاعبون` و14 رمز خطا لـ 3DS في 16 لغة (`618` مفتاحا).
- استئناف تلقائي للبذر على Android وحذف خانات RuTracker والسحب والافلات المباشر وارسال جماعي DBI USB/FTP و`LastOutPaths`.

### हिन्दी
- 3DS Z3DS <-> CIA रूपांतरण (संपीड़न से पहले SMDH पैच), `titleinfo`/`smdh` और स्मार्ट `BCCI`/`BCXI`/`BCIA` बंडल।
- पूर्ण NSO0 `.pchtxt` पैचर (`@nsobid-`, LZ4, `+0x100`, SHA-256), BkTR बेस खोज और मल्टी-पैकेज NUP।
- `Manual`/`Control` NCA RomFS से स्थानीय स्क्रीनशॉट, लाइब्रेरी में `खिलाड़ी` और 16 भाषाओं में 14 3DS त्रुटि कोड (`618` कुंजियां)।
- Android ऑटो-सीडिंग, RuTracker स्लॉट हटाना, टारगेटेड Drag-and-Drop, बैच DBI USB/FTP और `LastOutPaths`।

### বাংলা
- 3DS Z3DS <-> CIA রূপান্তর (সংকোচনের আগে SMDH প্যাচ), `titleinfo`/`smdh` এবং স্মার্ট `BCCI`/`BCXI`/`BCIA` বান্ডেল।
- সম্পূর্ণ NSO0 `.pchtxt` প্যাচার (`@nsobid-`, LZ4, `+0x100`, SHA-256), BkTR বেস অনুসন্ধান ও মাল্টি-প্যাকেজ NUP।
- `Manual`/`Control` NCA RomFS থেকে স্থানীয় স্ক্রিনশট, লাইব্রেরিতে `খেলোয়াড়` এবং 16 ভাষায় 14টি 3DS ত্রুটি কোড (`618`টি কী)।
- Android অটো-সিডিং, RuTracker স্লট মোছা, টার্গেটেড Drag-and-Drop, ব্যাচ DBI USB/FTP এবং `LastOutPaths`।

### 日本語
- 3DS Z3DS <-> CIA 変換の修正（圧縮前SMDHパッチ、`titleinfo`/`smdh`、`BCCI`/`BCXI`/`BCIA` スマートバンドル対応）。
- NSO0 `.pchtxt` パッチャー完全実装（`@nsobid-` 検証、LZ4 展開、`+0x100`、SHA-256 再計算）、BkTR 同一フォルダ Base 検索、マルチパッケージ NUP 対応。
- `Manual`/`Control` NCA RomFS からのローカルスクリーンショット抽出、ライブラリの `プレイ人数` 項目、16言語対応の3DSエラーコード14件（各 `618` キー）。
- Android 起動時シード自動再開、RuTracker スロット削除ボタン、出力先/ファイル名への直接ドラッグ＆ドロップ、DBI USB/FTP 一括送信、`LastOutPaths` 適用。

### 简体中文
- 修复 3DS Z3DS <-> CIA 交叉转换（压缩前应用 SMDH/图标/音频补丁），自动写入 `titleinfo`/`smdh`，升级 `BCCI`/`BCXI`/`BCIA` 智能打包（子格式转换与 `titleinfo`/`maxframesize`）。
- 完整实现 NSO0 `.pchtxt` 补丁器（`@nsobid-` 校验、LZ4 解压、`+0x100` 偏移与段 SHA-256 重算）、Switch BkTR 同目录自动查找基础包、多包 Switch 2 NUP 打包。
- 从 `Manual`/`Control` NCA RomFS 提取本地截图，游戏库新增 `玩家人数` 字段，新增 14 条 3DS/Luma3DS/FBI 错误码并同步 16 种语言（各 `618` 键）。
- Android 启动自动恢复做种、Windows/Android 定时持久化上传量与 DHT 状态、RuTracker 槽位删除按钮、输出路径/文件名定向拖放、DBI USB/FTP 批量发送及 `LastOutPaths` 生效。

</details>

<details>

<summary><b>🌐 English Changelog (click to expand)</b></summary>

- 🔸 Fixed 3DS `.zcci`/`.zcxi`/`.zcia` <-> `.cia`/`.3ds`/`.cci`/`.cxi` conversion routing (with pre-compression SMDH/icon/audio patching), added 24-byte `titleinfo` + `smdh` extraction in `compress_to_z3ds`, and upgraded `BCCI`/`BCXI`/`BCIA` bundles (`create_3ds_bundle_smart`) to sub-convert payloads and embed Azahar/STORM 3DS `titleinfo`/`maxframesize`/`mainfile` metadata.
- 🔸 Upgraded NSO0 `.pchtxt` patcher (`apply_pchtxt_to_nso0`) to validate `@nsobid-`, decompress LZ4 segments, apply `@flag offset_shift` (`+0x100` default) and `@stop`, and recompute NSO0 segment SHA-256 hashes; added sibling-folder Base lookup and `basedata/control/` for Switch BkTR unpack; added multi-package Switch 2 `NUP` packing (`base/`, `updates/`, `dlc/`/`dlcdata/`); wired `ModNameRomFs`/`ModNameExeFs` on 3DS.
- 🔸 Added local Switch screenshot extraction (up to 5 images) from `Manual`/`Control` NCA RomFS, added `Players` (`numberOfPlayers`) to Game Library (11,124 Switch titles + TVG + Game and Watch), and added 14 Nintendo 3DS / Luma3DS / FBI error codes across all 16 languages (`618` keys each).
- 🔸 Auto-starts Android persisted seeding from `MainActivity.onCreate()`, flushes `TotalUploadedBytes` periodically on Android and Windows, enables `seeding_dht.state` persistence and DHT `reannounce`, adds RuTracker per-slot delete button, targeted desktop Drag-and-Drop onto output folder/filename inputs and RuTracker local files, batch DBI USB MTP and FTP sending, and `LastOutPaths` in `add_paths_as_tasks`.

</details>

<details>

<summary><b>📦 Файлы и вложения к релизу (нажмите, чтобы развернуть)</b></summary>

- 📁 **Прикреплённые файлы**: Исполняемые файлы, инсталляторы и архивы доступны в секции **Assets** ниже.
- 🛡️ **Контроль целостности**: Все бинарные файлы собраны из официального исходного кода и проверены перед публикацией.
- 💻 **Установка**: Скачайте соответствующий архив/инсталлятор из списка Assets и следуйте стандартным инструкциям.

</details>
