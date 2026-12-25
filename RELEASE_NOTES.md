> 💡 **Релиз 10.2.0** - *Адаптивный мобильный интерфейс с непрозрачной шторкой (Закон 67), исправление Issue #3 (Redmi 10C / No-SAF и zero-copy выбор файлов на Android), мост Android SSE, 11-й шрифт Century Gothic, расширенный RuTracker с DoH и WebView2 Turnstile, усиленная безопасность и стабильность ядра Rust, обновленный StormInstaller (16 языков, логотипы и сертификат)*

---

<details>

<summary><b>Deutsch</b></summary>

<div>

### 🚀 Wichtige Verbesserungen und Neuerungen

- 🌟 **Responsives mobiles Design (Gesetz 67)**: undurchsichtige Seitenleiste mit `#sidebarScrim` (inkl. RTL), getrenntes `mobileDrawerOpen`, kompakte Kopf-/Fußzeile ohne Beschnitt bei `360px-412px`, `env(safe-area-inset-*)`, ausgeblendete Desktop-Fensterknöpfe unter Android und Zurück-Taste für Modale/Menü.
- 🌟 **Android Issue #3 (Redmi 10C / No-SAF)**: Schutz für `ACTION_OPEN_DOCUMENT` und `ACTION_OPEN_DOCUMENT_TREE` mit Fallback auf `ACTION_GET_CONTENT` und integrierten Datei-/Ordnerbrowser, Zero-Copy-Pfadauflösung mit Hintergrundkopie, SSE-Bridge `action` -> `StormAndroid.onAction`, 16-sprachige Android-Dialoge/Benachrichtigungen, Forwarder-Extraktion und korrigierte APK-Update-Pfade.
- 🌟 **RuTracker, Katalog und Rust-Kern**: Cloudflare/Google DoH, Spiegel-Fallback, CP1251-Anmeldung, WebView2 Turnstile mit DPAPI, Multi-Slots, `9.0.1`-Migration, korrigiertes `multi-content` `NSZ`/`XCZ`, LAN-Scanner (`c.host`), NRO-Forwarder-Metadaten, `titledb.json`-Overlay und 3DS-Formatwahl in `enqueue_audit_fixes`.
- 🌟 **Sicherheit, Stabilität und STORM-Standards**: `/api/cover` erfordert Sitzungsauthentifizierung, `serve_range_file` nutzt `spawn_blocking`, keine `.unwrap()` in HTTP-Handlern, FTP-`STOR`-CRLF-Schutz, Dateinamen-Bereinigung, neue Unit-Tests, `Century Gothic` als 11. Standardschrift, Sentence Case in `en`/`ru` sowie Korrekturen an `StormInstaller` (`L10n["hi"]`, `STORM CERTIFICATE`, undurchsichtiges `bodyPanel`, `STORM `-Präfixe, Logos).

</div>

</details>

<details>

<summary><b>English</b></summary>

<div>

### 🚀 Key Changes and Improvements

- 🌟 **Responsive mobile UI (Law 67)**: opaque sliding drawer with dimmed `#sidebarScrim` (including RTL), decoupled `mobileDrawerOpen` state, non-clipping header and footer at `360px-412px`, `env(safe-area-inset-*)` support, hidden desktop window controls and resize grips on Android, and back-button handling for modals and drawer.
- 🌟 **Android Issue #3 (Redmi 10C / No-SAF)**: guarded `ACTION_OPEN_DOCUMENT` and `ACTION_OPEN_DOCUMENT_TREE` with fallback to `ACTION_GET_CONTENT` and built-in file/folder browsers, zero-copy direct URI resolution with background fallback copy, connected SSE `action` -> `StormAndroid.onAction` bridge, 16-language native Android localization, forwarder asset extraction, and fixed `StormApkFileProvider` update paths.
- 🌟 **RuTracker, catalog, and Rust core**: Cloudflare/Google DoH, mirror fallback, CP1251 login, WebView2 Turnstile with DPAPI, multi-game slots, `9.0.1` migration parity, fixed `multi-content` `NSZ`/`XCZ` compression, LAN scanner (`c.host`), NRO forwarder custom metadata, `titledb.json` overlay loading, and 3DS-aware `enqueue_audit_fixes`.
- 🌟 **Security, stability, and STORM standards**: `/api/cover` requires session auth, `serve_range_file` runs in `spawn_blocking`, removed `.unwrap()` from HTTP handlers, FTP `STOR` CRLF protection, cloud download filename sanitization, new unit tests, `Century Gothic` (11th default font), normalized Sentence case in `en`/`ru`, and `StormInstaller` fixes (`L10n["hi"]`, `STORM CERTIFICATE`, opaque `bodyPanel`, `STORM ` theme prefixes, logo placement).

