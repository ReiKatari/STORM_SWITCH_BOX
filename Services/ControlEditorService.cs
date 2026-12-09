using System;
using System.IO;
using System.Linq;
using System.Text;
using System.Threading;
using System.Threading.Tasks;
using System.Collections.Generic;
using System.Security.Cryptography;
using LibHac.Common;
using LibHac.Fs;
using LibHac.Fs.Fsa;
using LibHac.FsSystem;
using LibHac.Tools.Fs;
using LibHac.Tools.FsSystem;
using LibHac.Tools.FsSystem.NcaUtils;
using LibHac.Ns;
using StormSwitchBox.Models;
using Path = System.IO.Path;

namespace StormSwitchBox.Services
{
    public class ControlEditorService
    {
        private readonly string _toolsDir;
        private readonly string _hacpackExe;
        private readonly string _keysPath;

        public ControlEditorService()
        {
            _toolsDir = Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "tools");
            _hacpackExe = Path.Combine(_toolsDir, "com.github.nozwock.yanu", "hacpack.exe");
            if (!File.Exists(_hacpackExe))
            {
                _hacpackExe = Path.Combine(_toolsDir, "hacpack.exe");
            }
            _keysPath = Path.Combine(_toolsDir, "prod.keys");
            if (!File.Exists(_keysPath))
            {
                _keysPath = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), ".switch", "prod.keys");
            }
        }

        private static IFile OpenFileSafe(IFileSystem fsToOpen, string pth)
        {
            using var fRef = new UniqueRef<IFile>();
            using var path = new LibHac.Fs.Path();
            path.Initialize(new U8Span(Encoding.UTF8.GetBytes(pth))).ThrowIfFailure();
            fsToOpen.OpenFile(ref fRef.Ref, in path, OpenMode.Read).ThrowIfFailure();
            return fRef.Release();
        }

        private static void RegisterContainerTickets(IFileSystem pfs)
        {
            foreach (var tikEntry in pfs.EnumerateEntries().Where(e => e.Type != DirectoryEntryType.Directory && e.Name.EndsWith(".tik", StringComparison.OrdinalIgnoreCase)))
            {
                try
                {
                    using var tf = OpenFileSafe(pfs, "/" + tikEntry.Name);
                    IStorage ts = tf.AsStorage();
                    ts.GetSize(out long tsz).ThrowIfFailure();
                    byte[] td = new byte[tsz];
                    ts.Read(0, td).ThrowIfFailure();
                    var rawInfo = TicketHarvesterService.ExtractTicketInfo(td, (int)tsz);
                    if (rawInfo.HasValue && !string.IsNullOrWhiteSpace(rawInfo.Value.RightsId) && !string.IsNullOrWhiteSpace(rawInfo.Value.TitleKey))
                    {
                        byte[] ridB = Convert.FromHexString(rawInfo.Value.RightsId.Trim());
                        byte[] keyB = Convert.FromHexString(rawInfo.Value.TitleKey.Trim());
                        if (ridB.Length == 16 && keyB.Length == 16)
                            KeysService.TryAddExternalKey(App.Keys.CurrentKeyset, new LibHac.Fs.RightsId(ridB), new LibHac.Spl.AccessKey(keyB));
                    }
                    var decInfo = TicketHarvesterService.ExtractDecryptedTicket(td, (int)tsz, App.Keys.CurrentKeyset);
                    if (decInfo.HasValue && !string.IsNullOrEmpty(decInfo.Value.RightsId) && decInfo.Value.TitleKey != null && decInfo.Value.TitleKey.Length == 16)
                    {
                        lock (Core.NSZ.StormNczCompressor.TitleKeysCache)
                        {
                            Core.NSZ.StormNczCompressor.TitleKeysCache[decInfo.Value.RightsId] = decInfo.Value.TitleKey;
                        }
                    }
                }
                catch { }
            }
        }

        private static byte[]? ReadControlNacpBytes(IFileSystem controlFs)
        {
            foreach (string nacpRelPath in new[] { "/control.nacp", "/Acd_1/control.nacp" })
            {
                try
                {
                    using var nacpFile = OpenFileSafe(controlFs, nacpRelPath);
                    using var nacpStream = nacpFile.AsStream();
                    using var ms = new MemoryStream();
                    nacpStream.CopyTo(ms);
                    byte[] bytes = ms.ToArray();
                    if (bytes.Length >= 0x4000)
                        return bytes;
                }
                catch { }
            }
            return null;
        }

        /// <summary>
        /// Извлекает метаданные и иконку из NSP/XCI файла для редактирования.
        /// </summary>
        public async Task<GameMetadataEditModel?> ExtractMetadataAsync(string filePath)
        {
            return await Task.Run(() =>
            {
                try
                {
                    if (!File.Exists(filePath)) return null;

                    var model = new GameMetadataEditModel
                    {
                        SourceFilePath = filePath
                    };

                    using var container = SwitchContainerHandle.Open(filePath);
                    IFileSystem pfs = container.FileSystem;

                    string rawFnTid = RuTrackerModService.ExtractTitleId(Path.GetFileName(filePath));
                    string fnBaseTid = (!string.IsNullOrWhiteSpace(rawFnTid) && rawFnTid.Length == 16)
                        ? TitleIdHelper.NormalizeBaseTitleIdHex(rawFnTid)
                        : string.Empty;

                    // Регистрируем тикеты контейнера до чтения NCAs (чтобы TitleKey-зашифрованные Control NCAs открывались без title.keys)
                    RegisterContainerTickets(pfs);

                    // Собираем Control NCA кандидатов (Base ...000 и Update ...800) для основного TitleID
                    GameMetadataEditModel? baseCandidate = null;
                    GameMetadataEditModel? updCandidate = null;
                    NacpParsedTitles? baseParsed = null;
                    NacpParsedTitles? updParsed = null;
                    GameMetadataEditModel? fallbackModel = null;

                    foreach (var entry in pfs.EnumerateEntries())
                    {
                        if (entry.Type == DirectoryEntryType.Directory) continue;
                        string name = entry.Name;
                        bool isNca = name.EndsWith(".nca", StringComparison.OrdinalIgnoreCase);
                        bool isNcz = name.EndsWith(".ncz", StringComparison.OrdinalIgnoreCase);
                        if (!isNca && !isNcz) continue;
                        if (isNcz && entry.Size > 64L * 1024 * 1024) continue;

                        try
                        {
                            using var ncaFile = OpenFileSafe(pfs, "/" + name);
                            IStorage rawStorage = ncaFile.AsStorage();
                            using var nczStorage = isNcz
                                ? new Core.NSZ.StormNczStorage(rawStorage, null, null, App.Keys.CurrentKeyset)
                                : null;
                            var nca = new Nca(App.Keys.CurrentKeyset, nczStorage ?? rawStorage);

                            if (nca.Header.ContentType == NcaContentType.Control)
                            {
                                string ncaTid = nca.Header.TitleId.ToString("X16");
                                string ncaBaseTid = TitleIdHelper.NormalizeBaseTitleIdHex(ncaTid);
                                bool isUpdateTid = ncaTid.EndsWith("800", StringComparison.OrdinalIgnoreCase);
                                bool matchesFilenameTid = string.IsNullOrEmpty(fnBaseTid) ||
                                    string.Equals(ncaBaseTid, fnBaseTid, StringComparison.OrdinalIgnoreCase);

                                var candidate = new GameMetadataEditModel
                                {
                                    SourceFilePath = filePath,
                                    TitleId = ncaTid
                                };

                                IFileSystem? controlFs = null;
                                try { controlFs = nca.OpenFileSystem(NcaSectionType.Data, IntegrityCheckLevel.None); } catch { }
                                if (controlFs == null)
                                {
                                    try { controlFs = nca.OpenFileSystem(0, IntegrityCheckLevel.None); } catch { }
                                }
                                if (controlFs == null) continue;
                                using var controlFsDisp = controlFs as IDisposable;

                                NacpParsedTitles? parsed = null;
                                byte[]? nacpBytes = ReadControlNacpBytes(controlFs);
                                if (nacpBytes != null)
                                {
                                    byte[] normalizedNacp = NacpTitleHelper.EnsureUncompressedNacp(nacpBytes);
                                    candidate.RawNacpBytes = normalizedNacp;

                                    parsed = NacpTitleHelper.Parse(nacpBytes);
                                    candidate.Version = !string.IsNullOrEmpty(parsed.DisplayVersion) ? parsed.DisplayVersion : "1.0.0";
                                    candidate.TitleNameEnglish = !string.IsNullOrEmpty(parsed.EnTitle) ? parsed.EnTitle : parsed.AnyTitle;
                                    candidate.TitleNameRussian = !string.IsNullOrEmpty(parsed.RuTitle) ? parsed.RuTitle : candidate.TitleNameEnglish;
                                    candidate.Publisher = !string.IsNullOrEmpty(parsed.EnPublisher)
                                        ? parsed.EnPublisher
                                        : (!string.IsNullOrEmpty(parsed.RuPublisher) ? parsed.RuPublisher : parsed.AnyPublisher);
                                }

                                string[] iconNames = { "/icon_Russian.dat", "/icon_AmericanEnglish.dat", "/icon_BritishEnglish.dat", "/icon_Default.dat", "/Acd_1/icon_Russian.dat", "/Acd_1/icon_AmericanEnglish.dat" };
                                foreach (var iconName in iconNames)
                                {
                                    try
                                    {
                                        using var iconFile = OpenFileSafe(controlFs, iconName);
                                        using var iconStream = iconFile.AsStream();
                                        using var ms = new MemoryStream();
                                        iconStream.CopyTo(ms);
                                        candidate.OriginalIconBytes = ms.ToArray();
                                        break;
                                    }
                                    catch { }
                                }

                                if (matchesFilenameTid)
                                {
                                    if (isUpdateTid)
                                    {
                                        updCandidate = candidate;
                                        updParsed = parsed;
                                    }
                                    else
                                    {
                                        baseCandidate = candidate;
                                        baseParsed = parsed;
                                    }
                                }
                                else
                                {
                                    fallbackModel ??= candidate;
                                }
                            }
                        }
                        catch { }
                    }

                    if (updCandidate != null && baseCandidate != null)
                    {
                        bool updHasExplicitRu = !string.IsNullOrEmpty(updParsed?.RuTitle);
                        bool baseHasExplicitRu = !string.IsNullOrEmpty(baseParsed?.RuTitle);
                        if (!updHasExplicitRu && baseHasExplicitRu)
                            updCandidate.TitleNameRussian = baseCandidate.TitleNameRussian;
                        if (string.IsNullOrWhiteSpace(updCandidate.TitleNameEnglish))
                            updCandidate.TitleNameEnglish = baseCandidate.TitleNameEnglish;
                        if (string.IsNullOrWhiteSpace(updCandidate.Publisher))
                            updCandidate.Publisher = baseCandidate.Publisher;
                        if (updCandidate.OriginalIconBytes == null || updCandidate.OriginalIconBytes.Length == 0)
                            updCandidate.OriginalIconBytes = baseCandidate.OriginalIconBytes;
                        if (!string.IsNullOrWhiteSpace(baseCandidate.TitleId))
                            updCandidate.TitleId = baseCandidate.TitleId;
                        return updCandidate;
                    }

                    var selected = updCandidate ?? baseCandidate ?? fallbackModel ?? model;
                    if (selected != null && !string.IsNullOrWhiteSpace(selected.TitleId))
                        selected.TitleId = TitleIdHelper.NormalizeBaseTitleIdHex(selected.TitleId);
                    return selected;
                }
                catch (Exception ex)
                {
                    App.Logger.Log($"[ControlEditor] Ошибка чтения метаданных из {filePath}: {ex.Message}", LogLevel.Warning);
                    return null;
                }
            });
        }

        private sealed class ControlPatchTarget
        {
            public string TitleId { get; init; } = string.Empty;
            public string? OldControlEntryName { get; set; }
            public string? OldMetaEntryName { get; set; }
            public byte[]? OldCnmtBytes { get; set; }
            public string? OldCnmtFileName { get; set; }
        }

        private sealed class BuiltControlPatchResult
        {
            public string TitleId { get; init; } = string.Empty;
            public string? OldControlEntryName { get; init; }
            public string NewControlNcaPath { get; init; } = string.Empty;
            public string NewControlNcaName { get; init; } = string.Empty;
            public string? OldMetaEntryName { get; init; }
            public string? NewMetaNcaPath { get; init; }
            public string? NewMetaNcaName { get; init; }
        }

        private static bool TryExtractControlRomfsFromNca(Nca nca, string destinationDir, CancellationToken ct)
        {
            IFileSystem? ctrlRomfs = null;
            try { ctrlRomfs = nca.OpenFileSystem(NcaSectionType.Data, IntegrityCheckLevel.None); } catch { }
            if (ctrlRomfs == null)
            {
                try { ctrlRomfs = nca.OpenFileSystem(0, IntegrityCheckLevel.None); } catch { }
            }
            if (ctrlRomfs == null) return false;

            using var ctrlRomfsDisp = ctrlRomfs as IDisposable;
            ExtractVirtualFsToDisk(ctrlRomfs, "/", destinationDir, ct);
            return true;
        }

        private void PrepareControlRomfsDirectory(
            string romfsDir,
            byte[]? fallbackNacpBytes,
            GameMetadataEditModel model)
        {
            byte[]? existingNacpBytes = null;
            string controlNacpPath = Path.Combine(romfsDir, "control.nacp");
            if (File.Exists(controlNacpPath))
            {
                try
                {
                    byte[] raw = File.ReadAllBytes(controlNacpPath);
                    if (raw.Length >= 0x4000)
                        existingNacpBytes = raw;
                }
                catch { }
            }

            byte[] nacpData = PatchNacpBytes(existingNacpBytes ?? fallbackNacpBytes, model);
            File.WriteAllBytes(controlNacpPath, nacpData);

            string acdNacpPath = Path.Combine(romfsDir, "Acd_1", "control.nacp");
            if (File.Exists(acdNacpPath))
            {
                try
                {
                    byte[] acdRaw = File.ReadAllBytes(acdNacpPath);
                    File.WriteAllBytes(acdNacpPath, PatchNacpBytes(acdRaw.Length >= 0x4000 ? acdRaw : nacpData, model));
                }
                catch { }
            }

            bool wantsCustomIcon = (model.CustomIconBytes != null && model.CustomIconBytes.Length > 0) ||
                                   !string.IsNullOrWhiteSpace(model.CustomIconPath) ||
                                   model.HasBadges;
            string[] existingRootIcons = Directory.Exists(romfsDir) ? Directory.GetFiles(romfsDir, "icon_*.dat") : Array.Empty<string>();

            if (wantsCustomIcon || existingRootIcons.Length == 0)
            {
                byte[]? iconBytes = model.CustomIconBytes ?? model.OriginalIconBytes;
                if (model.HasBadges && model.CustomIconBytes == null && iconBytes != null && iconBytes.Length > 0)
                {
                    iconBytes = IconBadgeStudioService.RenderIconWithBadges(
                        iconBytes, 256, model.BadgeRus, model.Badge60Fps, model.BadgeMod, model.BadgeAllDlc, model.CustomBadgeText, model.BadgePosition, outputPng: false);
                }
                if (iconBytes != null && iconBytes.Length > 0)
                {
                    iconBytes = SmartShrinkService.OptimizeSwitchIconJpeg(iconBytes);
                    string[] iconNames = {
                        "icon_AmericanEnglish.dat", "icon_Russian.dat", "icon_BritishEnglish.dat",
                        "icon_Japanese.dat", "icon_French.dat", "icon_German.dat", "icon_Spanish.dat",
                        "icon_Italian.dat", "icon_Default.dat"
                    };

                    var iconTargets = new HashSet<string>(existingRootIcons.Select(Path.GetFileName).Where(n => !string.IsNullOrEmpty(n))!, StringComparer.OrdinalIgnoreCase);
                    foreach (var iname in iconNames)
                        iconTargets.Add(iname);

                    foreach (var iname in iconTargets)
                    {
                        File.WriteAllBytes(Path.Combine(romfsDir, iname), iconBytes);
                    }

                    if (wantsCustomIcon)
                    {
                        string acdDir = Path.Combine(romfsDir, "Acd_1");
                        if (Directory.Exists(acdDir))
                        {
                            foreach (string acdIcon in Directory.GetFiles(acdDir, "icon_*.dat"))
                            {
                                File.WriteAllBytes(acdIcon, iconBytes);
                            }
                        }
                    }
                }
            }
        }

        private static bool ValidateMetaNca(string metaNcaPath)
        {
            try
            {
                using var checkFs = new FileStream(metaNcaPath, FileMode.Open, FileAccess.Read, FileShare.Read);
                var checkNca = new Nca(App.Keys.CurrentKeyset, checkFs.AsStorage());
                if (checkNca.CanOpenSection(0))
                {
                    var checkSection0 = checkNca.OpenFileSystem(0, IntegrityCheckLevel.None);
                    if (checkSection0.EnumerateEntries("/", "*").Any())
                        return true;
                }
            }
            catch { }
            return false;
        }

        /// <summary>
        /// Применяет кастомные метаданные (название, издатель, иконка) и пересобирает Control NCA (Base + Update) для целевого NSP/NSZ/XCI.
        /// </summary>
        public async Task<bool> ApplyCustomMetadataAsync(
            GameMetadataEditModel model, 
            string targetNspPath, 
            ProcessingTask task, 
            CancellationToken ct)
        {
            string tempDir = Path.Combine(Path.GetTempPath(), "StormControl_" + Guid.NewGuid().ToString("N").Substring(0, 8));
            TempCleanupService.RegisterActiveTempDirectory(tempDir);

            try
            {
                Directory.CreateDirectory(tempDir);

                // 1. Подготовка fallback NACP и иконки из уже собранного контейнера
                byte[]? currentTargetNacp = null;
                try
                {
                    var currentMeta = await ExtractMetadataAsync(targetNspPath);
                    if (currentMeta != null)
                    {
                        if (currentMeta.RawNacpBytes != null && currentMeta.RawNacpBytes.Length >= 0x4000)
                        {
                            currentTargetNacp = currentMeta.RawNacpBytes;
                        }
                        if (string.IsNullOrWhiteSpace(model.TitleId) ||
                            model.TitleId == "0100000000000000" ||
                            model.TitleId == "0100000000010000")
                        {
                            if (!string.IsNullOrWhiteSpace(currentMeta.TitleId) && currentMeta.TitleId != "0100000000000000")
                                model.TitleId = currentMeta.TitleId;
                        }
                        if ((model.OriginalIconBytes == null || model.OriginalIconBytes.Length == 0) &&
                            currentMeta.OriginalIconBytes != null && currentMeta.OriginalIconBytes.Length > 0)
                        {
                            model.OriginalIconBytes = currentMeta.OriginalIconBytes;
                            if (string.IsNullOrEmpty(model.CustomIconPath) && model.HasBadges)
                            {
                                model.CustomIconBytes = IconBadgeStudioService.RenderIconWithBadges(
                                    currentMeta.OriginalIconBytes, 256,
                                    model.BadgeRus, model.Badge60Fps, model.BadgeMod, model.BadgeAllDlc,
                                    model.CustomBadgeText, model.BadgePosition, outputPng: false);
                            }
                        }
                    }
                }
                catch { }

                byte[]? fallbackNacpBytes = currentTargetNacp ?? (model.RawNacpBytes != null && model.RawNacpBytes.Length >= 0x4000 ? model.RawNacpBytes : null);
                string targetTitleId = !string.IsNullOrEmpty(model.TitleId) ? model.TitleId : "0100000000010000";
                string targetBaseTid = TitleIdHelper.NormalizeBaseTitleIdHex(targetTitleId);

                string keysFile = App.Settings.Current.KeysPath;
                if (string.IsNullOrEmpty(keysFile) || !File.Exists(keysFile)) keysFile = _keysPath;

                var patchTargets = new Dictionary<string, ControlPatchTarget>(StringComparer.OrdinalIgnoreCase);
                string? progNcaEntryName = null;
                string? fallbackCtrlRomfsDir = null;

                // 2. Единый проход по целевому контейнеру: собираем ВСЕ пары (Control + Meta/CNMT) для Base (...000) и Update (...800)
                if (File.Exists(targetNspPath))
                {
                    var allGameTargets = new Dictionary<string, ControlPatchTarget>(StringComparer.OrdinalIgnoreCase);

                    using (var srcContainer = SwitchContainerHandle.Open(targetNspPath))
                    {
                        IFileSystem srcPfs = srcContainer.FileSystem;
                        RegisterContainerTickets(srcPfs);

                        foreach (var entry in srcPfs.EnumerateEntries())
                        {
                            if (entry.Type == DirectoryEntryType.Directory) continue;
                            string name = entry.Name;
                            bool isNca = name.EndsWith(".nca", StringComparison.OrdinalIgnoreCase);
                            bool isNcz = name.EndsWith(".ncz", StringComparison.OrdinalIgnoreCase);
                            if (!isNca && !isNcz) continue;
                            if (isNcz && entry.Size > 64L * 1024 * 1024) continue;

                            try
                            {
                                using var ef = OpenFileSafe(srcPfs, "/" + name);
                                IStorage rawEfStorage = ef.AsStorage();
                                using var nczEfStorage = isNcz
                                    ? new Core.NSZ.StormNczStorage(rawEfStorage, null, null, App.Keys.CurrentKeyset)
                                    : null;
                                var nca = new Nca(App.Keys.CurrentKeyset, nczEfStorage ?? rawEfStorage);
                                string ncaTid = nca.Header.TitleId.ToString("X16");
                                string ncaBaseTid = TitleIdHelper.NormalizeBaseTitleIdHex(ncaTid);
                                bool isGameOrPatchTid = ncaTid.EndsWith("000", StringComparison.OrdinalIgnoreCase) ||
                                                        ncaTid.EndsWith("800", StringComparison.OrdinalIgnoreCase);

                                if (nca.Header.ContentType == NcaContentType.Program && progNcaEntryName == null)
                                {
                                    progNcaEntryName = name;
                                    continue;
                                }

                                if (!isGameOrPatchTid && nca.Header.ContentType != NcaContentType.Control && nca.Header.ContentType != NcaContentType.Meta)
                                    continue;

                                if (nca.Header.ContentType == NcaContentType.Meta && isGameOrPatchTid)
                                {
                                    if (!allGameTargets.TryGetValue(ncaTid, out var t))
                                    {
                                        t = new ControlPatchTarget { TitleId = ncaTid };
                                        allGameTargets[ncaTid] = t;
                                    }
                                    t.OldMetaEntryName = name;

                                    try
                                    {
                                        IFileSystem? romfs = null;
                                        try { romfs = nca.OpenFileSystem(0, IntegrityCheckLevel.None); } catch { }
                                        if (romfs == null)
                                        {
                                            try { romfs = nca.OpenFileSystem(NcaSectionType.Data, IntegrityCheckLevel.None); } catch { }
                                        }

                                        if (romfs != null)
                                        {
                                            using var romfsDisp = romfs as IDisposable;
                                            foreach (var f in romfs.EnumerateEntries())
                                            {
                                                if (f.Name.EndsWith(".cnmt", StringComparison.OrdinalIgnoreCase))
                                                {
                                                    using var cf = OpenFileSafe(romfs, f.FullPath);
                                                    using var ms = new MemoryStream();
                                                    cf.AsStream().CopyTo(ms);
                                                    t.OldCnmtBytes = ms.ToArray();
                                                    t.OldCnmtFileName = f.Name;
                                                    break;
                                                }
                                            }
                                        }
                                    }
                                    catch { }
                                }
                                else if ((nca.Header.ContentType == NcaContentType.Control || (byte)nca.Header.ContentType == 2) && isGameOrPatchTid)
                                {
                                    if (!allGameTargets.TryGetValue(ncaTid, out var t))
                                    {
                                        t = new ControlPatchTarget { TitleId = ncaTid };
                                        allGameTargets[ncaTid] = t;
                                    }
                                    t.OldControlEntryName = name;

                                    string pairRomfsDir = Path.Combine(tempDir, $"romfs_{ncaTid}");
                                    Directory.CreateDirectory(pairRomfsDir);
                                    if (TryExtractControlRomfsFromNca(nca, pairRomfsDir, ct) && fallbackCtrlRomfsDir == null)
                                    {
                                        fallbackCtrlRomfsDir = pairRomfsDir;
                                    }
                                }
                            }
                            catch { }
                        }
                    }

                    foreach (var kvp in allGameTargets)
                    {
                        string tidBase = TitleIdHelper.NormalizeBaseTitleIdHex(kvp.Key);
                        if (string.Equals(tidBase, targetBaseTid, StringComparison.OrdinalIgnoreCase) &&
                            (kvp.Value.OldControlEntryName != null || kvp.Value.OldCnmtBytes != null))
                        {
                            patchTargets[kvp.Key] = kvp.Value;
                        }
                    }
                }

                if (patchTargets.Count == 0)
                {
                    patchTargets[targetTitleId] = new ControlPatchTarget { TitleId = targetTitleId };
                }

                string titleVersionHex = "0x0";
                if (File.Exists(targetNspPath))
                {
                    try
                    {
                        var pInfo = App.SwitchFormat.ParseNsp(targetNspPath);
                        if (!string.IsNullOrEmpty(pInfo.Version) && uint.TryParse(pInfo.Version, out uint parsedV))
                        {
                            titleVersionHex = $"0x{parsedV:X}";
                        }
                    }
                    catch { }
                }

                // 3. Для каждой цели (Base ...000 и/или Update ...800) собираем новый Control NCA и обновлённый Meta NCA
                var builtResults = new List<BuiltControlPatchResult>();
                foreach (var pair in patchTargets.Values.OrderBy(t => t.TitleId, StringComparer.OrdinalIgnoreCase))
                {
                    string pairRomfsDir = Path.Combine(tempDir, $"romfs_{pair.TitleId}");
                    string pairCtrlOutDir = Path.Combine(tempDir, $"out_ctrl_{pair.TitleId}");
                    string pairMetaOutDir = Path.Combine(tempDir, $"out_meta_{pair.TitleId}");
                    Directory.CreateDirectory(pairRomfsDir);
                    Directory.CreateDirectory(pairCtrlOutDir);
                    Directory.CreateDirectory(pairMetaOutDir);

                    if (!Directory.EnumerateFileSystemEntries(pairRomfsDir).Any() &&
                        !string.IsNullOrEmpty(fallbackCtrlRomfsDir) &&
                        Directory.Exists(fallbackCtrlRomfsDir))
                    {
                        foreach (string fPath in Directory.GetFiles(fallbackCtrlRomfsDir, "*", SearchOption.AllDirectories))
                        {
                            string rel = Path.GetRelativePath(fallbackCtrlRomfsDir, fPath);
                            string dst = Path.Combine(pairRomfsDir, rel);
                            Directory.CreateDirectory(Path.GetDirectoryName(dst)!);
                            File.Copy(fPath, dst, true);
                        }
                    }

                    PrepareControlRomfsDirectory(pairRomfsDir, fallbackNacpBytes, model);

                    string hacpackArgs = $"-k \"{keysFile}\" --type nca --ncatype control --titleid {pair.TitleId} --romfsdir \"{pairRomfsDir}\" -o \"{pairCtrlOutDir}\"";
                    App.Logger.Log($"[ControlEditor] Сборка Control NCA ({pair.TitleId}): hacpack {hacpackArgs}", LogLevel.Info);
                    App.RunOnUI(() => task.LogDetails += $"\n🎨 [ControlEditor] Сборка кастомного Control NCA ({pair.TitleId})...");

                    int exitCode = await ExternalProcessRunner.RunAsync(
                        _hacpackExe,
                        hacpackArgs,
                        tempDir,
                        task,
                        ct
                    );

                    if (exitCode != 0)
                    {
                        App.Logger.Log($"[ControlEditor] Ошибка hacpack ({pair.TitleId}): exit code {exitCode}", LogLevel.Warning);
                        if (patchTargets.Count == 1) return false;
                        continue;
                    }

                    var producedNcas = Directory.GetFiles(pairCtrlOutDir, "*.nca");
                    if (producedNcas.Length == 0)
                    {
                        App.Logger.Log($"[ControlEditor] hacpack не создал NCA файл для {pair.TitleId}", LogLevel.Warning);
                        if (patchTargets.Count == 1) return false;
                        continue;
                    }

                    string newControlNca = producedNcas[0];
                    string newControlNcaName = Path.GetFileName(newControlNca);
                    string? newMetaNca = null;
                    string? newMetaNcaName = null;

                    if (File.Exists(targetNspPath) && pair.OldCnmtBytes != null)
                    {
                        try
                        {
                            byte[] cnmtBuffer = (byte[])pair.OldCnmtBytes.Clone();
                            using var ms = new MemoryStream(cnmtBuffer);
                            var cnmt = new LibHac.Tools.Ncm.Cnmt(ms);
                            int contentOffset = 0x20 + cnmt.TableOffset;

                            byte[] newControlSha256 = SHA256.HashData(File.ReadAllBytes(newControlNca));
                            byte[] newControlNcaId = newControlSha256.Take(16).ToArray();
                            long newControlSize = new FileInfo(newControlNca).Length;

                            string? oldControlNcaIdHex = pair.OldControlEntryName != null && pair.OldControlEntryName.Length >= 32
                                ? pair.OldControlEntryName.Substring(0, 32)
                                : null;

                            int firstControlIndex = -1;
                            int matchedControlIndex = -1;
                            for (int i = 0; i < cnmt.ContentEntries.Length; i++)
                            {
                                var ce = cnmt.ContentEntries[i];
                                if (ce.Type == LibHac.Ncm.ContentType.Control)
                                {
                                    if (firstControlIndex < 0) firstControlIndex = i;
                                    string ceNcaIdHex = Convert.ToHexString(ce.NcaId);
                                    if (oldControlNcaIdHex == null || ceNcaIdHex.Equals(oldControlNcaIdHex, StringComparison.OrdinalIgnoreCase))
                                    {
                                        matchedControlIndex = i;
                                        break;
                                    }
                                }
                            }
                            if (matchedControlIndex < 0)
                                matchedControlIndex = firstControlIndex;

                            if (matchedControlIndex >= 0)
                            {
                                int entryOffset = contentOffset + matchedControlIndex * 0x38;
                                Array.Copy(newControlSha256, 0, cnmtBuffer, entryOffset, 32);
                                Array.Copy(newControlNcaId, 0, cnmtBuffer, entryOffset + 32, 16);
                                byte[] sizeBytes = BitConverter.GetBytes(newControlSize);
                                Array.Copy(sizeBytes, 0, cnmtBuffer, entryOffset + 48, 6);

                                string cnmtFileName = !string.IsNullOrWhiteSpace(pair.OldCnmtFileName)
                                    ? pair.OldCnmtFileName
                                    : $"updated_{pair.TitleId}.cnmt";
                                string updatedCnmtPath = Path.Combine(tempDir, cnmtFileName);
                                File.WriteAllBytes(updatedCnmtPath, cnmtBuffer);

                                string titleTypeStr = "application";
                                if (cnmt.Type == LibHac.Ncm.ContentMetaType.AddOnContent) titleTypeStr = "addon";
                                else if (cnmt.Type == LibHac.Ncm.ContentMetaType.SystemProgram) titleTypeStr = "systemprogram";
                                else if (cnmt.Type == LibHac.Ncm.ContentMetaType.SystemData) titleTypeStr = "systemdata";

                                string metaArgs = $"-k \"{keysFile}\" --type nca --ncatype meta --titleid {pair.TitleId} --titletype {titleTypeStr} --titleversion 0x{cnmt.TitleVersion.Version:x} --cnmt \"{updatedCnmtPath}\" -o \"{pairMetaOutDir}\"";
                                int metaCode = await ExternalProcessRunner.RunAsync(
                                    _hacpackExe,
                                    metaArgs,
                                    tempDir,
                                    task,
                                    ct
                                );

                                if (metaCode == 0)
                                {
                                    var metaNcas = Directory.GetFiles(pairMetaOutDir, "*.cnmt.nca");
                                    if (metaNcas.Length > 0)
                                    {
                                        if (ValidateMetaNca(metaNcas[0]))
                                        {
                                            newMetaNca = metaNcas[0];
                                            newMetaNcaName = Path.GetFileName(newMetaNca);
                                        }
                                        else
                                        {
                                            App.Logger.Log($"[ControlEditor] Предупреждение: сгенерированный Meta NCA ({pair.TitleId}) пуст! Откат к оригинальному Meta NCA.", LogLevel.Warning);
                                        }
                                    }
                                }
                            }
                        }
                        catch (Exception ex)
                        {
                            App.Logger.Log($"[ControlEditor] Ошибка прямого обновления CNMT ({pair.TitleId}): {ex.Message}", LogLevel.Warning);
                        }
                    }

                    // Резервный (fallback) путь через hacpack --programnca для базовой игры (если прямой CNMT не был найден)
                    if (newMetaNca == null &&
                        File.Exists(targetNspPath) &&
                        pair.OldCnmtBytes == null &&
                        pair.TitleId.EndsWith("000", StringComparison.OrdinalIgnoreCase) &&
                        progNcaEntryName != null)
                    {
                        string extractedProgNca = Path.Combine(tempDir, $"extracted_prog_{pair.TitleId}.nca");
                        try
                        {
                            using var srcContainer = SwitchContainerHandle.Open(targetNspPath);
                            using var ef = OpenFileSafe(srcContainer.FileSystem, "/" + progNcaEntryName);
                            using var ps = ef.AsStream();
                            using var fs = new FileStream(extractedProgNca, FileMode.Create, FileAccess.Write);
                            ps.CopyTo(fs);
                        }
                        catch { }

                        if (File.Exists(extractedProgNca))
                        {
                            string metaArgs = $"-k \"{keysFile}\" --type nca --ncatype meta --titleid {pair.TitleId} --titletype application --titleversion {titleVersionHex} --programnca \"{extractedProgNca}\" --controlnca \"{newControlNca}\" -o \"{pairMetaOutDir}\"";
                            int metaCode = await ExternalProcessRunner.RunAsync(
                                _hacpackExe,
                                metaArgs,
                                tempDir,
                                task,
                                ct
                            );

                            if (metaCode == 0)
                            {
                                var metaNcas = Directory.GetFiles(pairMetaOutDir, "*.cnmt.nca");
                                if (metaNcas.Length > 0 && ValidateMetaNca(metaNcas[0]))
                                {
                                    newMetaNca = metaNcas[0];
                                    newMetaNcaName = Path.GetFileName(newMetaNca);
                                }
                            }
                        }
                    }

                    builtResults.Add(new BuiltControlPatchResult
                    {
                        TitleId = pair.TitleId,
                        OldControlEntryName = pair.OldControlEntryName,
                        NewControlNcaPath = newControlNca,
                        NewControlNcaName = newControlNcaName,
                        OldMetaEntryName = pair.OldMetaEntryName,
                        NewMetaNcaPath = newMetaNca,
                        NewMetaNcaName = newMetaNcaName
                    });
                }

                if (builtResults.Count == 0)
                {
                    App.Logger.Log("[ControlEditor] Не удалось собрать ни одного Control NCA", LogLevel.Warning);
                    return false;
                }

                // 4. Замена всех обновлённых Control NCA и Meta NCA в targetNspPath (NSP / NSZ / XCI) за один проход
                if (File.Exists(targetNspPath))
                {
                    var removedEntryNames = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
                    var patchedTidList = new List<string>();
                    var newControlNames = new HashSet<string>(StringComparer.OrdinalIgnoreCase);

                    foreach (var br in builtResults)
                    {
                        patchedTidList.Add(br.TitleId);
                        newControlNames.Add(br.NewControlNcaName);
                        if (!string.IsNullOrEmpty(br.OldControlEntryName))
                            removedEntryNames.Add(br.OldControlEntryName);
                        if (!string.IsNullOrEmpty(br.OldMetaEntryName) && !string.IsNullOrEmpty(br.NewMetaNcaPath))
                            removedEntryNames.Add(br.OldMetaEntryName);
                    }

                    await Task.Run(async () =>
                    {
                        bool isTargetXci = targetNspPath.EndsWith(".xci", StringComparison.OrdinalIgnoreCase);
                        string? targetDir = Path.GetDirectoryName(targetNspPath);
                        string patchWorkDir = (!string.IsNullOrWhiteSpace(targetDir) && Directory.Exists(targetDir)) ? targetDir : tempDir;
                        string patchSuffix = Guid.NewGuid().ToString("N").Substring(0, 8);
                        string tempPatchedNsp = Path.Combine(patchWorkDir, $".storm_ctrl_patch_{patchSuffix}.tmp");
                        string? tempPatchedXci = null;

                        try
                        {
                            try
                            {
                                using (File.Create(tempPatchedNsp)) { }
                            }
                            catch
                            {
                                patchWorkDir = tempDir;
                                tempPatchedNsp = Path.Combine(tempDir, "patched_target.nsp");
                            }

                            var pfsBuilder = new PartitionFileSystemBuilder();

                            using (var srcContainer = SwitchContainerHandle.Open(targetNspPath))
                            {
                                IFileSystem srcPfs = srcContainer.FileSystem;
                                var openedFiles = new List<IFile>();
                                var openedStreams = new List<FileStream>();
                                var entryDict = new Dictionary<string, IStorage>(StringComparer.OrdinalIgnoreCase);

                                try
                                {
                                    foreach (var entry in srcPfs.EnumerateEntries())
                                    {
                                        if (entry.Type == DirectoryEntryType.Directory) continue;
                                        string name = entry.Name;

                                        bool isRemoved = removedEntryNames.Contains(name);
                                        if (!isRemoved && name.EndsWith(".cnmt.xml", StringComparison.OrdinalIgnoreCase))
                                        {
                                            isRemoved = patchedTidList.Any(tid => name.Contains(tid, StringComparison.OrdinalIgnoreCase));
                                        }

                                        if (isRemoved) continue;

                                        var oldFile = OpenFileSafe(srcPfs, "/" + name);
                                        openedFiles.Add(oldFile);
                                        entryDict[name] = oldFile.AsStorage();
                                    }

                                    foreach (var br in builtResults)
                                    {
                                        if (!string.IsNullOrEmpty(br.NewMetaNcaPath) && !string.IsNullOrEmpty(br.NewMetaNcaName) && File.Exists(br.NewMetaNcaPath))
                                        {
                                            var metaStream = new FileStream(br.NewMetaNcaPath, FileMode.Open, FileAccess.Read, FileShare.ReadWrite | FileShare.Delete);
                                            openedStreams.Add(metaStream);
                                            entryDict[br.NewMetaNcaName] = metaStream.AsStorage();
                                        }

                                        var controlStream = new FileStream(br.NewControlNcaPath, FileMode.Open, FileAccess.Read, FileShare.ReadWrite | FileShare.Delete);
                                        openedStreams.Add(controlStream);
                                        entryDict[br.NewControlNcaName] = controlStream.AsStorage();
                                    }

                                    // Сортируем файлы в строгом порядке Nintendo Switch PFS0:
                                    // 0: Meta (CNMT) -> 1: Control -> 2: Program -> 3: Manual -> 50: DLC -> 90: Tickets/Certs
                                    var ordered = entryDict.OrderBy(kvp =>
                                    {
                                        string lower = kvp.Key.ToLowerInvariant();
                                        if (lower.EndsWith(".tik")) return 90;
                                        if (lower.EndsWith(".cert")) return 91;
                                        if (lower.EndsWith(".cnmt.nca") || lower.EndsWith(".cnmt.xml")) return 0;
                                        if (newControlNames.Contains(kvp.Key) || lower.Contains("control")) return 1;
                                        if (lower.Contains("program") || lower.EndsWith(".ncz")) return 2;
                                        if (lower.Contains("manual")) return 3;
                                        return 5;
                                    }).ThenBy(kvp => kvp.Key, StringComparer.OrdinalIgnoreCase);

                                    foreach (var kvp in ordered)
                                    {
                                        pfsBuilder.AddFile(kvp.Key, new StorageFile(new SafeStorageWrapper(kvp.Value), OpenMode.Read));
                                    }

                                    using (var builtPfs = pfsBuilder.Build(PartitionFileSystemType.Standard))
                                    {
                                        builtPfs.GetSize(out long totalSize).ThrowIfFailure();

                                        using (var destStream = new FileStream(tempPatchedNsp, FileMode.Create, FileAccess.Write, FileShare.None, 32 * 1024 * 1024, FileOptions.SequentialScan))
                                        {
                                            long remaining = totalSize;
                                            long offset = 0;
                                            byte[] buffer = new byte[32 * 1024 * 1024];

                                            while (remaining > 0)
                                            {
                                                ct.ThrowIfCancellationRequested();
                                                int toRead = (int)Math.Min(buffer.Length, remaining);
                                                builtPfs.Read(offset, buffer.AsSpan(0, toRead)).ThrowIfFailure();
                                                destStream.Write(buffer, 0, toRead);
                                                offset += toRead;
                                                remaining -= toRead;
                                            }
                                        }
                                    }
                                }
                                finally
                                {
                                    foreach (var f in openedFiles) try { f.Dispose(); } catch { }
                                    foreach (var s in openedStreams) try { s.Dispose(); } catch { }
                                }
                            }

                            string finalPatchedFile = tempPatchedNsp;
                            if (isTargetXci)
                            {
                                tempPatchedXci = Path.Combine(patchWorkDir, $".storm_ctrl_xci_{patchSuffix}.tmp");
                                Core.NCA.StormXciBuilder.BuildXciFromPfs0(tempPatchedNsp, tempPatchedXci, App.Keys.CurrentKeyset);
                                finalPatchedFile = tempPatchedXci;
                            }

                            await SafeFileOperations.SafeMoveOrReplaceFileAsync(finalPatchedFile, targetNspPath, task, ct);
                        }
                        finally
                        {
                            SafeFileOperations.SafeDeleteFile(tempPatchedNsp);
                            if (!string.IsNullOrEmpty(tempPatchedXci))
                                SafeFileOperations.SafeDeleteFile(tempPatchedXci);
                        }
                    }, ct);
                }

                App.RunOnUI(() => task.LogDetails += $"\n✅ [ControlEditor] Кастомные метаданные и иконка успешно интегрированы (обновлено Control NCA: {builtResults.Count})!");
                return true;
            }
            catch (Exception ex)
            {
                App.Logger.Log($"[ControlEditor] Ошибка применения метаданных: {ex.Message}", LogLevel.Error);
                App.RunOnUI(() => task.LogDetails += $"\n⚠️ [ControlEditor] Ошибка интеграции метаданных: {ex.Message}");
                return false;
            }
            finally
            {
                TempCleanupService.ForceDeleteDirectory(tempDir);
            }
        }

        internal static byte[] PatchNacpBytes(byte[]? existingNacp, GameMetadataEditModel model)
        {
            bool hasExistingNacp = existingNacp != null && existingNacp.Length >= 0x4000;
            byte[] nacpData = hasExistingNacp
                ? NacpTitleHelper.EnsureUncompressedNacp(existingNacp!)
                : new byte[0x4000];

            string origEng = Encoding.UTF8.GetString(nacpData, 0, 0x200).TrimEnd('\0');
            string origRus = Encoding.UTF8.GetString(nacpData, 11 * 0x300, 0x200).TrimEnd('\0');
            string origPub = Encoding.UTF8.GetString(nacpData, 0x200, 0x100).TrimEnd('\0');
            if (string.IsNullOrEmpty(origPub))
            {
                for (int i = 0; i < 16; i++)
                {
                    string sp = Encoding.UTF8.GetString(nacpData, i * 0x300 + 0x200, 0x100).TrimEnd('\0');
                    if (!string.IsNullOrEmpty(sp)) { origPub = sp; break; }
                }
            }

            if (!string.IsNullOrEmpty(model.TitleNameEnglish) && (!hasExistingNacp || !string.Equals(model.TitleNameEnglish, origEng, StringComparison.Ordinal)))
            {
                byte[] engBytes = Encoding.UTF8.GetBytes(model.TitleNameEnglish);
                if (!hasExistingNacp)
                {
                    for (int i = 0; i < 16; i++)
                    {
                        if (i == 11 && !string.IsNullOrEmpty(model.TitleNameRussian)) continue;
                        Array.Clear(nacpData, i * 0x300, 0x200);
                        Array.Copy(engBytes, 0, nacpData, i * 0x300, Math.Min(engBytes.Length, 0x1FF));
                    }
                }
                else
                {
                    Array.Clear(nacpData, 0, 0x200);
                    Array.Copy(engBytes, 0, nacpData, 0, Math.Min(engBytes.Length, 0x1FF));
                    string brEng = Encoding.UTF8.GetString(nacpData, 1 * 0x300, 0x200).TrimEnd('\0');
                    if (string.IsNullOrEmpty(brEng) || string.Equals(brEng, origEng, StringComparison.Ordinal))
                    {
                        Array.Clear(nacpData, 1 * 0x300, 0x200);
                        Array.Copy(engBytes, 0, nacpData, 1 * 0x300, Math.Min(engBytes.Length, 0x1FF));
                    }
                }
            }

            if (!string.IsNullOrEmpty(model.TitleNameRussian) && (!hasExistingNacp || !string.Equals(model.TitleNameRussian, origRus, StringComparison.Ordinal)))
            {
                byte[] rusBytes = Encoding.UTF8.GetBytes(model.TitleNameRussian);
                Array.Clear(nacpData, 11 * 0x300, 0x200);
                Array.Copy(rusBytes, 0, nacpData, 11 * 0x300, Math.Min(rusBytes.Length, 0x1FF));
            }

            string? pubToWrite = !string.IsNullOrEmpty(model.Publisher)
                ? model.Publisher
                : (!string.IsNullOrEmpty(origPub) ? origPub : (!hasExistingNacp ? "Nintendo" : null));

            if (!string.IsNullOrEmpty(pubToWrite))
            {
                bool pubChanged = !hasExistingNacp || !string.Equals(pubToWrite, origPub, StringComparison.Ordinal);
                byte[] pubBytes = Encoding.UTF8.GetBytes(pubToWrite);
                for (int i = 0; i < 16; i++)
                {
                    string slotTitle = Encoding.UTF8.GetString(nacpData, i * 0x300, 0x200).TrimEnd('\0');
                    string slotPub = Encoding.UTF8.GetString(nacpData, i * 0x300 + 0x200, 0x100).TrimEnd('\0');
                    bool needsMissingPubFill = !string.IsNullOrEmpty(slotTitle) && string.IsNullOrEmpty(slotPub);
                    bool shouldUpdatePub = needsMissingPubFill ||
                        (pubChanged && (!hasExistingNacp || i == 0 || i == 11 || !string.IsNullOrEmpty(slotTitle) || !string.IsNullOrEmpty(slotPub)));
                    if (shouldUpdatePub)
                    {
                        Array.Clear(nacpData, i * 0x300 + 0x200, 0x100);
                        Array.Copy(pubBytes, 0, nacpData, i * 0x300 + 0x200, Math.Min(pubBytes.Length, 0xFF));
                    }
                }
            }

            return nacpData;
        }

        private static void ExtractVirtualFsToDisk(IFileSystem fs, string subPath, string destinationDirectory, CancellationToken ct)
        {
            Directory.CreateDirectory(destinationDirectory);
            foreach (var entry in fs.EnumerateEntries(subPath, "*"))
            {
                ct.ThrowIfCancellationRequested();
                string destPath = Path.Combine(destinationDirectory, entry.Name);
                if (entry.Type == DirectoryEntryType.Directory)
                {
                    ExtractVirtualFsToDisk(fs, entry.FullPath, destPath, ct);
                }
                else
                {
                    using var f = OpenFileSafe(fs, entry.FullPath);
                    using var fsOut = new FileStream(destPath, FileMode.Create, FileAccess.Write, FileShare.None);
                    f.AsStream().CopyTo(fsOut);
                }
            }
        }
    }
}
