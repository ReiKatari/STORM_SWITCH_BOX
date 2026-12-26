> 💡 **Релиз 10.5.1** - *Полное исправление панели инструментов при 1280px (3DS), нулевые предупреждения Android Gradle, усиленный подъём окна единственного экземпляра (Закон 68) и ускоренная сборка Windows/Android*

---

### 🚀 Ключевые изменения и улучшения

- 🌟 **Панель инструментов `1280x800` без обрезки (3DS)**: компактный блок `@media (max-width: 1380px)` перенесён ниже базовых правил `.toolbar`, убран лишний распор `.grow` на узких десктопных окнах, уточнены ширины селектов и поля `Поиск...` - при выбранной платформе `3DS` и видимой кнопке справки `(?)` все элементы целиком помещаются без горизонтального скролла и наложений.
- 🌟 **Android Gradle без предупреждений**: выполнена миграция `kotlinOptions` -> `kotlin.compilerOptions.jvmTarget`, добавлен флаг `android.suppressUnsupportedCompileSdk=36` в `gradle.properties` и удалён устаревший атрибут `package=` из `AndroidManifest.xml`.
- 🌟 **Подъём окна единственного экземпляра (Закон 68)**: в `instance.json` добавлен `pid`, повторный запуск вызывает `AllowSetForegroundWindow(pid)`, а событие открытия из трея гарантированно поднимает окно через `ShowWindow(SW_SHOW/SW_RESTORE)` + `SetForegroundWindow`.
- 🌟 **Ускоренный релизный конвейер**: `Build_Release.ps1` использует `cargo rustc -- -C opt-level=2 -C codegen-units=16` (зависимости остаются в кеше на `opt-level=3`, полная сборка Windows + 4 Android ABI проходит в разы быстрее).

<details>

<summary><b>📋 Полный список изменений (16 языков)</b></summary>

### Deutsch
- Werkzeugleiste bei `1280x800` (3DS): `@media (max-width: 1380px)` hinter die Basisregeln verschoben, Suchfeld wird nicht mehr abgeschnitten.
- 0 Android-Gradle-Warnungen: `kotlin.compilerOptions.jvmTarget`, `android.suppressUnsupportedCompileSdk=36`, entferntes `package=` im Manifest.
- Single-Instance-Wiederherstellung (Gesetz 68): `pid` in `instance.json`, `AllowSetForegroundWindow(pid)` sowie `ShowWindow(SW_SHOW/SW_RESTORE)` + `SetForegroundWindow`.
- Schnellerer Release-Build ueber `cargo rustc -- -C opt-level=2 -C codegen-units=16`.

### English
- Fixed `1280x800` 3DS toolbar clipping: moved `@media (max-width: 1380px)` below base `.toolbar` rules and tightened compact widths so `Search...` stays completely visible with zero overflow alongside the 3DS guide button.
- Cleared all 3 Android Gradle warnings: migrated `kotlinOptions` to `kotlin.compilerOptions.jvmTarget`, added `android.suppressUnsupportedCompileSdk=36`, and removed deprecated `package=` from `AndroidManifest.xml`.
- Hardened Law 68 single-instance wake: stores `pid` in `instance.json`, calls `AllowSetForegroundWindow(pid)` on secondary launch, and restores tray/minimized windows with `ShowWindow(SW_SHOW/SW_RESTORE)` + `SetForegroundWindow`.
- Accelerated `Build_Release.ps1` via `cargo rustc -- -C opt-level=2 -C codegen-units=16` while keeping all cached dependencies at `opt-level=3`.

### Español
- Corregido el recorte de la barra de herramientas en `1280x800` (3DS): `@media (max-width: 1380px)` movido debajo de `.toolbar`.
- 0 advertencias de Android Gradle: `kotlin.compilerOptions.jvmTarget`, `android.suppressUnsupportedCompileSdk=36` y eliminacion de `package=` del manifiesto.
- Restauracion reforzada de instancia unica (Ley 68) con `pid`, `AllowSetForegroundWindow(pid)` y `ShowWindow(SW_SHOW/SW_RESTORE)` + `SetForegroundWindow`.
- Compilacion mas rapida en `Build_Release.ps1` con `cargo rustc -- -C opt-level=2 -C codegen-units=16`.

### Français
- Barre d'outils `1280x800` (3DS) corrigee : `@media (max-width: 1380px)` deplace sous `.toolbar` pour garder le champ de recherche entierement visible.
- 0 avertissement Android Gradle : `kotlin.compilerOptions.jvmTarget`, `android.suppressUnsupportedCompileSdk=36`, retrait de `package=` du manifeste.
- Reveil robuste de l'instance unique (Loi 68) avec `pid`, `AllowSetForegroundWindow(pid)` et `ShowWindow(SW_SHOW/SW_RESTORE)` + `SetForegroundWindow`.
- Pipeline accelere via `cargo rustc -- -C opt-level=2 -C codegen-units=16`.

