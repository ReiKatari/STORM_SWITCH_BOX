> 💡 **Релиз 9.0.1** - *Единая неоновая иконка STORM SWITCH BOX (9-слойные ICO и синхронизация Windows, установщика и Android), переход на именование Portable.zip и полностью обновленный README.md на 16 языках*

---

<details>

<summary><b>Deutsch</b></summary>

### 🚀 Wichtige Verbesserungen und Neuerungen

- 🌟 **Einheitliches STORM Neon-Icon**: Das offizielle App-Icon wurde im einheitlichen Stil von `STORM READER`, `STORM TORRENT` und `STORM NES` neu erstellt (`tools/gen_icon.py`, `1024x1024` Master-PNG und 9-lagige `.ico` von `16` bis `256px`).
- 🌟 **Durchgängige Qualität auf allen Plattformen**: Synchronisierte Verwendung von `Assets/icon.png` unter Windows und im `StormInstaller` (`HighQualityBicubic` statt `ToBitmap()`) sowie gestochen scharfe RGBA-Symbole unter Android (`ic_launcher` und `ic_launcher_round`).
- 🌟 **Einheitliches Portable-Archiv und neues README**: Das Windows-Portable-Archiv heißt jetzt `STORM_SWITCH_BOX_<Version>_Portable.zip` (auch in `9.0.0` angeglichen), und `README.md` wurde von Grund auf nach dem 10-Abschnitts-Standard in 16 Sprachen neu erstellt.

### 📋 Vollständige Liste der Änderungen

- 🔹 Neues `Assets/icon.png` (`1024x1024`), `Assets/icon_128.png`, randloses `logo.png` (`512x512`) und `Assets/StoreLogo.png`.
- 🔹 9-lagige `Assets/AppIcon.ico` und `storm_switch_box.ico` (`16, 20, 24, 32, 40, 48, 64, 128, 256px`) mit dediziertem Tray-Design (`<= 24px`).
- 🔹 Android-Launcher-Icons (`mdpi` bis `xxxhdpi`) und `drawable/app_logo.png` ohne Farbbanding neu generiert (`versionCode = 9001`).
- 🔹 `Build_Release.ps1` und `StormInstaller.csproj` auf `STORM_SWITCH_BOX_$(Version)_Portable.zip` umgestellt und `README.md` komplett erneuert.

</details>

<details>

<summary><b>English</b></summary>

### 🚀 Key Improvements and Highlights

- 🌟 **Unified STORM Neon Icon**: Redesigned the official app icon to match `STORM READER`, `STORM TORRENT`, and `STORM NES` (`tools/gen_icon.py`, `1024x1024` master PNG and 9-layer `.ico` icons from `16` to `256px`).
- 🌟 **Full Icon Continuity Across Platforms**: Wired `Assets/icon.png` directly into Windows About view and `StormInstaller` (`HighQualityBicubic` instead of `ToBitmap()`), and replaced banded Android launcher PNGs with crisp RGBA icons.
- 🌟 **Unified Portable archive naming and rebuilt README**: Renamed the Windows portable archive to `STORM_SWITCH_BOX_<version>_Portable.zip` (including `9.0.0`) and rewrote `README.md` from scratch using the canonical 10-section, 16-language STORM template.

### 📋 Full Changelog

- 🔹 Generated `Assets/icon.png` (`1024x1024`), `Assets/icon_128.png`, full-bleed `logo.png` (`512x512`), and `Assets/StoreLogo.png`.
- 🔹 Built 9-layer `Assets/AppIcon.ico` and `storm_switch_box.ico` (`16, 20, 24, 32, 40, 48, 64, 128, 256px`) with simplified tray rendering (`<= 24px`) and `UnsharpMask`.
- 🔹 Rebuilt crisp Android `drawable/app_logo.png`, `mipmap-*/ic_launcher.png`, and `mipmap-*/ic_launcher_round.png` (`versionCode = 9001`).
- 🔹 Updated `Build_Release.ps1` and `StormInstaller.csproj` to output and embed `STORM_SWITCH_BOX_$(Version)_Portable.zip`; rewrote `README.md` with 5 full-width screenshots and 16 language spoilers.

