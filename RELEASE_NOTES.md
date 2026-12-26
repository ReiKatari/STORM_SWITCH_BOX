> 💡 **Релиз 10.7.0** - *Большое обновление безопасности, надежности и оптимизации по результатам аудита Консилиума 36 специалистов STORM SWITCH BOX (9 подразделений): fail-closed криптография Switch/3DS и формат IPS32, защищенное автообновление (SHA-256 + Modern/Legacy APK), Android Keystore AES-GCM и оптимизация батареи/IME, исправление StormInstaller, встроенные шрифты `.woff2`, Win32-буфер обмена и трей, CI и Playwright E2E*

---

### 🚀 Ключевые изменения и улучшения

- 🌟 **Ядро Switch 1/2 и 3DS (fail-closed криптография и патчинг)**: убраны тихие откаты ключей в `hacpack`, `ncz` и 3DS `decrypt_ncch_in_place` (раздельное дешифрование ExeFS `key0`/`key1` и пересчет TMD SHA-256); добавлен формат **IPS32** с автоматической LZ4-распаковкой и пересчетом SHA-256 NSO0; потоковый `StorageReader` для solid NCZ, защита от traversal и `checked_add` в NUP/Z3DS/BCCI, прямое встраивание `.zcci`/`.zcxi`/`.zcia` в смарт-бандлы, а также Lanczos3 256->48px бейджи и сохранение слотов JP/EU в 3DS SMDH.
- 🌟 **Безопасность, автообновление и очередь задач**: fail-closed проверка SHA-256 и привязка `download_update` к серверному `last_update` (закрыт path traversal); выбор `Modern` vs `Legacy` APK по ABI на Android; SSRF-валидация внешних HTTPS-ссылок; глобальный `Semaphore` конкурентности задач, RAII-очистка `.tmp`, безопасный `.bak`-свап в аудиторе и определение `cnmt.version` для `SupersededUpdate`; атомарная запись `MoveFileExW` на Windows и сброс зависших `running`-задач при старте.
- 🌟 **Сеть, RuTracker и отправка на консоль**: регистронезависимый Unicode-поиск и токен-матчинг по кириллице в RuTracker; разделение пустого HTTP 200 и сетевых ошибок; определение имен облачных файлов по `Content-Disposition` и отсечение HTML-страниц; RFC 9110 suffix-range (`bytes=-N`), таймауты FTP, надежная проверка `dbi_usb_install_batch` и единый прогресс-бар копирования вместо JSON-тостов.
- 🌟 **UI/UX, Windows Desktop и Android**: подключены все 11 встроенных `.woff2` шрифтов и динамический цвет частиц `--accent-rgb`; исправлены ID `#selTargetFmt`/`#selPlatform` при Desktop Drag-and-Drop; добавлены `aria-label`, `:focus-visible`, `prefers-reduced-motion`, `PointerEvent`-ресайзеры, touch-меню строк и очистка `?token=`; на Windows заменен `cmd /C clip` на нативный Win32 `CF_UNICODETEXT`, вынесено сохранение геометрии окна из GUI-потока и гарантировано удаление иконки трея; на Android добавлено шифрование секретов через Android Keystore AES-GCM, устранен split-brain `activeDataDir()`, внедрен событийный `StormBackgroundService` без холостого WakeLock, проброшены insets клавиатуры/вырезов и синхронизация восстановленных раздач.
- 🌟 **StormInstaller, Build/CI/E2E и лицензии**: исправлен ключ деинсталляции (`STORM SWITCH BOX` / `STORM_SWITCH_BOX` вместо `STORM CONNECT`) и блокировка обеих кнопок на 100%; усилен `Build_Release.ps1` (сверка версий, обязательный `cargo test`, `signtool verify /pa`, `apksigner verify`, `SHA256SUMS.txt`); добавлены `.github/workflows/ci.yml`, `tests/e2e_smoke.py`, `THIRD_PARTY_NOTICES.md` и `SECURITY.md`.

<details>

<summary><b>📋 Полный список изменений (16 языков)</b></summary>

### Deutsch
- StormInstaller auf `10.7.0` aktualisiert: Deinstallationsschluessel auf `STORM SWITCH BOX` korrigiert und beide Schaltflaechen bei 100% gesperrt.
- `Build_Release.ps1` mit Versionsabgleich, Rust-Test-Gate vor dem Build, NDK/JDK-Erkennung, `THIRD_PARTY_NOTICES.md`, `signtool`/`apksigner`-Pruefung und `SHA256SUMS.txt` gehaertet.
- Permanente CI (`.github/workflows/ci.yml`), Playwright-E2E (`tests/e2e_smoke.py`) sowie `THIRD_PARTY_NOTICES.md` und `SECURITY.md` hinzugefuegt.

