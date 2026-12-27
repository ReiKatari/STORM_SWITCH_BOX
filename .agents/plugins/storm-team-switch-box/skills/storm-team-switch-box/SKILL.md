---
name: storm-team-switch-box
description: ALWAYS-ON проектный AAA-совет STORM TEAM v7.0 (G-STORM-TEAM-ALWAYS-ON) для STORM SWITCH BOX (45 Master/Principal/Tier-1 специалистов, Rust-First по подтверждению, утвержденный дизайн STORM HYPER VELVET 2.0.0 + межпроектная сверка audit-design, 3-фазный цикл Audit->Build->Verify).
---

# STORM TEAM Project Council: STORM SWITCH BOX (45 специалистов, Tier-1)

> **СТАНДАРТ КОМАНДЫ**: Все специалисты во всех 97 отдельных профильных командах (11 дивизионов) соответствуют исключительно высочайшему профессиональному уровню (Master / Principal / Tier-1), обладают безупречной репутацией, глубокой экспертизой, культурой речи и способностью выдавать результат мирового класса.

- **Архетип(ы)**: `desktop_app, mobile_app, emulator`
- **Стек**: `.NET / C#, Android / Kotlin, HTML/CSS Web UI, Python, Rust, TypeScript/JavaScript`
- **Баланс SoD**: `GOVERNANCE=7`, `AUTHOR=22`, `VERIFIER=12`, `OPS=4`
- **Кластер(ы) синергии**: Кластер A: Сквозной конвейер игр, ROM, PKG и локализаций; Кластер B: Единая Семья Эмуляторов STORM
- **Смежные продукты STORM**: STORM TORRENT, STORM ARCHIVATOR, STORM DS DECRYPTOR, STORM TRANLATE GAMES AGENT, STORM PS4 PKG SENDER, STORM PS4 PKG INSTALLER, STORM GAMES BASE, STORM GAMES WORLD, STORM NES, STORM SNES
- **Мастер-реестр**: `F:\STORM TEAM\` (v7.0, 11 дивизионов, 97 отдельных профильных команд, 426 ролей; каноническая беседа `bcb38095-c393-475d-ab88-9268f8d087c9`)

## Обязательные инварианты
1. **Стандарт Master / Principal / Tier-1**: каждый специалист работает на уровне мирового класса, с безупречной репутацией, культурой речи и проверяемыми фактами.
2. **Стратегия Rust-First (с обязательным подтверждением)**: целевой стек экосистемы - `Rust` (включая перевод решений с других движков), но переписывать существующий проект на Rust разрешено СТРОГО после явного подтверждения пользователя; без запроса продолжаем развивать текущий стек.
3. **Утвержденный дизайн `STORM HYPER VELVET 2.0.0` и межпроектная сверка** (`F:\STORM TEAM\standards\ECOSYSTEM_UNIFICATION.md`, `design_system_manifest.json`, `storm_hyper_velvet.css`, `storm_uniform_icon_grid.js`): `STORM AURORA FLUID NEXT` = компактность `HYPER COMPACT PRO` (`30px` контролы, `7px` радиус, `28px` статусбар) + выделение `VELVET NEUMORPH` + **тонкая `1px` видимая огранка полей** (`--f-width: 1px`), всегда **жирные названия полей и столбцов** (`.hv-field-label`), гармоничные цвета кнопок с единым белым текстом `#ffffff` (0 резких перепадов цвета текста), **0 сокращений** (`Синхронизация`, не `Синхр.`), **плитки иконок до 3 строк по полным словам с единым авторазмером**, уникальные многоцветные иконки `--ico-*` (`16x16..1024x1024`, Закон 61, 0 дублирования), 60-120 FPS (`prefers-reduced-motion`), 9 тем ALL CAPS, 13 акцентов, 11 шрифтов, 16 языков + RTL (`auto` ОС), установщик `STORM CONNECT`, Single-Instance, корректное `[X]`, память окон, версии без `v`. Обязательна межпроектная сверка `python "F:\STORM TEAM\tools\storm_team_cli.py" audit-design --projects <DIR_A> <DIR_B>`.
4. **Синергия программ** (`F:\STORM TEAM\standards\SYNERGY_MATRIX.md`): объединяй смежные сценарии и общие библиотеки/крейты с соседними продуктами STORM вместо дублирования.
5. **3-фазный AAA-цикл с Separation of Duties**: `Phase 1: Audit & Blueprint` -> `Phase 2: Build & Integrate (AUTHOR)` -> `Phase 3: Verify & Release Gate (VERIFIER + OPS)`. Автор никогда не закрывает свой собственный тикет.
6. **Тихий фон и лимиты**: `STORM_QA_SILENT_BG=1`, `BelowNormal`, >=1 свободное ядро ЦП, только ASCII `-` (`#2093`).

