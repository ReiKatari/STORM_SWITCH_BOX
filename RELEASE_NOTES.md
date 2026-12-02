## Русский

> 💡 **Релиз 8.2.16** - *Исправление загрузки официальных обложек в окне RuTracker и автоочистка временных папок STORM_TMP в корне дисков*

---

### 🚀 Ключевые изменения и улучшения
- 🌟 **[Исправление обложек в загрузчике RuTracker (`RuTrackerModService.cs`, `RuTrackerModDownloaderDialog.xaml.cs`)]**: Исправлен regex парсера шапки темы RuTracker (`postImgAligned` с пробелами в `class` больше не пропускается ради скриншотов `/thumb/` с FastPic), добавлен фильтр миниатюр `IsLikelyScreenshotThumbnailUrl` и поднята версия кэша раздач до `SchemaVersion = 4`.
- 🌟 **[Защита от утечки постеров и приоритет eShop (`RuTrackerModDownloaderDialog.xaml.cs`, `HistoryService.cs`)]**: Старый `_currentTopicPosterUrl` сбрасывается при смене источника (`.torrent` / Magnet / сборник из нескольких игр), официальные обложки из `TitleDB` (`eshop_<baseTid>.jpg`) автоматически заменяют старые кэшированные иконки, добавлена подписка на `TitleDb.DatabaseLoaded`, убраны 12-символьные коллизии TitleID и расширено разбиение серий со слэшами (`DetectMultiGameTitlesFromRelease`).
- 🌟 **[Автоочистка `STORM_TMP` на всех дисках и надёжное удаление (`TempCleanupService.cs`, `Switch2DumpCompilerService.cs`)]**: `PurgeStaleTempDirectoriesCore` теперь очищает `STORM_TMP_*` в корне локальных дисков (включая `Q:\`) и подпапки в `<DriveRoot>\STORM_TMP` с удалением пустой папки `STORM_TMP`; `Switch2DumpCompilerService` использует `ForceDeleteDirectory`, отложенную доочистку заблокированных папок `StormSwitch2_*` и `ForceDeleteFile` для `tmp_rfs_*.bin`.

<details>

<summary><b>📋 Полный список изменений (нажмите, чтобы развернуть)</b></summary>

- 🔹 **[RuTrackerModService.cs]**: Добавлены `IsLikelyScreenshotThumbnailUrl`, `ExtractPosterUrlFromTopicHtml`, `SchemaVersion = 4` и корректное наследование префикса серии в `DetectMultiGameTitlesFromRelease`.
- 🔹 **[RuTrackerModDownloaderDialog.xaml.cs]**: Сброс `_currentTopicPosterUrl`, приоритет официальных обложек `eshop_<baseTid>.jpg`, дедупликация загрузки через `StormHttpClientFactory.Shared`, проверка magic bytes и `_topicSelectionSeq`, подписка на `TitleDb.DatabaseLoaded`, отказ от коллизий 12-символьных `groupId.png`.
- 🔹 **[HistoryService.cs]**: Поддержка `eshop_<baseTid>.jpg`, точный поиск `TryFindTitleByName` и блокировка `PosterUrl`-миниатюр в Fallback 3.
- 🔹 **[TempCleanupService.cs & Switch2DumpCompilerService.cs]**: Очистка корней дисков и `<DriveRoot>\STORM_TMP`, `TryDeleteEmptyStormTmpParent`, `CleanupSwitch2TempWorkDir` и `ForceDeleteFile` для `tmp_rfs_*.bin`.
- 🔹 **[Релиз 8.2.16]**: Windows `8.2.16`, Android `versionCode = 8216`, `versionName = "8.2.16"`, без Legacy APK.

</details>

<details>

<summary><b>🌐 English Changelog (click to expand)</b></summary>

- 🔸 Fixed wrong cover artwork in the RuTracker downloader (`ExtractPosterUrlFromTopicHtml` now matches multi-class `postImgAligned` tags before spoilers, `IsLikelyScreenshotThumbnailUrl` blocks FastPic/ImageBan `/thumb/` screenshots, cache bumped to `SchemaVersion = 4`, stale `_currentTopicPosterUrl` cleared across local `.torrent`/magnet/multi-slot topics, and official Nintendo eShop covers `eshop_<baseTid>.jpg` take precedence over legacy cached icons).
- 🔸 Fixed multi-game slash collection title inheritance (`DetectMultiGameTitlesFromRelease`), added `TitleDb.DatabaseLoaded` subscription, removed negative null caching and 12-char TitleID prefix collisions, and hardened `HistoryService` fallbacks.
- 🔸 Fixed leftover `Q:\STORM_TMP` and `StormSwitch2_*` temp folders by scanning drive roots and `<DriveRoot>\STORM_TMP` in `TempCleanupService`, hardening `ForceDeleteDirectory`, and switching `Switch2DumpCompilerService` to `CleanupSwitch2TempWorkDir` + `ForceDeleteFile` (`8.2.16`, `versionCode = 8216`).

</details>

## English

- Fixed wrong cover art in the RuTracker downloader: fixed the topic poster regex (stopping FastPic/ImageBan `/thumb/` screenshots from being picked instead of covers), cleared stale topic posters across `.torrent`/magnet/multi-game packs, prioritized official TitleDB eShop covers (`eshop_<baseTid>.jpg`) over legacy cached icons, and improved multi-game slash collection naming (`DetectMultiGameTitlesFromRelease`).
- Fixed temporary folder accumulation (`Q:\STORM_TMP`, `StormSwitch2_*`, `tmp_rfs_*.bin`): `TempCleanupService` now scans fixed drive roots and `<DriveRoot>\STORM_TMP` safely while preserving active jobs, and `Switch2DumpCompilerService` uses `ForceDeleteDirectory` with delayed retry and `ForceDeleteFile` cleanup (`8.2.16`, `versionCode = 8216`).

## Deutsch

- Falsche Cover im RuTracker-Downloader behoben: Der Topic-Poster-Parser erkennt mehrklassige `postImgAligned`-Tags korrekt und blockiert `/thumb/`-Screenshot-Vorschaubilder, veraltete Poster werden beim Quellenwechsel geloscht, offizielle eShop-Cover aus der TitleDB (`eshop_<baseTid>.jpg`) haben Vorrang vor altem Cache und Sammel-Releases werden sauber benannt.
- Ansammlung temporarer Ordner (`Q:\STORM_TMP`, `StormSwitch2_*`, `tmp_rfs_*.bin`) behoben: `TempCleanupService` bereinigt Laufwerkswurzeln und `<DriveRoot>\STORM_TMP` sicher ohne laufende Aufgaben zu storen, und `Switch2DumpCompilerService` nutzt `ForceDeleteDirectory` sowie `ForceDeleteFile` (`8.2.16`, `versionCode = 8216`).

## Español

- Corregidas las caratulas incorrectas en el descargador de RuTracker: el analizador del cartel ya reconoce etiquetas `postImgAligned` con multiples clases y bloquea miniaturas `/thumb/` de capturas, limpia carteles obsoletos al cambiar de fuente, prioriza portadas oficiales de eShop (`eshop_<baseTid>.jpg`) frente a la cache antigua y mejora el desglose de colecciones con barra (`/`).
- Eliminada la acumulacion de carpetas temporales (`Q:\STORM_TMP`, `StormSwitch2_*`, `tmp_rfs_*.bin`): `TempCleanupService` limpia de forma segura raices de disco y `<DriveRoot>\STORM_TMP`, y `Switch2DumpCompilerService` usa `ForceDeleteDirectory` con reintento diferido y `ForceDeleteFile` (`8.2.16`, `versionCode = 8216`).

## Français

- Correction des jaquettes erronees dans le telechargeur RuTracker : l'extracteur reconnaît desormais `postImgAligned` multi-classes et bloque les vignettes de captures `/thumb/`, reinitialise les anciens posters lors du changement de source, donne la priorite aux jaquettes officielles eShop (`eshop_<baseTid>.jpg`) et ameliore le decoupage des compilations avec `/`.
- Suppression de l'accumulation des dossiers temporaires (`Q:\STORM_TMP`, `StormSwitch2_*`, `tmp_rfs_*.bin`) : `TempCleanupService` nettoie les racines de disques et `<DriveRoot>\STORM_TMP` tout en protegeant les taches actives, et `Switch2DumpCompilerService` utilise `ForceDeleteDirectory` et `ForceDeleteFile` (`8.2.16`, `versionCode = 8216`).

## Bahasa Indonesia

- Perbaikan sampul yang salah di pengunduh RuTracker: parser poster kini membaca tag `postImgAligned` multi-kelas dengan benar dan memblokir gambar cuplikan `/thumb/`, menghapus poster lama saat berpindah sumber, memprioritaskan sampul resmi eShop (`eshop_<baseTid>.jpg`) di atas cache lama, serta memperbaiki pemisahan judul koleksi `/`.
- Perbaikan penumpukan folder sementara (`Q:\STORM_TMP`, `StormSwitch2_*`, `tmp_rfs_*.bin`): `TempCleanupService` kini membersihkan akar drive dan `<DriveRoot>\STORM_TMP` secara aman tanpa mengganggu tugas aktif, dan `Switch2DumpCompilerService` memakai `ForceDeleteDirectory` serta `ForceDeleteFile` (`8.2.16`, `versionCode = 8216`).

## Italiano

- Corrette le copertine errate nel downloader di RuTracker: il parser riconosce correttamente `postImgAligned` multiclasse e blocca le miniature degli screenshot `/thumb/`, azzera i poster obsoleti al cambio sorgente, da priorita alle copertine ufficiali eShop (`eshop_<baseTid>.jpg`) rispetto alla cache precedente e migliora la suddivisione delle raccolte con `/`.
- Eliminato l'accumulo di cartelle temporanee (`Q:\STORM_TMP`, `StormSwitch2_*`, `tmp_rfs_*.bin`): `TempCleanupService` ripulisce in sicurezza le directory radice e `<DriveRoot>\STORM_TMP` preservando i processi attivi, e `Switch2DumpCompilerService` utilizza `ForceDeleteDirectory` e `ForceDeleteFile` (`8.2.16`, `versionCode = 8216`).

## 日本語

- RuTracker ダウンローダーで誤ったカバー画像が取得される問題を修正: 複数クラスを持つ `postImgAligned` タグの解析を修正し FastPic/ImageBan の `/thumb/` スクリーンショットを除外、古いポスター URL の持ち越し防止、TitleDB の公式 eShop カバー (`eshop_<baseTid>.jpg`) の優先表示、およびスラッシュ区切りコレクションのタイトル分割を改善しました。
- 一時フォルダ (`Q:\STORM_TMP`, `StormSwitch2_*`, `tmp_rfs_*.bin`) の蓄積を解消: `TempCleanupService` が各ドライブのルートおよび `<DriveRoot>\STORM_TMP` を安全に清掃し、`Switch2DumpCompilerService` でも `ForceDeleteDirectory` と `ForceDeleteFile` を使用するよう修正しました (`8.2.16`, `versionCode = 8216`)。

## Português

- Corrigidas as capas incorretas no downloader do RuTracker: o parser agora reconhece `postImgAligned` com varias classes e bloqueia miniaturas de capturas `/thumb/`, limpa posters antigos ao trocar de fonte, prioriza capas oficiais da eShop (`eshop_<baseTid>.jpg`) sobre o cache antigo e aprimora a divisao de coletaneas com `/`.
- Eliminado o acumulo de pastas temporarias (`Q:\STORM_TMP`, `StormSwitch2_*`, `tmp_rfs_*.bin`): `TempCleanupService` limpa com seguranca as raizes das unidades e `<DriveRoot>\STORM_TMP` sem afetar tarefas ativas, e `Switch2DumpCompilerService` passa a usar `ForceDeleteDirectory` e `ForceDeleteFile` (`8.2.16`, `versionCode = 8216`).

## 简体中文

- 修复 RuTracker 下载器拉取错误封面的问题：修复 `postImgAligned` 多类名匹配以过滤 FastPic/ImageBan 的 `/thumb/` 游戏截图缩略图，切换来源或加载多游戏合集时重置旧海报，优先使用 TitleDB 官方 eShop 封面 (`eshop_<baseTid>.jpg`) 覆盖旧缓存，并完善斜杠合集的标题拆分逻辑。
- 修复临时目录 (`Q:\STORM_TMP`、`StormSwitch2_*`、`tmp_rfs_*.bin`) 累积问题：`TempCleanupService` 现安全清理各磁盘根目录及 `<DriveRoot>\STORM_TMP` 残留，同时保护运行中任务，`Switch2DumpCompilerService` 改用 `ForceDeleteDirectory` 延迟重试与 `ForceDeleteFile` (`8.2.16`, `versionCode = 8216`)。

<details>

<summary><b>📦 Файлы и вложения к релизу (нажмите, чтобы развернуть)</b></summary>

- 🖥️ **`STORM_SWITCH_BOX_8.2.16_Setup.exe`** (`219,91 МБ`, SHA-256: `9AE6FEA68C64A460003B309B928CDF75779305E65D7BE7E0C5E6CD1B4F83A153`) - официальный установщик для Windows 10/11 x64 с цифровой подписью `CN=STORM TEAM` (включает `.NET` runtime, сертификат `STORM_Certificate.cer` и все инструменты).
- 📦 **`STORM_SWITCH_BOX_8.2.16_win-x64.zip`** (`151,47 МБ`, SHA-256: `DD250A7D87F7107C1945AA1F2B8742C46AA34175A53AD6BBDC3EA15D1690F00C`) - портативная автономная сборка Windows x64 без установки.
- 📱 **`STORM_SWITCH_BOX_8.2.16.apk`** (`14,48 МБ`, SHA-256: `210FDEC247058E00695A2263536B75C76627A110C988DF959D093370669F2360`) - сборка для Android 8.0+ (`minSdk 26`, `arm64-v8a` и `x86_64`, подпись `CN=STORM SERTIFICATE`).
- 🛡️ **Контроль целостности**: Все бинарные файлы собраны из официального исходного кода, подписаны сертификатами проекта и проверены перед публикацией.

</details>
