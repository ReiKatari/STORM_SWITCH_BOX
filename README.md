<p align="center"><img src="logo.png" width="160" alt="STORM SWITCH BOX"></p>

<h1 align="center">STORM SWITCH BOX</h1>

<p align="center"><strong>Универсальный настольный и мобильный комбайн для сжатия, сборки, конвертации, модификации и каталогизации игр Nintendo Switch, Nintendo Switch 2 и Nintendo 3DS</strong></p>

<p align="center">
  <img src="https://img.shields.io/badge/Platform-Windows%20%7C%20Android-8B5CF6?style=for-the-badge" alt="Platform">
  <img src="https://img.shields.io/badge/UI-WinUI%20%7C%20STORM%20AURORA%20FLUID-06B6D4?style=for-the-badge" alt="UI">
  <img src="https://img.shields.io/badge/Stack-.NET%20%7C%20Kotlin%20%7C%20Zstandard-10B981?style=for-the-badge" alt="Stack">
  <img src="https://img.shields.io/badge/Languages-16-F59E0B?style=for-the-badge" alt="Languages">
  <img src="https://img.shields.io/badge/Themes-9-EC4899?style=for-the-badge" alt="Themes">
</p>

---

## **О проекте**

**STORM SWITCH BOX** - многофункциональное приложение для Windows (x64) и Android, объединяющее в едином интерфейсе экосистемы **STORM** все инструменты для работы с образами и модификациями **Nintendo Switch**, **Nintendo Switch 2 (Ounce / NVN2)** и **Nintendo 3DS**. Программа обеспечивает потерь-свободное блочное сжатие (`NSZ`, `XCZ`, `Z3DS`), сшивку игр с обновлениями, DLC и модами, редактирование заголовков `NACP`/`SMDH` и обложек без пересборки, прямую передачу на консоль, встроенный загрузчик модов и раздач RuTracker, проверку обновлений и локальную библиотеку с каталогом **TitleDB**.

---

## **Происхождение и основа**

**STORM SWITCH BOX** является самостоятельным проектом экосистемы **STORM**, использующим открытые и проверенные библиотеки и консольные утилиты для работы с контейнерами Nintendo Switch и Nintendo 3DS: **LibHac**, **Zstandard**, **MonoTorrent**, **libtorrent**, **libtorrent4j**, **7-Zip**, **hactoolnet**, **hacpack**, **hac2l**, **yanu-cli**, **nsz**, **makerom**, **ctrtool**, **3dstool** и **oxipng**.

---

## **Технологический стек**

- **Windows**: `.NET`, **WinUI** (полностью автономная сборка unpackaged self-contained), **Windows App SDK**, **CommunityToolkit.Mvvm**, **CommunityToolkit DataGrid**, **WebView2**, **LibHac**, **ZstdSharp.Port**, **MonoTorrent**, **StormInstaller** (WinForms).
- **Android**: **Kotlin**, **Android Views** с фоновым сервисом **ForegroundService**, **zstd-jni**, **libtorrent4j**, **7-Zip-JBinding-4Android**, собственный движок обработки контейнеров `StormNczEngine`.
- **Дизайн-система**: **9 динамических тем** (`STORM MIDNIGHT`, `STORM NIGHT`, `STORM DARK`, `STORM DAY`, `STORM FANTASY`, `STORM CYBERPUNK`, `STORM WARHAMMER 40K`, `STORM ELEMENTAL`, `STORM`), **13 цветовых акцентов**, **10 шрифтов**, **16 языков** в алфавитном порядке на родном языке (включая **RTL** для `ar` и `ur`), автоопределение языка ОС, квадратные чекбоксы без галочек, полная адаптивность и закрытие диалогов по `ESC`.
- **Безопасность и целостность**: проверка заголовков `PE (MZ)` и `ZIP (PK)` при обновлении, сверка контрольных сумм `SHA-256`, строгий список доверенных HTTPS-источников, цифровые подписи `CN=STORM TEAM` (Windows) и `CN=STORM SERTIFICATE` (Android).

---

