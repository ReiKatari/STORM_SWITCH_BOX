using System.Text;
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Threading;
using System.Threading.Tasks;
using LibHac;
using LibHac.Common.Keys;
using LibHac.Common;
using LibHac.Fs;
using LibHac.Fs.Fsa;
using LibHac.FsSystem;
using LibHac.Tools.FsSystem;
using LibHac.Tools.FsSystem.NcaUtils;
using StormSwitchBox.Models;

namespace StormSwitchBox.Services
{
    /// <summary>
    /// Общий координатор лимита одновременных сборок (основная очередь + очередь RuTracker).
    /// Предотвращает одновременный запуск 3+3 сборок и перегрузку потоков ЦП.
    /// </summary>
    public static class BuildConcurrencyCoordinator
    {
        private static readonly object _gateLock = new();
        private static int _activeBuildWorkers = 0;
        private static int _activeExtraCompressors = 0;
        private static readonly LinkedList<TaskCompletionSource<bool>> _waiters = new();

        public static int MaxConcurrentBuilds => Math.Clamp(App.Settings?.Current?.ConcurrentTasks ?? 3, 1, 8);
        public static int ActiveBuildWorkers => Math.Max(0, Volatile.Read(ref _activeBuildWorkers));
        public static int ActiveExtraCompressors => Math.Max(0, Volatile.Read(ref _activeExtraCompressors));

        public static void EnterExtraCompressor() => Interlocked.Increment(ref _activeExtraCompressors);
        public static void ExitExtraCompressor()
        {
            if (Interlocked.Decrement(ref _activeExtraCompressors) < 0)
                Interlocked.Exchange(ref _activeExtraCompressors, 0);
        }

        public static Task AcquireBuildSlotAsync(CancellationToken ct)
        {
            ct.ThrowIfCancellationRequested();
            LinkedListNode<TaskCompletionSource<bool>> node;
            TaskCompletionSource<bool> tcs;
            lock (_gateLock)
            {
                if (_activeBuildWorkers < MaxConcurrentBuilds)
                {
                    _activeBuildWorkers++;
                    return Task.CompletedTask;
                }
                tcs = new TaskCompletionSource<bool>(TaskCreationOptions.RunContinuationsAsynchronously);
                node = _waiters.AddLast(tcs);
            }

            if (ct.CanBeCanceled)
            {
                CancellationTokenRegistration reg = ct.Register(() =>
                {
                    bool removed = false;
                    lock (_gateLock)
                    {
                        if (node.List == _waiters)
                        {
                            _waiters.Remove(node);
                            removed = true;
                        }
                    }
                    if (removed)
                        tcs.TrySetCanceled(ct);
                });

                return tcs.Task.ContinueWith(
                    t =>
                    {
                        reg.Dispose();
                        return t;
                    },
                    CancellationToken.None,
                    TaskContinuationOptions.ExecuteSynchronously,
                    TaskScheduler.Default).Unwrap();
            }

            return tcs.Task;
        }

        public static void ReleaseBuildSlot()
        {
            List<TaskCompletionSource<bool>>? toWake = null;
            lock (_gateLock)
            {
                if (_activeBuildWorkers > 0)
                    _activeBuildWorkers--;
                int limit = MaxConcurrentBuilds;
                while (_activeBuildWorkers < limit && _waiters.First != null)
                {
                    var node = _waiters.First;
                    _waiters.RemoveFirst();
                    _activeBuildWorkers++;
                    toWake ??= new List<TaskCompletionSource<bool>>();
                    toWake.Add(node.Value);
                }
            }
            if (toWake != null)
            {
                foreach (var waiter in toWake)
                    waiter.TrySetResult(true);
            }
        }

        public static void NotifyLimitChanged()
        {
            List<TaskCompletionSource<bool>>? toWake = null;
            lock (_gateLock)
            {
                int limit = MaxConcurrentBuilds;
                while (_activeBuildWorkers < limit && _waiters.First != null)
                {
                    var node = _waiters.First;
                    _waiters.RemoveFirst();
                    _activeBuildWorkers++;
                    toWake ??= new List<TaskCompletionSource<bool>>();
                    toWake.Add(node.Value);
                }
            }
            if (toWake != null)
            {
                foreach (var waiter in toWake)
                    waiter.TrySetResult(true);
            }
        }
    }

    /// <summary>
    /// Сервис сжатия и распаковки контейнеров NSP <-> NSZ / XCI <-> XCZ.
    /// Использует встроенный StormNczCompressor (ZstdSharp) и внешний nsz.exe.
    /// </summary>
    public class NszCompressionService
    {
        [System.Runtime.InteropServices.DllImport("kernel32.dll", SetLastError = true, CharSet = System.Runtime.InteropServices.CharSet.Auto)]
        private static extern bool CreateHardLink(string lpFileName, string lpExistingFileName, IntPtr lpSecurityAttributes);

        [System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential, CharSet = System.Runtime.InteropServices.CharSet.Auto)]
        private struct MEMORYSTATUSEX
        {
            public uint dwLength;
            public uint dwMemoryLoad;
            public ulong ullTotalPhys;
            public ulong ullAvailPhys;
            public ulong ullTotalPageFile;
            public ulong ullAvailPageFile;
            public ulong ullTotalVirtual;
            public ulong ullAvailVirtual;
            public ulong ullAvailExtendedVirtual;
        }

        [System.Runtime.InteropServices.DllImport("kernel32.dll", CharSet = System.Runtime.InteropServices.CharSet.Auto, SetLastError = true)]
        private static extern bool GlobalMemoryStatusEx(ref MEMORYSTATUSEX lpBuffer);

        private static long GetAvailableMemoryMb()
        {
            try
            {
                var mem = new MEMORYSTATUSEX
                {
                    dwLength = (uint)System.Runtime.InteropServices.Marshal.SizeOf<MEMORYSTATUSEX>()
                };
                if (!GlobalMemoryStatusEx(ref mem))
                    return -1;
                ulong availBytes = Math.Min(mem.ullAvailPhys, mem.ullAvailPageFile);
                return (long)(availBytes / (1024UL * 1024UL));
            }
            catch
            {
                return -1;
            }
        }

        public static string SanitizeFileName(string fileName)
        {
            if (string.IsNullOrEmpty(fileName)) return fileName;

            string cleaned = fileName
                .Replace('’', '_')
                .Replace('‘', '_')
                .Replace('`', '_')
                .Replace('\'', '_')
                .Replace('“', '_')
                .Replace('”', '_')
                .Replace('"', '_')
                .Replace('–', '-')
                .Replace('—', '-');

            var sb = new System.Text.StringBuilder(cleaned.Length);
            foreach (char c in cleaned)
            {
                // Сохраняем ASCII (c <= 127) и кириллицу (А-Я, а-я, Ё, ё: 0x0400..0x04FF)
                if (c <= 127 || (c >= 0x0400 && c <= 0x04FF))
                {
                    sb.Append(c);
                }
                else
                {
                    sb.Append('_');
                }
            }

            string result = sb.ToString();
            foreach (char invalidChar in System.IO.Path.GetInvalidFileNameChars())
            {
                result = result.Replace(invalidChar, '_');
            }

            return result.Trim('_');
        }

        public static string SanitizeFinalOutputFileName(string fileName)
        {
            if (string.IsNullOrEmpty(fileName)) return fileName;

            string cleaned = fileName
                .Replace('’', '\'')
                .Replace('‘', '\'')
                .Replace('`', '\'')
                .Replace('–', '-')
                .Replace('—', '-');

            foreach (char invalidChar in System.IO.Path.GetInvalidFileNameChars())
            {
                cleaned = cleaned.Replace(invalidChar, '_');
            }

            while (cleaned.Contains("__"))
            {
                cleaned = cleaned.Replace("__", "_");
            }

            return cleaned.Trim();
        }

        public NszCompressionService(SwitchFormatService? formatService = null)
        {
        }

        /// <summary>
        /// Сжатие контейнера NSP/XCI -> NSZ/XCZ с помощью алгоритма Zstandard.
        /// Секции .nca сжимаются в .ncz, а метаданные переносятся as-is.
        /// Для XCI создается полноценный HFS0 контейнер .xcz, для NSP - PFS0 .nsz.
        /// </summary>
        private static int _activeCompressionWorkers = 0;

        public static int GetOptimalCompressionThreads(int? overrideUsedCores = null, int? activeWorkersOverride = null)
        {
            int totalCores = Math.Max(1, Environment.ProcessorCount);
            int configured = overrideUsedCores is > 0 ? overrideUsedCores.Value : (App.Settings?.Current?.UsedCores ?? 0);
            int maxSafeBudget = totalCores >= 6 ? totalCores - 2 : (totalCores >= 4 ? totalCores - 1 : totalCores);
            int budget = configured > 0 ? Math.Clamp(configured, 1, maxSafeBudget) : maxSafeBudget;
            int activeCompressors = Volatile.Read(ref _activeCompressionWorkers) + BuildConcurrencyCoordinator.ActiveExtraCompressors;
            int active = Math.Max(1, activeWorkersOverride ?? Math.Max(activeCompressors, BuildConcurrencyCoordinator.ActiveBuildWorkers));
            int minPerWorker = active >= 3 ? 1 : (totalCores >= 2 ? 2 : 1);
            if (budget < minPerWorker) minPerWorker = budget;
            return Math.Clamp(budget / active, minPerWorker, budget);
        }

