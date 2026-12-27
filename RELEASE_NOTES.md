> 💡 **Релиз 10.8.0** - *Внедрение единой дизайн-системы STORM HYPER VELVET 2.0.0 и полный аудит 45 специалистов STORM TEAM v7.0: 0 расхождений `audit-design --strict`, 11 темных и 11 светлых токенов цветных иконок Law 61, синхронизация `ecosystem_profile.json`, 100% 16-язычный паритет (`ar`/`ur`/`hi`/`bn`), fail-closed шифрование секретов, защита редиректов от SSRF, CRC32-валидация BPS, лимиты NCZ, Low-RAM и API 23-29 на Android, обновленный StormInstaller и `PRIVACY.md`*

---

### 🚀 Ключевые изменения и улучшения

- 🌟 **Дизайн-система STORM HYPER VELVET 2.0.0 (0 расхождений `audit-design --strict`)**: все 9 тем, 13 гармоничных акцентных кнопок (`#ffffff`, WCAG AA >= 4.5:1), 11 темных и 11 светлых (`STORM DAY`) токенов цветных иконок `--ico-*` (Закон 61), тонкая 1px огранка полей без бликов, жирные заголовки полей/столбцов (`.hv-field-label`), `HYPER COMPACT PRO`, 3-строчная равномерная сетка плиток `storm_uniform_icon_grid.js`, живой предпросмотр `#appearancePreview`, пункт языка `Авто (ОС)` и двусторонняя синхронизация `%APPDATA%\STORM\ecosystem_profile.json` без секретов.
- 🌟 **100% 16-язычная локализация и доступность UI**: переведены все остаточные заглушки в `ar`, `ur`, `hi` и `bn`, локализован калькулятор сжатия в Инструкции, убраны сокращения в колонках таблицы, актуализированы упоминания `11` офлайн-шрифтов; добавлены WAI-ARIA `role="dialog"`, Focus Trap и стрелочная навигация в `#stormSelectPortal`, а также DPR-рендеринг Canvas с уважением `prefers-reduced-motion` и `low-ram`.
- 🌟 **Безопасность ядра Rust, целостность контейнеров и Win32**: fail-closed `protect_secret` на Windows и Android; SSRF-валидация всех редиректов в загрузчике обложек (лимит 16 MiB) и автообновлении; безопасный запуск `7z.exe` строго из каталога приложения с `--` и удалением симлинков; проверка 12-байтовых CRC32 в BPS-патчах, проверка PE/ELF и атомарная запись в `patch_emulator_exe`, защита всех `input_paths` через `same_disk_path`, ограничения заголовков `NCZSECTN`/`NCZBLOCK`, отказоустойчивость зеркал RuTracker на 403/503/Cloudflare, динамический DPI, проверка мультимонитора `MonitorFromPoint`, сбалансированный `CoUninitialize` и `TBPF_ERROR`/`TBPF_PAUSED`.
- 🌟 **Android Modern & Legacy (`10.8.0`)**: разрешения хранилища API 23-29 (`onRequestPermissionsResult`), фоновая инициализация в `ioExecutor`, `onNewIntent`, освобождение WebView в `onDestroy()`, режим `low-ram` + `onTrimMemory`, проверка свободного места `StatFs` (+64 MiB), fail-closed `AndroidSecretStore` и `MODE_PRIVATE` `SharedPreferences` для API 21-22.
- 🌟 **StormInstaller, Build/CI/E2E и документация**: гармоничные `#ffffff` кнопки, синхронизация `ecosystem_profile.json`, очистка `*.old_storm`, проверка WebView2 и `<Deterministic>true</Deterministic>` в StormInstaller; добавлены `PRIVACY.md`, `zstd-sys` в `THIRD_PARTY_NOTICES.md`, проверки `STORM HYPER VELVET 2.0.0` в `tests/e2e_smoke.py`, `audit-design --strict` и `ProcessorAffinity` в `Build_Release.ps1`, `--locked` и сборка установщика в CI.

<details>

<summary><b>📋 Полный список изменений (16 языков)</b></summary>

