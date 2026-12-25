using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Globalization;
using System.IO;
using System.IO.Compression;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Security.Cryptography.X509Certificates;
using System.Threading.Tasks;
using System.Windows.Forms;
using Microsoft.Win32;

namespace StormSwitchBox.Installer;

public sealed class VolumetricButton : Button
{
    public Color PrimaryColor { get; set; } = Color.FromArgb(139, 92, 246);
    public Color SecondaryColor { get; set; } = Color.FromArgb(6, 182, 212);
    public bool IsPrimary { get; set; } = false;
    private bool _hover = false;
    private bool _pressed = false;

    public VolumetricButton()
    {
        SetStyle(ControlStyles.AllPaintingInWmPaint | ControlStyles.OptimizedDoubleBuffer | ControlStyles.ResizeRedraw | ControlStyles.UserPaint, true);
        FlatStyle = FlatStyle.Flat;
        FlatAppearance.BorderSize = 0;
        UseMnemonic = false;
        Cursor = Cursors.Hand;
    }

    protected override void OnMouseEnter(EventArgs e) { _hover = true; Invalidate(); base.OnMouseEnter(e); }
    protected override void OnMouseLeave(EventArgs e) { _hover = false; _pressed = false; Invalidate(); base.OnMouseLeave(e); }
    protected override void OnMouseDown(MouseEventArgs mevent) { _pressed = true; Invalidate(); base.OnMouseDown(mevent); }
    protected override void OnMouseUp(MouseEventArgs mevent) { _pressed = false; Invalidate(); base.OnMouseUp(mevent); }

    protected override void OnPaint(PaintEventArgs pevent)
    {
        var g = pevent.Graphics;
        g.SmoothingMode = SmoothingMode.AntiAlias;
        g.Clear(Parent?.BackColor ?? Color.FromArgb(13, 11, 24));

        int offset = _pressed ? 2 : (_hover ? -1 : 0);
        Rectangle rect = new Rectangle(1, 2 + Math.Max(0, offset), Width - 3, Height - 5);
        using var path = InstallerForm.GetRoundedRectPath(rect, 9);

        // 3D Bottom Bevel Shadow
        if (!_pressed)
        {
            Rectangle shadowRect = new Rectangle(1, 4, Width - 3, Height - 5);
            using var shadowPath = InstallerForm.GetRoundedRectPath(shadowRect, 9);
            using var shadowBrush = new SolidBrush(Color.FromArgb(140, 0, 0, 0));
            g.FillPath(shadowBrush, shadowPath);
        }

        // 3D Surface Gradient
        Color c1 = IsPrimary ? PrimaryColor : Color.FromArgb(_hover ? 46 : 38, _hover ? 38 : 28, _hover ? 82 : 62);
        Color c2 = IsPrimary ? SecondaryColor : Color.FromArgb(23, 19, 43);
        using (var grad = new LinearGradientBrush(rect, c1, c2, 135f))
        {
            g.FillPath(grad, path);
        }

        // Top Specular Highlight
        using (var topPen = new Pen(Color.FromArgb(_hover ? 140 : 90, 255, 255, 255), 1.2f))
        {
            g.DrawPath(topPen, path);
        }

        TextRenderer.DrawText(g, Text, Font, rect, ForeColor, TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter | TextFormatFlags.NoPrefix);
    }
}

public sealed class InstallerForm : Form
{
    private const string AppDisplayName = "STORM SWITCH BOX";
    private static readonly string AppVersion = Assembly.GetExecutingAssembly().GetName().Version?.ToString(3) ?? "10.2.0";
    private const string AppFolderName = "STORM SWITCH BOX";
    private const string ExeName = "STORM SWITCH BOX.exe";
    private const string LegacyExeName = "StormSwitchBox.exe";
    private const string IcoName = "app.ico";

    private Panel headerPanel = null!;
    private Panel bodyPanel = null!;
    private Panel bottomPanel = null!;
    private Label lblTitle = null!;
    private Label lblSubtitle = null!;
    private Label lblModeTitle = null!;
    private RadioButton rbStandard = null!;
    private RadioButton rbPortable = null!;
    private Label lblPathTitle = null!;
    private TextBox txtInstallPath = null!;
    private VolumetricButton btnBrowse = null!;
    private Label lblDropHint = null!;
    private Label lblOptionsTitle = null!;

    private CheckBox chkDesktop = null!;
    private CheckBox chkStartMenu = null!;
    private CheckBox chkFirewall = null!;
    private CheckBox chkInstallCert = null!;
    private CheckBox chkRunAfter = null!;

    private ComboBox cmbLang = null!;
    private ComboBox cmbTheme = null!;
    private ComboBox cmbAccent = null!;

    private ProgressBar progressBar = null!;
    private Label lblStatus = null!;
    private VolumetricButton btnCancel = null!;
    private VolumetricButton btnInstall = null!;

    private bool isInstalling = false;
    private System.Threading.CancellationTokenSource? _installCts;
    private Color currentAccent = Color.FromArgb(139, 92, 246);
    private string currentLang = DetectDefaultLanguageCode();
    private static readonly string[] LangCodes = { "de", "en", "es", "fr", "it", "pt-BR", "vi", "be", "ru", "uk", "ur", "ar", "hi", "bn", "ja", "zh" };

    private static int DetectDefaultLanguageIndex()
    {
        try
        {
            string uiLang = CultureInfo.CurrentUICulture.TwoLetterISOLanguageName.ToLowerInvariant();
            if (string.IsNullOrEmpty(uiLang))
                uiLang = CultureInfo.InstalledUICulture.TwoLetterISOLanguageName.ToLowerInvariant();

            return uiLang switch
            {
                "de" => 0,
                "en" => 1,
                "es" => 2,
                "fr" => 3,
                "it" => 4,
                "pt" => 5,
                "vi" => 6,
                "be" => 7,
                "ru" => 8,
                "uk" => 9,
                "ur" => 10,
                "ar" => 11,
                "hi" => 12,
                "bn" => 13,
                "ja" => 14,
                "zh" => 15,
                _ => 1 // default fallback -> "en"
            };
        }
        catch
        {
            return 1;
        }
    }

    private static string DetectDefaultLanguageCode()
    {
        int idx = DetectDefaultLanguageIndex();
        return LangCodes[Math.Clamp(idx, 0, LangCodes.Length - 1)];
    }

    private int currentInstallStep = -1;
    private string lastErrorMessage = "";


    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern bool DeleteFileW(string lpFileName);

    [DllImport("dwmapi.dll", PreserveSig = true)]
    private static extern int DwmSetWindowAttribute(IntPtr hwnd, int attr, ref int attrValue, int attrSize);

    [DllImport("shell32.dll")]
    private static extern void DragAcceptFiles(IntPtr hwnd, bool fAccept);

    [DllImport("shell32.dll", CharSet = CharSet.Unicode)]
    private static extern uint DragQueryFile(IntPtr hDrop, uint iFile, System.Text.StringBuilder? lpszFile, int cch);

    [DllImport("shell32.dll")]
    private static extern void DragFinish(IntPtr hDrop);

    [DllImport("user32.dll", SetLastError = true)]
    private static extern bool ChangeWindowMessageFilterEx(IntPtr hWnd, uint message, uint action, IntPtr pChangeFilterStruct);

    [DllImport("user32.dll", SetLastError = true)]
    private static extern bool ChangeWindowMessageFilter(uint message, uint action);

    [DllImport("shell32.dll")]
    private static extern void SHChangeNotify(int wEventId, int uFlags, IntPtr dwItem1, IntPtr dwItem2);

    private const uint MSGFLT_ALLOW = 1;
    private const uint WM_DROPFILES = 0x0233;
    private const uint WM_COPYDATA = 0x004A;
    private const uint WM_COPYGLOBALDATA = 0x0049;
    private const int SHCNE_ASSOCCHANGED = 0x08000000;
    private const int SHCNF_IDLIST = 0x0000;

