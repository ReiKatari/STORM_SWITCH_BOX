<p align="center">
  <img src="Assets/icon.png" alt="STORM SWITCH BOX" width="128" height="128"/>
</p>

<h1 align="center">STORM SWITCH BOX</h1>

<p align="center">
  <img src="https://img.shields.io/badge/Rust-Native-f97316?style=for-the-badge&logo=rust&logoColor=white" alt="Rust Native"/>
  <img src="https://img.shields.io/badge/WebView2-Tao+Wry-8b5cf6?style=for-the-badge" alt="WebView2 Tao Wry"/>
  <img src="https://img.shields.io/badge/Windows-x64-6366f1?style=for-the-badge" alt="Windows x64"/>
  <img src="https://img.shields.io/badge/Android-APK-10b981?style=for-the-badge&logo=android&logoColor=white" alt="Android APK"/>
  <img src="https://img.shields.io/badge/Kotlin-JNI-06b6d4?style=for-the-badge&logo=kotlin&logoColor=white" alt="Kotlin JNI"/>
  <img src="https://img.shields.io/badge/Zstandard-Lossless-3b82f6?style=for-the-badge" alt="Zstandard"/>
  <img src="https://img.shields.io/badge/Themes-13-fb7185?style=for-the-badge" alt="13 Themes"/>
  <img src="https://img.shields.io/badge/Languages-16-ec4899?style=for-the-badge" alt="16 Languages"/>
</p>

## **Описание**

**STORM SWITCH BOX** - универсальное кроссплатформенное приложение для Windows (x64) и Android в единой дизайн-системе **STORM PRISM (5.0.0)**. Программа объединяет сжатие образов без потерь (`NSZ`, `XCZ`, `Z3DS`), сборку мульти-контента и HardPatch для **Nintendo Switch**, **Nintendo Switch 2 (Ounce / NVN2)** и **Nintendo 3DS**, быстрое редактирование заголовков `NACP`/`SMDH` и обложек без полной пересборки, виртуальный инспектор `RomFS`/`ExeFS`, аудит библиотеки, загрузчик RuTracker и облачных ссылок, каталог **TitleDB**, прямую передачу игр на консоль и встроенную интерактивную инструкцию на 16 языках. Программа предназначена исключительно для законного резервного копирования и управления собственными легально приобретенными игровыми образами и пользовательскими модификациями без обхода технических средств защиты правообладателей.

<details>

<summary><strong>Скриншоты интерфейса</strong></summary>

<p align="center">
  <img src="Assets/Screenshots/01_Queue_Converter.png" alt="Очередь задач и конвертер STORM SWITCH BOX" width="900"/>
</p>
<p align="center">
  <img src="Assets/Screenshots/02_Inspector_RomFS.png" alt="Виртуальный инспектор RomFS и ExeFS" width="900"/>
</p>
<p align="center">
  <img src="Assets/Screenshots/03_RuTracker_Forwarder.png" alt="RuTracker и загрузчик модов" width="900"/>
</p>
<p align="center">
  <img src="Assets/Screenshots/04_TitleDB_Catalog.png" alt="Библиотека игр и каталог TitleDB" width="900"/>
</p>
<p align="center">
  <img src="Assets/Screenshots/05_Settings_Keys.png" alt="Параметры, темы оформления и ключи" width="900"/>
</p>

</details>

## **Происхождение и форки**

**STORM SWITCH BOX** является оригинальной разработкой **STORM TEAM** на базе единого нативного ядра **Rust** (`storm_switch_core`), полностью реализующего форматы и криптографию **LibHac**, **hacPack**, **NCZ**, **Switch 2 NUP** и **Nintendo 3DS** (включая потоковую сборку CCI/CIA, BLZ/IPS/BPS HardPatch, распаковку архивов `.zip`/`.7z`/`.rar` и оптимизацию PNG) без каких-либо внешних CLI-бинарников `.exe`/`.dll`. Приложение статически линкует проверенные открытые Rust-крейты: **Zstandard**, **librqbit**, **axum**, **tao**, **wry**, **oxipng**, **sevenz-rust2**, **unrar** и **zip**. Архитектура интерфейса, темы, акценты, шрифты, системный трей и единый установщик следуют общим стандартам экосистемы **STORM** (наряду с **STORM READER**, **STORM TORRENT** и **STORM LIMITS**).