</details>

<details>

<summary><b>Español</b></summary>

### 🚀 Mejoras y novedades principales

- 🌟 **Icono neón unificado STORM**: Rediseñado el icono oficial para igualar el estilo de `STORM READER`, `STORM TORRENT` y `STORM NES` (`tools/gen_icon.py`, PNG maestro `1024x1024` e `.ico` de 9 capas de `16` a `256px`).
- 🌟 **Continuidad total en todas las plataformas**: Integración directa de `Assets/icon.png` en Windows y `StormInstaller` (`HighQualityBicubic`) y nuevos iconos RGBA nítidos en Android (`ic_launcher` e `ic_launcher_round`).
- 🌟 **Nombre unificado Portable y nuevo README**: El archivo portátil de Windows ahora se llama `STORM_SWITCH_BOX_<versión>_Portable.zip` (también en `9.0.0`) y `README.md` se reescribió desde cero en 16 idiomas.

### 📋 Lista completa de cambios

- 🔹 Generados `Assets/icon.png`, `Assets/icon_128.png`, `logo.png` y `Assets/StoreLogo.png`.
- 🔹 Creados `Assets/AppIcon.ico` y `storm_switch_box.ico` de 9 capas (`16, 20, 24, 32, 40, 48, 64, 128, 256px`).
- 🔹 Actualizados todos los iconos `mipmap-*` y `drawable/app_logo.png` en Android (`versionCode = 9001`).
- 🔹 Actualizados `Build_Release.ps1` y `StormInstaller.csproj` a `_Portable.zip`; `README.md` reconstruido según el estándar STORM.

</details>

<details>

<summary><b>Français</b></summary>

### 🚀 Améliorations et nouveautés principales

- 🌟 **Icône néon STORM unifiée**: Refonte complète de l'icône officielle dans le style de `STORM READER`, `STORM TORRENT` et `STORM NES` (`tools/gen_icon.py`, PNG `1024x1024` et `.ico` 9 couches `16..256px`).
- 🌟 **Continuité parfaite sur Windows et Android**: Utilisation directe de `Assets/icon.png` dans l'application Windows et `StormInstaller` (`HighQualityBicubic`), et nouvelles icônes RGBA nettes sur Android.
- 🌟 **Archive Portable unifiée et nouveau README**: L'archive Windows portable s'appelle désormais `STORM_SWITCH_BOX_<version>_Portable.zip` (y compris `9.0.0`) et `README.md` a été réécrit de zéro en 16 langues.

### 📋 Liste complète des modifications

- 🔹 Nouveaux `Assets/icon.png`, `Assets/icon_128.png`, `logo.png` et `Assets/StoreLogo.png`.
- 🔹 `Assets/AppIcon.ico` et `storm_switch_box.ico` à 9 couches (`16, 20, 24, 32, 40, 48, 64, 128, 256px`).
- 🔹 Icônes Android `drawable/app_logo.png`, `ic_launcher.png` et `ic_launcher_round.png` régénérées (`versionCode = 9001`).
- 🔹 `Build_Release.ps1` et `StormInstaller.csproj` mis à jour vers `_Portable.zip`; `README.md` refondu selon le modèle STORM.

</details>

<details>

<summary><b>Italiano</b></summary>

### 🚀 Miglioramenti e novità principali

- 🌟 **Icona neon STORM unificata**: Ridisegnata l'icona ufficiale nello stesso stile di `STORM READER`, `STORM TORRENT` e `STORM NES` (`tools/gen_icon.py`, PNG `1024x1024` e `.ico` a 9 livelli `16..256px`).
- 🌟 **Coerenza totale su tutte le piattaforme**: `Assets/icon.png` integrata in Windows e `StormInstaller` (`HighQualityBicubic`) e nuove icone Android RGBA nitide.
- 🌟 **Archivio Portable unificato e nuovo README**: L'archivio portatile Windows ora si chiama `STORM_SWITCH_BOX_<versione>_Portable.zip` (incluso `9.0.0`) e `README.md` è stato riscritto da zero in 16 lingue.

