## Русский

> 💡 **Релиз 8.2.15** - *Онлайн-загрузка обложек Switch 2 для .nup без встроенной иконки, ранжирование Switch 2 в eShop и защита кэша от заглушек*

---

### 🚀 Ключевые изменения и улучшения
- 🌟 **[Онлайн-обложки для `.nup` и задач Switch 2 (`HistoryService.cs`, `Switch2DumpCompilerService.cs`)]**: Контейнеры `.nup`, в которых физически нет встроенной иконки и каталога `control` (например, `The Legend of Zelda: Ocarina of Time` Switch 2 `0400486024DEC000`), теперь автоматически загружают официальную обложку из Nintendo eShop / Steam (Fallback 4) и обновляют карточку прямо в очереди задач и при финальной сборке `.nsz`/`.nsp`.
- 🌟 **[Приоритет Switch 2 при поиске в Nintendo Europe (`Switch2DumpCompilerService.cs`)]**: `FetchCoverAsync` очищает название игры через `CleanGameTitle`, использует раздельные 10-секундные таймауты на поиск и загрузку с повтором, разделяет кэш по ключу `_sw2`, а новый `SelectBestNintendoCoverUrl` выбирает официальную квадратную обложку Nintendo Switch 2 вместо карточек прошлых консолей.
- 🌟 **[Защита кэша от текстовых заглушек (`IsDefaultGeneratedCover`, `HistoryService.cs`)]**: Синтетические синие заглушки с текстом больше не сохраняются на диск в `%LOCALAPPDATA%\StormSwitchBox\icons\`, отображаются только в памяти (`SetTaskIconInMemoryOnly`) и автоматически заменяются реальной обложкой, если ранее в кэш попала заглушка.
- 🌟 **[Метаданные `.nup` и сканирование иконок (`NupContainerService.cs`, `TasksViewModel.cs`)]**: Добавлен fallback чтения NACP и поиск иконки во всех пакетах `.nup` при потоковой компиляции, проверка `Path.GetFileName` в `ParseTocBytes` для вложенных иконок (`control/icon_*.dat`), а также автоматическое заполнение `TitleId` и `GameName` при добавлении задач в очередь.

<details>

<summary><b>📋 Полный список изменений (нажмите, чтобы развернуть)</b></summary>

- 🔹 **[Switch2DumpCompilerService.cs]**: Добавлены `IsDefaultGeneratedCover`, `SelectBestNintendoCoverUrl`, обновлённый `FetchCoverAsync(string gameTitle, bool preferSwitch2 = true)` (таймауты 10 с + 1 повтор + ключ `_sw2`), чтение NACP-метаданных при компиляции `.nup` и обновление иконки живой задачи без записи заглушки в дисковый кэш.
- 🔹 **[HistoryService.cs]**: Добавлен `SetTaskIconInMemoryOnly`, фильтрация заглушек в `SaveTaskIconToCache` и при проверке локального кэша, Fallback 4 через `FetchCoverAsync`, исправленное ветвление `.nup` без провала в `ParseNsp`, обновление `task.GameIcon` в `AddToHistory`.
- 🔹 **[NupContainerService.cs]**: Поддержка вложенных путей иконок (`Path.GetFileName`) в `ParseTocBytes`.
- 🔹 **[TasksViewModel.cs]**: Заполнение `TitleId` и `GameName` в `AddOrUpdateTask` при добавлении файлов.
- 🔹 **[Релиз 8.2.15]**: Windows `8.2.15`, Android `versionCode = 8215`, `versionName = "8.2.15"`, без Legacy APK.

</details>

<details>

<summary><b>🌐 English Changelog (click to expand)</b></summary>

- 🔸 Added Nintendo eShop / Steam online cover fallback (`FetchCoverAsync`) to `HistoryService.TryLoadIconForTask` and live task icon refresh in `AddToHistory` so `.nup` files without an embedded icon (e.g. `The Legend of Zelda: Ocarina of Time` Switch 2 `0400486024DEC000`) automatically receive official cover art in the task list and compiled containers.
- 🔸 Added `SelectBestNintendoCoverUrl` with Switch 2 platform and square artwork ranking, separate 10s timeouts with retry, `CleanGameTitle` normalization, and `_sw2` cache keys; added `IsDefaultGeneratedCover` and `SetTaskIconInMemoryOnly` so generated text placeholders never pollute `%LOCALAPPDATA%\StormSwitchBox\icons\` (`8.2.15`, `versionCode = 8215`).

</details>

## English

- Online cover fallback for `.nup` and Switch 2 tasks: packages without an embedded icon (such as `The Legend of Zelda: Ocarina of Time` Switch 2 `0400486024DEC000`) automatically fetch official artwork from Nintendo eShop / Steam and update the live task row as well as the compiled Control NCA.
- Smart Switch 2 cover ranking (`SelectBestNintendoCoverUrl`) selects official Nintendo Switch 2 square covers over legacy console entries, with 10-second timeouts, retry support, and synthetic placeholder detection (`IsDefaultGeneratedCover`) so text placeholders never overwrite the persistent icon cache (`8.2.15`, `versionCode = 8215`).

## Deutsch

- Online-Cover-Fallback fur `.nup`- und Switch-2-Aufgaben: Pakete ohne eingebettetes Symbol (z. B. `The Legend of Zelda: Ocarina of Time` Switch 2 `0400486024DEC000`) laden automatisch offizielle Cover aus dem Nintendo eShop / Steam herunter und aktualisieren sowohl die laufende Aufgabenzeile als auch die erstellte Control NCA.
- Intelligente Switch-2-Cover-Auswahl (`SelectBestNintendoCoverUrl`) bevorzugt offizielle quadratische Nintendo-Switch-2-Cover gegenuber alteren Konsolen-Eintragen, mit 10-Sekunden-Timeouts, Wiederholungsversuch und Erkennung generierter Platzhalter (`IsDefaultGeneratedCover`), damit Textplatzhalter nicht im lokalen Icon-Cache landen (`8.2.15`, `versionCode = 8215`).

## Español

- Descarga de caratulas en linea para `.nup` y tareas de Switch 2: los paquetes sin icono incrustado (como `The Legend of Zelda: Ocarina of Time` Switch 2 `0400486024DEC000`) obtienen automaticamente la portada oficial desde Nintendo eShop / Steam y actualizan la fila de la tarea y el Control NCA compilado.
- La seleccion inteligente de portadas Switch 2 (`SelectBestNintendoCoverUrl`) prioriza las caratulas cuadradas oficiales de Nintendo Switch 2 sobre versiones de consolas anteriores, con tiempos de espera de 10 segundos, reintentos y deteccion de marcadores sinteticos (`IsDefaultGeneratedCover`) para no contaminar la cache de iconos (`8.2.15`, `versionCode = 8215`).

## Français

- Recuperation de jaquettes en ligne pour `.nup` et Switch 2 : les paquets sans icone integree (comme `The Legend of Zelda: Ocarina of Time` Switch 2 `0400486024DEC000`) telechargent automatiquement la couverture officielle depuis Nintendo eShop / Steam et mettent a jour la ligne de tache ainsi que le Control NCA compile.
- Le classement intelligent Switch 2 (`SelectBestNintendoCoverUrl`) privilegie les jaquettes carrees officielles Nintendo Switch 2 face aux anciennes consoles, avec delais de 10 s, nouvelle tentative et detection des images generiques (`IsDefaultGeneratedCover`) pour ne jamais polluer le cache local d'icones (`8.2.15`, `versionCode = 8215`).

## Bahasa Indonesia

- Pencarian sampul daring untuk `.nup` dan tugas Switch 2: paket tanpa ikon tertanam (seperti `The Legend of Zelda: Ocarina of Time` Switch 2 `0400486024DEC000`) otomatis mengunduh sampul resmi dari Nintendo eShop / Steam dan memperbarui baris tugas serta Control NCA hasil kompilasi.
- Pemeringkatan sampul Switch 2 (`SelectBestNintendoCoverUrl`) mengutamakan sampul persegi resmi Nintendo Switch 2 dibanding konsol lama, dilengkapi batas waktu 10 detik, percobaan ulang, dan deteksi gambar placeholder teks (`IsDefaultGeneratedCover`) agar tidak merusak cache ikon lokal (`8.2.15`, `versionCode = 8215`).

## Italiano

- Recupero copertine online per `.nup` e Switch 2: i pacchetti privi di icona incorporata (come `The Legend of Zelda: Ocarina of Time` Switch 2 `0400486024DEC000`) scaricano automaticamente la copertina ufficiale da Nintendo eShop / Steam, aggiornando la riga dell'attivita e il Control NCA compilato.
- La selezione intelligente Switch 2 (`SelectBestNintendoCoverUrl`) da priorita alle copertine quadrate ufficiali di Nintendo Switch 2 rispetto alle console precedenti, con timeout di 10 secondi, nuovo tentativo e rilevamento dei segnaposto testuali (`IsDefaultGeneratedCover`) per proteggere la cache delle icone (`8.2.15`, `versionCode = 8215`).

## 日本語

- `.nup` および Switch 2 タスク向けのオンラインカバー自動取得を強化: アイコンが埋め込まれていないパッケージ（例: `The Legend of Zelda: Ocarina of Time` Switch 2 `0400486024DEC000`）でも Nintendo eShop / Steam から公式カバーを自動取得し、タスクリスト表示と生成される Control NCA の両方に反映します。
- `SelectBestNintendoCoverUrl` により従来機ではなく Nintendo Switch 2 の公式スクエアカバーを優先選択し、10 秒タイムアウトとリトライ、テキスト代替画像の判定（`IsDefaultGeneratedCover`）でローカルアイコンキャッシュの汚染を防ぎます (`8.2.15`, `versionCode = 8215`)。

## Português

- Busca de capas online para `.nup` e tarefas Switch 2: pacotes sem icone embutido (como `The Legend of Zelda: Ocarina of Time` Switch 2 `0400486024DEC000`) baixam automaticamente a arte oficial da Nintendo eShop / Steam e atualizam a tarefa em andamento e o Control NCA gerado.
- A selecao inteligente Switch 2 (`SelectBestNintendoCoverUrl`) prioriza capas quadradas oficiais do Nintendo Switch 2 em relacao a consoles antigos, com timeout de 10 segundos, nova tentativa e deteccao de imagens genericas de texto (`IsDefaultGeneratedCover`) para preservar o cache local de icones (`8.2.15`, `versionCode = 8215`).

## 简体中文

- 新增 `.nup` 与 Switch 2 任务的在线封面回退获取：即使容器内未嵌入图标（例如 `The Legend of Zelda: Ocarina of Time` Switch 2 `0400486024DEC000`），也会自动从 Nintendo eShop / Steam 获取官方封面并同步刷新任务列表与编译后的 Control NCA。
- `SelectBestNintendoCoverUrl` 会优先匹配 Nintendo Switch 2 官方方形封面而非旧主机版本，提供独立 10 秒超时与重试机制，并通过 `IsDefaultGeneratedCover` 防止文字占位图写入本地图标缓存 (`8.2.15`, `versionCode = 8215`)。

<details>

<summary><b>📦 Файлы и вложения к релизу (нажмите, чтобы развернуть)</b></summary>

- 🖥️ **`STORM_SWITCH_BOX_8.2.15_Setup.exe`** (`219,91 МБ`, SHA-256: `90B777E5190E2B99D033A7B33E702840EE9E4C7E7C84315DDEA2162B0993B91E`) - официальный установщик для Windows 10/11 x64 с цифровой подписью `CN=STORM TEAM` (включает `.NET` runtime, сертификат `STORM_Certificate.cer` и все инструменты).
- 📦 **`STORM_SWITCH_BOX_8.2.15_win-x64.zip`** (`151,46 МБ`, SHA-256: `1D765F737A1D3A9DAFAAAC15A07859734BC13FC69C90914998349E62B054F194`) - портативная автономная сборка Windows x64 без установки.
- 📱 **`STORM_SWITCH_BOX_8.2.15.apk`** (`14,48 МБ`, SHA-256: `DDCF66BDADB1D6B6CE3A43BF694C91998D6A2F7E232F3742EA1F81978E0EF7D9`) - сборка для Android 8.0+ (`minSdk 26`, `arm64-v8a` и `x86_64`, подпись `CN=STORM SERTIFICATE`).
- 🛡️ **Контроль целостности**: Все бинарные файлы собраны из официального исходного кода, подписаны сертификатами проекта и проверены перед публикацией.

</details>