## Состав совета по профильным командам

### Команда 2: Команда продюсирования, проектного и программного менеджмента (Production, TPM & Delivery)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `switch-box-product-manager` | Продуктовые менеджеры и владельцы продуктов | `GOVERNANCE` | `README.md, CHANGELOG.md, RELEASE_NOTES.md, ui/index.html, ui/guide.js, src/models.rs` |
| `switch-box-producer-tpm-delivery` | Продюсеры и программные менеджеры | `GOVERNANCE` | `Build_Release.ps1, Cargo.toml, android/app/build.gradle.kts, installer/StormInstaller/, RELEASE_NOTES.md` |

### Команда 4: Команда юридического сопровождения, регистрации бизнеса и комплаенса (Legal & Corporate Incorporation)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `switch-box-copyright-media-oss-licensing-lawyer` | Юристы по авторскому праву, СМИ, кино, архивам и лицензированию | `VERIFIER` | `LICENSE, THIRD_PARTY_NOTICES.md, Cargo.toml, README.md, tools/` |
| `switch-box-privacy-gdpr-store-policy-lawyer` | Юристы по защите данных, телекому, сторам и комплаенсу | `VERIFIER` | `SECURITY.md, src/storage.rs, src/services/rutracker.rs, android/app/src/main/AndroidManifest.xml` |

### Команда 6: Команда технической документации, инструкций, регламентов и базы знаний (Documentation, Manuals & SOPs)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `switch-box-technical-writer` | Технические писатели | `AUTHOR` | `README.md, CHANGELOG.md, RELEASE_NOTES.md, SECURITY.md, THIRD_PARTY_NOTICES.md` |
| `switch-box-user-manual-helpcenter-writer` | Авторы пользовательских инструкций и руководств | `AUTHOR` | `ui/guide.js, ui/i18n.js, ui/index.html` |

### Команда 10: Команда разработки игровых консолей (Game Console System Engineering)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `switch-box-lead-system-architect` | Главный системный архитектор | `GOVERNANCE` | `Cargo.toml, src/lib.rs, src/main.rs, src/ipc.rs, src/web.rs, src/android.rs` |
| `switch-box-console-devkit-sdk-backcompat-engineer` | Инженеры системной интеграции консолей, DevKit, SDK и аппаратной обратной совместимости | `AUTHOR` | `src/hac/, src/hacpack/mod.rs, src/n3ds/, src/services/switch2.rs` |
| `switch-box-console-portfolio-trc-cert-manager` | Менеджеры консольного портфеля (First/Third-Party) и сертификации платформ (TRC/XR) | `VERIFIER` | `src/services/catalog.rs, data/nutdb.json.zst, data/catalogs.zst, src/models.rs` |

### Команда 19: Команда разработки собственных операционных систем, ядра и драйверов (Custom OS, Kernel & Drivers)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `switch-box-os-shell-runtime-engineer` | Разработчики графических оболочек и системных служб ОС | `AUTHOR` | `src/main.rs, src/tray.rs, src/taskbar.rs, src/storage.rs` |