## **Ключевые возможности**

- **Сжатие и конвертация без потерь**: потоковое и блочное сжатие `NSP` -> `NSZ`, `XCI` -> `XCZ`, `3DS`/`CCI`/`CIA`/`CXI` -> `Z3DS` (Seekable Zstandard) с проверкой целостности `SmartSize Guard` и обрезкой пустых хвостов.
- **Сборка мульти-контента и HardPatch**: объединение `Игра + Обновление + DLC + Мод (RomFS/ExeFS/IPS/BPS)` в единый контейнер для Switch, Switch 2 (включая монолитный формат `NUP` с дедупликацией) и 3DS (`.bcci`, `.bcxi`, `.bcia`, `.zcci`, `.zcia`, `.zcxi`).
- **Редактор метаданных, обложек и 3DS-баннеров**: быстрое переименование основных и русских названий (`NACP`/`SMDH`), замена иконок, наложение бейджей и редактирование звуковых баннеров без полной пересборки контейнера.
- **Виртуальный инспектор RomFS / ExeFS**: просмотр дерева файлов, предпросмотр изображений и `HEX + ASCII`, выборочное извлечение отдельных файлов без распаковки всего архива.
- **Аудитор библиотеки и мульти-картриджи**: поиск дубликатов, несшитых комплектов и необрезанных дампов, а также сборка нескольких игр Switch в единый мульти-картридж `XCI`/`XCZ`.
- **RuTracker и облачный загрузчик модов**: встроенный поиск по темам и версиям с прогревом WebView2, обходом Cloudflare Turnstile, поддержкой торрентов (DHT, выборочная загрузка, сидирование) и облачных дисков (`Yandex Disk`, `Google Drive`, `MEGA`, `MediaFire`, `Dropbox`, `PixelDrain`, `Cloud Mail.ru`, `GitHub`).
- **Каталог, библиотека и прямая установка на консоль**: сканирование коллекций с сопоставлением по **TitleDB**, отслеживание обновлений, прямая передача на Switch и 3DS (DBI, HTTP Range, FBI QR, FTP) и встроенное интерактивное руководство на 16 языках.
- **Оформление и удобство**: единственность экземпляра, темное контекстное меню системного трея без иконок, настраиваемое сворачивание в трей при закрытии, поддержка `Drag and Drop` (с обходом UIPI), «умные» папки автонаблюдения и бесшовные обновления.

---

## **Поддерживаемые платформы и форматы**

- **Операционные системы**: Windows 10 и Windows 11 (x64), Android (ARM64 и x86_64).
- **Форматы Switch и Switch 2**: `NUP`, `NSP`, `NSZ`, `XCI`, `XCZ`, `NRO`, `NCA`, `CNMT`.
- **Форматы Nintendo 3DS**: `BCCI`, `BCXI`, `BCIA`, `ZCCI`, `ZCXI`, `ZCIA`, `Z3DSX`, `Z3DS`, `3DS`, `CCI`, `CXI`, `CIA`, `CFA`, `APP`, `3DSX`, `ELF`, `AXF`, `ARTIC`.
- **Совместимые эмуляторы**: STORM SWITCH, Eden, Citron, Eglantine, PokeDinner, Selevet, Sudachi, Yuzu, Ryujinx, Suyu, Torzu, Citra, Lime3DS, Azahar, STORM 3DS.

---

## **Установка и запуск**

1. Перейдите в раздел **Releases** на GitHub или на страницу программы в **STORM GAMES WORLD**.
2. Для **Windows (x64)**:
   - Установщик: скачайте `STORM_SWITCH_BOX_<версия>_Setup.exe` (установка в `C:\Program Files\STORM SWITCH BOX` без суффиксов и версий в пути, ярлыки, деинсталлятор, правила брандмауэра и сертификат `STORM_Certificate.cer`, доступен портативный режим).
   - Портативная сборка: скачайте `STORM_SWITCH_BOX_<версия>_win-x64.zip` и распакуйте в любую папку (полный функционал без записей в реестр).