        public static int GetOptimalExternalNszThreads(bool isSolidMode, int compressionLevel)
        {
            int totalCores = Math.Max(1, Environment.ProcessorCount);
            int baseThreads = GetOptimalCompressionThreads();
            int configuredConcurrent = Math.Clamp(App.Settings?.Current?.ConcurrentTasks ?? 1, 1, 8);
            int activeCompressors = Volatile.Read(ref _activeCompressionWorkers) + BuildConcurrencyCoordinator.ActiveExtraCompressors;
            int active = Math.Max(1, Math.Max(activeCompressors, BuildConcurrencyCoordinator.ActiveBuildWorkers));
            int effectiveSlots = Math.Max(active, Math.Min(configuredConcurrent, 3));
            int perTaskBudget = Math.Max(1, Math.Max(2, totalCores - 2) / effectiveSlots);
            int maxPythonWorkers = isSolidMode
                ? (compressionLevel >= 20 ? 4 : 8)
                : Math.Clamp(totalCores / 2, 2, 8);
            int threads = Math.Clamp(Math.Min(baseThreads, Math.Min(perTaskBudget, maxPythonWorkers)), 1, totalCores);

            long availMb = GetAvailableMemoryMb();
            if (availMb > 0)
            {
                long perWorkerMb = isSolidMode ? (compressionLevel >= 20 ? 768L : 256L) : 96L;
                long headroomMb = Math.Max(0L, availMb - 2048L);
                int ramAllowed = headroomMb > 0 ? Math.Max(1, (int)(headroomMb / perWorkerMb)) : 1;
                threads = Math.Clamp(threads, 1, Math.Max(1, ramAllowed));
            }

            return threads;
        }

        public static (bool HasExistingNcz, bool HasCompressibleNca, bool HasSolidNcz, bool HasRedundantEntries) InspectPfsNczPassthrough(string containerPath, KeySet? keyset)
        {
            bool hasExistingNcz = false;
            bool hasCompressibleNca = false;
            bool hasSolidNcz = false;
            bool hasRedundant = false;
            try
            {
                if (!File.Exists(containerPath))
                    return (false, false, false, false);

                using var fs = new FileStream(containerPath, FileMode.Open, FileAccess.Read, FileShare.ReadWrite | FileShare.Delete);
                Span<byte> magic = stackalloc byte[4];
                if (fs.Read(magic) != 4 || magic[0] != (byte)'P' || magic[1] != (byte)'F' || magic[2] != (byte)'S' || magic[3] != (byte)'0')
                    return (false, false, false, false);

                fs.Position = 0;
                var pfs = new PartitionFileSystem(fs.AsStorage());
                var effectiveKeyset = keyset ?? new KeySet();
                bool removeDelta = App.Settings?.Current?.RemoveDeltaNca ?? true;
                var redundantSet = SmartShrinkService.AnalyzeRedundantEntriesInFileSystem(pfs, effectiveKeyset, removeDelta, out _, out _);
                if (redundantSet.Count > 0)
                    hasRedundant = true;

                foreach (var entry in pfs.EnumerateEntries())
                {
                    if (entry.Type == DirectoryEntryType.Directory) continue;
                    string name = entry.Name;
                    if (!SmartShrinkService.IsValidSwitchContainerEntry(name, allowNcz: true))
                    {
                        hasRedundant = true;
                        continue;
                    }
                    if (redundantSet.Contains(name))
                    {
                        hasRedundant = true;
                        continue;
                    }

                    if (name.EndsWith(".ncz", StringComparison.OrdinalIgnoreCase))
                    {
                        hasExistingNcz = true;
                        using var f = OpenFileSafe(pfs, entry.FullPath);
                        IStorage st = f.AsStorage();
                        if (entry.Size > 0x4018)
                        {
                            byte[] sectnBuf = new byte[16];
                            if (st.Read(0x4000, sectnBuf).IsSuccess() &&
                                Encoding.ASCII.GetString(sectnBuf, 0, 8) == "NCZSECTN")
                            {
                                long sCount = BitConverter.ToInt64(sectnBuf, 8);
                                long bPos = 0x4010 + sCount * 0x40;
                                if (entry.Size <= bPos)
                                {
                                    hasSolidNcz = true;
                                }
                                else
                                {
                                    int cLen = (int)Math.Min(64L, entry.Size - bPos);
                                    byte[] cBuf = new byte[cLen];
                                    if (!st.Read(bPos, cBuf).IsSuccess() || !Encoding.ASCII.GetString(cBuf).Contains("NCZBLOCK"))
                                        hasSolidNcz = true;
                                }
                            }
                        }
                    }
                    else if (name.EndsWith(".nca", StringComparison.OrdinalIgnoreCase) &&
                             !name.EndsWith(".cnmt.nca", StringComparison.OrdinalIgnoreCase))
                    {
                        using var f = OpenFileSafe(pfs, entry.FullPath);
                        IStorage st = f.AsStorage();
                        byte cType = 0xFF;
                        try
                        {
                            var nca = new Nca(effectiveKeyset, st);
                            var nt = nca.Header.ContentType;
                            cType = nt switch
                            {
                                NcaContentType.Meta => 1,
                                NcaContentType.Control => 2,
                                NcaContentType.Manual => 3,
                                NcaContentType.Program => 0,
                                _ => 4
                            };
                        }
                        catch
                        {
                            byte[] hBuf = new byte[0xC00];
                            if (entry.Size >= 0xC00 && st.Read(0, hBuf).IsSuccess())
                            {
                                if (hBuf[0x200] == 'N' && hBuf[0x201] == 'C' && hBuf[0x202] == 'A')
                                    cType = hBuf[0x205];
                            }
                        }
                        if (cType != 1 && cType != 2 && cType != 3)
                            hasCompressibleNca = true;
                    }
                }
                return (hasExistingNcz, hasCompressibleNca, hasSolidNcz, hasRedundant);
            }
            catch
            {
                return (false, false, false, false);
            }
        }