### 📋 Elenco completo delle modifiche

- 🔹 Generati `Assets/icon.png`, `Assets/icon_128.png`, `logo.png` e `Assets/StoreLogo.png`.
- 🔹 Creati `Assets/AppIcon.ico` e `storm_switch_box.ico` a 9 livelli (`16..256px`).
- 🔹 Rigenerate le icone Android `mipmap-*` e `drawable/app_logo.png` (`versionCode = 9001`).
- 🔹 Aggiornati `Build_Release.ps1` e `StormInstaller.csproj` a `_Portable.zip`; `README.md` riscritto secondo lo standard STORM.

</details>

<details>

<summary><b>Português (Brasil)</b></summary>

### 🚀 Principais melhorias e novidades

- 🌟 **Ícone neon unificado STORM**: Ícone oficial redesenhado no mesmo padrão de `STORM READER`, `STORM TORRENT` e `STORM NES` (`tools/gen_icon.py`, PNG `1024x1024` e `.ico` de 9 camadas `16..256px`).
- 🌟 **Continuidade em todas as plataformas**: `Assets/icon.png` aplicada no Windows e no `StormInstaller` (`HighQualityBicubic`) e novos ícones RGBA nítidos no Android.
- 🌟 **Nome Portable unificado e novo README**: O pacote portátil do Windows agora se chama `STORM_SWITCH_BOX_<versão>_Portable.zip` (incluindo `9.0.0`) e `README.md` foi reescrito do zero em 16 idiomas.

### 📋 Lista completa de alterações

- 🔹 Gerados `Assets/icon.png`, `Assets/icon_128.png`, `logo.png` e `Assets/StoreLogo.png`.
- 🔹 `Assets/AppIcon.ico` e `storm_switch_box.ico` de 9 camadas (`16..256px`).
- 🔹 Ícones Android `drawable/app_logo.png`, `ic_launcher.png` e `ic_launcher_round.png` recriados (`versionCode = 9001`).
- 🔹 `Build_Release.ps1` e `StormInstaller.csproj` atualizados para `_Portable.zip`; `README.md` reescrito no padrão STORM.

</details>

<details>

<summary><b>Tiếng Việt</b></summary>

### 🚀 Cải tiến và tính năng nổi bật

- 🌟 **Biểu tượng neon STORM đồng nhất**: Thiết kế lại biểu tượng chính thức theo phong cách `STORM READER`, `STORM TORRENT` và `STORM NES` (`tools/gen_icon.py`, PNG `1024x1024` và `.ico` 9 lớp `16..256px`).
- 🌟 **Đồng bộ trên mọi nền tảng**: Dùng trực tiếp `Assets/icon.png` trên Windows và `StormInstaller` (`HighQualityBicubic`), cập nhật toàn bộ biểu tượng RGBA sắc nét cho Android.
- 🌟 **Thống nhất tên gói Portable và viết lại README**: Tệp di động Windows được đổi tên thành `STORM_SWITCH_BOX_<phiên bản>_Portable.zip` (kể cả `9.0.0`) và `README.md` được viết lại từ đầu bằng 16 ngôn ngữ.

### 📋 Danh sách thay đổi đầy đủ

- 🔹 Tạo mới `Assets/icon.png`, `Assets/icon_128.png`, `logo.png` và `Assets/StoreLogo.png`.
- 🔹 Tạo `Assets/AppIcon.ico` và `storm_switch_box.ico` 9 lớp (`16, 20, 24, 32, 40, 48, 64, 128, 256px`).
- 🔹 Cập nhật biểu tượng Android `mipmap-*` và `drawable/app_logo.png` (`versionCode = 9001`).
- 🔹 Cập nhật `Build_Release.ps1` và `StormInstaller.csproj` sang `_Portable.zip`; viết lại `README.md` theo chuẩn STORM.

</details>

<details>

<summary><b>Беларуская</b></summary>

### 🚀 Ключавыя змены і паляпшэнні

