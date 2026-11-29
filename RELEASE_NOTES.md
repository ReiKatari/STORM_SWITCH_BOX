## Русский

> 💡 **Релиз 8.2.12** - *Ручное добавление локальных файлов с ПК перетаскиванием в игры RuTracker и глубокая оптимизация производительности интерфейса и фоновой сборки*

---

### 🚀 Ключевые изменения и улучшения
- 🌟 **[Добавление локальных файлов с ПК в нужную игру (`RuTrackerModDownloaderDialog.xaml(.cs)`, `RuTrackerDownloadQueueService.cs`, `TasksViewModel.cs`)]**: Перетаскивайте файлы и папки с ПК (новые обновления, базовые игры, DLC, архивы или папки модов `romfs`/`exefs`) прямо в блок нужной игры в «Файлах в раздаче» или на карточку слота, либо используйте кнопку `+ С ПК`. При добавлении более нового обновления с ПК программа автоматически снимает галочку со старого обновления из торрента для этой игры. Исходные файлы с ПК защищены от удаления (`ProtectedLocalInputPaths`).
- 🌟 **[Глубокая оптимизация плавности интерфейса и сборки (`RuTrackerSeedingService.cs`, `RuTrackerDownloadQueueService.cs`, `BuildConcurrencyCoordinator`, `MultiContentService.cs`, `TasksViewModel.cs`)]**: Устранено замирание UI после запуска задач: убрана избыточная перерисовка и блокирующий `Flush(true)` при 88+ раздачах, введён общий лимит одновременных сборок между очередями, компрессия и дочерние процессы переведены на `BelowNormal` с резервом ядер под интерфейс, убран `GC.Collect()` после сборок, а разбор `ParseNsp`/`Parse3dsFile`, сканирование папок и извлечение иконок полностью вынесены с потока UI.

<details>

<summary><b>📋 Полный список изменений (нажмите, чтобы развернуть)</b></summary>

- 🔹 **[Drag-and-Drop с ПК в RuTracker]**: Поддержка перетаскивания и кнопок `+ С ПК` / `✕` в блоках «Файлы в раздаче» и «Игры и части в раздаче», анализ заголовков Switch / Switch 2 / 3DS в фоне, бейдж `ПК`, сохранение локальных файлов при подгрузке темы и защита оригиналов при сборке.
- 🔹 **[Сидинг и очередь RuTracker]**: Выборочный `PropertyChanged` и кеш кистей в `RuTrackerSeedingItem`, асинхронное сохранение `rutracker_seeding_state.json`, пауза снимков `storm_lt_turbo.py` при старте, `_uiTickInFlight` и коалесцированное обновление прогресса задач.
- 🔹 **[Процессор, память и UI-поток]**: Единый `BuildConcurrencyCoordinator`, корректное деление потоков между `NSZ` и `Z3DS` с резервом 2 ядер, `BelowNormal` приоритет для `StormNczCompressor`, `Z3dsService`, `libtorrent`, `yanu-cli` и `hacpack`, `SemaphoreSlim(2, 2)` на распаковку NSZ/XCZ, вынос `BindDownloadedFilesToExistingTaskAsync`, `AddDroppedFilesBatchAsync` и `AddOrUpdateTask` в фон, пакетный `LogService`, debounce поиска в `TasksPage`.
- 🔹 **[Релиз 8.2.12]**: Обновлены версии Windows (`8.2.12`) и Android (`versionCode = 8212`, `versionName = "8.2.12"`), без Legacy APK.

</details>

<details>

<summary><b>🌐 English Changelog (click to expand)</b></summary>

- 🔸 Added Drag-and-Drop and `+ From PC` buttons to RuTracker game blocks/slots so newer updates, DLCs, archives, or `romfs`/`exefs` mod folders from PC can be attached straight to any game slot (with background header inspection, automatic deselection of older torrent updates in that slot, and strict `ProtectedLocalInputPaths` deletion protection), plus comprehensive anti-freeze optimization across seeding (`88+` torrents), shared build concurrency gating, `BelowNormal` worker priorities, off-UI parsing/binding, batched logging, and removed blocking `GC.Collect()` calls (`8.2.12`, `versionCode = 8212`).

</details>

## English

- Added Drag-and-Drop and `+ From PC` support to RuTracker game blocks and slots, allowing you to attach newer local updates, games, DLCs, archives, or `romfs`/`exefs` mod folders directly to the target game while automatically unchecking older torrent updates and protecting PC source files from deletion.
- Performed deep anti-freeze and responsiveness optimizations across the UI, `88+` torrent seeding updates, shared build concurrency gating, `BelowNormal` worker/compression priorities, off-UI container/icon scanning, and batched logging (`8.2.12`, `versionCode = 8212`).

## Deutsch

- Drag-and-Drop und `+ Vom PC` fur RuTracker-Spielgruppen hinzugefugt: Lokale Updates, Spiele, DLCs, Archive oder Mod-Ordner lassen sich direkt einer Spiel-Kachel zuordnen (mit Schutz vor Loschung und automatischem Abwahlen alterer Torrent-Updates).
- Umfassende Anti-Freeze- und Performance-Optimierung fur UI, `88+` Seeding-Torrents, gemeinsame Build-Drosselung, `BelowNormal`-Workerprioritaten und Hintergrund-Parsing (`8.2.12`).