        public async Task CompressToNszAsync(ProcessingTask task, string inputPath, string outDir, CancellationToken cancellationToken)
        {
            bool isInputXciOrXcz = inputPath.EndsWith(".xci", StringComparison.OrdinalIgnoreCase) ||
                                   inputPath.EndsWith(".xcz", StringComparison.OrdinalIgnoreCase);

            var passthroughInfo = isInputXciOrXcz
                ? (HasExistingNcz: false, HasCompressibleNca: true, HasSolidNcz: false, HasRedundantEntries: false)
                : InspectPfsNczPassthrough(inputPath, App.Keys?.CurrentKeyset);

            if (passthroughInfo.HasExistingNcz &&
                !passthroughInfo.HasCompressibleNca &&
                !passthroughInfo.HasSolidNcz &&
                !passthroughInfo.HasRedundantEntries)
            {
                string targetName = System.IO.Path.GetFileNameWithoutExtension(inputPath) + ".nsz";
                string outPassthroughPath = System.IO.Path.Combine(outDir, targetName);
                Directory.CreateDirectory(outDir);
                if (!string.Equals(System.IO.Path.GetFullPath(inputPath), System.IO.Path.GetFullPath(outPassthroughPath), StringComparison.OrdinalIgnoreCase))
                {
                    await Task.Run(() => File.Copy(inputPath, outPassthroughPath, overwrite: true), cancellationToken).ConfigureAwait(false);
                }

                long totalInBytes = File.Exists(inputPath) ? new FileInfo(inputPath).Length : 0;
                long finalPassthroughBytes = File.Exists(outPassthroughPath) ? new FileInfo(outPassthroughPath).Length : totalInBytes;
                App.RunOnUI(() =>
                {
                    if (task.SourceSizeBytes <= 0 && totalInBytes > 0) task.SourceSizeBytes = totalInBytes;
                    task.Progress = 100;
                    task.Status = "Успешно";
                    task.IsRunning = false;
                    task.TargetSize = Models.ProcessingTask.FormatSize(finalPassthroughBytes);
                    task.LogDetails += "\n⚡ [FastPassthrough] Все игровые NCA уже сжаты в Block NCZ - повторное сжатие пропущено.";
                    HistoryService.AddToHistory(task);
                });
                App.Logger?.Log($"[NSZ Engine] FastPassthrough: {targetName}", LogLevel.Success);
                return;
            }

            if (!passthroughInfo.HasExistingNcz && (App.Settings?.Current?.SolidCompression ?? false))
            {
                try
                {
                    await CompressSolidViaNszAsync(task, inputPath, outDir, cancellationToken);
                    return;
                }
                catch (Exception ex) when (ex is not OperationCanceledException)
                {
                    App.Logger.Log($"[NSZ] nsz.exe fallback to native StormNczCompressor: {ex.Message}", Models.LogLevel.Warning);
                    App.RunOnUI(() =>
                    {
                        task.LogDetails += "\n⚠️ [NSZ Fallback] Внешний nsz.exe завершился с предупреждением (" + ex.Message + "), переключение на нативный StormNczCompressor...";
                    });
                }
            }
            FileStream? fileStream = null;
            var tempStreams = new List<FileStream>();
            var openedFiles = new List<IFile>();
            string tempDir = System.IO.Path.Combine(System.IO.Path.GetTempPath(), "StormCompress_" + Guid.NewGuid().ToString("N").Substring(0, 8));
            string? tempOutNszPath = null;

            Interlocked.Increment(ref _activeCompressionWorkers);
            try
            {
                App.RunOnUI(() =>
                {
                    task.Status = "Подготовка к сжатию...";
                    task.IsRunning = true;
                    task.Progress = 0;
                });

                string fileName = System.IO.Path.GetFileNameWithoutExtension(inputPath);
                bool isXci = inputPath.EndsWith(".xci", StringComparison.OrdinalIgnoreCase);
                string expectedExt = isXci ? ".xcz" : ".nsz";
                string outNszPath = System.IO.Path.Combine(outDir, fileName + expectedExt);

                App.Logger.Log($"[NSZ Engine] Запуск сжатия в {expectedExt.ToUpperInvariant()}: {fileName}", LogLevel.Info);

                long totalBytes = new FileInfo(inputPath).Length;

                App.RunOnUI(() =>
                {
                    if (task.SourceSizeBytes <= 0) task.SourceSizeBytes = totalBytes;
                    task.LogDetails += $"\n🟡 [Сжатие NSZ] Загрузка: {System.IO.Path.GetFileName(inputPath)} ({Models.ProcessingTask.FormatSize(totalBytes)})\n     Запуск Zstd сжатия...";
                    task.Status = isXci ? "Сжатие в XCZ..." : "Сжатие в NSZ...";
                });

                System.IO.Directory.CreateDirectory(tempDir);

                fileStream = new FileStream(inputPath, FileMode.Open, FileAccess.Read, FileShare.Read);
                IStorage storage = fileStream.AsStorage();

                var pfs = CreatePfsFromStorage(storage, isXci);
                var pfsBuilder = new PartitionFileSystemBuilder();

                int level = App.Settings?.Current?.CompressionLevel ?? 18;
                if (level < 1) level = 18;
                if (level > 22) level = 22;

                var entries = pfs.EnumerateEntries().ToList();
                int totalEntries = entries.Count;
                int entryIdx = 0;

                var harvestedTitleKeys = new Dictionary<string, byte[]>();

                // Предварительно регистрируем билеты в KeySet и извлекаем TitleKey для расшифровки секций перед Zstd-сжатием
                SmartShrinkService.HarvestTicketsFromFileSystem(pfs, App.Keys?.CurrentKeyset ?? new KeySet());

                foreach (var entry in entries)
                {
                    if (entry.Name.EndsWith(".tik", StringComparison.OrdinalIgnoreCase))
                    {
                        try
                        {
                            using var tikFile = OpenFileSafe(pfs, entry.FullPath);
                            IStorage tikStorage = tikFile.AsStorage();
                            tikStorage.GetSize(out long tikSize).ThrowIfFailure();
                            byte[] tikData = new byte[tikSize];
                            tikStorage.Read(0, tikData).ThrowIfFailure();

                            var ticketInfo = TicketHarvesterService.ExtractDecryptedTicket(tikData, (int)tikSize, App.Keys?.CurrentKeyset ?? new KeySet());
                            if (ticketInfo.HasValue && !string.IsNullOrEmpty(ticketInfo.Value.RightsId) && ticketInfo.Value.TitleKey != null && ticketInfo.Value.TitleKey.Length == 16)
                            {
                                string rId = ticketInfo.Value.RightsId;
                                byte[] tKey = ticketInfo.Value.TitleKey;
                                harvestedTitleKeys[rId] = tKey;
                                lock (Core.NSZ.StormNczCompressor.TitleKeysCache)
                                {
                                    Core.NSZ.StormNczCompressor.TitleKeysCache[rId] = tKey;
                                }

                                App.Logger?.Log($"[NSZ Engine] Успешно извлечён и расшифрован TitleKey для {rId} из {entry.Name}", LogLevel.Info);
                            }
                        }
                        catch (Exception ex)
                        {
                            App.Logger?.Log($"[NSZ Engine] Ошибка чтения билета {entry.Name}: {ex.Message}", LogLevel.Warning);
                        }
                    }
                }

                bool removeDelta = App.Settings?.Current?.RemoveDeltaNca ?? true;
                var deltaNcas = SmartShrinkService.AnalyzeRedundantEntriesInFileSystem(
                    pfs, App.Keys?.CurrentKeyset ?? new KeySet(), removeDelta, out int deltaCount, out int supCount);
                if (removeDelta)
                {
                    foreach (var d in MultiContentService.DetectDeltaNcasToExclude(new List<string> { inputPath }))
                    {
                        deltaNcas.Add(d);
                    }
                }

                var addedNames = new HashSet<string>(StringComparer.OrdinalIgnoreCase);

                foreach (var entry in entries)
                {
                    task.PauseEvent.Wait(cancellationToken);
                    cancellationToken.ThrowIfCancellationRequested();
                    entryIdx++;

                    if (entry.Type == DirectoryEntryType.Directory) continue;

                    string entryName = entry.Name;
                    if (!SmartShrinkService.IsValidSwitchContainerEntry(entryName, allowNcz: true))
                        continue;

                    if (deltaNcas.Contains(entryName))
                    {
                        App.Logger?.Log($"[SmartShrink] Пропущен избыточный NCA: {entryName} (экономия места)", LogLevel.Info);
                        App.RunOnUI(() => task.LogDetails += $"\n🗑️ [SmartShrink] Пропущен избыточный NCA: {entryName}");
                        continue;
                    }

                    if (!addedNames.Add(entryName)) continue;

                    bool isNca = entryName.EndsWith(".nca", StringComparison.OrdinalIgnoreCase) &&
                                 !entryName.EndsWith(".cnmt.nca", StringComparison.OrdinalIgnoreCase) &&
                                 !entryName.EndsWith(".cnmt.xml", StringComparison.OrdinalIgnoreCase);

                    if (isNca)
                    {
                        try
                        {
                            using var probeFile = OpenFileSafe(pfs, entry.FullPath);
                            IStorage probeStorage = probeFile.AsStorage();
                            byte cType = 0xFF;

                            try
                            {
                                var currentKeyset = App.Keys?.CurrentKeyset ?? new KeySet();
                                var probeNca = new Nca(currentKeyset, probeStorage);
                                KeysService.RegisterRightsIdFallback(currentKeyset, probeNca);
                                var nt = probeNca.Header.ContentType;
                                if (nt == NcaContentType.Meta) cType = 1;
                                else if (nt == NcaContentType.Control) cType = 2;
                                else if (nt == NcaContentType.Manual) cType = 3;
                                else if (nt == NcaContentType.Program) cType = 0;
                                else cType = 4; // Data / PublicData
                            }
                            catch
                            {
                                byte[] hBuf = new byte[0x4000];
                                if (probeStorage.Read(0, hBuf).IsSuccess())
                                {
                                    if (hBuf[0x200] == 'N' && hBuf[0x201] == 'C' && hBuf[0x202] == 'A')
                                    {
                                        cType = hBuf[0x205];
                                    }
                                    else
                                    {
                                        byte[] k1 = new byte[16];
                                        byte[] k2 = new byte[16];
                                        Array.Copy(Switch2DumpCompilerService.StandardNcaHeaderKey, 0, k1, 0, 16);
                                        Array.Copy(Switch2DumpCompilerService.StandardNcaHeaderKey, 16, k2, 0, 16);
                                        var transform = new Aes128XtsTransform(k1, k2, true);
                                        byte[] decH = new byte[0xC00];
                                        Array.Copy(hBuf, 0, decH, 0, 0xC00);
                                        for (int i = 0; i < (0xC00 - 0x200) / 0x200; i++)
                                        {
                                            transform.TransformBlock(decH, 0x200 + i * 0x200, 0x200, (ulong)(1 + i));
                                        }
                                        if (decH[0x200] == 'N' && decH[0x201] == 'C' && decH[0x202] == 'A' && (decH[0x203] == '3' || decH[0x203] == '2'))
                                        {
                                            cType = decH[0x205];
                                        }
                                        else
                                        {
                                            Array.Copy(Switch2DumpCompilerService.LegacyStormNcaHeaderKey, 0, k1, 0, 16);
                                            Array.Copy(Switch2DumpCompilerService.LegacyStormNcaHeaderKey, 16, k2, 0, 16);
                                            var legTransform = new Aes128XtsTransform(k1, k2, true);
                                            Array.Copy(hBuf, 0, decH, 0, 0xC00);
                                            for (int i = 0; i < (0xC00 - 0x200) / 0x200; i++)
                                            {
                                                legTransform.TransformBlock(decH, 0x200 + i * 0x200, 0x200, (ulong)(1 + i));
                                            }
                                            if (decH[0x200] == 'N' && decH[0x201] == 'C' && decH[0x202] == 'A' && (decH[0x203] == '3' || decH[0x203] == '2'))
                                            {
                                                cType = decH[0x205];
                                            }
                                        }
                                    }
                                }
                            }

                            // Сохраняем Meta (1), Control (2) и Manual (3) NCA несжатыми .nca для 100% совместимости
                            // Сжимаем Program (0), Data (4) и PublicData (5)
                            if (cType == 1 || cType == 2 || cType == 3)
                            {
                                isNca = false;
                            }
                        }
                        catch { }
                    }

                    if (isNca)
                    {
                        string nczName = System.IO.Path.ChangeExtension(entryName, ".ncz");
                        string tempNczPath = System.IO.Path.Combine(tempDir, nczName);

                        App.RunOnUI(() =>
                        {
                            task.Status = $"Сжатие {entryName}...";
                            task.LogDetails += $"\n[{entryIdx}/{totalEntries}] Сжатие: {entryName} -> {nczName}";
                        });

                        using (var entryFile = OpenFileSafe(pfs, entry.FullPath))
                        {
                            IStorage entryStorage = entryFile.AsStorage();
                            Core.NSZ.StormNczCompressor.CompressNcaToNcz(
                                entryStorage,
                                tempNczPath,
                                level,
                                App.Keys?.CurrentKeyset ?? new KeySet(),
                                task,
                                cancellationToken,
                                harvestedTitleKeys);
                        }

                        long compressedLen = File.Exists(tempNczPath) ? new FileInfo(tempNczPath).Length : long.MaxValue;
                        if (compressedLen < entry.Size)
                        {
                            var fs = new FileStream(tempNczPath, FileMode.Open, FileAccess.Read, FileShare.Read);
                            tempStreams.Add(fs);
                            pfsBuilder.AddFile(nczName, new StorageFile(new SafeStorageWrapper(fs.AsStorage()), LibHac.Fs.OpenMode.Read));
                        }
                        else
                        {
                            // SmartShrink Guard: если крошечный NCA после добавления заголовка NCZ стал больше оригинала, сохраняем оригинал .nca
                            try { if (File.Exists(tempNczPath)) File.Delete(tempNczPath); } catch { }
                            var entryFile = OpenFileSafe(pfs, entry.FullPath);
                            openedFiles.Add(entryFile);
                            IStorage physicalStorage = entryFile.AsStorage();
                            pfsBuilder.AddFile(entryName, new StorageFile(new SafeStorageWrapper(physicalStorage), LibHac.Fs.OpenMode.Read));
                        }
                    }
                    else
                    {
                        bool isExistingNcz = entryName.EndsWith(".ncz", StringComparison.OrdinalIgnoreCase);
                        if (isExistingNcz)
                        {
                            using var entryFile = OpenFileSafe(pfs, entry.FullPath);
                            IStorage physicalStorage = entryFile.AsStorage();

                            // Inspect header: does it have NCZBLOCK?
                            bool isSolidNcz = false;
                            byte[] sectnBuf = new byte[16];
                            if (entry.Size > 0x4018 && physicalStorage.Read(0x4000, sectnBuf).IsSuccess())
                            {
                                string sMagic = System.Text.Encoding.ASCII.GetString(sectnBuf, 0, 8);
                                if (sMagic == "NCZSECTN")
                                {
                                    long sCount = BitConverter.ToInt64(sectnBuf, 8);
                                    long bPos = 0x4010 + sCount * 0x40;
                                    if (entry.Size <= bPos)
                                    {
                                        isSolidNcz = true;
                                    }
                                    else
                                    {
                                        int cLen = (int)Math.Min(64L, entry.Size - bPos);
                                        byte[] cBuf = new byte[cLen];
                                        if (physicalStorage.Read(bPos, cBuf).IsSuccess())
                                        {
                                            string cStr = System.Text.Encoding.ASCII.GetString(cBuf);
                                            if (!cStr.Contains("NCZBLOCK")) isSolidNcz = true;
                                        }
                                        else
                                        {
                                            isSolidNcz = true;
                                        }
                                    }
                                }
                            }

                            if (!isSolidNcz)
                            {
                                App.RunOnUI(() =>
                                {
                                    task.LogDetails += $"\n[{entryIdx}/{totalEntries}] Быстрое копирование Block NCZ: {entryName}";
                                });
                                var keptFile = OpenFileSafe(pfs, entry.FullPath);
                                openedFiles.Add(keptFile);
                                pfsBuilder.AddFile(entryName, new StorageFile(new SafeStorageWrapper(keptFile.AsStorage()), LibHac.Fs.OpenMode.Read));
                                continue;
                            }

                            App.RunOnUI(() =>
                            {
                                task.Status = $"Пересжатие {entryName}...";
                                task.LogDetails += $"\n⚡ [Zero-Solid Guard] Обнаружен Solid NCZ: {entryName}. Пересжатие в 1 МБ Block NCZBLOCK...";
                            });

                            string tempRecompNcz = System.IO.Path.Combine(tempDir, entryName);
                            var activeKeyset = App.Keys?.CurrentKeyset ?? new KeySet();
                            using (var nczStorage = new Core.NSZ.StormNczStorage(physicalStorage, harvestedTitleKeys, null, activeKeyset))
                            {
                                Core.NSZ.StormNczCompressor.CompressNcaToNcz(
                                    nczStorage,
                                    tempRecompNcz,
                                    level,
                                    activeKeyset,
                                    task,
                                    cancellationToken,
                                    harvestedTitleKeys);
                            }

                            var fs = new FileStream(tempRecompNcz, FileMode.Open, FileAccess.Read, FileShare.Read);
                            tempStreams.Add(fs);
                            pfsBuilder.AddFile(entryName, new StorageFile(new SafeStorageWrapper(fs.AsStorage()), LibHac.Fs.OpenMode.Read));
                            continue;
                        }

                        App.RunOnUI(() =>
                        {
                            task.LogDetails += $"\n[{entryIdx}/{totalEntries}] Копирование метаданных: {entryName}";
                        });

                        var defaultEntryFile = OpenFileSafe(pfs, entry.FullPath);
                        openedFiles.Add(defaultEntryFile);
                        IStorage physicalStorageDefault = defaultEntryFile.AsStorage();
                        pfsBuilder.AddFile(entryName, new StorageFile(new SafeStorageWrapper(physicalStorageDefault), LibHac.Fs.OpenMode.Read));
                    }
                }

                App.RunOnUI(() =>
                {
                    task.Status = "Финальная упаковка...";
                    task.LogDetails += "\nФинальная сборка сжатого контейнера...";
                });

                tempOutNszPath = outNszPath + $".building_{Guid.NewGuid():N}.tmp";
                string targetPfsPath = isXci ? System.IO.Path.Combine(tempDir, "temp_packed.nsz") : tempOutNszPath;

                using (var builtPfs = pfsBuilder.Build(PartitionFileSystemType.Standard))
                {
                    using (var destStream = new FileStream(targetPfsPath, FileMode.Create, FileAccess.Write, FileShare.None, 16 * 1024 * 1024))
                    {
                        builtPfs.GetSize(out long totalPfsSize).ThrowIfFailure();
                        long remaining = totalPfsSize;
                        long offset = 0;
                        const int PackBufferSize = 8 * 1024 * 1024; // 8 МБ пулированный буфер для скоростной сборки на NVMe SSD
                        byte[] buffer = System.Buffers.ArrayPool<byte>.Shared.Rent(PackBufferSize);
                        try
                        {
                            System.Diagnostics.Stopwatch uiSw = System.Diagnostics.Stopwatch.StartNew();

                            while (remaining > 0)
                            {
                                task.PauseEvent.Wait(cancellationToken);
                                cancellationToken.ThrowIfCancellationRequested();
                                int toRead = (int)Math.Min(PackBufferSize, remaining);
                                builtPfs.Read(offset, buffer.AsSpan(0, toRead)).ThrowIfFailure();
                                destStream.Write(buffer, 0, toRead);
                                offset += toRead;
                                remaining -= toRead;

                                if (uiSw.ElapsedMilliseconds > 200 || remaining == 0)
                                {
                                    uiSw.Restart();
                                    double packProgress = 99.0 + ((double)offset / totalPfsSize * 1.0);
                                    App.RunOnUI(() => task.Progress = Math.Min(99.9, packProgress));
                                }
                            }
                        }
                        finally
                        {
                            System.Buffers.ArrayPool<byte>.Shared.Return(buffer);
                        }
                    }
                }

                if (isXci)
                {
                    Core.NCA.StormXciBuilder.BuildXciFromPfs0(targetPfsPath, tempOutNszPath, App.Keys?.CurrentKeyset);
                    try { File.Delete(targetPfsPath); } catch { }
                }

                // Освобождаем все файловые блокировки исходного файла перед атомарной заменой (на случай совпадения inputPath и outNszPath)
                if (fileStream != null)
                {
                    try { fileStream.Dispose(); fileStream = null; } catch { }
                }
                foreach (var fs in tempStreams)
                {
                    try { fs.Dispose(); } catch { }
                }
                tempStreams.Clear();
                foreach (var f in openedFiles)
                {
                    try { f.Dispose(); } catch { }
                }
                openedFiles.Clear();

                if (File.Exists(tempOutNszPath))
                {
                    File.Move(tempOutNszPath, outNszPath, overwrite: true);
                }

                long finalSize = new FileInfo(outNszPath).Length;
                double ratio = (double)finalSize / totalBytes * 100.0;

                App.RunOnUI(() =>
                {
                    task.Progress = 100;
                    task.Status = "Успешно";
                    task.IsRunning = false;
                    task.LogDetails += $"\n✅ Сжатие успешно завершено!\nИтоговый размер: {Models.ProcessingTask.FormatSize(finalSize)} ({ratio:F1}% от оригинала)";
                    task.TargetSize = Models.ProcessingTask.FormatSize(finalSize);

                    long diff = totalBytes - finalSize;
                    double percent = (double)diff / totalBytes * 100.0;
                    task.SizeDifference = $"{(diff > 0 ? "-" : "+")}{Models.ProcessingTask.FormatSize(Math.Abs(diff))} ({Math.Abs(percent):F1}%)";

                    StormSwitchBox.Services.HistoryService.AddToHistory(task);
                });

                App.Logger?.Log($"[NSZ Engine] Сжатие завершено: {fileName}. Экономия: {100 - ratio:F1}%", LogLevel.Success);
            }
            catch (OperationCanceledException)
            {
                App.RunOnUI(() => { task.Status = "Отменено"; task.IsRunning = false; StormSwitchBox.Services.HistoryService.AddToHistory(task); });
            }
            catch (Exception ex)
            {
                App.RunOnUI(() =>
                {
                    task.Status = "Ошибка";
                    task.IsRunning = false;
                    task.LogDetails += $"\n❌ Ошибка сжатия: {ex.Message}";
                    StormSwitchBox.Services.HistoryService.AddToHistory(task);
                });
                App.Logger.Log($"[NSZ Engine] Критическая ошибка сжатия: {ex.Message}", LogLevel.Error);
                throw;
            }
            finally
            {
                Interlocked.Decrement(ref _activeCompressionWorkers);
                if (fileStream != null)
                {
                    try { fileStream.Dispose(); } catch { }
                }
                foreach (var fs in tempStreams)
                {
                    try { fs.Dispose(); } catch { }
                }
                foreach (var f in openedFiles)
                {
                    try { f.Dispose(); } catch { }
                }
                try
                {
                    if (!string.IsNullOrEmpty(tempOutNszPath) && File.Exists(tempOutNszPath))
                    {
                        File.Delete(tempOutNszPath);
                    }
                }
                catch { }
                try
                {
                    if (Directory.Exists(tempDir))
                    {
                        Directory.Delete(tempDir, true);
                    }
                }
                catch { }
            }
        }