- 🌟 **Адзіная неонавая іконка STORM**: перапрацавана афіцыйная іконка ў стылі `STORM READER`, `STORM TORRENT` і `STORM NES` (`tools/gen_icon.py`, PNG `1024x1024` і 9-слаёвы `.ico` `16..256px`).
- 🌟 **Поўная сінхранізацыя на ўсіх платформах**: падключана `Assets/icon.png` у Windows і `StormInstaller` (`HighQualityBicubic`), абноўлены ўсе іконкі Android RGBA.
- 🌟 **Адзіная назва Portable і новы README**: Партатыўны архіў Windows перайменаваны ў `STORM_SWITCH_BOX_<версія>_Portable.zip` (у тым ліку для `9.0.0`), а `README.md` цалкам перапісаны з нуля на 16 мовах.

### 📋 Поўны спіс змяненняў

- 🔹 Згенераваны `Assets/icon.png`, `Assets/icon_128.png`, `logo.png` і `Assets/StoreLogo.png`.
- 🔹 9-слаёвыя `Assets/AppIcon.ico` і `storm_switch_box.ico` (`16, 20, 24, 32, 40, 48, 64, 128, 256px`).
- 🔹 Абноўлены іконкі Android `mipmap-*` і `drawable/app_logo.png` (`versionCode = 9001`).
- 🔹 Абноўлены `Build_Release.ps1` і `StormInstaller.csproj` на `_Portable.zip`; `README.md` перароблены па стандарце STORM.

</details>

<details>

<summary><b>Русский</b></summary>

### 🚀 Ключевые изменения и улучшения

- 🌟 **Единая фирменная неоновая иконка STORM**: полностью переработана официальная иконка `STORM SWITCH BOX` в точном стиле `STORM READER`, `STORM TORRENT` и `STORM NES` (`tools/gen_icon.py`, `2048x2048` -> `1024x1024` squircle PNG и 9-слойный `.ico` `16..256px`).
- 🌟 **100% преемственность на Windows, в установщике и Android**: убрана синтетическая `<Path>`-эмблема из настроек и апскейл `this.Icon.ToBitmap()` из `StormInstaller`, подключена эталонная `Assets/icon.png` (`HighQualityBicubic`), пересозданы все четкие RGBA-иконки Android без постеризации.
- 🌟 **Единое имя `Portable.zip` и новый `README.md`**: портативный архив Windows переименован в `STORM_SWITCH_BOX_<версия>_Portable.zip` (включая ранее опубликованный релиз `9.0.0`), а `README.md` полностью переписан с нуля по эталонному 10-раздельному шаблону на 16 языках.

### 📋 Полный список изменений

- 🔹 Сгенерированы `Assets/icon.png` (`1024x1024`), `Assets/icon_128.png`, полноразмерный `logo.png` (`512x512`) и `Assets/StoreLogo.png` (`1024x1024`).
- 🔹 Собраны 9-слойные `Assets/AppIcon.ico` и `storm_switch_box.ico` (`16, 20, 24, 32, 40, 48, 64, 128, 256px`) с упрощенным слоем для трея (`<= 24px`) и `UnsharpMask`.
- 🔹 Пересозданы Android `drawable/app_logo.png`, `mipmap-*/ic_launcher.png` и круглые `mipmap-*/ic_launcher_round.png` (`versionCode = 9001`).
- 🔹 `Build_Release.ps1` и `StormInstaller.csproj` переведены на `STORM_SWITCH_BOX_$(Version)_Portable.zip` (без дублирования файла), обновлен `README.md` с 5 полноширинными скриншотами и 16 отдельными спойлерами.

</details>

<details>

<summary><b>Українська</b></summary>

### 🚀 Ключові зміни та покращення

- 🌟 **Єдина неонова іконка STORM**: перероблено офіційну іконку у стилі `STORM READER`, `STORM TORRENT` і `STORM NES` (`tools/gen_icon.py`, PNG `1024x1024` та 9-шаровий `.ico` `16..256px`).
- 🌟 **Повна узгодженість на всіх платформах**: `Assets/icon.png` підключено у Windows і `StormInstaller` (`HighQualityBicubic`), оновлено всі іконки Android RGBA.
- 🌟 **Єдина назва Portable і новий README**: Портативний архів Windows перейменовано на `STORM_SWITCH_BOX_<версія>_Portable.zip` (включно з `9.0.0`), а `README.md` повністю переписано з нуля 16 мовами.