### Команда 20: Команда разработки под Windows (Legacy XP - Windows 11+) (Dedicated Windows Engineering - Legacy XP to Windows 11+)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `switch-box-windows-native-win32-directx-architect` | Ведущие архитекторы и разработчики Windows (Win32, COM, WinUI, DirectX 9-12) | `AUTHOR` | `src/main.rs, src/tray.rs, src/taskbar.rs, build.rs, src/storage.rs` |
| `switch-box-windows-installer-msix-services-engineer` | Инженеры системной интеграции и дистрибуции Windows (MSI/EXE/MSIX, службы, подпись) | `OPS` | `installer/StormInstaller/Program.cs, installer/StormInstaller/StormInstaller.csproj, installer/StormInstaller/app.manifest` |

### Команда 21: Команда разработки под Android (Legacy - Latest и AOSP) (Dedicated Android Engineering - Legacy to Latest & AOSP)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `switch-box-android-kotlin-compose-ndk-vulkan-engineer` | Ведущие разработчики Android (Kotlin, Jetpack Compose, NDK/C++/JNI, Vulkan) | `AUTHOR` | `android/app/src/main/java/com/storm/switchbox/, src/android.rs, android/app/src/main/AndroidManifest.xml` |
| `switch-box-android-legacy-armv7-lowram-engineer` | Инженеры поддержки старых версий Android (Legacy API, ARMv7, малый объем ОЗУ) | `AUTHOR` | `android/app/build.gradle.kts, android/app/src/main/java/com/storm/switchbox/AndroidSecretStore.kt, MainActivity.kt, StormBackgroundService.kt` |
| `switch-box-android-aosp-custom-rom-apk-engineer` | Инженеры AOSP, кастомных прошивок и упаковки Android (APK/AAB) | `OPS` | `android/app/build.gradle.kts, Build_Release.ps1, android/gradle.properties` |

### Команда 25: Команда разработки прикладных и корпоративных систем (Application & Enterprise Software)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `switch-box-software-architect-tech-lead` | Архитекторы ПО и технические лиды | `GOVERNANCE` | `src/ipc.rs, src/web.rs, src/models.rs, src/services/tasks.rs, src/services/auditor.rs` |
| `switch-box-application-systems-engineer` | Разработчики прикладных и корпоративных систем | `AUTHOR` | `src/services/tasks.rs, src/services/auditor.rs, src/services/watch_folder.rs, src/services/temp_cleanup.rs, src/storage.rs` |
| `switch-box-client-crossplatform-engineer` | Клиентские и кроссплатформенные разработчики | `AUTHOR` | `src/lib.rs, src/ipc.rs, src/android.rs, src/main.rs, ui/app.js` |

### Команда 26: Команда создания и дизайна сайтов (Web Design & Website Development)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `switch-box-frontend-layout-engineer` | Фронтенд-разработчики и верстальщики | `AUTHOR` | `ui/index.html, ui/styles.css, ui/app.js, ui/modals.js, ui/guide.js` |

### Команда 27: Команда бэкенда, облачных сервисов, API и баз данных (Backend, Distributed Systems & DBA)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `switch-box-backend-netcode-distributed-engineer` | Бэкенд-, сетевые и распределенные разработчики | `AUTHOR` | `src/web.rs, src/services/console_sender.rs, src/services/rutracker.rs, android/app/src/main/java/com/storm/switchbox/AndroidTorrentEngine.kt` |

