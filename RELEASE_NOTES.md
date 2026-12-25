> 💡 **Релиз 10.0.0** - *Полный переход STORM SWITCH BOX на нативное ядро Rust (`storm_switch_core`) с собственным движком LibHac, hacPack, NCZ, Switch 2 NUP и 3DS, компактной Windows-оболочкой WebView2, тонким Android JNI клиентом, каталогом SCAT (40 349 игр) и мгновенным поиском RuTracker*

---

<details>

<summary><b>Deutsch</b></summary>

<div>

### 🚀 Wichtige Verbesserungen und Neuerungen

- 🌟 **Komplette Migration auf natives Rust (`storm_switch_core`)**: Eine einzige gemeinsame Bibliothek ersetzt WinUI 3 (.NET), `LibHac`, `hacpack`, `hactoolnet`, `yanu-cli`, Python `nsz` und `StormNczEngine.kt`.
- 🌟 **Eigene Engines für Switch, Switch 2 und 3DS**: Native Unterstützung für `PFS0`, `HFS0`, `XCI`, `IVFC`, `BKTR`, `RomFS`, `CNMT`, `NACP`, `NPDM`, `Ticket`, `NCA`, `NCZ` (Solid und `NCZBLOCK`), `NUP` mit SHA-256-Deduplizierung, `NCSD`, `NCCH`, `CIA`, `SMDH`, `Z3DS` sowie IPS/BPS/`.pchtxt`.
- 🌟 **Deutlich kleiner und schneller**: Windows-Portable-Paket schrumpft von 154 MB auf 23,27 MB (`tao` + `wry` + `axum`), Android-APK auf 10,00 MB (`arm64-v8a` und `x86_64` über JNI mit `ForegroundService`).
- 🌟 **Bibliothek SCAT und RuTracker**: Binärer `SCAT`-Parser für 40 349 Spiele (17 Plattformen), `OnceLock`-Cache für sofortige RuTracker-Suche (7 301 Einträge), `/favicon.ico`-Route, korrigiertes Karten-Raster und sauberes Entfernen von `.portable` bei Standard-Installationen.

</div>

</details>

<details>

<summary><b>English</b></summary>

<div>

### 🚀 Key Improvements and Highlights

- 🌟 **Complete Migration to Native Rust (`storm_switch_core`)**: One shared crate (`rlib` + `cdylib`) replaces WinUI 3 (.NET), `LibHac`, `hacpack`, `hactoolnet`, `yanu-cli`, Python `nsz`, and `StormNczEngine.kt`.
- 🌟 **Native Switch, Switch 2, and 3DS Engines**: Built-in support for `PFS0`, `HFS0`, `XCI`, `IVFC`, `BKTR`, `RomFS`, `CNMT`, `NACP`, `NPDM`, `Ticket` harvesting, `NCA`, `NCZ` (Solid and `NCZBLOCK`), `NUP` with SHA-256 deduplication, `NCSD`, `NCCH`, `CIA`, `SMDH`, `Z3DS`, and IPS/BPS/`.pchtxt` patching.
- 🌟 **Dramatically Smaller and Faster**: Portable Windows archive drops to 23.27 MB (`tao` + `wry` + `axum` WebView2), Setup installer drops to 92.58 MB, and Android APK drops to 10.00 MB (`arm64-v8a` and `x86_64` via JNI with `ForegroundService` and immersive fullscreen).
- 🌟 **SCAT Library and RuTracker Fixes**: Added binary gzipped `SCAT` parser (40,349 games across 17 platforms), cached regex compilation via `OnceLock` for instant RuTracker offline search (7,301 releases), added `/favicon.ico`, fixed library card grid layout, sanitized forbidden dashes, and cleaned `.portable` marker handling in `StormInstaller`.

</div>

</details>

<details>

<summary><b>Español</b></summary>

<div>

### 🚀 Mejoras y novedades principales

