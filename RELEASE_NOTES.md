> 💡 **Релиз 8.2.19** - *Совместимость Block NSZ с модами (`romfs`/`exefs`) в официальных ночных сборках Eden, канонизация имен NCA и усиленная проверка целостности*

---

## Русский

### 🚀 Ключевые исправления и улучшения (STORM SWITCH BOX 8.2.19)
- 🌟 **[Исправление чтения Block NSZ с `romfs`/`exefs` в ночных сборках Eden (`HardPatchEngine.cs`, `SwitchFormatService.cs`)]**: Устранено несовпадение имен файлов в PFS0 и записей `ContentRecord.nca_id` в `Application_*.cnmt` (ранее `yanu-cli pack --controlnca` оставлял литеральное имя `control.nca` вместо `{sha256[0..16]}.nca`, из-за чего официальные ночные сборки Eden без fallback-патчей не могли найти Control NCA и не отображали/не открывали образ). Добавлены `EnsureCanonicalNcaFileName` и полная канонизация имен NCA в `NormalizeMergedNspSectionOffsetsTo0x4000`.
- 🌟 **[Пересборка Control NCA при модах только к базовой игре (`HardPatchEngine.cs`)]**: `ResolveUnpackedStructure` теперь пересобирает Control NCA с `HasRightsId` или суффиксом `!= 000` в чистый `StandardCrypto` без необходимости файла обновления (например, для `Undertale` + русификатор), а `SwitchFormatService.PackFolderToNspAsync` нормализует секции на `0x4000` и канонизирует имена NCA.
- 🌟 **[Усиление валидации и учета модов (`MultiContentService.cs`)]**: Режим `BuildMode = 2` (Быстрый) больше не пропускает `HardPatch` при наличии `romfs`/`exefs` модов (`hasMods == true`). В `ValidateHardPatchedNspIntegrity` добавлены проверки на отсутствие `control.nca`, наличие тикетов при `HasRightsId`, выравнивание секций Program NCA `>= 0x4000` и совпадение всех записей CNMT с файлами в PFS0.

<details>

<summary><b>📋 Полный список изменений (нажмите, чтобы развернуть)</b></summary>

- 🔹 **[Services/HardPatchEngine.cs]**: Добавлен `EnsureCanonicalNcaFileName`; обновлены `ExtractControlNcaIfMissing`, `ResolveUnpackedStructure`, `PatchUpdateAsync` и `NormalizeMergedNspSectionOffsetsTo0x4000` (канонизация Program NCA, Control NCA и вспомогательных NCA с синхронизацией записей CNMT).
- 🔹 **[Services/SwitchFormatService.cs]**: Канонизация Control NCA во временном каталоге перед `yanu-cli pack` и вызов `HardPatchEngine.NormalizeMergedNspSectionOffsetsTo0x4000` после сборки NSP из распакованных папок.
- 🔹 **[Services/MultiContentService.cs]**: Исправлено условие `skipHardPatch` для `BuildMode = 2 && !hasMods`; расширена проверка `ValidateHardPatchedNspIntegrity` (CNMT -> PFS0, отсутствие `control.nca`, Control NCA `HasRightsId`, Program NCA `>= 0x4000`).
- 🔹 **[Релиз 8.2.19]**: Обновлены версии Windows (`8.2.19`) и Android (`versionCode = 8219`, `versionName = "8.2.19"`).

</details>

---

<details>

<summary><b>🌐 English Changelog (click to expand)</b></summary>

### 🚀 Key Improvements & Fixes (STORM SWITCH BOX 8.2.19)

- 🔸 Fixed an issue where Block NSZ images built with `romfs` or `exefs` mods failed to load or appear in official Eden nightly builds because `yanu-cli pack` kept a literal `control.nca` filename that did not match the Control `nca_id` inside `Application_*.cnmt` (`HardPatchEngine.cs`, `SwitchFormatService.cs`).
- 🔸 Added `HardPatchEngine.EnsureCanonicalNcaFileName` and full NCA filename canonicalization (Program, Control, and auxiliary NCAs) inside `NormalizeMergedNspSectionOffsetsTo0x4000`.
- 🔸 Ensured Base-only Control NCAs with `HasRightsId` are repacked into ticketless StandardCrypto when applying `romfs`/`exefs` mods without an update package (e.g., Undertale + Russian translation), and applied `NormalizeMergedNspSectionOffsetsTo0x4000` to folder repacking (`SwitchFormatService.PackFolderToNspAsync`).
- 🔸 Prevented `BuildMode = 2` from bypassing HardPatch when `hasMods` is active and strengthened `ValidateHardPatchedNspIntegrity` (`MultiContentService.cs`) to verify CNMT-to-PFS0 entries, ticketless Control NCAs, absence of `control.nca`, and `>= 0x4000` Program section alignment (`8.2.19`, `versionCode = 8219`).

</details>

---

## English

- Fixed Block NSZ compatibility with `romfs`/`exefs` mods in official Eden nightly builds by canonicalizing `control.nca` and all NCA filenames to match CNMT `nca_id`, repacking Base-only `HasRightsId` Control NCAs without tickets, normalizing folder-packed NSPs to `0x4000`, and enforcing CNMT-to-PFS0 integrity checks (`8.2.19`, `versionCode = 8219`).

## Deutsch

