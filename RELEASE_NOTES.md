## Русский

> 💡 **Релиз 8.2.14** - *Защита от смешивания обновлений разных игр, сохранение оригинального Control NCA, точный тег DLC и распознавание FTP-дампов Nintendo Switch 2*

---

### 🚀 Ключевые изменения и улучшения
- 🌟 **[Защита от чужих обновлений (`MultiContentService.cs`, `HardPatchEngine.cs`, `RuTrackerModDownloaderDialog.xaml.cs`)]**: Обновление другой игры или самостоятельного дополнения (например, Torna `0100C9F009F7A800` в слоте Xenoblade Chronicles 2 `0100E95004038000`) больше никогда не вшивается в чужую базу. Такие файлы отсеиваются по Base TitleID с предупреждением `TitleID Guard`, а при добавлении с ПК попадают в список без галочки и с окном-подсказкой. Это устраняет «обрезанные» вдвое и нерабочие сборки.
- 🌟 **[Проверка целостности HardPatch]**: Пересобранный файл проверяется на наличие Program, Control и Meta NCA с правильным TitleID и на минимальный размер. При любом отклонении выполняется автоматический откат к безопасному сшиванию.
- 🌟 **[Оригинальный Control NCA и «Студия NACP» (`ControlEditorService.cs`)]**: Если название, издатель, иконка или бейджи не менялись, Control NCA остаётся байт-в-байт оригинальным (полные названия, все языки, данные Switch 2 Edition `Acd_1/`), а нетронутые Block NSZ DLC переносятся без повторного сжатия. При ручном редактировании сохраняется вся RomFS Control (`Acd_1/`, редкие региональные иконки), у всех заполненных языков указывается издатель, повторный запуск редактора исключён.
- 🌟 **[Точный тег дополнений `+ND`]**: DLC со словом `Bonus` в названии (например, `Early Purchase Bonus Exploration Support Pack`) снова учитываются, итоговое имя получает правильный тег `(1G+1U+1D)`.
- 🌟 **[FTP-дампы Nintendo Switch 2 (`Switch2DumpCompilerService.cs`)]**: Папка дампа со структурой `base/` + `updates/<версия>/` и тегами `[RUS]`, `(1G+1U)` в названии распознаётся как одна игра. Папка версии обновления (например, `updates\327680`) больше не превращается в отдельную задачу, вложенные папки и файлы из дампа автоматически перенаправляются к его корню, а название очищается от тегов.

<details>

<summary><b>📋 Полный список изменений (нажмите, чтобы развернуть)</b></summary>

- 🔹 **[MultiContentService]**: `SelectMatchingPatchForBase` и `NormalizeSwitchBaseTid` до и после декомпрессии, `ValidateHardPatchedNspIntegrity`, порог размера `0.70` без обрезки языков, единичный вызов `ControlEditor`, учёт AddOnContent TitleID в `FormatOutputFileName`.
- 🔹 **[HardPatchEngine]**: Проверка совместимости явного и авто-подобранного обновления с базой, Control NCA принимается только с ожидаемым Base TitleID.
- 🔹 **[ControlEditorService]**: Полное извлечение RomFS Control NCA перед пересборкой, `PatchNacpBytes` с заполнением издателя, сохранение оригинальных иконок без кастомизации.
- 🔹 **[Окно RuTracker]**: `CustomMetadata` передаётся только при реальных правках в «Студии NACP», проверка TitleID при добавлении файлов с ПК, переводы новых сообщений на 10 языков.
- 🔹 **[Switch 2]**: Структурная проверка корня дампа до проверок по имени, исключение папок версий внутри `updates`, подъём к корню до 6 уровней, очистка `CleanGameTitle`.
- 🔹 **[Релиз 8.2.14]**: Windows `8.2.14`, Android `versionCode = 8214`, `versionName = "8.2.14"`, без Legacy APK.

</details>

<details>

<summary><b>🌐 English Changelog (click to expand)</b></summary>

- 🔸 Strict Base TitleID matching prevents an update of another game or standalone expansion (e.g. Torna in the Xenoblade Chronicles 2 slot) from being merged into the wrong base, plus HardPatch integrity validation with automatic rollback.
- 🔸 The original Control NCA is kept untouched unless metadata was actually edited; manual edits now preserve the full Control RomFS (`Acd_1/`, regional icons) and fill publishers for all populated languages; DLCs named with `Bonus` are counted as `+ND`; Nintendo Switch 2 FTP dumps with `[RUS]` tags and `updates/<version>` folders are recognized as a single game (`8.2.14`, `versionCode = 8214`).