- 🌟 **Migración completa a Rust nativo (`storm_switch_core`)**: Una biblioteca compartida sustituye WinUI 3 (.NET), `LibHac`, `hacpack`, `hactoolnet`, `yanu-cli`, Python `nsz` y `StormNczEngine.kt`.
- 🌟 **Motores nativos para Switch, Switch 2 y 3DS**: Soporte integrado para `PFS0`, `HFS0`, `XCI`, `IVFC`, `BKTR`, `RomFS`, `CNMT`, `NACP`, `NPDM`, `Ticket`, `NCA`, `NCZ`, `NUP`, `NCSD`, `NCCH`, `CIA`, `SMDH`, `Z3DS` e IPS/BPS/`.pchtxt`.
- 🌟 **Mucho más ligero y rápido**: Archivo portátil de Windows reducido a 23,27 MB (`tao` + `wry` + `axum`) y APK de Android a 10,00 MB (`arm64-v8a` y `x86_64` por JNI con `ForegroundService`).
- 🌟 **Biblioteca SCAT y RuTracker**: Lector binario `SCAT` (40 349 juegos en 17 plataformas), búsqueda instantánea en RuTracker mediante `OnceLock` (7 301 lanzamientos), ruta `/favicon.ico`, cuadrícula corregida y limpieza de `.portable` en `StormInstaller`.

</div>

</details>

<details>

<summary><b>Français</b></summary>

<div>

### 🚀 Améliorations et nouveautés principales

- 🌟 **Migration complète vers Rust natif (`storm_switch_core`)**: Une bibliothèque commune remplace WinUI 3 (.NET), `LibHac`, `hacpack`, `hactoolnet`, `yanu-cli`, Python `nsz` et `StormNczEngine.kt`.
- 🌟 **Moteurs natifs Switch, Switch 2 et 3DS**: Gestion complète de `PFS0`, `HFS0`, `XCI`, `IVFC`, `BKTR`, `RomFS`, `CNMT`, `NACP`, `NPDM`, `Ticket`, `NCA`, `NCZ`, `NUP`, `NCSD`, `NCCH`, `CIA`, `SMDH`, `Z3DS` et des patchs IPS/BPS/`.pchtxt`.
- 🌟 **Beaucoup plus compact et rapide**: Archive Windows portable réduite à 23,27 Mo (`tao` + `wry` + `axum`) et APK Android à 10,00 Mo (`arm64-v8a` et `x86_64` via JNI avec `ForegroundService`).
- 🌟 **Bibliothèque SCAT et RuTracker**: Analyseur binaire `SCAT` (40 349 jeux sur 17 plateformes), cache `OnceLock` pour une recherche RuTracker instantanée (7 301 fiches), `/favicon.ico`, grille corrigée et gestion propre du marqueur `.portable`.

</div>

</details>

<details>

<summary><b>Italiano</b></summary>

<div>

### 🚀 Miglioramenti e novità principali

- 🌟 **Migrazione completa a Rust nativo (`storm_switch_core`)**: Una singola libreria condivisa sostituisce WinUI 3 (.NET), `LibHac`, `hacpack`, `hactoolnet`, `yanu-cli`, Python `nsz` e `StormNczEngine.kt`.
- 🌟 **Motori nativi Switch, Switch 2 e 3DS**: Supporto completo per `PFS0`, `HFS0`, `XCI`, `IVFC`, `BKTR`, `RomFS`, `CNMT`, `NACP`, `NPDM`, `Ticket`, `NCA`, `NCZ`, `NUP`, `NCSD`, `NCCH`, `CIA`, `SMDH`, `Z3DS` e patch IPS/BPS/`.pchtxt`.
- 🌟 **Molto più leggero e veloce**: Pacchetto portatile Windows ridotto a 23,27 MB (`tao` + `wry` + `axum`) e APK Android a 10,00 MB (`arm64-v8a` e `x86_64` via JNI con `ForegroundService`).
- 🌟 **Libreria SCAT e RuTracker**: Parser binario `SCAT` (40 349 giochi su 17 piattaforme), cache `OnceLock` per ricerca RuTracker istantanea (7 301 titoli), route `/favicon.ico`, griglia schede corretta e pulizia `.portable` in `StormInstaller`.

</div>

</details>

<details>