3. Для **Android**: скачайте и установите `STORM_SWITCH_BOX_<версия>.apk` (единый ключ подписи обеспечивает бесшовное обновление поверх предыдущих версий).
4. При первом запуске программа автоматически определяет язык системы ОС и открывает встроенную **Инструкцию**.

---

## **Благодарности**

- **Программы и утилиты**: LibHac, nsz, hacpack, hac2l, hactoolnet, yanu-cli, 3dstool, ctrtool, makerom, 7-Zip, oxipng.
- **Технологии и библиотеки**: .NET, Windows App SDK, WinUI, CommunityToolkit, WebView2, Zstandard, ZstdSharp.Port, zstd-jni, MonoTorrent, libtorrent, libtorrent4j, 7-Zip-JBinding-4Android, Kotlin.
- **Эмуляторы и форматы**: STORM SWITCH, STORM 3DS, Eden, Citron, Sudachi, Yuzu, Ryujinx, Suyu, Torzu, Citra, Lime3DS, Azahar, сообщества Switchbrew, 3DBrew, TitleDB и NUTDB.
- **Дизайн и локализация**: сообщество экосистемы STORM и тестировщики, помогающие развивать и проверять сборки на всех поддерживаемых языках.

---

<details>

<summary><b>Скриншоты интерфейса (нажмите, чтобы развернуть)</b></summary>

<p align="center">
  <img src="docs/screenshots/01_Queue_Converter.png" width="48%" alt="Очередь и конвертер">
  <img src="docs/screenshots/02_Inspector_RomFS.png" width="48%" alt="Инспектор RomFS и ExeFS">
</p>
<p align="center">
  <img src="docs/screenshots/03_RuTracker_Forwarder.png" width="48%" alt="RuTracker и сборка">
  <img src="docs/screenshots/04_TitleDB_Catalog.png" width="48%" alt="Каталог и TitleDB">
</p>
<p align="center">
  <img src="docs/screenshots/05_Settings_Keys.png" width="60%" alt="Параметры, темы и ключи">
</p>

</details>

<details>

<summary><b>Overview in 16 languages (click to expand)</b></summary>

