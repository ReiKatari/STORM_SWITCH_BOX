using System;
using System.Collections.Generic;
using System.IO;
using System.Threading;
using System.Threading.Tasks;
using LibHac;
using LibHac.Common;
using LibHac.Common.Keys;
using LibHac.Fs;
using LibHac.Fs.Fsa;
using LibHac.FsSystem;
using LibHac.Tools.FsSystem;
using LibHac.Tools.FsSystem.NcaUtils;
using StormSwitchBox.Models;
using Path = System.IO.Path;

namespace StormSwitchBox.Services
{
    public class MultiContentService
    {
        private readonly KeysService _keysService;

        public MultiContentService(KeysService keysService)
        {
            _keysService = keysService;
        }

        public async Task BuildMultiContentAsync(ProcessingTask task, List<string> inputFiles, string outPath, bool patchFirmware, CancellationToken cancellationToken)
        {
            if (string.IsNullOrWhiteSpace(task.TargetFormat))
            {
                App.RunOnUI(() => { task.TargetFormat = task.Is3dsTask ? "3DS" : "NSZ"; });
            }

            bool isTargetXci = string.Equals(task.TargetFormat, "XCI", StringComparison.OrdinalIgnoreCase) || 
                               string.Equals(task.TargetFormat, "XCZ", StringComparison.OrdinalIgnoreCase) ||
                               string.Equals(task.TargetFormat, "XCI + XCZ", StringComparison.OrdinalIgnoreCase);

            bool isTargetNup = string.Equals(task.TargetFormat, "NUP", StringComparison.OrdinalIgnoreCase);

            bool isDualFormat = string.Equals(task.TargetFormat, "NSP + NSZ", StringComparison.OrdinalIgnoreCase) || 
                                string.Equals(task.TargetFormat, "XCI + XCZ", StringComparison.OrdinalIgnoreCase);

            bool isCompressedFormat = string.Equals(task.TargetFormat, "NSZ", StringComparison.OrdinalIgnoreCase) || 
                                      string.Equals(task.TargetFormat, "XCZ", StringComparison.OrdinalIgnoreCase) || 
                                      isDualFormat;

            bool keepUncompressed = !isTargetNup && (isDualFormat || (!string.Equals(task.TargetFormat, "NSZ", StringComparison.OrdinalIgnoreCase) && 
                                                     !string.Equals(task.TargetFormat, "XCZ", StringComparison.OrdinalIgnoreCase)));

            string uncompressedExt = isTargetXci ? ".xci" : ".nsp";
            string compressedExt = isTargetXci ? ".xcz" : ".nsz";
            string intermediatePath = outPath;
            string finalUncompressedPath = string.Empty;
            string finalCompressedPath = string.Empty;
            string finalNupPath = string.Empty;
            bool compressionSuccess = false;
            
            string tempDecompDir = string.Empty;

            if (inputFiles == null || inputFiles.Count == 0)
            {
                throw new ArgumentException("Список входных файлов не может быть пустым.", nameof(inputFiles));
            }

            if (task.SourceSizeBytes <= 0)
            {
                task.SourceSizeBytes = ProcessingTask.CalculatePathsTotalBytes(inputFiles);
            }
            task.EnsureSourceMetricsPopulated();

            try
            {
                App.RunOnUI(() =>
                {
                    task.EnsureSourceMetricsPopulated();
                    task.Status = "Анализ файлов...";
                    task.IsRunning = true;
                    task.Progress = 0;
                    task.LogDetails += $"\n📋 [Настройки] Файлов: {inputFiles.Count} | HardPatch: {(patchFirmware ? "Да" : "Нет")}";
                });

                var nupInput = inputFiles.FirstOrDefault(f => f.EndsWith(".nup", StringComparison.OrdinalIgnoreCase) || NupContainerService.IsNupFile(f));
                if (nupInput != null && File.Exists(nupInput))
                {
                    await Switch2DumpHelper.CompileNupToSwitch2ContainerAsync(task, nupInput, outPath, cancellationToken);
                    return;
                }

                bool hasContainers = inputFiles.Any(f => File.Exists(f) && (
                    f.EndsWith(".nup", StringComparison.OrdinalIgnoreCase) ||
                    f.EndsWith(".nsp", StringComparison.OrdinalIgnoreCase) ||
                    f.EndsWith(".nsz", StringComparison.OrdinalIgnoreCase) ||
                    f.EndsWith(".xci", StringComparison.OrdinalIgnoreCase) ||
                    f.EndsWith(".xcz", StringComparison.OrdinalIgnoreCase)));

                string? sw2Dir = null;
                if (!hasContainers)
                {
                    if (task.IsSwitch2Task && !string.IsNullOrEmpty(task.InputFolders) && Directory.Exists(task.InputFolders) && Switch2DumpHelper.IsSwitch2OrExtractedGameDumpDirectory(task.InputFolders))
                    {
                        sw2Dir = task.InputFolders;
                    }
                    else
                    {
                        sw2Dir = inputFiles.FirstOrDefault(f => Directory.Exists(f) && Switch2DumpHelper.IsSwitch2OrExtractedGameDumpDirectory(f));
                        if (sw2Dir == null)
                        {
                            foreach (var f in inputFiles)
                            {
                                if (Directory.Exists(f))
                                {
                                    var p = Directory.GetParent(f)?.FullName;
                                    if (p != null && Switch2DumpHelper.IsSwitch2OrExtractedGameDumpDirectory(p))
                                    {
                                        sw2Dir = p;
                                        break;
                                    }
                                }
                            }
                        }
                    }
                }
                if (sw2Dir != null)
                {
                    await Switch2DumpHelper.CompileSwitch2DumpToContainerAsync(task, sw2Dir, inputFiles, outPath, cancellationToken);
                    return;
                }

                if (!_keysService.IsLoaded) throw new Exception("Отсутствуют криптографические ключи (prod.keys). Пожалуйста, выберите их в параметрах.");

                // Если это сборка 1G+1U или 1G+1U+1M, мы делегируем сборку напрямую в NSC_Builder.
                // Для 1G+1U+1M сюда приходит только один файл: prepatch.nsp (который уже содержит слитые данные базы, патча и мода).
                // Это избегает создания кривого "сырого" PFS0 и позволяет squirrel.exe правильно слить CNMT или пропатчить версию.
                string targetDir = System.IO.Path.GetDirectoryName(outPath) ?? string.Empty;
                if (!string.IsNullOrEmpty(targetDir) && !System.IO.Directory.Exists(targetDir))
                    System.IO.Directory.CreateDirectory(targetDir);

                bool hasMods = (task.HasRomFs == "1" || task.HasRomFs == "Да" || task.HasExeFs == "1" || task.HasExeFs == "Да") ||
                    inputFiles.Any(d =>
                        (Directory.Exists(d) &&
                            (System.IO.Path.GetFileName(d).Equals("romfs", StringComparison.OrdinalIgnoreCase) ||
                             System.IO.Path.GetFileName(d).Equals("exefs", StringComparison.OrdinalIgnoreCase) ||
                             System.IO.Path.GetFileName(d).Equals("exefs_patches", StringComparison.OrdinalIgnoreCase) ||
                             System.IO.Path.GetFileName(d).Equals("cheats", StringComparison.OrdinalIgnoreCase) ||
                             d.Contains("romfs", StringComparison.OrdinalIgnoreCase) ||
                             d.Contains("exefs", StringComparison.OrdinalIgnoreCase) ||
                             d.Contains("cheat", StringComparison.OrdinalIgnoreCase) ||
                             d.Contains("чит", StringComparison.OrdinalIgnoreCase) ||
                             d.Contains("mod", StringComparison.OrdinalIgnoreCase) ||
                             d.Contains("мод", StringComparison.OrdinalIgnoreCase)))
                        ||
                        (File.Exists(d) &&
                            (d.EndsWith(".pak", StringComparison.OrdinalIgnoreCase) ||
                             d.EndsWith(".sarc.zs", StringComparison.OrdinalIgnoreCase) ||
                             d.EndsWith(".sarc", StringComparison.OrdinalIgnoreCase) ||
                             d.EndsWith(".zs", StringComparison.OrdinalIgnoreCase) ||
                             d.EndsWith(".ips", StringComparison.OrdinalIgnoreCase) ||
                             d.EndsWith(".pchtxt", StringComparison.OrdinalIgnoreCase) ||
                             d.EndsWith(".bps", StringComparison.OrdinalIgnoreCase)))
                    );

                int effectiveBuildMode = task.BuildMode != 0 ? task.BuildMode : App.Settings.Current.MultiContentBuildMode;
                bool skipHardPatch = (effectiveBuildMode == 2 && !hasMods) || task.IsMultiProgramTitle;
                bool canPreserveBlockNsz = isCompressedFormat && !keepUncompressed && !isTargetXci && task.CustomMetadata == null;

                var mustDecompressNsz = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
                if (!canPreserveBlockNsz)
                {
                    foreach (var f in inputFiles)
                    {
                        if (f.EndsWith(".nsz", StringComparison.OrdinalIgnoreCase) || f.EndsWith(".xcz", StringComparison.OrdinalIgnoreCase))
                            mustDecompressNsz.Add(f);
                    }
                }
                else
                {
                    string? preBase = null;
                    string? preUpdate = null;
                    string preBaseTid = string.Empty;
                    var prePatchCandidates = new List<(string Path, string Tid, uint Version)>();

                    foreach (var f in inputFiles)
                    {
                        if (Directory.Exists(f) || f.EndsWith(".xcz", StringComparison.OrdinalIgnoreCase)) continue;
                        string tidPre = "";
                        uint verPre = 0;
                        string ctPre = "";
                        try
                        {
                            var info = App.SwitchFormat.ParseNsp(f);
                            ctPre = info.ContentType ?? "";
                            if (!string.IsNullOrEmpty(info.Version))
                                uint.TryParse(info.Version.TrimStart('v', 'V'), out verPre);
                            tidPre = (info.TitleId ?? "").Trim().ToUpperInvariant();
                            if (ctPre == "Application" && string.IsNullOrEmpty(preBase))
                            {
                                preBase = f;
                                if (tidPre.Length == 16)
                                    preBaseTid = NormalizeSwitchBaseTid(tidPre);
                            }
                        }
                        catch { }

                        if (string.IsNullOrEmpty(tidPre))
                        {
                            var tmPre = System.Text.RegularExpressions.Regex.Match(f, @"\[([0-9A-Fa-f]{16})\]");
                            if (tmPre.Success) tidPre = tmPre.Groups[1].Value.ToUpperInvariant();
                        }
                        if (verPre == 0)
                        {
                            var vmPre = System.Text.RegularExpressions.Regex.Match(f, @"\[v(\d+)\]", System.Text.RegularExpressions.RegexOptions.IgnoreCase);
                            if (vmPre.Success) uint.TryParse(vmPre.Groups[1].Value, out verPre);
                        }
                        if (tidPre.Length == 16)
                        {
                            if (tidPre.EndsWith("000") && string.IsNullOrEmpty(preBase))
                            {
                                preBase = f;
                                preBaseTid = NormalizeSwitchBaseTid(tidPre);
                            }
                            else if (tidPre.EndsWith("800") || ctPre == "Patch")
                            {
                                prePatchCandidates.Add((f, tidPre, verPre));
                            }
                        }
                    }

                    if (string.IsNullOrEmpty(preBase))
                    {
                        preBase = inputFiles.FirstOrDefault(f => !Directory.Exists(f) && !f.Contains("DLC", StringComparison.OrdinalIgnoreCase) && (f.Contains("[v0]") || f.Contains("v0"))) ?? string.Empty;
                        if (string.IsNullOrEmpty(preBaseTid) && !string.IsNullOrEmpty(preBase))
                        {
                            var tmBase = System.Text.RegularExpressions.Regex.Match(preBase, @"\[([0-9A-Fa-f]{16})\]");
                            if (tmBase.Success) preBaseTid = NormalizeSwitchBaseTid(tmBase.Groups[1].Value);
                        }
                    }

                    if (prePatchCandidates.Count > 0)
                    {
                        var (matchedUpd, _) = SelectMatchingPatchForBase(preBaseTid, prePatchCandidates);
                        preUpdate = matchedUpd;
                    }

                    bool willHardPatch = !skipHardPatch && !string.IsNullOrEmpty(preBase) && (!string.IsNullOrEmpty(preUpdate) || hasMods);
                    foreach (var f in inputFiles)
                    {
                        if (f.EndsWith(".xcz", StringComparison.OrdinalIgnoreCase))
                        {
                            mustDecompressNsz.Add(f);
                        }
                        else if (f.EndsWith(".nsz", StringComparison.OrdinalIgnoreCase))
                        {
                            bool isBaseOrUpdForHardPatch = willHardPatch &&
                                (string.Equals(f, preBase, StringComparison.OrdinalIgnoreCase) ||
                                 (!string.IsNullOrEmpty(preUpdate) && string.Equals(f, preUpdate, StringComparison.OrdinalIgnoreCase)));
                            bool isSolidSource = false;
                            try { isSolidSource = Core.NSZ.StormNczStorage.ContainsSolidNcz(f, _keysService.CurrentKeyset); } catch { }
                            if (isBaseOrUpdForHardPatch || isSolidSource)
                                mustDecompressNsz.Add(f);
                        }
                    }
                }

                // Селективная декомпрессия NSZ/XCZ (Block NSZ сохраняется без повторного сжатия там, где возможно)
                if (mustDecompressNsz.Count > 0)
                    App.RunOnUI(() => task.LogDetails += $"\n🟣 [Декомпрессия] Распаковка необходимых контейнеров ({mustDecompressNsz.Count} из {inputFiles.Count})...");
                else if (inputFiles.Any(f => f.EndsWith(".nsz", StringComparison.OrdinalIgnoreCase)))
                    App.RunOnUI(() => task.LogDetails += "\n⚡ [FastPassthrough] Block NSZ обнаружены: прямая обработка без распаковки и повторного сжатия.");

                var finalInputFiles = new System.Collections.Concurrent.ConcurrentBag<string>();
                string targetDrive = System.IO.Path.GetPathRoot(targetDir) ?? "C:\\";
                // Всегда размещаем временный каталог близко к корню целевого диска для гарантированной защиты от лимита MAX_PATH (260 символов)
                tempDecompDir = System.IO.Path.Combine(targetDrive, "STORM_TMP", "SD_" + Guid.NewGuid().ToString("N").Substring(0, 6));
                Directory.CreateDirectory(tempDecompDir);
                TempCleanupService.RegisterActiveTempDirectory(tempDecompDir);

                using var decompGate = new SemaphoreSlim(2, 2);
                var decompTasks = inputFiles.Select(async f =>
                {
                    if (mustDecompressNsz.Contains(f))
                    {
                        await decompGate.WaitAsync(cancellationToken).ConfigureAwait(false);
                        try
                        {
                            string? decompResult = await App.NszCompression.DecompressNszAsync(task, f, tempDecompDir, cancellationToken);

                            if (!string.IsNullOrEmpty(decompResult) && File.Exists(decompResult))
                            {
                                finalInputFiles.Add(PrepareSafeFileForTemp(decompResult, tempDecompDir));
                            }
                            else
                            {
                                throw new Exception($"Нативная декомпрессия файла {System.IO.Path.GetFileName(f)} завершилась с ошибкой.");
                            }
                        }
                        finally
                        {
                            decompGate.Release();
                        }
                    }
                    else
                    {
                        finalInputFiles.Add(PrepareSafeFileForTemp(f, tempDecompDir));
                    }
                });

                await Task.WhenAll(decompTasks);
                var finalInputFilesList = finalInputFiles.ToList();

                if (!task.KeepExactOutputFileName)
                {
                    string formattedOut = FormatOutputFileName(outPath, inputFiles);
                    if (!string.IsNullOrEmpty(formattedOut))
                    {
                        outPath = formattedOut;
                        App.RunOnUI(() => { task.OutputFileName = System.IO.Path.GetFileNameWithoutExtension(outPath); });
                    }
                }

                string baseNameClean = System.IO.Path.GetFileNameWithoutExtension(outPath);
                finalUncompressedPath = System.IO.Path.Combine(targetDir, baseNameClean + uncompressedExt);
                finalCompressedPath = System.IO.Path.Combine(targetDir, baseNameClean + compressedExt);
                finalNupPath = System.IO.Path.Combine(targetDir, baseNameClean + ".nup");

                if (keepUncompressed)
                {
                    intermediatePath = finalUncompressedPath;
                }
                else
                {
                    // Для сжатого формата (NSZ/XCZ) или NUP промежуточный NSP формируется во временном каталоге
                    intermediatePath = System.IO.Path.Combine(tempDecompDir, "inter_" + Guid.NewGuid().ToString("N").Substring(0, 6) + uncompressedExt);
                }


                string? savedBaseFile = null;
                string? savedUpdateFile = null;
                bool hasPatchedBase = false;

                // 4. Поиск Base и Update и умный анализ метода сборки (Smart Processing)
                // Также отсеиваем устаревшие обновления и обновления от других игр (TitleID Guard)
                string? baseFile = null;
                string? updateFile = null;
                string titleIdStr = "";
                var patchCandidates = new List<(string Path, string Tid, uint Version)>();

                foreach (var f in finalInputFilesList)
                {
                    if (Directory.Exists(f)) continue;
                    string tid = "";
                    uint verNum = 0;
                    string contentType = "";
                    try
                    {
                        var info = App.SwitchFormat.ParseNsp(f);
                        contentType = info.ContentType ?? "";
                        if (!string.IsNullOrEmpty(info.Version))
                        {
                            uint.TryParse(info.Version.TrimStart('v', 'V'), out verNum);
                        }
                        tid = (info.TitleId ?? "").Trim().ToUpperInvariant();
                        if (contentType == "Application")
                        {
                            baseFile = f;
                            if (tid.Length == 16) titleIdStr = NormalizeSwitchBaseTid(tid);
                        }
                    }
                    catch { }

                    if (string.IsNullOrEmpty(tid))
                    {
                        var match = System.Text.RegularExpressions.Regex.Match(f, @"\[([0-9A-Fa-f]{16})\]");
                        if (match.Success) tid = match.Groups[1].Value.ToUpperInvariant();
                    }
                    if (verNum == 0)
                    {
                        var vMatch = System.Text.RegularExpressions.Regex.Match(f, @"\[v(\d+)\]", System.Text.RegularExpressions.RegexOptions.IgnoreCase);
                        if (vMatch.Success) uint.TryParse(vMatch.Groups[1].Value, out verNum);
                    }

                    if (!string.IsNullOrEmpty(tid) && tid.Length == 16)
                    {
                        if (tid.EndsWith("000") && contentType != "Patch")
                        {
                            if (string.IsNullOrEmpty(baseFile)) baseFile = f;
                            if (string.IsNullOrEmpty(titleIdStr)) titleIdStr = tid;
                        }
                        else if (tid.EndsWith("800") || contentType == "Patch")
                        {
                            patchCandidates.Add((f, tid, verNum));
                        }
                    }
                    else if (contentType == "Patch")
                    {
                        patchCandidates.Add((f, tid, verNum));
                    }
                }

                if (string.IsNullOrEmpty(baseFile))
                    baseFile = finalInputFilesList.FirstOrDefault(f => !Directory.Exists(f) && !f.Contains("DLC", StringComparison.OrdinalIgnoreCase) && (f.Contains("[v0]") || f.Contains("v0"))) ?? finalInputFilesList.FirstOrDefault(f => !Directory.Exists(f) && !f.Contains("DLC", StringComparison.OrdinalIgnoreCase) && !f.Contains("v")) ?? "";

                if (string.IsNullOrEmpty(titleIdStr) && !string.IsNullOrEmpty(baseFile))
                {
                    try
                    {
                        string parsedBaseTid = App.SwitchFormat.ParseNsp(baseFile).TitleId;
                        titleIdStr = NormalizeSwitchBaseTid(parsedBaseTid);
                    }
                    catch { }
                    if (string.IsNullOrEmpty(titleIdStr))
                    {
                        var matchBase = System.Text.RegularExpressions.Regex.Match(baseFile, @"\[([0-9A-Fa-f]{16})\]");
                        if (matchBase.Success) titleIdStr = NormalizeSwitchBaseTid(matchBase.Groups[1].Value);
                    }
                }

                // Фильтрация обновлений: строгая проверка совпадения Base TitleID и выбор самой свежей версии
                if (patchCandidates.Count > 0)
                {
                    var (matchedUpd, mismatchedPaths) = SelectMatchingPatchForBase(titleIdStr, patchCandidates);
                    updateFile = matchedUpd;

                    foreach (var mismatchPath in mismatchedPaths)
                    {
                        var mp = patchCandidates.FirstOrDefault(p => string.Equals(p.Path, mismatchPath, StringComparison.OrdinalIgnoreCase));
                        string mismatchBaseTid = NormalizeSwitchBaseTid(mp.Tid);
                        finalInputFilesList.RemoveAll(x => string.Equals(x, mismatchPath, StringComparison.OrdinalIgnoreCase));
                        App.Logger.Log($"[TitleID Guard] Пропущено несовместимое обновление {Path.GetFileName(mismatchPath)} ({mp.Tid}, база {mismatchBaseTid}) - не совпадает с базовой игрой ({titleIdStr}).", LogLevel.Warning);
                        App.RunOnUI(() => task.LogDetails += $"\n⚠️ [TitleID Guard] Пропущено чужое обновление: {Path.GetFileName(mismatchPath)} ({mismatchBaseTid} != {titleIdStr}).");
                    }

                    string effectiveBaseKey = !string.IsNullOrEmpty(titleIdStr)
                        ? titleIdStr
                        : NormalizeSwitchBaseTid(patchCandidates.FirstOrDefault(p => string.Equals(p.Path, updateFile, StringComparison.OrdinalIgnoreCase)).Tid);
                    if (string.IsNullOrEmpty(titleIdStr) && !string.IsNullOrEmpty(effectiveBaseKey))
                        titleIdStr = effectiveBaseKey;

                    var validPatches = patchCandidates
                        .Where(p => !mismatchedPaths.Contains(p.Path, StringComparer.OrdinalIgnoreCase))
                        .OrderByDescending(p => p.Version)
                        .ToList();
                    if (validPatches.Count > 1)
                    {
                        var newest = validPatches[0];
                        updateFile = newest.Path;
                        foreach (var older in validPatches.Skip(1))
                        {
                            finalInputFilesList.RemoveAll(x => string.Equals(x, older.Path, StringComparison.OrdinalIgnoreCase));
                            App.Logger.Log($"[SmartShrink] Исключен устаревший патч {Path.GetFileName(older.Path)} (v{older.Version}) в пользу более нового {Path.GetFileName(newest.Path)} (v{newest.Version})", LogLevel.Info);
                            App.RunOnUI(() => task.LogDetails += $"\n🧹 [SmartShrink] Пропущен устаревший патч: {Path.GetFileName(older.Path)} (оставлен свежий v{newest.Version})");
                        }
                    }
                }

                if (string.IsNullOrEmpty(updateFile))
                {
                    updateFile = finalInputFilesList.FirstOrDefault(f =>
                    {
                        if (Directory.Exists(f) || string.Equals(f, baseFile, StringComparison.OrdinalIgnoreCase)) return false;
                        if (f.Contains("DLC", StringComparison.OrdinalIgnoreCase)) return false;
                        if (!f.Contains("v", StringComparison.OrdinalIgnoreCase) || f.Contains("v0", StringComparison.OrdinalIgnoreCase)) return false;
                        var m = System.Text.RegularExpressions.Regex.Match(f, @"\[([0-9A-Fa-f]{16})\]");
                        if (m.Success && !string.IsNullOrEmpty(titleIdStr))
                        {
                            string candBase = NormalizeSwitchBaseTid(m.Groups[1].Value);
                            if (!string.IsNullOrEmpty(candBase) && !string.Equals(candBase, titleIdStr, StringComparison.OrdinalIgnoreCase))
                                return false;
                        }
                        return true;
                    }) ?? "";
                }

                long baseSize = (!string.IsNullOrEmpty(baseFile) && File.Exists(baseFile)) ? new FileInfo(baseFile).Length : 0;
                long updateSize = (!string.IsNullOrEmpty(updateFile) && File.Exists(updateFile)) ? new FileInfo(updateFile).Length : 0;

                bool forceHardPatch = (effectiveBuildMode == 1);

                if (!skipHardPatch)
                {
                    if (!string.IsNullOrEmpty(baseFile) && (!string.IsNullOrEmpty(updateFile) || hasMods))
                    {
                        savedBaseFile = baseFile;
                        savedUpdateFile = updateFile;

                        App.RunOnUI(() => task.LogDetails += "\n🔵 [HardPatch] Умная монолитная пересборка RomFS (объединение базы, обновлений и модов)...");
                        if (string.IsNullOrEmpty(titleIdStr))
                        {
                            try {
                                titleIdStr = App.SwitchFormat.ParseNsp(baseFile).TitleId;
                            } catch { }
                            if (string.IsNullOrEmpty(titleIdStr)) {
                                var match = System.Text.RegularExpressions.Regex.Match(baseFile, @"\[([0-9A-Fa-f]{16})\]");
                                if (match.Success) titleIdStr = match.Groups[1].Value;
                            }
                        }

                        // Извлечение токенов разблокировки из Unlocker DLC для прямой интеграции в RomFS игры
                        var unlockerRomfsDirs = ExtractUnlockerRomFsDirectories(finalInputFilesList, tempDecompDir, titleIdStr, task, cancellationToken);
                        if (unlockerRomfsDirs.Count > 0)
                        {
                            hasMods = true;
                        }

                        string suffix = string.IsNullOrEmpty(titleIdStr) ? "" : $"_[{titleIdStr}][v0]";
                        string tempHardPatchedNsp = System.IO.Path.Combine(tempDecompDir, $"patched_base{suffix}.nsp");
                        
                        var hpInput = new List<string> { baseFile };
                        if (!string.IsNullOrEmpty(updateFile)) hpInput.Add(updateFile);
                        
                        // Add mod directories (romfs/exefs), standalone mod files and extracted unlocker directories to be processed
                        var modDirs = finalInputFilesList.Where(d => Directory.Exists(d)).ToList();
                        var standaloneModFiles = finalInputFilesList.Where(f => File.Exists(f) && 
                            (f.EndsWith(".pak", StringComparison.OrdinalIgnoreCase) ||
                             f.EndsWith(".sarc.zs", StringComparison.OrdinalIgnoreCase) ||
                             f.EndsWith(".sarc", StringComparison.OrdinalIgnoreCase) ||
                             f.EndsWith(".zs", StringComparison.OrdinalIgnoreCase) ||
                             f.EndsWith(".ips", StringComparison.OrdinalIgnoreCase) ||
                             f.EndsWith(".pchtxt", StringComparison.OrdinalIgnoreCase) ||
                             f.EndsWith(".bps", StringComparison.OrdinalIgnoreCase))).ToList();

                        hpInput.AddRange(modDirs);
                        hpInput.AddRange(standaloneModFiles);
                        hpInput.AddRange(unlockerRomfsDirs);

                        bool hardPatchSuccess = false;
                        try
                        {
                            await App.HardPatch.PatchUpdateAsync(task, hpInput, tempHardPatchedNsp, cancellationToken, isMultiContent: true);
                            
                            if (System.IO.File.Exists(tempHardPatchedNsp))
                            {
                                long patchedSize = new FileInfo(tempHardPatchedNsp).Length;
                                bool keepLangsTrim = App.Settings.Current.TrimXci &&
                                                     App.Settings.Current.KeepLanguages != null &&
                                                     App.Settings.Current.KeepLanguages.Count > 0;
                                double minValidRatio = keepLangsTrim ? 0.30 : 0.70;
                                long minValidSize = Math.Max(4L * 1024 * 1024, (long)(baseSize * minValidRatio));
                                // Валидация: проверяем минимальный размер и целостность Program/Control/Meta NCA + TitleID
                                if (baseSize > 50 * 1024 * 1024 && patchedSize < minValidSize)
                                {
                                    App.Logger.Log($"[HardPatch] Размер пересобранного файла ({patchedSize} байт) аномально мал относительно базы ({baseSize} байт, порог {minValidSize}). Откат к нативной сборке.", Models.LogLevel.Warning);
                                    App.RunOnUI(() => task.LogDetails += $"\n⚠️ [HardPatch] Размер пересобранного файла ({Models.ProcessingTask.FormatSize(patchedSize)}) аномально мал относительно базы ({Models.ProcessingTask.FormatSize(baseSize)}). Откат к нативному сшиванию мультиконтента...");
                                    try { System.IO.File.Delete(tempHardPatchedNsp); } catch { }
                                }
                                else if (!ValidateHardPatchedNspIntegrity(tempHardPatchedNsp, titleIdStr, _keysService.CurrentKeyset, out string integrityError))
                                {
                                    App.Logger.Log($"[HardPatch] Нарушение целостности пересобранного файла: {integrityError}. Откат к нативному сшиванию мультиконтента.", Models.LogLevel.Warning);
                                    App.RunOnUI(() => task.LogDetails += $"\n⚠️ [HardPatch] Нарушение целостности пересобранного файла ({integrityError}). Откат к нативному сшиванию мультиконтента...");
                                    try { System.IO.File.Delete(tempHardPatchedNsp); } catch { }
                                }
                                else if (patchedSize > 0)
                                {
                                    hardPatchSuccess = true;
                                }
                            }
                        }
                        catch (Exception ex)
                        {
                            App.Logger.Log($"[HardPatch] Исключение монолитного слияния: {ex.Message}. Откат к нативному сшиванию мультиконтента.", Models.LogLevel.Warning);
                            App.RunOnUI(() => task.LogDetails += $"\n⚠️ [HardPatch] Монолитное слияние невозможно ({ex.Message}). Выполняется откат к прямому сшиванию оригинальных разделов...");
                            try { if (System.IO.File.Exists(tempHardPatchedNsp)) System.IO.File.Delete(tempHardPatchedNsp); } catch { }
                        }

                        if (hardPatchSuccess && System.IO.File.Exists(tempHardPatchedNsp))
                        {
                            if (task.IsMultiProgramTitle)
                            {
                                // Мульти-программный сборник (напр. AC Ezio Collection с несколькими независимыми Application TitleID)
                                App.RunOnUI(() => task.LogDetails += $"\n⚠️ [HardPatch] Мульти-программный сборник. Используем оригинальные разделы для сохранения всех под-игр.");
                                App.Logger.Log($"[HardPatch] Multi-program title detected. Discarding patched_base, using originals.", Models.LogLevel.Warning);
                                try { System.IO.File.Delete(tempHardPatchedNsp); } catch { }
                            }
                            else
                            {
                                // Обычная игра - пересобранная база полностью заменяет базу и обновление, исключая дубликаты
                                hasPatchedBase = true;
                                finalInputFilesList.RemoveAll(f =>
                                    (!string.IsNullOrEmpty(baseFile) && string.Equals(f, baseFile, StringComparison.OrdinalIgnoreCase)) ||
                                    (!string.IsNullOrEmpty(updateFile) && string.Equals(f, updateFile, StringComparison.OrdinalIgnoreCase)) ||
                                    modDirs.Any(m => string.Equals(f, m, StringComparison.OrdinalIgnoreCase)) ||
                                    standaloneModFiles.Any(m => string.Equals(f, m, StringComparison.OrdinalIgnoreCase)) ||
                                    unlockerRomfsDirs.Any(u => string.Equals(f, u, StringComparison.OrdinalIgnoreCase)));
                                finalInputFilesList.Add(tempHardPatchedNsp);
                                App.RunOnUI(() => task.LogDetails += "\n🔵 [HardPatch] Физическая пересборка успешно завершена. Ресурсы обновлены, дублирование исключено.");

                                if (finalInputFilesList.Count == 1 && !isTargetXci)
                                {
                                    intermediatePath = await SafeFileOperations.SafeMoveOrReplaceFileAsync(tempHardPatchedNsp, intermediatePath, task, cancellationToken);
                                    // ControlEditor при необходимости уже применён внутри HardPatchEngine.PatchUpdateAsync (строка 881)

                                    if (isCompressedFormat)
                                    {
                                        App.RunOnUI(() =>
                                        {
                                            task.LogDetails += $"\n🟡 [Сжатие] Zstandard в формат {(isDualFormat ? "NSZ" : task.TargetFormat)}...";
                                            App.RunOnUI(() => { task.Status = "Сжатие..."; });
                                        });

                                        await App.NszCompression.CompressToNszAsync(task, intermediatePath, targetDir, cancellationToken);

                                        string expectedNsz = System.IO.Path.ChangeExtension(intermediatePath, compressedExt);
                                        if (!System.IO.File.Exists(expectedNsz))
                                        {
                                            string altNsz = System.IO.Path.Combine(targetDir, System.IO.Path.GetFileNameWithoutExtension(intermediatePath) + compressedExt);
                                            if (System.IO.File.Exists(altNsz)) expectedNsz = altNsz;
                                        }

                                        if (System.IO.File.Exists(expectedNsz))
                                        {
                                            if (!expectedNsz.Equals(finalCompressedPath, StringComparison.OrdinalIgnoreCase))
                                            {
                                                finalCompressedPath = await SafeFileOperations.SafeMoveOrReplaceFileAsync(expectedNsz, finalCompressedPath, task, cancellationToken);
                                            }
                                            compressionSuccess = true;
                                        }

                                        if (!keepUncompressed)
                                        {
                                            SafeFileOperations.SafeDeleteFile(intermediatePath);
                                        }
                                    }
                                    else if (isTargetNup)
                                    {
                                        await ConvertIntermediateToNupAsync(task, intermediatePath, finalNupPath, cancellationToken);
                                        SafeFileOperations.SafeDeleteFile(intermediatePath);
                                    }

                                    string mainResultPath = isTargetNup ? finalNupPath : (keepUncompressed ? intermediatePath : finalCompressedPath);
                                    long b1Uncomp = 0, b1Comp = 0, b1Out = 0;
                                    string b1TargetSize = "-";
                                    string b1Diff = "-";
                                    string b1CompLevel = ProcessingTask.ComputeDefaultCompressionLevel(task.TargetFormat, task.IsSwitch2Task);

                                    if (isDualFormat && compressionSuccess && System.IO.File.Exists(intermediatePath) && System.IO.File.Exists(finalCompressedPath))
                                    {
                                        b1Uncomp = new FileInfo(intermediatePath).Length;
                                        b1Comp = new FileInfo(finalCompressedPath).Length;
                                        b1TargetSize = $"{Models.ProcessingTask.FormatSize(b1Uncomp)} + {Models.ProcessingTask.FormatSize(b1Comp)}";
                                        if (task.SourceSizeBytes > 0 && b1Comp > 0)
                                        {
                                            long diff = task.SourceSizeBytes - b1Comp;
                                            double percent = (double)diff / task.SourceSizeBytes * 100.0;
                                            b1Diff = $"{(diff > 0 ? "-" : "+")}{Models.ProcessingTask.FormatSize(Math.Abs(diff))} ({Math.Abs(percent):F1}%)";
                                        }
                                    }
                                    else if (System.IO.File.Exists(mainResultPath))
                                    {
                                        b1Out = new System.IO.FileInfo(mainResultPath).Length;
                                        b1TargetSize = Models.ProcessingTask.FormatSize(b1Out);
                                        if (task.SourceSizeBytes > 0 && b1Out > 0)
                                        {
                                            long diff = task.SourceSizeBytes - b1Out;
                                            double percent = (double)diff / task.SourceSizeBytes * 100.0;
                                            b1Diff = $"{(diff > 0 ? "-" : "+")}{Models.ProcessingTask.FormatSize(Math.Abs(diff))} ({Math.Abs(percent):F1}%)";
                                        }
                                    }

                                    App.RunOnUI(() =>
                                    {
                                        task.EnsureSourceMetricsPopulated();
                                        task.TargetSize = b1TargetSize;
                                        task.SizeDifference = b1Diff;
                                        task.CompressionLevel = b1CompLevel;
                                        task.Progress = 100;
                                        task.Status = "Успешно";
                                        task.IsRunning = false;
                                        if (isDualFormat && compressionSuccess && b1Uncomp > 0 && b1Comp > 0)
                                        {
                                            task.LogDetails += $"\n📦 [Форматы] Успешно созданы оба файла:\n  • {System.IO.Path.GetFileName(intermediatePath)} ({Models.ProcessingTask.FormatSize(b1Uncomp)})\n  • {System.IO.Path.GetFileName(finalCompressedPath)} ({Models.ProcessingTask.FormatSize(b1Comp)})";
                                        }
                                        task.LogDetails += "\n✅ [Успех] Монолитный образ игры (Base + Update + ExeFS) успешно собран и готов к запуску!";
                                        StormSwitchBox.Services.HistoryService.AddToHistory(task);
                                    });
                                    DeployCheatsIfPresent(titleIdStr, inputFiles, mainResultPath);
                                    App.Logger.Log($"Мульти-контент успешно создан: {System.IO.Path.GetFileName(mainResultPath)}", LogLevel.Success);
                                    return;
                                }
                            }
                        }
                        else 
                        {
                            App.RunOnUI(() => task.LogDetails += "\nℹ️ Пересборка HardPatch пропущена. Переходим к сшиванию мультиконтента...");
                        }
                    }
                }
                else if (skipHardPatch)
                {
                    App.RunOnUI(() => task.LogDetails += "\n⚠️ [HardPatch] Мульти-программный тайтл - пропуск yanu-cli, используем оригинальные файлы.");
                    App.Logger.Log("[HardPatch] Skipped: multi-program title detected by pre-analysis", LogLevel.Info);
                }

                // 4.3 Быстрый путь для одиночного файла (Single-File Fast Path):
                // Если входной файл ровно один (базовая игра), не содержит избыточных DeltaFragment или .xml-мусора, и нет обновлений/DLC/модов - напрямую перемещаем/сжимаем
                bool singleFileNeedsCleanRebuild = false;
                if (finalInputFilesList.Count == 1 && !hasPatchedBase && !isTargetXci)
                {
                    try
                    {
                        string singleCandidate = finalInputFilesList[0];
                        if (singleCandidate.EndsWith(".nsz", StringComparison.OrdinalIgnoreCase) || singleCandidate.EndsWith(".xcz", StringComparison.OrdinalIgnoreCase))
                        {
                            if (Core.NSZ.StormNczStorage.ContainsSolidNcz(singleCandidate, _keysService.CurrentKeyset))
                            {
                                singleFileNeedsCleanRebuild = true;
                                App.RunOnUI(() => task.LogDetails += "\n⚡ [Zero-Solid Guard] Обнаружен Solid NCZ в одиночном файле: запуск пересборки в 1 МБ Block NCZBLOCK...");
                            }
                        }

                        if (!singleFileNeedsCleanRebuild)
                        {
                            var singleDeltas = DetectDeltaNcasToExclude(finalInputFilesList);
                            if (singleDeltas.Count > 0) singleFileNeedsCleanRebuild = true;
                            else
                            {
                                using var sChk = new FileStream(finalInputFilesList[0], FileMode.Open, FileAccess.Read, FileShare.Read);
                                var pfsChk = new PartitionFileSystem(sChk.AsStorage());
                                if (pfsChk.EnumerateEntries().Any(e => !IsValidNspEntry(e.Name)))
                                {
                                    singleFileNeedsCleanRebuild = true;
                                }
                            }
                        }
                    }
                    catch { }
                }

                // Быстрый путь (копирование файла 1-в-1) допустим только для PFS0-контейнеров (.nsp/.nsz).
                // XCI/XCZ нельзя копировать байт-в-байт в .nsp: требуется извлечение раздела /secure.
                if (finalInputFilesList.Count == 1)
                {
                    string singleExt = System.IO.Path.GetExtension(finalInputFilesList[0]).ToLowerInvariant();
                    if (singleExt == ".xci" || singleExt == ".xcz") singleFileNeedsCleanRebuild = true;
                }

                if (finalInputFilesList.Count == 1 && !hasPatchedBase && !isTargetXci && !singleFileNeedsCleanRebuild)
                {
                    string singleFile = finalInputFilesList[0];
                    if (singleFile.EndsWith(".nsz", StringComparison.OrdinalIgnoreCase) &&
                        isCompressedFormat && !keepUncompressed)
                    {
                        bool isDecompressedTempNsz = !string.IsNullOrEmpty(tempDecompDir) && singleFile.StartsWith(tempDecompDir, StringComparison.OrdinalIgnoreCase);
                        bool sameDestNsz = string.Equals(System.IO.Path.GetFullPath(singleFile), System.IO.Path.GetFullPath(finalCompressedPath), StringComparison.OrdinalIgnoreCase);
                        if (!sameDestNsz)
                        {
                            if (isDecompressedTempNsz)
                            {
                                finalCompressedPath = await SafeFileOperations.SafeMoveOrReplaceFileAsync(singleFile, finalCompressedPath, task, cancellationToken);
                            }
                            else
                            {
                                SafeFileOperations.ResetFileAttributesSafe(singleFile);
                                System.IO.File.Copy(singleFile, finalCompressedPath, overwrite: true);
                            }
                        }

                        if (task.CustomMetadata != null && System.IO.File.Exists(finalCompressedPath))
                        {
                            await App.ControlEditor.ApplyCustomMetadataAsync(task.CustomMetadata, finalCompressedPath, task, cancellationToken);
                            App.RunOnUI(() =>
                            {
                                task.LogDetails += "\n⚡ [FastPassthrough] Применены кастомные метаданные напрямую в Block NSZ без пересжатия.";
                            });
                        }
                        else
                        {
                            App.RunOnUI(() =>
                            {
                                task.LogDetails += "\n⚡ [FastPassthrough] Файл уже в формате Block NSZ - перенос без повторной распаковки и сжатия.";
                            });
                        }

                        compressionSuccess = File.Exists(finalCompressedPath) && new FileInfo(finalCompressedPath).Length > 0;
                    }
                    else
                    {
                        bool isDecompressedTemp = !string.IsNullOrEmpty(tempDecompDir) && singleFile.StartsWith(tempDecompDir, StringComparison.OrdinalIgnoreCase);
                        bool isSamePath = string.Equals(System.IO.Path.GetFullPath(singleFile), System.IO.Path.GetFullPath(intermediatePath), StringComparison.OrdinalIgnoreCase);

                        if (!isSamePath)
                        {
                            if (isDecompressedTemp)
                            {
                                intermediatePath = await SafeFileOperations.SafeMoveOrReplaceFileAsync(singleFile, intermediatePath, task, cancellationToken);
                            }
                            else
                            {
                                SafeFileOperations.ResetFileAttributesSafe(singleFile);
                                if (System.IO.File.Exists(intermediatePath))
                                {
                                    SafeFileOperations.ResetFileAttributesSafe(intermediatePath);
                                }
                                System.IO.File.Copy(singleFile, intermediatePath, overwrite: true);
                            }
                        }

                        if (task.CustomMetadata != null && System.IO.File.Exists(intermediatePath))
                        {
                            await App.ControlEditor.ApplyCustomMetadataAsync(task.CustomMetadata, intermediatePath, task, cancellationToken);
                        }

                        if (isCompressedFormat)
                        {
                            App.RunOnUI(() =>
                            {
                                task.LogDetails += $"\n🟡 [Сжатие] Zstandard в формат {(isDualFormat ? "NSZ" : task.TargetFormat)}...";
                                App.RunOnUI(() => { task.Status = "Сжатие..."; });
                            });

                            await App.NszCompression.CompressToNszAsync(task, intermediatePath, targetDir, cancellationToken);

                            string expectedNsz = System.IO.Path.ChangeExtension(intermediatePath, compressedExt);
                            if (!System.IO.File.Exists(expectedNsz))
                            {
                                string altNsz = System.IO.Path.Combine(targetDir, System.IO.Path.GetFileNameWithoutExtension(intermediatePath) + compressedExt);
                                if (System.IO.File.Exists(altNsz)) expectedNsz = altNsz;
                            }

                            if (System.IO.File.Exists(expectedNsz))
                            {
                                if (!expectedNsz.Equals(finalCompressedPath, StringComparison.OrdinalIgnoreCase))
                                {
                                    finalCompressedPath = await SafeFileOperations.SafeMoveOrReplaceFileAsync(expectedNsz, finalCompressedPath, task, cancellationToken);
                                }
                                compressionSuccess = true;
                            }

                            if (!keepUncompressed)
                            {
                                if (!isSamePath || isDecompressedTemp)
                                {
                                    SafeFileOperations.SafeDeleteFile(intermediatePath);
                                }
                            }
                        }
                        else if (isTargetNup)
                        {
                            await ConvertIntermediateToNupAsync(task, intermediatePath, finalNupPath, cancellationToken);
                            if (!isSamePath || isDecompressedTemp)
                            {
                                SafeFileOperations.SafeDeleteFile(intermediatePath);
                            }
                        }
                    }

                    string mainResultPath = isTargetNup ? finalNupPath : (keepUncompressed ? intermediatePath : finalCompressedPath);
                    long b2Uncomp = 0, b2Comp = 0, b2Out = 0;
                    string b2TargetSize = "-";
                    string b2Diff = "-";
                    string b2CompLevel = ProcessingTask.ComputeDefaultCompressionLevel(task.TargetFormat, task.IsSwitch2Task);

                    if (isDualFormat && compressionSuccess && System.IO.File.Exists(intermediatePath) && System.IO.File.Exists(finalCompressedPath))
                    {
                        b2Uncomp = new FileInfo(intermediatePath).Length;
                        b2Comp = new FileInfo(finalCompressedPath).Length;
                        b2TargetSize = $"{Models.ProcessingTask.FormatSize(b2Uncomp)} + {Models.ProcessingTask.FormatSize(b2Comp)}";
                        if (task.SourceSizeBytes > 0 && b2Comp > 0)
                        {
                            long diff = task.SourceSizeBytes - b2Comp;
                            double percent = (double)diff / task.SourceSizeBytes * 100.0;
                            b2Diff = $"{(diff > 0 ? "-" : "+")}{Models.ProcessingTask.FormatSize(Math.Abs(diff))} ({Math.Abs(percent):F1}%)";
                        }
                    }
                    else if (System.IO.File.Exists(mainResultPath))
                    {
                        b2Out = new System.IO.FileInfo(mainResultPath).Length;
                        b2TargetSize = Models.ProcessingTask.FormatSize(b2Out);
                        if (task.SourceSizeBytes > 0 && b2Out > 0)
                        {
                            long diff = task.SourceSizeBytes - b2Out;
                            double percent = (double)diff / task.SourceSizeBytes * 100.0;
                            b2Diff = $"{(diff > 0 ? "-" : "+")}{Models.ProcessingTask.FormatSize(Math.Abs(diff))} ({Math.Abs(percent):F1}%)";
                        }
                    }

                    App.RunOnUI(() =>
                    {
                        task.EnsureSourceMetricsPopulated();
                        task.TargetSize = b2TargetSize;
                        task.SizeDifference = b2Diff;
                        task.CompressionLevel = b2CompLevel;
                        task.Progress = 100;
                        task.Status = "Успешно";
                        task.IsRunning = false;
                        if (isDualFormat && compressionSuccess && b2Uncomp > 0 && b2Comp > 0)
                        {
                            task.LogDetails += $"\n📦 [Форматы] Успешно созданы оба файла:\n  • {System.IO.Path.GetFileName(intermediatePath)} ({Models.ProcessingTask.FormatSize(b2Uncomp)})\n  • {System.IO.Path.GetFileName(finalCompressedPath)} ({Models.ProcessingTask.FormatSize(b2Comp)})";
                        }
                        task.LogDetails += "\n✅ [Успех] Обработка файла успешно завершена!";
                        StormSwitchBox.Services.HistoryService.AddToHistory(task);
                    });
                    DeployCheatsIfPresent(titleIdStr, inputFiles, mainResultPath);
                    App.Logger.Log($"Файл успешно обработан: {System.IO.Path.GetFileName(mainResultPath)}", LogLevel.Success);
                    return;
                }

                // 4.5 Сшивание мультиконтента через нативный движок LibHac PFS0
                App.RunOnUI(() =>
                {
                    task.LogDetails += "\n📦 [NSC_Builder] Сшивание мультиконтента...";
                    App.RunOnUI(() => { task.Status = "Сборка..."; });
                });

                // isTargetXci declared at method start
                
                string appDir = AppDomain.CurrentDomain.BaseDirectory;
                string toolsDir = System.IO.Path.Combine(appDir, "tools");
                if (!System.IO.Directory.Exists(toolsDir))
                {
                    string parentTools = System.IO.Path.Combine(appDir, "..", "tools");
                    if (System.IO.Directory.Exists(parentTools))
                    {
                        toolsDir = parentTools;
                    }
                }

                App.EnsureUserKeysAvailable();

                var sortedList = new List<string>();
                string? mainApp = null;
                string? patchApp = null;
                var dlcs = new List<string>();

                foreach (var f in finalInputFilesList)
                {
                    if (Directory.Exists(f)) continue;

                    bool isBase = false;
                    bool isPatch = false;
                    bool isDlc = false;

                    try
                    {
                        var info = App.SwitchFormat.ParseNsp(f);
                        if (info.ContentType == "Application") isBase = true;
                        else if (info.ContentType == "Patch") isPatch = true;
                        else if (info.ContentType == "AddOnContent") isDlc = true;
                    } 
                    catch { }

                    if (!isBase && !isPatch && !isDlc)
                    {
                        string tid = "";
                        var match = System.Text.RegularExpressions.Regex.Match(f, @"\[([0-9A-Fa-f]{16})\]");
                        if (match.Success) tid = match.Groups[1].Value.ToUpperInvariant();

                        if (!string.IsNullOrEmpty(tid) && tid.Length == 16)
                        {
                            if (tid.EndsWith("000")) isBase = true;
                            else if (tid.EndsWith("800")) isPatch = true;
                            else isDlc = true;
                        }
                        else
                        {
                            if (f.Contains("DLC", StringComparison.OrdinalIgnoreCase) || f.Contains("AddOn", StringComparison.OrdinalIgnoreCase)) isDlc = true;
                            else if (f.Contains("[v0]") || f.EndsWith("v0.nsp", StringComparison.OrdinalIgnoreCase) || f.Contains("patched_base")) isBase = true;
                            else if (f.Contains("v") && !f.Contains("v0")) isPatch = true;
                        }
                    }

                    if (isDlc) dlcs.Add(f);
                    else if (isBase && mainApp == null) mainApp = f;
                    else if (isPatch && patchApp == null) patchApp = f;
                    else dlcs.Add(f);
                }

                // Дедупликация DLC: если передано несколько версий одного и того же DLC TitleID, оставляем только самую свежую версию
                var dlcCandidates = new List<(string Path, string DlcTid, uint Version)>();
                foreach (var dlcFile in dlcs)
                {
                    string dtid = "";
                    uint dver = 0;
                    try
                    {
                        var dinfo = App.SwitchFormat.ParseNsp(dlcFile);
                        dtid = (dinfo.TitleId ?? "").Trim().ToUpperInvariant();
                        if (!string.IsNullOrEmpty(dinfo.Version)) uint.TryParse(dinfo.Version.TrimStart('v', 'V'), out dver);
                    }
                    catch { }
                    if (string.IsNullOrEmpty(dtid))
                    {
                        var m = System.Text.RegularExpressions.Regex.Match(dlcFile, @"\[([0-9A-Fa-f]{16})\]");
                        if (m.Success) dtid = m.Groups[1].Value.ToUpperInvariant();
                    }
                    if (dver == 0)
                    {
                        var vm = System.Text.RegularExpressions.Regex.Match(dlcFile, @"\[v(\d+)\]", System.Text.RegularExpressions.RegexOptions.IgnoreCase);
                        if (vm.Success) uint.TryParse(vm.Groups[1].Value, out dver);
                    }
                    dlcCandidates.Add((dlcFile, dtid, dver));
                }

                var deduplicatedDlcs = new List<string>();
                foreach (var grp in dlcCandidates.GroupBy(d => string.IsNullOrEmpty(d.DlcTid) ? d.Path : d.DlcTid, StringComparer.OrdinalIgnoreCase))
                {
                    var orderedDlc = grp.OrderByDescending(d => d.Version).ToList();
                    var newestDlc = orderedDlc[0];
                    deduplicatedDlcs.Add(newestDlc.Path);
                    if (orderedDlc.Count > 1)
                    {
                        foreach (var olderDlc in orderedDlc.Skip(1))
                        {
                            App.Logger.Log($"[SmartShrink] Исключен устаревший DLC {Path.GetFileName(olderDlc.Path)} (v{olderDlc.Version}) в пользу более нового (v{newestDlc.Version})", LogLevel.Info);
                            App.RunOnUI(() => task.LogDetails += $"\n🧹 [SmartShrink] Пропущен устаревший DLC: {Path.GetFileName(olderDlc.Path)} (оставлен свежий v{newestDlc.Version})");
                        }
                    }
                }
                dlcs = deduplicatedDlcs;

                if (!string.IsNullOrEmpty(mainApp)) sortedList.Add(mainApp);
                if (!string.IsNullOrEmpty(patchApp)) sortedList.Add(patchApp);
                sortedList.AddRange(dlcs);

                if (sortedList.Count == 0) sortedList = finalInputFilesList.Where(f => !Directory.Exists(f)).ToList();

                string outFolder = System.IO.Path.Combine(tempDecompDir, "libhac_out");
                Directory.CreateDirectory(outFolder);

                bool buildDone = false;
                
                App.RunOnUI(() => task.LogDetails += "\n📦 [LibHac] Нативная сборка Multi-NSP (PFS0)...");

                try
                {
                    var pfsBuilder = new PartitionFileSystemBuilder();
                    var mergedEntries = new Dictionary<string, LibHac.Fs.Fsa.IFile>(StringComparer.OrdinalIgnoreCase);
                    var openedFs = new List<PartitionFileSystem>();
                    var openedStreams = new List<FileStream>();
                    var openedFiles = new List<LibHac.Fs.Fsa.IFile>();

                    try
                    {
                        var scanList = new List<string>();
                        if (!string.IsNullOrEmpty(mainApp) && System.IO.File.Exists(mainApp)) scanList.Add(mainApp);
                        foreach (var f in sortedList)
                        {
                            if (!scanList.Contains(f, StringComparer.OrdinalIgnoreCase) && System.IO.File.Exists(f))
                                scanList.Add(f);
                        }
                        foreach (var f in finalInputFilesList)
                        {
                            if (!System.IO.Directory.Exists(f) && !scanList.Contains(f, StringComparer.OrdinalIgnoreCase) && System.IO.File.Exists(f))
                                scanList.Add(f);
                        }

                        // Если целевой формат несжатый NSP/XCI, а часть файлов - NSZ/XCZ/XCI, предварительно распаковываем их
                        var processedScanList = new List<string>();
                        for (int i = 0; i < scanList.Count; i++)
                        {
                            string fPath = scanList[i];
                            string ext = System.IO.Path.GetExtension(fPath).ToLowerInvariant();

                            // .xci читается напрямую через раздел /secure (OpenSwitchContainerFileSystem),
                            // распаковка нужна только для сжатых .nsz/.xcz при несжатом целевом формате.
                            if (!isCompressedFormat && (ext == ".nsz" || ext == ".xcz"))
                            {
                                string nspName = $"src_{i}_{System.IO.Path.GetFileNameWithoutExtension(fPath)}.nsp";
                                string targetNspPath = System.IO.Path.Combine(tempDecompDir, nspName);
                                string itemDecompDir = System.IO.Path.Combine(tempDecompDir, $"decomp_{i}");
                                Directory.CreateDirectory(itemDecompDir);

                                App.RunOnUI(() => task.LogDetails += $"\n📦 [LibHac] Распаковка {System.IO.Path.GetFileName(fPath)} -> {nspName}...");

                                string? decompResult = await App.NszCompression.DecompressNszAsync(task, fPath, itemDecompDir, cancellationToken);
                                if (decompResult != null)
                                {
                                    var producedNsp = new DirectoryInfo(itemDecompDir).GetFiles("*.*")
                                        .Where(f => f.Extension.Equals(".nsp", StringComparison.OrdinalIgnoreCase) ||
                                                    f.Extension.Equals(".xci", StringComparison.OrdinalIgnoreCase))
                                        .OrderByDescending(f => f.Length)
                                        .FirstOrDefault();

                                    if (producedNsp != null)
                                    {
                                        // nsz.exe распаковывает .xcz в настоящий .xci - сохраняем расширение,
                                        // чтобы далее открыть его через раздел /secure.
                                        targetNspPath = System.IO.Path.ChangeExtension(targetNspPath, producedNsp.Extension.ToLowerInvariant());
                                        targetNspPath = await SafeFileOperations.SafeMoveOrReplaceFileAsync(producedNsp.FullName, targetNspPath, task, cancellationToken);
                                        try { Directory.Delete(itemDecompDir, true); } catch { }
                                        processedScanList.Add(targetNspPath);
                                        continue;
                                    }
                                }
                                try { Directory.Delete(itemDecompDir, true); } catch { }
                            }

                            processedScanList.Add(fPath);
                        }

                        var baseEntries = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
                        var updateEntries = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
                        var deltaNcaNamesToExclude = new HashSet<string>(StringComparer.OrdinalIgnoreCase);

                        if (App.Settings.Current.RemoveDeltaNca)
                        {
                            var allScanFiles = processedScanList.Concat(inputFiles).Distinct().ToList();
                            deltaNcaNamesToExclude = DetectDeltaNcasToExclude(allScanFiles);
                        }

                        var supersededFromBase = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
                        if (!string.IsNullOrEmpty(mainApp) && System.IO.File.Exists(mainApp))
                        {
                            try
                            {
                                using var bStream = new FileStream(mainApp, FileMode.Open, FileAccess.Read, FileShare.Read);
                                var bPfs = App.SwitchFormat.OpenSwitchContainerFileSystem(bStream.AsStorage(), mainApp);
                                bool isMonolith = false;
                                try { isMonolith = App.SwitchFormat.ParseNsp(mainApp).IsMonolithicHardPatch; } catch { }

                                if (!string.IsNullOrEmpty(patchApp) && System.IO.File.Exists(patchApp))
                                {
                                    var oldUpdateFiles = SmartShrinkService.DetectUpdateEntriesInFileSystem(bPfs, _keysService.CurrentKeyset, isMonolith);
                                    foreach (var f in oldUpdateFiles) supersededFromBase.Add(f);
                                }

                                if (dlcCandidates.Count > 0)
                                {
                                    var oldDlcFiles = SmartShrinkService.DetectSupersededDlcEntriesInFileSystem(bPfs, _keysService.CurrentKeyset, dlcCandidates);
                                    foreach (var f in oldDlcFiles) supersededFromBase.Add(f);
                                }
                            }
                            catch { }
                        }

                        // 1. Сканируем основные файлы сборки (Base/Patched Base + DLCs + Unlockers)
                        for (int scanIdx = 0; scanIdx < processedScanList.Count; scanIdx++)
                        {
                            string nspPath = processedScanList[scanIdx];
                            if (!System.IO.File.Exists(nspPath)) continue;
                            
                            var stream = new FileStream(nspPath, FileMode.Open, FileAccess.Read, FileShare.ReadWrite | FileShare.Delete);
                            openedStreams.Add(stream);
                            var fs = App.SwitchFormat.OpenSwitchContainerFileSystem(stream.AsStorage(), nspPath);
                            openedFs.Add(fs);

                            bool isMainGame = (scanIdx == 0);
                            bool isUpdateContainer = !isMainGame && (
                                (!string.IsNullOrEmpty(patchApp) && string.Equals(nspPath, patchApp, StringComparison.OrdinalIgnoreCase)) ||
                                nspPath.Contains("update", StringComparison.OrdinalIgnoreCase) ||
                                nspPath.Contains("patch", StringComparison.OrdinalIgnoreCase) ||
                                (nspPath.Contains("[v") && !nspPath.Contains("[v0]"))
                            );
                            
                            foreach (var entry in fs.EnumerateEntries())
                            {
                                if (entry.Type == LibHac.Fs.DirectoryEntryType.Directory) continue;
                                string name = entry.Name;
                                
                                string altNcaName = name.EndsWith(".ncz", StringComparison.OrdinalIgnoreCase)
                                    ? System.IO.Path.ChangeExtension(name, ".nca")
                                    : name;
                                if (isMainGame)
                                {
                                    if (supersededFromBase.Contains(name) || supersededFromBase.Contains(altNcaName))
                                    {
                                        App.Logger.Log($"[SmartShrink] Пропущен устаревший компонент из базы: {name}", Models.LogLevel.Info);
                                        App.RunOnUI(() => task.LogDetails += $"\n🧹 [SmartShrink] Исключен устаревший компонент из базы: {name}");
                                        continue;
                                    }
                                    baseEntries.Add(name);
                                }
                                else if (isUpdateContainer)
                                {
                                    updateEntries.Add(name);
                                }

                                if (App.Settings.Current.RemoveDeltaNca && (deltaNcaNamesToExclude.Contains(name) || deltaNcaNamesToExclude.Contains(altNcaName)))
                                {
                                    App.Logger.Log($"[Delta Cleaner] Пропущен мусорный Delta NCA: {name} (экономия места)", Models.LogLevel.Info);
                                    App.RunOnUI(() => task.LogDetails += $"\n🗑️ [Delta Cleaner] Удален мусорный Delta NCA: {name}");
                                    continue;
                                }

                                if (mergedEntries.ContainsKey(name) || !IsValidNspEntry(name)) continue;

                                var file = OpenFileSafe(fs, entry.FullPath);
                                openedFiles.Add(file);
                                mergedEntries[name] = file;
                            }
                        }

                        if (!hasMods && baseEntries.Count > 0)
                        {
                            App.Logger.Log("[Smart Delta] Активирован режим Smart Delta Patching (быстрое слияние без физической пересборки тяжелых NCA)", Models.LogLevel.Success);
                            App.RunOnUI(() => task.LogDetails += "\n⚡ [Smart Delta Patching] Скоростное прямое слияние без пересборки тяжелых данных.");
                        }

                        // 2. Сохраняем тикеты (.tik) и сертификаты (.cert) из оригинальных файлов.
                        // Если была выполнена пересборка HardPatch (hasPatchedBase == true), то Patch CNMT НЕ внедряется,
                        // так как обновление уже физически вшито в единый Program NCA пересобранной базы.
                        var extraSources = new List<string>();
                        if (!string.IsNullOrEmpty(savedUpdateFile) && File.Exists(savedUpdateFile)) extraSources.Add(savedUpdateFile);
                        if (!string.IsNullOrEmpty(savedBaseFile) && File.Exists(savedBaseFile)) extraSources.Add(savedBaseFile);

                        foreach (var extraPath in extraSources)
                        {
                            try
                            {
                                var stream = new FileStream(extraPath, FileMode.Open, FileAccess.Read, FileShare.ReadWrite | FileShare.Delete);
                                openedStreams.Add(stream);
                                var fs = App.SwitchFormat.OpenSwitchContainerFileSystem(stream.AsStorage(), extraPath);
                                openedFs.Add(fs);

                                foreach (var entry in fs.EnumerateEntries())
                                {
                                    if (entry.Type == LibHac.Fs.DirectoryEntryType.Directory) continue;
                                    string name = entry.Name;
                                    string lower = name.ToLowerInvariant();

                                    // Извлекаем тикеты (.tik), сертификаты (.cert) и Patch CNMT (.cnmt.nca)
                                    bool isTicketOrCert = lower.EndsWith(".tik") || lower.EndsWith(".cert");
                                    bool isPatchCnmt = !hasPatchedBase && lower.EndsWith(".cnmt.nca") && string.Equals(extraPath, savedUpdateFile, StringComparison.OrdinalIgnoreCase);

                                    if (isTicketOrCert || isPatchCnmt)
                                    {
                                        if (!mergedEntries.ContainsKey(name))
                                        {
                                            var file = OpenFileSafe(fs, entry.FullPath);
                                            openedFiles.Add(file);
                                            mergedEntries[name] = file;
                                            if (isTicketOrCert)
                                            {
                                                App.Logger.Log($"[LibHac] Вшит тикет/сертификат Unlocker: {name}", Models.LogLevel.Info);
                                            }
                                            else if (isPatchCnmt)
                                            {
                                                updateEntries.Add(name);
                                                App.Logger.Log($"[LibHac] Вшит Update Patch CNMT: {name}", Models.LogLevel.Info);
                                            }
                                        }
                                    }
                                }
                            }
                            catch { }
                        }

                        // Strictly order entries so Base CNMT (0), Control/Icon NCA (1), Program NCA (2) are FIRST
                        ulong baseTitleId = 0;
                        if (!string.IsNullOrEmpty(mainApp))
                        {
                            try
                            {
                                var info = App.SwitchFormat.ParseNsp(mainApp);
                                if (!string.IsNullOrEmpty(info.TitleId) && ulong.TryParse(info.TitleId, System.Globalization.NumberStyles.HexNumber, null, out ulong parsedTid))
                                {
                                    baseTitleId = parsedTid;
                                }
                            }
                            catch { }
                        }
                        if (baseTitleId == 0 && !string.IsNullOrEmpty(savedBaseFile))
                        {
                            try
                            {
                                var info = App.SwitchFormat.ParseNsp(savedBaseFile);
                                if (!string.IsNullOrEmpty(info.TitleId) && ulong.TryParse(info.TitleId, System.Globalization.NumberStyles.HexNumber, null, out ulong parsedTid))
                                {
                                    baseTitleId = parsedTid;
                                }
                            }
                            catch { }
                        }
                        if (baseTitleId == 0)
                        {
                            string combinedHint = $"{task.OutputFileName} {mainApp} {savedBaseFile} {task.GroupId} " + string.Join(" ", inputFiles);
                            var m = System.Text.RegularExpressions.Regex.Match(combinedHint, @"0100[0-9A-Fa-f]{12}");
                            if (m.Success && ulong.TryParse(m.Value, System.Globalization.NumberStyles.HexNumber, null, out ulong regexTid))
                            {
                                baseTitleId = regexTid;
                            }
                        }



                        if (App.Settings.Current.EnableDlcCompletenessCheck && baseTitleId != 0)
                        {
                            var presentDlcIds = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
                            foreach (var f in inputFiles)
                            {
                                try
                                {
                                    var fInfo = App.SwitchFormat.ParseNsp(f);
                                    if (!string.IsNullOrEmpty(fInfo.TitleId) && fInfo.ContentType == "AddOnContent")
                                    {
                                        presentDlcIds.Add(fInfo.TitleId);
                                    }
                                }
                                catch { }
                            }

                            if (presentDlcIds.Count > 0)
                            {
                                var dlcReport = App.TitleDb.CheckDlcCompleteness(baseTitleId.ToString("X16"), presentDlcIds);
                                App.RunOnUI(() =>
                                {
                                    task.LogDetails += $"\n📦 [Инспектор DLC] {dlcReport.SummaryText}";
                                    if (dlcReport.MissingDlcs.Count > 0 && dlcReport.MissingDlcs.Count <= 5)
                                    {
                                        foreach (var missing in dlcReport.MissingDlcs)
                                        {
                                            task.LogDetails += $"\n  • [0x{missing.Id:X16}] {missing.Name ?? "Неизвестное дополнение"}";
                                        }
                                    }
                                });
                            }
                        }

                        if (App.Settings?.Current?.EnableRsvCap == true && App.Settings.Current.RsvCap > 0)
                        {
                            App.RunOnUI(() => task.LogDetails += $"\n⚠️ [RSV Cap] Параметр RSV Cap ({App.Settings.Current.RsvCap}) при прямом сшивании готовых NCA не изменяет CNMT (применяется только при пересборке CNMT).");
                        }

                        // Гарантируем наличие валидных .tik и .cert для каждого раздела с RightsID != 0
                        var existingTikRightsIds = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
                        var existingCertRightsIds = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
                        foreach (var name in mergedEntries.Keys)
                        {
                            string lower = name.ToLowerInvariant();
                            if (lower.EndsWith(".tik"))
                            {
                                string baseName = lower.Substring(0, Math.Min(32, lower.Length - 4));
                                existingTikRightsIds.Add(baseName);
                            }
                            else if (lower.EndsWith(".cert"))
                            {
                                string baseName = lower.Substring(0, Math.Min(32, lower.Length - 5));
                                existingCertRightsIds.Add(baseName);
                            }
                        }

                        var pendingTicketsToAdd = new Dictionary<string, byte[]>(StringComparer.OrdinalIgnoreCase);
                        var pendingCertsToAdd = new Dictionary<string, byte[]>(StringComparer.OrdinalIgnoreCase);

                        foreach (var kvp in mergedEntries.ToList())
                        {
                            string name = kvp.Key;
                            string lower = name.ToLowerInvariant();
                            if (lower.EndsWith(".nca") || lower.EndsWith(".ncz"))
                            {
                                Core.NSZ.StormNczStorage? nczStorageTemp = null;
                                try
                                {
                                    LibHac.Fs.IStorage st = kvp.Value.AsStorage();
                                    if (lower.EndsWith(".ncz"))
                                    {
                                        try
                                        {
                                            nczStorageTemp = new Core.NSZ.StormNczStorage(st, null, null, _keysService.CurrentKeyset);
                                            st = nczStorageTemp;
                                        }
                                        catch { }
                                    }
                                    var nca = new LibHac.Tools.FsSystem.NcaUtils.Nca(_keysService.CurrentKeyset, st);
                                    if (nca.Header.HasRightsId)
                                    {
                                        byte[] rIdBytes = nca.Header.RightsId.ToArray();
                                        if (rIdBytes.Any(b => b != 0))
                                        {
                                            string rIdHex = Convert.ToHexString(rIdBytes).ToLowerInvariant();
                                            if (!existingTikRightsIds.Contains(rIdHex) && !pendingTicketsToAdd.ContainsKey($"{rIdHex}.tik"))
                                            {
                                                int kGen = nca.Header.KeyGeneration;
                                                byte[]? titleKey = null;
                                                bool isAlreadyEncrypted = false;

                                                // 1. Сначала проверяем TitleKeysCache (содержит расшифрованные ключи)
                                                lock (Core.NSZ.StormNczCompressor.TitleKeysCache)
                                                {
                                                    if (Core.NSZ.StormNczCompressor.TitleKeysCache.TryGetValue(rIdHex, out var cachedDecKey))
                                                    {
                                                        titleKey = cachedDecKey;
                                                        isAlreadyEncrypted = false;
                                                    }
                                                }

                                                // 2. Если нет в TitleKeysCache, проверяем ExternalKeySet (содержит зашифрованный TitleKeyBlock)
                                                if (titleKey == null && _keysService.CurrentKeyset != null)
                                                {
                                                    var rIdObj = new LibHac.Fs.RightsId(rIdBytes);
                                                    if (KeysService.TryGetExternalKey(_keysService.CurrentKeyset, rIdObj, out var aKey))
                                                    {
                                                        titleKey = aKey.Value.ToArray();
                                                        isAlreadyEncrypted = true;
                                                    }
                                                }

                                                if (titleKey != null && _keysService.CurrentKeyset != null)
                                                {
                                                    var tikBytes = BuildValidCommonTicketBytes(rIdBytes, kGen, titleKey, _keysService.CurrentKeyset, isAlreadyEncrypted);
                                                    if (tikBytes != null)
                                                    {
                                                        pendingTicketsToAdd[$"{rIdHex}.tik"] = tikBytes;
                                                        existingTikRightsIds.Add(rIdHex);
                                                    }
                                                }
                                            }

                                            if (!existingCertRightsIds.Contains(rIdHex) && !pendingCertsToAdd.ContainsKey($"{rIdHex}.cert"))
                                            {
                                                pendingCertsToAdd[$"{rIdHex}.cert"] = BuildValidCertBytes();
                                                existingCertRightsIds.Add(rIdHex);
                                            }
                                        }
                                    }
                                }
                                catch { }
                                finally
                                {
                                    nczStorageTemp?.Dispose();
                                }
                            }
                        }

                        foreach (var kvp in pendingTicketsToAdd)
                        {
                            string tPath = System.IO.Path.Combine(outFolder, kvp.Key);
                            File.WriteAllBytes(tPath, kvp.Value);
                            var tStream = new FileStream(tPath, FileMode.Open, FileAccess.Read, FileShare.ReadWrite | FileShare.Delete);
                            openedStreams.Add(tStream);
                            var sFile = new LibHac.FsSystem.StorageFile(tStream.AsStorage(), LibHac.Fs.OpenMode.Read);
                            openedFiles.Add(sFile);
                            mergedEntries[kvp.Key] = sFile;
                            App.Logger.Log($"[LibHac] Автоматически синтезирован тикет: {kvp.Key}", Models.LogLevel.Info);
                        }

                        foreach (var kvp in pendingCertsToAdd)
                        {
                            string cPath = System.IO.Path.Combine(outFolder, kvp.Key);
                            File.WriteAllBytes(cPath, kvp.Value);
                            var cStream = new FileStream(cPath, FileMode.Open, FileAccess.Read, FileShare.ReadWrite | FileShare.Delete);
                            openedStreams.Add(cStream);
                            var sFile = new LibHac.FsSystem.StorageFile(cStream.AsStorage(), LibHac.Fs.OpenMode.Read);
                            openedFiles.Add(sFile);
                            mergedEntries[kvp.Key] = sFile;
                            App.Logger.Log($"[LibHac] Автоматически синтезирован сертификат: {kvp.Key}", Models.LogLevel.Info);
                        }

                        var orderedEntries = mergedEntries
                            .OrderBy(kvp => GetNcaPriority(kvp.Value, kvp.Key, baseTitleId, baseEntries, updateEntries))
                            .ThenBy(kvp => kvp.Key, StringComparer.OrdinalIgnoreCase);

                        foreach (var kvp in orderedEntries)
                        {
                            pfsBuilder.AddFile(kvp.Key, new LibHac.FsSystem.StorageFile(new StormSwitchBox.Services.SafeStorageWrapper(kvp.Value.AsStorage()), LibHac.Fs.OpenMode.Read));
                        }

                        string outputNspPath = System.IO.Path.Combine(outFolder, $"multi_out_{Guid.NewGuid().ToString("N").Substring(0, 8)}.nsp");

                        using (var builtPfs = pfsBuilder.Build(PartitionFileSystemType.Standard))
                        {
                            builtPfs.GetSize(out long totalPfsSize).ThrowIfFailure();
                            
                            FileStream destStream;
                            try
                            {
                                var fsOptions = new FileStreamOptions
                                {
                                    Mode = FileMode.Create,
                                    Access = FileAccess.Write,
                                    Share = FileShare.None,
                                    BufferSize = 8 * 1024 * 1024,
                                    Options = FileOptions.SequentialScan
                                };
                                destStream = new FileStream(outputNspPath, fsOptions);
                            }
                            catch
                            {
                                destStream = new FileStream(outputNspPath, FileMode.Create, FileAccess.Write, FileShare.None, 4 * 1024 * 1024);
                            }

                            using (destStream)
                            {
                                long remaining = totalPfsSize;
                                long offset = 0;
                                int chunkSize = 8 * 1024 * 1024;
                                byte[] rentedBuffer = System.Buffers.ArrayPool<byte>.Shared.Rent(chunkSize);
                                var sw = System.Diagnostics.Stopwatch.StartNew();

                                try
                                {
                                    while (remaining > 0)
                                    {
                                        cancellationToken.ThrowIfCancellationRequested();
                                        int toRead = (int)Math.Min(chunkSize, remaining);
                                        builtPfs.Read(offset, rentedBuffer.AsSpan(0, toRead)).ThrowIfFailure();
                                        destStream.Write(rentedBuffer, 0, toRead);
                                        offset += toRead;
                                        remaining -= toRead;

                                        if (sw.ElapsedMilliseconds > 350 || remaining == 0)
                                        {
                                            sw.Restart();
                                            double pct = (double)offset / totalPfsSize * 100.0;
                                            App.RunOnUI(() => task.Progress = Math.Min(99.9, pct));
                                        }
                                    }
                                }
                                finally
                                {
                                    System.Buffers.ArrayPool<byte>.Shared.Return(rentedBuffer);
                                }
                            }
                        }

                        if (isTargetXci)
                        {
                            App.RunOnUI(() => task.LogDetails += "\n🔄 [Конвертация] Сборка XCI из Multi-NSP (4nxci)...");
                            await App.SwitchFormat.ConvertContainerAsync(task, outputNspPath, outFolder, "XCI", cancellationToken);
                            try { if (File.Exists(outputNspPath)) File.Delete(outputNspPath); } catch { }
                        }

                        buildDone = true;
                    }
                    finally
                    {
                        foreach (var f in openedFiles) { try { f.Dispose(); } catch { } }
                        foreach (var s in openedStreams) { try { s.Dispose(); } catch { } }
                    }
                }
                catch (Exception ex)
                {
                    throw new Exception($"Не удалось собрать мультиконтент: {ex.Message}");
                }

                if (!buildDone)
                {
                    throw new Exception("Не удалось создать мультиконтент - сшивание завершилось без результата.");
                }

                // Search for the actual content file (.nsp/.xci), skipping metadata like .cnmt.xml
                string[] contentExtensions = new[] { ".nsp", ".xci", ".nsz", ".xcz" };
                string? generatedFile = Directory.GetFiles(outFolder)
                    .Where(f => contentExtensions.Any(ext => f.EndsWith(ext, StringComparison.OrdinalIgnoreCase)))
                    .OrderByDescending(f => new System.IO.FileInfo(f).Length)
                    .FirstOrDefault();

                if (!task.KeepExactOutputFileName)
                {
                    string formattedPath = FormatOutputFileName(outPath, inputFiles);
                    if (!string.IsNullOrEmpty(formattedPath) && !formattedPath.Equals(outPath, StringComparison.OrdinalIgnoreCase))
                    {
                        if (intermediatePath.Equals(outPath, StringComparison.OrdinalIgnoreCase))
                            intermediatePath = formattedPath;
                        outPath = formattedPath;
                    }
                }

                if (System.IO.File.Exists(generatedFile) && !generatedFile.Equals(intermediatePath, StringComparison.OrdinalIgnoreCase))
                {
                    intermediatePath = await SafeFileOperations.SafeMoveOrReplaceFileAsync(generatedFile, intermediatePath, task, cancellationToken);
                    if (!isCompressedFormat)
                    {
                        outPath = intermediatePath;
                    }
                }

                // Применяем кастомные метаданные / иконку, если они заданы пользователем (и еще не применены в HardPatch)
                if (task.CustomMetadata != null && !hasPatchedBase && System.IO.File.Exists(intermediatePath) && intermediatePath.EndsWith(".nsp", StringComparison.OrdinalIgnoreCase))
                {
                    await App.ControlEditor.ApplyCustomMetadataAsync(task.CustomMetadata, intermediatePath, task, cancellationToken);
                }

                // 5. Zstandard Сжатие (NSZ/XCZ), если необходимо
                if (isCompressedFormat)
                {
                    App.RunOnUI(() =>
                    {
                        task.LogDetails += $"\n🟡 [Сжатие] Zstandard в формат {(isDualFormat ? (isTargetXci ? "XCZ" : "NSZ") : task.TargetFormat)}...";
                        App.RunOnUI(() => { task.Status = "Сжатие..."; });
                    });
                    
                    await App.NszCompression.CompressToNszAsync(task, intermediatePath, targetDir, cancellationToken);
                    
                    string expectedNsz = System.IO.Path.ChangeExtension(intermediatePath, compressedExt);
                    if (!System.IO.File.Exists(expectedNsz))
                    {
                        string altNsz = System.IO.Path.Combine(targetDir, System.IO.Path.GetFileNameWithoutExtension(intermediatePath) + compressedExt);
                        if (System.IO.File.Exists(altNsz)) expectedNsz = altNsz;
                    }
                    
                    compressionSuccess = false;
                    if (System.IO.File.Exists(expectedNsz) && new FileInfo(expectedNsz).Length > 0)
                    {
                        if (!expectedNsz.Equals(finalCompressedPath, StringComparison.OrdinalIgnoreCase))
                        {
                            finalCompressedPath = await SafeFileOperations.SafeMoveOrReplaceFileAsync(expectedNsz, finalCompressedPath, task, cancellationToken);
                        }
                        compressionSuccess = true;
                    }
                    
                    if (compressionSuccess)
                    {
                        if (!keepUncompressed)
                        {
                            SafeFileOperations.SafeDeleteFile(intermediatePath);
                        }
                    }
                    else
                    {
                        App.RunOnUI(() => task.LogDetails += "\n⚠️ [Внимание] Сжатие не удалось. Сохранен исходный образ.");
                    }
                }
                else if (isTargetNup)
                {
                    await ConvertIntermediateToNupAsync(task, intermediatePath, finalNupPath, cancellationToken);
                    SafeFileOperations.SafeDeleteFile(intermediatePath);
                }

                string finalMainPath = isTargetNup
                    ? finalNupPath
                    : (keepUncompressed ? intermediatePath : (compressionSuccess ? finalCompressedPath : intermediatePath));
                long b3Uncomp = 0, b3Comp = 0, b3Out = 0;
                string b3TargetSize = "-";
                string b3Diff = "-";
                string b3CompLevel = ProcessingTask.ComputeDefaultCompressionLevel(task.TargetFormat, task.IsSwitch2Task);

                if (isDualFormat && compressionSuccess && System.IO.File.Exists(intermediatePath) && System.IO.File.Exists(finalCompressedPath))
                {
                    b3Uncomp = new FileInfo(intermediatePath).Length;
                    b3Comp = new FileInfo(finalCompressedPath).Length;
                    b3TargetSize = $"{Models.ProcessingTask.FormatSize(b3Uncomp)} + {Models.ProcessingTask.FormatSize(b3Comp)}";
                    if (task.SourceSizeBytes > 0 && b3Comp > 0)
                    {
                        long diff = task.SourceSizeBytes - b3Comp;
                        double percent = (double)diff / task.SourceSizeBytes * 100.0;
                        b3Diff = $"{(diff > 0 ? "-" : "+")}{Models.ProcessingTask.FormatSize(Math.Abs(diff))} ({Math.Abs(percent):F1}%)";
                    }
                }
                else if (System.IO.File.Exists(finalMainPath))
                {
                    b3Out = new System.IO.FileInfo(finalMainPath).Length;
                    b3TargetSize = Models.ProcessingTask.FormatSize(b3Out);
                    if (task.SourceSizeBytes > 0 && b3Out > 0)
                    {
                        long diff = task.SourceSizeBytes - b3Out;
                        double percent = (double)diff / task.SourceSizeBytes * 100.0;
                        b3Diff = $"{(diff > 0 ? "-" : "+")}{Models.ProcessingTask.FormatSize(Math.Abs(diff))} ({Math.Abs(percent):F1}%)";
                    }
                }

                App.RunOnUI(() =>
                {
                    task.EnsureSourceMetricsPopulated();
                    task.TargetSize = b3TargetSize;
                    task.SizeDifference = b3Diff;
                    task.CompressionLevel = b3CompLevel;
                    task.Progress = 100;
                    task.Status = "Успешно";
                    task.IsRunning = false;
                    if (isDualFormat && compressionSuccess && b3Uncomp > 0 && b3Comp > 0)
                    {
                        task.LogDetails += $"\n📦 [Форматы] Успешно созданы оба файла:\n  • {System.IO.Path.GetFileName(intermediatePath)} ({Models.ProcessingTask.FormatSize(b3Uncomp)})\n  • {System.IO.Path.GetFileName(finalCompressedPath)} ({Models.ProcessingTask.FormatSize(b3Comp)})";
                    }
                    else if (b3Out > 0)
                    {
                        task.LogDetails += $"\n✅ [Готово] Сохранен: {System.IO.Path.GetFileName(finalMainPath)}";
                    }
                    StormSwitchBox.Services.HistoryService.AddToHistory(task);
                });

                DeployCheatsIfPresent(titleIdStr, inputFiles, finalMainPath);
                App.Logger.Log($"Мульти-контент успешно создан: {System.IO.Path.GetFileName(finalMainPath)}", LogLevel.Success);
            }
            catch (OperationCanceledException)
            {
                App.RunOnUI(() => { task.Status = "Отменен"; task.IsRunning = false; StormSwitchBox.Services.HistoryService.AddToHistory(task); });
            }
            catch (Exception ex)
            {
                string errText = !string.IsNullOrWhiteSpace(ex.Message) ? ex.Message : ex.GetType().Name;
                if (ex.InnerException != null && !string.IsNullOrWhiteSpace(ex.InnerException.Message))
                {
                    errText += $" ({ex.InnerException.Message})";
                }
                App.RunOnUI(() => { task.Status = "Ошибка"; task.IsRunning = false; task.LogDetails += $"\n🔴 [Ошибка] {errText}"; StormSwitchBox.Services.HistoryService.AddToHistory(task); });
                string operationName = task.Operation == "Update" ? "обновления" : "сборки мульти-контента";
                App.Logger.Log($"Ошибка {operationName}: {ex.ToString()}", LogLevel.Error);
            }
            finally
            {
                TempCleanupService.ForceDeleteDirectory(tempDecompDir);
                
                // Не удаляем intermediatePath, если сжатие прошло успешно (сохраняем оба файла: и NSP/XCI, и NSZ/XCZ)
                if (!(isCompressedFormat && compressionSuccess) && intermediatePath != outPath && !string.IsNullOrEmpty(intermediatePath) && System.IO.File.Exists(intermediatePath))
                {
                    TempCleanupService.ForceDeleteFile(intermediatePath);
                }
            }
        }
        private static async Task ConvertIntermediateToNupAsync(ProcessingTask task, string intermediateNspPath, string finalNupPath, CancellationToken cancellationToken)
        {
            if (string.IsNullOrWhiteSpace(intermediateNspPath) || !File.Exists(intermediateNspPath))
                throw new FileNotFoundException($"Промежуточный NSP для упаковки в NUP не найден: {intermediateNspPath}");

            App.RunOnUI(() =>
            {
                task.Status = "Сборка NUP...";
                task.LogDetails += $"\n📦 [NUP v1.0] Конвертация собранного контейнера в {System.IO.Path.GetFileName(finalNupPath)}...";
            });

            var nupProg = new Progress<(double pct, string status)>(p => App.RunOnUI(() =>
            {
                task.Progress = Math.Clamp(60 + (p.pct * 0.38), 60, 99);
                if (!string.IsNullOrWhiteSpace(p.status))
                    task.Status = p.status;
            }));

            int zstdLevel = Math.Clamp(task.IsSwitch2Task ? App.Settings.Current.Switch2CompressionLevel : App.Settings.Current.CompressionLevel, 1, 22);
            await NupContainerService.ConvertContainerToNupAsync(intermediateNspPath, finalNupPath, zstdLevel, nupProg, cancellationToken);

            if (!File.Exists(finalNupPath) || new FileInfo(finalNupPath).Length <= 0)
                throw new InvalidOperationException($"Целевой файл NUP не создан: {finalNupPath}");
        }