        /// <summary>
        /// Декомпрессия контейнера NSZ/XCZ -> NSP/XCI с помощью nsz.exe или StormNczStorage.
        /// </summary>
        public async Task<string?> DecompressNszAsync(ProcessingTask task, string inputPath, string outDir, CancellationToken cancellationToken)
        {
            string fileName = System.IO.Path.GetFileNameWithoutExtension(inputPath);
            bool isXci = inputPath.EndsWith(".xcz", StringComparison.OrdinalIgnoreCase);
            string expectedExt = isXci ? ".xci" : ".nsp";
            string outFinalPath = System.IO.Path.Combine(outDir, fileName + expectedExt);

            try { App.EnsureUserKeysAvailable(); } catch { }

            // 1. Сначала пробуем надежную распаковку через nsz.exe для восстановления всех NCA блоков 1-в-1
            string? nszExe = StormToolResolver.ResolveNszExe();

            if (!string.IsNullOrEmpty(nszExe) && File.Exists(nszExe))
            {
                string isolatedWorkDir = System.IO.Path.Combine(outDir, "_nsz_dec_" + Guid.NewGuid().ToString("N").Substring(0, 8));
                string isolatedInputDir = System.IO.Path.Combine(isolatedWorkDir, "in");
                string isolatedOutDir = System.IO.Path.Combine(isolatedWorkDir, "out");
                try
                {
                    App.RunOnUI(() =>
                    {
                        task.Status = "Распаковка NSZ...";
                        task.IsRunning = true;
                        task.LogDetails += $"\n🟡 [Декомпрессия] Распаковка через nsz.exe: {System.IO.Path.GetFileName(inputPath)}";
                    });

                    Directory.CreateDirectory(isolatedInputDir);
                    Directory.CreateDirectory(isolatedOutDir);

                    string origFileName = System.IO.Path.GetFileName(inputPath);
                    string safeInputName = SanitizeFileName(origFileName);
                    string tempSafeInputPath = System.IO.Path.Combine(isolatedInputDir, safeInputName);

                    bool linkCreated = false;
                    try { linkCreated = CreateHardLink(tempSafeInputPath, inputPath, IntPtr.Zero); } catch { }
                    if (!linkCreated)
                    {
                        try { File.Copy(inputPath, tempSafeInputPath, true); linkCreated = true; } catch { }
                    }

                    string targetInputForNsz = linkCreated ? tempSafeInputPath : inputPath;
                    string expectedTempOut = System.IO.Path.Combine(isolatedOutDir, System.IO.Path.GetFileNameWithoutExtension(safeInputName) + expectedExt);

                    string keysParam = "";
                    string? keysPath = App.Settings?.Current?.KeysPath;
                    if (!string.IsNullOrEmpty(keysPath) && File.Exists(keysPath))
                    {
                        keysParam = $"--keys \"{keysPath}\"";
                    }

                    string nszArgs = $"-D -w --minimal-output {keysParam} -o \"{isolatedOutDir}\" \"{targetInputForNsz}\"".Trim();
                    int exitCode = await ExternalProcessRunner.RunAsync(
                        nszExe,
                        nszArgs,
                        workingDirectory: System.IO.Path.GetDirectoryName(nszExe) ?? "",
                        task: task,
                        cancellationToken: cancellationToken
                    );

                    cancellationToken.ThrowIfCancellationRequested();

                    string? foundOut = null;
                    if (File.Exists(expectedTempOut) && new FileInfo(expectedTempOut).Length > 0)
                        foundOut = expectedTempOut;
                    else
                    {
                        try
                        {
                            var candidates = Directory.GetFiles(isolatedOutDir, "*" + expectedExt)
                                .Where(f => !f.EndsWith(".nsz", StringComparison.OrdinalIgnoreCase) && !f.EndsWith(".xcz", StringComparison.OrdinalIgnoreCase))
                                .Where(f => new FileInfo(f).Length > 0)
                                .OrderByDescending(f => new FileInfo(f).Length)
                                .ToList();
                            if (candidates.Count > 0) foundOut = candidates[0];
                        }
                        catch { }
                    }

                    if (exitCode != 0)
                    {
                        App.Logger?.Log($"[NSZ Engine] nsz.exe завершился с кодом {exitCode} для {fileName}. Переключение на нативный Zero-Disk-IO...", LogLevel.Warning);
                    }
                    else if (!string.IsNullOrEmpty(foundOut))
                    {
                        if (ValidateDecompressedContainer(foundOut, App.Keys?.CurrentKeyset, out string nszValErr))
                        {
                            if (!foundOut.Equals(outFinalPath, StringComparison.OrdinalIgnoreCase))
                            {
                                if (File.Exists(outFinalPath)) try { File.Delete(outFinalPath); } catch { }
                                File.Move(foundOut, outFinalPath);
                            }
                            App.RunOnUI(() =>
                            {
                                if (task != null)
                                {
                                    task.Progress = 100;
                                    task.Status = "Успешно";
                                    task.IsRunning = false;
                                }
                            });
                            App.Logger?.Log($"[NSZ Engine] Успешная распаковка nsz.exe: {fileName}", LogLevel.Success);
                            return outFinalPath;
                        }
                        else
                        {
                            App.Logger?.Log($"[NSZ Engine] Контейнер после nsz.exe не прошёл проверку ({nszValErr}). Переключение на нативный Zero-Disk-IO...", LogLevel.Warning);
                            try { if (File.Exists(foundOut)) File.Delete(foundOut); } catch { }
                        }
                    }
                }
                catch (OperationCanceledException)
                {
                    App.RunOnUI(() =>
                    {
                        task.Status = "Отменено";
                        task.IsRunning = false;
                    });
                    throw;
                }
                catch (Exception ex)
                {
                    App.Logger.Log($"[NSZ Engine] nsz.exe warning: {ex.Message}. Fallback to Zero-Disk-IO...", LogLevel.Warning);
                }
                finally
                {
                    try { if (Directory.Exists(isolatedWorkDir)) Directory.Delete(isolatedWorkDir, true); } catch { }
                }
            }

            var disposables = new List<IDisposable>();
            string nativeTempDir = System.IO.Path.Combine(System.IO.Path.GetTempPath(), "StormNszNativeDec_" + Guid.NewGuid().ToString("N").Substring(0, 8));
            bool succeeded = false;
            bool canceled = false;
            try
            {
                App.RunOnUI(() =>
                {
                    task.Status = "Декомпрессия...";
                    task.IsRunning = true;
                    task.LogDetails += $"\nПотоковая распаковка NSZ в память (Zero-Disk-IO): {System.IO.Path.GetFileName(inputPath)}";
                });

                App.Logger.Log($"[NSZ Engine] Потоковая распаковка: {fileName}", LogLevel.Info);

                using var fileStream = new FileStream(inputPath, FileMode.Open, FileAccess.Read, FileShare.Read);
                IStorage storage = fileStream.AsStorage();
                var fileSystem = App.SwitchFormat.OpenSwitchContainerFileSystem(storage, inputPath);
                if (fileSystem is IDisposable fsDisp)
                {
                    disposables.Add(fsDisp);
                }

                var pfsBuilder = new PartitionFileSystemBuilder();
                int entryIdx = 0;

                var solidFiles = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
                var sortedEntries = fileSystem.EnumerateEntries().ToList();

                bool IsNczMagic(IStorage fileStorage)
                {
                    fileStorage.GetSize(out long size).ThrowIfFailure();
                    if (size < 8)
                    {
                        return false;
                    }
                    try
                    {
                        byte[] magicBuf = new byte[8];
                        fileStorage.Read(0, magicBuf);
                        string m1 = Encoding.ASCII.GetString(magicBuf);
                        if (m1 == "NCZSECTN" || m1 == "NCZBLOCK") return true;

                        if (size >= 0x4008)
                        {
                            fileStorage.Read(0x4000, magicBuf);
                            string m2 = Encoding.ASCII.GetString(magicBuf);
                            if (m2 == "NCZSECTN" || m2 == "NCZBLOCK") return true;
                        }

                        return false;
                    }
                    catch
                    {
                        return false;
                    }
                }

                foreach (var entry in sortedEntries)
                {
                    bool isMetadata = !entry.Name.EndsWith(".ncz", StringComparison.OrdinalIgnoreCase) &&
                                      !entry.Name.EndsWith(".nca", StringComparison.OrdinalIgnoreCase);
                    if (isMetadata) continue;

                    using var entryFile = OpenFileSafe(fileSystem, entry.FullPath);
                    IStorage entryStorage = entryFile.AsStorage();

                    if (IsNczMagic(entryStorage) || entry.Name.EndsWith(".ncz", StringComparison.OrdinalIgnoreCase))
                    {
                        solidFiles.Add(entry.Name);
                    }
                }

                var titleKeyMap = new Dictionary<string, byte[]>();
                var activeKeyset = App.Keys?.CurrentKeyset ?? new KeySet();
                foreach (var entry in sortedEntries)
                {
                    if (entry.Name.EndsWith(".tik", StringComparison.OrdinalIgnoreCase))
                    {
                        try
                        {
                            using var entryFile = OpenFileSafe(fileSystem, entry.FullPath);
                            IStorage tikStorage = entryFile.AsStorage();
                            tikStorage.GetSize(out long tikSize).ThrowIfFailure();
                            byte[] tikData = new byte[tikSize];
                            tikStorage.Read(0, tikData).ThrowIfFailure();

                            var ticketInfo = TicketHarvesterService.ExtractDecryptedTicket(tikData, (int)tikSize, activeKeyset);
                            if (ticketInfo.HasValue && !string.IsNullOrEmpty(ticketInfo.Value.RightsId) && ticketInfo.Value.TitleKey != null && ticketInfo.Value.TitleKey.Length == 16)
                            {
                                string rightsIdStr = ticketInfo.Value.RightsId;
                                byte[] tKey = ticketInfo.Value.TitleKey;
                                titleKeyMap[rightsIdStr] = tKey;
                                lock (Core.NSZ.StormNczCompressor.TitleKeysCache)
                                {
                                    Core.NSZ.StormNczCompressor.TitleKeysCache[rightsIdStr] = tKey;
                                }
                                App.RunOnUI(() => task.LogDetails += $"\nИзвлечён TitleKey (Zero-Disk-IO) для {rightsIdStr}");
                            }
                        }
                        catch (Exception ex)
                        {
                            App.Logger?.Log($"[NSZ Engine] Ошибка чтения билета {entry.Name}: {ex.Message}", LogLevel.Warning);
                        }
                    }
                }

                IStorage? globalSolidStorage = null;
                var solidEntry = sortedEntries.FirstOrDefault(e => e.Name.EndsWith(".solid", StringComparison.OrdinalIgnoreCase));
                if (solidEntry != null)
                {
                    var solidFile = OpenFileSafe(fileSystem, solidEntry.FullPath);
                    disposables.Add(solidFile);
                    globalSolidStorage = solidFile.AsStorage();
                }

                string pfsOutPath = outFinalPath;
                if (isXci)
                {
                    Directory.CreateDirectory(nativeTempDir);
                    pfsOutPath = System.IO.Path.Combine(nativeTempDir, fileName + ".nsp");
                }

                await Task.Run(() =>
                {
                    foreach (var entry in sortedEntries)
                    {
                        task.PauseEvent.Wait(cancellationToken);
                        cancellationToken.ThrowIfCancellationRequested();
                        entryIdx++;
                        string entryName = entry.Name;

                        int currentEntry = entryIdx;
                        int totalEntries = sortedEntries.Count;
                        App.RunOnUI(() =>
                            task.LogDetails += $"\n[{currentEntry}/{totalEntries}] Подготовка к распаковке: {entryName}");

                        if (solidFiles.Contains(entryName))
                        {
                            string ncaName = entryName.EndsWith(".ncz", StringComparison.OrdinalIgnoreCase)
                                ? System.IO.Path.ChangeExtension(entryName, ".nca")
                                : entryName;

                            var entryFile = OpenFileSafe(fileSystem, entry.FullPath);
                            disposables.Add(entryFile);
                            IStorage entryStorage = entryFile.AsStorage();
                            var decStorage = new Core.NSZ.StormNczStorage(entryStorage, titleKeyMap, globalSolidStorage, activeKeyset);
                            disposables.Add(decStorage);

                            pfsBuilder.AddFile(ncaName, new StorageFile(new SafeStorageWrapper(decStorage), LibHac.Fs.OpenMode.Read));
                        }
                        else
                        {
                            var entryFile = OpenFileSafe(fileSystem, entry.FullPath);
                            disposables.Add(entryFile);
                            IStorage physicalStorage = entryFile.AsStorage();
                            pfsBuilder.AddFile(entryName, new StorageFile(new SafeStorageWrapper(physicalStorage), LibHac.Fs.OpenMode.Read));
                        }
                    }

                    App.RunOnUI(() => task.LogDetails += "\nЗапись распакованного контейнера на диск...");
                    using (var builtPfs = pfsBuilder.Build(PartitionFileSystemType.Standard))
                    using (var destStream = new FileStream(pfsOutPath, FileMode.Create, FileAccess.Write, FileShare.None, 16 * 1024 * 1024))
                    {
                        builtPfs.GetSize(out long totalPfsSize).ThrowIfFailure();
                        long remaining = totalPfsSize;
                        long offset = 0;
                        byte[] buffer = new byte[81920];
                        System.Diagnostics.Stopwatch uiSw = System.Diagnostics.Stopwatch.StartNew();
                        while (remaining > 0)
                        {
                            task.PauseEvent.Wait(cancellationToken);
                            cancellationToken.ThrowIfCancellationRequested();
                            int toRead = (int)Math.Min(buffer.Length, remaining);
                            builtPfs.Read(offset, buffer.AsSpan(0, toRead)).ThrowIfFailure();
                            destStream.Write(buffer, 0, toRead);
                            offset += toRead;
                            remaining -= toRead;
                            if (uiSw.ElapsedMilliseconds > 200 || remaining == 0)
                            {
                                uiSw.Restart();
                                double packProgress = 99.0 + ((double)offset / totalPfsSize * 1.0);
                                App.RunOnUI(() => task.Progress = Math.Min(99.9, packProgress));
                            }
                        }
                    }

                    if (isXci)
                    {
                        App.RunOnUI(() => task.LogDetails += "\nСборка XCI картриджа через StormXciBuilder...");
                        Core.NCA.StormXciBuilder.BuildXciFromPfs0(pfsOutPath, outFinalPath, activeKeyset);
                    }
                }, cancellationToken);

                if (!ValidateDecompressedContainer(outFinalPath, activeKeyset, out string nativeValErr))
                {
                    try { if (File.Exists(outFinalPath)) File.Delete(outFinalPath); } catch { }
                    throw new InvalidDataException($"Распакованный контейнер повреждён: {nativeValErr}");
                }

                succeeded = true;
                App.Logger?.Log($"[NSZ Engine] Потоковая распаковка завершена: {outFinalPath}", LogLevel.Success);
                return outFinalPath;
            }
            catch (OperationCanceledException)
            {
                canceled = true;
                try { if (System.IO.File.Exists(outFinalPath)) System.IO.File.Delete(outFinalPath); } catch { }
                throw;
            }
            catch (Exception ex)
            {
                App.Logger.Log($"[NSZ Engine] Ошибка потоковой распаковки:\n{ex}", LogLevel.Error);
                try { if (System.IO.File.Exists(outFinalPath)) System.IO.File.Delete(outFinalPath); } catch { }
                return null;
            }
            finally
            {
                foreach (var d in disposables)
                {
                    try { d.Dispose(); } catch { }
                }
                try { if (Directory.Exists(nativeTempDir)) Directory.Delete(nativeTempDir, true); } catch { }
                App.RunOnUI(() =>
                {
                    task.IsRunning = false;
                    if (succeeded)
                    {
                        if (task == null) return;
                        task.Progress = 100;
                        task.Status = "Успешно";
                    }
                    else if (canceled)
                    {
                        task.Status = "Отменено";
                    }
                    else
                    {
                        task.Status = "Ошибка";
                    }
                });
            }
        }