<summary><b>Português (Brasil)</b></summary>

<div>

### 🚀 Principais melhorias e novidades

- 🌟 **Migração completa para Rust nativo (`storm_switch_core`)**: Uma única biblioteca compartilhada substitui WinUI 3 (.NET), `LibHac`, `hacpack`, `hactoolnet`, `yanu-cli`, Python `nsz` e `StormNczEngine.kt`.
- 🌟 **Motores nativos Switch, Switch 2 e 3DS**: Suporte nativo para `PFS0`, `HFS0`, `XCI`, `IVFC`, `BKTR`, `RomFS`, `CNMT`, `NACP`, `NPDM`, `Ticket`, `NCA`, `NCZ`, `NUP`, `NCSD`, `NCCH`, `CIA`, `SMDH`, `Z3DS` e patches IPS/BPS/`.pchtxt`.
- 🌟 **Muito mais leve e rápido**: Arquivo portátil do Windows reduzido para 23,27 MB (`tao` + `wry` + `axum`) e APK Android para 10,00 MB (`arm64-v8a` e `x86_64` via JNI com `ForegroundService`).
- 🌟 **Biblioteca SCAT e RuTracker**: Parser binário `SCAT` (40 349 jogos em 17 plataformas), cache `OnceLock` para busca instantânea no RuTracker (7 301 tópicos), `/favicon.ico`, grade corrigida e remoção correta de `.portable` no `StormInstaller`.

</div>

</details>

<details>

<summary><b>Tiếng Việt</b></summary>

<div>

### 🚀 Các cải tiến và điểm nổi bật

- 🌟 **Chuyển đổi hoàn toàn sang Rust gốc (`storm_switch_core`)**: Một thư viện dùng chung thay thế WinUI 3 (.NET), `LibHac`, `hacpack`, `hactoolnet`, `yanu-cli`, Python `nsz` và `StormNczEngine.kt`.
- 🌟 **Nhân xử lý Switch, Switch 2 và 3DS gốc**: Hỗ trợ `PFS0`, `HFS0`, `XCI`, `IVFC`, `BKTR`, `RomFS`, `CNMT`, `NACP`, `NPDM`, `Ticket`, `NCA`, `NCZ`, `NUP`, `NCSD`, `NCCH`, `CIA`, `SMDH`, `Z3DS` và vá IPS/BPS/`.pchtxt`.
- 🌟 **Nhỏ gọn và nhanh hơn đáng kể**: Bản Portable Windows giảm còn 23,27 MB (`tao` + `wry` + `axum`) và APK Android còn 10,00 MB (`arm64-v8a`, `x86_64` qua JNI với `ForegroundService`).
- 🌟 **Thư viện SCAT và RuTracker**: Bộ phân tích nhị phân `SCAT` (40 349 trò chơi trên 17 hệ máy), bộ nhớ đệm `OnceLock` giúp tìm RuTracker tức thì (7 301 mục), thêm `/favicon.ico`, sửa lưới thẻ và xử lý đúng tệp `.portable`.

</div>

</details>

<details>

<summary><b>Беларуская</b></summary>

<div>

### 🚀 Галоўныя паляпшэнні і навінкі

- 🌟 **Поўны перанос на натыўны Rust (`storm_switch_core`)**: Адзіная агульная бібліятэка замяняе WinUI 3 (.NET), `LibHac`, `hacpack`, `hactoolnet`, `yanu-cli`, Python `nsz` і `StormNczEngine.kt`.
- 🌟 **Уласныя рухавікі Switch, Switch 2 і 3DS**: Падтрымка `PFS0`, `HFS0`, `XCI`, `IVFC`, `BKTR`, `RomFS`, `CNMT`, `NACP`, `NPDM`, `Ticket`, `NCA`, `NCZ`, `NUP`, `NCSD`, `NCCH`, `CIA`, `SMDH`, `Z3DS` і патчаў IPS/BPS/`.pchtxt`.
- 🌟 **Значна меншы памер і хуткасць**: Партатыўны архіў Windows зменшыўся да 23,27 МБ (`tao` + `wry` + `axum`), Android APK да 10,00 МБ (`arm64-v8a`, `x86_64` праз JNI з `ForegroundService`).
- 🌟 **Каталог SCAT і RuTracker**: Бінарны парсер `SCAT` (40 349 гульняў, 17 платформаў), кэш `OnceLock` для імгненнага пошуку RuTracker (7 301 рэліз), маршрут `/favicon.ico`, выпраўленая сетка картак і карэктнае выдаленне `.portable`.

