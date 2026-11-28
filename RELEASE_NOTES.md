## Русский

> 💡 **Релиз 8.2.10** - *Исправление верстки параметров (Nintendo 3DS и все вкладки), закрепление вкладок сверху и защита настроек от потери*

---

### 🚀 Ключевые изменения и улучшения
- 🌟 **[Исправлена верстка вкладок «Параметры» (`SettingsPage.xaml`)]**: Все 38 строк параметров на вкладках «Общие», «Nintendo Switch», «Nintendo Switch 2» и «Nintendo 3DS» переведены на двухколоночную сетку (`ColumnDefinitions="*,Auto" ColumnSpacing="16"`) с переносом длинного текста и шириной списка форматов 3DS `340px` - описания больше не наезжают на `ComboBox` и `ToggleSwitch`.
- 🌟 **[Закрепленные вкладки сверху]**: Заголовок «Параметры» и кнопки вкладок (`Общие`, `Nintendo Switch`, `Nintendo Switch 2`, `Nintendo 3DS`) закреплены над областью прокрутки (`SettingsScrollViewer`) с автоматическим переходом к началу при смене вкладки.
- 🌟 **[Надежное сохранение настроек (`SettingsService.cs`, `App.xaml.cs`, `SettingsPage.xaml.cs`)]**: Второй экземпляр больше не вызывает `ProcessExit`-сохранение и очистку, `Save()` заблокирован до завершения `LoadAsync()`, добавлена резервная копия `.good.bak` с авто-восстановлением, а все обработчики `SettingsPage` защищены флагом `_isSettingsPageLoaded`.

<details>

<summary><b>📋 Полный список изменений (нажмите, чтобы развернуть)</b></summary>

- 🔹 **[Views/SettingsPage.xaml]**: Закреплена верхняя панель с вкладками; исправлено наложение текста и элементов управления во всех 38 строках; уменьшена ширина `Format3dsCombo` до `340`.
- 🔹 **[Views/SettingsPage.xaml.cs]**: Добавлена проверка `_isSettingsPageLoaded` во все 16 обработчиков и сброс прокрутки при выборе вкладки.
- 🔹 **[Services/SettingsService.cs]**: Добавлены `IsLoaded`-защита записи, `.good.bak` резервирование и авто-восстановление при сбое чтения JSON.
- 🔹 **[App.xaml.cs]**: Отложенная регистрация `ProcessExit` только после захвата мьютекса первого экземпляра.
- 🔹 **[Релиз 8.2.10]**: Обновлены версии Windows (`8.2.10`) и Android (`versionCode = 8210`, `versionName = "8.2.10"`), без Legacy APK.

</details>

<details>

<summary><b>🌐 English Changelog (click to expand)</b></summary>

- 🔸 Fixed overlapping rows across all Settings tabs (including Nintendo 3DS `Format3dsCombo` and `WatchFolder3dsToggle`) using `ColumnDefinitions="*,Auto" ColumnSpacing="16"`, pinned the 4 category tabs at the top above `SettingsScrollViewer`, hardened settings persistence (`IsLoaded` guard, `.good.bak` backup recovery, primary-instance-only `ProcessExit` save, `_isSettingsPageLoaded` guards), and bumped version to `8.2.10` (`versionCode = 8210`).

</details>

## English

- Fixed overlapping descriptions and controls across all Settings tabs (especially Nintendo 3DS `Format3dsCombo` and `WatchFolder3dsToggle`) with two-column grid rows (`*,Auto`).
- Pinned the top Settings header and 4 category tabs (`Общие`, `Nintendo Switch`, `Nintendo Switch 2`, `Nintendo 3DS`) above the scroll area.
- Protected user settings from resetting on crash or second-instance launch using `IsLoaded` save guards, `.good.bak` recovery, and `_isSettingsPageLoaded` checks (`8.2.10`, `versionCode = 8210`).

## Deutsch

- Uberlappende Beschreibungen und Steuerelemente in allen Einstellungs-Tabs (einschliesslich Nintendo 3DS) mit `ColumnDefinitions="*,Auto"` behoben, die 4 Kategorie-Tabs oben fixiert und das Speichern von Einstellungen gegen Verlust abgesichert (`8.2.10`).

## Español

- Corregida la superposicion de textos y controles en todas las pestanas de Configuracion (incluida Nintendo 3DS), fijadas las 4 pestanas arriba y reforzada la proteccion contra perdida de ajustes (`8.2.10`).

## Français

- Correction du chevauchement des textes et controles dans tous les onglets des Parametres (dont Nintendo 3DS), epinglage des 4 onglets en haut et renforcement de la sauvegarde des parametres (`8.2.10`).

## Bahasa Indonesia

- Memperbaiki teks dan kontrol yang saling bertumpuk di semua tab Pengaturan (termasuk Nintendo 3DS), menyematkan 4 tab di bagian atas, serta memperkuat perlindungan agar pengaturan tidak hilang (`8.2.10`).

## Italiano

- Risolta la sovrapposizione di testi e controlli in tutte le schede Impostazioni (inclusa Nintendo 3DS), fissate in alto le 4 schede e rafforzata la protezione contro la perdita delle impostazioni (`8.2.10`).

## 日本語

- 設定画面の全タブ (Nintendo 3DS を含む) で文字とコントロールが重なる不具合を修正し、上部4タブを固定表示にし、設定消失防止を強化しました (`8.2.10`)。

## Português

- Corrigida a sobreposicao de textos e controles em todas as abas de Configuracoes (incluindo Nintendo 3DS), fixadas as 4 abas no topo e reforcada a protecao contra perda de configuracoes (`8.2.10`).

## 简体中文

- 修复所有设置选项卡 (含 Nintendo 3DS) 中文字与控件重叠的问题，将顶部 4 个分类选项卡固定显示，并增强防止设置丢失的保护机制 (`8.2.10`)。

<details>

<summary><b>📦 Файлы и вложения к релизу (нажмите, чтобы развернуть)</b></summary>

- 🖥️ **`STORM_SWITCH_BOX_8.2.10_Setup.exe`** (`219.86 МБ`, SHA-256: `EB8BDFAD67726D0F291317FB99BE956B25EA659756010FC61CBD27B9EC55E7BD`) - официальный установщик для Windows 10/11 x64 с цифровой подписью `CN=STORM TEAM` (включает `.NET` runtime, сертификат `STORM_Certificate.cer` и все инструменты).
- 📦 **`STORM_SWITCH_BOX_8.2.10_win-x64.zip` / `STORM_SWITCH_BOX_8.2.10.zip`** (`151.41 МБ`, SHA-256: `9B3D0FF34966CCABDCF59FE02DC2CB1679F814806EE0952AF04B5AE5DF2078A8`) - портативная автономная сборка Windows x64 без установки.
- 📱 **`STORM_SWITCH_BOX_8.2.10.apk`** (`14.48 МБ`, SHA-256: `D08CADF439D4B52BA2A88A7FC2BE8CBC971B63639A43F757FE33F0D5E850456B`) - сборка для Android 8.0+ (`minSdk 26`, `arm64-v8a` и `x86_64`, подпись `CN=STORM SERTIFICATE`).
- 🛡️ **Контроль целостности**: Все бинарные файлы собраны из официального исходного кода, подписаны сертификатами проекта и проверены перед публикацией.

</details>