</div>

</details>

<details>

<summary><b>Español</b></summary>

<div>

### 🚀 Principales cambios y mejoras

- 🌟 **Interfaz móvil adaptable (Ley 67)**: cajón lateral opaco con `#sidebarScrim` (incluido RTL), estado `mobileDrawerOpen` separado, cabecera y pie sin recortes en `360px-412px`, soporte `env(safe-area-inset-*)`, controles de escritorio ocultos en Android y botón Atrás para modales y menú.
- 🌟 **Android Issue #3 (Redmi 10C / No-SAF)**: protección de `ACTION_OPEN_DOCUMENT` y `ACTION_OPEN_DOCUMENT_TREE` con respaldo `ACTION_GET_CONTENT` y exploradores integrados, resolución directa zero-copy con copia en segundo plano, puente SSE `action` -> `StormAndroid.onAction`, localización nativa en 16 idiomas, extracción de forwarder y rutas APK corregidas.
- 🌟 **RuTracker, catálogo y núcleo Rust**: DoH Cloudflare/Google, espejos, inicio de sesión CP1251, WebView2 Turnstile con DPAPI, ranuras múltiples, migración `9.0.1`, compresión `multi-content` `NSZ`/`XCZ` corregida, escáner LAN (`c.host`), metadatos NRO forwarder, superposición `titledb.json` y soporte 3DS en `enqueue_audit_fixes`.
- 🌟 **Seguridad, estabilidad y estándares STORM**: autenticación para `/api/cover`, `spawn_blocking` en `serve_range_file`, sin `.unwrap()` en HTTP, protección CRLF en FTP `STOR`, sanitización de nombres, nuevas pruebas unitarias, fuente `Century Gothic` (11.ª por defecto), correcciones en `en`/`ru` y mejoras en `StormInstaller` (`L10n["hi"]`, `STORM CERTIFICATE`, `bodyPanel` opaco, prefijo `STORM `, logotipos).

</div>

</details>

<details>

<summary><b>Français</b></summary>

<div>

### 🚀 Principaux changements et améliorations

- 🌟 **Interface mobile adaptative (Loi 67)** : tiroir latéral opaque avec `#sidebarScrim` (RTL inclus), état `mobileDrawerOpen` séparé, en-tête et pied de page sans rognage sur `360px-412px`, prise en charge `env(safe-area-inset-*)`, boutons bureau masqués sur Android et touche Retour gérée pour modales et tiroir.
- 🌟 **Android Issue #3 (Redmi 10C / No-SAF)** : protection de `ACTION_OPEN_DOCUMENT` et `ACTION_OPEN_DOCUMENT_TREE` avec repli `ACTION_GET_CONTENT` et navigateurs intégrés, résolution directe zero-copy avec copie en arrière-plan, pont SSE `action` -> `StormAndroid.onAction`, localisation Android en 16 langues, extraction des modèles forwarder et chemins APK corrigés.
- 🌟 **RuTracker, catalogue et cœur Rust** : DoH Cloudflare/Google, miroirs, connexion CP1251, WebView2 Turnstile avec DPAPI, emplacements multiples, migration `9.0.1`, compression `multi-content` `NSZ`/`XCZ` corrigée, scanner LAN (`c.host`), métadonnées NRO forwarder, surcharge `titledb.json` et format 3DS dans `enqueue_audit_fixes`.
- 🌟 **Sécurité, stabilité et standards STORM** : `/api/cover` protégé par session, `serve_range_file` dans `spawn_blocking`, suppression des `.unwrap()` HTTP, protection CRLF FTP `STOR`, nettoyage des noms de fichiers, nouveaux tests unitaires, police `Century Gothic` (11e par défaut), casse corrigée en `en`/`ru` et correctifs `StormInstaller` (`L10n["hi"]`, `STORM CERTIFICATE`, `bodyPanel` opaque, préfixe `STORM `, logos).

</div>

</details>

<details>

<summary><b>Italiano</b></summary>

<div>

### 🚀 Principali modifiche e miglioramenti

