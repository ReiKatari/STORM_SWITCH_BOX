## Русский

> 💡 **Релиз 8.2.13** - *Переключение удаления исходных файлов у уже запущенных задач и надёжное сохранение торрентов для раздачи*

---

### 🚀 Ключевые изменения и улучшения
- 🌟 **[Управление удалением исходников в уже запущенных задачах (`RuTrackerModDownloaderDialog.xaml(.cs)`, `RuTrackerDownloadQueueService.cs`, `TasksPage.xaml(.cs)`)]**: Теперь вы можете вручную отменить удаление или включить очистку исходных файлов у уже скачивающихся, поставленных в очередь или собираемых задач - отдельной кнопкой прямо в строке очереди RuTracker, через контекстное меню (для одной или всех активных закачек), а также в панели «Параметры задачи» и контекстном меню основной таблицы задач.
- 🌟 **[Сохранение файлов и автоматический выход на раздачу (`RuTrackerDownloadQueueService.cs`, `ProcessingTask.cs`)]**: Изменение флага мгновенно синхронизируется между очередью, карточкой задачи и всеми слотами многоигровой раздачи; в многосоставных сборках структура торрента в общей папке больше не перемещается деструктивно до завершения всех частей, поэтому при снятии галочки во время работы раздача гарантированно остаётся на диске и переходит в сидинг.

<details>

<summary><b>📋 Полный список изменений (нажмите, чтобы развернуть)</b></summary>

- 🔹 **[Очередь RuTracker]**: Кнопка быстрого переключения режима сохранения/удаления для каждой строки в `ActiveDownloadsItemsControl`, контекстное меню (для одной задачи и для всех активных закачек сразу), мгновенное сохранение настройки `RuTrackerDeleteSourceOnSuccess` при клике по чекбоксу.
- 🔹 **[Основная таблица задач (`TasksPage`) и `TasksViewModel`]**: Переключатель «Удалять исходные файлы после успешной проверки контейнера» в блоке «Параметры задачи» и контекстном меню строки, двусторонняя синхронизация с активной очередью RuTracker и защита старых снапшотов через `HasCustomDeleteSourceSetting`.
- 🔹 **[Надёжность конвейера сборки]**: Сохранение структуры торрента в `SharedReleaseDir` во время многоигровых сборок (`preserveForSeeding = hasTorrentSource`), регистрация сидинга при отключённом удалении в `ExecuteRuTrackerPipelineAsync` и локализация новых элементов на 10 языков.
- 🔹 **[Релиз 8.2.13]**: Обновлены версии Windows (`8.2.13`) и Android (`versionCode = 8213`, `versionName = "8.2.13"`), без Legacy APK.

</details>

<details>

<summary><b>🌐 English Changelog (click to expand)</b></summary>

- 🔸 Added live per-task and bulk toggling of source deletion (`DeleteSourceAfterVerify`) on already-running and queued downloads via a new queue row button, queue context menu, and `TasksPage` task details/context menu, keeping all slots in sync and preserving torrent files for `RuTrackerSeedingService` (`8.2.13`, `versionCode = 8213`).

</details>

## English

- Added live manual toggling of source file deletion for already-running and queued tasks directly from the RuTracker queue row actions/context menu and the main `TasksPage` parameters/context menu, with real-time synchronization across multi-slot batches.
- Preserved torrent directory structure throughout multi-game builds and fallback pipelines so disabling source deletion mid-flight always keeps files on disk and automatically continues seeding (`8.2.13`, `versionCode = 8213`).

## Deutsch

- Manuelles Umschalten der Quellloschung jetzt auch bei bereits laufenden und eingereihten Aufgaben direkt in der RuTracker-Warteschlange und in den Aufgabenparametern (`TasksPage`) verfugbar, inklusive Echtzeit-Synchronisation uber alle Slots einer Sammlung.
- Torrent-Dateien bleiben bei Multi-Game-Builds durchgehend unberuhrt, sodass ein Deaktivieren der Loschung wahrend der Ausfuhrung das Seeding zuverlassig fortsetzt (`8.2.13`, `versionCode = 8213`).

## Español

- Ahora es posible activar o desactivar manualmente la eliminacion de archivos fuente en tareas ya iniciadas o en cola desde los botones/menu contextual de RuTracker y desde los parametros de `TasksPage`, sincronizando todos los slots al instante.
- La estructura del torrent se conserva intacta durante compilaciones multijuego para garantizar el seeding automatico si se desactiva la eliminacion en curso (`8.2.13`, `versionCode = 8213`).