## **Описание технологического стека**

- **Общее нативное ядро (`storm_switch_core`, Rust)**: собственная реализация парсеров и упаковщиков контейнеров Nintendo Switch, Switch 2 и 3DS (`PFS0`, `HFS0`, `XCI`, `IVFC`, `BKTR`, `RomFS`, `CNMT`, `NACP`, `NPDM`, `Ticket`, `NCA`, `NCZ`, `NUP`, `NCSD`, `NCCH`, `CIA`, `SMDH`, `Z3DS`, `BCCI`/`BCXI`/`BCIA`), IPS/BPS/`.pchtxt` патчер, оффлайн-индекс RuTracker, каталог **TitleDB** и бинарная библиотека **SCAT** (19 платформ, более 40 000 игр).
- **Windows-приложение**: компактный исполняемый файл `STORM SWITCH BOX.exe` на **Rust** с оболочкой **tao** и **wry** (**WebView2**), локальным защищенным HTTP/SSE сервером **axum** с токеном сессии, **librqbit** для торрент-загрузок, системным треем Win32, панелью задач `ITaskbarList3`, DPAPI и нативным Drag and Drop с обходом UIPI.
- **Android-приложение**: тонкая оболочка **Kotlin** (`WebView`, `ForegroundService` с `WakeLock` и `WifiLock`, SAF и диалог Cloudflare Turnstile), подключающая то же самое нативное ядро `libstorm_switch_core.so` (`arm64-v8a`, `x86_64`, а также LEGACY `armeabi-v7a`, `x86`) через JNI и локальный **axum**.
- **Интерфейс и дизайн-система**: **STORM PRISM (5.0.0)** - **13 канонических тем** (`STORM MIDNIGHT` по умолчанию, `STORM DAY`, `STORM NIGHT`, `STORM DREAM`, `STORM ELEMENTS`, `STORM GOTHIC`, `STORM ENERGY`, `STORM BLADE`, `STORM ELECTRO`, `STORM FANTASY`, `STORM CYBERPUNK 2077`, `STORM WARHAMMER 40K`, `STORM CITY`), **13 цветовых акцентов**, **5 структур навигации**, **5 наборов многоцветных векторных иконок SVG** (`--ico-*`), **4 режима отображения**, **11 различимых офлайн-шрифтов (включая Century Gothic по умолчанию)**, **16 языков** в алфавитном порядке на родном языке (с поддержкой **RTL** для `ar` и `ur`), автоопределение языка ОС, палитра команд (`Ctrl+K`), нативные Windows 11 Snap Layouts (`HTMAXBUTTON`), режим компактной боковой панели (только иконки), режим уменьшенной анимации, адаптивная мобильная верстка (`390x844` без горизонтальной прокрутки), анимированные всплывающие подсказки, четкие разделители столбцов таблицы, стилизованные выпадающие списки, сплошные квадратные чекбоксы без галочек, масштабируемое окно параметров с дедуплицированными вкладками и 3-блочным разделом о программе, 3-зонная строка состояния с телеметрией ОЗУ и потоков ЦП, горячие клавиши (`Ctrl+K`, `Ctrl+F`, `Ctrl+O`, `Delete`, `F5`, `ESC`) и 5-главная интерактивная инструкция на 31 метку.
- **Установщик**: однофайловый автономный `StormInstaller` на **.NET Windows Forms** со сжатием, чистым путем установки без версий и суффиксов, отменой распаковки, ярлыками, правилами брандмауэра и полным деинсталлятором `Uninstall STORM SWITCH BOX.exe`.

## **Ключевые возможности**

