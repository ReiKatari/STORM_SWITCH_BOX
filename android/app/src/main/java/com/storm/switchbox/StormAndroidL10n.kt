package com.storm.switchbox

import java.util.Locale

/**
 * 16-language localization table for native Android dialogs, toasts,
 * built-in No-SAF file/folder browser, and foreground service notifications.
 */
object StormAndroidL10n {
    private const val K_BG_CHANNEL = 0
    private const val K_BG_RUNNING = 1
    private const val K_BG_READY = 2
    private const val K_BG_ACTIVE = 3
    private const val K_PAUSE = 4
    private const val K_RESUME = 5
    private const val K_STOP = 6
    private const val K_CF_TITLE = 7
    private const val K_CF_SAVED = 8
    private const val K_CLOSE = 9
    private const val K_COPIED = 10
    private const val K_PICK_FILES = 11
    private const val K_PICK_FOLDER = 12
    private const val K_SELECT_HERE = 13
    private const val K_CONFIRM = 14
    private const val K_CANCEL = 15
    private const val K_STORAGE = 16
    private const val K_NO_SAF_FALLBACK = 17
    private const val K_IMPORTING = 18
    private const val K_EMPTY_DIR = 19
    private const val K_INSUFFICIENT_SPACE = 20
    private const val K_STORAGE_PERM_TITLE = 21
    private const val K_STORAGE_PERM_MSG = 22
    private const val K_OPEN_SETTINGS = 23
    private const val K_SAF_UNRESOLVABLE = 24
    private const val K_SECONDARY_SD_RO = 25
    private const val K_STARTUP_ERR_TITLE = 26
    private const val K_STARTUP_ERR_MSG = 27
    private const val K_RETRY = 28
    private const val K_WEBVIEW_RELOADING = 29
    private const val K_WEBVIEW_OUTDATED_TITLE = 30
    private const val K_WEBVIEW_OUTDATED_MSG = 31
    private const val K_UNKNOWN_SOURCES_TITLE = 32
    private const val K_UNKNOWN_SOURCES_MSG = 33
    private const val K_OPEN_IN_BROWSER = 34