        [System.Runtime.InteropServices.DllImport("kernel32.dll", SetLastError = true, CharSet = System.Runtime.InteropServices.CharSet.Auto)]
        static extern bool CreateHardLink(string lpFileName, string lpExistingFileName, IntPtr lpSecurityAttributes);

        private string PrepareSafeFileForTemp(string sourcePath, string tempDir)
        {
            if (Directory.Exists(sourcePath)) return sourcePath;

            // Если это уже контейнер Switch и его путь безопасный (< 240 символов) - используем напрямую без копирования
            if ((sourcePath.EndsWith(".nsp", StringComparison.OrdinalIgnoreCase) ||
                 sourcePath.EndsWith(".nsz", StringComparison.OrdinalIgnoreCase) ||
                 sourcePath.EndsWith(".xci", StringComparison.OrdinalIgnoreCase) ||
                 sourcePath.EndsWith(".xcz", StringComparison.OrdinalIgnoreCase)) &&
                sourcePath.Length < 240 && File.Exists(sourcePath))
            {
                return sourcePath;
            }

            string origName = System.IO.Path.GetFileName(sourcePath);
            string safeName = NszCompressionService.SanitizeFileName(origName);

            // Защита от слишком длинных имен файлов (> 80 символов)
            if (safeName.Length > 80)
            {
                string ext = System.IO.Path.GetExtension(safeName);
                var matchTid = System.Text.RegularExpressions.Regex.Match(safeName, @"\[[0-9A-Fa-f]{16}\]");
                string tidPart = matchTid.Success ? "_" + matchTid.Value : "";
                string prefix = safeName.Substring(0, Math.Min(30, safeName.Length));
                safeName = $"{prefix}{tidPart}_{Guid.NewGuid().ToString("N").Substring(0, 4)}{ext}";
            }

            string destPath = System.IO.Path.Combine(tempDir, safeName);
            if (sourcePath.Equals(destPath, StringComparison.OrdinalIgnoreCase)) return sourcePath;

            if (!File.Exists(destPath))
            {
                try
                {
                    // Пробуем создать быстрый хардлинк
                    if (CreateHardLink(destPath, sourcePath, IntPtr.Zero))
                    {
                        return destPath;
                    }

                    // Если файл небольшой (< 300 МБ) - копируем в быстрый STORM_TMP
                    var fi = new FileInfo(sourcePath);
                    if (fi.Length < 300L * 1024 * 1024)
                    {
                        File.Copy(sourcePath, destPath, true);
                    }
                    else
                    {
                        return sourcePath;
                    }
                }
                catch
                {
                    return sourcePath;
                }
            }
            return destPath;
        }



