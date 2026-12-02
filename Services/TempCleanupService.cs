using System;
using System.IO;
using System.Linq;
using System.Collections.Generic;
using System.Collections.Concurrent;
using System.Threading;
using System.Threading.Tasks;

namespace StormSwitchBox.Services
{
    /// <summary>
    /// Сервис гарантированной очистки временных рабочих папок и файлов (STORM_TMP, StormDecomp и др.).
    /// Удаляет файлы напрямую мимо корзины со сбросом атрибутов и повторными попытками.
    /// </summary>
    public static class TempCleanupService
    {
        private static readonly ConcurrentDictionary<string, byte> _activeTempDirs = new(StringComparer.OrdinalIgnoreCase);

        /// <summary>
        /// Регистрация созданной временной папки для отслеживания и экстренного удаления при сбое/отмене/выходе.
        /// </summary>
        public static void RegisterActiveTempDirectory(string path)
        {
            if (string.IsNullOrWhiteSpace(path)) return;
            _activeTempDirs.TryAdd(Path.GetFullPath(path), 0);
        }

        /// <summary>
        /// Снятие папки с отслеживания после успешного завершения задачи.
        /// </summary>
        public static void UnregisterActiveTempDirectory(string path)
        {
            if (string.IsNullOrWhiteSpace(path)) return;
            _activeTempDirs.TryRemove(Path.GetFullPath(path), out _);
        }

        /// <summary>
        /// Принудительное удаление директории со всеми файлами и подпапками напрямую мимо корзины.
        /// Сбрасывает атрибуты ReadOnly/Hidden/System и повторяет попытку при временных блокировках.
        /// </summary>
        public static bool ForceDeleteDirectory(string? dirPath, int maxRetries = 4, int delayMs = 150)
        {
            if (string.IsNullOrWhiteSpace(dirPath)) return true;

            try
            {
                if (!Directory.Exists(dirPath))
                {
                    UnregisterActiveTempDirectory(dirPath);
                    return true;
                }

                for (int attempt = 1; attempt <= maxRetries; attempt++)
                {
                    try
                    {
                        if (!Directory.Exists(dirPath))
                        {
                            UnregisterActiveTempDirectory(dirPath);
                            return true;
                        }

                        // Рекурсивно сбрасываем атрибуты файлов
                        var dirInfo = new DirectoryInfo(dirPath);
                        if (dirInfo.Exists)
                        {
                            dirInfo.Attributes = FileAttributes.Normal;
                            foreach (var file in dirInfo.EnumerateFiles("*", SearchOption.AllDirectories))
                            {
                                try
                                {
                                    file.Attributes = FileAttributes.Normal;
                                    file.Delete(); // Удаление мимо корзины
                                }
                                catch { }
                            }

                            foreach (var subDir in dirInfo.EnumerateDirectories("*", SearchOption.AllDirectories))
                            {
                                try
                                {
                                    subDir.Attributes = FileAttributes.Normal;
                                }
                                catch { }
                            }
                        }

                        if (Directory.Exists(dirPath))
                        {
                            Directory.Delete(dirPath, true);
                        }
                        UnregisterActiveTempDirectory(dirPath);
                        return true;
                    }
                    catch (DirectoryNotFoundException)
                    {
                        UnregisterActiveTempDirectory(dirPath);
                        return true;
                    }
                    catch (IOException) when (attempt < maxRetries)
                    {
                        Thread.Sleep(delayMs * attempt);
                    }
                    catch (UnauthorizedAccessException) when (attempt < maxRetries)
                    {
                        Thread.Sleep(delayMs * attempt);
                    }
                    catch (Exception) when (attempt < maxRetries)
                    {
                        Thread.Sleep(delayMs * attempt);
                    }
                }

                // Финальная попытка
                if (Directory.Exists(dirPath))
                {
                    Directory.Delete(dirPath, true);
                }
                UnregisterActiveTempDirectory(dirPath);
                return true;
            }
            catch (DirectoryNotFoundException)
            {
                UnregisterActiveTempDirectory(dirPath);
                return true;
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[TempCleanup] Не удалось удалить временную папку '{dirPath}': {ex.Message}", Models.LogLevel.Warning);
                return false;
            }
        }