    private val table: Map<String, Array<String>> = mapOf(
        "de" to arrayOf(
            "Hintergrundaufgaben",
            "Läuft im Hintergrund",
            "Bereit im Hintergrund",
            "Aktiv",
            "Pause",
            "Fortsetzen",
            "Stopp",
            "Cloudflare-Prüfung",
            "Cloudflare-Cookies gespeichert",
            "Schließen",
            "Kopiert",
            "Dateien auswählen",
            "Ordner auswählen",
            "Diesen Ordner wählen",
            "Auswählen",
            "Abbrechen",
            "Speicher",
            "System-Dateiauswahl fehlt - interner Browser",
            "Dateien werden vorbereitet...",
            "Ordner ist leer",
            "Nicht genügend Speicherplatz für %1\$s (benötigt %2\$d MiB, verfügbar %3\$d MiB)",
            "Speicherzugriff erlauben",
            "Für direkten Zugriff auf Spiele, Schlüssel und den Katalog im internen Speicher benötigt STORM SWITCH BOX die Berechtigung für alle Dateien. Sie können dies jederzeit später in den Einstellungen aktivieren.",
            "Einstellungen öffnen",
            "Der ausgewählte Ordner konnte nicht als beschreibbarer Pfad aufgelöst werden. Bitte wählen Sie einen lokalen Ordner.",
            "Hinweis: Die externe SD-Karte ist unter Android 5-10 möglicherweise schreibgeschützt für direkte Dateivorgänge.",
            "Fehler beim Starten des Dienstes",
            "Der lokale STORM SWITCH BOX-Dienst konnte nicht gestartet werden.",
            "Erneut versuchen",
            "WebView-Prozess wurde neu gestartet - Oberfläche wird geladen...",
            "Veraltete Android System WebView",
            "Ihre WebView-Version (Chromium %1\$d) ist veraltet. Bitte aktualisieren Sie Android System WebView im Play Store für volle Kompatibilität.",
            "Installation aus unbekannten Quellen",
            "Bitte erlauben Sie STORM SWITCH BOX das Installieren von APK-Updates in den Systemeinstellungen.",
            "Im Browser öffnen"
        ),
        "en" to arrayOf(
            "Background tasks",
            "Running in background",
            "Ready in background",
            "Active",
            "Pause",
            "Resume",
            "Stop",
            "Cloudflare verification",
            "Cloudflare cookies saved",
            "Close",
            "Copied",
            "Select files",
            "Select folder",
            "Select this folder",
            "Select",
            "Cancel",
            "Storage",
            "System picker unavailable - built-in browser",
            "Preparing selected files...",
            "Folder is empty",
            "Insufficient free space for %1\$s (need %2\$d MiB, available %3\$d MiB)",
            "Allow storage access",
            "To read and write ROMs, keys, and catalog folders directly in shared storage, STORM SWITCH BOX can use All Files Access. You can continue with private storage and enable this later.",
            "Open settings",
            "Selected folder could not be resolved to a writable local directory. Please pick another folder.",
            "Notice: Secondary SD card paths may be read-only for direct native writes on Android 5-10.",
            "Startup error",
            "Failed to start the local STORM SWITCH BOX engine.",
            "Retry",
            "WebView renderer stopped - reloading interface...",
            "Outdated Android System WebView",
            "Detected an older WebView engine (Chromium %1\$d). Updating Android System WebView is recommended for full compatibility.",
            "Allow app installs",
            "Please allow STORM SWITCH BOX to install APK updates from unknown sources in system settings.",
            "Open in browser"
        ),
        "es" to arrayOf(
            "Tareas en segundo plano",
            "Ejecutando en segundo plano",
            "Listo en segundo plano",
            "Activo",
            "Pausa",
            "Reanudar",
            "Detener",
            "Verificación de Cloudflare",
            "Cookies de Cloudflare guardadas",
            "Cerrar",
            "Copiado",
            "Seleccionar archivos",
            "Seleccionar carpeta",
            "Usar esta carpeta",
            "Seleccionar",
            "Cancelar",
            "Almacenamiento",
            "Sin selector SAF - explorador integrado",
            "Preparando archivos...",
            "La carpeta está vacía",
            "Espacio libre insuficiente para %1\$s (requiere %2\$d MiB, disponible %3\$d MiB)",
            "Permitir acceso al almacenamiento",
            "Para acceder directamente a juegos, claves y carpetas en el almacenamiento compartido, STORM SWITCH BOX puede usar el acceso a todos los archivos. Puede activarlo más tarde.",
            "Abrir ajustes",
            "No se pudo resolver la carpeta seleccionada a un directorio local con permiso de escritura. Elija otra carpeta.",
            "Aviso: La tarjeta SD secundaria puede ser de solo lectura para escritura directa en Android 5-10.",
            "Error de inicio",
            "No se pudo iniciar el motor local de STORM SWITCH BOX.",
            "Reintentar",
            "El proceso WebView se detuvo - recargando interfaz...",
            "Android System WebView desactualizado",
            "Se detectó una versión antigua de WebView (Chromium %1\$d). Se recomienda actualizar Android System WebView para mayor compatibilidad.",
            "Permitir instalación de APK",
            "Habilite el permiso para instalar actualizaciones APK en los ajustes del sistema.",
            "Abrir en el navegador"
        ),
        "fr" to arrayOf(
            "Tâches en arrière-plan",
            "Exécution en arrière-plan",
            "Prêt en arrière-plan",
            "Actif",
            "Pause",
            "Reprendre",
            "Arrêter",
            "Vérification Cloudflare",
            "Cookies Cloudflare enregistrés",
            "Fermer",
            "Copié",
            "Choisir des fichiers",
            "Choisir un dossier",
            "Utiliser ce dossier",
            "Choisir",
            "Annuler",
            "Stockage",
            "Sélecteur SAF absent - navigateur intégré",
            "Préparation des fichiers...",
            "Dossier vide",
            "Espace libre insuffisant pour %1\$s (requis %2\$d MiB, disponible %3\$d MiB)",
            "Autoriser l'accès au stockage",
            "Pour accéder directement aux jeux, clés et dossiers sur le stockage partagé, STORM SWITCH BOX peut utiliser l'accès à tous les fichiers. Vous pouvez l'activer plus tard.",
            "Ouvrir les paramètres",
            "Impossible de résoudre le dossier sélectionné vers un répertoire local accessible en écriture. Veuillez choisir un autre dossier.",
            "Remarque : La carte SD secondaire peut être en lecture seule pour l'écriture directe sous Android 5-10.",
            "Erreur de démarrage",
            "Impossible de démarrer le moteur local STORM SWITCH BOX.",
            "Réessayer",
            "Le moteur WebView s'est arrêté - rechargement de l'interface...",
            "Android System WebView obsolète",
            "Une ancienne version de WebView a été détectée (Chromium %1\$d). La mise à jour d'Android System WebView est recommandée.",
            "Autoriser l'installation d'APK",
            "Veuillez autoriser STORM SWITCH BOX à installer des mises à jour APK dans les paramètres système.",
            "Ouvrir dans le navigateur"
        ),
        "it" to arrayOf(
            "Attività in background",
            "In esecuzione in background",
            "Pronto in background",
            "Attivo",
            "Pausa",
            "Riprendi",
            "Ferma",
            "Verifica Cloudflare",
            "Cookie Cloudflare salvati",
            "Chiudi",
            "Copiato",
            "Seleziona file",
            "Seleziona cartella",
            "Usa questa cartella",
            "Seleziona",
            "Annulla",
            "Memoria",
            "Selettore SAF assente - browser integrato",
            "Preparazione dei file...",
            "Cartella vuota",
            "Spazio libero insufficiente per %1\$s (richiesti %2\$d MiB, disponibili %3\$d MiB)",
            "Consenti accesso alla memoria",
            "Per accedere direttamente a giochi, chiavi e cartelle nella memoria condivisa, STORM SWITCH BOX può usare l'accesso a tutti i file. Puoi attivarlo anche in seguito.",
            "Apri impostazioni",
            "Impossibile risolvere la cartella selezionata in una directory locale scrivibile. Seleziona un'altra cartella.",
            "Avviso: La scheda SD secondaria potrebbe essere di sola lettura per la scrittura diretta su Android 5-10.",
            "Errore di avvio",
            "Impossibile avviare il motore locale di STORM SWITCH BOX.",
            "Riprova",
            "Il renderer WebView si è arrestato - ricaricamento interfaccia...",
            "Android System WebView obsoleto",
            "Rilevata una versione precedente di WebView (Chromium %1\$d). Si consiglia di aggiornare Android System WebView.",
            "Consenti installazione APK",
            "Abilita il permesso per installare aggiornamenti APK nelle impostazioni di sistema.",
            "Apri nel browser"
        ),
        "pt-BR" to arrayOf(
            "Tarefas em segundo plano",
            "Executando em segundo plano",
            "Pronto em segundo plano",
            "Ativo",
            "Pausar",
            "Retomar",
            "Parar",
            "Verificação Cloudflare",
            "Cookies Cloudflare salvos",
            "Fechar",
            "Copiado",
            "Selecionar arquivos",
            "Selecionar pasta",
            "Usar esta pasta",
            "Selecionar",
            "Cancelar",
            "Armazenamento",
            "Seletor SAF ausente - navegador interno",
            "Preparando arquivos...",
            "Pasta vazia",
            "Espaço livre insuficiente para %1\$s (necessário %2\$d MiB, disponível %3\$d MiB)",
            "Permitir acesso ao armazenamento",
            "Para acessar jogos, chaves e pastas diretamente no armazenamento compartilhado, o STORM SWITCH BOX pode usar o acesso a todos os arquivos. Você pode ativar isso depois.",
            "Abrir configurações",
            "Não foi possível resolver a pasta selecionada para um diretório local gravável. Escolha outra pasta.",
            "Aviso: O cartão SD secundário pode ser somente leitura para gravação direta no Android 5-10.",
            "Erro ao iniciar",
            "Não foi possível iniciar o motor local do STORM SWITCH BOX.",
            "Tentar novamente",
            "O processo WebView parou - recarregando interface...",
            "Android System WebView desatualizado",
            "Versão antiga do WebView detectada (Chromium %1\$d). Recomenda-se atualizar o Android System WebView.",
            "Permitir instalação de APK",
            "Permita que o STORM SWITCH BOX instale atualizações APK nas configurações do sistema.",
            "Abrir no navegador"
        ),
        "vi" to arrayOf(
            "Tác vụ nền",
            "Đang chạy nền",
            "Sẵn sàng chạy nền",
            "Đang hoạt động",
            "Tạm dừng",
            "Tiếp tục",
            "Dừng",
            "Xác minh Cloudflare",
            "Đã lưu cookie Cloudflare",
            "Đóng",
            "Đã sao chép",
            "Chọn tệp",
            "Chọn thư mục",
            "Chọn thư mục này",
            "Chọn",
            "Hủy",
            "Bộ nhớ",
            "Thiếu SAF hệ thống - mở trình duyệt nội bộ",
            "Đang chuẩn bị tệp...",
            "Thư mục trống",
            "Không đủ dung lượng trống cho %1\$s (cần %2\$d MiB, còn %3\$d MiB)",
            "Cấp quyền truy cập bộ nhớ",
            "Để đọc và ghi trực tiếp trò chơi, khóa và thư mục trên bộ nhớ dùng chung, STORM SWITCH BOX có thể dùng quyền truy cập tất cả tệp. Bạn có thể bật sau.",
            "Mở cài đặt",
            "Không thể phân giải thư mục đã chọn thành đường dẫn cục bộ có thể ghi. Vui lòng chọn thư mục khác.",
            "Lưu ý: Thẻ SD phụ có thể chỉ đọc đối với thao tác ghi trực tiếp trên Android 5-10.",
            "Lỗi khởi động",
            "Không thể khởi động dịch vụ cục bộ STORM SWITCH BOX.",
            "Thử lại",
            "Tiến trình WebView đã dừng - đang tải lại giao diện...",
            "Android System WebView đã cũ",
            "Phát hiện phiên bản WebView cũ (Chromium %1\$d). Nên cập nhật Android System WebView để tương thích tốt hơn.",
            "Cho phép cài đặt APK",
            "Vui lòng cấp quyền cài đặt bản cập nhật APK cho STORM SWITCH BOX trong cài đặt hệ thống.",
            "Mở bằng trình duyệt"
        ),
        "be" to arrayOf(
            "Фонавыя задачы",
            "Працуе ў фоне",
            "Гатова ў фоне",
            "Актыўна",
            "Паўза",
            "Працягнуць",
            "Стоп",
            "Праверка Cloudflare",
            "Cookie Cloudflare захаваны",
            "Закрыць",
            "Скапіравана",
            "Выбраць файлы",
            "Выбраць папку",
            "Выбраць гэтую папку",
            "Выбраць",
            "Адмена",
            "Сховішча",
            "Сістэмны SAF адсутнічае - убудаваны праваднік",
            "Падрыхтоўка файлаў...",
            "Папка пустая",
            "Недастаткова вольнага месца для %1\$s (патрэбна %2\$d МіБ, даступна %3\$d МіБ)",
            "Дазволіць доступ да сховішча",
            "Для прамой працы з гульнямі, ключамі і папкамі ў агульным сховішчы STORM SWITCH BOX можа выкарыстоўваць доступ да ўсіх файлаў. Можна ўключыць пазней.",
            "Адкрыць налады",
            "Не ўдалося вызначыць выбраную папку як даступную для запісу. Выберыце іншую папку.",
            "Заўвага: Знешняя SD-карта на Android 5-10 можа быць даступная толькі для чытання.",
            "Памылка запуску",
            "Не ўдалося запусціць лакальны сэрвіс STORM SWITCH BOX.",
            "Паўтарыць",
            "Працэс WebView спыніўся - перазагрузка інтэрфейсу...",
            "Састарэлы Android System WebView",
            "Выяўлена старая версія WebView (Chromium %1\$d). Рэкамендуецца абнавіць Android System WebView.",
            "Дазволіць усталёўку APK",
            "Дазвольце STORM SWITCH BOX усталёўваць абнаўленні APK у наладах сістэмы.",
            "Адкрыць у браўзеры"
        ),
        "ru" to arrayOf(
            "Фоновые задачи",
            "Работает в фоне",
            "Готово в фоне",
            "Активно",
            "Пауза",
            "Продолжить",
            "Стоп",
            "Проверка Cloudflare",
            "Cookie Cloudflare сохранены",
            "Закрыть",
            "Скопировано",
            "Выбор файлов",
            "Выбор папки",
            "Выбрать эту папку",
            "Выбрать",
            "Отмена",
            "Накопитель",
            "Системный SAF недоступен - встроенный проводник",
            "Подготовка файлов...",
            "Папка пуста",
            "Недостаточно свободного места для %1\$s (нужно %2\$d МиБ, доступно %3\$d МиБ)",
            "Доступ к хранилищу",
            "Для прямой работы с играми, ключами и каталогом в общей памяти STORM SWITCH BOX может использовать доступ ко всем файлам. Вы можете продолжить с внутренней памятью приложения и включить доступ позже.",
            "Открыть настройки",
            "Не удалось определить выбранную папку как доступный для записи локальный каталог. Выберите другую папку.",
            "Внимание: внешняя SD-карта в Android 5-10 может быть доступна только для чтения при прямой записи.",
            "Ошибка запуска",
            "Не удалось запустить локальный движок STORM SWITCH BOX.",
            "Повторить",
            "Процесс WebView перезапущен - обновление интерфейса...",
            "Устаревший Android System WebView",
            "Обнаружена устаревшая версия WebView (Chromium %1\$d). Рекомендуется обновить Android System WebView для полной совместимости.",
            "Установка из неизвестных источников",
            "Разрешите STORM SWITCH BOX установку APK-обновлений в системных настройках.",
            "Открыть в браузере"
        ),
        "uk" to arrayOf(
            "Фонові завдання",
            "Працює у фоні",
            "Готово у фоні",
            "Активно",
            "Пауза",
            "Продовжити",
            "Стоп",
            "Перевірка Cloudflare",
            "Cookie Cloudflare збережено",
            "Закрити",
            "Скопійовано",
            "Вибрати файли",
            "Вибрати теку",
            "Вибрати цю теку",
            "Вибрати",
            "Скасувати",
            "Сховище",
            "Системний SAF недоступний - вбудований провідник",
            "Підготовка файлів...",
            "Тека порожня",
            "Недостатньо вільного місця для %1\$s (потрібно %2\$d МіБ, доступно %3\$d МіБ)",
            "Дозволити доступ до сховища",
            "Для прямої роботи з іграми, ключами та теками у спільному сховищі STORM SWITCH BOX може використовувати доступ до всіх файлів. Це можна увімкнути пізніше.",
            "Відкрити налаштування",
            "Не вдалося визначити вибрану теку як локальний каталог із правом запису. Виберіть іншу теку.",
            "Увага: зовнішня SD-картка в Android 5-10 може бути доступна лише для читання.",
            "Помилка запуску",
            "Не вдалося запустити локальний рушій STORM SWITCH BOX.",
            "Повторити",
            "Процес WebView зупинився - перезавантаження інтерфейсу...",
            "Застарілий Android System WebView",
            "Виявлено стару версію WebView (Chromium %1\$d). Рекомендується оновити Android System WebView.",
            "Дозволити встановлення APK",
            "Дозвольте STORM SWITCH BOX встановлювати оновлення APK у налаштуваннях системи.",
            "Відкрити у браузері"
        ),
        "ur" to arrayOf(
            "پس منظر کام",
            "پس منظر میں چل رہا ہے",
            "پس منظر میں تیار",
            "فعال",
            "وقفہ",
            "جاری رکھیں",
            "روکیں",
            "Cloudflare تصدیق",
            "Cloudflare کوکیز محفوظ ہو گئیں",
            "بند کریں",
            "کاپی ہو گیا",
            "فائلیں منتخب کریں",
            "فولڈر منتخب کریں",
            "یہ فولڈر منتخب کریں",
            "منتخب کریں",
            "منسوخ",
            "اسٹوریج",
            "سسٹم SAF دستیاب نہیں - بلٹ ان براؤزر",
            "فائلیں تیار کی جا رہی ہیں...",
            "فولڈر خالی ہے",
            "%1\$s کے لیے خالی جگہ ناکافی ہے (درکار %2\$d MiB، دستیاب %3\$d MiB)",
            "اسٹوریج تک رسائی کی اجازت دیں",
            "مشترکہ اسٹوریج میں گیمز، کیز اور فولڈرز تک براہ راست رسائی کے لیے STORM SWITCH BOX تمام فائلوں کی اجازت استعمال کر سکتا ہے۔ آپ بعد میں بھی اسے فعال کر سکتے ہیں۔",
            "ترتیبات کھولیں",
            "منتخب فولڈر قابل تحریر مقامی ڈائریکٹری کے طور پر حل نہیں ہو سکا۔ براہ کرم دوسرا فولڈر منتخب کریں۔",
            "انتباہ: Android 5-10 پر ثانوی SD کارڈ براہ راست لکھنے کے لیے صرف پڑھنے کے قابل ہو سکتا ہے۔",
            "اسٹارٹ اپ کی خرابی",
            "STORM SWITCH BOX مقامی سروس شروع کرنے میں ناکام رہا۔",
            "دوبارہ کوشش کریں",
            "WebView پراسیس رک گیا - انٹرفیس دوبارہ لوڈ ہو رہا ہے...",
            "پرانا Android System WebView",
            "پرانا WebView ورژن ملا (Chromium %1\$d)۔ مکمل مطابقت کے لیے Android System WebView اپ ڈیٹ کریں۔",
            "APK انسٹالیشن کی اجازت دیں",
            "سسٹم کی ترتیبات میں STORM SWITCH BOX کو APK اپ ڈیٹس انسٹال کرنے کی اجازت دیں۔",
            "براؤزر میں کھولیں"
        ),
        "ar" to arrayOf(
            "مهام الخلفية",
            "يعمل في الخلفية",
            "جاهز في الخلفية",
            "نشط",
            "إيقاف مؤقت",
            "استئناف",
            "إيقاف",
            "التحقق من Cloudflare",
            "تم حفظ ملفات تعريف Cloudflare",
            "إغلاق",
            "تم النسخ",
            "اختر الملفات",
            "اختر المجلد",
            "اختر هذا المجلد",
            "اختيار",
            "إلغاء",
            "التخزين",
            "محدد SAF غير متوفر - المتصفح المدمج",
            "جار تجهيز الملفات...",
            "المجلد فارغ",
            "مساحة التخزين غير كافية لـ %1\$s (المطلوب %2\$d MiB، المتاح %3\$d MiB)",
            "السماح بالوصول إلى التخزين",
            "للوصول المباشر إلى الألعاب والمفاتيح والمجلدات في التخزين المشترك، يمكن لـ STORM SWITCH BOX استخدام إذن الوصول إلى جميع الملفات. يمكنك تفعيله لاحقا.",
            "فتح الإعدادات",
            "تعذر تحويل المجلد المحدد إلى مسار محلي قابل للكتابة. يرجى اختيار مجلد آخر.",
            "تنبيه: قد تكون بطاقة SD الثانوية للقراءة فقط عند الكتابة المباشرة في Android 5-10.",
            "خطأ في التشغيل",
            "تعذر بدء المحرك المحلي لـ STORM SWITCH BOX.",
            "إعادة المحاولة",
            "توقفت عملية WebView - جار إعادة تحميل الواجهة...",
            "إصدار Android System WebView قديم",
            "تم اكتشاف إصدار قديم من WebView (Chromium %1\$d). يوصى بتحديث Android System WebView.",
            "السماح بتثبيت APK",
            "يرجى السماح لـ STORM SWITCH BOX بتثبيت تحديثات APK في إعدادات النظام.",
            "فتح في المتصفح"
        ),
        "hi" to arrayOf(
            "बैकग्राउंड कार्य",
            "बैकग्राउंड में चल रहा है",
            "बैकग्राउंड में तैयार",
            "सक्रिय",
            "रोकें",
            "जारी रखें",
            "बंद करें",
            "Cloudflare सत्यापन",
            "Cloudflare कुकीज़ सहेजी गईं",
            "बंद करें",
            "कॉपी किया गया",
            "फ़ाइलें चुनें",
            "फ़ोल्डर चुनें",
            "यह फ़ोल्डर चुनें",
            "चुनें",
            "रद्द करें",
            "स्टोरेज",
            "सिस्टम SAF उपलब्ध नहीं - इनबिल्ट ब्राउज़र",
            "फ़ाइलें तैयार हो रही हैं...",
            "फ़ोल्डर खाली है",
            "%1\$s के लिए पर्याप्त खाली स्थान नहीं है (आवश्यक %2\$d MiB, उपलब्ध %3\$d MiB)",
            "स्टोरेज एक्सेस की अनुमति दें",
            "साझा स्टोरेज में गेम, कुंजियां और फ़ोल्डर सीधे उपयोग करने के लिए STORM SWITCH BOX सभी फ़ाइलों की अनुमति ले सकता है। आप इसे बाद में भी चालू कर सकते हैं।",
            "सेटिंग्स खोलें",
            "चयनित फ़ोल्डर को लिखने योग्य स्थानीय निर्देशिका में नहीं बदला जा सका। कृपया दूसरा फ़ोल्डर चुनें।",
            "चेतावनी: Android 5-10 पर सेकेंडरी SD कार्ड सीधे लेखन के लिए केवल-पढ़ने योग्य हो सकता है।",
            "स्टार्टअप त्रुटि",
            "स्थानीय STORM SWITCH BOX इंजन प्रारंभ करने में विफल।",
            "पुनः प्रयास करें",
            "WebView प्रक्रिया रुक गई - इंटरफ़ेस फिर से लोड हो रहा है...",
            "पुराना Android System WebView",
            "पुराना WebView संस्करण मिला (Chromium %1\$d)। पूर्ण संगतता के लिए Android System WebView अपडेट करें।",
            "APK इंस्टॉल की अनुमति दें",
            "कृपया सिस्टम सेटिंग्स में STORM SWITCH BOX को APK अपडेट इंस्टॉल करने की अनुमति दें।",
            "ब्राउज़र में खोलें"
        ),
        "bn" to arrayOf(
            "ব্যাকগ্রাউন্ড কাজ",
            "ব্যাকগ্রাউন্ডে চলছে",
            "ব্যাকগ্রাউন্ডে প্রস্তুত",
            "সক্রিয়",
            "বিরতি",
            "চালিয়ে যান",
            "থামান",
            "Cloudflare যাচাই",
            "Cloudflare কুকিজ সংরক্ষিত",
            "বন্ধ করুন",
            "কপি হয়েছে",
            "ফাইল নির্বাচন",
            "ফোল্ডার নির্বাচন",
            "এই ফোল্ডার নির্বাচন",
            "নির্বাচন",
            "বাতিল",
            "স্টোরেজ",
            "সিস্টেম SAF নেই - বিল্ট-ইন ব্রাউজার",
            "ফাইল প্রস্তুত হচ্ছে...",
            "ফোল্ডার খালি",
            "%1\$s এর জন্য পর্যাপ্ত খালি জায়গা নেই (প্রয়োজন %2\$d MiB, উপলব্ধ %3\$d MiB)",
            "স্টোরেজ অ্যাক্সেসের অনুমতি দিন",
            "শেয়ার্ড স্টোরেজে গেম, কী এবং ফোল্ডার সরাসরি ব্যবহারের জন্য STORM SWITCH BOX সব ফাইলের অনুমতি ব্যবহার করতে পারে। আপনি পরেও এটি চালু করতে পারেন।",
            "সেটিংস খুলুন",
            "নির্বাচিত ফোল্ডারটি লেখার যোগ্য লোকাল ডিরেক্টরি হিসেবে সমাধান করা যায়নি। অনুগ্রহ করে অন্য ফোল্ডার নির্বাচন করুন।",
            "সতর্কতা: Android 5-10 এ সেকেন্ডারি SD কার্ড সরাসরি লেখার জন্য শুধু-পঠনযোগ্য হতে পারে।",
            "স্টার্টআপ ত্রুটি",
            "লোকাল STORM SWITCH BOX ইঞ্জিন চালু করা যায়নি।",
            "আবার চেষ্টা করুন",
            "WebView প্রসেস বন্ধ হয়েছে - ইন্টারফেস পুনরায় লোড হচ্ছে...",
            "পুরোনো Android System WebView",
            "পুরোনো WebView সংস্করণ পাওয়া গেছে (Chromium %1\$d)। সম্পূর্ণ সামঞ্জস্যের জন্য Android System WebView আপডেট করুন।",
            "APK ইনস্টলের অনুমতি দিন",
            "সিস্টেম সেটিংসে STORM SWITCH BOX কে APK আপডেট ইনস্টল করার অনুমতি দিন।",
            "ব্রাউজারে খুলুন"
        ),
        "ja" to arrayOf(
            "バックグラウンド処理",
            "バックグラウンドで実行中",
            "待機中",
            "実行中",
            "一時停止",
            "再開",
            "停止",
            "Cloudflare認証",
            "Cloudflare Cookieを保存しました",
            "閉じる",
            "コピーしました",
            "ファイルを選択",
            "フォルダを選択",
            "このフォルダを選択",
            "選択",
            "キャンセル",
            "ストレージ",
            "SAF非対応のため内蔵ブラウザを使用します",
            "ファイルを準備中...",
            "フォルダは空です",
            "%1\$s の空き容量が不足しています (必要 %2\$d MiB、空き %3\$d MiB)",
            "ストレージへのアクセスを許可",
            "共有ストレージのゲームやキー、フォルダへ直接アクセスするため、STORM SWITCH BOX は全ファイルアクセス権限を使用できます。後から設定することも可能です。",
            "設定を開く",
            "選択したフォルダを書き込み可能なローカルパスとして解決できませんでした。別のフォルダを選択してください。",
            "注意: Android 5-10 では外部 SD カードへの直接書き込みが制限される場合があります。",
            "起動エラー",
            "ローカルの STORM SWITCH BOX エンジンを起動できませんでした。",
            "再試行",
            "WebView プロセスが停止しました - UI を再読み込みしています...",
            "Android System WebView が古いです",
            "古い WebView (Chromium %1\$d) が検出されました。互換性のため Android System WebView の更新を推奨します。",
            "APK インストールを許可",
            "システム設定で STORM SWITCH BOX による APK アップデートのインストールを許可してください。",
            "ブラウザで開く"
        ),
        "zh" to arrayOf(
            "后台任务",
            "正在后台运行",
            "后台就绪",
            "进行中",
            "暂停",
            "继续",
            "停止",
            "Cloudflare 验证",
            "Cloudflare Cookie 已保存",
            "关闭",
            "已复制",
            "选择文件",
            "选择文件夹",
            "选择此文件夹",
            "选择",
            "取消",
            "存储",
            "系统 SAF 不可用 - 使用内置浏览器",
            "正在准备文件...",
            "文件夹为空",
            "%1\$s 可用空间不足 (需要 %2\$d MiB，可用 %3\$d MiB)",
            "允许访问存储",
            "为了直接读写共享存储中的游戏、密钥和目录，STORM SWITCH BOX 可以使用所有文件访问权限。您也可以稍后再开启。",
            "打开设置",
            "无法将所选文件夹解析为可写的本地目录，请选择其他文件夹。",
            "提示：在 Android 5-10 上，外置 SD 卡可能无法直接写入。",
            "启动错误",
            "无法启动本地 STORM SWITCH BOX 引擎。",
            "重试",
            "WebView 渲染进程已停止 - 正在重新加载界面...",
            "Android System WebView 版本过旧",
            "检测到较旧的 WebView (Chromium %1\$d)，建议更新 Android System WebView 以获得完整兼容性。",
            "允许安装 APK",
            "请在系统设置中允许 STORM SWITCH BOX 安装未知来源的 APK 更新。",
            "在浏览器中打开"
        )
    )

