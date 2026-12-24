using System;
using System.Linq;
using System.Collections.Generic;
using System.Globalization;
using System.Runtime.InteropServices;
using System.Text.Json.Serialization;

namespace StormSwitchBox.Models
{
    public class AppSettings
    {
        [DllImport("kernel32.dll", SetLastError = false)]
        private static extern ushort GetUserDefaultUILanguage();

        public static string GetDefaultOsLanguage()
        {
            try
            {
                string? iso = null;
                string? cultureName = null;
                try
                {
                    ushort langId = GetUserDefaultUILanguage();
                    if (langId != 0)
                    {
                        var cult = CultureInfo.GetCultureInfo(langId);
                        iso = cult.TwoLetterISOLanguageName.ToLowerInvariant();
                        cultureName = cult.Name;
                    }
                }
                catch { }

                if (string.IsNullOrEmpty(iso))
                {
                    var currentUi = CultureInfo.CurrentUICulture;
                    iso = currentUi.TwoLetterISOLanguageName.ToLowerInvariant();
                    cultureName = currentUi.Name;
                }

                if (string.IsNullOrEmpty(iso))
                {
                    var installedUi = CultureInfo.InstalledUICulture;
                    iso = installedUi.TwoLetterISOLanguageName.ToLowerInvariant();
                    cultureName = installedUi.Name;
                }

                if (!string.IsNullOrEmpty(cultureName) &&
                    (cultureName.Equals("zh-TW", StringComparison.OrdinalIgnoreCase) ||
                     cultureName.Equals("zh-HK", StringComparison.OrdinalIgnoreCase) ||
                     cultureName.Equals("zh-MO", StringComparison.OrdinalIgnoreCase) ||
                     cultureName.StartsWith("zh-Hant", StringComparison.OrdinalIgnoreCase)))
                {
                    return "zh-TW";
                }

                return iso switch
                {
                    "de" => "de",
                    "en" => "en",
                    "es" => "es",
                    "fr" => "fr",
                    "it" => "it",
                    "pt" => "pt-BR",
                    "vi" => "vi",
                    "be" => "be",
                    "ru" => "ru",
                    "uk" => "uk",
                    "ur" => "ur",
                    "ar" => "ar",
                    "hi" => "hi",
                    "bn" => "bn",
                    "ja" => "ja",
                    "zh" => "zh",
                    _ => "en"
                };
            }
            catch
            {
                return "en";
            }
        }

        public static string NormalizeLanguageCode(string? code)
        {
            if (string.IsNullOrWhiteSpace(code) ||
                string.Equals(code, "system", StringComparison.OrdinalIgnoreCase) ||
                string.Equals(code, "auto", StringComparison.OrdinalIgnoreCase))
            {
                return GetDefaultOsLanguage();
            }

            string clean = code.Trim().ToLowerInvariant();
            return clean switch
            {
                "de" or "en" or "es" or "fr" or "it" or "vi" or "be" or "ru" or "uk" or "ur" or "ar" or "hi" or "bn" or "ja" or "zh" => clean,
                "pt" or "pt-br" or "pt-pt" => "pt-BR",
                "zh-tw" or "zh-cn" or "zh-sg" or "zh-hk" or "zh-mo" or "zh-hant" or "zh-hans" or "zh-hant-tw" => "zh",
                "ko" => "en",
                _ => GetDefaultOsLanguage()
            };
        }

        public static string NormalizeThemeName(string? theme)
        {
            if (string.IsNullOrWhiteSpace(theme)) return "STORM MIDNIGHT";
            string upper = theme.Trim().ToUpperInvariant();
            return upper switch
            {
                "STORM MIDNIGHT" or "MIDNIGHT" => "STORM MIDNIGHT",
                "STORM NIGHT" or "NIGHT" => "STORM NIGHT",
                "STORM DARK" or "DARK" => "STORM DARK",
                "STORM DAY" or "DAY" => "STORM DAY",
                "STORM FANTASY" or "FANTASY" => "STORM FANTASY",
                "STORM CYBERPUNK" or "CYBERPUNK" => "STORM CYBERPUNK",
                "STORM WARHAMMER 40K" or "WARHAMMER 40K" or "WARHAMMER" => "STORM WARHAMMER 40K",
                "STORM ELEMENTAL" or "ELEMENTAL" or "STORM MATRIX" or "MATRIX" => "STORM ELEMENTAL",
                "STORM" or "STORM CRIMSON" or "CRIMSON" => "STORM",
                _ => "STORM MIDNIGHT"
            };
        }