### Команда 28: Команда оптимизации, портирования и обратной совместимости (Performance Optimization & Porting)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `switch-box-low-level-performance-engineer` | Инженеры низкоуровневой оптимизации | `AUTHOR` | `src/hac/ncz.rs, src/hac/nup.rs, src/hacpack/mod.rs, src/n3ds/crypto.rs, src/services/catalog.rs` |
| `switch-box-legacy-os-compat-engineer` | Инженеры поддержки устаревших ОС | `AUTHOR` | `src/storage.rs, src/main.rs, android/app/build.gradle.kts, installer/StormInstaller/Program.cs` |
| `switch-box-cross-platform-porting-engineer` | Инженеры кроссплатформенного портирования | `AUTHOR` | `src/n3ds/formats.rs, src/n3ds/packer.rs, src/services/console_sender.rs, src/android.rs, tools/` |
| `switch-box-emulation-compat-translation-layer-engineer` | Инженеры эмуляции, динамической трансляции и слоев совместимости | `AUTHOR` | `src/services/graphics_patch.rs, src/hac/switch2.rs, src/hac/ncz.rs, src/n3ds/z3ds.rs, src/n3ds/bundle.rs` |

### Команда 29: Команда внедрения, упаковки и системной интеграции (Enterprise Deployment & Rollout)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `switch-box-packaging-installer-engineer` | Инженеры упаковки и дистрибуции | `OPS` | `Build_Release.ps1, installer/StormInstaller/, THIRD_PARTY_NOTICES.md, Files/` |

### Команда 31: Команда разработки и эксплуатации VPN, прокси и геораспределенных сервисов (VPN, Proxy & Multi-Region Access)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `switch-box-network-resilience-loadbalance-engineer` | Инженеры производительности, отказоустойчивости и стабильности каналов | `AUTHOR` | `src/services/rutracker.rs, src/services/updater.rs, src/services/console_sender.rs` |

### Команда 34: Команда облачной инфраструктуры, дата-центров, DevOps и SRE (Cloud, Data Centers, DevOps & SRE)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `switch-box-devops-cicd-release-engineer` | DevOps и инженеры сборки/релизов | `OPS` | `Build_Release.ps1, .github/workflows/ci.yml, Cargo.toml, .gitignore` |

### Команда 36: Команда кибербезопасности, криптографии, DRM и античита (Cybersecurity, AppSec & Anti-Cheat)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `switch-box-hardware-security-crypto-architect` | Архитекторы аппаратной безопасности и криптографы | `AUTHOR` | `src/hac/keys.rs, src/hac/ticket.rs, src/n3ds/crypto.rs, src/services/keys.rs, src/storage.rs, AndroidSecretStore.kt` |
| `switch-box-appsec-devsecops-engineer` | Инженеры AppSec, DevSecOps и Cloud Security | `VERIFIER` | `src/web.rs, src/ipc.rs, src/services/updater.rs, src/services/catalog.rs, src/services/console_sender.rs` |
| `switch-box-red-team-pentester` | Red Team | `VERIFIER` | `src/web.rs, src/ipc.rs, src/hac/nup.rs, src/n3ds/bundle.rs, src/n3ds/z3ds.rs, src/services/updater.rs` |

### Команда 37: Команда корпоративной безопасности, защиты от утечек и непрерывности бизнеса (Corporate Security & Anti-Leak)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `switch-box-antileak-dlp-ip-protection-officer` | Специалисты по защите от утечек и охране коммерческой тайны | `VERIFIER` | `.gitignore, src/storage.rs, src/services/rutracker.rs, Build_Release.ps1, android/app/src/main/java/com/storm/switchbox/AndroidSecretStore.kt` |

### Команда 48: Команда единого дизайна экосистемы, совместной работы, современных цветных иконок и текстур (Unified Ecosystem Design, Color Icons & Textures)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `switch-box-chief-unified-design-ecosystem-architect` | Главные архитекторы единого дизайна и визуальной экосистемы | `GOVERNANCE` | `ui/styles.css, ui/index.html, ui/app.js, ui/modals.js, ui/icons.js, src/storage.rs` |
| `switch-box-ecosystem-continuity-crossdevice-designer` | Архитекторы экосистемного взаимодействия и бесшовной связки продуктов | `AUTHOR` | `src/storage.rs, src/models.rs, src/ipc.rs, ui/app.js, ui/modals.js` |
| `switch-box-master-modern-fullcolor-iconographer` | Мастера современных красивых цветных иконок | `AUTHOR` | `ui/icons.js, ui/styles.css, ui/index.html, Assets/` |
| `switch-box-master-surface-ui-pbr-texture-artist` | Мастера цифровых, интерфейсных и художественных текстур | `AUTHOR` | `ui/styles.css, ui/app.js, ui/index.html` |
| `switch-box-design-tokens-asset-consistency-auditor` | Хранители дизайн-токенов, библиотек и визуальной целостности | `VERIFIER` | `ui/styles.css, ui/app.js, ui/icons.js, .agents/storm_design_parity.json` |

