> 💡 **Релиз 8.2.18** - *Плашки модов и локализаций в библиотеке игр, исправление ложных DLC-обновлений RuTracker и кнопка пропуска текущего обновления до выхода нового*

---

## Русский

### 🚀 Ключевые исправления и улучшения (STORM SWITCH BOX 8.2.18)
- 🌟 **[Плашки модов и локализаций на карточках (`CatalogItem.cs`, `CatalogScannerService.cs`, `CatalogPage.xaml`)]**: Для модифицированных и русифицированных образов (например, дубликат `49 Keys` с `[MOD - M. RUS]` и `(1G+1U+1M)`) на обложке карточки, в поиске и в окне подробностей отображается заметная янтарная плашка с типом локализации/мода.
- 🌟 **[Исправление ложных DLC-обновлений RuTracker (`RuTrackerCatalogUpdateService.cs`, `CatalogItem.cs`)]**: Устранено ложное срабатывание для игр с совпадающей версией и тем же числом дополнений (например, `CAPTAIN TSUBASA 2: WORLD FIGHTERS` `1.0.6` с `DLC: 5`), а также убрано дублирование текста `RuTracker: RuTracker`.
- 🌟 **[Пропуск текущего обновления до появления нового (`AppSettings.cs`, `RuTrackerCatalogUpdateService.cs`, `CatalogPage.xaml.cs`)]**: На карточки с найденным обновлением и в окно подробностей добавлена кнопка пропуска текущего обновления (с хранением в `SkippedRuTrackerUpdates` и кнопкой восстановления `Пропущенные (N)` в верхней панели). При выходе более новой версии или большего числа DLC обновление снова отобразится автоматически.

<details>

<summary><b>📋 Полный список изменений (нажмите, чтобы развернуть)</b></summary>

- 🔹 **[CatalogItem.cs & CatalogScannerService.cs]**: Реализован `ExtractModInfoFromFileName` для тегов `[MOD - ...]` и `(+NM)`, свойства `ModTag`/`ModBadgeText`/`ModBadgeVisibility` и исправлен `RuTrackerUpdateSummary`.
- 🔹 **[AppSettings.cs & RuTrackerCatalogUpdateService.cs]**: Добавлена структура `SkippedRuTrackerUpdateEntry` / `SkippedRuTrackerUpdates` и методы `IsUpdateSkipped` / `EvaluateComparison` с корректным учетом `LocalDlcCount` и `RuTrackerDlcCount`.
- 🔹 **[CatalogPage.xaml & CatalogPage.xaml.cs]**: Добавлены плашка мода на карточке, блок `Модификация / Локализация:` в деталях, кнопка пропуска текущего обновления на карточке и в деталях, баннер «Отменить пропуск» и кнопка сброса `Пропущенные (N)`.
- 🔹 **[LocalizationService.UiTree.cs]**: Добавлены переводы новых элементов на все 11 поддерживаемых языков (`8.2.18`, `versionCode = 8218`).

</details>

---

<details>

<summary><b>🌐 English Changelog (click to expand)</b></summary>

### 🚀 Key Improvements & Fixes (STORM SWITCH BOX 8.2.18)

- 🔸 Added amber mod/localization badges (`MOD - M. RUS`, `MOD (1M)`, etc.) to game cards, tooltips, search, and detail panels in Info (`CatalogItem.cs`, `CatalogScannerService.cs`, `CatalogPage.xaml`), clearly distinguishing original dumps from localized or modded builds such as `49 Keys`.
- 🔸 Fixed false-positive RuTracker DLC update alerts when the local version and DLC count already match RuTracker (`CAPTAIN TSUBASA 2: WORLD FIGHTERS` `1.0.6`, `DLC: 5`), and removed the duplicated `RuTracker: RuTracker` string.
- 🔸 Added a Skip Current Update button on cards and in the details dialog, plus a top-bar `Skipped (N)` restore button backed by `SkippedRuTrackerUpdates`, suppressing ignored alerts until a newer game version or extra DLC appears on RuTracker.
- 🔸 Updated Windows/Android versions to `8.2.18` / `versionCode = 8218` with 11-language UI translations.

</details>

---

## English

- Added mod/localization badges (`MOD - M. RUS`, `MOD (1M)`) to library cards and details, fixed false-positive RuTracker DLC update alerts when counts match (`CAPTAIN TSUBASA 2: WORLD FIGHTERS` `1.0.6`, `DLC: 5`), and added a Skip Current Update button until a newer release or extra DLC appears (`8.2.18`, `versionCode = 8218`).

## Deutsch