- 🌟 **Interfaccia mobile adattiva (Legge 67)**: menu laterale opaco con `#sidebarScrim` (RTL incluso), stato `mobileDrawerOpen` separato, barra superiore e footer senza tagli su `360px-412px`, `env(safe-area-inset-*)`, controlli desktop nascosti su Android e tasto Indietro per modali e menu.
- 🌟 **Android Issue #3 (Redmi 10C / No-SAF)**: gestione sicura di `ACTION_OPEN_DOCUMENT` e `ACTION_OPEN_DOCUMENT_TREE` con fallback `ACTION_GET_CONTENT` e browser integrati, risoluzione diretta zero-copy con copia in background, bridge SSE `action` -> `StormAndroid.onAction`, localizzazione nativa in 16 lingue, estrazione forwarder e percorsi APK aggiornati.
- 🌟 **RuTracker, catalogo e core Rust**: DoH Cloudflare/Google, mirror, login CP1251, WebView2 Turnstile con DPAPI, slot multipli, migrazione `9.0.1`, compressione `multi-content` `NSZ`/`XCZ` corretta, scanner LAN (`c.host`), metadati NRO forwarder, overlay `titledb.json` e gestione 3DS in `enqueue_audit_fixes`.
- 🌟 **Sicurezza, stabilità e standard STORM**: autenticazione per `/api/cover`, `spawn_blocking` su `serve_range_file`, rimozione di `.unwrap()` in HTTP, protezione CRLF FTP `STOR`, sanitizzazione nomi file, nuovi test unitari, font `Century Gothic` (11° predefinito), correzione maiuscole in `en`/`ru` e aggiornamenti a `StormInstaller` (`L10n["hi"]`, `STORM CERTIFICATE`, `bodyPanel` opaco, prefisso `STORM `, loghi).

</div>

</details>

<details>

<summary><b>Português (Brasil)</b></summary>

<div>

### 🚀 Principais mudanças e melhorias

- 🌟 **Interface móvel responsiva (Lei 67)**: painel lateral opaco com `#sidebarScrim` (incluindo RTL), estado `mobileDrawerOpen` separado, cabeçalho e rodapé sem cortes em `360px-412px`, `env(safe-area-inset-*)`, controles de desktop ocultos no Android e botão Voltar para modais e menu.
- 🌟 **Android Issue #3 (Redmi 10C / No-SAF)**: proteção para `ACTION_OPEN_DOCUMENT` e `ACTION_OPEN_DOCUMENT_TREE` com fallback `ACTION_GET_CONTENT` e navegadores integrados, resolução direta zero-copy com cópia em segundo plano, ponte SSE `action` -> `StormAndroid.onAction`, localização Android em 16 idiomas, extração de forwarder e caminhos APK corrigidos.
- 🌟 **RuTracker, catálogo e núcleo Rust**: DoH Cloudflare/Google, espelhos, login CP1251, WebView2 Turnstile com DPAPI, múltiplos slots, migração `9.0.1`, compressão `multi-content` `NSZ`/`XCZ` corrigida, scanner LAN (`c.host`), metadados NRO forwarder, sobreposição `titledb.json` e suporte 3DS em `enqueue_audit_fixes`.
- 🌟 **Segurança, estabilidade e padrões STORM**: `/api/cover` exige sessão, `serve_range_file` em `spawn_blocking`, remoção de `.unwrap()` em HTTP, proteção CRLF FTP `STOR`, higienização de nomes, novos testes unitários, fonte `Century Gothic` (11ª padrão), ajustes de caixa em `en`/`ru` e correções no `StormInstaller` (`L10n["hi"]`, `STORM CERTIFICATE`, `bodyPanel` opaco, prefixo `STORM `, logotipos).

</div>

</details>

<details>

<summary><b>Tiếng Việt</b></summary>

<div>

### 🚀 Thay đổi và cải tiến chính