### 📋 Повний список змін

- 🔹 Згенеровано `Assets/icon.png`, `Assets/icon_128.png`, `logo.png` та `Assets/StoreLogo.png`.
- 🔹 Зібрано 9-шарові `Assets/AppIcon.ico` і `storm_switch_box.ico` (`16..256px`).
- 🔹 Оновлено іконки Android `mipmap-*` і `drawable/app_logo.png` (`versionCode = 9001`).
- 🔹 Оновлено `Build_Release.ps1` і `StormInstaller.csproj` на `_Portable.zip`; `README.md` перероблено за стандартом STORM.

</details>

<details>

<summary><b>اردو</b></summary>

### 🚀 اہم بہتریاں اور خصوصیات

- 🌟 **متحد STORM نیون آئیکن**: آفیشل آئیکن کو `STORM READER`، `STORM TORRENT` اور `STORM NES` کے انداز میں دوبارہ ڈیزائن کیا گیا (`tools/gen_icon.py`، `1024x1024` PNG اور 9 تہوں والا `.ico`)۔
- 🌟 **تمام پلیٹ فارمز پر یکساں معیار**: Windows اور `StormInstaller` میں `Assets/icon.png` (`HighQualityBicubic`) شامل کیا گیا اور Android آئیکنز کو صاف RGBA میں دوبارہ بنایا گیا۔
- 🌟 **یکساں Portable نام اور نیا README**: Windows پورٹیبل آرکائیو کا نام تبدیل کر کے `STORM_SWITCH_BOX_<version>_Portable.zip` (`9.0.0` سمیت) رکھ دیا گیا اور `README.md` کو 16 زبانوں میں نئے سرے سے لکھا گیا۔

### 📋 مکمل تبدیلیوں کی فہرست

- 🔹 `Assets/icon.png`، `Assets/icon_128.png`، `logo.png` اور `Assets/StoreLogo.png` تیار کیے گئے۔
- 🔹 9 تہوں والے `Assets/AppIcon.ico` اور `storm_switch_box.ico` (`16..256px`)۔
- 🔹 Android لانچر آئیکنز `mipmap-*` اور `drawable/app_logo.png` اپڈیٹ کیے گئے (`versionCode = 9001`)۔
- 🔹 `Build_Release.ps1` اور `StormInstaller.csproj` کو `_Portable.zip` پر منتقل کیا گیا اور `README.md` مکمل طور پر اپڈیٹ کیا گیا۔

</details>

<details>

<summary><b>العربية</b></summary>

### 🚀 أبرز التحسينات والميزات

- 🌟 **أيقونة STORM النيون الموحدة**: إعادة تصميم الأيقونة الرسمية بنفس أسلوب `STORM READER` و`STORM TORRENT` و`STORM NES` (`tools/gen_icon.py`، PNG بدقة `1024x1024` وملف `.ico` من 9 طبقات).
- 🌟 **تناسق كامل عبر المنصات**: دمج `Assets/icon.png` مباشرةً في Windows والمثبت `StormInstaller` (`HighQualityBicubic`) وإعادة إنشاء أيقونات Android بدقة RGBA نقية.
- 🌟 **توحيد اسم Portable وإعادة كتابة README**: تمت إعادة تسمية الأرشيف المحمول لـ Windows إلى `STORM_SWITCH_BOX_<version>_Portable.zip` (بما في ذلك `9.0.0`) وإعادة كتابة `README.md` بالكامل بـ 16 لغة.

### 📋 القائمة الكاملة للتغييرات

- 🔹 إنشاء `Assets/icon.png` و`Assets/icon_128.png` و`logo.png` و`Assets/StoreLogo.png`.
- 🔹 بناء `Assets/AppIcon.ico` و`storm_switch_box.ico` من 9 طبقات (`16..256px`).
- 🔹 تحديث أيقونات Android `mipmap-*` و`drawable/app_logo.png` (`versionCode = 9001`).
- 🔹 تحديث `Build_Release.ps1` و`StormInstaller.csproj` لاستخدام `_Portable.zip` وإعادة بناء `README.md` وفق معيار STORM.