</div>

</details>

<details>

<summary><b>Русский</b></summary>

<div>

### 🚀 Ключевые изменения и улучшения

- 🌟 **Полный перенос на нативный Rust (`storm_switch_core`)**: единый общий крейт (`rlib` + `cdylib`) полностью заменил WinUI 3 (.NET), `LibHac`, `hacpack`, `hactoolnet`, `yanu-cli`, Python `nsz` и монолитный Android `StormNczEngine.kt`.
- 🌟 **Собственные движки Switch, Switch 2 и 3DS**: нативная реализация `PFS0`, `HFS0`, `XCI`, `IVFC`, `BKTR`, `RomFS`, `CNMT`, `NACP`, `NPDM`, сбора `Ticket`, `NCA`, `NCZ` (Solid и `NCZBLOCK` v2 на `rayon`), `NUP` 1.0 с дедупликацией SHA-256 и Zstd, потоковой сборки `hacpack`, `NCSD`/`NCCH`/`CIA`/`SMDH`, `Z3DS` и патчера IPS/BPS/`.pchtxt`.
- 🌟 **Компактные размеры и высокая скорость**: портативная сборка Windows уменьшилась с 154 МБ до **23,27 МБ** (`tao` + `wry` + `axum` WebView2), установщик до **92,58 МБ**, Android APK до **10,00 МБ** (`arm64-v8a` и `x86_64` через JNI с `ForegroundService` и полноэкранным режимом).
- 🌟 **Каталог SCAT (40 349 игр) и мгновенный поиск RuTracker (7 301 релиз)**: добавлен бинарный парсер gzipped `SCAT` на 17 платформ, закэшированы regex (`OnceLock`) для мгновенного поиска без задержек, добавлен маршрут `/favicon.ico`, исправлена сетка карточек библиотеки, санитизация тире и удаление `.portable` в `StormInstaller` при стандартной установке и тихом обновлении.

### 📋 Полный список изменений

- 🔹 **[src/hac/, src/hacpack/, src/n3ds/]**: Полностью перенесенные нативные модули работы с контейнерами Switch, Switch 2 и 3DS (26 модульных тестов пройдены).
- 🔹 **[src/main.rs, src/web.rs, src/ipc.rs, ui/]**: Защищенный локальный HTTP/SSE-сервер (`axum`) с токеном сессии, CSP, 9 темами, 13 акцентами, 10 шрифтами и 16 языками (RTL для `ar` и `ur`).
- 🔹 **[android/]**: Тонкая оболочка Kotlin (`MainActivity.kt` с immersive fullscreen, `StormBackgroundService.kt`, `RustCore.kt`) над `libstorm_switch_core.so` (`versionCode = 10000`, `versionName = "10.0.0"`).
- 🔹 **[installer/StormInstaller/Program.cs, Build_Release.ps1]**: Исправлено удаление маркера `.portable` при стандартной установке и тихом обновлении; добавлен автоподбор JDK 21.

</div>

</details>

<details>

<summary><b>Українська</b></summary>

<div>

### 🚀 Ключові покращення та новинки