- **Сжатие и конвертация без потерь**: потоковое и блочное сжатие `NSP` -> `NSZ`, `XCI` -> `XCZ`, `3DS`/`CCI`/`CIA`/`CXI` -> `Z3DS` (Seekable Zstandard), двойные форматы за один проход (`NSP + NSZ`, `XCI + XCZ`, `3DS + CIA`, `3DS + ZCCI`) с проверкой целостности `SmartSize Guard` и обрезкой пустых хвостов.
- **Сборка мульти-контента и HardPatch**: объединение комплектов `Игра + Обновление + DLC + Мод (RomFS/ExeFS/IPS/BPS)` в единый контейнер для Switch, Switch 2 (включая монолитный формат `NUP` с дедупликацией) и 3DS (`.bcci`, `.bcxi`, `.bcia`, `.zcci`, `.zcia`, `.zcxi`).
- **Студия метаданных, обложек и 3DS-баннеров**: быстрое переименование основных и русских названий (`NACP`/`SMDH`), выбор пользовательских иконок, визуальное наложение бейджей и редактирование звуковых баннеров без полной пересборки контейнера.
- **Виртуальный инспектор RomFS и ExeFS**: дерево файлов с фильтрами по разделам, предпросмотр изображений, режим `HEX + ASCII` и выборочное извлечение отдельных файлов без распаковки всего архива.
- **Аудитор библиотеки и мульти-картриджи**: параллельное сканирование коллекций на предмет дубликатов, несшитых комплектов и необрезанных дампов с отправкой в очередь и экспортом отчета, а также сборка нескольких игр Switch в единый мульти-картридж `XCI`/`XCZ`.
- **RuTracker и облачный загрузчик модов**: 3-панельный интерфейс с оффлайн-поиском и живым поиском по форуму, входом по логину и паролю, захватом cookie через встроенный WebView2 (Cloudflare Turnstile), авто-загрузкой файлов раздач и постеров, слотами игр для сборников, перераспределением файлов, фильтром по ролям (`BASE`, `UPDATE`, `DLC`, `MOD`), лимитами скорости, раздачей (`librqbit`), авто-распаковкой модов и поддержкой 10 облачных дисков (`Yandex Disk`, `Google Drive`, `MEGA`, `MediaFire`, `Dropbox`, `PixelDrain`, `Cloud Mail.ru`, `WDfiles`, `WorkUpload`, `GitHub`).
- **Каталог TitleDB, библиотека игр и передача на консоль**: параллельное сканирование коллекций (с рекурсивным режимом), синхронизация TitleDB, замена обложек из файла или eShop, карточка деталей игры, асинхронная проверка обновлений с кнопкой остановки и пропуском выбранного обновления до выхода нового, библиотека более 40 000 игр с ленивой подгрузкой обложек и фильтрами по региону и жанру, автопоиск эмуляторов с синхронизацией ключей (Switch, Switch 2, 3DS `boot9.bin`/`seeddb.bin`), сканер LAN и прямая передача через DBI USB MTP, HTTP Range, FBI QR и FTP.
- **Фоновый режим Android**: устойчивая обработка очередей, торрентов и архивов в `ForegroundService` при переключении на другие приложения и блокировке экрана.
- **Интерактивная инструкция и удобство**: встроенное руководство на 16 языках, режим единственного экземпляра, настраиваемое сворачивание в трей при закрытии, `Drag and Drop` с обходом UIPI, папки автонаблюдения и бесшовные проверенные обновления.

## **Поддерживаемые платформы и форматы**

- **Операционные системы**: Windows (64-bit, x64) и Android (`arm64-v8a`, `x86_64`, а также LEGACY для `armeabi-v7a` и `x86`, начиная с Android 5.0 / API 21).
- **Форматы Nintendo Switch и Nintendo Switch 2**: `NUP`, `NSP`, `NSZ`, `XCI`, `XCZ`, `NRO`, `NCA`, `CNMT`.
- **Форматы Nintendo 3DS**: `BCCI`, `BCXI`, `BCIA`, `ZCCI`, `ZCXI`, `ZCIA`, `Z3DSX`, `Z3DS`, `3DS`, `CCI`, `CXI`, `CIA`, `CFA`, `APP`, `3DSX`, `ELF`, `AXF`, `ARTIC`.
- **Совместимые эмуляторы**: STORM SWITCH, Eden, Citron, Eglantine, PokeDinner, Selevet, Sudachi, Yuzu, Ryujinx, Suyu, Torzu, Citra, Lime3DS, Azahar, STORM 3DS.
- **Локализация интерфейса, инструкции, установщика и документации**: 16 языков в алфавитном порядке на родном языке (автоопределение языка ОС, RTL для арабского и урду).

## **Установка и запуск**