### Deutsch
- Einheitliches Designsystem STORM HYPER VELVET 2.0.0 (9 Themes, 13 harmonisierte `#ffffff`-Akzente, 11 dunkle + 11 DAY `--ico-*` Icons, 1px-Feldfacetten, `#appearancePreview`, `ecosystem_profile.json`, `audit-design --strict` PASS).
- 100% 16-Sprachen-Paritaet (`ar`/`ur`/`hi`/`bn` vervollstaendigt, `Auto (OS)` Sprache, 11 Offline-Schriften, Fokus-Falle im Select-Portal).
- Rust-Sicherheit und Stabilitaet: Fail-closed `protect_secret`, SSRF-Pruefung bei jedem Redirect, BPS-CRC32, NCZ-Header-Limits, sicheres `7z.exe`, RuTracker-Mirror-Failover, dynamisches DPI und Multi-Monitor-Schutz.
- Android Modern & Legacy (`10.8.0`): API 23-29 Speicherberechtigungen, `ioExecutor`-Start, `low-ram`-Modus, `StatFs`-Pruefung und fail-closed `AndroidSecretStore`.
- StormInstaller mit `ecosystem_profile.json`, `*.old_storm`-Bereinigung, WebView2-Check, `PRIVACY.md` und erweiterten Playwright-E2E-Tests.

### English
- Adopted canonical STORM HYPER VELVET 2.0.0 design system (9 themes, 13 harmonized `#ffffff` jewel accents, 11 dark + 11 DAY `--ico-*` semantic icons, thin 1px bevels, bold field labels, uniform 3-line icon tiles, `#appearancePreview`, `ecosystem_profile.json`, `audit-design --strict` PASS).
- Completed 100% 16-language localization (`ar`, `ur`, `hi`, `bn` stubs translated, `Auto (OS)` language option, 11 offline fonts, localized Guide estimator, WAI-ARIA focus trap and keyboard navigation).
- Hardened Rust core and Win32: fail-closed `protect_secret`, per-hop SSRF redirect validation + 16 MiB cover cap, BPS 12-byte CRC32 checks, PE/ELF check + atomic emulator patching, NCZ header caps, safe exe-relative `7z.exe` with `--` and symlink stripping, RuTracker mirror failover, dynamic DPI, `MonitorFromPoint`, balanced `CoUninitialize`, and `TBPF_ERROR`.
- Android Modern & Legacy (`10.8.0`): API 23-29 runtime storage permissions, background `ioExecutor` startup, `onNewIntent`, `low-ram` detection + `onTrimMemory`, `StatFs` free-space guard, and fail-closed `AndroidSecretStore`.
- Updated StormInstaller (harmonized buttons, `ecosystem_profile.json`, `*.old_storm` cleanup, WebView2 check, deterministic build), added `PRIVACY.md`, updated `THIRD_PARTY_NOTICES.md`, CI, `Build_Release.ps1`, and Playwright E2E suite.

### Español
- Sistema de diseno STORM HYPER VELVET 2.0.0 (9 temas, 13 acentos `#ffffff`, 11 iconos oscuros + 11 DAY `--ico-*`, biseles 1px, `#appearancePreview`, `ecosystem_profile.json`, `audit-design --strict` PASS).
- Localizacion 100% en 16 idiomas (`ar`/`ur`/`hi`/`bn` completos, opcion `Auto (SO)`, 11 fuentes offline, navegacion por teclado y foco en modales).
- Seguridad en Rust y Win32: `protect_secret` fail-closed, validacion SSRF en redirecciones, CRC32 en BPS, limites de cabeceras NCZ, `7z.exe` seguro, conmutacion de espejos RuTracker, DPI dinamico y multimonitor.
- Android Modern y Legacy (`10.8.0`): permisos API 23-29, inicio en `ioExecutor`, modo `low-ram`, control `StatFs` y `AndroidSecretStore` fail-closed.
- StormInstaller actualizado con `ecosystem_profile.json`, limpieza `*.old_storm`, verificacion WebView2, `PRIVACY.md` y pruebas E2E ampliadas.