        /// <summary>
        /// Удаляет пустую родительскую папку STORM_TMP, если в ней не осталось ни файлов, ни активных временных папок.
        /// </summary>
        public static void TryDeleteEmptyStormTmpParent(string? childDirPath)
        {
            if (string.IsNullOrWhiteSpace(childDirPath)) return;
            try
            {
                string fullChild = Path.GetFullPath(childDirPath).TrimEnd(Path.DirectorySeparatorChar, Path.AltDirectorySeparatorChar);
                string? parent = Path.GetDirectoryName(fullChild);
                if (string.IsNullOrWhiteSpace(parent)) return;

                string normalizedParent = parent.TrimEnd(Path.DirectorySeparatorChar, Path.AltDirectorySeparatorChar);
                if (!string.Equals(Path.GetFileName(normalizedParent), "STORM_TMP", StringComparison.OrdinalIgnoreCase))
                    return;

                if (!Directory.Exists(normalizedParent))
                    return;

                string prefix = normalizedParent + Path.DirectorySeparatorChar;
                if (_activeTempDirs.Keys.Any(k => k.StartsWith(prefix, StringComparison.OrdinalIgnoreCase) ||
                                                 string.Equals(k.TrimEnd(Path.DirectorySeparatorChar, Path.AltDirectorySeparatorChar), normalizedParent, StringComparison.OrdinalIgnoreCase)))
                {
                    return;
                }

                if (!Directory.EnumerateFileSystemEntries(normalizedParent).Any())
                {
                    Directory.Delete(normalizedParent, false);
                }
            }
            catch { }
        }

        /// <summary>
        /// Принудительное удаление отдельного файла мимо корзины.
        /// </summary>
        public static bool ForceDeleteFile(string? filePath, int maxRetries = 3)
        {
            if (string.IsNullOrWhiteSpace(filePath) || !File.Exists(filePath)) return true;

            for (int attempt = 1; attempt <= maxRetries; attempt++)
            {
                try
                {
                    File.SetAttributes(filePath, FileAttributes.Normal);
                    File.Delete(filePath);
                    return true;
                }
                catch when (attempt < maxRetries)
                {
                    Thread.Sleep(100 * attempt);
                }
                catch { }
            }
            return false;
        }

        /// <summary>
        /// Мгновенная очистка всех зарегистрированных активных временных папок (вызывается при отмене или завершении).
        /// </summary>
        public static void PurgeActiveTempDirectories()
        {
            var keys = _activeTempDirs.Keys.ToList();
            foreach (var path in keys)
            {
                ForceDeleteDirectory(path);
            }
        }

        /// <summary>
        /// Глобальная очистка временных папок STORM_TMP_* и StormDecomp_* в рабочих и системных каталогах без сканирования корней дисков и без сноса заблокированных (.lock) папок.
        /// </summary>
        public static void PurgeAllTempDirectories()
        {
            PurgeStaleTempDirectories(maxAgeHours: 0);
        }

        private static bool HasActiveLockFile(string dirPath)
        {
            try
            {
                string fullPath = Path.GetFullPath(dirPath).TrimEnd(Path.DirectorySeparatorChar, Path.AltDirectorySeparatorChar);
                string dirPrefix = fullPath + Path.DirectorySeparatorChar;
                foreach (var activeRaw in _activeTempDirs.Keys)
                {
                    string active = activeRaw.TrimEnd(Path.DirectorySeparatorChar, Path.AltDirectorySeparatorChar);
                    if (string.Equals(active, fullPath, StringComparison.OrdinalIgnoreCase) ||
                        active.StartsWith(dirPrefix, StringComparison.OrdinalIgnoreCase) ||
                        fullPath.StartsWith(active + Path.DirectorySeparatorChar, StringComparison.OrdinalIgnoreCase))
                    {
                        return true;
                    }
                }

                foreach (var lockFile in Directory.EnumerateFiles(dirPath, "*.lock", SearchOption.AllDirectories))
                {
                    try
                    {
                        using var fs = new FileStream(lockFile, FileMode.Open, FileAccess.ReadWrite, FileShare.None);
                        // Если lock-файл свежий (<= 24 часов), считаем его активным маркером процесса
                        if ((DateTime.UtcNow - File.GetLastWriteTimeUtc(lockFile)).TotalHours < 24)
                            return true;
                    }
                    catch
                    {
                        return true;
                    }
                }
            }
            catch
            {
                return true;
            }
            return false;
        }

        private static bool IsOlderThanMaxAge(string path, bool isDirectory, int maxAgeHours)
        {
            if (maxAgeHours <= 0) return true;
            try
            {
                DateTime lastWriteUtc = isDirectory
                    ? Directory.GetLastWriteTimeUtc(path)
                    : File.GetLastWriteTimeUtc(path);
                return (DateTime.UtcNow - lastWriteUtc).TotalHours >= maxAgeHours;
            }
            catch
            {
                return false;
            }
        }