- **Windows (Стандартная установка)**: скачайте файл `STORM_SWITCH_BOX_<версия>_Setup.exe` со страницы релизов GitHub или STORM GAMES WORLD и запустите мастер установки. Каталог по умолчанию: `C:\Program Files\STORM SWITCH BOX` (чистое имя без суффиксов и версий). Включает ярлыки, правила брандмауэра, полный деинсталлятор (`Uninstall STORM SWITCH BOX.exe`), деэлевационный запуск приложения и сертификат `STORM_CERTIFICATE.cer`, `THIRD_PARTY_NOTICES.md` и `PRIVACY.md`.
- **Windows (Портативный режим)**: скачайте архив `STORM_SWITCH_BOX_<версия>_Portable.zip`, распакуйте в любую удобную папку и запустите `STORM SWITCH BOX.exe` (полный функционал без записей в реестр).
- **Android (APK)**: скачайте файл `STORM_SWITCH_BOX_<версия>.apk` (современные устройства, Android 8.0+, `arm64-v8a`/`x86_64`) или `STORM_SWITCH_BOX_<версия>_LEGACY.apk` (Android 5.0+, `armeabi-v7a`/`x86`) со страницы релизов GitHub или STORM GAMES WORLD и установите на смартфон или планшет (единый ключ подписи обеспечивает бесшовное обновление поверх предыдущей установки).
- **Первый запуск и трей**: при первом запуске автоматически выбирается язык ОС, доступна встроенная интерактивная инструкция, а сворачивание в трей при закрытии настраивается в разделе параметров.

## **Благодарности**

- **Нативные Rust-движки и крейты**: storm_switch_core (собственная реализация LibHac, hacPack, NCZ, Switch 2 NUP, 3DS CCI/CIA/BLZ/Z3DS), oxipng, sevenz-rust2, unrar, zip, axum, tokio, tao, wry, librqbit, reqwest, zstd, rayon, image, qrcode.
- **Технологии и платформы**: Rust, WebView2, Kotlin, Android JNI, Android ForegroundService, .NET Windows Forms.
- **Эмуляторы и базы данных**: STORM SWITCH, STORM 3DS, Eden, Citron, Eglantine, PokeDinner, Selevet, Sudachi, Yuzu, Ryujinx, Suyu, Torzu, Citra, Lime3DS, Azahar, Switchbrew, 3DBrew, TitleDB, NUTDB.
- **Дизайн-система и локализация**: STORM READER, STORM TORRENT, STORM LIMITS, единая система оформления STORM PRISM (5.0.0), 5 восстановленных наборов UI-иконок STORM MONOLITH (studio_3d по умолчанию) и утвержденный стиль внешних иконок программ studio_sculpture_3d (Вариант 5, 9-слойный AppIcon.ico) от STORM TEAM и тестировщики сообщества.

## **Локализация и описание на 16 языках**

<details>

<summary>Deutsch</summary>

<div>

**All-in-One-Werkzeug für Nintendo Switch, Switch 2 und 3DS unter Windows und Android**

- Verlustfreie Komprimierung und Konvertierung (`NSZ`, `XCZ`, `Z3DS`) mit `SmartSize Guard` und Trimming
- Multi-Content-Bundling und HardPatch (`Spiel + Update + DLC + Mod`) inklusive `NUP` und 3DS-Containern
- Schneller `NACP`/`SMDH`- und Cover-Editor, `RomFS`/`ExeFS`-Inspektor und Bibliotheks-Auditor
- RuTracker- und Cloud-Downloader, TitleDB-Katalog mit Update-Überspringen und Direktübertragung (DBI, HTTP, FBI QR, FTP)
- Android-Version mit `ForegroundService` im Hintergrund, 13 Themes (`STORM PRISM`), 13 Akzentfarben, 11 Schriftarten und 16 Sprachen (einschließlich RTL)

Installationsprogramm (`Setup.exe`) ausführen, portables Archiv (`Portable.zip`) entpacken oder Android-Paket (`.apk`) installieren.

</div>

</details>

<details>

<summary>English</summary>

<div>

**All-in-one suite for Nintendo Switch, Switch 2, and 3DS on Windows and Android**

- Lossless compression and conversion (`NSZ`, `XCZ`, `Z3DS`) with `SmartSize Guard` and trimming
- Multi-content bundling and HardPatch (`Game + Update + DLC + Mod`) including `NUP` and 3DS containers
- Fast `NACP`/`SMDH` and cover editor, virtual `RomFS`/`ExeFS` inspector, and library auditor
- RuTracker and cloud loader, TitleDB catalog with skip-update control, and direct transfer (DBI, HTTP, FBI QR, FTP)
- Android edition with persistent `ForegroundService` background tasks, 13 themes (`STORM PRISM`), 13 accents, 11 fonts, and 16 languages (with RTL)