        private static IFile OpenFileSafe(IFileSystem fsToOpen, string pth)
        {
            using var fRef = new UniqueRef<IFile>();
            using var path = new LibHac.Fs.Path();
            path.Initialize(new U8Span(System.Text.Encoding.UTF8.GetBytes(pth))).ThrowIfFailure();
            fsToOpen.OpenFile(ref fRef.Ref, in path, OpenMode.Read).ThrowIfFailure();
            return fRef.Release();
        }
        private static LibHac.Fs.Fsa.IFile OpenFileSafe(PartitionFileSystem fs, string fullPath)
        {
            using var path = new LibHac.Fs.Path();
            path.Initialize(new LibHac.Common.U8Span(System.Text.Encoding.UTF8.GetBytes(fullPath))).ThrowIfFailure();
            using var fileRef = new LibHac.Common.UniqueRef<LibHac.Fs.Fsa.IFile>();
            fs.OpenFile(ref fileRef.Ref, in path, LibHac.Fs.OpenMode.Read).ThrowIfFailure();
            return fileRef.Release();
        }

        private static bool IsValidNspEntry(string name)
        {
            // Valid NSP entries: .nca, .ncz, .tik, .cert
            string ext = System.IO.Path.GetExtension(name).ToLowerInvariant();
            return ext == ".nca" || ext == ".ncz" || ext == ".tik" || ext == ".cert";
        }