- 🌟 **Giao diện di động thích ứng (Luật 67)**: ngăn kéo bên mờ đục có `#sidebarScrim` (hỗ trợ RTL), tách trạng thái `mobileDrawerOpen`, thanh tiêu đề và chân trang không bị cắt ở `360px-412px`, hỗ trợ `env(safe-area-inset-*)`, ẩn nút cửa sổ desktop trên Android và nút Quay lại đóng modal/ngăn kéo.
- 🌟 **Android Issue #3 (Redmi 10C / No-SAF)**: bảo vệ `ACTION_OPEN_DOCUMENT` và `ACTION_OPEN_DOCUMENT_TREE` với dự phòng `ACTION_GET_CONTENT` và trình duyệt tệp/thư mục tích hợp, phân giải đường dẫn zero-copy kèm sao chép nền, nối cầu SSE `action` -> `StormAndroid.onAction`, bản địa hóa Android 16 ngôn ngữ, giải nén forwarder và sửa đường dẫn cập nhật APK.
- 🌟 **RuTracker, danh mục và lõi Rust**: DoH Cloudflare/Google, mirror, đăng nhập CP1251, WebView2 Turnstile với DPAPI, nhiều slot trò chơi, di chuyển cấu hình `9.0.1`, sửa nén `multi-content` `NSZ`/`XCZ`, quét LAN (`c.host`), siêu dữ liệu NRO forwarder, lớp phủ `titledb.json` và hỗ trợ 3DS trong `enqueue_audit_fixes`.
- 🌟 **Bảo mật, ổn định và chuẩn STORM**: xác thực phiên cho `/api/cover`, chạy `serve_range_file` trong `spawn_blocking`, bỏ `.unwrap()` khỏi HTTP handler, chống chèn CRLF FTP `STOR`, làm sạch tên tệp tải về, bổ sung unit test, thêm font `Century Gothic` (mặc định thứ 11), chuẩn hóa chữ hoa `en`/`ru` và sửa `StormInstaller` (`L10n["hi"]`, `STORM CERTIFICATE`, `bodyPanel` đục, tiền tố `STORM `, logo).

</div>

</details>

<details>

<summary><b>Беларуская</b></summary>

<div>

### 🚀 Галоўныя змены і паляпшэнні

- 🌟 **Адаптыўны мабільны інтэрфейс (Закон 67)**: непразрыстая высоўная шторка з `#sidebarScrim` (уключаючы RTL), асобны стан `mobileDrawerOpen`, шапка і футар без абрэзкі на `360px-412px`, улік `env(safe-area-inset-*)`, схаваныя дэсктопныя кнопкі на Android і кнопка «Назад» для закрыцця модалак і шторкі.
- 🌟 **Android Issue #3 (Redmi 10C / No-SAF)**: абарона `ACTION_OPEN_DOCUMENT` і `ACTION_OPEN_DOCUMENT_TREE` з fallback на `ACTION_GET_CONTENT` і ўбудаваны праваднік, zero-copy прамыя шляхі з фонавым капіраваннем, мост SSE `action` -> `StormAndroid.onAction`, 16 моў натыўных дыялогаў і апавяшчэнняў Android, распакоўка forwarder і шляхі абнаўлення APK.
- 🌟 **RuTracker, каталог і ядро Rust**: DoH Cloudflare/Google, люстэркі, уваход CP1251, WebView2 Turnstile з DPAPI, мульты-слоты, міграцыя `9.0.1`, выпраўленне `multi-content` `NSZ`/`XCZ`, LAN-сканер (`c.host`), метададзеныя NRO-форвардара, накладанне `titledb.json` і фармат 3DS у `enqueue_audit_fixes`.
- 🌟 **Бяспека, стабільнасць і стандарты STORM**: аўтарызацыя для `/api/cover`, `spawn_blocking` у `serve_range_file`, прыбраны `.unwrap()` у HTTP, CRLF-абарона FTP `STOR`, санітызацыя імёнаў файлаў, новыя unit-тэсты, шрыфт `Century Gothic` (11-ы па змаўчанні), выпраўленне рэгістра `en`/`ru` і `StormInstaller` (`L10n["hi"]`, `STORM CERTIFICATE`, непразрысты `bodyPanel`, прэфіксы `STORM `, лагатыпы).

</div>

</details>

<details>

<summary><b>Русский</b></summary>

<div>

### 🚀 Ключевые изменения и улучшения