Run `Setup.exe` for standard Windows installation, extract `Portable.zip` for portable use, or install the `.apk` package on Android.

</div>

</details>

<details>

<summary>Español</summary>

<div>

**Herramienta integral para Nintendo Switch, Switch 2 y 3DS en Windows y Android**

- Compresión y conversión sin pérdidas (`NSZ`, `XCZ`, `Z3DS`) con `SmartSize Guard` y recorte
- Empaquetado multicontenido y HardPatch (`Juego + Actualización + DLC + Mod`), incluido `NUP` y contenedores 3DS
- Editor rápido de `NACP`/`SMDH` y portadas, inspector `RomFS`/`ExeFS` y auditor de biblioteca
- Descargador de RuTracker y la nube, catálogo TitleDB con omisión de actualizaciones y envío directo (DBI, HTTP, FBI QR, FTP)
- Edición Android con tareas en segundo plano mediante `ForegroundService`, 13 temas (`STORM PRISM`), 13 acentos, 11 fuentes y 16 idiomas (con RTL)

Ejecute `Setup.exe` para instalar en Windows, extraiga `Portable.zip` para uso portátil o instale el archivo `.apk` en Android.

</div>

</details>

<details>

<summary>Français</summary>

<div>

**Suite complète pour Nintendo Switch, Switch 2 et 3DS sous Windows et Android**

- Compression et conversion sans perte (`NSZ`, `XCZ`, `Z3DS`) avec `SmartSize Guard` et rognage
- Assemblage multi-contenus et HardPatch (`Jeu + Mise à jour + DLC + Mod`), y compris `NUP` et conteneurs 3DS
- Éditeur rapide `NACP`/`SMDH` et jaquettes, inspecteur `RomFS`/`ExeFS` et auditeur de bibliothèque
- Chargeur RuTracker et cloud, catalogue TitleDB avec report des mises à jour et transfert direct (DBI, HTTP, FBI QR, FTP)
- Édition Android avec exécution en arrière-plan via `ForegroundService`, 13 thèmes (`STORM PRISM`), 13 accents, 11 polices et 16 langues (dont RTL)

Lancez `Setup.exe` pour installer sous Windows, extrayez `Portable.zip` en mode portable ou installez le fichier `.apk` sur Android.

</div>

</details>

<details>

<summary>Italiano</summary>

<div>

**Suite completa per Nintendo Switch, Switch 2 e 3DS su Windows e Android**

- Compressione e conversione senza perdite (`NSZ`, `XCZ`, `Z3DS`) con `SmartSize Guard` e trimming
- Unione multicontenuto e HardPatch (`Gioco + Aggiornamento + DLC + Mod`), inclusi `NUP` e contenitori 3DS
- Editor rapido `NACP`/`SMDH` e copertine, ispettore `RomFS`/`ExeFS` e controllo libreria
- Scaricatore RuTracker e cloud, catalogo TitleDB con salto aggiornamenti e trasferimento diretto (DBI, HTTP, FBI QR, FTP)
- Versione Android con `ForegroundService` in background, 13 temi (`STORM PRISM`), 13 accenti, 11 font e 16 lingue (con RTL)

Avvia `Setup.exe` per installare su Windows, estrai `Portable.zip` per la modalità portatile oppure installa `.apk` su Android.

</div>

</details>

<details>

<summary>Português (Brasil)</summary>

<div>

**Suíte completa para Nintendo Switch, Switch 2 e 3DS no Windows e Android**

- Compactação e conversão sem perdas (`NSZ`, `XCZ`, `Z3DS`) com `SmartSize Guard` e corte de espaço vazio
- Empacotamento multiconteúdo e HardPatch (`Jogo + Atualização + DLC + Mod`), incluindo `NUP` e contêineres 3DS
- Editor rápido de `NACP`/`SMDH` e capas, inspetor `RomFS`/`ExeFS` e auditor de biblioteca
- Downloader RuTracker e nuvem, catálogo TitleDB com opção de ignorar atualização e envio direto (DBI, HTTP, FBI QR, FTP)
- Edição Android com processamento em segundo plano via `ForegroundService`, 13 temas (`STORM PRISM`), 13 cores de destaque, 11 fontes e 16 idiomas (com RTL)