        public static string FormatOutputFileName(string originalOutPath, List<string> allInputFiles)
        {
            string targetDir = System.IO.Path.GetDirectoryName(originalOutPath) ?? "";
            string origFileName = System.IO.Path.GetFileNameWithoutExtension(originalOutPath);
            string rawExt = System.IO.Path.GetExtension(originalOutPath).ToLowerInvariant().Trim();
            string ext = ".nsp";
            if (rawExt.Contains("xcz")) ext = ".xcz";
            else if (rawExt.Contains("xci")) ext = ".xci";
            else if (rawExt.Contains("nsz")) ext = ".nsz";
            else if (rawExt.Contains("cia")) ext = ".cia";
            else if (rawExt.Contains("3ds")) ext = ".3ds";
            else if (rawExt.Contains("nsp")) ext = ".nsp";
            else if (!string.IsNullOrEmpty(rawExt)) ext = rawExt;

            origFileName = System.Text.RegularExpressions.Regex.Replace(origFileName, @"\s*\+\s*(?:nsz|nsp|xcz|xci|cia|3ds)$", "", System.Text.RegularExpressions.RegexOptions.IgnoreCase).Trim();

            string titleId = "";
            string patchVer = "";
            int gameCount = 0;
            int updateCount = 0;
            int dlcCount = 0;
            int modCount = 0;

            foreach (var f in allInputFiles)
            {
                if (System.IO.Directory.Exists(f))
                {
                    string dirName = System.IO.Path.GetFileName(f).ToLowerInvariant();
                    if (dirName == "romfs" || dirName == "exefs" || dirName == "exefs_patches" || dirName == "cheats" || dirName == "atmosphere" ||
                        f.Contains("romfs", StringComparison.OrdinalIgnoreCase) || 
                        f.Contains("exefs", StringComparison.OrdinalIgnoreCase) ||
                        f.Contains("exefs_patches", StringComparison.OrdinalIgnoreCase) ||
                        f.Contains("cheat", StringComparison.OrdinalIgnoreCase) ||
                        f.Contains("чит", StringComparison.OrdinalIgnoreCase) ||
                        f.Contains("mod", StringComparison.OrdinalIgnoreCase) ||
                        f.Contains("мод", StringComparison.OrdinalIgnoreCase))
                    {
                        modCount = 1;
                    }
                    continue;
                }

                string fname = System.IO.Path.GetFileName(f);
                string tid = "";
                var matchTid = System.Text.RegularExpressions.Regex.Match(fname, @"\[([0-9A-Fa-f]{16})\]");
                if (matchTid.Success) tid = matchTid.Groups[1].Value.ToUpperInvariant();

                bool isModFile = fname.Contains("MOD", StringComparison.OrdinalIgnoreCase) ||
                                 fname.Contains("РУС", StringComparison.OrdinalIgnoreCase) ||
                                 fname.Contains("RUS", StringComparison.OrdinalIgnoreCase) ||
                                 fname.Contains("cheat", StringComparison.OrdinalIgnoreCase) ||
                                 fname.Contains("чит", StringComparison.OrdinalIgnoreCase) ||
                                 fname.Contains("romfs", StringComparison.OrdinalIgnoreCase) ||
                                 fname.Contains("exefs", StringComparison.OrdinalIgnoreCase);

                bool isAddOnContentTid = !string.IsNullOrEmpty(tid) && tid.Length == 16 &&
                                         (tid.StartsWith("01", StringComparison.OrdinalIgnoreCase) || tid.StartsWith("04", StringComparison.OrdinalIgnoreCase)) &&
                                         !tid.EndsWith("000", StringComparison.OrdinalIgnoreCase) &&
                                         !tid.EndsWith("800", StringComparison.OrdinalIgnoreCase);
                bool isStandalone = !isAddOnContentTid && RuTrackerModService.IsStandaloneBonusFile(fname);

                bool isDlc = isAddOnContentTid || (!isStandalone && (fname.Contains("DLC", StringComparison.OrdinalIgnoreCase) ||
                             fname.Contains("AddOn", StringComparison.OrdinalIgnoreCase)));

                bool isPatch = !isModFile && !isStandalone && !isDlc && ((!string.IsNullOrEmpty(tid) && tid.Length == 16 && tid.EndsWith("800", StringComparison.OrdinalIgnoreCase)) ||
                               fname.Contains("Update", StringComparison.OrdinalIgnoreCase) ||
                               fname.Contains("Patch", StringComparison.OrdinalIgnoreCase) ||
                               (fname.Contains("[v", StringComparison.OrdinalIgnoreCase) && !fname.Contains("[v0]", StringComparison.OrdinalIgnoreCase)));

                bool isBase = !isStandalone && !isDlc && !isPatch && ((!string.IsNullOrEmpty(tid) && tid.Length == 16 && tid.EndsWith("000", StringComparison.OrdinalIgnoreCase)) ||
                              fname.Contains("[v0]", StringComparison.OrdinalIgnoreCase) || fname.EndsWith("v0.nsp", StringComparison.OrdinalIgnoreCase) ||
                              fname.Contains("patched_base", StringComparison.OrdinalIgnoreCase));

                if (!isDlc && !isPatch && !isBase && !isModFile && System.IO.File.Exists(f))
                {
                    try
                    {
                        var fInfo = App.SwitchFormat.ParseNsp(f);
                        string fTid = (fInfo.TitleId ?? "").Trim().ToUpperInvariant();
                        if (string.IsNullOrEmpty(tid) && !string.IsNullOrEmpty(fTid)) tid = fTid;
                        if (fInfo.ContentType == "AddOnContent") isDlc = true;
                        else if (fInfo.ContentType == "Patch")
                        {
                            isPatch = true;
                            if (string.IsNullOrEmpty(patchVer) && !string.IsNullOrEmpty(fInfo.Version))
                                patchVer = fInfo.Version.Trim();
                        }
                        else if (fInfo.ContentType == "Application") isBase = true;
                    }
                    catch { }
                }

                if (isModFile)
                {
                    modCount = 1;
                }

                if (isDlc)
                {
                    dlcCount++;
                }
                else if (isPatch)
                {
                    updateCount++;
                    var matchVer = System.Text.RegularExpressions.Regex.Match(fname, @"\[v(\d+)\]", System.Text.RegularExpressions.RegexOptions.IgnoreCase);
                    if (matchVer.Success && string.IsNullOrEmpty(patchVer))
                    {
                        patchVer = matchVer.Groups[1].Value;
                    }
                    if (string.IsNullOrEmpty(titleId) && !string.IsNullOrEmpty(tid) && tid.Length == 16 && tid.EndsWith("800"))
                    {
                        titleId = RuTrackerModService.NormalizeSwitchBaseApplicationTitleId(tid);
                    }
                }
                else if (isBase)
                {
                    gameCount++;
                    if (!string.IsNullOrEmpty(tid) && tid.EndsWith("000")) titleId = tid;
                    else if (string.IsNullOrEmpty(titleId) && !string.IsNullOrEmpty(tid)) titleId = tid;
                }
            }

            if (string.IsNullOrEmpty(titleId) || string.IsNullOrEmpty(patchVer))
            {
                try
                {
                    foreach (var f in allInputFiles)
                    {
                        if (System.IO.Directory.Exists(f)) continue;
                        var info = App.SwitchFormat.ParseNsp(f);
                        if (string.IsNullOrEmpty(titleId) && info.ContentType == "Application" && !string.IsNullOrEmpty(info.TitleId))
                            titleId = info.TitleId.Trim().ToUpperInvariant();
                        if (string.IsNullOrEmpty(patchVer) && info.ContentType == "Patch" && !string.IsNullOrEmpty(info.Version))
                            patchVer = info.Version.Trim();
                    }
                }
                catch { }
            }

            if (gameCount == 0) gameCount = 1;

            string baseGameTitle = origFileName;

            // Проверяем, содержит ли оригинальное имя файла уже TitleID и/или версию
            // Если пользователь указал их в своём формате (например, в круглых скобках),
            // не нужно удалять и добавлять заново в квадратных скобках
            bool origHasTitleId = !string.IsNullOrEmpty(titleId) &&
                origFileName.Contains(titleId, StringComparison.OrdinalIgnoreCase);
            bool origHasPatchVer = !string.IsNullOrEmpty(patchVer) &&
                (origFileName.Contains($"v{patchVer}", StringComparison.OrdinalIgnoreCase) ||
                 origFileName.Contains(patchVer, StringComparison.OrdinalIgnoreCase));

            // Удаляем любой существующий тег содержимого (1G+1U+4D), (1G+1U+4D+1M), (1G+1U+1M), (1G+5D) и т.д. - он всегда пересчитывается заново
            baseGameTitle = System.Text.RegularExpressions.Regex.Replace(baseGameTitle, @"\s*\(\d+[A-Za-z](?:\+\d+[A-Za-z])*\)", "", System.Text.RegularExpressions.RegexOptions.IgnoreCase);

            // Удаляем квадратные теги [TitleID] и [vXXX] ТОЛЬКО если их нет в оригинале
            // (т.е. они были добавлены автоматически ранее, а не пользователем)
            if (!origHasTitleId)
            {
                baseGameTitle = System.Text.RegularExpressions.Regex.Replace(baseGameTitle, @"\s*\[[0-9A-Fa-f]{16}\]", "", System.Text.RegularExpressions.RegexOptions.IgnoreCase);
            }
            if (!origHasPatchVer)
            {
                baseGameTitle = System.Text.RegularExpressions.Regex.Replace(baseGameTitle, @"\s*\[v\d+\]", "", System.Text.RegularExpressions.RegexOptions.IgnoreCase);
            }

            // Не удаляем пользовательские круглые скобки с информацией о версии (1.0.9 - 458752 - TitleID)
            // Удаляем только если TitleID НЕ был в оригинале (значит это автоматический тег)
            if (!origHasTitleId)
            {
                baseGameTitle = System.Text.RegularExpressions.Regex.Replace(baseGameTitle, @"\s*\([^)]*\d{16}[^)]*\)", "", System.Text.RegularExpressions.RegexOptions.IgnoreCase);
            }

            if (baseGameTitle.EndsWith("_Multi", StringComparison.OrdinalIgnoreCase))
                baseGameTitle = baseGameTitle.Substring(0, baseGameTitle.Length - 6);
            if (baseGameTitle.EndsWith("_Update", StringComparison.OrdinalIgnoreCase))
                baseGameTitle = baseGameTitle.Substring(0, baseGameTitle.Length - 7);

            var sb = new System.Text.StringBuilder();
            sb.Append(baseGameTitle.Trim());

            // Добавляем TitleID и версию ТОЛЬКО если их нет в оригинальном имени
            if (!origHasTitleId && !string.IsNullOrEmpty(titleId))
            {
                sb.Append($" [{titleId}]");
            }

            if (!origHasPatchVer && !string.IsNullOrEmpty(patchVer))
            {
                sb.Append(patchVer.StartsWith("v", StringComparison.OrdinalIgnoreCase) ? $" [{patchVer}]" : $" [v{patchVer}]");
            }

            var parts = new List<string>();
            if (gameCount > 0) parts.Add($"{gameCount}G");
            if (updateCount > 0) parts.Add($"{updateCount}U");
            if (dlcCount > 0) parts.Add($"{dlcCount}D");
            if (modCount > 0) parts.Add($"{modCount}M");

            if (parts.Count > 0)
            {
                sb.Append($" ({string.Join("+", parts)})");
            }

            sb.Append(ext);
            string newFileName = NszCompressionService.SanitizeFinalOutputFileName(sb.ToString());
            return System.IO.Path.Combine(targetDir, newFileName);
        }

