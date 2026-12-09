> 💡 **Релиз 8.2.21** - *Синхронное обновление русских названий NACP во всех Control NCA (Base + Update), живое обновление раздела «Информация» и иконка очистки в контекстном меню задач*

---

## Русский

### 🚀 Ключевые исправления и улучшения (STORM SWITCH BOX 8.2.21)
- 🌟 **[Точное отображение поля «Название игры (Русское)» в «Информации» (`ControlEditorService.cs`, `CatalogScannerService.cs`, `MultiContentService.cs`)]**: При редактировании метаданных в `ControlEditorService.ApplyCustomMetadataAsync` теперь обновляются ВСЕ пары `Control NCA` + `Meta CNMT` целевой игры - как Base (`...000`), так и Update (`...800`), чтобы нетронутое обновление не перекрывало заданное название. В `CatalogScannerService.cs` включена регистрочувствительная проверка `Title[11]` (`StringComparison.Ordinal`), а одиночные `.nsz` с измененными метаданными патчатся напрямую через `FastPassthrough` без пересжатия `.ncz`.
- 🌟 **[Мгновенное сохранение на диск и автообновление раздела «Информация» (`TasksPage.xaml.cs`, `CatalogPage.xaml.cs`, `App.xaml.cs`)]**: При сохранении изменений в Студии метаданных NACP сразу вшивается в готовый контейнер (включая одиночный файл в выходной папке) и немедленно обновляет карточку игры во вкладке «Информация» через событие `CatalogFileUpdated`.
- 🌟 **[Иконка пункта очистки исходников в контекстном меню (`TasksPage.xaml`, `RuTrackerModDownloaderDialog.xaml`)]**: Добавлена иконка `FontIcon` к пункту «Удалять исходные файлы после успешной проверки контейнера» в контекстном меню задач и очереди RuTracker.

<details>

<summary><b>📋 Полный список изменений (нажмите, чтобы развернуть)</b></summary>

- 🔹 **[Services/ControlEditorService.cs]**: Общая регистрация `.tik` (`RegisterContainerTickets`); чтение пары Base/Update в `ExtractMetadataAsync`; патч всех Control NCA (`...000` и `...800`) + Meta CNMT за один проход в `ApplyCustomMetadataAsync`.
- 🔹 **[Services/CatalogScannerService.cs]**: Регистрочувствительная проверка кастомного `Title[11]` (`StringComparison.Ordinal`) для точного отображения заданного русского названия в «Информации».
- 🔹 **[Services/MultiContentService.cs]**: Поддержка `CustomMetadata` в `FastPassthrough` для одиночных `.nsz` без декомпрессии и повторного сжатия `.ncz`.
- 🔹 **[Views/TasksPage.xaml.cs & Views/CatalogPage.xaml.cs & App.xaml.cs]**: Немедленный патч единственного контейнера в выходной папке и живое обновление карточки в разделе «Информация» через `App.CatalogFileUpdated`.
- 🔹 **[Views/TasksPage.xaml & Views/Dialogs/RuTrackerModDownloaderDialog.xaml]**: Добавлена векторная иконка `FontIcon` для пункта «Удалять исходные файлы после успешной проверки контейнера».
- 🔹 **[Релиз 8.2.21]**: Обновлены версии Windows (`8.2.21`) и Android (`versionCode = 8221`, `versionName = "8.2.21"`).

</details>

---

<details>

<summary><b>🌐 English Changelog (click to expand)</b></summary>

### 🚀 Key Improvements & Fixes (STORM SWITCH BOX 8.2.21)

- 🔸 Updated `ControlEditorService.ApplyCustomMetadataAsync` to patch BOTH Base (`...000`) and Update (`...800`) Control NCAs and Meta CNMTs in a single container pass so unpatched update metadata no longer overrides edited Russian titles; updated `CatalogScannerService.cs` to compare `Title[11]` case-sensitively (`StringComparison.Ordinal`) and enabled in-place `FastPassthrough` NACP patching for single `.nsz` tasks (`MultiContentService.cs`).
- 🔸 Added immediate container patching when editing metadata for a task whose single source resides in the output directory (`TasksPage.xaml.cs`), live `App.CatalogFileUpdated` card refresh in Info (`CatalogPage.xaml.cs`), and added missing `FontIcon` glyphs to the delete-source-after-verify context menu items (`TasksPage.xaml`, `RuTrackerModDownloaderDialog.xaml`) (`8.2.21`, `versionCode = 8221`).

</details>

---

## English