Execute `Setup.exe` para instalar no Windows, extraia `Portable.zip` para uso portátil ou instale o arquivo `.apk` no Android.

</div>

</details>

<details>

<summary>Tiếng Việt</summary>

<div>

**Bộ công cụ toàn diện cho Nintendo Switch, Switch 2 và 3DS trên Windows và Android**

- Nén và chuyển đổi không mất dữ liệu (`NSZ`, `XCZ`, `Z3DS`) với `SmartSize Guard` và cắt vùng trống
- Đóng gói đa nội dung và HardPatch (`Game + Cập nhật + DLC + Mod`), bao gồm `NUP` và định dạng 3DS
- Trình sửa nhanh `NACP`/`SMDH` và ảnh bìa, trình kiểm tra `RomFS`/`ExeFS` và kiểm toán thư viện
- Trình tải RuTracker và đám mây, danh mục TitleDB với bỏ qua bản cập nhật và truyền trực tiếp (DBI, HTTP, FBI QR, FTP)
- Phiên bản Android chạy nền bền bỉ qua `ForegroundService`, 13 chủ đề (`STORM PRISM`), 13 màu nhấn, 11 phông chữ và 16 ngôn ngữ (hỗ trợ RTL)

Chạy `Setup.exe` để cài đặt trên Windows, giải nén `Portable.zip` để dùng ngay hoặc cài tệp `.apk` trên Android.

</div>

</details>

<details>

<summary>Беларуская</summary>

<div>

**Універсальны камбайн для Nintendo Switch, Switch 2 і 3DS на Windows і Android**

- Сціск і канвертацыя без страт (`NSZ`, `XCZ`, `Z3DS`) з `SmartSize Guard` і абрэзкай пустога месца
- Зборка мульты-кантэнту і HardPatch (`Гульня + Абнаўленне + DLC + Мод`), уключаючы `NUP` і кантэйнеры 3DS
- Хуткі рэдактар `NACP`/`SMDH` і вокладак, інспектар `RomFS`/`ExeFS` і аўдытар бібліятэкі
- Загрузчык RuTracker і воблакаў, каталог TitleDB з пропускам абнаўлення і прамая перадача (DBI, HTTP, FBI QR, FTP)
- Версія Android з фонавым `ForegroundService`, 13 тэмамі (`STORM PRISM`), 13 акцэнтамі, 11 шрыфтамі і 16 мовамі (з RTL)

Запусціце `Setup.exe` для ўстаноўкі на Windows, распакуйце `Portable.zip` для партатыўнай працы або ўсталюйце `.apk` на Android.

</div>

</details>

<details>

<summary>Русский</summary>

<div>

**Универсальный комбайн для Nintendo Switch, Switch 2 и 3DS на Windows и Android**

- Сжатие и конвертация без потерь (`NSZ`, `XCZ`, `Z3DS`) с `SmartSize Guard` и обрезкой пустых хвостов
- Сборка мульти-контента и HardPatch (`Игра + Обновление + DLC + Мод`), включая `NUP` и контейнеры 3DS
- Быстрый редактор `NACP`/`SMDH` и обложек, виртуальный инспектор `RomFS`/`ExeFS` и аудитор библиотеки
- Загрузчик RuTracker и облаков, каталог TitleDB с пропуском текущего обновления и прямая передача (DBI, HTTP, FBI QR, FTP)
- Версия Android с фоновым `ForegroundService`, 13 темами (`STORM PRISM`), 13 акцентами, 11 шрифтами и 16 языками (с RTL)

Запустите `Setup.exe` для стандартной установки в `C:\Program Files\STORM SWITCH BOX`, распакуйте `Portable.zip` для портативной работы или установите `.apk` на Android.

</div>

</details>

<details>

<summary>Українська</summary>

<div>

**Універсальний комбайн для Nintendo Switch, Switch 2 і 3DS на Windows та Android**