        private static byte[]? BuildValidCommonTicketBytes(byte[] rightsIdBytes, int masterKeyGen, byte[] titleKey, LibHac.Common.Keys.KeySet keyset, bool isAlreadyEncrypted = false)
        {
            if (rightsIdBytes == null || rightsIdBytes.Length < 16 || titleKey == null || titleKey.Length < 16) return null;

            byte[] encryptedTitleKey;
            if (isAlreadyEncrypted)
            {
                encryptedTitleKey = new byte[16];
                Array.Copy(titleKey, 0, encryptedTitleKey, 0, 16);
            }
            else
            {
                int masterKeyRev = Math.Max(0, masterKeyGen - 1);
                byte[]? titleKek = null;
                if (keyset != null)
                {
                    if (keyset.TitleKeks != null && masterKeyRev < keyset.TitleKeks.Length && keyset.TitleKeks[masterKeyRev].DataRo.Length >= 16)
                    {
                        var tkCandidate = keyset.TitleKeks[masterKeyRev].DataRo.ToArray();
                        if (tkCandidate != null && tkCandidate.Length == 16 && (tkCandidate[0] != 0 || tkCandidate[1] != 0))
                        {
                            titleKek = tkCandidate;
                        }
                    }
                    if (titleKek == null && keyset.MasterKeys != null && masterKeyRev < keyset.MasterKeys.Length && keyset.MasterKeys[masterKeyRev].DataRo.Length >= 16)
                    {
                        byte[] mKey = keyset.MasterKeys[masterKeyRev].DataRo.ToArray();
                        if (mKey != null && mKey.Length == 16 && (mKey[0] != 0 || mKey[1] != 0))
                        {
                            byte[] titleKekSource = Convert.FromHexString("1EDC7B3B60E6B4D878B81715985E629B");
                            using var aesKek = System.Security.Cryptography.Aes.Create();
                            aesKek.Mode = System.Security.Cryptography.CipherMode.ECB;
                            aesKek.Padding = System.Security.Cryptography.PaddingMode.None;
                            aesKek.Key = mKey;
                            using var decKek = aesKek.CreateDecryptor();
                            titleKek = decKek.TransformFinalBlock(titleKekSource, 0, 16);
                        }
                    }
                }
                if (titleKek == null || titleKek.Length < 16) return null;

                using (var aes = System.Security.Cryptography.Aes.Create())
                {
                    aes.Mode = System.Security.Cryptography.CipherMode.ECB;
                    aes.Padding = System.Security.Cryptography.PaddingMode.None;
                    aes.Key = titleKek;
                    using var enc = aes.CreateEncryptor();
                    encryptedTitleKey = enc.TransformFinalBlock(titleKey, 0, 16);
                }
            }

            byte[] tik = new byte[0x2C0]; // 704 bytes
            tik[0] = 0x04;
            tik[1] = 0x00;
            tik[2] = 0x01;
            tik[3] = 0x00;
            byte[] issuer = System.Text.Encoding.ASCII.GetBytes("Root-CA00000003-XS00000020");
            Array.Copy(issuer, 0, tik, 0x140, Math.Min(issuer.Length, 64));
            Array.Copy(encryptedTitleKey, 0, tik, 0x180, 16);
            tik[0x280] = 0x02;
            tik[0x281] = 0x00;
            tik[0x285] = (byte)(masterKeyGen & 0xFF);
            tik[0x286] = 0x00; // PropertyMask
            Array.Copy(rightsIdBytes, 0, tik, 0x2A0, 16);
            return tik;
        }