## Español

- Anadido Drag-and-Drop y botones `+ Desde PC` en los bloques de juegos de RuTracker para adjuntar actualizaciones locales mas nuevas, juegos, DLCs, archivos o carpetas de mods directamente al juego deseado, desmarcando actualizaciones antiguas del torrent y protegiendo los originales.
- Optimizacion profunda contra bloqueos de interfaz durante el seeding (`88+` torrents), compilaciones paralelas, prioridades `BelowNormal`, escaneo fuera del hilo de UI y registro por lotes (`8.2.12`).

## Français

- Ajout du glisser-deposer et des boutons `+ Du PC` dans les groupes de jeux RuTracker pour ajouter des mises a jour locales recentes, jeux, DLC, archives ou dossiers de mods directement a un slot de jeu, avec protection contre la suppression des sources.
- Optimisation approfondie contre les blocages UI lors du seeding (`88+` torrents), coordination globale des compilations, priorites `BelowNormal` et analyse en arriere-plan (`8.2.12`).

## Bahasa Indonesia

- Menambahkan dukungan Drag-and-Drop dan `+ Dari PC` pada blok/slot game RuTracker untuk menambahkan pembaruan lokal terbaru, game, DLC, arsip, atau folder mod langsung ke game target dengan perlindungan penuh terhadap file sumber PC.
- Optimasi menyeluruh terhadap freeze UI saat seeding (`88+` torrent), pembatasan antrean build bersama, prioritas pekerja `BelowNormal`, dan pemindaian I/O di latar belakang (`8.2.12`).

## Italiano

- Aggiunto supporto Drag-and-Drop e pulsanti `+ Da PC` nei blocchi/slot di RuTracker per allegare aggiornamenti locali piu recenti, giochi, DLC, archivi o cartelle mod direttamente al gioco desiderato proteggendo i file originali.
- Ottimizzazione approfondita anti-blocco per UI, seeding (`88+` torrent), limite condiviso delle compilazioni, priorita `BelowNormal` e parsing in background (`8.2.12`).

## 日本語

- RuTracker の各ゲームグループ・スロットにローカルファイル/フォルダのドラッグ&ドロップおよび `+ PCから` 追加機能を搭載し、新しいアップデートや DLC、MOD を直接割り当てられるようになりました (古いトレント更新の自動解除と元ファイルの削除保護付き)。
- 88件以上のシード中や同時ビルド時の UI フリーズを解消するため、UI タイマー・非同期保存・並列ビルド制御・`BelowNormal` 優先度・バックグラウンド解析・バッチログ出力を全面的に最適化しました (`8.2.12`)。

## Português

- Adicionado suporte a Drag-and-Drop e botoes `+ Do PC` nos blocos de jogos do RuTracker para anexar atualizacoes locais recentes, jogos, DLCs, arquivos ou pastas de mods diretamente ao slot escolhido, com protecao contra exclusao dos originais.
- Otimizacao profunda contra travamentos da interface durante seeding (`88+` torrents), coordenacao global de compilacoes, prioridades `BelowNormal` e analise em segundo plano (`8.2.12`).

## 简体中文

- 在 RuTracker 游戏分组与槽位中新增本地文件/文件夹拖放和 `+ 从电脑添加` 功能，可将更新、DLC、游戏或 Mod 直接附加到指定游戏，同时自动取消同游戏的旧版种子更新并严格保护本地源文件不被删除。
- 全面优化界面流畅度与后台并发，解决 88+ 做种与任务启动后的卡顿问题：优化 UI 刷新与异步状态保存、统一多队列编译并发限制、设置 `BelowNormal` 后台优先级、移除阻塞的 `GC.Collect()` 并把容器解析迁移至后台线程 (`8.2.12`)。

<details>

<summary><b>📦 Файлы и вложения к релизу (нажмите, чтобы развернуть)</b></summary>

- 🖥️ **`STORM_SWITCH_BOX_8.2.12_Setup.exe`** (`219.89 МБ`, SHA-256: `4418B6FED9D60F46406A26745DEAA11025C018E8941B1B45B3BBF7E57D6008BC`) - официальный установщик для Windows 10/11 x64 с цифровой подписью `CN=STORM TEAM` (включает `.NET` runtime, сертификат `STORM_Certificate.cer` и все инструменты).
- 📦 **`STORM_SWITCH_BOX_8.2.12_win-x64.zip` / `STORM_SWITCH_BOX_8.2.12.zip`** (`151.44 МБ`, SHA-256: `0AC382A8B86F9C9AA8EB3B44D75C800E79295040D02A21660961110DC612E759`) - портативная автономная сборка Windows x64 без установки.
- 📱 **`STORM_SWITCH_BOX_8.2.12.apk`** (`14.48 МБ`, SHA-256: `DFC554D58D7D6FD71905421395847E4216686F3869368E3555F71A84E5159C0E`) - сборка для Android 8.0+ (`minSdk 26`, `arm64-v8a` и `x86_64`, подпись `CN=STORM SERTIFICATE`).
- 🛡️ **Контроль целостности**: Все бинарные файлы собраны из официального исходного кода, подписаны сертификатами проекта и проверены перед публикацией.

</details>