- Стиснення та конвертація без втрат (`NSZ`, `XCZ`, `Z3DS`) із `SmartSize Guard` та обрізанням порожнього простору
- Збірка мульти-контенту та HardPatch (`Гра + Оновлення + DLC + Мод`), включно з `NUP` і контейнерами 3DS
- Швидкий редактор `NACP`/`SMDH` та обкладинок, інспектор `RomFS`/`ExeFS` та аудитор бібліотеки
- Завантажувач RuTracker і хмарних дисків, каталог TitleDB із пропуском оновлення та пряма передача (DBI, HTTP, FBI QR, FTP)
- Версія Android із фоновим `ForegroundService`, 13 темами (`STORM PRISM`), 13 акцентами, 11 шрифтами та 16 мовами (з RTL)

Запустіть `Setup.exe` для встановлення на Windows, розпакуйте `Portable.zip` для портативного режиму або встановіть `.apk` на Android.

</div>

</details>

<details>

<summary>اردو</summary>

<div dir="rtl">

**Windows اور Android پر Nintendo Switch، Switch 2 اور 3DS کے لیے مکمل ٹول**

- `SmartSize Guard` اور ٹریمنگ کے ساتھ بغیر نقصان کمپریشن اور تبدیلی (`NSZ`، `XCZ`، `Z3DS`)
- ملٹی کنٹینٹ بنڈلنگ اور HardPatch (`گیم + اپڈیٹ + DLC + موڈ`) بشمول `NUP` اور 3DS کنٹینرز
- تیز `NACP`/`SMDH` اور کور ایڈیٹر، ورچوئل `RomFS`/`ExeFS` انسپکٹر اور لائبریری آڈیٹر
- RuTracker اور کلاؤڈ ڈاؤنلوڈر، اپڈیٹ اسکیپ کے ساتھ TitleDB کیٹلاگ اور براہ راست منتقلی (DBI، HTTP، FBI QR، FTP)
- پس منظر میں `ForegroundService` کے ساتھ Android ورژن، 13 تھیمز (`STORM PRISM`)، 13 ایکسینٹ رنگ، 11 فونٹس اور 16 زبانیں (RTL سمیت)

Windows پر انسٹال کرنے کے لیے `Setup.exe` چلائیں، پورٹیبل استعمال کے لیے `Portable.zip` نکالیں یا Android پر `.apk` انسٹال کریں۔

</div>

</details>

<details>

<summary>العربية</summary>

<div dir="rtl">

**أداة شاملة لألعاب Nintendo Switch وSwitch 2 و3DS على نظامي Windows وAndroid**

- ضغط وتحويل بدون فقدان (`NSZ`، `XCZ`، `Z3DS`) مع `SmartSize Guard` وإزالة المساحة الفارغة
- تجميع المحتوى المتعدد وHardPatch (`لعبة + تحديث + DLC + تعديل`) بما في ذلك `NUP` وحاويات 3DS
- محرر سريع لـ `NACP`/`SMDH` والأغلفة، ومفتش `RomFS`/`ExeFS` ومدقق للمكتبة
- محمّل RuTracker والخدمات السحابية، ودليل TitleDB مع تخطي التحديث الحالي والنقل المباشر (DBI، HTTP، FBI QR، FTP)
- إصدار Android مع خدمة خلفية `ForegroundService`، و13 سمة (`STORM PRISM`)، و13 لون تمييز، و11 خطا، و16 لغة (مع دعم RTL)

شغّل `Setup.exe` للتثبيت على Windows، أو استخرج `Portable.zip` للاستخدام المحمول، أو ثبّت ملف `.apk` على Android.

</div>

</details>

<details>

<summary>हिन्दी</summary>

<div>

**Windows और Android पर Nintendo Switch, Switch 2 और 3DS के लिए संपूर्ण टूल**

- `SmartSize Guard` और ट्रिमिंग के साथ बिना गुणवत्ता हानि के संपीड़न और रूपांतरण (`NSZ`, `XCZ`, `Z3DS`)
- मल्टी-कंटेंट बंडलिंग और HardPatch (`गेम + अपडेट + DLC + मॉड`), `NUP` और 3DS कंटेनर सहित
- तेज़ `NACP`/`SMDH` और कवर संपादक, वर्चुअल `RomFS`/`ExeFS` निरीक्षक और लाइब्रेरी ऑडिटर
- RuTracker और क्लाउड डाउनलोडर, अपडेट छोड़ने की सुविधा के साथ TitleDB कैटलॉग और सीधा ट्रांसफर (DBI, HTTP, FBI QR, FTP)
- बैकग्राउंड `ForegroundService` के साथ Android संस्करण, 13 थीम (`STORM PRISM`), 13 एक्सेंट रंग, 11 फ़ॉन्ट और 16 भाषाएँ (RTL सहित)