        private static byte[] BuildValidCertBytes()
        {
            byte[] cert = new byte[0x700]; // 1792 bytes
            cert[0] = 0x03;
            cert[1] = 0x00;
            cert[2] = 0x01;
            cert[3] = 0x00;
            byte[] issuer = System.Text.Encoding.ASCII.GetBytes("Root-CA00000003-XS00000020");
            Array.Copy(issuer, 0, cert, 0x140, Math.Min(issuer.Length, 64));
            return cert;
        }

        private int GetNcaPriority(LibHac.Fs.Fsa.IFile file, string fileName, ulong baseTitleId, HashSet<string>? baseEntries = null, HashSet<string>? updateEntries = null)
        {
            string lower = fileName.ToLowerInvariant();

            if (lower.EndsWith(".tik")) return 0;
            if (lower.EndsWith(".cert")) return 1;

            bool isFromBase = baseEntries != null && baseEntries.Contains(fileName);
            bool isFromUpdate = updateEntries != null && updateEntries.Contains(fileName);

            if (lower.EndsWith(".cnmt.xml"))
            {
                if (isFromBase || lower.Contains("000") || lower.Contains("base")) return 2;
                if (isFromUpdate || lower.Contains("800") || lower.Contains("update") || lower.Contains("patch")) return 10;
                return 20;
            }

            if (lower.EndsWith(".cnmt.nca"))
            {
                if (isFromBase) return 3; // Base/Patched Game CNMT is top priority among NCAs
                if (isFromUpdate || lower.Contains("800") || lower.Contains("update") || lower.Contains("patch")) return 11; // Update Patch CNMT
                if (baseTitleId != 0 && lower.Contains((baseTitleId + 0x800).ToString("x16"))) return 11;
                if (baseTitleId != 0 && lower.Contains(baseTitleId.ToString("x16"))) return 3;
                if (lower.Contains("000") || lower.Contains("base")) return 3;
                return 21; // DLC / Mod CNMT
            }

            Core.NSZ.StormNczStorage? nczStorage = null;
            try
            {
                LibHac.Fs.IStorage storage = file.AsStorage();
                if (lower.EndsWith(".ncz"))
                {
                    try
                    {
                        nczStorage = new Core.NSZ.StormNczStorage(storage, null, null, _keysService.CurrentKeyset);
                        storage = nczStorage;
                    }
                    catch { }
                }

                var nca = new LibHac.Tools.FsSystem.NcaUtils.Nca(_keysService.CurrentKeyset, storage);
                var type = nca.Header.ContentType;
                ulong tid = nca.Header.TitleId;

                string rightsIdHex = nca.Header.HasRightsId ? BitConverter.ToString(nca.Header.RightsId.ToArray()).Replace("-", "").ToUpperInvariant() : "";
                bool hasRightsUpdate = rightsIdHex.Length >= 16 && rightsIdHex.Substring(0, 16).EndsWith("800");

                bool hasBktr = false;
                for (int sIdx = 0; sIdx < 4; sIdx++)
                {
                    if (nca.Header.IsSectionEnabled(sIdx) && nca.Header.GetFsHeader(sIdx).EncryptionType == NcaEncryptionType.AesCtrEx)
                    {
                        hasBktr = true;
                        break;
                    }
                }

                bool isUpdateTitle = isFromUpdate || (baseTitleId != 0 && tid == (baseTitleId | 0x800)) || tid.ToString("X16").EndsWith("800") || hasRightsUpdate || hasBktr;

                // Инспекция типа CNMT (TitleType == Patch / 0x81) если это Meta NCA
                if (type == LibHac.Tools.FsSystem.NcaUtils.NcaContentType.Meta)
                {
                    try
                    {
                        var metaFs = nca.OpenFileSystem(NcaSectionType.Data, IntegrityCheckLevel.None);
                        using var metaFsDisp = metaFs as IDisposable;
                        foreach (var entry in metaFs.EnumerateEntries("/", "*.cnmt"))
                        {
                            using var cnmtFile = new UniqueRef<LibHac.Fs.Fsa.IFile>();
                            using var cPath = new LibHac.Fs.Path();
                            cPath.Initialize(new U8Span(System.Text.Encoding.UTF8.GetBytes(entry.FullPath))).ThrowIfFailure();
                            if (metaFs.OpenFile(ref cnmtFile.Ref, in cPath, OpenMode.Read).IsSuccess())
                            {
                                using IFile cnmtIFile = cnmtFile.Release();
                                using var cnmtStream = cnmtIFile.AsStream();
                                var cnmt = new LibHac.Tools.Ncm.Cnmt(cnmtStream);
                                if (cnmt.Type == LibHac.Ncm.ContentMetaType.Patch || (byte)cnmt.Type == 0x81)
                                {
                                    isUpdateTitle = true;
                                }
                                break;
                            }
                        }
                    }
                    catch { }
                }

                // Защита от коллизии Full Program NCA: исполняемый код из контейнера обновления или не из базы - это ВСЕГДА Update Program, а не Base
                if (type == LibHac.Tools.FsSystem.NcaUtils.NcaContentType.Program && (isFromUpdate || (!isFromBase && baseEntries != null && baseEntries.Count > 0)))
                {
                    isUpdateTitle = true;
                }

                bool isBaseTitle = !isUpdateTitle && (baseEntries == null || isFromBase) && ((baseTitleId != 0 && tid == baseTitleId) || tid.ToString("X16").EndsWith("000"));

                if (type == LibHac.Tools.FsSystem.NcaUtils.NcaContentType.Meta) // CNMT
                {
                    if (isBaseTitle) return 3;
                    if (isUpdateTitle) return 11;
                    return 21;
                }

                if (type == LibHac.Tools.FsSystem.NcaUtils.NcaContentType.Control) // Icon artwork & Title strings
                {
                    if (isBaseTitle) return 4;
                    if (isUpdateTitle) return 12;
                    return 22;
                }

                if (type == LibHac.Tools.FsSystem.NcaUtils.NcaContentType.Program) // Executable code
                {
                    if (isBaseTitle) return 5;
                    if (isUpdateTitle) return 13;
                    return 23;
                }

                if (type == LibHac.Tools.FsSystem.NcaUtils.NcaContentType.Manual || type == LibHac.Tools.FsSystem.NcaUtils.NcaContentType.PublicData || type == LibHac.Tools.FsSystem.NcaUtils.NcaContentType.Data)
                {
                    if (isBaseTitle) return 6;
                    if (isUpdateTitle) return 14;
                    return 24;
                }
            }
            catch
            {
                if (isFromBase)
                {
                    if (lower.EndsWith(".cnmt.nca")) return 3;
                    if (lower.Contains("control")) return 4;
                    if (lower.Contains("program")) return 5;
                    
                    try
                    {
                        file.GetSize(out long fSize);
                        if (fSize > 0 && fSize < 5 * 1024 * 1024) return 4; // Control-sized NCA
                    }
                    catch { }
                    return 5;
                }

                if (isFromUpdate)
                {
                    if (lower.EndsWith(".cnmt.nca")) return 11;
                    if (lower.Contains("control")) return 12;
                    if (lower.Contains("program")) return 13;
                    return 13;
                }

                if (lower.EndsWith(".cnmt.nca"))
                {
                    if (lower.Contains("800") || lower.Contains("update") || lower.Contains("patch")) return 11;
                    return 21;
                }
                if (lower.Contains("control")) return 22;
                if (lower.Contains("program")) return 23;
            }
            finally
            {
                nczStorage?.Dispose();
            }

            return isFromBase ? 7 : 25;
        }