    private static readonly Dictionary<string, string[]> L10n = new()
    {
        ["de"] = new[] {
            $"Installationsassistent • Version {AppVersion}",
            "Installationsmodus:",
            $"Standardinstallation in C:\\Program Files\\{AppFolderName}",
            "Portabler Modus (.portable und data/-Ordner, ohne Registry)",
            "Zielordner (Drag-and-Drop aus dem Explorer unterstützt):",
            "Durchsuchen...",
            "Ziehen Sie einen beliebigen Ordner per Drag-and-Drop in dieses Fenster",
            "Integrationsoptionen:",
            $"Desktop-Verknüpfung erstellen ({AppDisplayName}.lnk)",
            "Im Startmenü und in der App-Liste registrieren",
            "Windows-Firewall-Ausnahmen hinzufügen (Ein- und Ausgehend)",
            "Einheitliches Zertifikat STORM CERTIFICATE (SIGNATURE) installieren",
            $"{AppDisplayName} sofort nach der Installation starten",
            "Abbrechen",
            "Installieren",
            $"Laufende Prozesse von {AppDisplayName} werden beendet...",
            "Einheitliches Zertifikat STORM CERTIFICATE (SIGNATURE) wird registriert...",
            $"Dateien von {AppDisplayName} {AppVersion} werden entpackt...",
            "Verknüpfungen werden erstellt und in Windows registriert...",
            "Windows-Firewall-Regeln werden konfiguriert...",
            $"{AppDisplayName} {AppVersion} wurde erfolgreich installiert!",
            "Fertig",
            "Schließen",
            "Installationsfehler: ",
            "Installation durch Benutzer abgebrochen."
        },
        ["en"] = new[] {
            $"Setup Wizard • Version {AppVersion}",
            "Installation Mode:",
            $"Standard installation to C:\\Program Files\\{AppFolderName}",
            "Portable mode (creates .portable and data/ folder, zero registry writes)",
            "Destination folder (Drag-and-Drop folder from Explorer supported):",
            "Browse...",
            "Drag and drop any folder from Windows Explorer directly into this window (UAC UIPI enabled)",
            "System integration options:",
            $"Create Desktop shortcut ({AppDisplayName}.lnk)",
            "Add to Windows Start Menu and installed apps",
            "Add Windows Firewall inbound and outbound exceptions",
            "Install unified trust certificate STORM CERTIFICATE (SIGNATURE)",
            $"Launch {AppDisplayName} immediately after installation",
            "Cancel",
            "Install",
            $"Stopping running {AppDisplayName} processes...",
            "Registering unified certificate STORM CERTIFICATE (SIGNATURE)...",
            $"Extracting {AppDisplayName} {AppVersion} files...",
            "Creating shortcuts and registering in Windows...",
            "Configuring Windows Firewall rules (inbound and outbound)...",
            $"{AppDisplayName} {AppVersion} installed successfully!",
            "Done",
            "Close",
            "Installation error: ",
            "Installation cancelled by user."
        },
        ["es"] = new[] {
            $"Asistente de instalación • Versión {AppVersion}",
            "Modo de instalación:",
            $"Instalación estándar en C:\\Program Files\\{AppFolderName}",
            "Modo portátil (crea .portable y data/, sin registro)",
            "Carpeta de destino (soporta arrastrar y soltar carpeta):",
            "Examinar...",
            "Arrastre cualquier carpeta del Explorador de Windows a esta ventana",
            "Opciones de integración:",
            $"Crear acceso directo en el Escritorio ({AppDisplayName}.lnk)",
            "Añadir al menú Inicio de Windows",
            "Añadir excepciones al Firewall de Windows (entrada y salida)",
            "Instalar certificado unificado STORM CERTIFICATE (SIGNATURE)",
            $"Iniciar {AppDisplayName} inmediatamente al finalizar",
            "Cancelar",
            "Instalar",
            $"Deteniendo procesos activos de {AppDisplayName}...",
            "Registrando certificado unificado STORM CERTIFICATE (SIGNATURE)...",
            $"Extrayendo archivos de {AppDisplayName} {AppVersion}...",
            "Creando accesos directos y registrando en Windows...",
            "Configurando reglas del Firewall de Windows...",
            $"¡{AppDisplayName} {AppVersion} instalado correctamente!",
            "Listo",
            "Cerrar",
            "Error de instalación: ",
            "Instalación cancelada por el usuario."
        },
        ["fr"] = new[] {
            $"Assistant d'installation • Version {AppVersion}",
            "Mode d'installation :",
            $"Installation standard dans C:\\Program Files\\{AppFolderName}",
            "Mode portable (dossier data/ et .portable, sans registre)",
            "Dossier de destination (glisser-déposer pris en charge) :",
            "Parcourir...",
            "Glissez et déposez un dossier depuis l'Explorateur Windows dans cette fenêtre",
            "Options d'intégration :",
            $"Créer un raccourci sur le Bureau ({AppDisplayName}.lnk)",
            "Ajouter au menu Démarrer de Windows",
            "Ajouter aux exceptions du Pare-feu Windows (entrant et sortant)",
            "Installer le certificat unifié STORM CERTIFICATE (SIGNATURE)",
            $"Lancer {AppDisplayName} immédiatement après l'installation",
            "Annuler",
            "Installer",
            $"Arrêt des processus {AppDisplayName} en cours...",
            "Enregistrement du certificat unifié STORM CERTIFICATE (SIGNATURE)...",
            $"Extraction des fichiers de {AppDisplayName} {AppVersion}...",
            "Création des raccourcis et enregistrement dans Windows...",
            "Configuration des règles du Pare-feu Windows...",
            $"{AppDisplayName} {AppVersion} installé avec succès !",
            "Terminé",
            "Fermer",
            "Erreur d'installation : ",
            "Installation annulée par l'utilisateur."
        },
        ["it"] = new[] {
            $"Procedura d'installazione • Versione {AppVersion}",
            "Modalità d'installazione:",
            $"Installazione standard in C:\\Program Files\\{AppFolderName}",
            "Modalità portatile (crea .portable e data/, senza registro)",
            "Cartella di destinazione (Drag-and-Drop supportato):",
            "Sfoglia...",
            "Trascina qualsiasi cartella da Esplora file in questa finestra",
            "Opzioni d'integrazione:",
            $"Crea collegamento sul Desktop ({AppDisplayName}.lnk)",
            "Aggiungi al menu Start di Windows",
            "Aggiungi eccezioni a Windows Firewall (entrata e uscita)",
            "Installa certificato unificato STORM CERTIFICATE (SIGNATURE)",
            $"Avvia {AppDisplayName} subito dopo l'installazione",
            "Annulla",
            "Installa",
            $"Arresto dei processi {AppDisplayName} in esecuzione...",
            "Registrazione del certificato unificato STORM CERTIFICATE (SIGNATURE)...",
            $"Estrazione dei file di {AppDisplayName} {AppVersion}...",
            "Creazione dei collegamenti e registrazione in Windows...",
            "Configurazione delle regole di Windows Firewall...",
            $"{AppDisplayName} {AppVersion} installato correttamente!",
            "Fatto",
            "Chiudi",
            "Errore d'installazione: ",
            "Installazione annullata dall'utente."
        },
        ["pt-BR"] = new[] {
            $"Assistente de instalação • Versão {AppVersion}",
            "Modo de instalação:",
            $"Instalação padrão em C:\\Program Files\\{AppFolderName}",
            "Modo portátil (cria .portable e pasta data/, sem registro)",
            "Pasta de destino (suporta arrastar e soltar):",
            "Procurar...",
            "Arraste qualquer pasta do Windows Explorer diretamente para esta janela",
            "Opções de integração:",
            $"Criar atalho na Área de Trabalho ({AppDisplayName}.lnk)",
            "Adicionar ao menu Iniciar do Windows",
            "Adicionar exceções no Firewall do Windows (entrada e saída)",
            "Instalar certificado unificado STORM CERTIFICATE (SIGNATURE)",
            $"Iniciar {AppDisplayName} imediatamente após a instalação",
            "Cancelar",
            "Instalar",
            $"Encerrando processos ativos do {AppDisplayName}...",
            "Registrando certificado unificado STORM CERTIFICATE (SIGNATURE)...",
            $"Extraindo arquivos do {AppDisplayName} {AppVersion}...",
            "Criando atalhos e registrando no Windows...",
            "Configurando regras do Firewall do Windows...",
            $"{AppDisplayName} {AppVersion} instalado com sucesso!",
            "Concluído",
            "Fechar",
            "Erro na instalação: ",
            "Instalação cancelada pelo usuário."
        },
        ["vi"] = new[] {
            $"Trình cài đặt • Phiên bản {AppVersion}",
            "Chế độ cài đặt:",
            $"Cài đặt tiêu chuẩn vào C:\\Program Files\\{AppFolderName}",
            "Chế độ di động (Portable Mode - thư mục data/ và .portable, không ghi registry)",
            "Thư mục đích (hỗ trợ kéo thả thư mục từ Explorer):",
            "Duyệt...",
            "Kéo thả bất kỳ thư mục nào từ Windows Explorer trực tiếp vào cửa sổ này (UAC UIPI đang bật)",
            "Tùy chọn tích hợp hệ thống (biểu tượng ngữ nghĩa riêng biệt):",
            $"Tạo lối tắt trên Màn hình nền ({AppDisplayName}.lnk)",
            "Thêm vào menu Start và danh sách ứng dụng Windows",
            "Thêm vào ngoại lệ Tường lửa Windows (chiều vào và chiều ra)",
            "Cài đặt chứng chỉ tin cậy thống nhất STORM CERTIFICATE (SIGNATURE)",
            $"Khởi chạy {AppDisplayName} ngay sau khi cài đặt xong",
            "Hủy",
            "Cài đặt",
            $"Đang dừng các tiến trình {AppDisplayName} đang chạy...",
            "Đang đăng ký chứng chỉ thống nhất STORM CERTIFICATE (SIGNATURE)...",
            $"Đang giải nén tệp {AppDisplayName} {AppVersion}...",
            "Đang tạo lối tắt và đăng ký vào Windows...",
            "Đang cấu hình quy tắc Tường lửa Windows (chiều vào và chiều ra)...",
            $"Đã cài đặt thành công {AppDisplayName} {AppVersion}!",
            "Hoàn tất",
            "Đóng",
            "Lỗi cài đặt: ",
            "Người dùng đã hủy cài đặt."
        },
        ["be"] = new[] {
            $"Майстар усталявання • Версія {AppVersion}",
            "Рэжым усталявання:",
            $"Стандартнае ўсталяванне ў C:\\Program Files\\{AppFolderName}",
            "Партатыўны рэжым (Portable Mode - папка data/ і .portable, без рэестра)",
            "Папка прызначэння (падтрымліваецца Drag-and-Drop папкі з Правадніка):",
            "Агляд...",
            "Перацягніце любую папку з Правадніка Windows прама ў гэтае акно (UAC UIPI актыўны)",
            "Параметры інтэграцыі (унікальныя семантычныя іконкі):",
            $"Стварыць цэтлік на Працоўным стале ({AppDisplayName}.lnk)",
            "Дадаць у меню «Пуск» і спіс праграм Windows",
            "Дадаць у выключэнні Брандмаўэра Windows (уваходныя і выходныя)",
            "Усталяваць адзіны сертыфікат даверу STORM CERTIFICATE (SIGNATURE)",
            $"Запусціць {AppDisplayName} адразу пасля завяршэння ўсталявання",
            "Скасаваць",
            "Усталяваць",
            $"Спыненне запушчаных працэсаў {AppDisplayName}...",
            "Рэгістрацыя адзінага сертыфіката STORM CERTIFICATE (SIGNATURE)...",
            $"Распакоўка файлаў {AppDisplayName} {AppVersion}...",
            "Стварэнне цэтлікаў і рэгістрацыя ў Windows...",
            "Налада правілаў Брандмаўэра Windows (уваходныя і выходныя)...",
            $"{AppDisplayName} {AppVersion} паспяхова ўсталяваны!",
            "Гатова",
            "Закрыць",
            "Памылка ўсталявання: ",
            "Усталёўка адменена карыстальнікам."
        },
        ["ru"] = new[] {
            $"Мастер установки • Версия {AppVersion}",
            "Режим установки:",
            $"Стандартная установка в C:\\Program Files\\{AppFolderName}",
            "Портативный режим (Portable Mode - папка data/ и .portable, без реестра)",
            "Папка назначения (поддерживается Drag-and-Drop папки из Проводника):",
            "Обзор...",
            "Перетащите любую папку из Проводника Windows прямо в это окно (UAC UIPI активен)",
            "Параметры интеграции (уникальные семантические иконки):",
            $"Создать ярлык на Рабочем столе ({AppDisplayName}.lnk)",
            "Добавить в меню «Пуск» и список приложений Windows",
            "Добавить в исключения Брандмауэра Windows (входящие и исходящие)",
            "Установить единый сертификат доверия STORM CERTIFICATE (SIGNATURE)",
            $"Запустить {AppDisplayName} сразу после завершения установки",
            "Отмена",
            "Установить",
            $"Остановка запущенных процессов {AppDisplayName}...",
            "Регистрация единого сертификата STORM CERTIFICATE (SIGNATURE)...",
            $"Распаковка файлов {AppDisplayName} {AppVersion}...",
            "Создание ярлыков и регистрация в Windows...",
            "Настройка правил Брандмауэра Windows (входящие и исходящие)...",
            $"{AppDisplayName} {AppVersion} успешно установлен!",
            "Готово",
            "Закрыть",
            "Ошибка установки: ",
            "Установка отменена пользователем."
        },
        ["uk"] = new[] {
            $"Майстер встановлення • Версія {AppVersion}",
            "Режим встановлення:",
            $"Стандартне встановлення до C:\\Program Files\\{AppFolderName}",
            "Портативний режим (Portable Mode - папка data/ і .portable, без реєстру)",
            "Папка призначення (підтримується Drag-and-Drop папки з Провідника):",
            "Огляд...",
            "Перетягніть будь-яку папку з Провідника Windows прямо в це вікно (UAC UIPI активний)",
            "Параметри інтеграції (унікальні семантичні іконки):",
            $"Створити ярлик на Робочому столі ({AppDisplayName}.lnk)",
            "Додати до меню «Пуск» і списку застосунків Windows",
            "Додати до винятків Брандмауера Windows (вхідні та вихідні)",
            "Встановити єдиний сертифікат довіри STORM CERTIFICATE (SIGNATURE)",
            $"Запустити {AppDisplayName} відразу після завершення встановлення",
            "Скасувати",
            "Встановити",
            $"Зупинка запущених процесів {AppDisplayName}...",
            "Реєстрація єдиного сертифіката STORM CERTIFICATE (SIGNATURE)...",
            $"Розпакування файлів {AppDisplayName} {AppVersion}...",
            "Створення ярликів і реєстрація у Windows...",
            "Налаштування правил Брандмауера Windows (вхідні та вихідні)...",
            $"{AppDisplayName} {AppVersion} успішно встановлено!",
            "Готово",
            "Закрити",
            "Помилка встановлення: ",
            "Встановлення скасовано користувачем."
        },
        ["ur"] = new[] {
            $"انسٹالیشن وزرڈ • ورژن {AppVersion}",
            "انسٹالیشن موڈ:",
            $"C:\\Program Files\\{AppFolderName} میں معیاری انسٹالیشن",
            "پورٹیبل موڈ (Portable Mode - data/ فولڈر اور .portable، بغیر رجسٹری کے)",
            "ہدف فولڈر (Explorer سے فولڈر کے Drag-and-Drop کی سہولت موجود ہے):",
            "براؤز...",
            "Windows Explorer سے کوئی بھی فولڈر براہ راست اس ونڈو میں ڈریگ کریں (UAC UIPI فعال ہے)",
            "انضمام کے اختیارات (منفرد سیمینٹک آئیکنز):",
            $"ڈیسک ٹاپ پر شارٹ کٹ بنائیں ({AppDisplayName}.lnk)",
            "\"Start\" مینو اور Windows ایپس کی فہرست میں شامل کریں",
            "Windows Firewall کے استثنات میں شامل کریں (ان باؤنڈ اور آؤٹ باؤنڈ)",
            "متحدہ اعتماد سرٹیفکیٹ STORM CERTIFICATE (SIGNATURE) انسٹال کریں",
            $"انسٹالیشن مکمل ہوتے ہی فوراً {AppDisplayName} شروع کریں",
            "منسوخ کریں",
            "انسٹال کریں",
            $"{AppDisplayName} کے چلنے والے عمل روکے جا رہے ہیں...",
            "متحدہ سرٹیفکیٹ STORM CERTIFICATE (SIGNATURE) رجسٹر ہو رہا ہے...",
            $"{AppDisplayName} {AppVersion} کی فائلیں نکالی جا رہی ہیں...",
            "شارٹ کٹس بنائے جا رہے ہیں اور Windows میں رجسٹریشن ہو رہی ہے...",
            "Windows Firewall کے قواعد ترتیب دیے جا رہے ہیں (ان باؤنڈ اور آؤٹ باؤنڈ)...",
            $"{AppDisplayName} {AppVersion} کامیابی سے انسٹال ہو گیا!",
            "مکمل",
            "بند کریں",
            "انسٹالیشن میں خرابی: ",
            "صارف نے انسٹالیشن منسوخ کر دی۔"
        },
        ["ar"] = new[] {
            $"معالج التثبيت • الإصدار {AppVersion}",
            "وضع التثبيت:",
            $"التثبيت القياسي في C:\\Program Files\\{AppFolderName}",
            "الوضع المحمول (Portable Mode - مجلد data/ وملف .portable، دون سجل النظام)",
            "مجلد الوجهة (يدعم السحب والإفلات للمجلد من مستكشف الملفات):",
            "استعراض...",
            "اسحب أي مجلد من مستكشف Windows وأفلته مباشرة في هذه النافذة (UAC UIPI نشط)",
            "خيارات التكامل مع النظام (أيقونات دلالية فريدة):",
            $"إنشاء اختصار على سطح المكتب ({AppDisplayName}.lnk)",
            "الإضافة إلى قائمة «ابدأ» وقائمة تطبيقات Windows",
            "الإضافة إلى استثناءات جدار حماية Windows (الواردة والصادرة)",
            "تثبيت شهادة الثقة الموحدة STORM CERTIFICATE (SIGNATURE)",
            $"تشغيل {AppDisplayName} فور اكتمال التثبيت",
            "إلغاء",
            "تثبيت",
            $"جارٍ إيقاف عمليات {AppDisplayName} قيد التشغيل...",
            "جارٍ تسجيل الشهادة الموحدة STORM CERTIFICATE (SIGNATURE)...",
            $"جارٍ استخراج ملفات {AppDisplayName} {AppVersion}...",
            "جارٍ إنشاء الاختصارات والتسجيل في Windows...",
            "جارٍ ضبط قواعد جدار حماية Windows (الواردة والصادرة)...",
            $"تم تثبيت {AppDisplayName} {AppVersion} بنجاح!",
            "تم",
            "إغلاق",
            "خطأ في التثبيت: ",
            "تم إلغاء التثبيت من قبل المستخدم."
        },
        ["hi"] = new[] {
            $"इंस्टॉलेशन विज़ार्ड • संस्करण {AppVersion}",
            "इंस्टॉलेशन मोड:",
            $"मानक इंस्टॉलेशन C:\\Program Files\\{AppFolderName}",
            "पोर्टेबल मोड (data/ फ़ोल्डर और .portable, बिना रजिस्ट्री)",
            "गंतव्य फ़ोल्डर (एक्सप्लोरर से Drag-and-Drop समर्थित):",
            "ब्राउज़ करें...",
            "Windows एक्सप्लोरर से किसी भी फ़ोल्डर को सीधे इस विंडो में खींचें",
            "एकीकरण विकल्प:",
            $"डेस्कटॉप शॉर्टकट बनाएँ ({AppDisplayName}.lnk)",
            "Start मेनू और Windows ऐप्स सूची में जोड़ें",
            "Windows फ़ायरवॉल अपवाद में जोड़ें (इनबाउंड और आउटबाउंड)",
            "एकीकृत प्रमाणपत्र STORM CERTIFICATE (SIGNATURE) इंस्टॉल करें",
            $"इंस्टॉलेशन के तुरंत बाद {AppDisplayName} चलाएँ",
            "रद्द करें",
            "इंस्टॉल करें",
            $"चल रही {AppDisplayName} प्रक्रियाएँ रोकी जा रही हैं...",
            "एकीकृत प्रमाणपत्र STORM CERTIFICATE (SIGNATURE) पंजीकृत हो रहा है...",
            $"{AppDisplayName} {AppVersion} फ़ाइलें निकाली जा रही हैं...",
            "शॉर्टकट और Windows पंजीकरण बनाया जा रहा है...",
            "Windows फ़ायरवॉल नियम कॉन्फ़िगर किए जा रहे हैं...",
            $"{AppDisplayName} {AppVersion} सफलतापूर्वक इंस्टॉल हो गया!",
            "पूर्ण",
            "बंद करें",
            "इंस्टॉलेशन त्रुटि: ",
            "उपयोगकर्ता द्वारा इंस्टॉलेशन रद्द किया गया।"
        },
        ["bn"] = new[] {
            $"ইনস্টলেশন উইজার্ড • সংস্করণ {AppVersion}",
            "ইনস্টলেশন মোড:",
            $"C:\\Program Files\\{AppFolderName}-এ স্ট্যান্ডার্ড ইনস্টলেশন",
            "পোর্টেবল মোড (Portable Mode - data/ ফোল্ডার ও .portable, রেজিস্ট্রি ছাড়া)",
            "গন্তব্য ফোল্ডার (এক্সপ্লোরার থেকে ফোল্ডার Drag-and-Drop সমর্থিত):",
            "ব্রাউজ করুন...",
            "Windows এক্সপ্লোরার থেকে যেকোনো ফোল্ডার সরাসরি এই উইন্ডোতে ড্র্যাগ ও ড্রপ করুন (UAC UIPI সক্রিয়)",
            "ইন্টিগ্রেশন অপশন (স্বতন্ত্র সেমান্টিক আইকন):",
            $"ডেস্কটপে শর্টকাট তৈরি করুন ({AppDisplayName}.lnk)",
            "\"Start\" মেনু এবং Windows অ্যাপ তালিকায় যোগ করুন",
            "Windows ফায়ারওয়াল ব্যতিক্রমে যোগ করুন (ইনকামিং এবং আউটগোয়িং)",
            "একীভূত ট্রাস্ট সার্টিফিকেট STORM CERTIFICATE (SIGNATURE) ইনস্টল করুন",
            $"ইনস্টলেশন শেষ হওয়ার সাথে সাথে {AppDisplayName} চালু করুন",
            "বাতিল করুন",
            "ইনস্টল করুন",
            $"{AppDisplayName}-এর চলমান প্রসেসগুলো থামানো হচ্ছে...",
            "একীভূত সার্টিফিকেট STORM CERTIFICATE (SIGNATURE) নিবন্ধন করা হচ্ছে...",
            $"{AppDisplayName} {AppVersion} ফাইল আনপ্যাক করা হচ্ছে...",
            "শর্টকাট তৈরি এবং Windows-এ নিবন্ধন করা হচ্ছে...",
            "Windows ফায়ারওয়াল নিয়ম কনফিগার করা হচ্ছে (ইনকামিং এবং আউটগোয়িং)...",
            $"{AppDisplayName} {AppVersion} সফলভাবে ইনস্টল হয়েছে!",
            "সম্পন্ন",
            "বন্ধ করুন",
            "ইনস্টলেশন ত্রুটি: ",
            "ব্যবহারকারী ইনস্টলেশন বাতিল করেছেন।"
        },
        ["ja"] = new[] {
            $"セットアップウィザード • バージョン {AppVersion}",
            "インストールモード:",
            $"標準インストール (C:\\Program Files\\{AppFolderName})",
            "ポータブルモード (.portable と data/ を作成 - レジストリ不使用)",
            "インストール先フォルダ (エクスプローラーからのドラッグとドロップ対応):",
            "参照...",
            "フォルダをこのウィンドウにドロップしてパスを変更できます (UAC UIPI 対応)",
            "統合オプション:",
            $"デスクトップにショートカットを作成 ({AppDisplayName}.lnk)",
            "スタートメニューとアプリ一覧に登録",
            "Windows ファイアウォールの受信および送信ルールを追加",
            "統一証明書 STORM CERTIFICATE (SIGNATURE) をインストール",
            $"インストール完了後にすぐ {AppDisplayName} を起動",
            "キャンセル",
            "インストール",
            $"実行中の {AppDisplayName} プロセスを終了しています...",
            "統一証明書 STORM CERTIFICATE (SIGNATURE) を登録しています...",
            $"{AppDisplayName} {AppVersion} のファイルを展開しています...",
            "ショートカットを作成し Windows に登録しています...",
            "Windows ファイアウォールのルールを設定しています...",
            $"{AppDisplayName} {AppVersion} のインストールが完了しました！",
            "完了",
            "閉じる",
            "インストールエラー: ",
            "ユーザーによってインストールがキャンセルされました。"
        },
        ["zh"] = new[] {
            $"安装向导 • 版本 {AppVersion}",
            "安装模式：",
            $"标准安装至 C:\\Program Files\\{AppFolderName}",
            "便携模式 (Portable Mode - 创建 .portable 与 data/ 目录，不写注册表)",
            "目标文件夹（支持从资源管理器直接拖放文件夹）：",
            "浏览...",
            "支持将任意文件夹直接拖入此窗口（已启用 UAC UIPI 穿透）",
            "系统集成选项：",
            $"创建桌面快捷方式 ({AppDisplayName}.lnk)",
            "添加到 Windows“开始”菜单与应用列表",
            "添加 Windows 防火墙入站与出站例外规则",
            "安装统一信任证书 STORM CERTIFICATE (SIGNATURE)",
            $"安装完成后立即启动 {AppDisplayName}",
            "取消",
            "安装",
            $"正在停止运行中的 {AppDisplayName} 进程...",
            "正在注册统一数字证书 STORM CERTIFICATE (SIGNATURE)...",
            $"正在解压 {AppDisplayName} {AppVersion} 文件...",
            "正在创建快捷方式并注册到 Windows...",
            "正在配置 Windows 防火墙入站和出站规则...",
            $"{AppDisplayName} {AppVersion} 安装成功！",
            "完成",
            "关闭",
            "安装错误：",
            "用户已取消安装。"
        },
    };

