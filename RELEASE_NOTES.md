## Русский

> 💡 **Релиз 8.2.9** - *Исправление краша при запуске (`COMException 0x8001010E` в `RuTrackerModDownloaderDialog`)*

---

### 🚀 Ключевые изменения и улучшения
- 🌟 **[Исправление вылета при старте (`RuTrackerModDownloaderDialog.xaml.cs`, `RuTrackerDownloadQueueService.cs`)]**: Статические поля `SolidColorBrush` переведены на ленивую инициализацию в UI-потоке вместо конструктора типа (`..cctor`), который вызывался из фонового таймера `OnTimerCallback` при проверке `ActiveInstance` и завершал процесс с `0x8001010E (RPC_E_WRONG_THREAD)`. Добавлена защита `try/catch` в `OnTimerCallback`.
- 🌟 **[Сохранены все исправления 8.2.8]**: Полное распознавание `base` + `update`/`updates`/`patch` для Switch 2 (`NS2`) и корректный вывод в `.nup` вместо `.nsp`.

<details>

<summary><b>📋 Полный список изменений (нажмите, чтобы развернуть)</b></summary>

- 🔹 **[Views/Dialogs/RuTrackerModDownloaderDialog.xaml.cs]**: Удалена статическая инициализация 7 кистей `SolidColorBrush` в `..cctor`, добавлена ленивая инициализация по требованию.
- 🔹 **[Services/RuTrackerDownloadQueueService.cs]**: Защита `try/catch` в `OnTimerCallback`.
- 🔹 **[Релиз 8.2.9]**: Обновлены версии Windows (`8.2.9`) и Android (`versionCode = 8209`, `versionName = "8.2.9"`), без Legacy APK.

</details>

<details>

<summary><b>🌐 English Changelog (click to expand)</b></summary>

- 🔸 Fixed immediate WinUI 3 startup crash (`System.TypeInitializationException` -> `COMException 0x8001010E RPC_E_WRONG_THREAD` in `RuTrackerModDownloaderDialog..cctor`) caused by `RuTrackerDownloadQueueService.OnTimerCallback` accessing `ActiveInstance` on a ThreadPool thread; moved static `SolidColorBrush` fields to lazy properties, guarded `OnTimerCallback`, and bumped version to `8.2.9` (`versionCode = 8209`).

</details>

## English

- Fixed immediate startup crash (`0x8001010E RPC_E_WRONG_THREAD` in `RuTrackerModDownloaderDialog`) by replacing static `SolidColorBrush` field initializers with lazy properties and guarding `RuTrackerDownloadQueueService.OnTimerCallback`.
- Includes all `8.2.8` Switch 2 `base` + `update` and `.nup` fixes (`versionCode = 8209`).

## Deutsch

- Sofortigen Startabsturz (`0x8001010E RPC_E_WRONG_THREAD` in `RuTrackerModDownloaderDialog`) behoben und `OnTimerCallback` abgesichert (`8.2.9`).

## Español

- Corregido el cierre inmediato al iniciar (`0x8001010E RPC_E_WRONG_THREAD` en `RuTrackerModDownloaderDialog`) con propiedades diferidas y proteccion en `OnTimerCallback` (`8.2.9`).

## Français

- Correction du plantage immediat au demarrage (`0x8001010E RPC_E_WRONG_THREAD` dans `RuTrackerModDownloaderDialog`) et protection de `OnTimerCallback` (`8.2.9`).

## Bahasa Indonesia

- Memperbaiki crash langsung saat startup (`0x8001010E RPC_E_WRONG_THREAD` di `RuTrackerModDownloaderDialog`) dan menambahkan proteksi pada `OnTimerCallback` (`8.2.9`).

## Italiano

- Risolto il crash immediato all'avvio (`0x8001010E RPC_E_WRONG_THREAD` in `RuTrackerModDownloaderDialog`) e protetto `OnTimerCallback` (`8.2.9`).

## 日本語

- 起動時の即時クラッシュ (`RuTrackerModDownloaderDialog` の `0x8001010E RPC_E_WRONG_THREAD`) を修正し、`OnTimerCallback` に保護を追加しました (`8.2.9`)。

## Português

- Corrigida a falha imediata na inicializacao (`0x8001010E RPC_E_WRONG_THREAD` em `RuTrackerModDownloaderDialog`) e protegida a funcao `OnTimerCallback` (`8.2.9`).

## 简体中文

- 修复启动时立即崩溃的问题 (`RuTrackerModDownloaderDialog` 中的 `0x8001010E RPC_E_WRONG_THREAD`)，并为 `OnTimerCallback` 添加异常保护 (`8.2.9`)。

<details>

<summary><b>📦 Файлы и вложения к релизу (нажмите, чтобы развернуть)</b></summary>

- 🖥️ **`STORM_SWITCH_BOX_8.2.9_Setup.exe`** (`219.86 МБ`, SHA-256: `4B6A4235D3108688F01A41F448A1E23BB132964D30D827D66C8D839A41D052D8`) - официальный установщик для Windows 10/11 x64 с цифровой подписью `CN=STORM TEAM` (включает `.NET` runtime, сертификат `STORM_Certificate.cer` и все инструменты).
- 📦 **`STORM_SWITCH_BOX_8.2.9_win-x64.zip` / `STORM_SWITCH_BOX_8.2.9.zip`** (`151.41 МБ`, SHA-256: `7E0DEE19E31784B39428E963272BD4106C4D7CF406800786DD48B9E4EF951D91`) - портативная автономная сборка Windows x64 без установки.
- 📱 **`STORM_SWITCH_BOX_8.2.9.apk`** (`14.48 МБ`, SHA-256: `E5DA459E179E15958BD90E271F19A8D27098BCF8FB9B68AF702725941FEE65DC`) - сборка для Android 8.0+ (`minSdk 26`, `arm64-v8a` и `x86_64`, подпись `CN=STORM SERTIFICATE`).
- 🛡️ **Контроль целостности**: Все бинарные файлы собраны из официального исходного кода, подписаны сертификатами проекта и проверены перед публикацией.

</details>