- 🌟 **Повний перехід на нативний Rust (`storm_switch_core`)**: Єдина спільна бібліотека замінює WinUI 3 (.NET), `LibHac`, `hacpack`, `hactoolnet`, `yanu-cli`, Python `nsz` та `StormNczEngine.kt`.
- 🌟 **Власні рушії Switch, Switch 2 і 3DS**: Нативна підтримка `PFS0`, `HFS0`, `XCI`, `IVFC`, `BKTR`, `RomFS`, `CNMT`, `NACP`, `NPDM`, `Ticket`, `NCA`, `NCZ`, `NUP`, `NCSD`, `NCCH`, `CIA`, `SMDH`, `Z3DS` та патчів IPS/BPS/`.pchtxt`.
- 🌟 **Значно компактніше та швидше**: Портативна версія Windows зменшилася до 23,27 МБ (`tao` + `wry` + `axum`), Android APK до 10,00 МБ (`arm64-v8a` і `x86_64` через JNI із `ForegroundService`).
- 🌟 **Каталог SCAT та RuTracker**: Бінарний парсер `SCAT` (40 349 ігор на 17 платформах), кеш `OnceLock` для миттєвого пошуку RuTracker (7 301 реліз), `/favicon.ico`, виправлена сітка карток та прибирання `.portable`.

</div>

</details>

<details>

<summary><b>اردو</b></summary>

<div dir="rtl">

### 🚀 اہم بہتریاں اور نئی خصوصیات

- 🌟 **مکمل طور پر مقامی Rust (`storm_switch_core`) پر منتقلی**: ایک مشترکہ لائبریری WinUI 3 (.NET)، `LibHac`، `hacpack`، `hactoolnet`، `yanu-cli`، Python `nsz` اور `StormNczEngine.kt` کی جگہ لیتی ہے۔
- 🌟 **Switch، Switch 2 اور 3DS کے مقامی انجن**: `PFS0`، `HFS0`، `XCI`، `IVFC`، `BKTR`، `RomFS`، `CNMT`، `NACP`، `NPDM`، `Ticket`، `NCA`، `NCZ`، `NUP`، `NCSD`، `NCCH`، `CIA`، `SMDH`، `Z3DS` اور IPS/BPS/`.pchtxt` پیچز کی مکمل حمایت۔
- 🌟 **نمایاں طور پر چھوٹا اور تیز**: Windows پورٹیبل آرکائیو 23.27 MB (`tao` + `wry` + `axum`) اور Android APK صرف 10.00 MB (`arm64-v8a` اور `x86_64` بذریعہ JNI اور `ForegroundService`)۔
- 🌟 **SCAT لائبریری اور RuTracker**: 17 پلیٹ فارمز کے 40,349 گیمز کے لیے بائنری `SCAT` پارسر، فوری RuTracker تلاش کے لیے `OnceLock` کیش (7,301 ریلیزز)، `/favicon.ico`، درست کارڈ گرڈ اور `StormInstaller` میں `.portable` صفائی۔

</div>

</details>

<details>

<summary><b>العربية</b></summary>

<div dir="rtl">

### 🚀 أبرز التحسينات والميزات الجديدة

- 🌟 **الانتقال الكامل إلى Rust الأصلي (`storm_switch_core`)**: مكتبة مشتركة واحدة تستبدل WinUI 3 (.NET) و`LibHac` و`hacpack` و`hactoolnet` و`yanu-cli` وPython `nsz` و`StormNczEngine.kt`.
- 🌟 **محركات أصلية لأجهزة Switch وSwitch 2 و3DS**: دعم مدمج لصيغ `PFS0` و`HFS0` و`XCI` و`IVFC` و`BKTR` و`RomFS` و`CNMT` و`NACP` و`NPDM` و`Ticket` و`NCA` و`NCZ` و`NUP` و`NCSD` و`NCCH` و`CIA` و`SMDH` و`Z3DS` وتعديلات IPS/BPS/`.pchtxt`.
- 🌟 **حجم أصغر بكثير وأداء أسرع**: انخفضت حزمة Windows المحمولة إلى 23.27 MB (`tao` + `wry` + `axum`) وحزمة Android APK إلى 10.00 MB (`arm64-v8a` و`x86_64` عبر JNI مع `ForegroundService`).
- 🌟 **مكتبة SCAT وRuTracker**: محلل ثنائي لقاعدة `SCAT` (40,349 لعبة عبر 17 منصة)، وذاكرة `OnceLock` لبحث فوري في RuTracker (7,301 إصدار)، ومسار `/favicon.ico`، وإصلاح شبكة البطاقات وتنظيف `.portable` في `StormInstaller`.