    private string T(int index)
    {
        if (L10n.TryGetValue(currentLang, out var arr) && index >= 0 && index < arr.Length)
            return arr[index];
        if (L10n.TryGetValue("en", out var enArr) && index >= 0 && index < enArr.Length)
            return enArr[index];
        if (L10n.TryGetValue("ru", out var ruArr) && index >= 0 && index < ruArr.Length)
            return ruArr[index];
        return string.Empty;
    }

    public InstallerForm()
    {
        try
        {
            var selfPath = Environment.ProcessPath;
            if (!string.IsNullOrEmpty(selfPath))
                DeleteFileW(selfPath + ":Zone.Identifier");
        }
        catch { }
        this.KeyPreview = true;
        this.KeyDown += (s, e) =>
        {
            if (e.KeyCode == Keys.Escape && !isInstalling)
                this.Close();
        };
        LoadEmbeddedIcon();
        InitializeComponent();
        DetectAndApplyDefaultLanguage();
        this.DoubleBuffered = true;
        EnableDoubleBuffering(headerPanel);
        EnableDoubleBuffering(bodyPanel);
        EnableDoubleBuffering(bottomPanel);
    }

    private static void EnableDoubleBuffering(Control? c)
    {
        if (c == null) return;
        try
        {
            typeof(Control).GetProperty("DoubleBuffered", BindingFlags.Instance | BindingFlags.NonPublic)?.SetValue(c, true, null);
        }
        catch { }
    }