### Français
- Systeme de design STORM HYPER VELVET 2.0.0 (9 themes, 13 accents `#ffffff`, 11 icones sombres + 11 DAY `--ico-*`, biseaux 1px, `#appearancePreview`, `ecosystem_profile.json`, `audit-design --strict` PASS).
- Localisation complete en 16 langues (`ar`/`ur`/`hi`/`bn` traduits, langue `Auto (OS)`, 11 polices hors ligne, piege de focus et navigation clavier).
- Securite Rust et Win32 : `protect_secret` fail-closed, validation SSRF sur chaque redirection, CRC32 BPS, bornes NCZ, `7z.exe` securise, bascule des miroirs RuTracker, DPI dynamique et multi-ecran.
- Android Modern et Legacy (`10.8.0`) : permissions API 23-29, demarrage `ioExecutor`, mode `low-ram`, garde `StatFs` et `AndroidSecretStore` fail-closed.
- StormInstaller mis a jour (`ecosystem_profile.json`, nettoyage `*.old_storm`, verification WebView2, build deterministe), `PRIVACY.md` et suite E2E Playwright.

### Italiano
- Design system STORM HYPER VELVET 2.0.0 (9 temi, 13 accenti `#ffffff`, 11 icone scure + 11 DAY `--ico-*`, bordi 1px, `#appearancePreview`, `ecosystem_profile.json`, `audit-design --strict` PASS).
- Localizzazione completa in 16 lingue (`ar`/`ur`/`hi`/`bn` completati, lingua `Auto (SO)`, 11 font offline, focus trap e navigazione da tastiera).
- Sicurezza Rust e Win32: `protect_secret` fail-closed, validazione SSRF sui redirect, CRC32 BPS, limiti header NCZ, `7z.exe` sicuro, failover mirror RuTracker, DPI dinamico e multi-monitor.
- Android Modern e Legacy (`10.8.0`): permessi API 23-29, avvio `ioExecutor`, modalita `low-ram`, controllo `StatFs` e `AndroidSecretStore` fail-closed.
- StormInstaller aggiornato (`ecosystem_profile.json`, pulizia `*.old_storm`, controllo WebView2), `PRIVACY.md` e test E2E Playwright.

### Português (Brasil)
- Sistema de design STORM HYPER VELVET 2.0.0 (9 temas, 13 acentos `#ffffff`, 11 icones escuros + 11 DAY `--ico-*`, bordas 1px, `#appearancePreview`, `ecosystem_profile.json`, `audit-design --strict` PASS).
- Localizacao 100% em 16 idiomas (`ar`/`ur`/`hi`/`bn` completos, idioma `Auto (SO)`, 11 fontes offline, focus trap e navegacao por teclado).
- Seguranca Rust e Win32: `protect_secret` fail-closed, validacao SSRF em redirecionamentos, CRC32 BPS, limites NCZ, `7z.exe` seguro, failover de espelhos RuTracker, DPI dinamico e multimonitor.
- Android Modern e Legacy (`10.8.0`): permissoes API 23-29, inicio em `ioExecutor`, modo `low-ram`, verificacao `StatFs` e `AndroidSecretStore` fail-closed.
- StormInstaller atualizado (`ecosystem_profile.json`, limpeza `*.old_storm`, verificacao WebView2), `PRIVACY.md` e testes E2E Playwright.

### Tiếng Việt
- He thong thiet ke STORM HYPER VELVET 2.0.0 (9 chu de, 13 mau nhan `#ffffff`, 11 bieu tuong toi + 11 DAY `--ico-*`, vien 1px, `#appearancePreview`, `ecosystem_profile.json`, `audit-design --strict` PASS).
- Hoan thien 100% 16 ngon ngu (`ar`/`ur`/`hi`/`bn`, tuy chon `Auto (OS)`, 11 phong chu ngoai tuyen, dieu huong ban phim va focus trap).
- Bao mat Rust va Win32: `protect_secret` fail-closed, kiem tra SSRF moi redirect, BPS CRC32, gioi han header NCZ, `7z.exe` an toan, chuyen du phong mirror RuTracker, DPI dong va da man hinh.
- Android Modern & Legacy (`10.8.0`): quyen luu tru API 23-29, khoi dong `ioExecutor`, che do `low-ram`, kiem tra `StatFs` va `AndroidSecretStore` fail-closed.
- Cap nhat StormInstaller (`ecosystem_profile.json`, don `*.old_storm`, kiem tra WebView2), them `PRIVACY.md` va mo rong E2E Playwright.