    fun detectOsLang(): String {
        val loc = Locale.getDefault().language.lowercase(Locale.ROOT)
        return when (loc) {
            "de", "en", "es", "fr", "it", "vi", "be", "ru", "uk", "ur", "ar", "hi", "bn", "ja", "zh" -> loc
            "pt" -> "pt-BR"
            else -> "en"
        }
    }

    private fun str(lang: String, idx: Int): String {
        val arr = table[lang] ?: table["en"]!!
        return arr.getOrElse(idx) { table["en"]!![idx] }
    }

    fun bgChannel(lang: String = detectOsLang()) = str(lang, K_BG_CHANNEL)
    fun bgRunning(lang: String = detectOsLang()) = str(lang, K_BG_RUNNING)
    fun bgReady(lang: String = detectOsLang()) = str(lang, K_BG_READY)
    fun bgActive(lang: String = detectOsLang(), count: Int, label: String) = "${str(lang, K_BG_ACTIVE)} ($count): $label"
    fun pause(lang: String = detectOsLang()) = str(lang, K_PAUSE)
    fun resume(lang: String = detectOsLang()) = str(lang, K_RESUME)
    fun stop(lang: String = detectOsLang()) = str(lang, K_STOP)
    fun cfTitle(lang: String = detectOsLang()) = str(lang, K_CF_TITLE)
    fun cfSaved(lang: String = detectOsLang()) = str(lang, K_CF_SAVED)
    fun close(lang: String = detectOsLang()) = str(lang, K_CLOSE)
    fun copied(lang: String = detectOsLang()) = str(lang, K_COPIED)
    fun pickFiles(lang: String = detectOsLang()) = str(lang, K_PICK_FILES)
    fun pickFolder(lang: String = detectOsLang()) = str(lang, K_PICK_FOLDER)
    fun selectHere(lang: String = detectOsLang()) = str(lang, K_SELECT_HERE)
    fun confirm(lang: String = detectOsLang()) = str(lang, K_CONFIRM)
    fun cancel(lang: String = detectOsLang()) = str(lang, K_CANCEL)
    fun storage(lang: String = detectOsLang()) = str(lang, K_STORAGE)
    fun noSafFallback(lang: String = detectOsLang()) = str(lang, K_NO_SAF_FALLBACK)
    fun importing(lang: String = detectOsLang()) = str(lang, K_IMPORTING)
    fun emptyDir(lang: String = detectOsLang()) = str(lang, K_EMPTY_DIR)