    protected override void OnFormClosed(FormClosedEventArgs e)
    {
        try { _headerLogoBitmap?.Dispose(); _headerLogoBitmap = null; } catch { }
        base.OnFormClosed(e);
    }

    protected override void OnHandleCreated(EventArgs e)
    {
        base.OnHandleCreated(e);
        try
        {
            int dark = 1;
            DwmSetWindowAttribute(this.Handle, 20, ref dark, sizeof(int));

            DragAcceptFiles(this.Handle, true);
            ChangeWindowMessageFilterEx(this.Handle, WM_DROPFILES, MSGFLT_ALLOW, IntPtr.Zero);
            ChangeWindowMessageFilterEx(this.Handle, WM_COPYDATA, MSGFLT_ALLOW, IntPtr.Zero);
            ChangeWindowMessageFilterEx(this.Handle, WM_COPYGLOBALDATA, MSGFLT_ALLOW, IntPtr.Zero);
            ChangeWindowMessageFilter(WM_DROPFILES, MSGFLT_ALLOW);
            ChangeWindowMessageFilter(WM_COPYDATA, MSGFLT_ALLOW);
            ChangeWindowMessageFilter(WM_COPYGLOBALDATA, MSGFLT_ALLOW);
        }
        catch { }
    }

    protected override void WndProc(ref Message m)
    {
        if (m.Msg == (int)WM_DROPFILES)
        {
            IntPtr hDrop = m.WParam;
            uint count = DragQueryFile(hDrop, 0xFFFFFFFF, null, 0);
            if (count > 0)
            {
                var sb = new System.Text.StringBuilder(1024);
                DragQueryFile(hDrop, 0, sb, sb.Capacity);
                string dropped = sb.ToString();
                if (Directory.Exists(dropped))
                {
                    txtInstallPath.Text = Path.Combine(dropped, AppFolderName);
                }
                else if (File.Exists(dropped))
                {
                    string? dir = Path.GetDirectoryName(dropped);
                    if (!string.IsNullOrEmpty(dir))
                        txtInstallPath.Text = Path.Combine(dir, AppFolderName);
                }
            }
            DragFinish(hDrop);
            return;
        }
        base.WndProc(ref m);
    }