Windows इंस्टॉलेशन के लिए `Setup.exe` चलाएँ, पोर्टेबल उपयोग के लिए `Portable.zip` निकालें या Android पर `.apk` इंस्टॉल करें।

</div>

</details>

<details>

<summary>বাংলা</summary>

<div>

**Windows এবং Android-এ Nintendo Switch, Switch 2 এবং 3DS-এর সম্পূর্ণ টুল**

- `SmartSize Guard` ও ট্রিমিংসহ ক্ষতিহীন কম্প্রেশন এবং রূপান্তর (`NSZ`, `XCZ`, `Z3DS`)
- মাল্টি-কন্টেন্ট বান্ডলিং ও HardPatch (`গেম + আপডেট + DLC + মড`), `NUP` ও 3DS কন্টেইনারসহ
- দ্রুত `NACP`/`SMDH` ও কভার সম্পাদক, ভার্চুয়াল `RomFS`/`ExeFS` ইন্সপেক্টর এবং লাইব্রেরি অডিটর
- RuTracker ও ক্লাউড ডাউনলোডার, আপডেট বাদ দেওয়ার সুবিধাসহ TitleDB ক্যাটালগ এবং সরাসরি স্থানান্তর (DBI, HTTP, FBI QR, FTP)
- ব্যাকগ্রাউন্ড `ForegroundService`-সহ Android সংস্করণ, 13টি থিম (`STORM PRISM`), 13টি অ্যাকসেন্ট রঙ, 11টি ফন্ট এবং 16টি ভাষা (RTL সহ)

Windows ইনস্টলের জন্য `Setup.exe` চালান, পোর্টেবল ব্যবহারের জন্য `Portable.zip` আনপ্যাক করুন অথবা Android-এ `.apk` ইনস্টল করুন।

</div>

</details>

<details>

<summary>日本語</summary>

<div>

**Windows と Android 向け Nintendo Switch、Switch 2、3DS 統合ツール**

- `SmartSize Guard` とトリミングを備えた可逆圧縮・変換 (`NSZ`、`XCZ`、`Z3DS`)
- `NUP` や 3DS コンテナを含むマルチコンテンツ統合・HardPatch (`ゲーム + 更新 + DLC + MOD`)
- 高速な `NACP`/`SMDH`・カバー編集、仮想 `RomFS`/`ExeFS` インスペクタ、ライブラリ監査
- RuTracker・クラウドダウンローダー、更新スキップ対応 TitleDB カタログ、直接転送 (DBI、HTTP、FBI QR、FTP)
- `ForegroundService` バックグラウンド処理対応の Android 版、13 テーマ (`STORM PRISM`)、13 アクセント、11 フォント、16 言語 (RTL 対応)

Windows 通常インストールは `Setup.exe` を実行し、ポータブル版は `Portable.zip` を展開、Android 版は `.apk` をインストールしてください。

</div>

</details>

<details>

<summary>简体中文</summary>

<div>

**适用于 Windows 和 Android 的 Nintendo Switch、Switch 2 和 3DS 综合工具**

- 支持 `SmartSize Guard` 与空区裁剪的无损压缩和格式转换 (`NSZ`、`XCZ`、`Z3DS`)
- 多内容整合与 HardPatch (`游戏 + 更新 + DLC + 补丁`)，涵盖 `NUP` 与 3DS 容器
- 快速 `NACP`/`SMDH` 与封面编辑、虚拟 `RomFS`/`ExeFS` 浏览器和游戏库审计
- RuTracker 与网盘下载器、支持跳过当前更新的 TitleDB 目录和直连传输 (DBI、HTTP、FBI QR、FTP)
- 支持 `ForegroundService` 后台运行的 Android 版本、13 套主题 (`STORM PRISM`)、13 种强调色、11 款字体与 16 种语言 (含 RTL)

运行 `Setup.exe` 安装到 Windows，解压 `Portable.zip` 便携使用，或在 Android 上安装 `.apk` 文件。

</div>

</details>