</div>

</details>

<details>

<summary><b>हिन्दी</b></summary>

<div>

### 🚀 मुख्य सुधार और नई सुविधाएँ

- 🌟 **नेटिव Rust (`storm_switch_core`) में पूर्ण माइग्रेशन**: एक साझा लाइब्रेरी WinUI 3 (.NET), `LibHac`, `hacpack`, `hactoolnet`, `yanu-cli`, Python `nsz` और `StormNczEngine.kt` का स्थान लेती है।
- 🌟 **नेटिव Switch, Switch 2 और 3DS इंजन**: `PFS0`, `HFS0`, `XCI`, `IVFC`, `BKTR`, `RomFS`, `CNMT`, `NACP`, `NPDM`, `Ticket`, `NCA`, `NCZ`, `NUP`, `NCSD`, `NCCH`, `CIA`, `SMDH`, `Z3DS` और IPS/BPS/`.pchtxt` पैच का पूर्ण समर्थन।
- 🌟 **काफी छोटा और तेज़**: Windows पोर्टेबल पैकेज 23.27 MB (`tao` + `wry` + `axum`) और Android APK 10.00 MB (`arm64-v8a`, `x86_64`, JNI और `ForegroundService`)।
- 🌟 **SCAT लाइब्रेरी और RuTracker**: 17 प्लेटफॉर्म के 40,349 गेम के लिए बाइनरी `SCAT` पार्सर, `OnceLock` कैश से तुरंत RuTracker खोज (7,301 रिलीज़), `/favicon.ico`, ठीक किया गया कार्ड ग्रिड और `StormInstaller` में `.portable` की सफाई।

</div>

</details>

<details>

<summary><b>বাংলা</b></summary>

<div>

### 🚀 প্রধান উন্নতি এবং নতুন বৈশিষ্ট্য

- 🌟 **নেটিভ Rust (`storm_switch_core`)-এ সম্পূর্ণ মাইগ্রেশন**: একটি একক শেয়ার্ড লাইব্রেরি WinUI 3 (.NET), `LibHac`, `hacpack`, `hactoolnet`, `yanu-cli`, Python `nsz` এবং `StormNczEngine.kt` প্রতিস্থাপন করেছে।
- 🌟 **নেটিভ Switch, Switch 2 এবং 3DS ইঞ্জিন**: `PFS0`, `HFS0`, `XCI`, `IVFC`, `BKTR`, `RomFS`, `CNMT`, `NACP`, `NPDM`, `Ticket`, `NCA`, `NCZ`, `NUP`, `NCSD`, `NCCH`, `CIA`, `SMDH`, `Z3DS` এবং IPS/BPS/`.pchtxt` প্যাচের পূর্ণ সমর্থন।
- 🌟 **অনেক ছোট এবং দ্রুত**: Windows পোর্টেবল প্যাকেজ কমে 23.27 MB (`tao` + `wry` + `axum`) এবং Android APK কমে 10.00 MB (`arm64-v8a`, `x86_64`, JNI এবং `ForegroundService`)।
- 🌟 **SCAT লাইব্রেরি এবং RuTracker**: 17টি প্ল্যাটফর্মের 40,349টি গেমের বাইনারি `SCAT` পার্সার, `OnceLock` ক্যাশের মাধ্যমে তাৎক্ষণিক RuTracker অনুসন্ধান (7,301টি রিলিজ), `/favicon.ico`, সঠিক কার্ড গ্রিড এবং `.portable` মার্কার পরিষ্কারকরণ।

</div>

</details>

<details>

<summary><b>日本語</b></summary>

<div>

### 🚀 主な改善点と新機能