### English
- Fixed StormInstaller (`10.7.0`) uninstall registry lookup (`STORM SWITCH BOX` / `STORM_SWITCH_BOX`) and 100% completion button locking (`btnInstall` + `btnCancel`).
- Hardened `Build_Release.ps1` with single-source `Cargo.toml` version-sync checks, mandatory pre-build `cargo test` gate, NDK/JDK auto-detection, `THIRD_PARTY_NOTICES.md` packaging, fail-closed `signtool`/`apksigner` verification, and `Files/SHA256SUMS.txt` generation.
- Added GitHub Actions CI (`.github/workflows/ci.yml`), permanent headless Playwright E2E smoke suite (`tests/e2e_smoke.py`), `THIRD_PARTY_NOTICES.md`, and `SECURITY.md`.

### Español
- Corregido StormInstaller (`10.7.0`): claves de desinstalacion `STORM SWITCH BOX` y bloqueo de ambos botones al 100%.
- Reforzado `Build_Release.ps1` con verificacion de version desde `Cargo.toml`, pruebas Rust previas a la compilacion, autodeteccion de NDK/JDK, `THIRD_PARTY_NOTICES.md`, verificacion de firmas y `SHA256SUMS.txt`.
- Anadidos CI permanente (`.github/workflows/ci.yml`), pruebas E2E con Playwright (`tests/e2e_smoke.py`), `THIRD_PARTY_NOTICES.md` y `SECURITY.md`.

### Français
- Correction de StormInstaller (`10.7.0`) : cles de desinstallation `STORM SWITCH BOX` et verrouillage des deux boutons a 100%.
- Durcissement de `Build_Release.ps1` : synchronisation de version depuis `Cargo.toml`, tests Rust obligatoires avant build, detection NDK/JDK, inclusion de `THIRD_PARTY_NOTICES.md`, verification `signtool`/`apksigner` et `SHA256SUMS.txt`.
- Ajout du workflow CI (`.github/workflows/ci.yml`), des tests E2E Playwright (`tests/e2e_smoke.py`), de `THIRD_PARTY_NOTICES.md` et de `SECURITY.md`.

### Italiano
- Aggiornato StormInstaller (`10.7.0`): chiavi di disinstallazione `STORM SWITCH BOX` e blocco di entrambi i pulsanti al 100%.
- Rafforzato `Build_Release.ps1` con controllo versione da `Cargo.toml`, test Rust pre-build, rilevamento NDK/JDK, `THIRD_PARTY_NOTICES.md`, verifica firme e `SHA256SUMS.txt`.
- Aggiunti CI (`.github/workflows/ci.yml`), suite E2E Playwright (`tests/e2e_smoke.py`), `THIRD_PARTY_NOTICES.md` e `SECURITY.md`.

### Português (Brasil)
- Corrigido StormInstaller (`10.7.0`): chaves de desinstalacao `STORM SWITCH BOX` e bloqueio de ambos os botoes em 100%.
- Endurecido `Build_Release.ps1` com sincronizacao de versao via `Cargo.toml`, gate de testes Rust, deteccao automatica de NDK/JDK, `THIRD_PARTY_NOTICES.md`, verificacao `signtool`/`apksigner` e `SHA256SUMS.txt`.
- Adicionados CI permanente (`.github/workflows/ci.yml`), testes E2E Playwright (`tests/e2e_smoke.py`), `THIRD_PARTY_NOTICES.md` e `SECURITY.md`.

### Tiếng Việt
- Sua loi StormInstaller (`10.7.0`): khoa go cai dat `STORM SWITCH BOX` va khoa ca hai nut khi dat 100%.
- Cung co `Build_Release.ps1` voi kiem tra dong bo phien ban tu `Cargo.toml`, cong kiem thu Rust truoc khi build, tu dong nhan dien NDK/JDK, dong goi `THIRD_PARTY_NOTICES.md`, xac minh chu ky va `SHA256SUMS.txt`.
- Them CI (`.github/workflows/ci.yml`), bo kiem thu E2E Playwright (`tests/e2e_smoke.py`), `THIRD_PARTY_NOTICES.md` va `SECURITY.md`.

### Беларуская
- Выпраўлены StormInstaller (`10.7.0`): ключы выдалення `STORM SWITCH BOX` і блакіроўка абедзвюх кнопак пры 100% завяршэнні.
- Узмоцнены `Build_Release.ps1`: праверка сінхранізацыі версіі з `Cargo.toml`, абавязковыя тэсты Rust перад зборкай, аўтапошук NDK/JDK, уключэнне `THIRD_PARTY_NOTICES.md`, праверка подпісаў і `SHA256SUMS.txt`.
- Дададзены пастаянны CI (`.github/workflows/ci.yml`), Playwright E2E-набор (`tests/e2e_smoke.py`), `THIRD_PARTY_NOTICES.md` і `SECURITY.md`.

