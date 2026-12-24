> 💡 **Релиз 8.2.23** - *Исправление смешанной темы оформления при старте и настройка сворачивания в трей (GitHub Issue #2), а также комплексное исправление определения версий игр в RuTracker*

---

## Русский

### 🚀 Ключевые исправления и улучшения (STORM SWITCH BOX 8.2.23)
- 🌟 **[Исправление темы оформления при запуске (Issue #2)]**: Устранено смешивание светлой и темной тем при старте программы - `ThemeService.ApplyTheme` теперь явно получает экземпляр окна до и после загрузки визуального дерева, обновляет `ThemeDictionaries`, кисти `NavigationView`, `DataGridColumnHeader` и цвета кнопок `TitleBar`.
- 🌟 **[Настройка сворачивания в трей при закрытии окна (Issue #2)]**: В **Параметры -> Общие** добавлен переключатель **«Сворачивать в трей при закрытии окна»** (`MinimizeToTrayOnClose`, переведен на все 11 языков). Если выключить опцию, закрытие окна (`X`) полностью завершает приложение.
- 🌟 **[Надежное определение версий игр в RuTracker]**: Устранен бесконечный цикл повторных онлайн-запросов (зависание на `"..."`), добавлено ожидание прогрева WebView2 с автоперепроверкой текущей темы, убраны нерабочие облачные прокси, исправлено чтение кэша и повторные попытки для пустых записей через 2 минуты. Парсер HTML и `TitleDbService` теперь поддерживают версии с 2..6 сегментами (включая `1.9.13858.20.9`, `1.02.2021`, `2.7.7.92380`), многострочные заголовки, ключи `v:patchCode`/`name:norm` и фоновую предзагрузку карты версий Switch/Switch 2 из `stormgamesworld.ru`.

<details>

<summary><b>📋 Полный список изменений (нажмите, чтобы развернуть)</b></summary>

- 🔹 **[App.xaml & Services/ThemeService.cs & MainWindow.xaml.cs & Views/TasksPage.xaml]**: Добавлены `ThemeDictionaries` (`Dark`/`Light`), `targetWindow` в `ThemeService`, повторное применение темы после `Loaded`, цвета `AppWindow.TitleBar` и тематические кисти для `NavigationView` и `DataGridColumnHeader`.
- 🔹 **[Models/AppSettings.cs & Views/SettingsPage.xaml(.cs) & Services/LocalizationService.cs]**: Новая опция `MinimizeToTrayOnClose` (по умолчанию `true`) с локализацией на 11 языков.
- 🔹 **[Services/TitleDbService.cs]**: Поддержка 2..6-сегментных версий, точная фильтрация дат `DD.MM.YYYY`, чтение структурированных полей SGW JSON и фоновая предзагрузка индекса версий Switch/Switch 2 при запуске.
- 🔹 **[Services/RuTrackerModService.cs]**: Гидрация кэша `SchemaVersion >= 2`, повторный опрос пустых кэш-записей через 120 сек, улучшенный парсер `ExtractGameVersionsFromTopicHtml` (фолбэк `post_body`, многострочные заголовки, ключи `v:N` и `name:norm`), увеличенные таймауты и удаление нерабочих прокси.
- 🔹 **[Views/Dialogs/RuTrackerModDownloaderDialog.xaml.cs]**: Добавлены `_completedOnlineVersionLookups`, `_isTopicDetailsLoading` и `_webViewMirrorReadyTcs` с автоперечитыванием версии после прогрева WebView2.
- 🔹 **[Релиз 8.2.23]**: Обновлены версии Windows (`8.2.23`) и Android (`versionCode = 8223`, `versionName = "8.2.23"`).

</details>

---

<details>

<summary><b>🌐 English Changelog (click to expand)</b></summary>

### 🚀 Key Improvements & Fixes (STORM SWITCH BOX 8.2.23)

- 🔸 Fixed mixed light/dark startup theme (GitHub Issue #2) by passing the `MainWindow` reference directly to `ThemeService.ApplyTheme`, adding `ThemeDictionaries` in `App.xaml`, syncing `NavigationView`/`DataGridColumnHeader`/`TitleBar` brushes, and re-applying theme on root `Loaded`.
- 🔸 Added **Minimize to tray on window close** (`MinimizeToTrayOnClose`, default `true`) in **Settings -> General** across all 11 languages so disabling it exits the app completely when closing the window.
- 🔸 Fixed RuTracker DisplayVersion resolution end-to-end: eliminated the infinite `"..."` lookup loop, synchronized WebView2 warmup with automatic retry, removed dead cloud proxies, fixed `SchemaVersion >= 2` cache hydration with 2-minute retries for empty entries, upgraded semantic version parsing to 2..6 segments (multiline headers + `v:patchCode`/`name:norm` keys), and added background Switch/Switch 2 SGW version index preloading (`8.2.23`, `versionCode = 8223`).

</details>

---

## English

- Fixed the mixed light/dark startup theme and added a Minimize to tray on close toggle (GitHub Issue #2), plus overhauled RuTracker game version detection with warmup sync, multi-segment parsing, and SGW version index preloading (`8.2.23`, `versionCode = 8223`).

## Deutsch

- Gemischtes Hell/Dunkel-Theme beim Start behoben, Option zum Minimieren in den Infobereich beim Schließen hinzugefugt (GitHub Issue #2) sowie die Spielversionserkennung in RuTracker grundlegend verbessert (`8.2.23`, `versionCode = 8223`).

## Français

- Correction du theme clair/sombre melange au demarrage, ajout de l'option de reduction dans la zone de notification a la fermeture (GitHub Issue #2) et refonte complete de la detection des versions RuTracker (`8.2.23`, `versionCode = 8223`).

## 简体中文

- 修复启动时明暗主题混杂的问题，新增“关闭窗口时最小化到系统托盘”设置（GitHub Issue #2），并全面修复 RuTracker 游戏版本号识别与预加载 (`8.2.23`, `versionCode = 8223`)。

## 한국어

- 시작 시 라이트/다크 테마가 섞여 보이던 문제를 수정하고 창 닫기 시 트레이 최소화 옵션을 추가했으며(GitHub Issue #2), RuTracker 게임 버전 인식을 전반적으로 개선했습니다 (`8.2.23`, `versionCode = 8223`).

## 日本語

- 起動時にライト・ダークテーマが混在する不具合を修正し、ウィンドウ終了時のトレイ最小化設定を追加（GitHub Issue #2）、さらに RuTracker のゲームバージョン検出を全面改善しました (`8.2.23`, `versionCode = 8223`)。

## Español

- Corregido el tema claro/oscuro mezclado al iniciar, anadida la opcion para minimizar a la bandeja al cerrar (GitHub Issue #2) y mejorada por completo la deteccion de versiones en RuTracker (`8.2.23`, `versionCode = 8223`).

## Italiano

- Risolto il tema chiaro/scuro misto all'avvio, aggiunta l'opzione per ridurre nell'area di notifica alla chiusura (GitHub Issue #2) e migliorato completamente il rilevamento delle versioni RuTracker (`8.2.23`, `versionCode = 8223`).

## Português

- Corrigido o tema claro/escuro misturado na inicializacao, adicionada a opcao de minimizar para a bandeja ao fechar (GitHub Issue #2) e aprimorada a deteccao de versoes no RuTracker (`8.2.23`, `versionCode = 8223`).

## हिन्दी

- स्टार्टअप पर लाइट/डार्क थीम मिश्रित होने की समस्या ठीक की गई, विंडो बंद करने पर ट्रे में छोटा करने का विकल्प जोड़ा गया (GitHub Issue #2) और RuTracker गेम संस्करण पहचान में सुधार किया गया (`8.2.23`, `versionCode = 8223`)।

---

<details>

<summary><b>📦 Файлы и вложения к релизу (нажмите, чтобы развернуть)</b></summary>

- 🖥️ **`STORM_SWITCH_BOX_8.2.23_Setup.exe`** (`220,02 МБ`, SHA-256: `43AD32D759D5D392C903E597924321023F92DF54555948AE4FF509A27C186B97`) - официальный установщик для Windows 10/11 x64 с цифровой подписью `CN=STORM TEAM` (включает `.NET` runtime, сертификат `STORM_Certificate.cer` и все инструменты).
- 📦 **`STORM_SWITCH_BOX_8.2.23_win-x64.zip`** (`151,53 МБ`, SHA-256: `53F8D229C3921520DC4E37126D885CA64D3C2A3C73F59593FC59057ED6C8DC5E`) - портативная автономная сборка Windows x64 без установки.
- 📱 **`STORM_SWITCH_BOX_8.2.23.apk`** (`14,50 МБ`, SHA-256: `06EBA3641A66BB09AEAA5A136967278030B3E90BE25CAEFEA06A1A0A2C17FDEB`) - сборка для Android 8.0+ (`minSdk 26`, `arm64-v8a` и `x86_64`, подпись `CN=STORM SERTIFICATE`).
- 🛡️ **Контроль целостности**: Все бинарные файлы собраны из официального исходного кода, подписаны сертификатами проекта и проверены перед публикацией.

</details>