- 🌟 **Адаптивный мобильный интерфейс (Закон 67)**: непрозрачная выдвижная шторка с затемненной подложкой `#sidebarScrim` (включая RTL), раздельное состояние `mobileDrawerOpen`, адаптивная шапка и футер без обрезки на `360px-412px`, учет `env(safe-area-inset-*)`, скрытие десктопных кнопок окна и рамок ресайза на Android, поддержка кнопки «Назад» для закрытия модалок и шторки.
- 🌟 **Android Issue #3 (Redmi 10C / No-SAF)**: защита вызовов `ACTION_OPEN_DOCUMENT` и `ACTION_OPEN_DOCUMENT_TREE` с fallback на `ACTION_GET_CONTENT` и встроенный файловый/папочный проводник; zero-copy разрешение прямых путей с фоновым копированием fallback-URI (без зависаний UI-потока на многогигабайтных файлах); восстановлен SSE-мост `action` -> `StormAndroid.onAction`, локализация нативных диалогов и уведомлений на 16 языков, распаковка шаблонов forwarder и исправленный путь APK-обновлений в `StormApkFileProvider`.
- 🌟 **RuTracker, каталоги и ядро Rust**: резолвер DoH Cloudflare/Google, зеркала, вход с CP1251, WebView2 Turnstile с DPAPI, мульти-слоты, парсинг постеров и комментариев, паритет миграции `9.0.1`, исправлены `multi-content` в `NSZ`/`XCZ`, LAN-сканер (`c.host`), метаданные NRO-форвардера, загрузка `titledb.json` поверх встроенной БД и выбор формата 3DS в `enqueue_audit_fixes`.
- 🌟 **Безопасность, стабильность и стандарты STORM**: `/api/cover` переведен под сессионную авторизацию, `serve_range_file` вынесен в `spawn_blocking`, убраны `.unwrap()` из HTTP-обработчиков, добавлена CRLF-защита FTP `STOR` и санитизация имен облачных загрузок, добавлены unit-тесты для `web.rs`, `console_sender.rs`, `ipc.rs` и `tasks.rs`; добавлен шрифт `Century Gothic` (11-й слот по умолчанию), поправлен Sentence case в `en`/`ru`, исправлены `L10n["hi"]`, `STORM CERTIFICATE`, непрозрачный `bodyPanel`, префиксы `STORM ` в списке тем и размещение логотипов в `StormInstaller`.

</div>

</details>

<details>

<summary><b>Українська</b></summary>

<div>

### 🚀 Ключові зміни та покращення

- 🌟 **Адаптивний мобільний інтерфейс (Закон 67)**: непрозора висувна шторка з `#sidebarScrim` (включно з RTL), окремий стан `mobileDrawerOpen`, шапка і футер без обрізання на `360px-412px`, врахування `env(safe-area-inset-*)`, приховані десктопні кнопки на Android та кнопка «Назад» для закриття модалок і шторки.
- 🌟 **Android Issue #3 (Redmi 10C / No-SAF)**: захист `ACTION_OPEN_DOCUMENT` і `ACTION_OPEN_DOCUMENT_TREE` з fallback на `ACTION_GET_CONTENT` і вбудований провідник, zero-copy прямі шляхи з фоновим копіюванням, міст SSE `action` -> `StormAndroid.onAction`, локалізація Android на 16 мов, розпакування forwarder і виправлені шляхи APK-оновлень.
- 🌟 **RuTracker, каталог і ядро Rust**: DoH Cloudflare/Google, дзеркала, вхід CP1251, WebView2 Turnstile з DPAPI, мульти-слоти, міграція `9.0.1`, виправлено `multi-content` `NSZ`/`XCZ`, LAN-сканер (`c.host`), метадані NRO-форвардера, накладання `titledb.json` і формат 3DS у `enqueue_audit_fixes`.
- 🌟 **Безпека, стабільність і стандарти STORM**: авторизація для `/api/cover`, `spawn_blocking` у `serve_range_file`, прибрано `.unwrap()` у HTTP, CRLF-захист FTP `STOR`, санітизація імен файлів, нові unit-тести, шрифт `Century Gothic` (11-й за замовчуванням), виправлено регістр `en`/`ru` та `StormInstaller` (`L10n["hi"]`, `STORM CERTIFICATE`, непрозорий `bodyPanel`, префікси `STORM `, логотипи).

</div>

</details>

<details>

<summary><b>اردو</b></summary>

<div dir="rtl">

### 🚀 اہم تبدیلیاں اور بہتری