        public static bool ValidateDecompressedContainer(string containerPath, KeySet? keyset, out string reason)
        {
            reason = string.Empty;
            try
            {
                if (!File.Exists(containerPath))
                {
                    reason = "файл отсутствует";
                    return false;
                }
                long fileLen = new FileInfo(containerPath).Length;
                if (fileLen < 0x100)
                {
                    reason = $"слишком малый размер ({fileLen} Б)";
                    return false;
                }

                bool hasHeaderKey = false;
                if (keyset != null)
                {
                    byte[] hk = new byte[32];
                    ((ReadOnlySpan<byte>)keyset.HeaderKey).CopyTo(hk);
                    hasHeaderKey = !Core.NSZ.StormNczCompressor.IsAllZero(hk);
                }

                using var handle = SwitchContainerHandle.Open(containerPath);
                if (!handle.IsXci)
                {
                    Span<byte> magic = stackalloc byte[4];
                    handle.RawStorage.Read(0, magic).ThrowIfFailure();
                    if (magic[0] != (byte)'P' || magic[1] != (byte)'F' || magic[2] != (byte)'S' || magic[3] != (byte)'0')
                    {
                        reason = "некорректный заголовок PFS0";
                        return false;
                    }
                }

                int ncaCount = 0;
                foreach (var entry in handle.FileSystem.EnumerateEntries())
                {
                    if (entry.Type == DirectoryEntryType.Directory) continue;
                    if (entry.Name.EndsWith(".ncz", StringComparison.OrdinalIgnoreCase))
                    {
                        reason = $"остался несжатый/нераспакованный файл {entry.Name}";
                        return false;
                    }
                    if (entry.Size > fileLen)
                    {
                        reason = $"размер файла {entry.Name} ({entry.Size}) превышает контейнер ({fileLen})";
                        return false;
                    }
                    if (entry.Name.EndsWith(".nca", StringComparison.OrdinalIgnoreCase))
                    {
                        ncaCount++;
                        if (entry.Size < 0xC00)
                        {
                            reason = $"усечённый NCA {entry.Name} ({entry.Size} Б)";
                            return false;
                        }
                        if (hasHeaderKey && keyset != null)
                        {
                            using var ncaFile = OpenFileSafe(handle.FileSystem, entry.FullPath);
                            using var safeStorage = new SafeStorageWrapper(ncaFile.AsStorage());
                            var nca = new Nca(keyset, safeStorage);
                            long expectedNcaSize = nca.Header.NcaSize;
                            if (expectedNcaSize <= 0 || entry.Size < expectedNcaSize || (entry.Size - expectedNcaSize) >= 0x1000)
                            {
                                reason = $"несовпадение размера NCA {entry.Name}: в контейнере {entry.Size}, в заголовке NCA {expectedNcaSize}";
                                return false;
                            }
                        }
                    }
                }

                if (ncaCount == 0)
                {
                    reason = "внутри контейнера не найдено ни одного NCA";
                    return false;
                }
                return true;
            }
            catch (Exception ex)
            {
                reason = ex.Message;
                return false;
            }
        }