### Русский
- Исправлены ключи деинсталляции (`STORM SWITCH BOX` / `STORM_SWITCH_BOX`) и блокировка кнопок при 100% в StormInstaller (`10.7.0`).
- Усилен `Build_Release.ps1`: сверка версии из `Cargo.toml`, предсборочный `cargo test`, автоопределение NDK/JDK, упаковка `THIRD_PARTY_NOTICES.md`, верификация подписей и `Files/SHA256SUMS.txt`.
- Добавлены CI (`.github/workflows/ci.yml`), E2E-тест Playwright (`tests/e2e_smoke.py`), `THIRD_PARTY_NOTICES.md` и `SECURITY.md`.

### Українська
- Виправлено StormInstaller (`10.7.0`): ключі видалення `STORM SWITCH BOX` і блокування обох кнопок на 100%.
- Посилено `Build_Release.ps1`: синхронізація версії з `Cargo.toml`, обов'язкові тести Rust перед збіркою, автовизначення NDK/JDK, додавання `THIRD_PARTY_NOTICES.md`, перевірка підписів і `SHA256SUMS.txt`.
- Додано CI (`.github/workflows/ci.yml`), Playwright E2E-тест (`tests/e2e_smoke.py`), `THIRD_PARTY_NOTICES.md` і `SECURITY.md`.

### اردو
- StormInstaller (`10.7.0`) میں `STORM SWITCH BOX` ان انسٹال کیز اور 100% تکمیل پر دونوں بٹنوں کی لاکنگ درست کی گئی۔
- `Build_Release.ps1` کو ورژن سنک، پری بلڈ Rust ٹیسٹس، NDK/JDK آٹو ڈیٹیکشن، `THIRD_PARTY_NOTICES.md`، دستخط تصدیق اور `SHA256SUMS.txt` کے ساتھ مضبوط بنایا گیا۔
- مستقل CI (`.github/workflows/ci.yml`)، Playwright E2E (`tests/e2e_smoke.py`)، `THIRD_PARTY_NOTICES.md` اور `SECURITY.md` شامل کیے گئے۔

### العربية
- اصلاح StormInstaller (`10.7.0`): مفاتيح ازالة التثبيت `STORM SWITCH BOX` وقفل كلا الزرين عند اكتمال 100%.
- تعزيز `Build_Release.ps1` بفحص تزامن الاصدار من `Cargo.toml`، واختبارات Rust قبل البناء، واكتشاف NDK/JDK تلقائيا، وتضمين `THIRD_PARTY_NOTICES.md`، والتحقق من التوقيعات، وانشاء `SHA256SUMS.txt`.
- اضافة CI (`.github/workflows/ci.yml`) واختبارات Playwright E2E (`tests/e2e_smoke.py`) و`THIRD_PARTY_NOTICES.md` و`SECURITY.md`.

### हिन्दी
- StormInstaller (`10.7.0`) में अनइंस्टॉल कुंजी `STORM SWITCH BOX` और 100% पर दोनों बटन लॉक करने की त्रुटि ठीक की गई।
- `Build_Release.ps1` को `Cargo.toml` वर्जन सिंक, प्री-बिल्ड Rust टेस्ट गेट, NDK/JDK ऑटो-डिटेक्शन, `THIRD_PARTY_NOTICES.md`, सिग्नेचर वेरिफिकेशन और `SHA256SUMS.txt` के साथ सुदृढ़ किया गया।
- स्थायी CI (`.github/workflows/ci.yml`), Playwright E2E (`tests/e2e_smoke.py`), `THIRD_PARTY_NOTICES.md` और `SECURITY.md` जोड़े गए।

### বাংলা
- StormInstaller (`10.7.0`)-এ `STORM SWITCH BOX` আনইনস্টল কী এবং ১০০% সম্পূর্ণতায় উভয় বোতাম লক করা ঠিক করা হয়েছে।
- `Build_Release.ps1`-এ `Cargo.toml` সংস্করণ যাচাই, প্রি-বিল্ড Rust টেস্ট গেট, NDK/JDK স্বয়ংক্রিয় শনাক্তকরণ, `THIRD_PARTY_NOTICES.md`, স্বাক্ষর যাচাই ও `SHA256SUMS.txt` যুক্ত করা হয়েছে।
- স্থায়ী CI (`.github/workflows/ci.yml`), Playwright E2E (`tests/e2e_smoke.py`), `THIRD_PARTY_NOTICES.md` ও `SECURITY.md` যোগ করা হয়েছে।