- Patched both Base and Update Control NCAs so edited Russian titles (`Title[11]`) consistently apply and display in Info with live catalog refresh, plus added the missing icon to the delete-source context menu item (`8.2.21`, `versionCode = 8221`).

## Deutsch

- Basis- und Update-Control-NCAs werden nun gemeinsam gepatcht, damit benutzerdefinierte russische Spieletitel (`Title[11]`) zuverlassig in den Informationen erscheinen und sich live aktualisieren; fehlendes Kontextmenu-Symbol fur die Quelldateiloschung erganzt (`8.2.21`, `versionCode = 8221`).

## Français

- Mise a jour simultanee des Control NCA Base et Update afin que le titre russe saisi (`Title[11]`) s'affiche de facon fiable avec actualisation en direct dans Informations, et ajout de l'icone manquante dans le menu contextuel de suppression des sources (`8.2.21`, `versionCode = 8221`).

## 简体中文

- 同步修补游戏本体与更新的 Control NCA 及 Meta CNMT，确保自定义俄语名称（`Title[11]`）在“信息”页面准确实时显示，并补全右键菜单中“验证后删除源文件”选项的图标 (`8.2.21`, `versionCode = 8221`)。

## 한국어

- 게임 본편 및 업데이트 Control NCA를 함께 패치하여 설정한 러시아어 제목(`Title[11]`)이 정보 탭에 즉시 정확히 표시되도록 수정하고, 원본 삭제 컨텍스트 메뉴 아이콘을 추가했습니다 (`8.2.21`, `versionCode = 8221`).

## 日本語

- Base と Update の両方の Control NCA を同時にパッチすることで指定したロシア語タイトル（`Title[11]`）が「情報」タブへ即座に反映されるよう修正し、ソース削除メニュー項目のアイコンを追加しました (`8.2.21`, `versionCode = 8221`)。

## Español

- Parcheo conjunto de los Control NCA Base y Update para que el titulo ruso personalizado (`Title[11]`) se muestre con actualizacion en vivo en Informacion, y anadido el icono faltante en el menu contextual de eliminacion de origen (`8.2.21`, `versionCode = 8221`).

## Italiano

- Aggiornamento combinato dei Control NCA Base e Update per garantire la visualizzazione e il refresh immediato del titolo russo impostato (`Title[11]`) nella scheda Informazioni, oltre all'aggiunta dell'icona mancante nel menu contestuale (`8.2.21`, `versionCode = 8221`).

## Português

- Correcao para aplicar o titulo em russo (`Title[11]`) em ambos os Control NCAs Base e Update com atualizacao ao vivo na aba Informacoes, alem da adicao do icone ausente no menu de contexto (`8.2.21`, `versionCode = 8221`).

## हिन्दी

- बेस और अपडेट दोनों Control NCA को पैच कर दिया गया है ताकि सेट किया गया रूसी शीर्षक (`Title[11]`) Info टैब में तुरंत और सटीक दिखे, साथ ही कॉन्टेक्स्ट मेनू में अनुपस्थित आइकन भी जोड़ा गया (`8.2.21`, `versionCode = 8221`)।

---

<details>

<summary><b>📦 Файлы и вложения к релизу (нажмите, чтобы развернуть)</b></summary>

- 🖥️ **`STORM_SWITCH_BOX_8.2.21_Setup.exe`** (`220,01 МБ`, SHA-256: `837379B25F0CBB3137D241AEB74311527816FF285F45BB9158237F49622AB30E`) - официальный установщик для Windows 10/11 x64 с цифровой подписью `CN=STORM TEAM` (включает `.NET` runtime, сертификат `STORM_Certificate.cer` и все инструменты).
- 📦 **`STORM_SWITCH_BOX_8.2.21_win-x64.zip`** (`151,52 МБ`, SHA-256: `0C80DADDCB1B962F603CD2B3602AD0E49B7C997D6E20BA8E66CE17A7BB6D004E`) - портативная автономная сборка Windows x64 без установки.
- 📱 **`STORM_SWITCH_BOX_8.2.21.apk`** (`14,50 МБ`, SHA-256: `15DF8259793D0906F33C4038AD444612CF75227082AC96649321AD54CCDE7DA2`) - сборка для Android 8.0+ (`minSdk 26`, `arm64-v8a` и `x86_64`, подпись `CN=STORM SERTIFICATE`).
- 🛡️ **Контроль целостности**: Все бинарные файлы собраны из официального исходного кода, подписаны сертификатами проекта и проверены перед публикацией.

</details>