</details>

<details>

<summary><b>हिन्दी</b></summary>

### 🚀 प्रमुख सुधार और विशेषताएं

- 🌟 **एकीकृत STORM नियॉन आइकन**: आधिकारिक आइकन को `STORM READER`, `STORM TORRENT` और `STORM NES` की शैली में फिर से डिज़ाइन किया गया (`tools/gen_icon.py`, `1024x1024` PNG और 9-परत `.ico`)।
- 🌟 **सभी प्लेटफॉर्म पर एकरूपता**: Windows और `StormInstaller` में `Assets/icon.png` (`HighQualityBicubic`) जोड़ा गया और Android आइकन को साफ RGBA में फिर से बनाया गया।
- 🌟 **एकसमान Portable नाम और नया README**: Windows पोर्टेबल आर्काइव का नाम बदलकर `STORM_SWITCH_BOX_<version>_Portable.zip` (`9.0.0` सहित) कर दिया गया और `README.md` को 16 भाषाओं में नए सिरे से लिखा गया।

### 📋 परिवर्तनों की पूरी सूची

- 🔹 नए `Assets/icon.png`, `Assets/icon_128.png`, `logo.png` और `Assets/StoreLogo.png` बनाए गए।
- 🔹 9-परत `Assets/AppIcon.ico` और `storm_switch_box.ico` (`16..256px`)।
- 🔹 Android `mipmap-*` और `drawable/app_logo.png` अपडेट किए गए (`versionCode = 9001`)।
- 🔹 `Build_Release.ps1` और `StormInstaller.csproj` को `_Portable.zip` पर अपडेट किया गया और `README.md` पुनः बनाया गया।

</details>

<details>

<summary><b>বাংলা</b></summary>

### 🚀 মূল উন্নতি এবং নতুন বৈশিষ্ট্য

- 🌟 **একীভূত STORM নিয়ন আইকন**: `STORM READER`, `STORM TORRENT` এবং `STORM NES`-এর আদলে অফিসিয়াল আইকনটি নতুন করে তৈরি করা হয়েছে (`tools/gen_icon.py`, `1024x1024` PNG এবং 9-স্তর `.ico`)।
- 🌟 **সব প্ল্যাটফর্মে সামঞ্জস্য**: Windows এবং `StormInstaller`-এ সরাসরি `Assets/icon.png` (`HighQualityBicubic`) যুক্ত করা হয়েছে এবং Android-এ পরিষ্কার RGBA আইকন তৈরি করা হয়েছে।
- 🌟 **একীভূত Portable নাম ও নতুন README**: Windows পোর্টেবল আর্কাইভটির নাম পরিবর্তন করে `STORM_SWITCH_BOX_<version>_Portable.zip` (`9.0.0` সহ) করা হয়েছে এবং `README.md` ১৬টি ভাষায় নতুন করে লেখা হয়েছে।

### 📋 পরিবর্তনের সম্পূর্ণ তালিকা

- 🔹 নতুন `Assets/icon.png`, `Assets/icon_128.png`, `logo.png` এবং `Assets/StoreLogo.png` তৈরি।
- 🔹 9-স্তর `Assets/AppIcon.ico` এবং `storm_switch_box.ico` (`16..256px`)।
- 🔹 Android `mipmap-*` এবং `drawable/app_logo.png` হালনাগাদ (`versionCode = 9001`)।
- 🔹 `Build_Release.ps1` ও `StormInstaller.csproj` আপডেট করে `_Portable.zip` যুক্ত করা হয়েছে এবং `README.md` পুনর্গঠন করা হয়েছে।

</details>

<details>

<summary><b>日本語</b></summary>

### 🚀 主な改善点と新機能