        private PartitionFileSystem CreatePfsFromStorage(IStorage storage, bool isXci)
        {
            if (isXci)
            {
                storage.GetSize(out long storageSize).ThrowIfFailure();
                long rootOffset = SwitchContainerHandle.TryDetectXciRootHfs0Offset(storage, storageSize) ?? 0xF000L;
                var rootStorage = new SubStorage(storage, rootOffset, storageSize - rootOffset);
                var rootPfs = new PartitionFileSystem(rootStorage);
                
                using var secureFile = new UniqueRef<IFile>();
                using var securePath = new LibHac.Fs.Path();
                securePath.Initialize(new U8Span(System.Text.Encoding.UTF8.GetBytes("/secure"))).ThrowIfFailure();
                rootPfs.OpenFile(ref secureFile.Ref, in securePath, OpenMode.Read).ThrowIfFailure();

                var pfs = new PartitionFileSystem(secureFile.Release().AsStorage());
                return pfs;
            }
            else
            {
                var pfs = new PartitionFileSystem(storage);
                return pfs;
            }
        }

        private static IFile OpenFileSafe(IFileSystem fsToOpen, string pth)
        {
            using var fRef = new UniqueRef<IFile>();
            using var path = new LibHac.Fs.Path();
            path.Initialize(new U8Span(System.Text.Encoding.UTF8.GetBytes(pth))).ThrowIfFailure();
            fsToOpen.OpenFile(ref fRef.Ref, in path, LibHac.Fs.OpenMode.Read).ThrowIfFailure();
            return fRef.Release();
        }

