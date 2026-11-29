## Русский

> 💡 **Релиз 8.2.11** - *Ускорение быстрой загрузки раздач RuTracker, исправление многоигрового разбиения и онлайн-определения Title ID / версий*

---

### 🚀 Ключевые изменения и улучшения
- 🌟 **[Исправлена и ускорена загрузка раздач (`RuTrackerModService.cs`, `RuTrackerModDownloaderDialog.xaml.cs`)]**: Устранён конфликт префетча и активного открытия раздачи (`_inFlightPrefetchTorrentFetches` отделён от `_inFlightTorrentFetches`), из-за которого список файлов сбрасывался в Magnet/DHT. DoH, CF Edge TLS-split, `viewtorrent.php` и фаза B кеш-зеркал теперь работают в параллельных гонках, сокращены кулдауны прокси и восстановлен `MonoTorrent` P2P fallback.
- 🌟 **[Многоигровые раздачи (`RuTrackerModService.cs`)]**: Серии с короткими частями вроде `Super Robot Wars (SRW) Y / V / X / T / 30` корректно разбиваются на полные названия, а привязка файлов к слотам работает по границам слов вместо ложных срабатываний на одну букву (`T`).
- 🌟 **[Онлайн Title ID, версии и внутренние версии (`TitleDbService.cs`, `RuTrackerModDownloaderDialog.xaml.cs`)]**: Добавлен онлайн-поиск метаданных (`TryResolveTitleMetadataOnlineAsync`) для редких/азиатских игр вне локальной `nutdb.json.zst`, перестройка слотов после загрузки заголовка темы и надёжная очистка очереди запросов.

<details>

<summary><b>📋 Полный список изменений (нажмите, чтобы развернуть)</b></summary>

- 🔹 **[Services/RuTrackerModService.cs]**: Отделённый пул префетча, параллельный DoH и TLS-split, гонка кеш-зеркал и `viewtorrent.php`, корректный P2P fallback, `IsShortSeriesPartToken` и `MatchesSlotBoundary`.
- 🔹 **[Services/TitleDbService.cs]**: Новый метод `TryResolveTitleMetadataOnlineAsync` с нормализацией и проверкой точного совпадения игры.
- 🔹 **[Views/Dialogs/RuTrackerModDownloaderDialog.xaml.cs]**: Пропуск первой темы при префетче, перестройка слотов после `detailsTask`, фоновое дозаполнение Title ID и версий.
- 🔹 **[Релиз 8.2.11]**: Обновлены версии Windows (`8.2.11`) и Android (`versionCode = 8211`, `versionName = "8.2.11"`), без Legacy APK.

</details>

<details>

<summary><b>🌐 English Changelog (click to expand)</b></summary>

- 🔸 Fixed fast RuTracker torrent resolution (isolated prefetch vs foreground in-flight caches, parallelized DoH/CF TLS-split/`viewtorrent.php`/mirror fallback races, shorter cooldowns, MonoTorrent fallback budget), fixed multi-game series splitting (`Super Robot Wars (SRW) Y / V / X / T / 30`) and word-boundary slot assignment, added `TitleDbService.TryResolveTitleMetadataOnlineAsync`, and bumped version to `8.2.11` (`versionCode = 8211`).

</details>

## English

- Fixed and accelerated RuTracker fast `.torrent` resolution by isolating prefetch fetches from active topic loads, parallelizing DoH, Cloudflare Edge TLS-split, `viewtorrent.php`, and cache mirror races, and restoring the MonoTorrent DHT fallback budget.
- Fixed multi-game title splitting for short series suffixes (`Y / V / X / T / 30`) and replaced unanchored substring slot matching with word-boundary scoring.
- Added online Title ID / display version / internal version lookup (`TryResolveTitleMetadataOnlineAsync`) for titles absent from local `nutdb.json.zst` (`8.2.11`, `versionCode = 8211`).

## Deutsch

- Schnelles Laden von RuTracker-Releases durch Trennung von Prefetch und Vordergrund, paralleles DoH/TLS-Split/`viewtorrent.php` beschleunigt sowie Mehrspiel-Aufteilung und Online-Erkennung von Title IDs/Versionen behoben (`8.2.11`).

## Español

- Acelerada la carga rapida de torrents de RuTracker separando la precarga de la consulta activa y paralelizando DoH/TLS-split/`viewtorrent.php`, corrigiendo la division multi-juego y la deteccion en linea de Title ID y versiones (`8.2.11`).

## Français

- Chargement rapide RuTracker accelere (separation du prechargement, DoH/TLS-split/`viewtorrent.php` paralleles), decoupage multi-jeux corrige et detection en ligne des Title ID et versions ajoutee (`8.2.11`).

## Bahasa Indonesia

- Mempercepat pemuatan cepat RuTracker dengan memisahkan prefetch, DoH/TLS-split/`viewtorrent.php` paralel, memperbaiki pemisahan multi-game, serta menambah pencarian online Title ID dan versi (`8.2.11`).

## Italiano

- Velocizzato il caricamento rapido di RuTracker separando il prefetch, parallelizzando DoH/TLS-split/`viewtorrent.php`, correggendo la divisione multi-gioco e aggiungendo il recupero online di Title ID e versioni (`8.2.11`).

## 日本語

- RuTracker の高速読み込みを改善し (プリフェッチ分離、DoH/TLS-split/`viewtorrent.php` の並列化)、複数タイトル分割および Title ID・バージョンのオンライン取得を修正しました (`8.2.11`)。

## Português

- Carregamento rapido do RuTracker corrigido e acelerado (prefetch isolado, DoH/TLS-split/`viewtorrent.php` paralelos), divisao multi-jogo corrigida e busca online de Title ID e versoes adicionada (`8.2.11`).

## 简体中文

- 修复并加速 RuTracker 快速加载 (分离预加载与前台请求、并行化 DoH/TLS-split/`viewtorrent.php`)，修复多游戏分割并新增在线 Title ID 与版本识别 (`8.2.11`)。

<details>

<summary><b>📦 Файлы и вложения к релизу (нажмите, чтобы развернуть)</b></summary>

- 🖥️ **`STORM_SWITCH_BOX_8.2.11_Setup.exe`** (`219.86 МБ`, SHA-256: `85A12972AE0CCE0BD969D6B4B496118031F2CC102931BD063D1651CBA88F33B6`) - официальный установщик для Windows 10/11 x64 с цифровой подписью `CN=STORM TEAM` (включает `.NET` runtime, сертификат `STORM_Certificate.cer` и все инструменты).
- 📦 **`STORM_SWITCH_BOX_8.2.11_win-x64.zip` / `STORM_SWITCH_BOX_8.2.11.zip`** (`151.42 МБ`, SHA-256: `9B7A4FAAF3D825281B042F01D1061D75C8FF2D38693CF94D77A3F73CCEFF24E4`) - портативная автономная сборка Windows x64 без установки.
- 📱 **`STORM_SWITCH_BOX_8.2.11.apk`** (`14.48 МБ`, SHA-256: `FFF693108D7C1EAC319A3D5A57D158FEDA58ED06CA5C105D6D08ABD37DA1A27F`) - сборка для Android 8.0+ (`minSdk 26`, `arm64-v8a` и `x86_64`, подпись `CN=STORM SERTIFICATE`).
- 🛡️ **Контроль целостности**: Все бинарные файлы собраны из официального исходного кода, подписаны сертификатами проекта и проверены перед публикацией.

</details>