### Беларуская
- Адзіная дызайн-сістэма STORM HYPER VELVET 2.0.0 (9 тэм, 13 гарманічных акцэнтаў `#ffffff`, 11 цёмных + 11 DAY `--ico-*`, 1px агранка палёў, `#appearancePreview`, `ecosystem_profile.json`, `audit-design --strict` PASS).
- 100% лакалізацыя на 16 мовах (даперакладзены `ar`/`ur`/`hi`/`bn`, `Аўта (АС)`, 11 афлайн-шрыфтоў, Focus Trap і клавіятурная навігацыя).
- Бяспека Rust і Win32: fail-closed `protect_secret`, SSRF-праверка рэдырэктаў, BPS CRC32, ліміты NCZ, бяспечны `7z.exe`, failover люстэркаў RuTracker, дынамічны DPI і мультыманітор.
- Android Modern і Legacy (`10.8.0`): дазволы API 23-29, запуск у `ioExecutor`, рэжым `low-ram`, праверка `StatFs` і fail-closed `AndroidSecretStore`.
- Абноўлены StormInstaller (`ecosystem_profile.json`, ачыстка `*.old_storm`, праверка WebView2), дададзены `PRIVACY.md` і пашыраныя E2E-тэсты.

### Русский
- Дизайн-система STORM HYPER VELVET 2.0.0 (9 тем, 13 акцентов `#ffffff`, 11 темных + 11 светлых `--ico-*`, тонкая 1px огранка, жирные подписи, 3-строчная сетка плиток, `#appearancePreview`, `ecosystem_profile.json`, `audit-design --strict` PASS).
- 100% локализация на 16 языках (`ar`/`ur`/`hi`/`bn`, `Авто (ОС)`, 11 офлайн-шрифтов, калькулятор Инструкции, Focus Trap и клавиатурная навигация).
- Усиление ядра Rust и Win32: fail-closed `protect_secret`, проверка редиректов SSRF, BPS CRC32, лимиты NCZ, безопасный `7z.exe`, failover зеркал RuTracker, динамический DPI, `MonitorFromPoint`, `CoUninitialize` и `TBPF_ERROR`.
- Android Modern и Legacy (`10.8.0`): разрешения API 23-29, фоновый старт `ioExecutor`, `low-ram`, `StatFs` +64 MiB и fail-closed `AndroidSecretStore`.
- Обновленный StormInstaller (`ecosystem_profile.json`, очистка `*.old_storm`, проверка WebView2), `PRIVACY.md`, CI и Playwright E2E.

### Українська
- Єдина дизайн-система STORM HYPER VELVET 2.0.0 (9 тем, 13 акцентів `#ffffff`, 11 темних + 11 світлих `--ico-*`, тонка 1px огранка, `#appearancePreview`, `ecosystem_profile.json`, `audit-design --strict` PASS).
- 100% локалізація на 16 мовах (доперекладено `ar`/`ur`/`hi`/`bn`, `Авто (ОС)`, 11 офлайн-шрифтів, Focus Trap та клавіатурна навігація).
- Безпека Rust і Win32: fail-closed `protect_secret`, SSRF-перевірка редиректів, BPS CRC32, ліміти NCZ, безпечний `7z.exe`, failover дзеркал RuTracker, динамічний DPI та мультимонітор.
- Android Modern і Legacy (`10.8.0`): дозволи API 23-29, запуск у `ioExecutor`, режим `low-ram`, перевірка `StatFs` і fail-closed `AndroidSecretStore`.
- Оновлений StormInstaller (`ecosystem_profile.json`, очищення `*.old_storm`, перевірка WebView2), `PRIVACY.md` та розширені E2E-тести.