        public static string NormalizeAccentColor(string? hex)
        {
            if (string.IsNullOrWhiteSpace(hex) || string.Equals(hex.Trim(), "Default", StringComparison.OrdinalIgnoreCase))
                return "Default";
            return hex.Trim().ToUpperInvariant() switch
            {
                "#0078D4" => "#3B82F6",
                "#107C41" => "#10B981",
                "#8E44AD" => "#8B5CF6",
                "#E67E22" => "#F97316",
                "#E74C3C" => "#EF4444",
                "#8B5CF6" or "#06B6D4" or "#3B82F6" or "#6366F1" or "#14B8A6" or "#10B981" or "#84CC16" or
                "#F59E0B" or "#F97316" or "#EF4444" or "#F43F5E" or "#EC4899" or "#E2E8F0" => hex.Trim().ToUpperInvariant(),
                _ => "Default"
            };
        }

        // Окно
        public string AppVersion { get; set; } = App.AppVersionString;
        public string Language { get; set; } = GetDefaultOsLanguage(); // 16 canonical languages
        public int WindowX { get; set; } = -1;
        public int WindowY { get; set; } = -1;
        public int WindowWidth { get; set; } = 1280;
        public int WindowHeight { get; set; } = 800;
        public string WindowState { get; set; } = "Normal";
        public string AppFont { get; set; } = "Inter";
        
        // Папки эмуляторов (STORM SWITCH, Yuzu, Ryujinx, Suyu и др.)
        public List<string> EmulatorDirectories { get; set; } = new();
        
        // Рабочие параметры алгоритмов
        public int CompressionLevel { get; set; } = 22;
        public int KeyGeneration { get; set; } = 19;
        public bool UnpackStitched { get; set; } = false;
        public bool ComplexFolders { get; set; } = true;   // По умолчанию ВКЛЮЧЕН
        public bool SmartProcessing { get; set; } = true;  // Умная обработка файлов (По умолчанию ВКЛЮЧЕНА)
        public int MultiContentBuildMode { get; set; } = 0; // 0 = Smart Auto, 1 = Force HardPatch, 2 = Fast Multi-Content
        public bool ForceMultiRebuild { get => SmartProcessing; set => SmartProcessing = value; }  // Для совместимости
        public bool DeleteSourceOnSuccess { get; set; } = false;
        public bool TrimXci { get; set; } = false;         // По умолчанию ВЫКЛЮЧЕН
        public bool RemoveTitlerights { get; set; } = false; // Удалить Titlerights (ticketless NSP)
        public bool RemoveDeltaNca { get; set; } = true;     // Удалить Delta NCA из обновлений
        public bool OptimizeModAssets { get; set; } = true;  // Оптимизация ассетов модов (Oxipng и очистка мусора)
        public bool SplitFat32 { get; set; } = false;        // Разделить >4GB для FAT32
        public bool SolidCompression { get; set; } = true;  // Использовать внешний nsz.exe для Block NSZ сжатия (иначе нативный движок)
        public bool AutoInject60FpsPatches { get; set; } = false; // Авто-инъекция патчей 60 FPS и твиков графики
        public bool EnableDlcCompletenessCheck { get; set; } = true; // Инспектор полноты дополнений (DLC Completeness)
        public List<string> KeepLanguages { get; set; } = new List<string> { "ru", "ru-RU", "en-US", "en-GB", "en" };
        public int UsedCores { get; set; } = 16;
        public int ConcurrentTasks { get; set; } = 3;
        public string KeysVersion { get; set; } = "";
        public string KeysPath { get; set; } = "";