        public async Task CompressSolidViaNszAsync(ProcessingTask task, string inputPath, string outDir, CancellationToken cancellationToken, bool forceSolidMode = false)
        {
            string? nszExe = StormToolResolver.ResolveNszExe();

            long totalBytes = new FileInfo(inputPath).Length;
            string fileName = System.IO.Path.GetFileNameWithoutExtension(inputPath);
            bool isXci = inputPath.EndsWith(".xci", StringComparison.OrdinalIgnoreCase);
            string expectedExt = isXci ? ".xcz" : ".nsz";
            string outNszPath = System.IO.Path.Combine(outDir, fileName + expectedExt);
            bool isSolidMode = forceSolidMode || (task?.TargetFormat?.Contains("SOLID", StringComparison.OrdinalIgnoreCase) == true);

            App.RunOnUI(() =>
            {
                if (task != null)
                {
                    if (task.SourceSizeBytes <= 0) task.SourceSizeBytes = totalBytes;
                    task.Status = isSolidMode ? "Сжатие Solid NSZ..." : "Сжатие Block NSZ (1 МБ)...";
                    task.IsRunning = true;
                    task.Progress = 0;
                    task.LogDetails += isSolidMode
                        ? $"\n⚡ [Solid NSZ] Загрузка: {System.IO.Path.GetFileName(inputPath)} ({Models.ProcessingTask.FormatSize(totalBytes)})\n     Запуск потокового сжатия (-S, Zstandard)..."
                        : $"\n⚡ [Block NSZ] Загрузка: {System.IO.Path.GetFileName(inputPath)} ({Models.ProcessingTask.FormatSize(totalBytes)})\n     Запуск блочного сжатия (--block, 1 МБ, Zstandard)...";
                }
            });

            if (string.IsNullOrEmpty(nszExe) || !System.IO.File.Exists(nszExe))
            {
                App.Logger.Log("[NSZ Engine] nsz.exe не найден для сжатия.", LogLevel.Warning);
                App.RunOnUI(() => { if (task != null) task.LogDetails += "\n⚠️ nsz.exe не найден. Переключение на встроенное блочное сжатие..."; });
                throw new FileNotFoundException("nsz.exe не найден для сжатия, переключение на нативный StormNczCompressor");
            }

            string keysParam = "";
            string? keysPath = App.Settings?.Current?.KeysPath;
            if (!string.IsNullOrEmpty(keysPath) && System.IO.File.Exists(keysPath))
            {
                keysParam = $"--keys \"{keysPath}\"";
            }
            else
            {
                string defaultKeys = System.IO.Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), ".switch", "prod.keys");
                if (System.IO.File.Exists(defaultKeys))
                {
                    keysParam = $"--keys \"{defaultKeys}\"";
                }
            }

            int level = Math.Clamp(App.Settings?.Current?.CompressionLevel ?? 18, 1, 22);

            string targetDrive = System.IO.Path.GetPathRoot(System.IO.Path.GetFullPath(outDir)) ?? "";
            string tempCompressDir = !string.IsNullOrEmpty(targetDrive) && System.IO.Directory.Exists(targetDrive)
                ? System.IO.Path.Combine(targetDrive, "STORM_TMP", "SC_" + Guid.NewGuid().ToString("N").Substring(0, 8))
                : System.IO.Path.Combine(System.IO.Path.GetTempPath(), "StormCompress_" + Guid.NewGuid().ToString("N").Substring(0, 8));

            System.IO.Directory.CreateDirectory(tempCompressDir);
            TempCleanupService.RegisterActiveTempDirectory(tempCompressDir);

            Interlocked.Increment(ref _activeCompressionWorkers);
            try
            {
                string effectiveInputPath = inputPath;

                // Lossless Shrink Engine: если во входном NSP есть мусорные DeltaFragment NCA или невалидные файлы,
                // предварительно очищаем их, чтобы nsz.exe не сжимал лишние гигабайты Delta NCA!
                if (!isXci && (App.Settings?.Current?.RemoveDeltaNca ?? true))
                {
                    try
                    {
                        using var srcFs = new FileStream(inputPath, FileMode.Open, FileAccess.Read, FileShare.Read);
                        var srcPfs = new PartitionFileSystem(srcFs.AsStorage());
                        var redundantSet = SmartShrinkService.AnalyzeRedundantEntriesInFileSystem(
                            srcPfs, App.Keys?.CurrentKeyset ?? new KeySet(), true, out int dCount, out int sCount);

                        if (redundantSet.Count > 0)
                        {
                            string shrunkStagingNsp = System.IO.Path.Combine(tempCompressDir, System.IO.Path.GetFileName(inputPath));
                            App.RunOnUI(() => { if (task != null) task.LogDetails += $"\n🗑️ [SmartShrink] Предварительное удаление {redundantSet.Count} избыточных Delta NCA перед сжатием..."; });

                            var pfsBuilder = new PartitionFileSystemBuilder();
                            var openedStagingFiles = new List<IFile>();
                            try
                            {
                                var addedNames = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
                                foreach (var entry in srcPfs.EnumerateEntries("/", "*"))
                                {
                                    if (!SmartShrinkService.IsValidSwitchContainerEntry(entry.Name, allowNcz: true)) continue;
                                    if (redundantSet.Contains(entry.Name)) continue;
                                    if (!addedNames.Add(entry.Name)) continue;
                                    IFile f = OpenFileSafe(srcPfs, entry.FullPath);
                                    openedStagingFiles.Add(f);
                                    pfsBuilder.AddFile(entry.Name, new StorageFile(new SafeStorageWrapper(f.AsStorage()), OpenMode.Read));
                                }
                                using var built = pfsBuilder.Build(PartitionFileSystemType.Standard);
                                using var outStream = new FileStream(shrunkStagingNsp, FileMode.Create, FileAccess.Write, FileShare.None, 16 * 1024 * 1024);
                                built.AsStream().CopyTo(outStream);
                                effectiveInputPath = shrunkStagingNsp;
                            }
                            finally
                            {
                                foreach (var f in openedStagingFiles) { try { f.Dispose(); } catch { } }
                            }
                        }
                    }
                    catch { }
                }

                int totalCores = Math.Max(1, Environment.ProcessorCount);
                int threadsPerWorker = GetOptimalExternalNszThreads(isSolidMode, level);
                long availMb = GetAvailableMemoryMb();

                App.RunOnUI(() =>
                {
                    if (task != null)
                        task.LogDetails += $"\n⚙️ [Worker Pool] Многопоточный пул: выделено {threadsPerWorker} процессов nsz на задачу (Всего ядер: {totalCores}, свободно ОЗУ/commit: {(availMb > 0 ? availMb + " МБ" : "н/д")})";
                });

                string modeArgs = isSolidMode ? "-S" : "-B -s 20";
                string longArg = isSolidMode ? "-L " : "";
                string args = $"-C {modeArgs} {longArg}-l {level} -t {threadsPerWorker} --overwrite {keysParam} -o \"{tempCompressDir}\" \"{effectiveInputPath}\"".Trim();

                int exitCode = await ExternalProcessRunner.RunAsync(
                    nszExe,
                    args,
                    workingDirectory: System.IO.Path.GetDirectoryName(nszExe) ?? "",
                    task: task!,
                    cancellationToken: cancellationToken
                );

                if (exitCode != 0)
                {
                    throw new Exception($"Ошибка сжатия nsz.exe (код завершения {exitCode})");
                }

                string? generatedNsz = null;
                var candidates = System.IO.Directory.GetFiles(tempCompressDir, "*" + expectedExt)
                    .OrderByDescending(f => new FileInfo(f).Length)
                    .ToList();
                if (candidates.Count > 0)
                {
                    generatedNsz = candidates[0];
                }

                if (string.IsNullOrEmpty(generatedNsz) || !System.IO.File.Exists(generatedNsz))
                {
                    throw new FileNotFoundException($"Сжатый файл {expectedExt} не найден после работы nsz.exe в {tempCompressDir}");
                }

                long genNszLen = new FileInfo(generatedNsz).Length;
                if (genNszLen >= (long)(totalBytes * 0.995))
                {
                    try { File.Delete(generatedNsz); } catch { }
                    throw new InvalidOperationException("nsz.exe пропустил сжатие секций NCA (NoCrypto / Switch 2), переключение на нативный StormNczCompressor");
                }

                outNszPath = await SafeFileOperations.SafeMoveOrReplaceFileAsync(generatedNsz, outNszPath, task, cancellationToken);

                if (System.IO.File.Exists(outNszPath))
                {
                    long finalSize = new FileInfo(outNszPath).Length;
                    double ratio = (double)finalSize / totalBytes * 100.0;
                    long diff = totalBytes - finalSize;
                    double percent = (double)diff / totalBytes * 100.0;

                    App.RunOnUI(() =>
                    {
                        if (task == null) return;
                        task.Progress = 100;
                        task.Status = "Успешно";
                        task.IsRunning = false;
                        task.LogDetails += $"\n⚡ [Block NSZ] Блочное сжатие (1 МБ) завершено!\n     Итог: {Models.ProcessingTask.FormatSize(finalSize)} ({ratio:F1}% от оригинала, экономия {Math.Abs(percent):F1}%)";
                        task.TargetSize = Models.ProcessingTask.FormatSize(finalSize);
                        task.SizeDifference = $"{(diff > 0 ? "-" : "+")}{Models.ProcessingTask.FormatSize(Math.Abs(diff))} ({Math.Abs(percent):F1}%)";
                        HistoryService.AddToHistory(task);
                    });

                    App.Logger.Log($"[NSZ Engine] Блочное сжатие Block NSZ (1 МБ) успешно: {fileName}. Экономия: {100 - ratio:F1}%", LogLevel.Success);
                }
            }
            finally
            {
                Interlocked.Decrement(ref _activeCompressionWorkers);
                TempCleanupService.ForceDeleteDirectory(tempCompressDir);
            }
        }
    }

    /// <summary>
    /// Обертка над IStorage для потокобезопасного чтения и защиты от выхода за границы.
    /// Гарантирует отсутствие исключений при чтении, когда упаковщик (PartitionFileSystemBuilder) читает данные блоками фиксированного размера.
    /// </summary>
    public class SafeStorageWrapper : IStorage
    {
        private readonly IStorage _baseStorage;
        private readonly object _lock = new object();
        private long _cachedSize = -1;

        public SafeStorageWrapper(IStorage baseStorage)
        {
            ArgumentNullException.ThrowIfNull(baseStorage);
            _baseStorage = baseStorage;
            try
            {
                if (_baseStorage.GetSize(out long sz).IsSuccess())
                {
                    _cachedSize = sz;
                }
            }
            catch { }
        }

        public override Result Read(long offset, Span<byte> destination)
        {
            lock (_lock)
            {
                try
                {
                    long size = _cachedSize;
                    if (size < 0)
                    {
                        var res = _baseStorage.GetSize(out size);
                        if (res.IsSuccess()) _cachedSize = size;
                    }

                    if (size >= 0)
                    {
                        if (offset >= size)
                        {
                            destination.Fill(0);
                            return Result.Success;
                        }
                        if (offset + destination.Length > size)
                        {
                            int allowed = (int)(size - offset);
                            var subDest = destination.Slice(0, allowed);
                            var readRes = _baseStorage.Read(offset, subDest);
                            if (readRes.IsFailure()) return readRes;
                            destination.Slice(allowed).Fill(0);
                            return Result.Success;
                        }
                    }
                    return _baseStorage.Read(offset, destination);
                }
                catch (Exception ex)
                {
                    if (_cachedSize >= 0 && offset >= _cachedSize)
                    {
                        destination.Fill(0);
                        return Result.Success;
                    }
                    App.Logger?.Log($"[SafeStorageWrapper Error] Offset: {offset}, Len: {destination.Length}: {ex.Message}", Models.LogLevel.Warning);
                    return LibHac.Fs.ResultFs.OutOfRange.Log();
                }
            }
        }

        public override Result Write(long offset, ReadOnlySpan<byte> source)
        {
            lock (_lock)
            {
                try { return _baseStorage.Write(offset, source); }
                catch { return LibHac.Fs.ResultFs.OutOfRange.Log(); }
            }
        }

        public override Result Flush()
        {
            lock (_lock)
            {
                try { return _baseStorage.Flush(); }
                catch { return Result.Success; }
            }
        }

        public override Result SetSize(long size)
        {
            lock (_lock)
            {
                try
                {
                    _cachedSize = size;
                    return _baseStorage.SetSize(size);
                }
                catch { return LibHac.Fs.ResultFs.OutOfRange.Log(); }
            }
        }

        public override Result GetSize(out long size)
        {
            lock (_lock)
            {
                if (_cachedSize >= 0)
                {
                    size = _cachedSize;
                    return Result.Success;
                }
                try
                {
                    var res = _baseStorage.GetSize(out size);
                    if (res.IsSuccess()) _cachedSize = size;
                    return res;
                }
                catch
                {
                    size = 0;
                    return LibHac.Fs.ResultFs.OutOfRange.Log();
                }
            }
        }

        public override Result OperateRange(Span<byte> outBuffer, OperationId operationId, long offset, long size, ReadOnlySpan<byte> inBuffer)
        {
            lock (_lock)
            {
                try { return _baseStorage.OperateRange(outBuffer, operationId, offset, size, inBuffer); }
                catch { return Result.Success; }
            }
        }
    }
}
