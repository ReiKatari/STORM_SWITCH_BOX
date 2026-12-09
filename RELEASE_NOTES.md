> 💡 **Релиз 8.2.22** - *Прямое переименование игр (English и Русское названия) во вкладке «Информация», однотомное быстрое обновление NACP/SMDH без пересжатия и раздельные RU-слоты для Nintendo 3DS*

---

## Русский

### 🚀 Ключевые исправления и улучшения (STORM SWITCH BOX 8.2.22)
- 🌟 **[Прямое переименование игр в «Информации» (`CatalogPage.xaml`, `CatalogPage.xaml.cs`)]**: Добавлены пункт контекстного меню карточки игры **«Переименовать игру (English / Русское)...»** и кнопка **«Переименовать игру (EN / RU)»** в карточке подробной информации. Поля **«Название игры (English / основное)»** и **«Название игры (Русское)»** записываются напрямую в `control.nacp` / 3DS `SMDH` без пересжатия игры и сразу обновляются на карточке.
- 🌟 **[Однотомный быстрый патч метаданных (`ControlEditorService.cs`) и 3DS RU SMDH (`IconBadgeStudioService.cs`)]**: Временная пересборка контейнера при патче метаданных теперь выполняется на том же диске, что и целевой образ, исключая лишнее кросс-дисковое копирование крупных `.nsz` файлов; в `BuildSmdhBytes` добавлена раздельная запись английского и русского (`slot 10`) заголовков для Nintendo 3DS.

<details>

<summary><b>📋 Полный список изменений (нажмите, чтобы развернуть)</b></summary>

- 🔹 **[Views/CatalogPage.xaml & Views/CatalogPage.xaml.cs]**: Контекстное меню карточки `CardRenameGame_Click`, кнопка `DetailRenameGameButton` и `RenameCatalogItemAsync` для быстрого переименования Switch / Switch 2 / 3DS игр прямо из раздела «Информация».
- 🔹 **[Services/ControlEditorService.cs]**: Размещение `.storm_ctrl_patch_*.tmp` на том же томе для быстрого обновления крупных контейнеров.
- 🔹 **[Services/IconBadgeStudioService.cs]**: Раздельная запись `TitleNameEnglish` и `TitleNameRussian` (слот `10`) в 3DS SMDH.
- 🔹 **[Релиз 8.2.22]**: Обновлены версии Windows (`8.2.22`) и Android (`versionCode = 8222`, `versionName = "8.2.22"`).

</details>

---

<details>

<summary><b>🌐 English Changelog (click to expand)</b></summary>

### 🚀 Key Improvements & Fixes (STORM SWITCH BOX 8.2.22)

- 🔸 Added direct in-place renaming of **English / Primary** and **Russian** titles directly inside **Info (`CatalogPage`)** via card context menu and the detail view button, updating `control.nacp` (Base + Update Control NCA) or 3DS `SMDH` without recompression (`CatalogPage.xaml`, `CatalogPage.xaml.cs`).
- 🔸 Staged rebuilt temporary `.tmp` containers on the same volume in `ControlEditorService.ApplyCustomMetadataAsync` to eliminate cross-volume transfers on large `.nsz` files, and added separate Russian (`slot 10`) title writing in `IconBadgeStudioService.BuildSmdhBytes` (`8.2.22`, `versionCode = 8222`).

</details>

---

## English

- Added direct in-place game renaming (English and Russian titles) directly inside the Info tab via card context menu and details panel, faster same-volume NACP container patching, and separate Russian SMDH title slot support (`8.2.22`, `versionCode = 8222`).

## Deutsch

- Direkte Umbenennung von Spielen (Englisch und Russisch) direkt im Tab Informationen per Kontextmenu und Detailansicht, schnelleres Same-Volume-Patching von NACP-Containern sowie getrennte russische SMDH-Titelslots hinzugefugt (`8.2.22`, `versionCode = 8222`).

## Français