        // Настройки Nintendo Switch 2 (Ounce / NVN2)
        public string Switch2KeysPath { get; set; } = "";
        public string Switch2TitleKeysPath { get; set; } = "";
        public string Switch2KeysVersion { get; set; } = "";
        public string Switch2DefaultFormat { get; set; } = "NSZ"; // NSZ, NSP, XCI, XCZ
        public int Switch2SelectedFormatIndex { get; set; } = 0; // 0 = NSZ, 1 = NSP, 2 = XCI, 3 = XCZ
        public bool Switch2BlockCompression { get; set; } = true;
        public int Switch2CompressionLevel { get; set; } = 18;
        public bool Switch2CompressionLevelInitialized { get; set; } = false;
        public int Switch2BlockSizeIndex { get; set; } = 2; // 0 = 256 КБ, 1 = 512 КБ, 2 = 1 МБ (Рекомендуется), 3 = 2 МБ, 4 = 4 МБ
        public int Switch2ThreadsIndex { get; set; } = 0; // 0 = Авто (Оптимально), 1 = 2 потока, 2 = 4 потока, 3 = 8 потоков, 4 = Максимум
        public bool Switch2SmartShrink { get; set; } = true;
        public bool Switch2AutoStitchMultiContent { get; set; } = true;
        public bool Switch2HardPatchRomFs { get; set; } = true;
        public bool Switch2ZstdRomFsHandling { get; set; } = true;
        public bool Switch2AutoInjectMods { get; set; } = true;
        public string Switch2ModsFolder { get; set; } = "";
        public bool Switch2DlcUnlocker { get; set; } = true;
        public bool Switch2StripPersonalizedTickets { get; set; } = true;
        public bool Switch2PatchMinRequiredOs { get; set; } = true;
        public bool Switch2VerifyIntegrityAfterBuild { get; set; } = true;
        public bool Switch2DeleteSourceOnSuccess { get; set; } = false;
        public string Switch2DownloadsFolder { get; set; } = "";

        // Настройки Nintendo 3DS
        public string KeysPath3ds { get; set; } = "";
        public string DefaultFormat3ds { get; set; } = "BCCI"; // BCCI, BCXI, BCIA, ZCCI, ZCXI, ZCIA, Z3DSX, Z3DS, CCI, 3DS, CXI, CIA, 3DSX
        public bool HardPatch3ds { get; set; } = true;
        public int SelectedFormatIndex3ds { get; set; } = 0; // 0 = 3DS, 1 = CIA, 2 = CXI
        public int SelectedPlatformIndex { get; set; } = 0; // 0 = Switch, 1 = 3DS
        public int SelectedSettingsTab { get; set; } = 0; // 0 = General, 1 = Switch, 2 = 3DS

        // Понижение версии прошивки (RSV Cap)
        public int RsvCap { get; set; } = 268435656; // FW 18.0
        public bool EnableRsvCap { get; set; } = true;

        // Папка наблюдения Switch (Watch Folder Switch)
        public string WatchFolderSwitch { get; set; } = "";
        public bool EnableWatchFolderSwitch { get; set; } = false;
        public int WatchFolderActionSwitch { get; set; } = 0; // 0 = Сжатие, 1 = Распаковка, 2 = Упаковка, 3 = Конвертация, 4 = Мульти-контент, 5 = Проверка
        public int WatchFolderFormatSwitch { get; set; } = 1; // 0 = NSP, 1 = NSZ, 2 = XCI, 3 = XCZ

        // Папка наблюдения 3DS (Watch Folder 3DS)
        public string WatchFolder3ds { get; set; } = "";
        public bool EnableWatchFolder3ds { get; set; } = false;
        public int WatchFolderAction3ds { get; set; } = 0; // 0 = Конвертация, 1 = Распаковка, 2 = Упаковка, 3 = Мульти-контент, 4 = Проверка
        public int WatchFolderFormat3ds { get; set; } = 0; // 0 = 3DS, 1 = CIA, 2 = CXI

        // Совместимость со старыми настройками
        public string WatchFolder { get => WatchFolderSwitch; set => WatchFolderSwitch = value; }
        public bool EnableWatchFolder { get => EnableWatchFolderSwitch; set => EnableWatchFolderSwitch = value; }
        public int WatchFolderAction { get => WatchFolderActionSwitch; set => WatchFolderActionSwitch = value; }
        public int WatchFolderFormat { get => WatchFolderFormatSwitch; set => WatchFolderFormatSwitch = value; }

        // Автозагрузка и кэширование обложек библиотеки игр (по умолчанию ВЫКЛЮЧЕНО, чтобы не скачивать 12+ ГБ обложек для 19 платформ)
        public bool AutoDownloadCovers { get; set; } = false;

        // Уведомления и оформление
        public bool EnableSoundNotifications { get; set; } = true;
        public bool MinimizeToTrayOnClose { get; set; } = true;
        public string AccentColorTheme { get; set; } = "Default";
        public string AppTheme { get; set; } = "STORM MIDNIGHT";

        // Выходной формат (по умолчанию NSZ)
        public int SelectedFormatIndex { get; set; } = 1;
        public bool SwitchDefaultNszInitialized { get; set; } = false;