### Italiano
- Risolto il taglio della toolbar a `1280x800` (3DS): `@media (max-width: 1380px)` spostato sotto le regole `.toolbar`.
- 0 avvisi Android Gradle: `kotlin.compilerOptions.jvmTarget`, `android.suppressUnsupportedCompileSdk=36`, rimosso `package=` dal manifest.
- Ripristino istanza singola rafforzato (Legge 68) con `pid`, `AllowSetForegroundWindow(pid)` e `ShowWindow(SW_SHOW/SW_RESTORE)` + `SetForegroundWindow`.
- Build release piu veloce tramite `cargo rustc -- -C opt-level=2 -C codegen-units=16`.

### Português (Brasil)
- Corrigido corte na barra `1280x800` (3DS): `@media (max-width: 1380px)` movido apos as regras `.toolbar`.
- 0 avisos no Android Gradle: `kotlin.compilerOptions.jvmTarget`, `android.suppressUnsupportedCompileSdk=36` e remocao de `package=` do manifesto.
- Restauracao de instancia unica reforcada (Lei 68) com `pid`, `AllowSetForegroundWindow(pid)` e `ShowWindow(SW_SHOW/SW_RESTORE)` + `SetForegroundWindow`.
- Build acelerado com `cargo rustc -- -C opt-level=2 -C codegen-units=16`.

### Tiếng Việt
- Sua loi cat thanh cong cu `1280x800` (3DS): dua `@media (max-width: 1380px)` xuong sau `.toolbar`.
- Xoa sach 3 canh bao Android Gradle: `kotlin.compilerOptions.jvmTarget`, `android.suppressUnsupportedCompileSdk=36`, xoa `package=` khoi manifest.
- Tang cuong khoi phuc cua so don phien ban (Luat 68) voi `pid`, `AllowSetForegroundWindow(pid)` va `ShowWindow(SW_SHOW/SW_RESTORE)` + `SetForegroundWindow`.
- Tang toc build qua `cargo rustc -- -C opt-level=2 -C codegen-units=16`.

### Беларуская
- Выпраўлена абрэзка панэлі інструментаў на `1280x800` (3DS): `@media (max-width: 1380px)` перанесены ніжэй базавых правілаў `.toolbar`.
- Выдалены ўсе 3 папярэджанні Android Gradle: `kotlin.compilerOptions.jvmTarget`, `android.suppressUnsupportedCompileSdk=36`, прыбраны `package=` з маніфеста.
- Узмоцнены ўздым акна адзінага экзэмпляра (Закон 68): `pid` у `instance.json`, `AllowSetForegroundWindow(pid)`, `ShowWindow(SW_SHOW/SW_RESTORE)` + `SetForegroundWindow`.
- Паскораная зборка праз `cargo rustc -- -C opt-level=2 -C codegen-units=16`.

### Українська
- Виправлено обрізання панелі інструментів на `1280x800` (3DS): `@media (max-width: 1380px)` перенесено нижче базових правил `.toolbar`.
- Прибрано всі 3 попередження Android Gradle: `kotlin.compilerOptions.jvmTarget`, `android.suppressUnsupportedCompileSdk=36`, видалено `package=` з маніфесту.
- Посилено підйом вікна єдиного екземпляра (Закон 68): `pid` в `instance.json`, `AllowSetForegroundWindow(pid)`, `ShowWindow(SW_SHOW/SW_RESTORE)` + `SetForegroundWindow`.
- Прискорена збірка через `cargo rustc -- -C opt-level=2 -C codegen-units=16`.

### اردو
- `1280x800` (3DS) ٹول بار کٹنے کا مسئلہ حل کیا گیا: `@media (max-width: 1380px)` کو بنیادی `.toolbar` قواعد کے بعد رکھا گیا۔
- Android Gradle کی تینوں وارننگز ختم: `kotlin.compilerOptions.jvmTarget`، `android.suppressUnsupportedCompileSdk=36` اور `package=` ہٹایا گیا۔
- سنگل انسٹینس ونڈو بحالی (قانون 68) مضبوط کی گئی: `pid`، `AllowSetForegroundWindow(pid)` اور `ShowWindow(SW_SHOW/SW_RESTORE)` + `SetForegroundWindow`۔
- `cargo rustc -- -C opt-level=2 -C codegen-units=16` کے ذریعے تیز بلڈ۔

### العربية
- اصلاح اقتصاص شريط الادوات عند `1280x800` (3DS) بنقل `@media (max-width: 1380px)` بعد قواعد `.toolbar`.
- ازالة جميع تحذيرات Android Gradle الثلاثة: `kotlin.compilerOptions.jvmTarget` و`android.suppressUnsupportedCompileSdk=36` وحذف `package=` من المانيفست.
- تقوية استعادة نافذة المثيل الواحد (القانون 68) عبر `pid` و`AllowSetForegroundWindow(pid)` و`ShowWindow(SW_SHOW/SW_RESTORE)` + `SetForegroundWindow`.
- تسريع البناء عبر `cargo rustc -- -C opt-level=2 -C codegen-units=16`.

