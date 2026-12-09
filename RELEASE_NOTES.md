> 💡 **Релиз 8.2.20** - *Корректное определение и обложка Dave the Diver (фильтрация companion Control NCA), поддержка сжатых таблиц NACP v2 и гарантированный вывод заданных русских имен во вкладке «Информация»*

---

## Русский

### 🚀 Ключевые исправления и улучшения (STORM SWITCH BOX 8.2.20)
- 🌟 **[Точное определение основной игры и обложки при нескольких Control NCA (`CatalogScannerService.cs`, `SwitchFormatService.cs`, `ControlEditorService.cs`)]**: Устранена ошибка, из-за которой образы с companion-приложением в одном контейнере (например, `Dave the Diver` с `control.nca` от `The Art of DAVE THE DIVER` / `01005EC01E6A4000`) жадно подхватывали первый Control NCA вместо основного TitleID игры (`010097F018538000`). Выбор `Control NCA`, названия, издателя и обложки теперь опирается на приоритетный Base TitleID (`имя файла` -> `Application CNMT` -> `Patch CNMT` -> `Program NCA`), а ключи тикетов контейнера сразу регистрируются в `ExternalKeySet`.
- 🌟 **[Декомпрессия NACP v2 и отображение русских имен в «Информации» (`NacpTitleHelper.cs`, `CatalogScannerService.cs`, `ControlEditorService.cs`, `SwitchFormatService.cs`)]**: Добавлен общий модуль `NacpTitleHelper` с поддержкой raw-deflate таблиц названий HOS 19+/20+ (включая `Dave the Diver` и `Little Nightmares III`), резервным чтением `Acd_1/control.nacp` и безопасной декомпрессией `EnsureUncompressedNacp` перед правкой в Студии NACP. Заданные (официальные и кастомные) русские названия в слоте `[11]` теперь гарантированно считываются и отображаются в разделе «Информация».
- 🌟 **[Исправление образа `Dave the Diver` на диске без пересжатия NCZ]**: Исключены посторонние записи артбука `01005ec01e6a4...`, пересобран канонический базовый Control NCA (`010097F018538000`, `DAVE THE DIVER`, `Mintrocket`, официальная обложка) с обновлением `Application CNMT` и полной проверкой `nsz --verify`.

<details>

<summary><b>📋 Полный список изменений (нажмите, чтобы развернуть)</b></summary>

- 🔹 **[Services/NacpTitleHelper.cs]**: Новый общий класс `NacpTitleHelper` (`Parse`, `TryDecompressCompressedTitleTable`, `EnsureUncompressedNacp`, `ContainsCyrillic`, `HasGarbageCharacters`) с поддержкой до 32 слотов названий и издателей из raw-deflate таблицы NACP v2.
- 🔹 **[Services/CatalogScannerService.cs]**: Регистрация сырых ключей `.tik` в `ExternalKeySet`; отбор `ControlNcaCandidate` по приоритетному Base TitleID контейнера; поддержка `Acd_1/control.nacp` и `Acd_1/icon_*.dat`; приоритетное сохранение заданных русских и кириллических названий для раздела «Информация».
- 🔹 **[Services/ControlEditorService.cs]**: Регистрация тикетов контейнера при открытии в Студии NACP, фильтрация Control NCA по Base TitleID, распаковка NACP v2 через `NacpTitleHelper` и синхронное обновление `Acd_1/control.nacp`.
- 🔹 **[Services/SwitchFormatService.cs]**: Обновлены `ParseNsp` и `ParseNacpStrings` для фильтрации companion Control NCA и поддержки сжатых таблиц NACP v2.
- 🔹 **[Релиз 8.2.20]**: Обновлены версии Windows (`8.2.20`) и Android (`versionCode = 8220`, `versionName = "8.2.20"`).

</details>

---

<details>

<summary><b>🌐 English Changelog (click to expand)</b></summary>

### 🚀 Key Improvements & Fixes (STORM SWITCH BOX 8.2.20)

- 🔸 Fixed wrong title and cover detection when a container contains multiple Control NCAs from companion apps (e.g., `Dave the Diver` picking `The Art of DAVE THE DIVER` / `01005EC01E6A4000` ahead of `010097F018538000`) by ranking Control NCAs against the primary Base TitleID (`filename`, `Application CNMT`, `Patch CNMT`, `Program NCA`) and registering container `.tik` keys in `ExternalKeySet` (`CatalogScannerService.cs`, `ControlEditorService.cs`, `SwitchFormatService.cs`).
- 🔸 Added `NacpTitleHelper` to decompress HOS 19+/20+ NACP v2 raw-deflate title tables (fixing `Dave the Diver`, `Little Nightmares III`, and NACP metadata editing via `EnsureUncompressedNacp`), added `Acd_1/control.nacp` fallback + patching, and ensured official and custom Russian titles (`Title[11]`) reliably display in Info (`8.2.20`, `versionCode = 8220`).

</details>

---

## English

- Fixed companion Control NCA misdetection (such as `Dave the Diver` showing `The Art of DAVE THE DIVER`), added HOS 19+/20+ NACP v2 title table decompression across scanner, parser, and NACP Studio, and ensured official and custom Russian titles reliably display in Info (`8.2.20`, `versionCode = 8220`).