- Mod- und Lokalisierungs-Badges (`MOD - M. RUS`, `MOD (1M)`) auf Spielkarten und in den Details hinzugefugt, fehlerhafte RuTracker-DLC-Update-Meldungen bei gleicher Anzahl behoben und einen Button zum Uberspringen des aktuellen Updates bis zum nachsten Release eingebaut (`8.2.18`, `versionCode = 8218`).

## Français

- Ajout de badges mod/localisation (`MOD - M. RUS`, `MOD (1M)`) sur les cartes et les details, correction des faux positifs RuTracker sur le nombre de DLC et ajout d'un bouton pour ignorer la mise a jour actuelle jusqu'a la sortie d'une plus recente (`8.2.18`, `versionCode = 8218`).

## 简体中文

- 在游戏库卡片和详情页新增模组与汉化徽章 (`MOD - M. RUS`、`MOD (1M)`)，修复版本号和 DLC 数量一致时的 RuTracker 误报，并新增“跳过当前更新直到新版本或新 DLC 发布”按钮与恢复列表 (`8.2.18`, `versionCode = 8218`)。

## 한국어

- 게임 라이브러리 카드와 상세 화면에 모드/현지화 배지(`MOD - M. RUS`, `MOD (1M)`)를 추가하고, 버전과 DLC 수가 동일할 때 발생하던 RuTracker 오탐을 수정했으며, 새 업데이트나 추가 DLC가 나올 때까지 현재 업데이트를 건너뛰는 버튼을 추가했습니다 (`8.2.18`, `versionCode = 8218`).

## 日本語

- ゲームライブラリカードと詳細画面に MOD・ローカライズバッジ (`MOD - M. RUS`, `MOD (1M)`) を追加し、バージョンと DLC 数が一致する際の RuTracker 誤検知を修正、さらに新しい更新や追加 DLC が出るまで現在の更新をスキップするボタンを実装しました (`8.2.18`, `versionCode = 8218`)。

## Español

- Anadidas etiquetas de mod/localizacion (`MOD - M. RUS`, `MOD (1M)`) en tarjetas y detalles, corregidos los falsos positivos de DLC en RuTracker cuando coinciden version y cantidad, e incorporado el boton para omitir la actualizacion actual hasta que salga una nueva (`8.2.18`, `versionCode = 8218`).

## Italiano

- Aggiunti badge mod/localizzazione (`MOD - M. RUS`, `MOD (1M)`) su schede e dettagli, corretti i falsi positivi RuTracker sui DLC a parita di numero e aggiunto il pulsante per saltare l'aggiornamento attuale fino a una nuova versione (`8.2.18`, `versionCode = 8218`).

## Português

- Adicionadas etiquetas de mod/localizacao (`MOD - M. RUS`, `MOD (1M)`) nos cartoes e detalhes, corrigidos os falsos positivos de DLC no RuTracker quando a contagem coincide e adicionado o botao para pular a atualizacao atual ate surgir uma nova (`8.2.18`, `versionCode = 8218`).

## हिन्दी

- गेम कार्ड और विवरण में मॉड/स्थानीयकरण बैज (`MOD - M. RUS`, `MOD (1M)`) जोड़े गए, समान संस्करण और DLC संख्या होने पर गलत RuTracker अपडेट चेतावनी ठीक की गई, और नया अपडेट या अतिरिक्त DLC आने तक वर्तमान अपडेट को छोड़ने का बटन जोड़ा गया (`8.2.18`, `versionCode = 8218`)।

---

<details>

<summary><b>📦 Файлы и вложения к релизу (нажмите, чтобы развернуть)</b></summary>

- 🖥️ **`STORM_SWITCH_BOX_8.2.18_Setup.exe`** (`220,00 МБ`, SHA-256: `972DCE5DF0AB84CF740FC5769C2B413A08743CBAFD8136C69C97786B5FDEFE0B`) - официальный установщик для Windows 10/11 x64 с цифровой подписью `CN=STORM TEAM` (включает `.NET` runtime, сертификат `STORM_Certificate.cer` и все инструменты).
- 📦 **`STORM_SWITCH_BOX_8.2.18_win-x64.zip`** (`151,51 МБ`, SHA-256: `F800A2E38C7871A5CAEEED79752C1976FE7A4D1A02DFFAC65589719B0845E9F0`) - портативная автономная сборка Windows x64 без установки.
- 📱 **`STORM_SWITCH_BOX_8.2.18.apk`** (`14,50 МБ`, SHA-256: `3BD30095111C7E7A06B5FD3DE0C81E4A89F26F8C052EFEC36C96F74514A82828`) - сборка для Android 8.0+ (`minSdk 26`, `arm64-v8a` и `x86_64`, подпись `CN=STORM SERTIFICATE`).
- 🛡️ **Контроль целостности**: Все бинарные файлы собраны из официального исходного кода, подписаны сертификатами проекта и проверены перед публикацией.

</details>