### اردو
- STORM HYPER VELVET 2.0.0 ڈیزائن سسٹم (9 تھیمز، 13 `#ffffff` ایکسینٹ، 11 ڈارک + 11 DAY `--ico-*` آئیکنز، 1px بیولز، `#appearancePreview`، `ecosystem_profile.json`، `audit-design --strict` PASS)۔
- 16 زبانوں میں مکمل ترجمہ (`ar`/`ur`/`hi`/`bn` مکمل، `خودکار (سسٹم)` زبان، 11 آف لائن فونٹس، کی بورڈ نیویگیشن)۔
- Rust اور Win32 سیکیورٹی: fail-closed `protect_secret`، ری ڈائریکٹ SSRF جانچ، BPS CRC32، NCZ حدود، محفوظ `7z.exe`، RuTracker مرر فیل اوور، ڈائنامک DPI اور ملٹی مانیٹر۔
- Android Modern اور Legacy (`10.8.0`): API 23-29 اسٹوریج اجازتیں، `ioExecutor` اسٹارٹ اپ، `low-ram` موڈ، `StatFs` چیک اور fail-closed `AndroidSecretStore`۔
- StormInstaller اپ ڈیٹ (`ecosystem_profile.json`، `*.old_storm` صفائی، WebView2 چیک)، `PRIVACY.md` اور Playwright E2E۔

### العربية
- اعتماد نظام التصميم STORM HYPER VELVET 2.0.0 (9 سمات، 13 لونا متناغما بنص `#ffffff`، 11 رمزا داكنا + 11 لسمة DAY، حواف 1px، `#appearancePreview`، `ecosystem_profile.json`، اجتياز `audit-design --strict`).
- استكمال التعريب والترجمة 100% لـ 16 لغة (ترجمة جميع مفاتيح `ar`/`ur`/`hi`/`bn`، خيار `تلقائي (النظام)`، 11 خطا دون انترنت، حصر التركيز والتنقل بلوحة المفاتيح).
- تعزيز أمان Rust وWin32: تشفير fail-closed في `protect_secret`، فحص SSRF لكل اعادة توجيه، التحقق من CRC32 في BPS، حدود ترويسات NCZ، تشغيل آمن لـ `7z.exe`، تجاوز تلقائي لمرايا RuTracker، ودعم DPI الديناميكي وتعدد الشاشات.
- Android Modern وLegacy (`10.8.0`): أذونات التخزين API 23-29، تهيئة خلفية في `ioExecutor`، وضع `low-ram`، فحص `StatFs`، وتشفير fail-closed في `AndroidSecretStore`.
- تحديث StormInstaller (`ecosystem_profile.json` وتنظيف `*.old_storm` وفحص WebView2) واضافة `PRIVACY.md` وتوسيع اختبارات Playwright E2E.

### हिन्दी
- STORM HYPER VELVET 2.0.0 डिज़ाइन सिस्टम लागू (9 थीम, 13 `#ffffff` एक्सेंट, 11 डार्क + 11 DAY `--ico-*` आइकन, 1px बेवल, `#appearancePreview`, `ecosystem_profile.json`, `audit-design --strict` PASS)।
- 16 भाषाओं का 100% अनुवाद (`ar`/`ur`/`hi`/`bn` पूर्ण, `स्वतः (सिस्टम)` भाषा, 11 ऑफ़लाइन फ़ॉन्ट, फ़ोकस ट्रैप व कीबोर्ड नेविगेशन)।
- Rust और Win32 सुरक्षा: fail-closed `protect_secret`, हर रीडायरेक्ट पर SSRF जाँच, BPS CRC32, NCZ सीमाएँ, सुरक्षित `7z.exe`, RuTracker मिरर फ़ेलओवर, डायनामिक DPI और मल्टी-मॉनिटर।
- Android Modern और Legacy (`10.8.0`): API 23-29 स्टोरेज अनुमतियाँ, `ioExecutor` स्टार्टअप, `low-ram` मोड, `StatFs` जाँच और fail-closed `AndroidSecretStore`।
- StormInstaller अपडेट (`ecosystem_profile.json`, `*.old_storm` सफ़ाई, WebView2 जाँच), `PRIVACY.md` और विस्तृत Playwright E2E।