## Deutsch

- Fehlerhafte Erkennung durch Companion-Control-NCAs (z. B. `Dave the Diver` als `The Art of DAVE THE DIVER`) behoben, NACP-v2-Titelkompression (HOS 19+/20+) im Scanner und NACP-Studio unterstutzt und die Anzeige russischer Spieletitel in den Informationen sichergestellt (`8.2.20`, `versionCode = 8220`).

## Français

- Correction de la detection erronee via des Control NCA compagnons (comme `Dave the Diver` identifie comme `The Art of DAVE THE DIVER`), prise en charge de la decompression des tables NACP v2 (HOS 19+/20+) et affichage garanti des titres russes definis dans l'onglet Informations (`8.2.20`, `versionCode = 8220`).

## 简体中文

- 修复多 Control NCA 容器被伴侣应用误识别的问题（如《潜水员戴夫》被识别为《The Art of DAVE THE DIVER》），新增 HOS 19+/20+ NACP v2 压缩标题表解压支持，并确保“信息”页面准确显示预设与内置的俄语游戏名称 (`8.2.20`, `versionCode = 8220`)。

## 한국어

- 동봉 컴패니언 앱의 Control NCA로 인해 게임 이름과 커버가 잘못 인식되던 문제(예: `Dave the Diver`가 `The Art of DAVE THE DIVER`로 표시)를 수정하고, HOS 19+/20+ NACP v2 압축 제목 테이블 해제 및 정보 탭의 러시아어 제목 표시를 보장했습니다 (`8.2.20`, `versionCode = 8220`).

## 日本語

- 同梱アプリ側の Control NCA を誤検出する不具合（例: `Dave the Diver` が `The Art of DAVE THE DIVER` と判定される問題）を修正し、HOS 19+/20+ の NACP v2 圧縮タイトル展開に対応して「情報」タブでのロシア語タイトル表示を確実化しました (`8.2.20`, `versionCode = 8220`)。

## Español

- Corregida la deteccion incorrecta por Control NCA secundarios (como `Dave the Diver` detectado como `The Art of DAVE THE DIVER`), anadido soporte de descompresion para tablas de titulos NACP v2 (HOS 19+/20+) y garantizada la visualizacion de nombres rusos configurados en Informacion (`8.2.20`, `versionCode = 8220`).

## Italiano

- Risolto il rilevamento errato dovuto ai Control NCA secondari (come `Dave the Diver` riconosciuto come `The Art of DAVE THE DIVER`), aggiunto il supporto alla decompressione delle tabelle NACP v2 (HOS 19+/20+) e garantita la visualizzazione dei titoli russi impostati nella sezione Informazioni (`8.2.20`, `versionCode = 8220`).

## Português

- Corrigida a deteccao incorreta causada por Control NCA secundarios (como `Dave the Diver` identificado como `The Art of DAVE THE DIVER`), adicionado suporte a descompressao das tabelas NACP v2 (HOS 19+/20+) e garantida a exibicao dos titulos em russo definidos na aba Informacoes (`8.2.20`, `versionCode = 8220`).

## हिन्दी

- कम्पेनियन ऐप Control NCA के कारण गलत पहचान (जैसे `Dave the Diver` का `The Art of DAVE THE DIVER` दिखना) ठीक की गई, HOS 19+/20+ NACP v2 संपीड़ित शीर्षक तालिका डीकंप्रेशन जोड़ा गया और Info टैब में निर्धारित रूसी नामों का सही प्रदर्शन सुनिश्चित किया गया (`8.2.20`, `versionCode = 8220`)।

---

<details>

<summary><b>📦 Файлы и вложения к релизу (нажмите, чтобы развернуть)</b></summary>

- 🖥️ **`STORM_SWITCH_BOX_8.2.20_Setup.exe`** (`220,00 МБ`, SHA-256: `4D0AAD4020D971F26288B36E9F83359FB9DF3D8A3A09A0E20B0E3648E47AB139`) - официальный установщик для Windows 10/11 x64 с цифровой подписью `CN=STORM TEAM` (включает `.NET` runtime, сертификат `STORM_Certificate.cer` и все инструменты).
- 📦 **`STORM_SWITCH_BOX_8.2.20_win-x64.zip`** (`151,52 МБ`, SHA-256: `4C267B9B9812B5E1F0F7618C1E17B241B7CA80BABDFC197046C98AFDDBD5652F`) - портативная автономная сборка Windows x64 без установки.
- 📱 **`STORM_SWITCH_BOX_8.2.20.apk`** (`14,50 МБ`, SHA-256: `E897A1880988A93AF383FC9DEC78C9B0E0324326752AFF5ADF0D81C4A3F832B8`) - сборка для Android 8.0+ (`minSdk 26`, `arm64-v8a` и `x86_64`, подпись `CN=STORM SERTIFICATE`).
- 🛡️ **Контроль целостности**: Все бинарные файлы собраны из официального исходного кода, подписаны сертификатами проекта и проверены перед публикацией.

</details>