- 🌟 **موبائل کے لیے موافق انٹرفیس (قانون 67)**: غیر شفاف سلائیڈنگ سائیڈ بار `#sidebarScrim` کے ساتھ (RTL سمیت)، الگ `mobileDrawerOpen` حالت، `360px-412px` پر بغیر کٹے ہیڈر اور فوٹر، `env(safe-area-inset-*)` سپورٹ اور Android پر ڈیسک ٹاپ بٹن چھپائے گئے۔
- 🌟 **Android Issue #3 (Redmi 10C / No-SAF)**: `ACTION_OPEN_DOCUMENT` اور `ACTION_OPEN_DOCUMENT_TREE` کی حفاظت، `ACTION_GET_CONTENT` اور بلٹ ان فائل/فولڈر براؤزر فال بیک، zero-copy ڈائریکٹ پاتھ کے ساتھ پس منظر میں کاپی، SSE `action` -> `StormAndroid.onAction` برج، 16 زبانوں میں مقامی Android ڈائیلاگز اور APK اپ ڈیٹ پاتھ کی اصلاح۔
- 🌟 **RuTracker، کیٹلاگ اور Rust کور**: Cloudflare/Google DoH، مرر فال بیک، CP1251 لاگ ان، WebView2 Turnstile اور DPAPI، ملٹی سلاٹس، `9.0.1` مائیگریشن، `multi-content` `NSZ`/`XCZ` کی اصلاح، LAN سکینر (`c.host`)، NRO میٹاڈیٹا، `titledb.json` اوورلے اور 3DS `enqueue_audit_fixes`۔
- 🌟 **سیکیورٹی، استحکام اور STORM معیارات**: `/api/cover` سیشن آتھ، `serve_range_file` میں `spawn_blocking`، HTTP سے `.unwrap()` ہٹائے گئے، FTP CRLF تحفظ، فائل نام صفائی، نئے یونٹ ٹیسٹ، `Century Gothic` (11 واں ڈیفالٹ فونٹ)، اور `StormInstaller` کی اصلاحات (`L10n["hi"]`، `STORM CERTIFICATE`، لوگوز)۔

</div>

</details>

<details>

<summary><b>العربية</b></summary>

<div dir="rtl">

### 🚀 أبرز التغييرات والتحسينات

- 🌟 **واجهة جوال متجاوبة (القانون 67)**: قائمة جانبية معتمة مع `#sidebarScrim` (مع دعم RTL)، حالة `mobileDrawerOpen` مستقلة، شريط علوي وتذييل دون قص عند `360px-412px`، دعم `env(safe-area-inset-*)` وإخفاء أزرار سطح المكتب على Android ودعم زر الرجوع.
- 🌟 **Android Issue #3 (Redmi 10C / No-SAF)**: حماية `ACTION_OPEN_DOCUMENT` و`ACTION_OPEN_DOCUMENT_TREE` مع بديل `ACTION_GET_CONTENT` ومتصفح ملفات ومجلدات مدمج، دقة مسار مباشر zero-copy مع نسخ خلفي، جسر SSE `action` -> `StormAndroid.onAction`، تعريب Android بـ 16 لغة واستخراج ملفات forwarder وإصلاح مسارات APK.
- 🌟 **RuTracker والفهرس ونواة Rust**: DoH من Cloudflare/Google، مرايا احتياطية، تسجيل دخول CP1251، WebView2 Turnstile مع DPAPI، خانات متعددة، ترحيل `9.0.1`، إصلاح ضغط `multi-content` `NSZ`/`XCZ`، ماسح LAN (`c.host`)، بيانات NRO forwarder، دمج `titledb.json` ودعم 3DS في `enqueue_audit_fixes`.
- 🌟 **الأمان والاستقرار ومعايير STORM**: حماية `/api/cover` بالمصادقة، نقل `serve_range_file` إلى `spawn_blocking`، إزالة `.unwrap()` من معالجات HTTP، حماية CRLF لـ FTP `STOR`، تعقيم أسماء الملفات، اختبارات وحدة جديدة، خط `Century Gothic` (الحادي عشر الافتراضي)، وتحديثات `StormInstaller` (`L10n["hi"]` و`STORM CERTIFICATE` والشعارات).

</div>

</details>

<details>

<summary><b>हिन्दी</b></summary>

<div>

### 🚀 मुख्य बदलाव और सुधार

