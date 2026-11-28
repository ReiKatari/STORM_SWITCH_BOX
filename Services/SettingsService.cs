using System;
using System.IO;
using System.Collections.Generic;
using System.Security.Cryptography;
using System.Text;
using System.Text.Json;
using System.Text.Json.Nodes;
using System.Threading;
using System.Threading.Tasks;
using StormSwitchBox.Models;

namespace StormSwitchBox.Services
{
    public class SettingsService
    {
        private const string DpapiPrefix = "dpapi:";

        private static string GetSettingsFilePath()
        {
            string localAppDataDir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "StormSwitchBox");
            Directory.CreateDirectory(localAppDataDir);
            string appDataPath = Path.Combine(localAppDataDir, "ssb_native.settings.json");
            
            string baseDirPath = Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "ssb_native.settings.json");
            if (File.Exists(baseDirPath) && !File.Exists(appDataPath))
            {
                try { File.Copy(baseDirPath, appDataPath, true); } catch { }
            }
            return appDataPath;
        }

        private static readonly string SettingsPath = GetSettingsFilePath();
        private static readonly string SettingsBackupPath = SettingsPath + ".good.bak";
        private static readonly string LegacySettingsPath = Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "..", "..", "ssb.settings");
        private static readonly object _saveLock = new object();
        private static readonly JsonSerializerOptions _saveJsonOptions = new JsonSerializerOptions { WriteIndented = true };
        private static SettingsService? _instance;
        private static AppSettings _sharedCurrent = CreateDefaultSettings();
        private static volatile bool _isLoaded = false;

        public bool IsLoaded => _isLoaded;

        public static SettingsService Instance => _instance ?? CreateCanonicalInstance();

        private static SettingsService CreateCanonicalInstance()
        {
            var created = new SettingsService();
            return _instance ?? created;
        }

        private static AppSettings CreateDefaultSettings()
        {
            var s = new AppSettings { SwitchDefaultNszInitialized = true };
            if (string.IsNullOrWhiteSpace(s.Language) ||
                s.Language.Equals("system", StringComparison.OrdinalIgnoreCase) ||
                s.Language.Equals("auto", StringComparison.OrdinalIgnoreCase))
            {
                s.Language = AppSettings.GetDefaultOsLanguage();
            }
            return s;
        }

        public AppSettings Current
        {
            get => _sharedCurrent;
            private set => _sharedCurrent = value;
        }

        public SettingsService()
        {
            Interlocked.CompareExchange(ref _instance, this, null);
        }

        private static string ProtectSecret(string? plainText)
        {
            if (string.IsNullOrWhiteSpace(plainText))
                return string.Empty;
            if (plainText.StartsWith(DpapiPrefix, StringComparison.Ordinal))
                return plainText;
            try
            {
                byte[] raw = Encoding.UTF8.GetBytes(plainText);
                byte[] encrypted = ProtectedData.Protect(raw, null, DataProtectionScope.CurrentUser);
                return DpapiPrefix + Convert.ToBase64String(encrypted);
            }
            catch
            {
                return plainText;
            }
        }

        private static string UnprotectSecret(string? storedValue, out bool wasPlaintext)
        {
            wasPlaintext = false;
            if (string.IsNullOrWhiteSpace(storedValue))
                return string.Empty;
            if (!storedValue.StartsWith(DpapiPrefix, StringComparison.Ordinal))
            {
                wasPlaintext = true;
                return storedValue;
            }
            try
            {
                string b64 = storedValue.Substring(DpapiPrefix.Length);
                byte[] encrypted = Convert.FromBase64String(b64);
                byte[] raw = ProtectedData.Unprotect(encrypted, null, DataProtectionScope.CurrentUser);
                return Encoding.UTF8.GetString(raw);
            }
            catch
            {
                return string.Empty;
            }
        }

        private static async Task<AppSettings?> TryReadSettingsFileAsync(string path)
        {
            if (!File.Exists(path)) return null;
            var json = await File.ReadAllTextAsync(path).ConfigureAwait(false);
            if (string.IsNullOrWhiteSpace(json)) return null;
            return JsonSerializer.Deserialize<AppSettings>(json);
        }

        public async Task LoadAsync()
        {
            AppSettings? loaded = null;
            bool recoveredFromBackup = false;

            if (File.Exists(SettingsPath) || File.Exists(SettingsBackupPath))
            {
                if (File.Exists(SettingsPath))
                {
                    try
                    {
                        loaded = await TryReadSettingsFileAsync(SettingsPath).ConfigureAwait(false);
                    }
                    catch (Exception ex)
                    {
                        App.Logger?.Log($"[SettingsService] Ошибка чтения файла настроек: {ex.Message}", LogLevel.Warning);
                    }

                    if (loaded == null)
                    {
                        try
                        {
                            File.Copy(SettingsPath, SettingsPath + ".corrupt.bak", overwrite: true);
                        }
                        catch { }
                    }
                }

                if (loaded == null && File.Exists(SettingsBackupPath))
                {
                    try
                    {
                        loaded = await TryReadSettingsFileAsync(SettingsBackupPath).ConfigureAwait(false);
                        if (loaded != null)
                        {
                            recoveredFromBackup = true;
                            App.Logger?.Log("[SettingsService] Настройки восстановлены из резервной копии .good.bak", LogLevel.Warning);
                        }
                    }
                    catch (Exception ex)
                    {
                        App.Logger?.Log($"[SettingsService] Ошибка чтения резервной копии .good.bak: {ex.Message}", LogLevel.Warning);
                    }
                }

                if (loaded != null)
                {
                    bool isDirty = recoveredFromBackup;
                    if (loaded.AppVersion != App.AppVersionString)
                    {
                        loaded.AppVersion = App.AppVersionString;
                        isDirty = true;
                    }

                    // Расшифровываем DPAPI-секреты и помечаем старые открытые строки для перезаписи в зашифрованном виде
                    loaded.RuTrackerCookie = UnprotectSecret(loaded.RuTrackerCookie, out bool cookiePlain);
                    loaded.RuTrackerCfClearance = UnprotectSecret(loaded.RuTrackerCfClearance, out bool cfPlain);
                    if (cookiePlain || cfPlain)
                    {
                        isDirty = true;
                    }

                    if (loaded.EmulatorDirectories == null)
                    {
                        loaded.EmulatorDirectories = new List<string>();
                        isDirty = true;
                    }
                    if (string.IsNullOrWhiteSpace(loaded.Language) ||
                        loaded.Language.Equals("system", StringComparison.OrdinalIgnoreCase) ||
                        loaded.Language.Equals("auto", StringComparison.OrdinalIgnoreCase))
                    {
                        loaded.Language = AppSettings.GetDefaultOsLanguage();
                        isDirty = true;
                    }
                    else
                    {
                        var normalized = AppSettings.NormalizeLanguageCode(loaded.Language);
                        if (normalized != loaded.Language)
                        {
                            loaded.Language = normalized;
                            isDirty = true;
                        }
                    }

                    // Миграция / защита уровня сжатия Switch 2: по умолчанию 18
                    if (!loaded.Switch2CompressionLevelInitialized || loaded.Switch2CompressionLevel <= 1)
                    {
                        loaded.Switch2CompressionLevel = 18;
                        loaded.Switch2CompressionLevelInitialized = true;
                        isDirty = true;
                    }

                    // Миграция формата по умолчанию для Switch 1 и Switch 2 на NSZ
                    if (!loaded.SwitchDefaultNszInitialized)
                    {
                        loaded.SelectedFormatIndex = 1; // NSZ
                        loaded.Switch2DefaultFormat = "NSZ";
                        loaded.Switch2SelectedFormatIndex = 0; // NSZ
                        loaded.WatchFolderFormatSwitch = 1; // NSZ
                        loaded.SwitchDefaultNszInitialized = true;
                        isDirty = true;
                    }

                    Current = loaded;
                    _isLoaded = true;
                    if (isDirty) await SaveAsync().ConfigureAwait(false);
                    return;
                }

                _isLoaded = true;
                return;
            }
            else if (File.Exists(LegacySettingsPath))
            {
                // Миграция старых настроек (ssb.settings)
                MigrateLegacySettings();
                if (string.IsNullOrWhiteSpace(Current.Language) ||
                    Current.Language.Equals("system", StringComparison.OrdinalIgnoreCase) ||
                    Current.Language.Equals("auto", StringComparison.OrdinalIgnoreCase))
                {
                    Current.Language = AppSettings.GetDefaultOsLanguage();
                }
                _isLoaded = true;
                return;
            }
            else
            {
                if (string.IsNullOrWhiteSpace(Current.Language) ||
                    Current.Language.Equals("system", StringComparison.OrdinalIgnoreCase) ||
                    Current.Language.Equals("auto", StringComparison.OrdinalIgnoreCase))
                {
                    Current.Language = AppSettings.GetDefaultOsLanguage();
                }
                _isLoaded = true;
            }
        }

        public void Save()
        {
            lock (_saveLock)
            {
                if (!_isLoaded && File.Exists(SettingsPath))
                {
                    return;
                }

                try
                {
                    var node = JsonSerializer.SerializeToNode(Current, _saveJsonOptions) as JsonObject;
                    string json;
                    if (node != null)
                    {
                        node[nameof(AppSettings.RuTrackerCookie)] = ProtectSecret(Current.RuTrackerCookie);
                        node[nameof(AppSettings.RuTrackerCfClearance)] = ProtectSecret(Current.RuTrackerCfClearance);
                        json = node.ToJsonString(_saveJsonOptions);
                    }
                    else
                    {
                        json = JsonSerializer.Serialize(Current, _saveJsonOptions);
                    }

                    SafeFileOperations.WriteAllTextAtomic(SettingsPath, json, flushToDisk: true);
                    try { SafeFileOperations.WriteAllTextAtomic(SettingsBackupPath, json, flushToDisk: false); } catch { }
                }
                catch { }
            }
        }

        public async Task SaveAsync()
        {
            await Task.Run(() => Save());
        }

        private void MigrateLegacySettings()
        {
            try
            {
                var lines = File.ReadAllLines(LegacySettingsPath);
                if (lines.Length >= 2)
                {
                    var headers = lines[0].Replace("\"", "").Split(',');
                    var values = lines[1].Replace("\"", "").Split(',');

                    for (int i = 0; i < headers.Length && i < values.Length; i++)
                    {
                        var h = headers[i];
                        var v = values[i];

                        if (h == "CompressionLevel" && int.TryParse(v, out int cl)) Current.CompressionLevel = cl;
                        if (h == "KeyGeneration" && int.TryParse(v, out int kg)) Current.KeyGeneration = kg;
                        if (h == "UnpackStitched" && bool.TryParse(v, out bool us)) Current.UnpackStitched = us;
                        if (h == "ComplexFolders" && bool.TryParse(v, out bool cf)) Current.ComplexFolders = cf;
                        if (h == "ForceMultiRebuild" && bool.TryParse(v, out bool fmr)) Current.ForceMultiRebuild = fmr;
                        if (h == "UsedCores" && int.TryParse(v, out int uc)) Current.UsedCores = uc;
                        if (h == "ConcurrentTasks" && int.TryParse(v, out int ct)) Current.ConcurrentTasks = ct;
                        if (h == "KeysVersion") Current.KeysVersion = v;
                    }
                }
                // Асинхронное сохранение в фоне не блокирует запуск
                _ = SaveAsync();
            }
            catch { }
        }
    }
}