</details>

## English

- Strict Base TitleID matching: updates of another game or standalone expansion (e.g. Torna in the Xenoblade Chronicles 2 slot) are never merged into the wrong base; files added from PC with a foreign TitleID are added unchecked with a warning. HardPatch output is validated (Program/Control/Meta NCA TitleID and size) with automatic rollback.
- The original Control NCA stays byte-identical unless metadata was edited (full titles, all languages, Switch 2 Edition `Acd_1/`), untouched Block NSZ DLCs pass through without recompression, DLCs with `Bonus` in the name are counted as `+ND`, and Nintendo Switch 2 FTP dumps (`base/` + `updates/<version>/`) with `[RUS]` tags are recognized as a single game (`8.2.14`, `versionCode = 8214`).

## Deutsch

- Strikter Abgleich der Basis-TitleID: Updates eines anderen Spiels oder einer eigenstandigen Erweiterung (z. B. Torna im Slot von Xenoblade Chronicles 2) werden nie mehr in die falsche Basis integriert; vom PC hinzugefugte fremde Dateien werden deaktiviert mit Warnung hinzugefugt. Das HardPatch-Ergebnis wird gepruft (TitleID und Grosse von Program/Control/Meta NCA) und bei Fehlern automatisch zuruckgesetzt.
- Der originale Control NCA bleibt unverandert, solange keine Metadaten bearbeitet wurden (inkl. Switch 2 Edition `Acd_1/`), unveranderte Block-NSZ-DLCs werden ohne Neukomprimierung ubernommen, DLCs mit `Bonus` im Namen zahlen als `+ND`, und Nintendo Switch 2 FTP-Dumps mit `[RUS]`-Tags werden als ein Spiel erkannt (`8.2.14`, `versionCode = 8214`).

## Español

- Comprobacion estricta del TitleID base: las actualizaciones de otro juego o expansion autonoma (por ejemplo, Torna en la ranura de Xenoblade Chronicles 2) ya no se integran en la base equivocada; los archivos ajenos anadidos desde el PC quedan sin marcar con aviso. El resultado de HardPatch se valida (TitleID y tamano de Program/Control/Meta NCA) con reversion automatica.
- El Control NCA original se conserva intacto si no se editaron los metadatos (incluido `Acd_1/` de Switch 2 Edition), los DLC Block NSZ sin cambios se copian sin recomprimir, los DLC con `Bonus` en el nombre cuentan como `+ND` y los volcados FTP de Nintendo Switch 2 con etiquetas `[RUS]` se reconocen como un solo juego (`8.2.14`, `versionCode = 8214`).

## Français