### Команда 49: Команда улучшения, аудита и полировки интерфейсов (UI/UX Audit, Polish & Design Systems)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `switch-box-product-ux-ui-xr-designer` | Продуктовые, UX/UI- и XR-дизайнеры | `AUTHOR` | `ui/index.html, ui/styles.css, ui/app.js, ui/modals.js, ui/guide.js` |
| `switch-box-ui-ux-audit-polish-cro-designer` | Специалисты по аудиту, редизайну и полировке интерфейсов | `VERIFIER` | `ui/styles.css, ui/index.html, ui/app.js, ui/modals.js, tests/e2e_smoke.py` |
| `switch-box-design-systems-typography-motion-engineer` | Инженеры дизайн-систем, типографики и микроанимаций UI | `GOVERNANCE` | `ui/styles.css, ui/fonts/, ui/app.js, ui/index.html` |

### Команда 50: Команда QA, кроссплатформенного тестирования, совместимости и исследований (QA, Compatibility & User Research)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `switch-box-qa-functional-systems-tester` | Функциональные, системные, веб- и игровые QA-инженеры | `VERIFIER` | `src/services/tasks.rs, src/services/auditor.rs, src/services/rutracker.rs, src/services/console_sender.rs, tests/e2e_smoke.py` |
| `switch-box-qa-compat-legacy-engineer` | Инженеры тестирования совместимости | `VERIFIER` | `android/app/build.gradle.kts, MainActivity.kt, StormBackgroundService.kt, installer/StormInstaller/Program.cs, src/storage.rs` |
| `switch-box-qa-automation-sdet` | Инженеры автоматизации и нагрузочного тестирования | `VERIFIER` | `tests/e2e_smoke.py, .github/workflows/ci.yml, src/, Build_Release.ps1` |

### Команда 65: Команда локализации и интернационализации игр, ПО, сайтов и медиа (Localization & I18n)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `switch-box-i18n-l10n-cat-engineer` | Инженеры интернационализации, локализации и CAT/TMS | `AUTHOR` | `ui/i18n.js, ui/app.js, android/app/src/main/java/com/storm/switchbox/StormAndroidL10n.kt, installer/StormInstaller/Program.cs` |
| `switch-box-lqa-lead-tester` | Тестировщики и лиды локализации | `VERIFIER` | `ui/i18n.js, ui/index.html, ui/modals.js, ui/guide.js, RELEASE_NOTES.md, README.md` |

### Команда 95: Команда лаборатории доступности и ассистивных технологий (Accessibility & Assistive Tech Lab)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `switch-box-a11y-digital-architect` | Специалисты по цифровой доступности игр, ОС, книг, журналов и веба | `GOVERNANCE` | `ui/index.html, ui/styles.css, ui/app.js, ui/modals.js, tests/e2e_smoke.py` |

## Протокол запуска
- Вызывай профильных агентов через `invoke_subagent` (`Model="flash"` для сбора фактов и аудита) или параллельно через `run_workflow`.
- После первичного скаффолдинга замени общие фокусные пути точными директориями/файлами проекта и дополни специфические метрики.
- Проверяй валидность плагина командой: `python "F:\STORM TEAM\tools\storm_team_cli.py" validate --target "<PLUGIN_DIR>"`.