- **Deutsch**: Universelles Werkzeug für Windows und Android zum Komprimieren (`NSZ`, `XCZ`, `Z3DS`), Bundlen, Konvertieren, Patchen und Verwalten von Nintendo Switch, Nintendo Switch 2 und Nintendo 3DS Spielen mit 9 Themes, 13 Akzentfarben, 10 Schriftarten und 16 Sprachen.
- **English**: All-in-one Windows and Android suite for compressing (`NSZ`, `XCZ`, `Z3DS`), bundling, converting, patching, and cataloging Nintendo Switch, Nintendo Switch 2, and Nintendo 3DS games with 9 themes, 13 accent colors, 10 fonts, and 16 languages including RTL.
- **Español**: Herramienta integral para Windows y Android para comprimir (`NSZ`, `XCZ`, `Z3DS`), empaquetar, convertir, parchear y organizar juegos de Nintendo Switch, Nintendo Switch 2 y Nintendo 3DS con 9 temas, 13 acentos, 10 fuentes y 16 idiomas.
- **Français**: Suite tout-en-un pour Windows et Android permettant de compresser (`NSZ`, `XCZ`, `Z3DS`), assembler, convertir, patcher et cataloguer les jeux Nintendo Switch, Nintendo Switch 2 et Nintendo 3DS avec 9 thèmes, 13 accents, 10 polices et 16 langues.
- **Italiano**: Suite completa per Windows e Android per comprimere (`NSZ`, `XCZ`, `Z3DS`), unire, convertire, applicare patch e catalogare giochi Nintendo Switch, Nintendo Switch 2 e Nintendo 3DS con 9 temi, 13 accenti, 10 font e 16 lingue.
- **Português (Brasil)**: Ferramenta completa para Windows e Android para compactar (`NSZ`, `XCZ`, `Z3DS`), empacotar, converter, aplicar patches e organizar jogos de Nintendo Switch, Nintendo Switch 2 e Nintendo 3DS com 9 temas, 13 cores de destaque, 10 fontes e 16 idiomas.
- **Tiếng Việt**: Bộ công cụ tất cả trong một cho Windows và Android để nén (`NSZ`, `XCZ`, `Z3DS`), đóng gói, chuyển đổi, vá và quản lý game Nintendo Switch, Nintendo Switch 2 và Nintendo 3DS với 9 chủ đề, 13 màu nhấn, 10 phông chữ và 16 ngôn ngữ.
- **Беларуская**: Універсальны камбайн для Windows і Android для сціску (`NSZ`, `XCZ`, `Z3DS`), зборкі, канвертацыі, мадыфікацыі і каталагізацыі гульняў Nintendo Switch, Nintendo Switch 2 і Nintendo 3DS з 9 тэмамі, 13 акцэнтамі, 10 шрыфтамі і 16 мовамі.
- **Русский**: Универсальный комбайн для Windows и Android для сжатия (`NSZ`, `XCZ`, `Z3DS`), сборки, конвертации, модификации и каталогизации игр Nintendo Switch, Nintendo Switch 2 и Nintendo 3DS с 9 темами, 13 акцентами, 10 шрифтами и 16 языками.
- **Українська**: Універсальний комбайн для Windows і Android для стиснення (`NSZ`, `XCZ`, `Z3DS`), збірки, конвертації, модифікації та каталогізації ігор Nintendo Switch, Nintendo Switch 2 і Nintendo 3DS із 9 темами, 13 акцентами, 10 шрифтами та 16 мовами.
- **اردو**: ونڈوز اور اینڈرائیڈ کے لیے Nintendo Switch، Nintendo Switch 2 اور Nintendo 3DS گیمز کو کمپریس (`NSZ`، `XCZ`، `Z3DS`)، بنڈل، تبدیل، پیچ اور منظم کرنے کا مکمل ٹول، 9 تھیمز، 13 ایکسینٹ رنگوں، 10 فونٹس اور 16 زبانوں کے ساتھ۔
- **العربية**: أداة شاملة لنظامي Windows وAndroid لضغط (`NSZ`، `XCZ`، `Z3DS`) وتجميع وتحويل وتعديل وفهرسة ألعاب Nintendo Switch وNintendo Switch 2 وNintendo 3DS مع 9 سمات و13 لون تمييز و10 خطوط و16 لغة مع دعم RTL.
- **हिन्दी**: Windows और Android के लिए Nintendo Switch, Nintendo Switch 2 और Nintendo 3DS गेम्स को कंप्रेस (`NSZ`, `XCZ`, `Z3DS`), बंडल, कन्वर्ट, पैच और व्यवस्थित करने वाला संपूर्ण टूल, 9 थीम, 13 एक्सेंट रंगों, 10 फ़ॉन्ट्स और 16 भाषाओं के साथ।
- **বাংলা**: Windows এবং Android-এর জন্য Nintendo Switch, Nintendo Switch 2 এবং Nintendo 3DS গেম কম্প্রেস (`NSZ`, `XCZ`, `Z3DS`), বান্ডল, রূপান্তর, প্যাচ এবং পরিচালনা করার সম্পূর্ণ টুল, 9টি থিম, 13টি অ্যাকসেন্ট রঙ, 10টি ফন্ট এবং 16টি ভাষাসহ।
- **日本語**: Windows と Android に対応した Nintendo Switch、Nintendo Switch 2、Nintendo 3DS ゲームの圧縮 (`NSZ`、`XCZ`、`Z3DS`)、統合、変換、パッチ適用、ライブラリ管理ツール。9 テーマ、13 アクセント、10 フォント、16 言語に対応。
- **简体中文**: 适用于 Windows 和 Android 的 Nintendo Switch、Nintendo Switch 2 和 Nintendo 3DS 游戏压缩 (`NSZ`、`XCZ`、`Z3DS`)、整合、转换、补丁与库管理全能工具，内置 9 套主题、13 种强调色、10 款字体和 16 种语言。

</details>