- Verification stricte du TitleID de base : les mises a jour d'un autre jeu ou d'une extension autonome (par exemple Torna dans l'emplacement de Xenoblade Chronicles 2) ne sont plus integrees a la mauvaise base ; les fichiers etrangers ajoutes depuis le PC sont ajoutes decoches avec un avertissement. Le resultat HardPatch est verifie (TitleID et taille des NCA Program/Control/Meta) avec retour automatique.
- Le Control NCA d'origine reste intact sans modification des metadonnees (y compris `Acd_1/` de Switch 2 Edition), les DLC Block NSZ inchanges sont copies sans recompression, les DLC contenant `Bonus` comptent comme `+ND`, et les dumps FTP Nintendo Switch 2 avec les etiquettes `[RUS]` sont reconnus comme un seul jeu (`8.2.14`, `versionCode = 8214`).

## Bahasa Indonesia

- Pencocokan Base TitleID yang ketat: pembaruan dari game lain atau ekspansi mandiri (misalnya Torna di slot Xenoblade Chronicles 2) tidak lagi digabungkan ke base yang salah; file asing yang ditambahkan dari PC masuk tanpa centang dengan peringatan. Hasil HardPatch divalidasi (TitleID dan ukuran NCA Program/Control/Meta) dengan pemulihan otomatis.
- Control NCA asli tetap utuh jika metadata tidak diubah (termasuk `Acd_1/` Switch 2 Edition), DLC Block NSZ yang tidak diubah disalin tanpa kompresi ulang, DLC dengan kata `Bonus` dihitung sebagai `+ND`, dan dump FTP Nintendo Switch 2 dengan tag `[RUS]` dikenali sebagai satu game (`8.2.14`, `versionCode = 8214`).

## Italiano

- Verifica rigorosa del TitleID base: gli aggiornamenti di un altro gioco o di un'espansione autonoma (ad esempio Torna nello slot di Xenoblade Chronicles 2) non vengono piu integrati nella base sbagliata; i file estranei aggiunti dal PC vengono aggiunti deselezionati con un avviso. Il risultato HardPatch viene verificato (TitleID e dimensione degli NCA Program/Control/Meta) con ripristino automatico.
- Il Control NCA originale resta invariato se i metadati non sono stati modificati (incluso `Acd_1/` di Switch 2 Edition), i DLC Block NSZ non modificati vengono copiati senza ricompressione, i DLC con `Bonus` nel nome contano come `+ND` e i dump FTP di Nintendo Switch 2 con tag `[RUS]` vengono riconosciuti come un unico gioco (`8.2.14`, `versionCode = 8214`).

## 日本語

- ベース TitleID の厳密な照合: 別のゲームや単独拡張版のアップデート（例: Xenoblade Chronicles 2 のスロットに入れた Torna）が誤ったベースに統合されることはなくなりました。PC から追加した別タイトルのファイルはチェックなしで追加され、警告が表示されます。HardPatch の結果は Program/Control/Meta NCA の TitleID とサイズで検証され、問題があれば自動的に元に戻されます。
- メタデータを編集しない限り元の Control NCA はそのまま保持され（Switch 2 Edition の `Acd_1/` を含む）、未変更の Block NSZ DLC は再圧縮なしでコピーされます。名前に `Bonus` を含む DLC も `+ND` として数えられ、`[RUS]` タグ付きの Nintendo Switch 2 FTP ダンプは 1 つのゲームとして認識されます (`8.2.14`, `versionCode = 8214`)。

## Português

- Verificacao rigorosa do TitleID base: atualizacoes de outro jogo ou expansao autonoma (por exemplo, Torna no slot de Xenoblade Chronicles 2) nao sao mais mescladas na base errada; arquivos estranhos adicionados do PC entram desmarcados com aviso. O resultado do HardPatch e validado (TitleID e tamanho dos NCA Program/Control/Meta) com reversao automatica.
- O Control NCA original permanece intacto se os metadados nao forem editados (incluindo `Acd_1/` da Switch 2 Edition), DLCs Block NSZ inalterados sao copiados sem recompressao, DLCs com `Bonus` no nome contam como `+ND` e dumps FTP do Nintendo Switch 2 com tags `[RUS]` sao reconhecidos como um unico jogo (`8.2.14`, `versionCode = 8214`).

## 简体中文

- 严格匹配基础 TitleID：其他游戏或独立扩展内容的更新（例如放入 Xenoblade Chronicles 2 槽位的 Torna）不会再被合并到错误的基础游戏中；从电脑添加的其他 TitleID 文件会以未勾选状态加入并显示警告。HardPatch 结果会校验 Program/Control/Meta NCA 的 TitleID 与大小，异常时自动回退。
- 未编辑元数据时保留原始 Control NCA（包括 Switch 2 Edition 的 `Acd_1/`），未改动的 Block NSZ DLC 直接复制无需重新压缩，名称含 `Bonus` 的 DLC 也会计入 `+ND`，带 `[RUS]` 标签的 Nintendo Switch 2 FTP 转储会被识别为单个游戏 (`8.2.14`, `versionCode = 8214`)。

<details>

<summary><b>📦 Файлы и вложения к релизу (нажмите, чтобы развернуть)</b></summary>

- 🖥️ **`STORM_SWITCH_BOX_8.2.14_Setup.exe`** (`219,90 МБ`, SHA-256: `8082F925D33B35A11DE21939AC351EA904F32DD2D8DFF609CCB76BF3483B16F2`) - официальный установщик для Windows 10/11 x64 с цифровой подписью `CN=STORM TEAM` (включает `.NET` runtime, сертификат `STORM_Certificate.cer` и все инструменты).
- 📦 **`STORM_SWITCH_BOX_8.2.14_win-x64.zip`** (`151,46 МБ`, SHA-256: `50E479237DDB2EC93D32382AA53F479423801A532EEC6E6B15C28FEA118E0679`) - портативная автономная сборка Windows x64 без установки.
- 📱 **`STORM_SWITCH_BOX_8.2.14.apk`** (`14,48 МБ`, SHA-256: `82611E80D7E941A9B9CAB5AF7E0B4770A8D646EFFC6DF29B52A2BB53B9415056`) - сборка для Android 8.0+ (`minSdk 26`, `arm64-v8a` и `x86_64`, подпись `CN=STORM SERTIFICATE`).
- 🛡️ **Контроль целостности**: Все бинарные файлы собраны из официального исходного кода, подписаны сертификатами проекта и проверены перед публикацией.

</details>