- 🌟 **रिस्पॉन्सिव मोबाइल UI (नियम 67)**: अपारदर्शी स्लाइडिंग ड्रॉअर और `#sidebarScrim` (RTL सहित), अलग `mobileDrawerOpen` स्थिति, `360px-412px` पर बिना कटे हेडर और फुटर, `env(safe-area-inset-*)` समर्थन, Android पर डेस्कटॉप विंडो बटन छिपाए गए और बैक बटन द्वारा मोडल/ड्रॉअर बंद करने की सुविधा।
- 🌟 **Android Issue #3 (Redmi 10C / No-SAF)**: `ACTION_OPEN_DOCUMENT` और `ACTION_OPEN_DOCUMENT_TREE` के लिए `ACTION_GET_CONTENT` और इनबिल्ट फ़ाइल/फ़ोल्डर ब्राउज़र फ़ॉलबैक, zero-copy डायरेक्ट पाथ और बैकग्राउंड कॉपी, SSE `action` -> `StormAndroid.onAction` ब्रिज, 16 भाषाओं में Android डायलॉग/सूचनाएँ, forwarder निष्कर्षण और APK अपडेट पाथ सुधार।
- 🌟 **RuTracker, कैटलॉग और Rust कोर**: Cloudflare/Google DoH, मिरर फ़ॉलबैक, CP1251 लॉगिन, WebView2 Turnstile और DPAPI, मल्टी-स्लॉट्स, `9.0.1` माइग्रेशन, `multi-content` `NSZ`/`XCZ` सुधार, LAN स्कैनर (`c.host`), NRO मेटाडेटा, `titledb.json` ओवरले और 3DS `enqueue_audit_fixes`।
- 🌟 **सुरक्षा, स्थिरता और STORM मानक**: `/api/cover` पर सेशन ऑथ, `serve_range_file` के लिए `spawn_blocking`, HTTP हैंडलर से `.unwrap()` हटाए गए, FTP CRLF सुरक्षा, फ़ाइल नाम सैनिटाइज़ेशन, नए यूनिट टेस्ट, `Century Gothic` (11वां डिफ़ॉल्ट फ़ॉन्ट), और `StormInstaller` सुधार (`L10n["hi"]`, `STORM CERTIFICATE`, लोगो प्लेसमेंट)।

</div>

</details>

<details>

<summary><b>বাংলা</b></summary>

<div>

### 🚀 প্রধান পরিবর্তন ও উন্নতি

- 🌟 **রেসপন্সিভ মোবাইল UI (আইন 67)**: অস্বচ্ছ স্লাইডিং ড্রয়ার ও `#sidebarScrim` (RTL সহ), আলাদা `mobileDrawerOpen` অবস্থা, `360px-412px`-এ কাটা ছাড়া হেডার ও ফুটার, `env(safe-area-inset-*)` সমর্থন, Android-এ ডেস্কটপ বাটন লুকানো এবং ব্যাক বাটনে মোডাল/ড্রয়ার বন্ধ।
- 🌟 **Android Issue #3 (Redmi 10C / No-SAF)**: `ACTION_OPEN_DOCUMENT` ও `ACTION_OPEN_DOCUMENT_TREE`-এ `ACTION_GET_CONTENT` ও বিল্ট-ইন ফাইল/ফোল্ডার ব্রাউজার ফলব্যাক, zero-copy ডিরেক্ট পাথ ও ব্যাকগ্রাউন্ড কপি, SSE `action` -> `StormAndroid.onAction` ব্রিজ, 16 ভাষায় নেটিভ Android ডায়ালগ, forwarder এক্সট্র্যাকশন ও APK আপডেট পাথ ঠিক করা হয়েছে।
- 🌟 **RuTracker, ক্যাটালগ ও Rust কোর**: Cloudflare/Google DoH, মিরর ফলব্যাক, CP1251 লগইন, WebView2 Turnstile ও DPAPI, মাল্টি-স্লট, `9.0.1` মাইগ্রেশন, `multi-content` `NSZ`/`XCZ` ঠিক করা, LAN স্ক্যানার (`c.host`), NRO মেটাডেটা, `titledb.json` ওভারলে ও 3DS `enqueue_audit_fixes`।
- 🌟 **নিরাপত্তা, স্থিতিশীলতা ও STORM মান**: `/api/cover`-এ সেশন অথ, `serve_range_file`-এ `spawn_blocking`, HTTP থেকে `.unwrap()` অপসারণ, FTP CRLF সুরক্ষা, ফাইলের নাম স্যানিটাইজেশন, নতুন ইউনিট টেস্ট, `Century Gothic` (11তম ডিফল্ট ফন্ট) ও `StormInstaller` ফিক্স (`L10n["hi"]`, `STORM CERTIFICATE`, লোগো)।

</div>

</details>

<details>

<summary><b>日本語</b></summary>

<div>

### 🚀 主な変更点と改善