### বাংলা
- STORM HYPER VELVET 2.0.0 ডিজাইন সিস্টেম (9টি থিম, 13টি `#ffffff` অ্যাকসেন্ট, 11 ডার্ক + 11 DAY `--ico-*` আইকন, 1px বেভেল, `#appearancePreview`, `ecosystem_profile.json`, `audit-design --strict` PASS)।
- 16টি ভাষায় 100% অনুবাদ (`ar`/`ur`/`hi`/`bn` সম্পূর্ণ, `স্বয়ংক্রিয় (সিস্টেম)` ভাষা, 11টি অফলাইন ফন্ট, ফোকাস ট্র্যাপ ও কীবোর্ড নেভিগেশন)।
- Rust ও Win32 নিরাপত্তা: fail-closed `protect_secret`, প্রতি রিডাইরেক্টে SSRF যাচাই, BPS CRC32, NCZ সীমা, নিরাপদ `7z.exe`, RuTracker মিরর ফেইলওভার, ডাইনামিক DPI ও মাল্টি-মনিটর।
- Android Modern ও Legacy (`10.8.0`): API 23-29 স্টোরেজ অনুমতি, `ioExecutor` স্টার্টআপ, `low-ram` মোড, `StatFs` যাচাই ও fail-closed `AndroidSecretStore`।
- StormInstaller আপডেট (`ecosystem_profile.json`, `*.old_storm` পরিষ্কার, WebView2 যাচাই), `PRIVACY.md` এবং সম্প্রসারিত Playwright E2E।

### 日本語
- STORM HYPER VELVET 2.0.0 デザインシステム完全統合 (9 テーマ、13 色の調和 `#ffffff` アクセント、11 ダーク + 11 DAY `--ico-*` アイコン、1px ベベル、`#appearancePreview`、`ecosystem_profile.json`、`audit-design --strict` PASS)。
- 16 言語 100% ローカライズ (`ar`/`ur`/`hi`/`bn` 補完、`自動 (OS)` 言語、11 オフラインフォント、フォーカストラップとキーボード操作)。
- Rust コアと Win32 強化: fail-closed `protect_secret`、全リダイレクト SSRF 検証、BPS CRC32、NCZ ヘッダー境界検証、安全な `7z.exe`、RuTracker ミラーフェイルオーバー、動的 DPI、マルチモニタ対応。
- Android Modern / Legacy (`10.8.0`): API 23-29 ストレージ権限、`ioExecutor` 起動、`low-ram` モード、`StatFs` 空き容量検証、fail-closed `AndroidSecretStore`。
- StormInstaller 更新 (`ecosystem_profile.json`、`*.old_storm` 整理、WebView2 検証)、`PRIVACY.md` 追加、Playwright E2E 拡張。

### 简体中文
- 全面升级 STORM HYPER VELVET 2.0.0 设计系统 (9 套主题、13 种 `#ffffff` 和谐强调色按钮、11 深色 + 11 DAY `--ico-*` 图标、1px 细倒角、`#appearancePreview`、`ecosystem_profile.json`、`audit-design --strict` 零漂移通过)。
- 16 种语言 100% 完整本地化 (补全 `ar`/`ur`/`hi`/`bn`、新增 `自动 (系统)` 语言选项、11 款离线字体、焦点陷阱与键盘导航)。
- Rust 内核与 Win32 安全加固: fail-closed `protect_secret`、逐跳 SSRF 重定向校验、BPS CRC32 校验、NCZ 头边界限制、安全调用 `7z.exe`、RuTracker 镜像故障转移、动态 DPI 与多显示器恢复。
- Android Modern 与 Legacy (`10.8.0`): API 23-29 存储权限、`ioExecutor` 后台初始化、`low-ram` 低内存模式、`StatFs` 剩余空间检查与 fail-closed `AndroidSecretStore`。
- 更新 StormInstaller (`ecosystem_profile.json`、`*.old_storm` 清理、WebView2 预检、确定性构建)，新增 `PRIVACY.md` 并扩展 Playwright E2E 测试。

</details>