### 日本語
- StormInstaller (`10.7.0`) のアンインストールキー (`STORM SWITCH BOX`) と完了時 100% の両ボタン無効化を修正。
- `Build_Release.ps1` を強化: `Cargo.toml` とのバージョン同期検証、ビルド前 `cargo test` ゲート、NDK/JDK 自動検出、`THIRD_PARTY_NOTICES.md` 同梱、署名検証、`SHA256SUMS.txt` 生成。
- GitHub Actions CI (`.github/workflows/ci.yml`)、Playwright E2E テスト (`tests/e2e_smoke.py`)、`THIRD_PARTY_NOTICES.md`、`SECURITY.md` を追加。

### 简体中文
- 修复 StormInstaller (`10.7.0`) 卸载注册表键 (`STORM SWITCH BOX`) 及安装进度 100% 时双按钮锁定行为。
- 强化 `Build_Release.ps1`: 校验 `Cargo.toml` 版本同步、构建前强制执行 `cargo test` 门禁、自动检测 NDK/JDK、打包 `THIRD_PARTY_NOTICES.md`、签名强校验以及生成 `SHA256SUMS.txt`。
- 新增 GitHub Actions CI (`.github/workflows/ci.yml`)、Playwright E2E 测试套件 (`tests/e2e_smoke.py`)、`THIRD_PARTY_NOTICES.md` 与 `SECURITY.md`。

</details>

<details>

<summary><b>🌐 English Changelog (click to expand)</b></summary>

- 🔸 Fixed StormInstaller (`10.7.0`) `--uninstall` registry lookup to use `UninstallSubKey` (`STORM SWITCH BOX`) and `LegacyUninstallSubKey` (`STORM_SWITCH_BOX`), removed remaining `STORM CONNECT` strings, and locked both `btnInstall` and `btnCancel` at 100% completion with clean auto-close.
- 🔸 Hardened `Build_Release.ps1`: enforces single-source version from `Cargo.toml` across `android/app/build.gradle.kts`, `ui/app.js`, `StormInstaller.csproj`, `Program.cs`, and `app.manifest`, runs mandatory `cargo test --lib` and `cargo test --bin StormSwitchBox` pre-build gate (with `-SkipTests` override), auto-detects Android NDK and JDK 21, bundles `THIRD_PARTY_NOTICES.md` inside `Payload.zip` and `Portable.zip`, enforces `signtool verify /pa` and `apksigner verify --print-certs`, and generates `Files/SHA256SUMS.txt`.
- 🔸 Added `.github/workflows/ci.yml`, permanent silent-background Playwright E2E suite `tests/e2e_smoke.py`, `THIRD_PARTY_NOTICES.md`, `SECURITY.md`, and `WORK/` in `.gitignore`.

</details>

<details>

<summary><b>📦 Файлы и вложения к релизу (нажмите, чтобы развернуть)</b></summary>

- 📁 **Прикреплённые файлы**: Исполняемые файлы, инсталляторы и архивы (`STORM_SWITCH_BOX_10.7.0_Setup.exe`, `STORM_SWITCH_BOX_10.7.0_Portable.zip`, `STORM_SWITCH_BOX_10.7.0.apk`, `STORM_SWITCH_BOX_10.7.0_LEGACY.apk`, `SHA256SUMS.txt`) доступны в секции **Assets** ниже.
- 🛡️ **Контроль целостности (SHA-256)**: Все бинарные файлы собраны из официального исходного кода и проверены перед публикацией.

| Файл | SHA-256 |
| ---- | ------- |
| `STORM_SWITCH_BOX_10.7.0_Setup.exe` | `B52E8BB84813D7F6C9A41FCF6907781945947F7ED7A26F6405405045BD96AAB8` |
| `STORM_SWITCH_BOX_10.7.0_Portable.zip` | `0E87D54FA5E703E2313A3CAC71722F4FAE8D3261619955FA57A9528DA94D580C` |
| `STORM_SWITCH_BOX_10.7.0.apk` | `5716415A32537DBF33127F917BD7105BF186F057C38969863C7A41F1B3286CA6` |
| `STORM_SWITCH_BOX_10.7.0_LEGACY.apk` | `A3A5C2E4BA21D9307B928B26BDC8491482EC17C2898597E7539B1ECBC7DE8604` |

- 💻 **Установка**: Скачайте соответствующий архив/инсталлятор из списка Assets, сверьте контрольную сумму по `SHA256SUMS.txt` и следуйте стандартным инструкциям.

</details>