- 🌟 **統一 STORM ネオンアイコン**: `STORM READER`、`STORM TORRENT`、`STORM NES` と同じデザイン言語で公式アイコンを再設計しました (`tools/gen_icon.py`、`1024x1024` PNG、9 レイヤー `.ico`)。
- 🌟 **全プラットフォームでの一貫性**: Windows と `StormInstaller` に `Assets/icon.png` (`HighQualityBicubic`) を組み込み、Android のランチャーアイコンを鮮明な RGBA 画像で再生成しました。
- 🌟 **Portable 名の統一と README 全面刷新**: Windows ポータブル版アーカイブを `STORM_SWITCH_BOX_<version>_Portable.zip` に改称し (`9.0.0` 含む)、`README.md` を 16 言語対応の標準形式でゼロから書き直しました。

### 📋 変更内容の完全一覧

- 🔹 `Assets/icon.png`、`Assets/icon_128.png`、`logo.png`、`Assets/StoreLogo.png` を再生成。
- 🔹 `16..256px` の 9 レイヤー `Assets/AppIcon.ico` と `storm_switch_box.ico` を作成。
- 🔹 Android `mipmap-*` と `drawable/app_logo.png` を更新 (`versionCode = 9001`)。
- 🔹 `Build_Release.ps1` と `StormInstaller.csproj` を `_Portable.zip` 形式へ更新し、`README.md` を刷新。

</details>

<details>

<summary><b>简体中文</b></summary>

### 🚀 核心改进与新特性

- 🌟 **统一 STORM 霓虹图标**: 参照 `STORM READER`、`STORM TORRENT` 和 `STORM NES` 风格重绘官方图标 (`tools/gen_icon.py`、`1024x1024` PNG 及 9 层 `.ico`)。
- 🌟 **全平台图标一致**: Windows 与 `StormInstaller` 统一使用 `Assets/icon.png` (`HighQualityBicubic`)，并重绘清晰的 Android RGBA 图标。
- 🌟 **统一 Portable 命名并重写 README**: Windows 便携版压缩包统一改名为 `STORM_SWITCH_BOX_<version>_Portable.zip` (含 `9.0.0`)，并按 16 语言标准模板从零重写 `README.md`。

### 📋 完整更新列表

- 🔹 生成 `Assets/icon.png`、`Assets/icon_128.png`、`logo.png` 与 `Assets/StoreLogo.png`。
- 🔹 生成 `16..256px` 9 层 `Assets/AppIcon.ico` 和 `storm_switch_box.ico`。
- 🔹 重建 Android `mipmap-*` 和 `drawable/app_logo.png` (`versionCode = 9001`)。
- 🔹 更新 `Build_Release.ps1` 与 `StormInstaller.csproj` 以生成并内嵌 `_Portable.zip`，重写 `README.md`。

</details>

---

<details>

<summary><b>📦 Файлы и вложения к релизу (нажмите, чтобы развернуть)</b></summary>

- 🖥️ **`STORM_SWITCH_BOX_9.0.1_Setup.exe`** (`223,56 МБ`, SHA-256: `15A52C1074648BE561002CE50BD4475E168EB91B844EBFA07C6E08DC0F08343B`) - официальный установщик для Windows 10/11 x64 с цифровой подписью `CN=STORM TEAM` (включает `.NET` runtime, сертификат `STORM_Certificate.cer` и единую неоновую иконку `app_icon.png`).
- 📦 **`STORM_SWITCH_BOX_9.0.1_Portable.zip`** (`154,26 МБ`, SHA-256: `CD23B1779A7CF551DBE172939C8B08C589D360408FCA4822E79E77F42AD1CF82`) - портативная автономная сборка Windows x64 без установки.
- 📱 **`STORM_SWITCH_BOX_9.0.1.apk`** (`14,80 МБ`, SHA-256: `B0667AC0A18143230BCE1850E3AA5FD102792D293CE672BA2935AE931C3E6B38`) - сборка для Android (`arm64-v8a` и `x86_64`, подпись `CN=STORM SERTIFICATE`, `versionCode = 9001`).
- 🛡️ **Контроль целостности**: Все бинарные файлы собраны из официального исходного кода, подписаны сертификатами проекта и проверены перед публикацией.

</details>