        // Пути сохранения (выходная папка для каждого режима)
        public string LastOutPath_Convert { get; set; } = "";
        public string LastOutPath_Multi { get; set; } = "";
        public string LastOutPath_Homebrew { get; set; } = "";
        public string LastOutPath_Pack { get; set; } = "";
        public string LastOutPath_Update { get; set; } = "";
        public string LastOutPath_Unpack { get; set; } = "";
        public string LastOutPath_3ds { get; set; } = "";
        public string LastOutPath_Switch2 { get; set; } = "";

        public string GetOutPathForPage(string pageKey) => (pageKey ?? "").ToLowerInvariant() switch
        {
            "unpack" => LastOutPath_Unpack,
            "pack" => LastOutPath_Pack,
            "3ds" or "3ds_unpack" or "3ds_pack" => LastOutPath_3ds,
            "convert" => LastOutPath_Convert,
            "multi" => LastOutPath_Multi,
            "homebrew" => LastOutPath_Homebrew,
            "update" => LastOutPath_Update,
            _ => OutputFolder
        };
        
        // Выходная папка по умолчанию для Switch
        public string OutputFolder { get; set; } = "";
        public string OutputFolderSwitch2 { get; set; } = "";
        // Каталог для архивов SDMC
        public string SdmcArchiveFolder { get; set; } = "";
        // Выходная папка по умолчанию для 3DS
        public string OutputFolder3ds { get; set; } = "";
        
        // Каталог
        public List<string> CatalogFolders { get; set; } = new();
        public List<string> CatalogRecursiveFolders { get; set; } = new();
        public Dictionary<string, string> VersionOverrides { get; set; } = new();
        public Dictionary<string, SkippedRuTrackerUpdateEntry> SkippedRuTrackerUpdates { get; set; } = new(StringComparer.OrdinalIgnoreCase);

        public bool IsCatalogFolderRecursive(string? folderPath)
        {
            if (string.IsNullOrWhiteSpace(folderPath) || CatalogRecursiveFolders == null) return false;
            string norm = folderPath.TrimEnd('\\', '/');
            return CatalogRecursiveFolders.Any(f => f != null && f.TrimEnd('\\', '/').Equals(norm, StringComparison.OrdinalIgnoreCase));
        }

        public void SetCatalogFolderRecursive(string? folderPath, bool recursive)
        {
            if (string.IsNullOrWhiteSpace(folderPath)) return;
            CatalogRecursiveFolders ??= new List<string>();
            string norm = folderPath.TrimEnd('\\', '/');
            CatalogRecursiveFolders.RemoveAll(f => f != null && f.TrimEnd('\\', '/').Equals(norm, StringComparison.OrdinalIgnoreCase));
            if (recursive)
                CatalogRecursiveFolders.Add(folderPath);
        }

        // Состояние интерфейса
        public bool TaskPanelVisible { get; set; } = true;
        public double LogPanelHeight { get; set; } = 130;
        public Dictionary<string, bool> ColumnVisibility { get; set; } = new();
        public Dictionary<string, int> ColumnWidths { get; set; } = new();

        // Интеграция с RuTracker и Облачным загрузчиком модов (6.0.0)
        public string RuTrackerMirror { get; set; } = "rutracker.org";
        public bool RuTrackerUseDoH { get; set; } = true;
        public string RuTrackerProxy { get; set; } = "";
        public string RuTrackerUsername { get; set; } = "";
        public string RuTrackerCookie { get; set; } = "";
        public string RuTrackerDownloadFolder { get; set; } = "";
        [System.Text.Json.Serialization.JsonPropertyName("RuTrackerAutoBuildTaskV2")]
        public bool RuTrackerAutoBuildTask { get; set; } = true;
        public bool RuTrackerDeleteSourceOnSuccess { get; set; } = true;
        public string RuTrackerCfClearance { get; set; } = "";
        public string RuTrackerUserAgent { get; set; } = "";
        public string RuTrackerSpeedLimitMode { get; set; } = "AutoHeadroom"; // AutoHeadroom, Custom, Unlimited
        public int RuTrackerMaxConcurrentDownloads { get; set; } = 4;
        public double RuTrackerGlobalSpeedLimitMbPerSec { get; set; } = 0.0;
        public double RuTrackerAutoHeadroomReserveMbPerSec { get; set; } = 2.0;
        public double RuTrackerObservedPeakBandwidthMbPerSec { get; set; } = 0.0;
    }

    public sealed class SkippedRuTrackerUpdateEntry
    {
        public string Version { get; set; } = string.Empty;
        public int PatchInt { get; set; }
        public int DlcCount { get; set; }
        public string TopicId { get; set; } = string.Empty;
        public string SkippedAtUtc { get; set; } = string.Empty;
    }
}