- 🌟 **レスポンシブモバイル UI (ルール 67)**: 不透明なスライド式ドロワーと `#sidebarScrim` (RTL 対応)、`mobileDrawerOpen` 状態の分離、`360px-412px` での見切れ防止ヘッダー/フッター、`env(safe-area-inset-*)` 対応、Android でのデスクトップ操作ボタン非表示、戻るボタンによるモーダル/ドロワー終了。
- 🌟 **Android Issue #3 (Redmi 10C / No-SAF)**: `ACTION_OPEN_DOCUMENT` および `ACTION_OPEN_DOCUMENT_TREE` に `ACTION_GET_CONTENT` と内蔵ファイル/フォルダブラウザのフォールバックを追加、zero-copy 直接解決とバックグラウンドコピー、SSE `action` -> `StormAndroid.onAction` ブリッジ、16言語ネイティブダイアログ、forwarder 展開および APK 更新パス修正。
- 🌟 **RuTracker・カタログ・Rust コア**: Cloudflare/Google DoH、ミラー切替、CP1251 ログイン、WebView2 Turnstile + DPAPI、マルチスロット、`9.0.1` 移行、`multi-content` `NSZ`/`XCZ` 圧縮修正、LAN スキャナー (`c.host`)、NRO フォワーダーメタデータ、`titledb.json` オーバーレイ、`enqueue_audit_fixes` の 3DS 対応。
- 🌟 **セキュリティ・安定性・STORM 標準**: `/api/cover` の認証必須化、`serve_range_file` の `spawn_blocking` 化、HTTP の `.unwrap()` 除去、FTP `STOR` CRLF 対策、ファイル名サニタイズ、新規ユニットテスト、`Century Gothic` (11番目既定フォント)、`en`/`ru` 表記修正、`StormInstaller` 修正 (`L10n["hi"]`、`STORM CERTIFICATE`、不透明 `bodyPanel`、ロゴ配置)。

</div>

</details>

<details>

<summary><b>简体中文</b></summary>

<div>

### 🚀 主要变更与改进

- 🌟 **响应式移动端界面 (规则 67)**：不透明侧滑抽屉与 `#sidebarScrim` 遮罩 (含 RTL)、独立的 `mobileDrawerOpen` 状态、`360px-412px` 下无裁切的顶栏与底栏、支持 `env(safe-area-inset-*)`、Android 下隐藏桌面窗口按钮并支持返回键关闭弹窗/抽屉。
- 🌟 **Android Issue #3 (Redmi 10C / No-SAF)**：保护 `ACTION_OPEN_DOCUMENT` 与 `ACTION_OPEN_DOCUMENT_TREE`，回退至 `ACTION_GET_CONTENT` 与内置文件/文件夹浏览器；直连 zero-copy 路径与后台拷贝；接通 SSE `action` -> `StormAndroid.onAction` 桥接、16 语言原生 Android 弹窗/通知、forwarder 解包与 APK 更新路径修复。
- 🌟 **RuTracker、目录与 Rust 核心**：Cloudflare/Google DoH、镜像回退、CP1251 登录、WebView2 Turnstile 与 DPAPI、多槽位、`9.0.1` 配置迁移、修复 `multi-content` `NSZ`/`XCZ` 压缩、LAN 扫描 (`c.host`)、NRO 转发器元数据、`titledb.json` 叠加与 3DS `enqueue_audit_fixes`。
- 🌟 **安全、稳定性与 STORM 标准**：`/api/cover` 需会话鉴权、`serve_range_file` 使用 `spawn_blocking`、移除 HTTP `.unwrap()`、FTP `STOR` CRLF 防护、下载文件名净化、新增单元测试、添加默认第 11 款字体 `Century Gothic`、修正 `en`/`ru` 大小写及 `StormInstaller` (`L10n["hi"]`、`STORM CERTIFICATE`、不透明 `bodyPanel`、徽标位置)。

</div>

</details>

<details>

<summary><b>📦 Файлы и вложения к релизу (нажмите, чтобы развернуть)</b></summary>

- 📁 **Прикрепленные файлы**: `STORM_SWITCH_BOX_10.2.0_Setup.exe`, `STORM_SWITCH_BOX_10.2.0_Portable.zip`, `STORM_SWITCH_BOX_10.2.0.apk` доступны в секции **Assets** ниже.
- 🛡️ **Контроль целостности**: Все бинарные файлы собраны из официального исходного кода, подписаны и проверены автотестами перед публикацией.
- 💻 **Установка**: Скачайте установщик, портативный архив или APK из списка Assets.

</details>