    private void LoadEmbeddedIcon()
    {
        try
        {
            var asm = Assembly.GetExecutingAssembly();
            foreach (var name in asm.GetManifestResourceNames())
            {
                if (this.Icon == null && (
                    name.EndsWith("app.ico", StringComparison.OrdinalIgnoreCase) ||
                    name.EndsWith("AppIcon.ico", StringComparison.OrdinalIgnoreCase) ||
                    name.EndsWith("storm_switch_box.ico", StringComparison.OrdinalIgnoreCase)))
                {
                    using var s = asm.GetManifestResourceStream(name);
                    if (s != null)
                    {
                        this.Icon = new Icon(s);
                    }
                }
                else if (_headerLogoBitmap == null && name.EndsWith("app_icon.png", StringComparison.OrdinalIgnoreCase))
                {
                    using var s = asm.GetManifestResourceStream(name);
                    if (s != null)
                    {
                        using var ms = new MemoryStream();
                        s.CopyTo(ms);
                        ms.Position = 0;
                        using var fullBmp = new Bitmap(ms);
                        _headerLogoBitmap = new Bitmap(56, 56);
                        using var g = Graphics.FromImage(_headerLogoBitmap);
                        g.InterpolationMode = InterpolationMode.HighQualityBicubic;
                        g.SmoothingMode = SmoothingMode.AntiAlias;
                        g.PixelOffsetMode = PixelOffsetMode.HighQuality;
                        g.DrawImage(fullBmp, 0, 0, 56, 56);
                    }
                }
                else if (_stormLogoBitmap == null && name.EndsWith("storm_logo.png", StringComparison.OrdinalIgnoreCase))
                {
                    using var s = asm.GetManifestResourceStream(name);
                    if (s != null)
                    {
                        using var ms = new MemoryStream();
                        s.CopyTo(ms);
                        ms.Position = 0;
                        using var fullBmp = new Bitmap(ms);
                        _stormLogoBitmap = new Bitmap(56, 56);
                        using var g = Graphics.FromImage(_stormLogoBitmap);
                        g.InterpolationMode = InterpolationMode.HighQualityBicubic;
                        g.SmoothingMode = SmoothingMode.AntiAlias;
                        g.PixelOffsetMode = PixelOffsetMode.HighQuality;
                        g.DrawImage(fullBmp, 0, 0, 56, 56);
                    }
                }
            }
            if (this.Icon == null && !string.IsNullOrEmpty(Application.ExecutablePath) && File.Exists(Application.ExecutablePath))
            {
                this.Icon = Icon.ExtractAssociatedIcon(Application.ExecutablePath);
            }
        }
        catch { }
    }