- Renommage direct des jeux (titres anglais et russe) dans l'onglet Informations via le menu contextuel et le panneau de details, patch plus rapide sur le meme volume et prise en charge separee du slot russe SMDH 3DS (`8.2.22`, `versionCode = 8222`).

## 简体中文

- 在“信息”页面新增直接重命名游戏（英语和俄语名称）功能（支持右键菜单与详情页按钮），优化同卷临时文件写入以加速大型镜像更新，并支持 3DS SMDH 独立俄语槽位 (`8.2.22`, `versionCode = 8222`)。

## 한국어

- 정보 탭 카드 우클릭 메뉴 및 상세 창에서 게임의 영어 및 러시아어 제목을 직접 수정하는 기능을 추가하고, 동일 볼륨 임시 파일 패치 최적화 및 3DS SMDH 러시아어 슬롯 분리를 지원했습니다 (`8.2.22`, `versionCode = 8222`).

## 日本語

- 「情報」タブのカード右クリックメニューおよび詳細パネルから英語・ロシア語タイトルを直接変更する機能を追加し、同一ボリュームでの高速 NACP パッチと 3DS SMDH のロシア語スロット個別保存に対応しました (`8.2.22`, `versionCode = 8222`)。

## Español

- Anadido renombrado directo de juegos (titulo en ingles y ruso) en la pestana Informacion mediante menu contextual y panel de detalles, parcheo NACP mas rapido en el mismo volumen y soporte separado de ranura rusa en SMDH (`8.2.22`, `versionCode = 8222`).

## Italiano

- Aggiunta la rinomina diretta dei giochi (titolo inglese e russo) nella scheda Informazioni dal menu contestuale e dai dettagli, patching NACP piu rapido sullo stesso volume e supporto separato per lo slot russo SMDH 3DS (`8.2.22`, `versionCode = 8222`).

## Português

- Adicionada renomeacao direta de jogos (titulo em ingles e russo) na aba Informacoes via menu de contexto e painel de detalhes, patch NACP mais rapido no mesmo volume e suporte separado ao slot russo SMDH 3DS (`8.2.22`, `versionCode = 8222`).

## हिन्दी

- Info टैब के कार्ड कॉन्टेक्स्ट मेनू और विवरण पैनल से सीधे अंग्रेजी और रूसी गेम शीर्षक बदलने की सुविधा, तेज़ सेम-वॉल्यूम NACP पैचिंग और 3DS SMDH अलग रूसी स्लॉट समर्थन जोड़ा गया (`8.2.22`, `versionCode = 8222`)।

---

<details>

<summary><b>📦 Файлы и вложения к релизу (нажмите, чтобы развернуть)</b></summary>

- 🖥️ **`STORM_SWITCH_BOX_8.2.22_Setup.exe`** (`220,01 МБ`, SHA-256: `10C62C474E2D65FD923380E996CC878C79EE50C7071A2B1F1ADB19C67EFAB45B`) - официальный установщик для Windows 10/11 x64 с цифровой подписью `CN=STORM TEAM` (включает `.NET` runtime, сертификат `STORM_Certificate.cer` и все инструменты).
- 📦 **`STORM_SWITCH_BOX_8.2.22_win-x64.zip`** (`151,53 МБ`, SHA-256: `E2B6688FBE3DFCCAC1E330B7B20B66444505018114D08A6F4EC9BB288C980D40`) - портативная автономная сборка Windows x64 без установки.
- 📱 **`STORM_SWITCH_BOX_8.2.22.apk`** (`14,50 МБ`, SHA-256: `484E43DFA3255B3C5B0318A0059BC94420C33FCD624CA2EEFCE77E92696B298A`) - сборка для Android 8.0+ (`minSdk 26`, `arm64-v8a` и `x86_64`, подпись `CN=STORM SERTIFICATE`).
- 🛡️ **Контроль целостности**: Все бинарные файлы собраны из официального исходного кода, подписаны сертификатами проекта и проверены перед публикацией.

</details>