<details>

<summary><b>🌐 English Changelog (click to expand)</b></summary>

- 🔸 **STORM HYPER VELVET 2.0.0 Design System**: 0 drift on `storm_team_cli.py audit-design --strict`, 9 canonical themes, 13 harmonized `#ffffff` jewel accent gradients, 11 dark + 11 DAY `--ico-*` Law-61 icons, thin 1px field bevels, bold `.hv-field-label` headers, `storm_uniform_icon_grid.js` 3-line uniform icon tiles, live `#appearancePreview`, `Auto (OS)` language option, and appearance-only `ecosystem_profile.json` sync.
- 🔸 **16-Language Parity and A11y**: completed native translations for `ar`, `ur`, `hi`, and `bn`, localized the Guide compression estimator, eliminated column abbreviations, updated font counts to `11`, and added WAI-ARIA dialogs, focus trap, and keyboard navigation in `#stormSelectPortal`.
- 🔸 **Rust Core, Security and Win32**: fail-closed `protect_secret`, per-hop SSRF redirect validation + 16 MiB cover cap, updater redirect allowlist, exe-relative `7z.exe` with `--` and symlink stripping, BPS 12-byte CRC32 verification, PE/ELF check + atomic emulator patching, multi-input `same_disk_path`, NCZ header bounds caps, RuTracker mirror failover, dynamic DPI, `MonitorFromPoint`, balanced `CoUninitialize`, and `TBPF_ERROR`.
- 🔸 **Android Modern & Legacy (`10.8.0` / `versionCode 10800`)**: API 23-29 runtime storage permissions, background `ioExecutor` startup, `onNewIntent`, WebView teardown, `low-ram` + `onTrimMemory`, `StatFs` +64 MiB free-space guard, and fail-closed `AndroidSecretStore`.
- 🔸 **StormInstaller, CI, E2E and Legal**: harmonized `#ffffff` buttons, `ecosystem_profile.json` sync, `*.old_storm` cleanup, WebView2 pre-flight check, `<Deterministic>true</Deterministic>`, `PRIVACY.md`, `zstd-sys` notice, `audit-design --strict` in `Build_Release.ps1`, and expanded Playwright E2E assertions.

</details>

<details>

<summary><b>📦 Файлы и вложения к релизу (нажмите, чтобы развернуть)</b></summary>

- 📁 **Прикреплённые файлы**:
  - `STORM_SWITCH_BOX_10.8.0_Setup.exe` - установщик для Windows x64 (подписан `CN=STORM TEAM`)
  - `STORM_SWITCH_BOX_10.8.0_Portable.zip` - портативная сборка для Windows x64 (с маркером `.portable`, `THIRD_PARTY_NOTICES.md` и `PRIVACY.md`)
  - `STORM_SWITCH_BOX_10.8.0.apk` - сборка для Android 8.0+ (`arm64-v8a`, `x86_64`)
  - `STORM_SWITCH_BOX_10.8.0_LEGACY.apk` - сборка для Android 5.0+ (`armeabi-v7a`, `x86`)
  - `SHA256SUMS.txt` - контрольные суммы SHA-256 всех 4 артефактов
- 🛡️ **Контроль целостности (SHA-256)**:

```text
16c1e4bbad8be0afc123c97b9b6b40509e645d8fff3d838c03e61c02a79c064c  STORM_SWITCH_BOX_10.8.0_Setup.exe
f68dce33c4029fd7ed8fde14c431fb88a8a0cab1495b7b5c2dd064cc5f4adb5d  STORM_SWITCH_BOX_10.8.0_Portable.zip
ed8ae0912e6dacf13142635c2b480071bc7ef999f364ddc5e283ff2d833d1a87  STORM_SWITCH_BOX_10.8.0.apk
9580ea0dc8753a91bf89c8fd5b6becf8738113c945a61eb5fc09d01bd6ba8e8c  STORM_SWITCH_BOX_10.8.0_LEGACY.apk
```

- 💻 **Установка**: Скачайте соответствующий архив, инсталлятор или APK из списка Assets ниже и следуйте стандартным инструкциям.

</details>