        /// <summary>
        /// Очистка устаревших временных директорий и файлов с учётом maxAgeHours по LastWriteTimeUtc.
        /// </summary>
        public static void PurgeStaleTempDirectories(int maxAgeHours = 0)
        {
            Task.Run(() => PurgeStaleTempDirectoriesCore(maxAgeHours));
        }

        internal static void PurgeStaleTempDirectoriesCore(
            int maxAgeHours = 0,
            IEnumerable<string>? extraDriveRoots = null,
            bool scanFixedDrives = true)
        {
            try
            {
                string[] tempDirPatterns = new[]
                {
                    "STORM_TMP_*",
                    "S3D_*",
                    "StormDecomp_*",
                    "Storm3DS_*",
                    "StormControl_*",
                    "StormCompress_*",
                    "StormHactool_*",
                    "StormPack_*",
                    "StormHB*",
                    "StormHomebrew_*",
                    "StormSwitch2_*",
                    "StormArchives_*",
                    "StormNup_*",
                    "StormUnpack_*",
                    "SD_*",
                    "SC_*"
                };

                // В корне дисков допускаем только строгие STORM-префиксы (никогда короткие вроде SD_* / SC_*)
                string[] driveRootDirPatterns = new[]
                {
                    "STORM_TMP_*",
                    "StormSwitch2_*",
                    "StormDecomp_*",
                    "StormControl_*",
                    "StormCompress_*",
                    "StormHactool_*",
                    "StormPack_*",
                    "Storm3DS_*",
                    "StormHomebrew_*",
                    "StormArchives_*"
                };

                string[] tempFilePatterns = new[]
                {
                    "list_conv_*.txt",
                    "multi_out_*.nsp",
                    "aes_keys_temp_*.txt",
                    "tmp_rfs_*.bin",
                    "inter_*.nsp"
                };

                void TryDeleteTempDirIfEligible(string dir)
                {
                    if (HasActiveLockFile(dir)) return;
                    if (!IsOlderThanMaxAge(dir, isDirectory: true, maxAgeHours)) return;
                    ForceDeleteDirectory(dir);
                }

                void TryDeleteTempFileIfEligible(string file)
                {
                    if (!IsOlderThanMaxAge(file, isDirectory: false, maxAgeHours)) return;
                    ForceDeleteFile(file);
                }

                // 1. Сканирование папки temp внутри директории приложения
                try
                {
                    string appTemp = Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "temp");
                    if (Directory.Exists(appTemp))
                    {
                        foreach (var pattern in tempDirPatterns)
                        {
                            foreach (var dir in Directory.GetDirectories(appTemp, pattern, SearchOption.AllDirectories))
                            {
                                TryDeleteTempDirIfEligible(dir);
                            }
                        }

                        string archivesTemp = Path.Combine(appTemp, "archives");
                        if (Directory.Exists(archivesTemp))
                        {
                            foreach (var dir in Directory.GetDirectories(archivesTemp))
                            {
                                TryDeleteTempDirIfEligible(dir);
                            }
                        }
                    }
                }
                catch { }

                // 2. Сканирование системной папки временных файлов %TEMP%
                try
                {
                    string sysTemp = Path.GetTempPath();
                    if (Directory.Exists(sysTemp))
                    {
                        foreach (var pattern in tempDirPatterns)
                        {
                            foreach (var dir in Directory.GetDirectories(sysTemp, pattern))
                            {
                                TryDeleteTempDirIfEligible(dir);
                            }
                        }

                        foreach (var pattern in tempFilePatterns)
                        {
                            foreach (var file in Directory.GetFiles(sysTemp, pattern))
                            {
                                TryDeleteTempFileIfEligible(file);
                            }
                        }
                    }
                }
                catch { }

                // 3. Сканирование настроенных пользователем рабочих и выходных папок
                var customFolders = new List<string>();
                try
                {
                    if (!string.IsNullOrWhiteSpace(App.Settings?.Current?.OutputFolder))
                        customFolders.Add(App.Settings.Current.OutputFolder);
                    if (!string.IsNullOrWhiteSpace(App.Settings?.Current?.OutputFolder3ds))
                        customFolders.Add(App.Settings.Current.OutputFolder3ds);
                    if (!string.IsNullOrWhiteSpace(App.Settings?.Current?.Switch2DownloadsFolder))
                        customFolders.Add(App.Settings.Current.Switch2DownloadsFolder);
                    if (!string.IsNullOrWhiteSpace(App.Settings?.Current?.RuTrackerDownloadFolder))
                        customFolders.Add(App.Settings.Current.RuTrackerDownloadFolder);
                    if (App.Settings?.Current?.CatalogFolders != null)
                        customFolders.AddRange(App.Settings.Current.CatalogFolders);

                    foreach (var folder in customFolders.Where(f => !string.IsNullOrWhiteSpace(f)).Distinct(StringComparer.OrdinalIgnoreCase))
                    {
                        if (Directory.Exists(folder))
                        {
                            foreach (var pattern in tempDirPatterns)
                            {
                                foreach (var dir in Directory.GetDirectories(folder, pattern))
                                {
                                    TryDeleteTempDirIfEligible(dir);
                                }
                            }

                            foreach (var pattern in tempFilePatterns)
                            {
                                foreach (var file in Directory.GetFiles(folder, pattern))
                                {
                                    TryDeleteTempFileIfEligible(file);
                                }
                            }
                        }
                    }
                }
                catch { }

                // 4. Сканирование корней дисков и папок <DriveRoot>\STORM_TMP (например Q:\ и Q:\STORM_TMP)
                try
                {
                    var driveRoots = new HashSet<string>(StringComparer.OrdinalIgnoreCase);

                    void AddRootFromPath(string? candidatePath)
                    {
                        if (string.IsNullOrWhiteSpace(candidatePath)) return;
                        try
                        {
                            string full = Path.GetFullPath(candidatePath);
                            if (Directory.Exists(full) && !full.Contains(Path.DirectorySeparatorChar + "STORM_TMP", StringComparison.OrdinalIgnoreCase))
                            {
                                // Для extraDriveRoots допустим как сам корневой путь (в т.ч. тестовый каталог), так и Path.GetPathRoot
                                string? root = Path.GetPathRoot(full);
                                if (!string.IsNullOrWhiteSpace(root))
                                    driveRoots.Add(root);
                            }
                        }
                        catch { }
                    }

                    AddRootFromPath(AppDomain.CurrentDomain.BaseDirectory);
                    foreach (var folder in customFolders)
                    {
                        AddRootFromPath(folder);
                    }

                    if (extraDriveRoots != null)
                    {
                        foreach (var extra in extraDriveRoots)
                        {
                            if (!string.IsNullOrWhiteSpace(extra))
                                driveRoots.Add(extra);
                        }
                    }

                    if (scanFixedDrives)
                    {
                        try
                        {
                            foreach (var drive in DriveInfo.GetDrives())
                            {
                                try
                                {
                                    if (drive.DriveType == DriveType.Fixed && drive.IsReady)
                                        driveRoots.Add(drive.RootDirectory.FullName);
                                }
                                catch { }
                            }
                        }
                        catch { }
                    }

                    foreach (var root in driveRoots)
                    {
                        if (string.IsNullOrWhiteSpace(root) || !Directory.Exists(root))
                            continue;

                        // Только верхний уровень корня диска и строго STORM-префиксы
                        foreach (var pattern in driveRootDirPatterns)
                        {
                            try
                            {
                                foreach (var dir in Directory.GetDirectories(root, pattern, SearchOption.TopDirectoryOnly))
                                {
                                    TryDeleteTempDirIfEligible(dir);
                                }
                            }
                            catch { }
                        }

                        string stormTmpDir = Path.Combine(root, "STORM_TMP");
                        if (Directory.Exists(stormTmpDir))
                        {
                            try
                            {
                                foreach (var subDir in Directory.GetDirectories(stormTmpDir, "*", SearchOption.TopDirectoryOnly))
                                {
                                    TryDeleteTempDirIfEligible(subDir);
                                }
                            }
                            catch { }

                            try
                            {
                                foreach (var file in Directory.GetFiles(stormTmpDir, "*", SearchOption.TopDirectoryOnly))
                                {
                                    TryDeleteTempFileIfEligible(file);
                                }
                            }
                            catch { }

                            try
                            {
                                if (!HasActiveLockFile(stormTmpDir) && !Directory.EnumerateFileSystemEntries(stormTmpDir).Any())
                                {
                                    Directory.Delete(stormTmpDir, false);
                                }
                            }
                            catch { }
                        }
                    }
                }
                catch { }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[TempCleanup] Ошибка общей очистки временных папок: {ex.Message}", Models.LogLevel.Warning);
            }
        }
    }
}