    fun insufficientSpace(lang: String = detectOsLang(), name: String, needMb: Long, availMb: Long): String {
        return runCatching {
            String.format(Locale.US, str(lang, K_INSUFFICIENT_SPACE), name, needMb, availMb)
        }.getOrElse {
            "Insufficient free space for $name ($needMb MiB / $availMb MiB)"
        }
    }

    fun storagePermTitle(lang: String = detectOsLang()) = str(lang, K_STORAGE_PERM_TITLE)
    fun storagePermMessage(lang: String = detectOsLang()) = str(lang, K_STORAGE_PERM_MSG)
    fun openSettings(lang: String = detectOsLang()) = str(lang, K_OPEN_SETTINGS)
    fun safFolderUnresolvable(lang: String = detectOsLang()) = str(lang, K_SAF_UNRESOLVABLE)
    fun secondarySdReadOnly(lang: String = detectOsLang()) = str(lang, K_SECONDARY_SD_RO)
    fun startupErrorTitle(lang: String = detectOsLang()) = str(lang, K_STARTUP_ERR_TITLE)
    fun startupErrorMessage(lang: String = detectOsLang()) = str(lang, K_STARTUP_ERR_MSG)
    fun retry(lang: String = detectOsLang()) = str(lang, K_RETRY)
    fun webviewReloading(lang: String = detectOsLang()) = str(lang, K_WEBVIEW_RELOADING)
    fun webviewOutdatedTitle(lang: String = detectOsLang()) = str(lang, K_WEBVIEW_OUTDATED_TITLE)
    fun webviewOutdatedMessage(lang: String = detectOsLang(), majorVersion: Int): String {
        return runCatching {
            String.format(Locale.US, str(lang, K_WEBVIEW_OUTDATED_MSG), majorVersion)
        }.getOrElse {
            str(lang, K_WEBVIEW_OUTDATED_MSG)
        }
    }
    fun unknownSourcesTitle(lang: String = detectOsLang()) = str(lang, K_UNKNOWN_SOURCES_TITLE)
    fun unknownSourcesMessage(lang: String = detectOsLang()) = str(lang, K_UNKNOWN_SOURCES_MSG)
    fun openInBrowser(lang: String = detectOsLang()) = str(lang, K_OPEN_IN_BROWSER)
}