        private List<string> ExtractUnlockerRomFsDirectories(List<string> inputFiles, string tempDir, string? baseTitleIdStr, Models.ProcessingTask task, CancellationToken ct)
        {
            var extractedDirs = new List<string>();
            int unlockerIndex = 0;

            foreach (var file in inputFiles)
            {
                if (Directory.Exists(file)) continue;
                string fname = System.IO.Path.GetFileName(file);
                
                // Проверяем, является ли файл Unlocker-патчем/DLC (с учетом русских и английских названий)
                bool isUnlockerName = fname.Contains("Unlocker", StringComparison.OrdinalIgnoreCase) ||
                                     fname.Contains("Unlock", StringComparison.OrdinalIgnoreCase) ||
                                     fname.Contains("Custom Unlock", StringComparison.OrdinalIgnoreCase) ||
                                     fname.Contains("Анлокер", StringComparison.OrdinalIgnoreCase) ||
                                     fname.Contains("Разблокировщик", StringComparison.OrdinalIgnoreCase) ||
                                     fname.Contains("Разблокировка", StringComparison.OrdinalIgnoreCase) ||
                                     fname.Contains("Анлок", StringComparison.OrdinalIgnoreCase) ||
                                     fname.Contains("Все персонажи", StringComparison.OrdinalIgnoreCase) ||
                                     fname.Contains("Персонажи", StringComparison.OrdinalIgnoreCase);

                bool isSmallDlc = false;
                try
                {
                    var info = App.SwitchFormat.ParseNsp(file);
                    if (info.ContentType == "AddOnContent" && new FileInfo(file).Length < 250 * 1024 * 1024)
                    {
                        isSmallDlc = true;
                    }
                }
                catch { }

                if (!isUnlockerName && !isSmallDlc) continue;

                string targetRomfs = Path.Combine(tempDir, $"unlocker_romfs_{unlockerIndex}_{Guid.NewGuid().ToString("N").Substring(0, 6)}");
                Directory.CreateDirectory(targetRomfs);
                TempCleanupService.RegisterActiveTempDirectory(targetRomfs);

                bool extracted = false;
                try
                {
                    using var fileStream = new FileStream(file, FileMode.Open, FileAccess.Read, FileShare.Read);
                    using var pfs = new PartitionFileSystem(fileStream.AsStorage());
                    foreach (var entry in pfs.EnumerateEntries())
                    {
                        if (entry.Type == LibHac.Fs.DirectoryEntryType.Directory) continue;
                        string ename = entry.Name.ToLowerInvariant();
                        if (ename.EndsWith(".nca") && !ename.EndsWith(".cnmt.nca"))
                        {
                            using var ncaFile = new UniqueRef<IFile>();
                            using var entryPath = new LibHac.Fs.Path();
                            entryPath.Initialize(new U8Span(System.Text.Encoding.UTF8.GetBytes(entry.FullPath))).ThrowIfFailure();
                            pfs.OpenFile(ref ncaFile.Ref, in entryPath, OpenMode.Read).ThrowIfFailure();

                            using IFile ncaIFile = ncaFile.Release();
                            var nca = new LibHac.Tools.FsSystem.NcaUtils.Nca(_keysService.CurrentKeyset, ncaIFile.AsStorage());

                            for (int sec = 0; sec < 2; sec++)
                            {
                                if (nca.SectionExists(sec) && nca.CanOpenSection(sec))
                                {
                                    try
                                    {
                                        var romfsFs = nca.OpenFileSystem(sec, IntegrityCheckLevel.None);
                                        using var romfsFsDisp = romfsFs as IDisposable;
                                        ExtractAllEntriesFromRomFs(romfsFs, targetRomfs, ct);
                                        if (Directory.GetFiles(targetRomfs, "*", SearchOption.AllDirectories).Length > 0)
                                        {
                                            extracted = true;
                                            break;
                                        }
                                    }
                                    catch (Exception exLib)
                                    {
                                        App.Logger.Log($"[Unlocker] LibHac section {sec} extract note: {exLib.Message}", Models.LogLevel.Info);
                                    }
                                }
                            }
                            if (extracted) break;
                        }
                    }
                }
                catch (Exception ex)
                {
                    App.Logger.Log($"[Unlocker] LibHac extraction warning: {ex.Message}", Models.LogLevel.Warning);
                }

                // Fallback через hactoolnet если LibHac не извлек
                if (!extracted)
                {
                    try
                    {
                        string? hactoolPath = StormToolResolver.ResolveHactoolnet();

                        if (!string.IsNullOrEmpty(hactoolPath) && File.Exists(hactoolPath))
                        {
                            string? keysPath = App.Settings?.Current?.KeysPath;
                            if (string.IsNullOrEmpty(keysPath) || !File.Exists(keysPath))
                                keysPath = System.IO.Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), ".switch", "prod.keys");

                            string keyArg = File.Exists(keysPath) ? $"-k \"{keysPath}\"" : "";
                            string tempExtractDir = System.IO.Path.Combine(tempDir, $"hactool_extract_{unlockerIndex}");
                            Directory.CreateDirectory(tempExtractDir);

                            try
                            {
                                var psi = new System.Diagnostics.ProcessStartInfo
                                {
                                    FileName = hactoolPath,
                                    Arguments = $"{keyArg} -t pfs0 --outdir \"{tempExtractDir}\" \"{file}\"",
                                    UseShellExecute = false,
                                    CreateNoWindow = true
                                };
                                using (var proc = System.Diagnostics.Process.Start(psi))
                                {
                                    proc?.WaitForExit(15000);
                                }

                                var extractedNcas = Directory.GetFiles(tempExtractDir, "*.nca");
                                foreach (var ncaPath in extractedNcas)
                                {
                                    if (ncaPath.EndsWith(".cnmt.nca", StringComparison.OrdinalIgnoreCase)) continue;
                                    var romfsPsi = new System.Diagnostics.ProcessStartInfo
                                    {
                                        FileName = hactoolPath,
                                        Arguments = $"{keyArg} --romfsdir \"{targetRomfs}\" \"{ncaPath}\"",
                                        UseShellExecute = false,
                                        CreateNoWindow = true
                                    };
                                    using (var rproc = System.Diagnostics.Process.Start(romfsPsi))
                                    {
                                        rproc?.WaitForExit(15000);
                                    }
                                }
                            }
                            finally
                            {
                                TempCleanupService.ForceDeleteDirectory(tempExtractDir);
                            }
                            extracted = Directory.GetFiles(targetRomfs, "*", SearchOption.AllDirectories).Length > 0;
                        }
                    }
                    catch { }
                }

                if (extracted)
                {
                    var allExtracted = Directory.GetFiles(targetRomfs, "*", SearchOption.AllDirectories);
                    int fileCount = allExtracted.Length;
                    App.Logger.Log($"[Unlocker] Успешно извлечено {fileCount} файлов разблокировки из {fname} для RomFS-инъекции.", Models.LogLevel.Success);
                    string sampleNames = string.Join(", ", allExtracted.Take(4).Select(System.IO.Path.GetFileName));
                    if (fileCount > 4) sampleNames += "...";
                    App.RunOnUI(() => task.LogDetails += $"\n🔓 [Unlocker] Извлечено {fileCount} токенов разблокировки из {fname} ({sampleNames})");
                    extractedDirs.Add(targetRomfs);

                    // Синхронизация с эмулятором (LayeredFS)
                    SyncUnlockerToEmulators(targetRomfs, baseTitleIdStr, task);
                    unlockerIndex++;
                }
                else
                {
                    TempCleanupService.ForceDeleteDirectory(targetRomfs);
                }
            }