### हिन्दी
- `1280x800` (3DS) टूलबार क्लिपिंग ठीक की गई: `@media (max-width: 1380px)` को `.toolbar` के आधार नियमों के नीचे रखा गया।
- Android Gradle की सभी 3 चेतावनियां हटाई गईं: `kotlin.compilerOptions.jvmTarget`, `android.suppressUnsupportedCompileSdk=36`, और मेनिफ़ेस्ट से `package=` हटाया गया।
- सिंगल-इंस्टेंस विंडो पुनर्स्थापना (कानून 68) मजबूत: `pid`, `AllowSetForegroundWindow(pid)` और `ShowWindow(SW_SHOW/SW_RESTORE)` + `SetForegroundWindow`।
- `cargo rustc -- -C opt-level=2 -C codegen-units=16` से तेज़ बिल्ड।

### বাংলা
- `1280x800` (3DS) টুলবার ক্লিপিং ঠিক করা হয়েছে: `@media (max-width: 1380px)` নিয়মটি `.toolbar`-এর পরে সরানো হয়েছে।
- Android Gradle-এর 3টি সতর্কবার্তাই সরানো হয়েছে: `kotlin.compilerOptions.jvmTarget`, `android.suppressUnsupportedCompileSdk=36`, এবং ম্যানিফেস্ট থেকে `package=` বাদ দেওয়া হয়েছে।
- সিঙ্গল-ইনস্ট্যান্স উইন্ডো পুনরুদ্ধার (আইন 68) শক্তিশালী করা হয়েছে (`pid`, `AllowSetForegroundWindow(pid)`, `ShowWindow(SW_SHOW/SW_RESTORE)` + `SetForegroundWindow`)।
- `cargo rustc -- -C opt-level=2 -C codegen-units=16` দিয়ে দ্রুত বিল্ড।

### 日本語
- `1280x800`（3DS）のツールバー見切れ修正：`@media (max-width: 1380px)`を`.toolbar`基本ルールより後へ移動し、検索欄が完全に表示されるように調整。
- Android Gradle警告3件を解消：`kotlin.compilerOptions.jvmTarget`移行、`android.suppressUnsupportedCompileSdk=36`追加、`AndroidManifest.xml`の`package=`削除。
- 単一インスタンス復帰（法則68）強化：`instance.json`への`pid`保存、`AllowSetForegroundWindow(pid)`、`ShowWindow(SW_SHOW/SW_RESTORE)` + `SetForegroundWindow`。
- `cargo rustc -- -C opt-level=2 -C codegen-units=16`でリリースビルドを高速化。

### 简体中文
- 修复 `1280x800`（3DS）工具栏右侧裁剪问题：将 `@media (max-width: 1380px)` 移至 `.toolbar` 基础规则之后，确保搜索框完整显示且无溢出。
- 清除全部 3 条 Android Gradle 警告：迁移至 `kotlin.compilerOptions.jvmTarget`，添加 `android.suppressUnsupportedCompileSdk=36`，移除 `AndroidManifest.xml` 中的 `package=`。
- 强化单实例窗口唤醒（法则 68）：`instance.json` 记录 `pid`，二次启动调用 `AllowSetForegroundWindow(pid)`，并通过 `ShowWindow(SW_SHOW/SW_RESTORE)` + `SetForegroundWindow` 恢复窗口。
- `Build_Release.ps1` 切换为 `cargo rustc -- -C opt-level=2 -C codegen-units=16` 加速编译。

</details>

<details>

<summary><b>🌐 English Changelog (click to expand)</b></summary>

- 🔸 Fixed `1280x800` 3DS toolbar clipping by moving `@media (max-width: 1380px)` below base `.toolbar` rules and hiding `.grow` on narrow desktop viewports so `Search...` stays completely visible with zero overflow alongside the 3DS guide button.
- 🔸 Cleared all 3 Android Gradle warnings: migrated `kotlinOptions` to `kotlin.compilerOptions.jvmTarget`, added `android.suppressUnsupportedCompileSdk=36`, and removed deprecated `package=` from `AndroidManifest.xml`.
- 🔸 Hardened Law 68 single-instance wake: writes `pid` to `instance.json`, calls `AllowSetForegroundWindow(pid)` on secondary launch, and restores tray/minimized windows via `ShowWindow(SW_SHOW/SW_RESTORE)` + `SetForegroundWindow`.
- 🔸 Accelerated `Build_Release.ps1` via `cargo rustc -- -C opt-level=2 -C codegen-units=16` while preserving cached dependencies at `opt-level=3`.

</details>

<details>

<summary><b>📦 Файлы и вложения к релизу (нажмите, чтобы развернуть)</b></summary>

- 📁 **Прикреплённые файлы**: Исполняемые файлы, инсталляторы и архивы доступны в секции **Assets** ниже.
- 🛡️ **Контроль целостности**: Все бинарные файлы собраны из официального исходного кода и проверены перед публикацией.
- 💻 **Установка**: Скачайте соответствующий архив/инсталлятор из списка Assets и следуйте стандартным инструкциям.

</details>