    private void InitializeComponent()
    {
        // 1. FORM SETUP
        this.ClientSize = new Size(840, 580);
        this.FormBorderStyle = FormBorderStyle.FixedDialog;
        this.MaximizeBox = false;
        this.StartPosition = FormStartPosition.CenterScreen;
        this.Text = $"{AppDisplayName} - STORM INSTALLER";
        this.BackColor = Color.FromArgb(13, 11, 24);
        this.Font = new Font("Century Gothic", 9f, FontStyle.Regular);

        // 2. HEADER PANEL (Location = 0, 0, Size = 840, 92)
        headerPanel = new Panel
        {
            Location = new Point(0, 0),
            Size = new Size(840, 92),
            BackColor = Color.FromArgb(20, 16, 38)
        };
        headerPanel.Paint += HeaderPanel_Paint;

        lblTitle = new Label
        {
            Text = AppDisplayName,
            Font = new Font("Century Gothic", 15.5f, FontStyle.Bold),
            ForeColor = Color.White,
            Location = new Point(20, 18),
            AutoSize = true,
            UseMnemonic = false
        };
        headerPanel.Controls.Add(lblTitle);

        lblSubtitle = new Label
        {
            Text = $"Мастер установки • Версия {AppVersion}",
            Font = new Font("Century Gothic", 9.2f, FontStyle.Regular),
            ForeColor = currentAccent,
            Location = new Point(22, 48),
            AutoSize = true,
            UseMnemonic = false
        };
        headerPanel.Controls.Add(lblSubtitle);

        // Dropdowns placed left of the top-right app icon (X=760..816) with clear spacing
        cmbLang = new ComboBox
        {
            Location = new Point(432, 16),
            Size = new Size(150, 24),
            DropDownStyle = ComboBoxStyle.DropDownList,
            BackColor = Color.FromArgb(28, 24, 48),
            ForeColor = Color.White,
            FlatStyle = FlatStyle.Flat
        };
        cmbLang.Items.AddRange(new object[] {
            "Deutsch",
            "English",
            "Español",
            "Français",
            "Italiano",
            "Português (Brasil)",
            "Tiếng Việt",
            "Беларуская",
            "Русский",
            "Українська",
            "اردو",
            "العربية",
            "हिन्दी",
            "বাংলা",
            "日本語",
            "简体中文"
        });
        cmbLang.SelectedIndex = 0;
        cmbLang.SelectedIndexChanged += (s, e) => ChangeLanguageByIndex(cmbLang.SelectedIndex);
        headerPanel.Controls.Add(cmbLang);

        cmbTheme = new ComboBox
        {
            Location = new Point(590, 16),
            Size = new Size(156, 24),
            DropDownStyle = ComboBoxStyle.DropDownList,
            BackColor = Color.FromArgb(28, 24, 48),
            ForeColor = Color.White,
            FlatStyle = FlatStyle.Flat
        };
        cmbTheme.Items.AddRange(new object[] {
            "STORM MIDNIGHT", "STORM NIGHT", "STORM DARK", "STORM DAY",
            "STORM FANTASY", "STORM CYBERPUNK", "STORM WARHAMMER 40K", "STORM ELEMENTAL", "STORM"
        });
        cmbTheme.SelectedIndex = 0;
        cmbTheme.SelectedIndexChanged += (s, e) =>
        {
            string raw = cmbTheme.SelectedItem?.ToString() ?? "STORM MIDNIGHT";
            string key = raw.StartsWith("STORM ", StringComparison.Ordinal) ? raw.Substring(6) : raw;
            ApplyTheme(key);
        };
        headerPanel.Controls.Add(cmbTheme);

        cmbAccent = new ComboBox
        {
            Location = new Point(432, 46),
            Size = new Size(314, 24),
            DropDownStyle = ComboBoxStyle.DropDownList,
            BackColor = Color.FromArgb(28, 24, 48),
            ForeColor = Color.White,
            FlatStyle = FlatStyle.Flat
        };
        cmbAccent.Items.AddRange(new object[] {
            "Violet (#8B5CF6)", "Cyan (#06B6D4)", "Electric Blue (#3B82F6)", "Royal Indigo (#6366F1)",
            "Teal Mint (#14B8A6)", "Emerald Green (#10B981)", "Neon Lime (#84CC16)", "Amber Gold (#F59E0B)",
            "Solar Orange (#F97316)", "Crimson Red (#EF4444)", "Rose Pink (#F43F5E)", "Magenta Fuchsia (#EC4899)",
            "Platinum Silver (#E2E8F0)"
        });
        cmbAccent.SelectedIndex = 0;
        cmbAccent.SelectedIndexChanged += (s, e) => ApplyAccent(cmbAccent.SelectedIndex);
        headerPanel.Controls.Add(cmbAccent);

        this.Controls.Add(headerPanel);

        // 3. BODY PANEL (Location = 22, 102, Size = 796, 400)
        bodyPanel = new Panel
        {
            Location = new Point(22, 102),
            Size = new Size(796, 400),
            BackColor = Color.FromArgb(13, 11, 24)
        };
        bodyPanel.Paint += BodyPanel_Paint;

        lblModeTitle = new Label
        {
            Text = "Режим установки:",
            Font = new Font("Segoe UI", 9.8f, FontStyle.Bold),
            ForeColor = Color.FromArgb(226, 232, 240),
            Location = new Point(0, 2),
            UseMnemonic = false,
            AutoSize = true
        };
        bodyPanel.Controls.Add(lblModeTitle);

        rbStandard = new RadioButton
        {
            Text = $"📦 Стандартная установка в C:\\Program Files\\{AppFolderName}",
            Checked = true,
            Location = new Point(8, 26),
            AutoSize = true,
            UseMnemonic = false,
            ForeColor = Color.White
        };
        rbStandard.CheckedChanged += Mode_CheckedChanged;
        bodyPanel.Controls.Add(rbStandard);

        rbPortable = new RadioButton
        {
            Text = "⚡ Портативный режим (Portable Mode - папка data/ и .portable, без реестра)",
            Location = new Point(8, 50),
            AutoSize = true,
            UseMnemonic = false,
            ForeColor = Color.FromArgb(203, 213, 225)
        };
        rbPortable.CheckedChanged += Mode_CheckedChanged;
        bodyPanel.Controls.Add(rbPortable);

        lblPathTitle = new Label
        {
            Text = "Папка назначения (поддерживается Drag-and-Drop папки из Проводника):",
            Font = new Font("Segoe UI", 9.8f, FontStyle.Bold),
            ForeColor = Color.FromArgb(226, 232, 240),
            Location = new Point(0, 80),
            UseMnemonic = false,
            AutoSize = true
        };
        bodyPanel.Controls.Add(lblPathTitle);

        txtInstallPath = new TextBox
        {
            Text = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles), AppFolderName),
            Location = new Point(4, 105),
            Size = new Size(656, 26),
            BackColor = Color.FromArgb(24, 20, 44),
            ForeColor = Color.White,
            BorderStyle = BorderStyle.FixedSingle
        };
        bodyPanel.Controls.Add(txtInstallPath);

        btnBrowse = new VolumetricButton
        {
            Text = "📂 Обзор...",
            Location = new Point(668, 103),
            Size = new Size(124, 30),
            ForeColor = Color.White
        };
        btnBrowse.Click += BtnBrowse_Click;
        bodyPanel.Controls.Add(btnBrowse);

        lblDropHint = new Label
        {
            Text = "✨ Перетащите любую папку из Проводника Windows прямо в это окно (UAC UIPI активен)",
            Font = new Font("Segoe UI", 8.6f, FontStyle.Italic),
            ForeColor = Color.FromArgb(56, 189, 248),
            Location = new Point(4, 136),
            UseMnemonic = false,
            AutoSize = true
        };
        bodyPanel.Controls.Add(lblDropHint);

        lblOptionsTitle = new Label
        {
            Text = "Параметры интеграции (уникальные семантические иконки):",
            Font = new Font("Segoe UI", 9.8f, FontStyle.Bold),
            ForeColor = Color.FromArgb(226, 232, 240),
            Location = new Point(0, 164),
            UseMnemonic = false,
            AutoSize = true
        };
        bodyPanel.Controls.Add(lblOptionsTitle);

        chkDesktop = new CheckBox
        {
            Text = $"🖥️  Создать ярлык на Рабочем столе ({AppDisplayName}.lnk)",
            Checked = true,
            Location = new Point(8, 190),
            UseMnemonic = false,
            AutoSize = true,
            ForeColor = Color.White
        };
        bodyPanel.Controls.Add(chkDesktop);

        chkStartMenu = new CheckBox
        {
            Text = "📌  Добавить в меню «Пуск» и список приложений Windows",
            Checked = true,
            Location = new Point(8, 217),
            UseMnemonic = false,
            AutoSize = true,
            ForeColor = Color.White
        };
        bodyPanel.Controls.Add(chkStartMenu);

        chkFirewall = new CheckBox
        {
            Text = "🛡️  Добавить в исключения Брандмауэра Windows (входящие и исходящие)",
            Checked = true,
            Location = new Point(8, 244),
            UseMnemonic = false,
            AutoSize = true,
            ForeColor = Color.FromArgb(56, 189, 248)
        };
        bodyPanel.Controls.Add(chkFirewall);

        chkInstallCert = new CheckBox
        {
            Text = "🔐  Установить единый сертификат доверия STORM CERTIFICATE (SIGNATURE)",
            Checked = true,
            Location = new Point(8, 271),
            UseMnemonic = false,
            AutoSize = true,
            ForeColor = Color.FromArgb(52, 211, 153)
        };
        bodyPanel.Controls.Add(chkInstallCert);

        chkRunAfter = new CheckBox
        {
            Text = $"⚡  Запустить {AppDisplayName} сразу после завершения установки",
            Checked = true,
            Location = new Point(8, 298),
            UseMnemonic = false,
            AutoSize = true,
            ForeColor = Color.FromArgb(250, 204, 21)
        };
        bodyPanel.Controls.Add(chkRunAfter);

        // Индикатор установки внутри bodyPanel per standard
        progressBar = new ProgressBar
        {
            Location = new Point(4, 336),
            Size = new Size(788, 14),
            Style = ProgressBarStyle.Continuous,
            Value = 0,
            Visible = false
        };
        bodyPanel.Controls.Add(progressBar);

        lblStatus = new Label
        {
            Text = "",
            Location = new Point(4, 355),
            Size = new Size(788, 22),
            Font = new Font("Segoe UI", 9f, FontStyle.Bold),
            ForeColor = Color.FromArgb(52, 211, 153),
            UseMnemonic = false,
            Visible = false
        };
        bodyPanel.Controls.Add(lblStatus);

        this.Controls.Add(bodyPanel);

        // 4. BOTTOM PANEL (Dock = Bottom, Height = 64)
        bottomPanel = new Panel
        {
            Dock = DockStyle.Bottom,
            Height = 64,
            BackColor = Color.FromArgb(20, 16, 38),
            Padding = new Padding(22, 12, 22, 12)
        };

        btnCancel = new VolumetricButton
        {
            Text = "✖ Отмена",
            Size = new Size(130, 38),
            Location = new Point(516, 13),
            ForeColor = Color.White
        };
        btnCancel.Click += (s, e) =>
        {
            if (isInstalling)
            {
                btnCancel.Enabled = false;
                _installCts?.Cancel();
            }
            else
            {
                this.Close();
            }
        };
        bottomPanel.Controls.Add(btnCancel);

        btnInstall = new VolumetricButton
        {
            Text = "⚡ Установить",
            Size = new Size(160, 38),
            Location = new Point(658, 13),
            IsPrimary = true,
            PrimaryColor = currentAccent,
            SecondaryColor = Color.FromArgb(6, 182, 212),
            ForeColor = Color.White
        };
        btnInstall.Click += BtnInstall_Click;
        bottomPanel.Controls.Add(btnInstall);

        this.Controls.Add(bottomPanel);
    }

    private Bitmap? _headerLogoBitmap;
    private Bitmap? _stormLogoBitmap;

    private void HeaderPanel_Paint(object? sender, PaintEventArgs e)
    {
        var g = e.Graphics;
        g.SmoothingMode = SmoothingMode.AntiAlias;
        g.InterpolationMode = InterpolationMode.HighQualityBicubic;
        g.PixelOffsetMode = PixelOffsetMode.HighQuality;

        // App icon cleanly in top-right header (no frame, glow, or box)
        Rectangle iconRect = new Rectangle(headerPanel.Width - 80, 18, 56, 56);
        if (_headerLogoBitmap != null)
        {
            g.DrawImage(_headerLogoBitmap, iconRect);
        }

        // Bottom separator
        using var sepPen = new Pen(Color.FromArgb(40, 32, 64), 1f);
        g.DrawLine(sepPen, 0, headerPanel.Height - 1, headerPanel.Width, headerPanel.Height - 1);
    }

    private void BodyPanel_Paint(object? sender, PaintEventArgs e)
    {
        if (_stormLogoBitmap == null) return;
        var g = e.Graphics;
        g.SmoothingMode = SmoothingMode.AntiAlias;
        g.InterpolationMode = InterpolationMode.HighQualityBicubic;
        g.PixelOffsetMode = PixelOffsetMode.HighQuality;
        // Red-black STORM SOFT logo aligned directly under header icon (form X=760 -> body X=738)
        g.DrawImage(_stormLogoBitmap, new Rectangle(bodyPanel.Width - 58, 12, 56, 56));
    }

    private void DetectAndApplyDefaultLanguage()
    {
        int idx = DetectDefaultLanguageIndex();
        if (cmbLang.SelectedIndex != idx)
            cmbLang.SelectedIndex = idx;
        else
            ChangeLanguageByIndex(idx);
    }

    private void ChangeLanguageByIndex(int index)
    {
        currentLang = LangCodes[Math.Clamp(index, 0, LangCodes.Length - 1)];
        bool isRtl = currentLang == "ar" || currentLang == "ur";
        this.RightToLeft = isRtl ? RightToLeft.Yes : RightToLeft.No;
        this.RightToLeftLayout = isRtl;

        lblSubtitle.Text = T(0);
        lblModeTitle.Text = T(1);
        rbStandard.Text = T(2);
        rbPortable.Text = T(3);
        lblPathTitle.Text = T(4);
        btnBrowse.Text = T(5);
        lblDropHint.Text = T(6);
        lblOptionsTitle.Text = T(7);
        chkDesktop.Text = T(8);
        chkStartMenu.Text = T(9);
        chkFirewall.Text = T(10);
        chkInstallCert.Text = T(11);
        chkRunAfter.Text = T(12);
        btnCancel.Text = currentInstallStep == 6 ? T(22) : T(13);
        btnInstall.Text = currentInstallStep == 6 ? T(21) : T(14);

        if (currentInstallStep == 1) lblStatus.Text = T(15);
        else if (currentInstallStep == 2) lblStatus.Text = T(16);
        else if (currentInstallStep == 3) lblStatus.Text = T(17);
        else if (currentInstallStep == 4) lblStatus.Text = T(18);
        else if (currentInstallStep == 5) lblStatus.Text = T(19);
        else if (currentInstallStep == 6) lblStatus.Text = T(20);
        else if (currentInstallStep == 7) lblStatus.Text = T(23) + lastErrorMessage;
    }

    private void ApplyTheme(string theme)
    {
        (Color bg, Color hdr, Color fg) = theme switch
        {
            "NIGHT" => (Color.FromArgb(0, 0, 0), Color.FromArgb(6, 6, 9), Color.White),
            "DARK" => (Color.FromArgb(17, 19, 24), Color.FromArgb(24, 28, 36), Color.White),
            "DAY" => (Color.FromArgb(241, 245, 249), Color.FromArgb(226, 232, 240), Color.FromArgb(15, 23, 42)),
            "FANTASY" => (Color.FromArgb(14, 19, 36), Color.FromArgb(22, 30, 56), Color.FromArgb(254, 249, 195)),
            "CYBERPUNK" => (Color.FromArgb(11, 10, 16), Color.FromArgb(22, 16, 34), Color.FromArgb(252, 238, 9)),
            "WARHAMMER 40K" => (Color.FromArgb(12, 10, 8), Color.FromArgb(26, 19, 15), Color.FromArgb(254, 240, 138)),
            "ELEMENTAL" => (Color.FromArgb(9, 19, 24), Color.FromArgb(14, 30, 38), Color.White),
            "STORM" => (Color.FromArgb(7, 5, 16), Color.FromArgb(16, 11, 36), Color.White),
            _ => (Color.FromArgb(13, 11, 24), Color.FromArgb(20, 16, 38), Color.White)
        };

        this.BackColor = bg;
        bodyPanel.BackColor = bg;
        headerPanel.BackColor = hdr;
        bottomPanel.BackColor = hdr;
        lblTitle.ForeColor = fg;
        lblModeTitle.ForeColor = fg;
        lblPathTitle.ForeColor = fg;
        lblOptionsTitle.ForeColor = fg;
        rbStandard.ForeColor = fg;
        rbPortable.ForeColor = fg;
        chkDesktop.ForeColor = fg;
        chkStartMenu.ForeColor = fg;
        headerPanel.Invalidate();
        bodyPanel.Invalidate();
        btnBrowse.Invalidate();
        btnCancel.Invalidate();
        btnInstall.Invalidate();
    }

    private void ApplyAccent(int index)
    {
        Color[] accents =
        {
            Color.FromArgb(139, 92, 246),  // Violet
            Color.FromArgb(6, 182, 212),   // Cyan
            Color.FromArgb(59, 130, 246),  // Electric Blue
            Color.FromArgb(99, 102, 241),  // Royal Indigo
            Color.FromArgb(20, 184, 166),  // Teal Mint
            Color.FromArgb(16, 185, 129),  // Emerald Green
            Color.FromArgb(132, 204, 22),  // Neon Lime
            Color.FromArgb(245, 158, 11),  // Amber Gold
            Color.FromArgb(249, 115, 22),  // Solar Orange
            Color.FromArgb(239, 68, 68),   // Crimson Red
            Color.FromArgb(244, 63, 94),   // Rose Pink
            Color.FromArgb(236, 72, 153),  // Magenta Fuchsia
            Color.FromArgb(148, 163, 184)  // Platinum Silver
        };
        currentAccent = accents[Math.Clamp(index, 0, accents.Length - 1)];
        btnInstall.PrimaryColor = currentAccent;
        lblSubtitle.ForeColor = currentAccent;
        headerPanel.Invalidate();
        btnInstall.Invalidate();
    }

    private void Mode_CheckedChanged(object? sender, EventArgs e)
    {
        if (isInstalling) return;
        if (rbPortable.Checked)
        {
            txtInstallPath.Text = Path.Combine(AppDomain.CurrentDomain.BaseDirectory, $"{AppFolderName} PORTABLE");
            chkDesktop.Checked = false;
            chkStartMenu.Checked = false;
        }
        else
        {
            txtInstallPath.Text = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles), AppFolderName);
            chkDesktop.Checked = true;
            chkStartMenu.Checked = true;
        }
    }

    private void BtnBrowse_Click(object? sender, EventArgs e)
    {
        if (isInstalling) return;
        using var fbd = new FolderBrowserDialog
        {
            Description = $"{AppDisplayName} {AppVersion}",
            UseDescriptionForTitle = true
        };
        if (fbd.ShowDialog() == DialogResult.OK)
        {
            txtInstallPath.Text = Path.Combine(fbd.SelectedPath, AppFolderName);
        }
    }

    private async void BtnInstall_Click(object? sender, EventArgs e)
    {
        if (isInstalling) return;
        isInstalling = true;
        _installCts?.Dispose();
        _installCts = new System.Threading.CancellationTokenSource();
        var ct = _installCts.Token;
        btnInstall.Enabled = false;
        btnCancel.Enabled = true;
        progressBar.Visible = true;
        lblStatus.Visible = true;

        try
        {
            string targetDir = txtInstallPath.Text.Trim();
            if (string.IsNullOrEmpty(targetDir))
            {
                targetDir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles), AppFolderName);
            }
            Directory.CreateDirectory(targetDir);

            // Шаг 1: Остановка запущенных процессов
            currentInstallStep = 1; lblStatus.Text = T(15);
            progressBar.Value = 10;
            await Task.Delay(120);

            foreach (var procName in new[] { "STORM SWITCH BOX", "StormSwitchBox" })
            {
                foreach (var p in Process.GetProcessesByName(procName))
                {
                    try { p.Kill(); p.WaitForExit(1500); } catch { }
                }
            }
            string legacyExePath = Path.Combine(targetDir, LegacyExeName);
            if (File.Exists(legacyExePath)) { try { File.Delete(legacyExePath); } catch { } }

            string targetExe = Path.Combine(targetDir, ExeName);
            string targetIco = Path.Combine(targetDir, IcoName);
            string targetCer = Path.Combine(targetDir, "STORM_CERTIFICATE.cer");

            // Извлекаем иконку app.ico в каталог установки для ярлыков и панели управления
            ExtractResource("app.ico", targetIco);

            // Шаг 2: Установка сертификата STORM
            if (chkInstallCert.Checked)
            {
                currentInstallStep = 2; lblStatus.Text = T(16);
                progressBar.Value = 25;
                await Task.Delay(100);
                ExtractCertificateResource(targetCer);
                if (File.Exists(targetCer))
                {
                    InstallCertificateSilently(targetCer);
                }
            }

            // Шаг 3: Распаковка дистрибутива
            currentInstallStep = 3; lblStatus.Text = T(17);
            progressBar.Value = 40;
            await Task.Delay(100);

            await Task.Run(() =>
            {
                var asm = Assembly.GetExecutingAssembly();
                foreach (var name in asm.GetManifestResourceNames())
                {
                    if (name.EndsWith("Payload.zip", StringComparison.OrdinalIgnoreCase))
                    {
                        using var s = asm.GetManifestResourceStream(name);
                        if (s != null)
                        {
                            using var zip = new ZipArchive(s, ZipArchiveMode.Read);
                            int total = Math.Max(1, zip.Entries.Count);
                            int done = 0;
                            int lastReportedPct = 40;
                            foreach (var entry in zip.Entries)
                            {
                                ct.ThrowIfCancellationRequested();
                                string outPath = GetSafeZipExtractPath(targetDir, entry.FullName);
                                if (string.IsNullOrEmpty(entry.Name))
                                {
                                    Directory.CreateDirectory(outPath);
                                    continue;
                                }

                                string? outDir = Path.GetDirectoryName(outPath);
                                if (!string.IsNullOrEmpty(outDir))
                                    Directory.CreateDirectory(outDir);

                                entry.ExtractToFile(outPath, overwrite: true);
                                try { DeleteFileW(outPath + ":Zone.Identifier"); } catch { }
                                done++;
                                int pct = 40 + (int)((float)done / total * 45);
                                if (pct != lastReportedPct)
                                {
                                    lastReportedPct = pct;
                                    this.Invoke(new Action(() => progressBar.Value = Math.Min(85, pct)));
                                }
                            }
                        }
                    }
                }
            });

            // Портативный режим
            if (rbPortable.Checked)
            {
                File.WriteAllText(Path.Combine(targetDir, ".portable"), $"{AppDisplayName} PORTABLE MODE\n");
                Directory.CreateDirectory(Path.Combine(targetDir, "data"));
            }
            else
            {
                string portableMarker = Path.Combine(targetDir, ".portable");
                if (File.Exists(portableMarker))
                    try { File.Delete(portableMarker); } catch { }
            }

            // Шаг 4: Создание ярлыков
            currentInstallStep = 4; lblStatus.Text = T(18);
            progressBar.Value = 90;
            await Task.Delay(80);

            if (chkDesktop.Checked)
            {
                string desktop = Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory);
                CreateShortcut(Path.Combine(desktop, $"{AppDisplayName}.lnk"), targetExe, targetIco, $"{AppDisplayName} {AppVersion}");
            }

            try { DeleteFileW(targetExe + ":Zone.Identifier"); } catch { }

            if (chkStartMenu.Checked)
            {
                string programs = Environment.GetFolderPath(Environment.SpecialFolder.Programs);
                string startDir = Path.Combine(programs, AppFolderName);
                Directory.CreateDirectory(startDir);
                CreateShortcut(Path.Combine(programs, $"{AppDisplayName}.lnk"), targetExe, targetIco, AppDisplayName);
                CreateShortcut(Path.Combine(startDir, $"{AppDisplayName}.lnk"), targetExe, targetIco, AppDisplayName);
            }

            // Регистрация в реестре Windows (Установленные приложения / DisplayIcon)
            if (!rbPortable.Checked)
            {
                RegisterUninstall(targetDir, targetExe, targetIco);
            }

            // Шаг 5: Настройка Брандмауэра
            if (chkFirewall.Checked)
            {
                currentInstallStep = 5; lblStatus.Text = T(19);
                progressBar.Value = 95;
                await Task.Delay(80);
                AddFirewallRules(targetExe, AppDisplayName);
            }

            // Шаг 6: Финализация
            progressBar.Value = 100;
            currentInstallStep = 6;
            lblStatus.Text = T(20);
            btnInstall.Text = T(21);
            btnInstall.Enabled = false;
            btnCancel.Text = T(22);
            btnCancel.Enabled = false;

            SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, IntPtr.Zero, IntPtr.Zero);

            if (chkRunAfter.Checked && File.Exists(targetExe))
            {
                Process.Start(new ProcessStartInfo
                {
                    FileName = "explorer.exe",
                    Arguments = $"\"{targetExe}\"",
                    UseShellExecute = true
                });
            }

            await Task.Delay(500);
            this.Close();
        }
        catch (OperationCanceledException)
        {
            progressBar.Value = 0;
            lblStatus.ForeColor = Color.FromArgb(245, 158, 11);
            lblStatus.Text = T(24);
            btnInstall.Enabled = true;
            btnCancel.Enabled = true;
            isInstalling = false;
        }
        catch (Exception ex)
        {
            progressBar.Value = 100;
            lblStatus.ForeColor = Color.FromArgb(239, 68, 68);
            currentInstallStep = 7; lastErrorMessage = ex.Message; lblStatus.Text = T(23) + ex.Message;
            btnInstall.Enabled = true;
            isInstalling = false;
        }
    }

    private static string GetSafeZipExtractPath(string targetDir, string entryFullName)
    {
        string normalizedRoot = Path.GetFullPath(targetDir).TrimEnd(Path.DirectorySeparatorChar, Path.AltDirectorySeparatorChar) + Path.DirectorySeparatorChar;
        string sanitizedEntry = entryFullName.Replace('/', Path.DirectorySeparatorChar).TrimStart(Path.DirectorySeparatorChar);
        string candidate = Path.GetFullPath(Path.Combine(normalizedRoot, sanitizedEntry));
        if (!candidate.StartsWith(normalizedRoot, StringComparison.OrdinalIgnoreCase))
        {
            throw new InvalidOperationException($"Unsafe archive entry path blocked: {entryFullName}");
        }
        return candidate;
    }

    private void ExtractCertificateResource(string targetPath)
    {
        if (!ExtractResource("STORM_CERTIFICATE.cer", targetPath))
        {
            ExtractResource("STORM_SERTIFICATE.cer", targetPath);
        }
    }

    private bool ExtractResource(string resName, string targetPath)
    {
        try
        {
            var asm = Assembly.GetExecutingAssembly();
            foreach (var n in asm.GetManifestResourceNames())
            {
                if (n.EndsWith(resName, StringComparison.OrdinalIgnoreCase))
                {
                    using var s = asm.GetManifestResourceStream(n);
                    if (s != null)
                    {
                        using var fs = File.Create(targetPath);
                        s.CopyTo(fs);
                        return true;
                    }
                    return false;
                }
            }
        }
        catch { }
        return false;
    }

    private void InstallCertificateSilently(string certPath)
    {
        try
        {
            using var cert = new X509Certificate2(certPath);
            using var store = new X509Store(StoreName.Root, StoreLocation.LocalMachine);
            store.Open(OpenFlags.ReadWrite);
            store.Add(cert);
        }
        catch { }
        try
        {
            using var cert = new X509Certificate2(certPath);
            using var store = new X509Store(StoreName.TrustedPublisher, StoreLocation.LocalMachine);
            store.Open(OpenFlags.ReadWrite);
            store.Add(cert);
        }
        catch { }
    }

    private void RegisterUninstall(string targetDir, string targetExe, string targetIco)
    {
        try
        {
            string desktopLnk = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory), $"{AppDisplayName}.lnk");
            string startDir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.CommonPrograms), AppDisplayName);
            string uninstallScript = Path.Combine(targetDir, "uninstall.cmd");
            string scriptContent =
                "@echo off\r\n" +
                "chcp 65001 > nul\r\n" +
                "taskkill /F /IM \"STORM SWITCH BOX.exe\" > nul 2>&1\r\n" +
                "taskkill /F /IM StormSwitchBox.exe > nul 2>&1\r\n" +
                $"del /F /Q \"{desktopLnk}\" > nul 2>&1\r\n" +
                $"rmdir /S /Q \"{startDir}\" > nul 2>&1\r\n" +
                $"netsh advfirewall firewall delete rule name=\"{AppDisplayName}\" > nul 2>&1\r\n" +
                "reg delete \"HKLM\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\STORM_SWITCH_BOX\" /f > nul 2>&1\r\n" +
                "reg delete \"HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\STORM_SWITCH_BOX\" /f > nul 2>&1\r\n" +
                "cd /d \"%TEMP%\"\r\n" +
                $"rmdir /S /Q \"{targetDir}\" > nul 2>&1\r\n";
            File.WriteAllText(uninstallScript, scriptContent, new System.Text.UTF8Encoding(false));

            using var key = Registry.LocalMachine.CreateSubKey(@"Software\Microsoft\Windows\CurrentVersion\Uninstall\STORM_SWITCH_BOX")
                         ?? Registry.CurrentUser.CreateSubKey(@"Software\Microsoft\Windows\CurrentVersion\Uninstall\STORM_SWITCH_BOX");
            if (key != null)
            {
                key.SetValue("DisplayName", AppDisplayName);
                key.SetValue("DisplayVersion", AppVersion);
                key.SetValue("Publisher", "STORM TEAM");
                key.SetValue("DisplayIcon", File.Exists(targetIco) ? $"{targetIco},0" : $"{targetExe},0");
                key.SetValue("InstallLocation", targetDir);
                key.SetValue("UninstallString", $"cmd.exe /c \"{uninstallScript}\"");
                key.SetValue("NoModify", 1, RegistryValueKind.DWord);
                key.SetValue("NoRepair", 1, RegistryValueKind.DWord);
            }
        }
        catch { }
    }

    private void CreateShortcut(string shortcutPath, string targetExe, string iconPath, string description)
    {
        try
        {
            Type? shellType = Type.GetTypeFromProgID("WScript.Shell");
            if (shellType != null)
            {
                dynamic? shell = Activator.CreateInstance(shellType);
                if (shell != null)
                {
                    dynamic shortcut = shell.CreateShortcut(shortcutPath);
                    shortcut.TargetPath = targetExe;
                    shortcut.WorkingDirectory = Path.GetDirectoryName(targetExe);
                    shortcut.Description = description;
                    if (File.Exists(iconPath))
                        shortcut.IconLocation = $"{iconPath},0";
                    else
                        shortcut.IconLocation = $"{targetExe},0";
                    shortcut.Save();
                }
            }
        }
        catch { }
    }

    private void AddFirewallRules(string exePath, string ruleName)
    {
        try
        {
            Process.Start(new ProcessStartInfo
            {
                FileName = "netsh",
                Arguments = $"advfirewall firewall add rule name=\"{ruleName} Inbound\" dir=in action=allow program=\"{exePath}\" enable=yes",
                CreateNoWindow = true,
                UseShellExecute = false
            })?.WaitForExit(2000);

            Process.Start(new ProcessStartInfo
            {
                FileName = "netsh",
                Arguments = $"advfirewall firewall add rule name=\"{ruleName} Outbound\" dir=out action=allow program=\"{exePath}\" enable=yes",
                CreateNoWindow = true,
                UseShellExecute = false
            })?.WaitForExit(2000);
        }
        catch { }
    }

    public static GraphicsPath GetRoundedRectPath(Rectangle rect, int radius)
    {
        var path = new GraphicsPath();
        int d = radius * 2;
        path.AddArc(rect.X, rect.Y, d, d, 180, 90);
        path.AddArc(rect.Right - d, rect.Y, d, d, 270, 90);
        path.AddArc(rect.Right - d, rect.Bottom - d, d, d, 0, 90);
        path.AddArc(rect.X, rect.Bottom - d, d, d, 90, 90);
        path.CloseFigure();
        return path;
    }

    public static int RunSilentInstall(string[] args)
    {
        try
        {
            string targetDir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles), AppFolderName);
            foreach (var arg in args)
            {
                if (arg.StartsWith("/DIR=", StringComparison.OrdinalIgnoreCase))
                {
                    string custom = arg.Substring(5).Trim('"').Trim();
                    if (!string.IsNullOrWhiteSpace(custom))
                        targetDir = custom;
                }
            }
            Directory.CreateDirectory(targetDir);
            bool wasPortable = File.Exists(Path.Combine(targetDir, ".portable"));

            foreach (var procName in new[] { "STORM SWITCH BOX", "StormSwitchBox" })
            {
                foreach (var p in Process.GetProcessesByName(procName))
                {
                    try { p.Kill(); p.WaitForExit(1500); } catch { }
                }
            }
            string legacyExePath = Path.Combine(targetDir, LegacyExeName);
            if (File.Exists(legacyExePath)) { try { File.Delete(legacyExePath); } catch { } }

            string targetExe = Path.Combine(targetDir, ExeName);
            string targetIco = Path.Combine(targetDir, IcoName);
            string targetCer = Path.Combine(targetDir, "STORM_CERTIFICATE.cer");

            var form = new InstallerForm();
            form.ExtractResource("app.ico", targetIco);
            form.ExtractCertificateResource(targetCer);
            if (File.Exists(targetCer))
                form.InstallCertificateSilently(targetCer);

            var asm = Assembly.GetExecutingAssembly();
            foreach (var name in asm.GetManifestResourceNames())
            {
                if (name.EndsWith("Payload.zip", StringComparison.OrdinalIgnoreCase))
                {
                    using var s = asm.GetManifestResourceStream(name);
                    if (s != null)
                    {
                        using var zip = new ZipArchive(s, ZipArchiveMode.Read);
                        foreach (var entry in zip.Entries)
                        {
                            string outPath = GetSafeZipExtractPath(targetDir, entry.FullName);
                            if (string.IsNullOrEmpty(entry.Name))
                            {
                                Directory.CreateDirectory(outPath);
                                continue;
                            }
                            string? outDir = Path.GetDirectoryName(outPath);
                            if (!string.IsNullOrEmpty(outDir))
                                Directory.CreateDirectory(outDir);
                            entry.ExtractToFile(outPath, overwrite: true);
                            try { DeleteFileW(outPath + ":Zone.Identifier"); } catch { }
                        }
                    }
                }
            }

            if (!wasPortable)
            {
                string portableMarker = Path.Combine(targetDir, ".portable");
                if (File.Exists(portableMarker))
                    try { File.Delete(portableMarker); } catch { }
                form.RegisterUninstall(targetDir, targetExe, targetIco);
            }
            return 0;
        }
        catch
        {
            return 1;
        }
    }

    [STAThread]
    public static int Main(string[] args)
    {
        foreach (var a in args)
        {
            if (a.Equals("/VERYSILENT", StringComparison.OrdinalIgnoreCase) ||
                a.Equals("/SILENT", StringComparison.OrdinalIgnoreCase) ||
                a.Equals("-silent", StringComparison.OrdinalIgnoreCase))
            {
                return RunSilentInstall(args);
            }
        }
        using var singleMutex = new System.Threading.Mutex(true, @"Global\STORM_SWITCH_BOX_Installer_Mutex", out bool createdNew);
        if (!createdNew)
        {
            return 0;
        }
        Application.EnableVisualStyles();
        Application.SetCompatibleTextRenderingDefault(false);
        Application.Run(new InstallerForm());
        return 0;
    }
}