            return extractedDirs;
        }

        private static void ExtractAllEntriesFromRomFs(LibHac.Fs.Fsa.IFileSystem fs, string targetDir, CancellationToken ct)
        {
            foreach (var rentry in fs.EnumerateEntries("/", "*"))
            {
                ct.ThrowIfCancellationRequested();
                if (rentry.Type == LibHac.Fs.DirectoryEntryType.Directory) continue;

                string relPath = rentry.FullPath.TrimStart('/');
                string localPath = System.IO.Path.Combine(targetDir, relPath);
                string? localDir = System.IO.Path.GetDirectoryName(localPath);
                if (!string.IsNullOrEmpty(localDir) && !Directory.Exists(localDir))
                {
                    Directory.CreateDirectory(localDir);
                }

                using var fileRef = new UniqueRef<IFile>();
                using var filePath = new LibHac.Fs.Path();
                filePath.Initialize(new U8Span(System.Text.Encoding.UTF8.GetBytes(rentry.FullPath))).ThrowIfFailure();
                fs.OpenFile(ref fileRef.Ref, in filePath, OpenMode.Read).ThrowIfFailure();
                using var f = fileRef.Release();

                f.GetSize(out long fSize).ThrowIfFailure();
                using var outFs = new FileStream(localPath, FileMode.Create, FileAccess.Write, FileShare.None);
                byte[] buf = new byte[64 * 1024];
                long off = 0;
                while (off < fSize)
                {
                    int toRead = (int)Math.Min(buf.Length, fSize - off);
                    f.Read(out long r, off, buf.AsSpan(0, toRead)).ThrowIfFailure();
                    outFs.Write(buf, 0, (int)r);
                    off += r;
                }
            }
        }

        private void SyncUnlockerToEmulators(string unlockerRomfsDir, string? baseTitleIdStr, Models.ProcessingTask task)
        {
            if (string.IsNullOrEmpty(baseTitleIdStr)) return;
            string cleanTid = baseTitleIdStr.Trim().ToUpperInvariant();
            if (cleanTid.Length != 16) return;

            try
            {
                var emulatorPaths = HomebrewService.FindAllEmulatorSdmcDirectories();
                foreach (var sdmcPath in emulatorPaths)
                {
                    string userDir = System.IO.Path.GetDirectoryName(sdmcPath) ?? "";
                    if (!Directory.Exists(userDir)) continue;

                    // 1. user/load/<TitleID>/romfs/
                    string loadRomfs = System.IO.Path.Combine(userDir, "load", cleanTid, "romfs");
                    Directory.CreateDirectory(loadRomfs);
                    CopyDirectoryContentSafe(unlockerRomfsDir, loadRomfs);

                    // 2. user/sdmc/atmosphere/contents/<TitleID>/romfs/
                    string atmoRomfs = System.IO.Path.Combine(sdmcPath, "atmosphere", "contents", cleanTid, "romfs");
                    Directory.CreateDirectory(atmoRomfs);
                    CopyDirectoryContentSafe(unlockerRomfsDir, atmoRomfs);

                    App.Logger.Log($"[Unlocker] Синхронизированы LayeredFS файлы разблокировки для {cleanTid} в эмулятор: {userDir}", Models.LogLevel.Success);
                }
            }
            catch (Exception ex)
            {
                App.Logger.Log($"[Unlocker] Ошибка синхронизации с эмуляторами: {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private static void CopyDirectoryContentSafe(string sourceDir, string targetDir)
        {
            foreach (var file in Directory.GetFiles(sourceDir, "*", SearchOption.AllDirectories))
            {
                string rel = System.IO.Path.GetRelativePath(sourceDir, file);
                string dest = System.IO.Path.Combine(targetDir, rel);
                Directory.CreateDirectory(System.IO.Path.GetDirectoryName(dest)!);
                File.Copy(file, dest, true);
            }
        }

        private static void DeployCheatsIfPresent(string titleId, List<string> inputFiles, string outPath)
        {
            if (string.IsNullOrEmpty(titleId)) return;
            string cleanTid = titleId.Trim().ToUpperInvariant();

            var cheatFiles = new List<string>();
            foreach (var input in inputFiles)
            {
                if (Directory.Exists(input))
                {
                    try
                    {
                        var txts = Directory.GetFiles(input, "*.txt", SearchOption.AllDirectories)
                            .Where(f => f.Contains("cheat", StringComparison.OrdinalIgnoreCase) || 
                                        f.Contains("contents", StringComparison.OrdinalIgnoreCase) ||
                                        System.Text.RegularExpressions.Regex.IsMatch(Path.GetFileNameWithoutExtension(f), @"^[0-9A-Fa-f]{16}$"))
                            .ToList();
                        cheatFiles.AddRange(txts);
                    }
                    catch { }
                }
                else if (File.Exists(input))
                {
                    if (input.EndsWith(".txt", StringComparison.OrdinalIgnoreCase) && 
                        (input.Contains("cheat", StringComparison.OrdinalIgnoreCase) || 
                         System.Text.RegularExpressions.Regex.IsMatch(Path.GetFileNameWithoutExtension(input), @"^[0-9A-Fa-f]{16}$")))
                    {
                        cheatFiles.Add(input);
                    }
                }
            }

            if (cheatFiles.Count == 0)
            {
                var scannedDirs = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
                foreach (var input in inputFiles)
                {
                    string parentDir = Directory.Exists(input) ? input : (Path.GetDirectoryName(input) ?? "");
                    if (!string.IsNullOrEmpty(parentDir) && scannedDirs.Add(parentDir) && Directory.Exists(parentDir))
                    {
                        try
                        {
                            var txts = Directory.GetFiles(parentDir, "*.txt", SearchOption.AllDirectories)
                                .Where(f => f.Contains("cheat", StringComparison.OrdinalIgnoreCase) || 
                                            (f.Contains("contents", StringComparison.OrdinalIgnoreCase) && f.Contains(cleanTid, StringComparison.OrdinalIgnoreCase)) ||
                                            System.Text.RegularExpressions.Regex.IsMatch(Path.GetFileNameWithoutExtension(f), @"^[0-9A-Fa-f]{16}$"))
                                .ToList();
                            cheatFiles.AddRange(txts);
                        }
                        catch { }
                    }
                }
            }

            if (cheatFiles.Count == 0) return;

            // 1. Синхронизация читов с эмуляторами
            try
            {
                var emulatorPaths = HomebrewService.FindAllEmulatorSdmcDirectories();
                foreach (var sdmcPath in emulatorPaths)
                {
                    string userDir = System.IO.Path.GetDirectoryName(sdmcPath) ?? "";
                    if (!Directory.Exists(userDir)) continue;

                    string atmoCheats = System.IO.Path.Combine(sdmcPath, "atmosphere", "contents", cleanTid, "cheats");
                    string loadCheats = System.IO.Path.Combine(userDir, "load", cleanTid, "cheats");
                    Directory.CreateDirectory(atmoCheats);
                    Directory.CreateDirectory(loadCheats);

                    foreach (var cheatFile in cheatFiles)
                    {
                        string targetFileAtmo = System.IO.Path.Combine(atmoCheats, Path.GetFileName(cheatFile));
                        string targetFileLoad = System.IO.Path.Combine(loadCheats, Path.GetFileName(cheatFile));
                        File.Copy(cheatFile, targetFileAtmo, true);
                        File.Copy(cheatFile, targetFileLoad, true);
                    }

                    App.Logger.Log($"[Cheats] Чит-коды синхронизированы для {cleanTid} в эмулятор: {userDir}", Models.LogLevel.Success);
                }
            }
            catch (Exception ex)
            {
                App.Logger.Log($"[Cheats] Ошибка синхронизации чит-кодов с эмуляторами: {ex.Message}", Models.LogLevel.Warning);
            }

            // 2. Копирование читов в каталог с собранным файлом (с защитой от копирования файла самого в себя)
            try
            {
                string outDir = Path.GetDirectoryName(outPath) ?? "";
                if (Directory.Exists(outDir))
                {
                    string outCheatsDir = Path.Combine(outDir, "cheats", cleanTid);
                    Directory.CreateDirectory(outCheatsDir);
                    var uniqueCheatFiles = cheatFiles
                        .Where(f => !string.IsNullOrWhiteSpace(f) && File.Exists(f))
                        .Select(f => Path.GetFullPath(f))
                        .Distinct(StringComparer.OrdinalIgnoreCase)
                        .ToList();

                    foreach (var cheatFile in uniqueCheatFiles)
                    {
                        string targetFile = Path.GetFullPath(Path.Combine(outCheatsDir, Path.GetFileName(cheatFile)));
                        if (string.Equals(cheatFile, targetFile, StringComparison.OrdinalIgnoreCase))
                        {
                            // Файл уже находится в целевой папке выходного каталога - пропускаем перезапись самого себя
                            continue;
                        }

                        using var srcStream = new FileStream(cheatFile, FileMode.Open, FileAccess.Read, FileShare.ReadWrite);
                        using var dstStream = new FileStream(targetFile, FileMode.Create, FileAccess.Write, FileShare.Read);
                        srcStream.CopyTo(dstStream);
                    }
                    App.Logger.Log($"[Cheats] Чит-коды сохранены в выходной каталог: {outCheatsDir}", Models.LogLevel.Success);
                }
            }
            catch (Exception ex)
            {
                App.Logger.Log($"[Cheats] Ошибка сохранения чит-кодов в выходной каталог: {ex.Message}", Models.LogLevel.Warning);
            }
        }

        public static HashSet<string> DetectDeltaNcasToExclude(List<string> nspPaths)
        {
            var deltaNcas = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
            foreach (var nspPath in nspPaths)
            {
                if (!System.IO.File.Exists(nspPath)) continue;
                try
                {
                    using var chkStream = new FileStream(nspPath, FileMode.Open, FileAccess.Read, FileShare.Read);
                    using var chkFs = new PartitionFileSystem(chkStream.AsStorage());

                    SmartShrinkService.HarvestTicketsFromFileSystem(chkFs, App.Keys.CurrentKeyset);
                    var redundantEntries = SmartShrinkService.AnalyzeRedundantEntriesInFileSystem(chkFs, App.Keys.CurrentKeyset, true, out _, out _);
                    foreach (var r in redundantEntries) deltaNcas.Add(r);

                    foreach (var ent in chkFs.EnumerateEntries())
                    {
                        // 1. Проверка .cnmt.xml
                        if (ent.Name.EndsWith(".cnmt.xml", StringComparison.OrdinalIgnoreCase))
                        {
                            try
                            {
                                using var fRef = new UniqueRef<IFile>();
                                using var p = new LibHac.Fs.Path();
                                p.Initialize(new U8Span(System.Text.Encoding.UTF8.GetBytes(ent.FullPath))).ThrowIfFailure();
                                chkFs.OpenFile(ref fRef.Ref, in p, OpenMode.Read).ThrowIfFailure();
                                using IFile fIFile = fRef.Release();
                                using var sr = new StreamReader(fIFile.AsStream());
                                string xml = sr.ReadToEnd();
                                var matches = System.Text.RegularExpressions.Regex.Matches(xml, @"(?s)<Content>.*?<Type>DeltaFragment</Type>.*?<Id>([a-fA-F0-9]{32})</Id>.*?</Content>");
                                foreach (System.Text.RegularExpressions.Match m in matches)
                                {
                                    if (m.Groups.Count > 1)
                                    {
                                        string hex = m.Groups[1].Value.ToLowerInvariant();
                                        deltaNcas.Add(hex + ".nca");
                                        deltaNcas.Add(hex + ".ncz");
                                    }
                                }
                                var matches2 = System.Text.RegularExpressions.Regex.Matches(xml, @"(?s)<Content>.*?<Id>([a-fA-F0-9]{32})</Id>.*?<Type>DeltaFragment</Type>.*?</Content>");
                                foreach (System.Text.RegularExpressions.Match m in matches2)
                                {
                                    if (m.Groups.Count > 1)
                                    {
                                        string hex = m.Groups[1].Value.ToLowerInvariant();
                                        deltaNcas.Add(hex + ".nca");
                                        deltaNcas.Add(hex + ".ncz");
                                    }
                                }
                            }
                            catch { }
                        }
                    }
                }
                catch { }
            }
            return deltaNcas;
        }

        internal static string NormalizeSwitchBaseTid(string? tid)
        {
            if (string.IsNullOrWhiteSpace(tid)) return string.Empty;
            string clean = tid.Trim().ToUpperInvariant();
            if (clean.Length != 16) return string.Empty;
            for (int i = 0; i < 16; i++)
            {
                char c = clean[i];
                bool isHex = (c >= '0' && c <= '9') || (c >= 'A' && c <= 'F');
                if (!isHex) return string.Empty;
            }
            return clean.Substring(0, 13) + "000";
        }

        internal static (string? UpdatePath, List<string> MismatchedPaths) SelectMatchingPatchForBase(
            string? baseTitleId,
            IEnumerable<(string Path, string Tid, uint Version)> candidates)
        {
            var list = candidates?.Where(c => !string.IsNullOrWhiteSpace(c.Path)).ToList() ?? new();
            string normBase = NormalizeSwitchBaseTid(baseTitleId);
            var mismatched = new List<string>();
            if (list.Count == 0)
                return (null, mismatched);

            var compatible = new List<(string Path, string Tid, uint Version)>();
            foreach (var c in list)
            {
                string candBase = NormalizeSwitchBaseTid(c.Tid);
                if (!string.IsNullOrEmpty(normBase) && !string.IsNullOrEmpty(candBase) &&
                    !string.Equals(normBase, candBase, StringComparison.OrdinalIgnoreCase))
                {
                    mismatched.Add(c.Path);
                    continue;
                }
                compatible.Add(c);
            }

            if (compatible.Count == 0)
                return (null, mismatched);

            string? best = compatible
                .OrderByDescending(c => c.Version)
                .First()
                .Path;
            return (best, mismatched);
        }

        internal static bool ValidateHardPatchedNspIntegrity(
            string nspPath,
            string? expectedBaseTid,
            LibHac.Common.Keys.KeySet keyset,
            out string error)
        {
            error = string.Empty;
            try
            {
                if (string.IsNullOrWhiteSpace(nspPath) || !File.Exists(nspPath))
                {
                    error = "файл отсутствует на диске";
                    return false;
                }

                string normExpected = NormalizeSwitchBaseTid(expectedBaseTid);
                using var container = SwitchContainerHandle.Open(nspPath);
                IFileSystem fs = container.FileSystem;

                bool hasProgram = false;
                bool hasControl = false;
                bool hasMeta = false;
                var pfsEntryNames = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
                var ticketRightsIds = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
                var expectedContentIds = new List<(string NcaIdHex, LibHac.Ncm.ContentType Type)>();

                foreach (var entry in fs.EnumerateEntries())
                {
                    if (entry.Type == DirectoryEntryType.Directory) continue;
                    string name = entry.Name;
                    pfsEntryNames.Add(name);

                    if (name.Equals("control.nca", StringComparison.OrdinalIgnoreCase))
                    {
                        error = "обнаружен неканонический файл control.nca";
                        return false;
                    }

                    if (name.EndsWith(".tik", StringComparison.OrdinalIgnoreCase) && name.Length >= 36)
                    {
                        ticketRightsIds.Add(name.Substring(0, 32).ToLowerInvariant());
                    }

                    if (!name.EndsWith(".nca", StringComparison.OrdinalIgnoreCase)) continue;

                    using var ncaFile = OpenFileSafe(fs, entry.FullPath);
                    var nca = new LibHac.Tools.FsSystem.NcaUtils.Nca(keyset, ncaFile.AsStorage());
                    string ncaTid = nca.Header.TitleId.ToString("X16");

                    if (nca.Header.ContentType == LibHac.Tools.FsSystem.NcaUtils.NcaContentType.Program)
                    {
                        hasProgram = true;
                        if (!string.IsNullOrEmpty(normExpected) && !string.Equals(ncaTid, normExpected, StringComparison.OrdinalIgnoreCase))
                        {
                            error = $"Program NCA имеет чужой TitleID {ncaTid} вместо {normExpected}";
                            return false;
                        }

                        long minSectionStart = long.MaxValue;
                        for (int s = 0; s < 4; s++)
                        {
                            if (!nca.Header.IsSectionEnabled(s)) continue;
                            long sStart = nca.Header.GetSectionStartOffset(s);
                            long sEnd = nca.Header.GetSectionEndOffset(s);
                            if (sEnd > sStart && sStart < minSectionStart)
                                minSectionStart = sStart;
                        }
                        if (minSectionStart != long.MaxValue && minSectionStart < 0x4000)
                        {
                            error = $"Program NCA {name} имеет смещение секции 0x{minSectionStart:X} < 0x4000";
                            return false;
                        }
                    }
                    else if (nca.Header.ContentType == LibHac.Tools.FsSystem.NcaUtils.NcaContentType.Control || (byte)nca.Header.ContentType == 2)
                    {
                        hasControl = true;
                        if (!string.IsNullOrEmpty(normExpected) && !string.Equals(ncaTid, normExpected, StringComparison.OrdinalIgnoreCase))
                        {
                            error = $"Control NCA имеет чужой TitleID {ncaTid} вместо {normExpected}";
                            return false;
                        }
                        if (nca.Header.HasRightsId)
                        {
                            string rIdHex = Convert.ToHexString(nca.Header.RightsId).ToLowerInvariant();
                            if (!ticketRightsIds.Contains(rIdHex))
                            {
                                error = $"Control NCA {name} требует TitleKey ({rIdHex}) без тикета в контейнере";
                                return false;
                            }
                        }
                    }
                    else if (nca.Header.ContentType == LibHac.Tools.FsSystem.NcaUtils.NcaContentType.Meta)
                    {
                        hasMeta = true;
                        if (!string.IsNullOrEmpty(normExpected) && !string.Equals(ncaTid, normExpected, StringComparison.OrdinalIgnoreCase))
                        {
                            error = $"Meta CNMT NCA имеет чужой TitleID {ncaTid} вместо {normExpected}";
                            return false;
                        }

                        try
                        {
                            var metaFs = nca.OpenFileSystem(0, IntegrityCheckLevel.None);
                            using var metaFsDisp = metaFs as IDisposable;
                            foreach (var cEntry in metaFs.EnumerateEntries("/", "*.cnmt"))
                            {
                                using var cnmtRef = new UniqueRef<IFile>();
                                using var cPath = new LibHac.Fs.Path();
                                cPath.Initialize(new U8Span(System.Text.Encoding.UTF8.GetBytes(cEntry.FullPath))).ThrowIfFailure();
                                if (metaFs.OpenFile(ref cnmtRef.Ref, in cPath, OpenMode.Read).IsSuccess())
                                {
                                    using IFile cFile = cnmtRef.Release();
                                    using var cStream = cFile.AsStream();
                                    var cnmt = new LibHac.Tools.Ncm.Cnmt(cStream);
                                    foreach (var ce in cnmt.ContentEntries)
                                    {
                                        if (ce.Type == LibHac.Ncm.ContentType.Program ||
                                            ce.Type == LibHac.Ncm.ContentType.Control ||
                                            ce.Type == LibHac.Ncm.ContentType.HtmlDocument ||
                                            ce.Type == LibHac.Ncm.ContentType.LegalInformation)
                                        {
                                            expectedContentIds.Add((Convert.ToHexString(ce.NcaId).ToLowerInvariant(), ce.Type));
                                        }
                                    }
                                    break;
                                }
                            }
                        }
                        catch (Exception cnmtEx)
                        {
                            error = $"Не удалось прочитать CNMT в {name}: {cnmtEx.Message}";
                            return false;
                        }
                    }
                }

                foreach (var (ncaIdHex, contentRecType) in expectedContentIds)
                {
                    if (!pfsEntryNames.Contains(ncaIdHex + ".nca") && !pfsEntryNames.Contains(ncaIdHex + ".ncz"))
                    {
                        error = $"CNMT ссылается на отсутствующий {contentRecType} NCA {ncaIdHex}.nca";
                        return false;
                    }
                }

                if (!hasProgram)
                {
                    error = "отсутствует Program NCA";
                    return false;
                }
                if (!hasControl)
                {
                    error = "отсутствует Control NCA";
                    return false;
                }
                if (!hasMeta)
                {
                    error = "отсутствует Meta CNMT NCA";
                    return false;
                }

                return true;
            }
            catch (Exception ex)
            {
                error = ex.Message;
                return false;
            }
        }
    }
}