- 🌟 **ネイティブ Rust (`storm_switch_core`) への完全移行**: 単一の共通ライブラリにより WinUI 3 (.NET)、`LibHac`、`hacpack`、`hactoolnet`、`yanu-cli`、Python `nsz`、`StormNczEngine.kt` を置換しました。
- 🌟 **Switch、Switch 2、3DS ネイティブエンジン**: `PFS0`、`HFS0`、`XCI`、`IVFC`、`BKTR`、`RomFS`、`CNMT`、`NACP`、`NPDM`、`Ticket`、`NCA`、`NCZ`、`NUP`、`NCSD`、`NCCH`、`CIA`、`SMDH`、`Z3DS`、IPS/BPS/`.pchtxt` パッチを内蔵。
- 🌟 **大幅に軽量化・高速化**: Windows ポータブル版は 23.27 MB (`tao` + `wry` + `axum`)、Android APK は 10.00 MB (`arm64-v8a` / `x86_64`、JNI + `ForegroundService`) に縮小。
- 🌟 **SCAT ライブラリと RuTracker 修正**: 17 プラットフォーム 40,349 タイトルのバイナリ `SCAT` パーサー、`OnceLock` キャッシュによる高速 RuTracker 検索 (7,301 件)、`/favicon.ico` 対応、カードグリッド修正、`StormInstaller` での `.portable` クリーンアップ。

</div>

</details>

<details>

<summary><b>简体中文</b></summary>

<div>

### 🚀 核心改进与新特性

- 🌟 **全面迁移至原生 Rust (`storm_switch_core`)**: 单一共享核心库全面取代 WinUI 3 (.NET)、`LibHac`、`hacpack`、`hactoolnet`、`yanu-cli`、Python `nsz` 及 `StormNczEngine.kt`。
- 🌟 **原生 Switch、Switch 2 与 3DS 引擎**: 内置支持 `PFS0`、`HFS0`、`XCI`、`IVFC`、`BKTR`、`RomFS`、`CNMT`、`NACP`、`NPDM`、`Ticket`、`NCA`、`NCZ`、`NUP`、`NCSD`、`NCCH`、`CIA`、`SMDH`、`Z3DS` 及 IPS/BPS/`.pchtxt` 补丁。
- 🌟 **体积大幅缩减、速度显著提升**: Windows 便携版降至 23.27 MB (`tao` + `wry` + `axum`)，安装程序降至 92.58 MB，Android APK 降至 10.00 MB (`arm64-v8a` 与 `x86_64`，JNI + `ForegroundService`)。
- 🌟 **SCAT 游戏库与 RuTracker 优化**: 新增二进制 `SCAT` 解析器 (17 平台 40,349 款游戏)，通过 `OnceLock` 缓存实现 RuTracker 离线索引秒搜 (7,301 条)，补充 `/favicon.ico`，修复卡片网格布局并完善 `StormInstaller` 的 `.portable` 清理逻辑。

</div>

</details>

---

<details>

<summary><b>📦 Файлы и вложения к релизу (нажмите, чтобы развернуть)</b></summary>

| Файл | Размер | SHA-256 |
| --- | --- | --- |
| `STORM_SWITCH_BOX_10.0.0_Setup.exe` | 92.58 MB (97 072 840 B) | `764D6F7C6BB672898361057C5147A3C5C9A1A4ABE67F28685CB9C05A9431C929` |
| `STORM_SWITCH_BOX_10.0.0_Portable.zip` | 23.27 MB (24 401 714 B) | `65AAAB20337EFACD82A65564175B7CA6FBBAA138FB7FC79E232F6B5D03456172` |
| `STORM_SWITCH_BOX_10.0.0.apk` | 10.00 MB (10 483 977 B) | `160217CD8D6D5ACBF8AF6EFDE4E45BBB453F2E4B333EBE69BD25D05B1E2099F0` |

- 📁 **Прикреплённые файлы**: Исполняемые файлы, инсталлятор и APK доступны в секции **Assets** ниже.
- 🛡️ **Контроль целостности**: Все бинарные файлы собраны из официального исходного кода и подписаны (`CN=STORM TEAM` для Windows, `CN=STORM SERTIFICATE` для Android).
- 💻 **Установка**: Запустите `STORM_SWITCH_BOX_10.0.0_Setup.exe`, распакуйте `STORM_SWITCH_BOX_10.0.0_Portable.zip` или установите `STORM_SWITCH_BOX_10.0.0.apk`.

</details>