- Kompatibilitat von Block NSZ mit `romfs`/`exefs`-Mods in offiziellen Eden-Nightly-Builds durch Kanonisierung von `control.nca` und allen NCA-Dateinamen passend zur CNMT-`nca_id`, Neuverpackung von Base-only-Control-NCAs ohne Ticket sowie `0x4000`-Ausrichtung und CNMT-PFS0-Prüfung wiederhergestellt (`8.2.19`, `versionCode = 8219`).

## Français

- Correction de la compatibilite Block NSZ avec les mods `romfs`/`exefs` sur les versions nightly officielles d'Eden via la canonisation de `control.nca` et des noms NCA selon l'`nca_id` du CNMT, le reconditionnement des Control NCA sans ticket et la validation CNMT-PFS0 (`8.2.19`, `versionCode = 8219`).

## 简体中文

- 修复带有 `romfs`/`exefs` 模组的 Block NSZ 在官方 Eden nightly 版本中无法读取的问题：将 `control.nca` 及所有 NCA 文件名规范化以匹配 CNMT 的 `nca_id`，对仅基础版带 `RightsId` 的 Control NCA 进行无票据重打包，并强化 `0x4000` 对齐与 CNMT-PFS0 校验 (`8.2.19`, `versionCode = 8219`)。

## 한국어

- 공식 Eden 나이틀리 빌드에서 `romfs`/`exefs` 모드가 포함된 Block NSZ가 읽히지 않던 문제를 수정했습니다. `control.nca` 및 모든 NCA 파일명을 CNMT `nca_id`에 맞게 정규화하고, 업데이트 없는 기본 게임의 `HasRightsId` Control NCA를 무티켓 StandardCrypto로 재패키징하며, `0x4000` 정렬 및 CNMT-PFS0 무결성 검증을 강화했습니다 (`8.2.19`, `versionCode = 8219`).

## 日本語

- 公式 Eden ナイトリービルドで `romfs`/`exefs` MOD 入りの Block NSZ が読み込めない不具合を修正しました。`control.nca` および全 NCA ファイル名を CNMT の `nca_id` と一致するよう正規化し、アップデート無しのベースゲームでも `HasRightsId` 付き Control NCA をチケット不要の StandardCrypto へ再パックし、`0x4000` 整列と CNMT-PFS0 整合性検証を強化しました (`8.2.19`, `versionCode = 8219`)。

## Español

- Corregida la compatibilidad de Block NSZ con mods `romfs`/`exefs` en compilaciones nightly oficiales de Eden mediante la canonizacion de `control.nca` y nombres NCA respecto al `nca_id` de CNMT, reempaquetado de Control NCA con `HasRightsId` sin ticket, alineacion `0x4000` y validacion CNMT-PFS0 (`8.2.19`, `versionCode = 8219`).

## Italiano

- Risolta la compatibilita Block NSZ con mod `romfs`/`exefs` nelle build nightly ufficiali di Eden canonizzando `control.nca` e tutti i nomi NCA con `nca_id` CNMT, reimpacchettando i Control NCA solo base con `HasRightsId` senza ticket e rafforzando allineamento `0x4000` e verifica CNMT-PFS0 (`8.2.19`, `versionCode = 8219`).

## Português

- Corrigida a compatibilidade de Block NSZ com mods `romfs`/`exefs` em builds nightly oficiais do Eden canonizando `control.nca` e os nomes NCA com o `nca_id` do CNMT, reempacotando Control NCA apenas base com `HasRightsId` sem ticket e reforçando o alinhamento `0x4000` e validacao CNMT-PFS0 (`8.2.19`, `versionCode = 8219`).

## हिन्दी

- आधिकारिक Eden नाइटली बिल्ड में `romfs`/`exefs` मॉड्स के साथ Block NSZ के लोड न होने की समस्या ठीक की गई: `control.nca` और सभी NCA फाइल नामों को CNMT `nca_id` के अनुरूप मानकीकृत किया गया, बिना अपडेट वाले बेस गेम Control NCA को बिना टिकट StandardCrypto में रीपैक किया गया, और `0x4000` संरेखण व CNMT-PFS0 जांच को सुदृढ़ किया गया (`8.2.19`, `versionCode = 8219`)।

---

<details>

<summary><b>📦 Файлы и вложения к релизу (нажмите, чтобы развернуть)</b></summary>

- 🖥️ **`STORM_SWITCH_BOX_8.2.19_Setup.exe`** (`220,00 МБ`, SHA-256: `CC1BD5C2B18A9B1319D68458E98478D619C2D7F3B13B5585289C7A68036610FB`) - официальный установщик для Windows 10/11 x64 с цифровой подписью `CN=STORM TEAM` (включает `.NET` runtime, сертификат `STORM_Certificate.cer` и все инструменты).
- 📦 **`STORM_SWITCH_BOX_8.2.19_win-x64.zip`** (`151,52 МБ`, SHA-256: `258C8097B764DAF38697F2AFDD554B8F79CE8474A2D37FB1178E7EEF256AA00D`) - портативная автономная сборка Windows x64 без установки.
- 📱 **`STORM_SWITCH_BOX_8.2.19.apk`** (`14,50 МБ`, SHA-256: `F62043C463AEC6C74408C3ADD481DFEC931216C3180D3A1C0796EA3EC13AF5B1`) - сборка для Android 8.0+ (`minSdk 26`, `arm64-v8a` и `x86_64`, подпись `CN=STORM SERTIFICATE`).
- 🛡️ **Контроль целостности**: Все бинарные файлы собраны из официального исходного кода, подписаны сертификатами проекта и проверены перед публикацией.

</details>