## Français

- Ajout du basculement manuel de la suppression des sources sur les taches deja lancees ou en file d'attente depuis la file RuTracker et les parametres `TasksPage`, avec synchronisation en temps reel sur tous les slots d'un torrent.
- Preservation complete de la structure du torrent pendant les assemblages multi-jeux afin de garantir la mise en partage si la suppression est desactivee en cours de route (`8.2.13`, `versionCode = 8213`).

## Bahasa Indonesia

- Menambahkan tombol dan menu konteks untuk mengubah opsi penghapusan file sumber secara manual pada tugas yang sudah berjalan atau mengantre, dengan sinkronisasi real-time antar slot di antrean RuTracker dan `TasksPage`.
- Struktur file torrent selalu dipertahankan selama proses build multi-game agar proses seeding tetap berjalan otomatis ketika penghapusan dimatikan saat tugas berlangsung (`8.2.13`, `versionCode = 8213`).

## Italiano

- Aggiunta la possibilita di modificare manualmente l'eliminazione dei file sorgente anche su attivita gia avviate o in coda dalla tabella RuTracker e dai parametri di `TasksPage`, sincronizzando tutti gli slot in tempo reale.
- I file torrent vengono preservati nella cartella condivisa durante le compilazioni multi-gioco per continuare il seeding automaticamente se si disattiva l'eliminazione in corso (`8.2.13`, `versionCode = 8213`).

## 日本語

- 実行中または待機中のタスクに対して、RuTracker キュー行のボタン・コンテキストメニューおよび `TasksPage` のタスク設定から元ファイル削除の有無を手動で切り替えられるようになりました（マルチゲームの各スロットも即時同期）。
- マルチゲームビルド中もトレント構成を破壊せず保持するため、処理途中で削除をオフにしても自動でシードが継続されます (`8.2.13`, `versionCode = 8213`)。

## Português

- Adicionado suporte para alternar manualmente a exclusao dos arquivos de origem em tarefas ja iniciadas ou na fila, tanto pela tabela do RuTracker quanto pelos parametros de `TasksPage`, com sincronizacao em tempo real entre todos os slots.
- A estrutura do torrent e preservada durante compilacoes multi-jogo para garantir a continuidade automatica do seed ao desativar a exclusao em andamento (`8.2.13`, `versionCode = 8213`).

## 简体中文

- 新增对已启动或排队中任务的“校验后删除源文件”实时手动切换功能：可直接在 RuTracker 下载队列行按钮/右键菜单或主任务列表参数面板与右键菜单中开关，并自动同步同种子的全部游戏槽位。
- 多游戏合集构建期间完整保留 `SharedReleaseDir` 中的种子文件结构，即使在下载或构建中途取消删除，也会自动保留文件并继续做种 (`8.2.13`, `versionCode = 8213`)。

<details>

<summary><b>📦 Файлы и вложения к релизу (нажмите, чтобы развернуть)</b></summary>

- 🖥️ **`STORM_SWITCH_BOX_8.2.13_Setup.exe`** (`219,90 МБ`, SHA-256: `D1AE885AD5EE7C2FB8EFBD51C54C9A9EDF3BA613ADCF2ADBD196618114E5D07E`) - официальный установщик для Windows 10/11 x64 с цифровой подписью `CN=STORM TEAM` (включает `.NET` runtime, сертификат `STORM_Certificate.cer` и все инструменты).
- 📦 **`STORM_SWITCH_BOX_8.2.13_win-x64.zip` / `STORM_SWITCH_BOX_8.2.13.zip`** (`151,45 МБ`, SHA-256: `D3DE4BAC56E44EC04782DDDFEE4C3A605E282C25F4DBD10A3F6F3E10FC4523A5`) - портативная автономная сборка Windows x64 без установки.
- 📱 **`STORM_SWITCH_BOX_8.2.13.apk`** (`14,48 МБ`, SHA-256: `F0CF98501103F15C29F233FA45A8C8EDC58A3CCD561DA06764CB52F18CA0DD94`) - сборка для Android 8.0+ (`minSdk 26`, `arm64-v8a` и `x86_64`, подпись `CN=STORM SERTIFICATE`).
- 🛡️ **Контроль целостности**: Все бинарные файлы собраны из официального исходного кода, подписаны сертификатами проекта и проверены перед публикацией.

</details>
