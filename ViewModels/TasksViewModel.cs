using System;
using System.CodeDom.Compiler;
using System.Collections.Generic;
using System.Collections.ObjectModel;
using System.Diagnostics;
using System.Diagnostics.CodeAnalysis;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Text.RegularExpressions;
using System.Threading;
using System.Threading.Tasks;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.ComponentModel.__Internals;
using CommunityToolkit.Mvvm.Input;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Media.Imaging;
using StormSwitchBox.Models;
using StormSwitchBox.Services;
using LibHac.FsSystem;
using LibHac.Tools.FsSystem;
using WinRT;
using WinRT.StormSwitchBoxVtableClasses;
using Windows.Storage.Streams;

namespace StormSwitchBox.ViewModels;

public partial class TasksViewModel : ObservableObject
{
	public static readonly string[] FormatNames = new string[] { "NSP", "NSZ", "XCI", "XCZ", "NUP", "NSP + NSZ", "XCI + XCZ" };
	public static readonly string[] FormatNames3ds = new string[]
	{
		"BCCI", "BCXI", "BCIA", "ZCCI", "ZCXI", "ZCIA", "Z3DSX", "Z3DS",
		"Z3DS (Авто)", "CCI", "3DS", "CXI", "CIA", "3DSX", "3DS + CIA", "3DS + ZCCI"
	};

	private static readonly HashSet<string> GameExtensions = new HashSet<string>(StringComparer.OrdinalIgnoreCase) 
	{ 
		".NSP", ".XCI", ".NSZ", ".XCZ", ".NUP",
		".3DS", ".CCI", ".CIA", ".CXI", ".CFA", ".APP", ".3DSX", ".ELF", ".AXF", ".ARTIC",
		".ZCCI", ".ZCXI", ".ZCIA", ".Z3DSX", ".Z3DS",
		".BCCI", ".BCXI", ".BCIA",
		".NPDM", ".NSO", ".NACP", ".NCA", ".NCZ" 
	};

	private string _selectedFormat = "NSZ";
	private int _selectedFormatIndex = 1;

	private int _selectedFormatIndex3ds = 0;
	public int SelectedFormatIndex3ds
	{
		get => _selectedFormatIndex3ds;
		set
		{
			if (SetProperty(ref _selectedFormatIndex3ds, value))
			{
				if (value >= 0 && value < FormatNames3ds.Length)
				{
					App.Settings.Current.SelectedFormatIndex3ds = value;
					App.Settings.Current.DefaultFormat3ds = FormatNames3ds[value];
					OnPropertyChanged(nameof(SelectedFormat3dsGuideText));
					_ = App.Settings.SaveAsync();
				}
			}
		}
	}

	public string SelectedFormat3dsGuideText
	{
		get
		{
			string fmt = FormatNames3ds[Math.Clamp(_selectedFormatIndex3ds, 0, FormatNames3ds.Length - 1)];
			bool isRu = string.Equals(App.Localization?.CurrentLanguage, "ru", StringComparison.OrdinalIgnoreCase);
			return ThreeDsFormatCatalog.BuildTooltipText(fmt, isRu);
		}
	}

	private int _selectedPlatform = 0; // 0 = Switch, 1 = 3DS
	public int SelectedPlatform
	{
		get => _selectedPlatform;
		set
		{
			if (SetProperty(ref _selectedPlatform, value))
			{
				OnPropertyChanged(nameof(IsSwitchPlatformVisible));
				OnPropertyChanged(nameof(IsSwitch2PlatformVisible));
				OnPropertyChanged(nameof(Is3dsPlatformVisible));
				OnPropertyChanged(nameof(CurrentPlatformLabel));
				App.Settings.Current.SelectedPlatformIndex = value;
				_ = App.Settings.SaveAsync();
			}
		}
	}

	public bool IsSwitchPlatformVisible => SelectedPlatform == 0 || SelectedPlatform == 1;
	public bool IsSwitch2PlatformVisible => SelectedPlatform == 1;
	public bool Is3dsPlatformVisible => SelectedPlatform == 2;
	public string CurrentPlatformLabel => SelectedPlatform switch
	{
		1 => "Nintendo Switch 2",
		2 => "Nintendo 3DS",
		_ => "Nintendo Switch"
	};

	public void TogglePlatform()
	{
		SelectedPlatform = (SelectedPlatform + 1) % 3;
	}

	private string _currentPageType = "Multi";

	private bool _isProcessingQueue = false;

	[GeneratedCode("CommunityToolkit.Mvvm.SourceGenerators.RelayCommandGenerator", "8.2.0.0")]
	private RelayCommand<ProcessingTask>? deleteTaskCommand;

	[GeneratedCode("CommunityToolkit.Mvvm.SourceGenerators.RelayCommandGenerator", "8.2.0.0")]
	private RelayCommand? clearTasksCommand;

	[GeneratedCode("CommunityToolkit.Mvvm.SourceGenerators.RelayCommandGenerator", "8.2.0.0")]
	private RelayCommand? stopAllTasksCommand;

	[GeneratedCode("CommunityToolkit.Mvvm.SourceGenerators.RelayCommandGenerator", "8.2.0.0")]
	private RelayCommand? startAllTasksCommand;

	public ObservableCollection<ProcessingTask> Tasks { get; } = new ObservableCollection<ProcessingTask>();

	public ObservableCollection<ProcessingTask> VerifyTasks { get; } = new ObservableCollection<ProcessingTask>();

	public bool IsAnyTaskRunning => Tasks.Any((ProcessingTask t) => t.IsRunning) || VerifyTasks.Any((ProcessingTask t) => t.IsRunning);

	[GeneratedCode("CommunityToolkit.Mvvm.SourceGenerators.ObservablePropertyGenerator", "8.2.0.0")]
	[ExcludeFromCodeCoverage]
	public string SelectedFormat
	{
		get => _selectedFormat;
		set
		{
			if (SetProperty(ref _selectedFormat, value))
			{
				if (!string.IsNullOrEmpty(value))
				{
					int idx = Array.IndexOf(FormatNames, value.ToUpperInvariant());
					if (idx >= 0 && _selectedFormatIndex != idx)
					{
						_selectedFormatIndex = idx;
						OnPropertyChanged(nameof(SelectedFormatIndex));
						App.Settings.Current.SelectedFormatIndex = idx;
						_ = App.Settings.SaveAsync();
					}
				}
			}
		}
	}

	public int SelectedFormatIndex
	{
		get => _selectedFormatIndex;
		set
		{
			if (SetProperty(ref _selectedFormatIndex, value))
			{
				if (value >= 0 && value < FormatNames.Length)
				{
					App.Settings.Current.SelectedFormatIndex = value;
					_ = App.Settings.SaveAsync();
					SelectedFormat = FormatNames[value];
				}
			}
		}
	}

	[GeneratedCode("CommunityToolkit.Mvvm.SourceGenerators.RelayCommandGenerator", "8.2.0.0")]
	[ExcludeFromCodeCoverage]
	public IRelayCommand<ProcessingTask> DeleteTaskCommand => deleteTaskCommand ?? (deleteTaskCommand = new RelayCommand<ProcessingTask>(DeleteTask));

	[GeneratedCode("CommunityToolkit.Mvvm.SourceGenerators.RelayCommandGenerator", "8.2.0.0")]
	[ExcludeFromCodeCoverage]
	public IRelayCommand ClearTasksCommand => clearTasksCommand ?? (clearTasksCommand = new RelayCommand(ClearTasks));

	[GeneratedCode("CommunityToolkit.Mvvm.SourceGenerators.RelayCommandGenerator", "8.2.0.0")]
	[ExcludeFromCodeCoverage]
	public IRelayCommand StopAllTasksCommand => stopAllTasksCommand ?? (stopAllTasksCommand = new RelayCommand(StopAllTasks));

	[GeneratedCode("CommunityToolkit.Mvvm.SourceGenerators.RelayCommandGenerator", "8.2.0.0")]
	[ExcludeFromCodeCoverage]
	public IRelayCommand StartAllTasksCommand => startAllTasksCommand ?? (startAllTasksCommand = new RelayCommand(StartAllTasks));

	private volatile bool _isDirty;
	private static readonly SemaphoreSlim _persistSemaphore = new(1, 1);
	private static readonly System.Text.Json.JsonSerializerOptions _persistJsonOptions = new() { WriteIndented = false };
	private int _persistRequestVersion;
	private int _persistLoopActive;
	private bool _lastAnyTaskRunning;

	public TasksViewModel()
	{
		int selectedFormatIndex = App.Settings.Current.SelectedFormatIndex;
		if (selectedFormatIndex >= 0 && selectedFormatIndex < FormatNames.Length)
		{
			_selectedFormatIndex = selectedFormatIndex;
			_selectedFormat = FormatNames[selectedFormatIndex];
		}
		string savedDef3ds = App.Settings.Current.DefaultFormat3ds ?? "BCCI";
		int strMatch3ds = Array.FindIndex(FormatNames3ds, f => string.Equals(f, savedDef3ds, StringComparison.OrdinalIgnoreCase));
		_selectedFormatIndex3ds = strMatch3ds >= 0
			? strMatch3ds
			: Math.Clamp(App.Settings.Current.SelectedFormatIndex3ds, 0, FormatNames3ds.Length - 1);
		_selectedPlatform = Math.Clamp(App.Settings.Current.SelectedPlatformIndex, 0, 2);

		Tasks.CollectionChanged += (_, _) => _isDirty = true;

		int autoSaveTicks = 0;
		DispatcherTimer dispatcherTimer = new DispatcherTimer
		{
			Interval = TimeSpan.FromMilliseconds(500.0)
		};
		dispatcherTimer.Tick += delegate
		{
			bool anyRunning = Tasks.Any(t => t.IsRunning);
			if (anyRunning != _lastAnyTaskRunning)
			{
				_lastAnyTaskRunning = anyRunning;
				OnPropertyChanged("IsAnyTaskRunning");
			}
			autoSaveTicks++;
			if (autoSaveTicks % 10 == 0 && (anyRunning || _isDirty)) // Каждые 5 секунд автосохранение состояния при изменениях
			{
				SavePersistedTasks();
			}
		};
		dispatcherTimer.Start();

		LoadPersistedTasks();

		App.Localization.LanguageChanged += () =>
		{
			App.RunOnUI(() =>
			{
				foreach (var t in Tasks) t.NotifyLocalizationChanged();
				foreach (var t in VerifyTasks) t.NotifyLocalizationChanged();
				OnPropertyChanged(nameof(CurrentPlatformLabel));
			});
		};
	}

	public void SetPageType(string pageType)
	{
		_currentPageType = pageType;
		App.Logger.Log("Переход в раздел: " + pageType, LogLevel.Debug);
	}

	private async Task<SwitchFormatInfo> GetInternalTitleInfoAsync(string filePath)
	{
		return await Task.Run(delegate
		{
			if (string.Equals(Path.GetExtension(filePath), ".nup", StringComparison.OrdinalIgnoreCase) || NupContainerService.IsNupFile(filePath))
			{
				try
				{
					if (NupContainerService.TryExtractIconAndMetadata(filePath, out var nupIcon, out var nupTid, out var nupName, out var nupVer))
					{
						return new SwitchFormatInfo
						{
							TitleId = nupTid ?? "0000000000000000",
							ContentType = "Application",
							Version = nupVer ?? "1.0.0",
							GameName = nupName ?? Path.GetFileNameWithoutExtension(filePath),
							Publisher = "Nintendo",
							IconBytes = nupIcon
						};
					}

					var nupInfo = NupContainerService.InspectNupFile(filePath);
					if (nupInfo != null)
					{
						return new SwitchFormatInfo
						{
							TitleId = nupInfo.TitleId,
							ContentType = nupInfo.ContentType,
							Version = nupInfo.Version,
							GameName = nupInfo.GameName,
							Publisher = nupInfo.Publisher,
							IconBytes = nupInfo.IconBytes
						};
					}
				}
				catch { }
			}

			if (Nintendo3dsService.Is3dsExtension(Path.GetExtension(filePath)))
			{
				try
				{
					var n3ds = App.Nintendo3ds.Parse3dsFile(filePath);
					return new SwitchFormatInfo
					{
						TitleId = n3ds.TitleId,
						ContentType = n3ds.ContentType,
						Version = n3ds.Version,
						GameName = n3ds.GameName,
						Publisher = n3ds.Publisher,
						IconBytes = n3ds.IconBytes
					};
				}
				catch
				{
				}
			}

			try
			{
				SwitchFormatInfo switchFormatInfo = App.SwitchFormat.ParseNsp(filePath);
				if (!string.IsNullOrEmpty(switchFormatInfo.TitleId))
				{
					switchFormatInfo.TitleId = switchFormatInfo.TitleId.ToUpper();
					return switchFormatInfo;
				}
			}
			catch
			{
			}
			Match match = Regex.Match(Path.GetFileName(filePath), "(?i)([0-9a-f]{16})");
			string? text = (match.Success ? match.Groups[1].Value.ToUpper() : null);
			string contentType = "Unknown";
			if (text != null && text.Length == 16)
			{
				contentType = (text.EndsWith("000") ? "Application" : ((!text.EndsWith("00")) ? "AddOnContent" : "Patch"));
			}
			return new SwitchFormatInfo
			{
				TitleId = (text ?? string.Empty),
				ContentType = contentType
			};
		});
	}

	private long CalculateSize(string path)
	{
		try
		{
			if (File.Exists(path))
			{
				return new FileInfo(path).Length;
			}
			if (Directory.Exists(path))
			{
				long num = 0L;
				foreach (string item in Directory.EnumerateFiles(path, "*.*", SearchOption.AllDirectories))
				{
					try
					{
						num += new FileInfo(item).Length;
					}
					catch
					{
					}
				}
				return num;
			}
		}
		catch
		{
		}
		return 0L;
	}

	private (bool hasRomFs, bool hasExeFs) CheckSpecialFolders(string path)
	{
		if (!Directory.Exists(path))
		{
			return (hasRomFs: false, hasExeFs: false);
		}
		bool item = Directory.Exists(Path.Combine(path, "romfs"));
		bool item2 = Directory.Exists(Path.Combine(path, "exefs")) || Directory.Exists(Path.Combine(path, "exefs_patches"));
		return (hasRomFs: item, hasExeFs: item2);
	}

	private bool IsGameFile(string path)
	{
		if (string.IsNullOrWhiteSpace(path)) return false;
		if (Directory.Exists(path))
		{
			try
			{
				return Directory.EnumerateFiles(path, "*.*", SearchOption.AllDirectories)
					.Any(f => GameExtensions.Contains(Path.GetExtension(f)));
			}
			catch { return false; }
		}
		return GameExtensions.Contains(Path.GetExtension(path));
	}

	private List<string> SafeGetGameFiles(string path)
	{
		var result = new List<string>();
		try
		{
			foreach (var file in Directory.EnumerateFiles(path))
			{
				result.Add(file);
			}
			foreach (var dir in Directory.EnumerateDirectories(path))
			{
				result.AddRange(SafeGetGameFiles(dir));
			}
		}
		catch (Exception ex)
		{
			App.Logger.Log($"Ошибка чтения директории {path}: {ex.Message}", LogLevel.Warning);
		}
		return result;
	}

	public static string GetSevenZipPath()
	{
		string[] candidatePaths = new[]
		{
			Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "tools", "7z.exe"),
			Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "..", "tools", "7z.exe"),
			Path.Combine(AppContext.BaseDirectory, "tools", "7z.exe"),
			Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "tools", "7z", "7za.exe"),
			Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles), "7-Zip", "7z.exe"),
			Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ProgramFilesX86), "7-Zip", "7z.exe")
		};

		foreach (var p in candidatePaths)
		{
			if (File.Exists(p)) return p;
		}

		return Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "tools", "7z.exe");
	}

	/// <summary>
	/// Автоматически находит и распаковывает архивы (.zip, .rar, .7z) с проверкой на уже распакованные
	/// </summary>
	private Task<List<string>> EnsureArchivesExtractedAsync(List<string> paths)
	{
		bool isHomebrew = _currentPageType == "Homebrew";
		return Task.Run(async () =>
		{
			var expandedPaths = new List<string>(paths);
			var archivesToProcess = new List<string>();

			foreach (var p in paths)
			{
				if (File.Exists(p))
				{
					string ext = Path.GetExtension(p).ToLowerInvariant();
					if (ext == ".zip" || ext == ".rar" || ext == ".7z")
						archivesToProcess.Add(p);
				}
				else if (Directory.Exists(p) && !isHomebrew)
				{
					try
					{
						var subArchives = Directory.EnumerateFiles(p, "*.*", SearchOption.AllDirectories)
							.Where(f => {
								string ext = Path.GetExtension(f).ToLowerInvariant();
								return ext == ".zip" || ext == ".rar" || ext == ".7z";
							});
						archivesToProcess.AddRange(subArchives);
					}
					catch { }
				}
			}

			foreach (var archive in archivesToProcess.Distinct(StringComparer.OrdinalIgnoreCase))
			{
				expandedPaths.RemoveAll(p => p.Equals(archive, StringComparison.OrdinalIgnoreCase));

				try
				{
					string archiveDir = Path.GetDirectoryName(archive) ?? "";
					string extractDir = Path.Combine(archiveDir, Path.GetFileNameWithoutExtension(archive));

					// Проверка: распакован ли архив уже ранее
					bool isAlreadyUnpacked = Directory.Exists(extractDir) && Directory.EnumerateFileSystemEntries(extractDir).Any();

					if (isAlreadyUnpacked)
					{
						App.Logger.Log($"ℹ️ Архив {Path.GetFileName(archive)} уже распакован в «{Path.GetFileName(extractDir)}» (пропуск повторного извлечения).", LogLevel.Info);
						if (!expandedPaths.Contains(extractDir, StringComparer.OrdinalIgnoreCase))
							expandedPaths.Add(extractDir);
						continue;
					}

					App.Logger.Log($"📦 Автораспаковка архива: {Path.GetFileName(archive)}...");
					bool extracted = false;
					string ext = Path.GetExtension(archive).ToLowerInvariant();

					if (ext == ".zip")
					{
						try
						{
							Directory.CreateDirectory(extractDir);
							ZipFile.ExtractToDirectory(archive, extractDir, overwriteFiles: true);
							extracted = true;
						}
						catch (Exception ex)
						{
							App.Logger.Log($"⚠️ Ошибка распаковки ZIP: {ex.Message}", LogLevel.Warning);
						}
					}

					if (!extracted)
					{
						string sevenZipPath = GetSevenZipPath();

						if (File.Exists(sevenZipPath))
						{
							try
							{
								Directory.CreateDirectory(extractDir);
								var proc = new Process();
								proc.StartInfo.FileName = sevenZipPath;
								proc.StartInfo.Arguments = $"x \"{archive}\" -o\"{extractDir}\" -y -aoa -mmt=on -bso0 -bsp0";
								proc.StartInfo.UseShellExecute = false;
								proc.StartInfo.CreateNoWindow = true;
								proc.Start();
								try { proc.PriorityClass = ProcessPriorityClass.BelowNormal; } catch { }
								await proc.WaitForExitAsync().ConfigureAwait(false);
								if (proc.ExitCode == 0) extracted = true;
							}
							catch (Exception ex)
							{
								App.Logger.Log($"⚠️ Ошибка распаковки через 7z.exe: {ex.Message}", LogLevel.Error);
							}
						}
						else
						{
							App.Logger.Log($"Для распаковки {ext} требуется наличие tools\\7z.exe", LogLevel.Warning);
						}
					}

					if (extracted)
					{
						App.Logger.Log($"✅ Архив {Path.GetFileName(archive)} успешно распакован в папку: «{Path.GetFileName(extractDir)}».", LogLevel.Success);
						if (!expandedPaths.Contains(extractDir, StringComparer.OrdinalIgnoreCase))
							expandedPaths.Add(extractDir);
					}
				}
				catch (Exception ex)
				{
					App.Logger.Log($"Ошибка обработки архива {Path.GetFileName(archive)}: {ex.Message}", LogLevel.Warning);
				}
			}

			return expandedPaths;
		});
	}

	public static string GetTitleGroupPrefix(string? titleId)
	{
		if (string.IsNullOrEmpty(titleId) || titleId.Length < 12)
			return titleId ?? string.Empty;
		if (titleId.Length == 16 && titleId.StartsWith("0004", StringComparison.OrdinalIgnoreCase))
			return "0004" + titleId.Substring(8, 8).ToUpperInvariant();
		return titleId.Substring(0, 12).ToUpperInvariant();
	}

	public static (bool hasRomFs, bool hasExeFs) InspectModDirectoryCapabilities(string dirPath)
	{
		if (!Directory.Exists(dirPath)) return (false, false);
		bool romFs = false;
		bool exeFs = false;
		try
		{
			string rootName = Path.GetFileName(dirPath).ToLowerInvariant();
			if (rootName == "romfs") romFs = true;
			if (rootName == "exefs" || rootName == "exefs_patches" || rootName == "cheats") exeFs = true;

			foreach (var sub in Directory.EnumerateDirectories(dirPath, "*", SearchOption.AllDirectories))
			{
				string subName = Path.GetFileName(sub).ToLowerInvariant();
				if (subName == "romfs") romFs = true;
				if (subName == "exefs" || subName == "exefs_patches" || subName == "cheats") exeFs = true;
			}
			foreach (var file in Directory.EnumerateFiles(dirPath, "*", SearchOption.AllDirectories))
			{
				string fn = Path.GetFileName(file).ToLowerInvariant();
				if (fn == "romfs.bin" || fn.EndsWith(".pak") || fn.EndsWith(".sarc.zs") || fn.EndsWith(".sarc") || fn.EndsWith(".zs")) romFs = true;
				if (fn == "code.bin" || fn == ".code" || fn.EndsWith(".ips") || fn.EndsWith(".bps") || fn.EndsWith(".pchtxt"))
					exeFs = true;
			}
			if (!romFs && !exeFs)
			{
				// Loose asset folder treated as RomFS mod
				romFs = true;
			}
		}
		catch { }
		return (romFs, exeFs);
	}

	public static bool IsModOrCheatDirectory(string dirPath)
	{
		if (!Directory.Exists(dirPath)) return false;

		if (Switch2DumpHelper.IsSwitch2OrExtractedGameDumpDirectory(dirPath))
			return false;

		// If this directory or any ancestor belongs to a Switch 2 dump, it is NOT a mod directory
		if (Switch2DumpHelper.FindAllSwitch2DumpRootDirectories(dirPath).Count > 0)
			return false;

		var parentDir = Directory.GetParent(dirPath);
		if (parentDir != null && (Switch2DumpHelper.IsSwitch2OrExtractedGameDumpDirectory(parentDir.FullName) ||
		    (parentDir.Parent != null && Switch2DumpHelper.IsSwitch2OrExtractedGameDumpDirectory(parentDir.Parent.FullName))))
			return false;

		// Если папка содержит игровые файлы (.nsp/.xci/.nsz/.xcz/3ds/cia и т.д.),
		// то это полноценная папка с игрой (возможно, с модами внутри), а не отдельная папка мода
		try
		{
			bool hasGames = Directory.EnumerateFiles(dirPath, "*", SearchOption.AllDirectories)
				.Any(f => GameExtensions.Contains(Path.GetExtension(f)));
			if (hasGames) return false;
		}
		catch { }

		string name = Path.GetFileName(dirPath).ToLowerInvariant();
		if (name == "romfs" || name == "exefs" || name == "exefs_patches" || name == "cheats" ||
		    name == "atmosphere" || name == "contents" || name == "luma" || name == "titles" || name == "load" || name == "mods")
			return true;
		if (name.Contains("cheat") || name.Contains("чит") || name.Contains("mod") || name.Contains("мод") ||
		    name.Contains("рус") || name.Contains("rus") || name.Contains("patch") || name.Contains("патч") || name.Contains("translation"))
			return true;
		try
		{
			var subs = Directory.GetDirectories(dirPath, "*", SearchOption.AllDirectories);
			foreach (var sub in subs)
			{
				string subName = Path.GetFileName(sub).ToLowerInvariant();
				if (subName == "romfs" || subName == "exefs" || subName == "exefs_patches" || subName == "cheats" ||
				    subName == "atmosphere" || subName == "contents" || subName == "luma" || subName == "titles")
					return true;
			}
			var files = Directory.GetFiles(dirPath, "*", SearchOption.AllDirectories);
			if (files.Any(f => f.EndsWith(".ips", StringComparison.OrdinalIgnoreCase) || 
			                   f.EndsWith(".bps", StringComparison.OrdinalIgnoreCase) ||
			                   f.EndsWith(".pchtxt", StringComparison.OrdinalIgnoreCase) ||
			                   f.EndsWith(".pak", StringComparison.OrdinalIgnoreCase) ||
			                   f.EndsWith(".sarc.zs", StringComparison.OrdinalIgnoreCase) ||
			                   f.EndsWith(".sarc", StringComparison.OrdinalIgnoreCase) ||
			                   f.EndsWith(".zs", StringComparison.OrdinalIgnoreCase) ||
			                   Path.GetFileName(f).Equals("romfs.bin", StringComparison.OrdinalIgnoreCase) ||
			                   Path.GetFileName(f).Equals("code.bin", StringComparison.OrdinalIgnoreCase) ||
			                   Path.GetFileName(f).Equals("exheader.bin", StringComparison.OrdinalIgnoreCase) ||
			                   (f.EndsWith(".txt", StringComparison.OrdinalIgnoreCase) && (f.Contains("cheat", StringComparison.OrdinalIgnoreCase) || f.Contains("atmosphere", StringComparison.OrdinalIgnoreCase)))))
			{
				return true;
			}
		}
		catch { }
		return false;
	}

	public async Task AddDroppedFilesBatchAsync(List<string> paths)
	{
		if (paths == null || paths.Count == 0) return;

		// Автораспаковка любых архивов в путях или подпапках
		paths = await EnsureArchivesExtractedAsync(paths);

		// Если текущая вкладка - Homebrew, запускаем умный распознаватель Homebrew
		if (_currentPageType == "Homebrew")
		{
			var hbPackages = await App.Homebrew.IdentifyHomebrewPackagesAsync(paths);
			if (hbPackages.Count > 0)
			{
				foreach (var pkg in hbPackages)
				{
					long sizeBytes = pkg.InputFiles.Sum(f => File.Exists(f) ? new FileInfo(f).Length : (Directory.Exists(f) ? CalculateSize(f) : 0));
					string outFolder = GetOutPathForPage("Homebrew");
					if (string.IsNullOrEmpty(outFolder))
					{
						outFolder = !string.IsNullOrEmpty(App.Settings.Current.OutputFolder) ? App.Settings.Current.OutputFolder : (!string.IsNullOrEmpty(pkg.PrimaryNroPath) ? Path.GetDirectoryName(pkg.PrimaryNroPath) ?? "" : "");
					}

					string outFileName = !string.IsNullOrWhiteSpace(pkg.OutputFileName) ? pkg.OutputFileName : pkg.Name;

					var task = new ProcessingTask
					{
						Id = $"T{Tasks.Count + 1:D3}",
						GroupId = pkg.TitleId,
						Operation = "Homebrew",
						SourceFormat = "NRO",
						Is3dsTask = false,
						TargetFormat = SelectedFormat,
						SourceSizeBytes = sizeBytes,
						SourceSize = ProcessingTask.FormatSize(sizeBytes),
						TargetSize = "-",
						SizeDifference = "-",
						CompressionLevel = App.Settings.Current.CompressionLevel.ToString(),
						FilesCount = pkg.InputFiles.Count.ToString(),
						InputFiles = pkg.InputFiles,
						FilesList = pkg.InputFiles.Select(p => Path.GetFileName(p) ?? p).ToList(),
						HasRomFs = pkg.RomFsDir != null ? "1" : "-",
						HasExeFs = pkg.ExeFsDir != null ? "1" : "-",
						HasSaveData = pkg.SaveFilesCount > 0 ? $"Да ({pkg.SaveFilesCount})" : "-",
						SaveFilesCount = pkg.SaveFilesCount,
						SaveDataFolder = pkg.SaveDataDir ?? "",
						Status = "Ожидание",
						Progress = 0.0,
						InputFolders = string.Join("; ", pkg.InputFiles.Select(p => Directory.Exists(p) ? p : (Path.GetDirectoryName(p) ?? "")).Distinct()),
						OutputFolder = outFolder,
						OutputFileName = outFileName,
						GameName = pkg.Name,
						DeleteSourceAfterVerify = App.Settings.Current.DeleteSourceOnSuccess,
						LogDetails = $"[Homebrew] {outFileName} v{pkg.Version} by {pkg.Author} (TitleID: {pkg.TitleId})"
					};

					// Заполняем модель кастомных метаданных для немедленного редактирования
					task.CustomMetadata = new GameMetadataEditModel
					{
						SourceFilePath = pkg.PrimaryNroPath,
						TitleNameEnglish = pkg.Name,
						TitleNameRussian = pkg.Name,
						Publisher = pkg.Author,
						Version = pkg.Version,
						OriginalIconBytes = pkg.IconBytes
					};

					// Загрузка иконки в GameIcon
					if (pkg.IconBytes != null && pkg.IconBytes.Length > 0)
					{
						try
						{
							using var ms = new MemoryStream(pkg.IconBytes);
							var bitmap = new BitmapImage { DecodePixelWidth = 96, DecodePixelType = DecodePixelType.Logical };
							await bitmap.SetSourceAsync(ms.AsRandomAccessStream());
							task.GameIcon = bitmap;
						}
						catch { }
					}

					Tasks.Add(task);

					if (pkg.IconBytes != null && pkg.IconBytes.Length > 0)
					{
						_ = Task.Run(() =>
						{
							try
							{
								string iconsDir = HistoryService.GetIconsDirectory();
								File.WriteAllBytes(Path.Combine(iconsDir, $"{pkg.TitleId}.png"), pkg.IconBytes);
							}
							catch { }
						});
					}

					App.Logger.Log($"[Homebrew] Создана задача: {outFileName} [{pkg.TitleId}] ({pkg.InputFiles.Count} файлов)", LogLevel.Success);
				}
				return;
			}
		}

		// 0-1. Тяжёлый скан файловой системы (Switch 2 дампы, моды, сэйвы, подпапки) выносим в фон
		var scanResult = await Task.Run(async () =>
		{
			var sw2PathsToAdd = new List<string>();
			var processedSw2Roots = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
			var remPaths = new List<string>();

			foreach (var path in paths)
			{
				if (string.IsNullOrWhiteSpace(path)) continue;

				var sw2Roots = Switch2DumpHelper.FindAllSwitch2DumpRootDirectories(path);
				if (sw2Roots != null && sw2Roots.Count > 0)
				{
					foreach (var sw2Root in sw2Roots)
					{
						if (processedSw2Roots.Add(sw2Root))
							sw2PathsToAdd.Add(sw2Root);
					}
					continue;
				}
				remPaths.Add(path);
			}

			var mDirs = remPaths.Where(p => Directory.Exists(p) && IsModOrCheatDirectory(p)).ToList();
			var sDirs = remPaths.Where(p => Directory.Exists(p) &&
				(Path.GetFileName(p).Equals("save", StringComparison.OrdinalIgnoreCase) ||
				 Path.GetFileName(p).Equals("saves", StringComparison.OrdinalIgnoreCase) ||
				 Path.GetFileName(p).Equals("savedata", StringComparison.OrdinalIgnoreCase) ||
				 Path.GetFileName(p).Equals("save_data", StringComparison.OrdinalIgnoreCase) ||
				 Path.GetFileName(p).Equals("checkpoint", StringComparison.OrdinalIgnoreCase) ||
				 Path.GetFileName(p).Equals("jksv", StringComparison.OrdinalIgnoreCase) ||
				 Path.GetFileName(p).Equals("edizon", StringComparison.OrdinalIgnoreCase))).ToList();
			var nPaths = remPaths.Except(mDirs).Except(sDirs).ToList();

			foreach (var normalPath in nPaths)
			{
				if (!Directory.Exists(normalPath)) continue;
				if (Switch2DumpHelper.FindAllSwitch2DumpRootDirectories(normalPath).Count > 0)
					continue;
				try
				{
					bool hasGameContainers = Directory.EnumerateFiles(normalPath, "*", SearchOption.AllDirectories)
						.Any(f => GameExtensions.Contains(Path.GetExtension(f).ToLowerInvariant()));

					if (hasGameContainers)
					{
						var unextractedArchives = Directory.EnumerateFiles(normalPath, "*.*", SearchOption.AllDirectories)
							.Where(f => {
								string ext = Path.GetExtension(f).ToLowerInvariant();
								return ext is ".zip" or ".7z" or ".rar";
							}).ToList();

						if (unextractedArchives.Count > 0)
						{
							var extractedDirs = await EnsureArchivesExtractedAsync(unextractedArchives).ConfigureAwait(false);
							foreach (var ed in extractedDirs)
							{
								if (Directory.Exists(ed) && !mDirs.Contains(ed, StringComparer.OrdinalIgnoreCase))
									mDirs.Add(ed);
							}
						}
					}
				}
				catch { }

				try
				{
					var childDirs = Directory.GetDirectories(normalPath);
					foreach (var child in childDirs)
					{
						if (IsModOrCheatDirectory(child))
						{
							bool hasGames = false;
							try
							{
								hasGames = Directory.EnumerateFiles(child, "*", SearchOption.AllDirectories)
									.Any(f => GameExtensions.Contains(Path.GetExtension(f)));
							}
							catch { }

							if (!hasGames && !mDirs.Contains(child, StringComparer.OrdinalIgnoreCase))
								mDirs.Add(child);
						}
					}

					var subDirs = Directory.EnumerateDirectories(normalPath, "*", SearchOption.AllDirectories);
					foreach (var subDir in subDirs)
					{
						string name = Path.GetFileName(subDir).ToLowerInvariant();
						if (name == "romfs" || name == "exefs" || name == "exefs_patches" || name == "cheats")
						{
							bool alreadyCoveredByParent = mDirs.Any(m =>
								subDir.StartsWith(m + Path.DirectorySeparatorChar, StringComparison.OrdinalIgnoreCase) ||
								subDir.Equals(m, StringComparison.OrdinalIgnoreCase));
							if (!alreadyCoveredByParent)
								mDirs.Add(subDir);
						}
						else if (name == "save" || name == "saves" || name == "savedata" || name == "save_data" || name == "checkpoint" || name == "jksv" || name == "edizon")
						{
							if (!sDirs.Contains(subDir, StringComparer.OrdinalIgnoreCase))
								sDirs.Add(subDir);
						}
					}
				}
				catch (Exception ex)
				{
					App.Logger.Log($"Ошибка сканирования поддиректорий в {normalPath}: {ex.Message}", LogLevel.Error);
				}
			}

			return (sw2PathsToAdd, mDirs, sDirs, nPaths);
		});

		foreach (var sw2Root in scanResult.sw2PathsToAdd)
		{
			await AddDroppedFileAsync(sw2Root);
		}

		var modDirs = scanResult.mDirs;
		var saveDirs = scanResult.sDirs;
		var normalPaths = scanResult.nPaths;

		// Keep track of tasks created in this batch
		var initialTaskCount = Tasks.Count;

		// 2. Process normal files/folders
		if (normalPaths.Count > 0)
		{
			foreach (var path in normalPaths)
			{
				await AddDroppedFileAsync(path);
			}
		}

		// 3. Attach mod & save directories to game tasks
		if (modDirs.Count > 0 || saveDirs.Count > 0)
		{
			// Find newly created tasks first
			var newlyCreatedTasks = Tasks.Skip(initialTaskCount).ToList();
			
			// If no new tasks were created, find the last pending task
			if (newlyCreatedTasks.Count == 0)
			{
				var lastPendingTask = Tasks.LastOrDefault(t => t.Status == "Ожидание");
				if (lastPendingTask != null)
				{
					newlyCreatedTasks.Add(lastPendingTask);
				}
			}

			if (newlyCreatedTasks.Count > 0)
			{
				foreach (var task in newlyCreatedTasks)
				{
					bool updated = false;
					// Определяем общий корень всех входных файлов задачи
					string taskBaseDir = "";
					if (task.InputFiles.Count > 0)
					{
						var dirs = task.InputFiles.Select(f => 
							Directory.Exists(f) ? f : (Path.GetDirectoryName(f) ?? ""))
							.Where(d => !string.IsNullOrEmpty(d)).Distinct(StringComparer.OrdinalIgnoreCase).ToList();
						if (dirs.Count == 1)
						{
							taskBaseDir = dirs[0];
						}
						else if (dirs.Count > 1)
						{
							// Находим кратчайший общий путь-префикс
							taskBaseDir = dirs[0];
							foreach (var dir in dirs.Skip(1))
							{
								while (!string.IsNullOrEmpty(taskBaseDir) && 
									!dir.StartsWith(taskBaseDir + Path.DirectorySeparatorChar, StringComparison.OrdinalIgnoreCase) &&
									!dir.Equals(taskBaseDir, StringComparison.OrdinalIgnoreCase))
								{
									taskBaseDir = Path.GetDirectoryName(taskBaseDir) ?? "";
								}
							}
						}
					}

					foreach (var modDir in modDirs)
					{
						// Привязываем modDir только если он из того же дерева директорий, что и задача
						if (newlyCreatedTasks.Count > 1 && !string.IsNullOrEmpty(taskBaseDir) && !modDir.StartsWith(taskBaseDir, StringComparison.OrdinalIgnoreCase))
						{
							continue; // modDir из другой папки - пропускаем
						}

						if (!task.InputFiles.Contains(modDir, StringComparer.OrdinalIgnoreCase))
						{
							task.InputFiles.Add(modDir);
							updated = true;
						}
					}

					foreach (var saveDir in saveDirs)
					{
						if (newlyCreatedTasks.Count > 1 && !string.IsNullOrEmpty(taskBaseDir) && !saveDir.StartsWith(taskBaseDir, StringComparison.OrdinalIgnoreCase))
						{
							continue;
						}

						if (!task.InputFiles.Contains(saveDir, StringComparer.OrdinalIgnoreCase))
						{
							task.InputFiles.Add(saveDir);
							updated = true;
						}

						task.SaveDataFolder = saveDir;
						try
						{
							task.SaveFilesCount = Directory.GetFiles(saveDir, "*", SearchOption.AllDirectories).Length;
							task.HasSaveData = task.SaveFilesCount > 0 ? $"Да ({task.SaveFilesCount})" : "-";
						}
						catch { }
					}
					
					if (updated)
					{
						var inputSnap = new List<string>(task.InputFiles);
						string outPathSnap = Path.Combine(task.OutputFolder, task.OutputFileName + task.GetPrimaryExtension());
						string curOp = task.Operation;

						var modStats = await Task.Run(() =>
						{
							long bytes = inputSnap.Sum(p => CalculateSize(p));
							int fCount = inputSnap.Count(p => File.Exists(p));
							bool hasRomFs = false;
							bool hasExeFs = false;
							foreach (var p in inputSnap)
							{
								if (Directory.Exists(p))
								{
									var (r, e) = InspectModDirectoryCapabilities(p);
									if (r) hasRomFs = true;
									if (e) hasExeFs = true;
								}
							}
							string formattedName = MultiContentService.FormatOutputFileName(outPathSnap, inputSnap);
							return (bytes, fCount, hasRomFs, hasExeFs, Path.GetFileNameWithoutExtension(formattedName));
						});

						task.SourceSizeBytes = modStats.bytes;
						task.FilesCount = modStats.fCount.ToString();
						task.HasRomFs = modStats.hasRomFs ? "1" : "-";
						task.HasExeFs = modStats.hasExeFs ? "1" : "-";

						if (curOp != "Homebrew" && curOp != "Verify" && curOp != "Unpack")
						{
							task.Operation = "Multi";
							task.SourceFormat = "MULTI";
						}

						task.OutputFileName = modStats.Item5;
						App.Logger.Log($"Папки модов/читов/сэйвов привязаны к задаче {task.Id} ({task.OutputFileName})", LogLevel.Success);
					}
				}
			}
			else
			{
				App.Logger.Log("Не найдено активной задачи для привязки папок модов/сэйвов. Пожалуйста, перетащите их вместе с игрой.", LogLevel.Warning);
			}
		}
	}


	public async Task AddDroppedFileAsync(string path)
	{
		await Task.Run(async delegate
		{
			if (string.IsNullOrWhiteSpace(path)) return;

			bool isDirectory = Directory.Exists(path);
			var sw2Roots = Switch2DumpHelper.FindAllSwitch2DumpRootDirectories(path);
			if (sw2Roots != null && sw2Roots.Count > 0)
			{
				foreach (var sw2Root in sw2Roots)
				{
					var sw2Info = await Switch2DumpHelper.InspectSwitch2DumpDirectoryAsync(sw2Root);
					if (sw2Info != null)
					{
						string canonicalName = Switch2DumpHelper.GenerateCanonicalSwitch2Name(sw2Info);

						string sw2OutFolder = !string.IsNullOrEmpty(App.Settings.Current.OutputFolderSwitch2) ? App.Settings.Current.OutputFolderSwitch2 : App.Settings.Current.OutputFolder;
						if (string.IsNullOrEmpty(sw2OutFolder)) sw2OutFolder = Path.GetDirectoryName(sw2Root) ?? sw2Root;

						long sz = CalculateSize(sw2Root);

						var filesList = new List<string>();
						var inputFiles = new List<string>();

						// 1. Базовая игра
						ulong baseTid = 0;
						ulong.TryParse(sw2Info.TitleId, System.Globalization.NumberStyles.HexNumber, null, out baseTid);
						filesList.Add($"[ИГРА] base ({sw2Info.TitleId} • v0)");
						inputFiles.Add(sw2Info.BaseDir);

						// 2. Обновление (патч)
						if (!string.IsNullOrEmpty(sw2Info.MaxUpdateVersion) && sw2Info.UpdateDir != null)
						{
							ulong patchTid = baseTid | 0x800UL;
							string patchTidStr = $"{patchTid:X16}";
							string relUpd = Path.GetRelativePath(sw2Info.GameRootDir, sw2Info.UpdateDir);
							filesList.Add($"[ОБНОВЛЕНИЕ] {relUpd} ({patchTidStr} • v{sw2Info.MaxUpdateVersion})");
							inputFiles.Add(sw2Info.UpdateDir);
						}

						// 3. Дополнения (DLC)
						if (sw2Info.DlcFolders.Count > 0)
						{
							for (int d = 0; d < sw2Info.DlcFolders.Count; d++)
							{
								string dlcPath = sw2Info.DlcFolders[d];
								string dlcName = Path.GetFileName(dlcPath);
								string dlcTidStr = dlcName;
								if (!System.Text.RegularExpressions.Regex.IsMatch(dlcTidStr, @"^[0-9A-Fa-f]{16}$"))
								{
									ulong dlcTid = TitleIdHelper.ComputeDlcTitleId(baseTid, d + 1);
									dlcTidStr = $"{dlcTid:X16}";
								}
								else
								{
									dlcTidStr = dlcTidStr.ToUpperInvariant();
								}
								filesList.Add($"[ДОПОЛНЕНИЕ] dlc\\{dlcName} ({dlcTidStr})");
								inputFiles.Add(dlcPath);
							}
						}

						var sw2Task = new ProcessingTask
						{
							GroupId = sw2Info.TitleId,
							TitleId = sw2Info.TitleId,
							GameName = $"[SWITCH 2] {sw2Info.GameName} {(!string.IsNullOrEmpty(sw2Info.MaxUpdateVersion) ? $"v{sw2Info.MaxUpdateVersion}" : "")}".Trim(),
							Operation = _currentPageType == "Verify" ? "Verify" : "Multi",
							SourceFormat = "DIR",
							IsSwitch2Task = true,
							Is3dsTask = false,
							TargetFormat = SelectedFormat,
							SourceSizeBytes = sz,
							SourceSize = ProcessingTask.FormatSize(sz),
							TargetSize = "-",
							SizeDifference = "-",
							CompressionLevel = App.Settings.Current.Switch2CompressionLevel.ToString(),
							FilesCount = filesList.Count.ToString(),
							InputFiles = inputFiles,
							FilesList = filesList,
							HasRomFs = "1",
							HasExeFs = "1",
							VerifyTitleId = sw2Info.TitleId,
							VerifyVersion = !string.IsNullOrEmpty(sw2Info.MaxUpdateVersion) ? $"v{sw2Info.MaxUpdateVersion}" : "v0",
							Status = "Ожидание",
							Progress = 0.0,
							InputFolders = sw2Info.GameRootDir,
							OutputFolder = sw2OutFolder,
							OutputFileName = canonicalName,
							DeleteSourceAfterVerify = App.Settings.Current.Switch2DeleteSourceOnSuccess,
							LogDetails = $"Готов к обработке... [Nintendo Switch 2: {sw2Info.GameName} {sw2Info.CompositionDescription}]"
						};

						byte[]? coverBytes = sw2Info.CoverBytes;
						string? resolvedIconPath = null;
						if (coverBytes != null && coverBytes.Length > 0)
						{
							try
							{
								string iconsDir = HistoryService.GetIconsDirectory();
								Directory.CreateDirectory(iconsDir);
								resolvedIconPath = Path.Combine(iconsDir, $"{sw2Info.TitleId}.png");
								File.WriteAllBytes(resolvedIconPath, coverBytes);
							}
							catch { }
						}

						App.RunOnUI(() =>
						{
							bool alreadyExists = Tasks.Any(t =>
								(t.GroupId == sw2Info.TitleId || t.TitleId == sw2Info.TitleId) &&
								((t.InputFiles != null && (t.InputFiles.Contains(sw2Info.BaseDir, StringComparer.OrdinalIgnoreCase) || t.InputFiles.Contains(sw2Info.GameRootDir, StringComparer.OrdinalIgnoreCase))) ||
								 (t.InputFolders != null && t.InputFolders.Equals(sw2Info.GameRootDir, StringComparison.OrdinalIgnoreCase))));
							if (alreadyExists)
							{
								App.Logger.Log($"[Switch 2] Задача уже существует в очереди: {sw2Info.GameName} [{sw2Info.TitleId}]", LogLevel.Info);
								return;
							}

							if (coverBytes != null && coverBytes.Length > 0)
							{
								try
								{
									var bmp = new Microsoft.UI.Xaml.Media.Imaging.BitmapImage { DecodePixelWidth = 96, DecodePixelType = Microsoft.UI.Xaml.Media.Imaging.DecodePixelType.Logical };
									using var ms = new MemoryStream(coverBytes);
									bmp.SetSource(ms.AsRandomAccessStream());
									sw2Task.GameIcon = bmp;
									sw2Task.IconBitmap = bmp;
								}
								catch { }
							}
							else if (!string.IsNullOrEmpty(resolvedIconPath) && File.Exists(resolvedIconPath))
							{
								try
								{
									var bmp = new Microsoft.UI.Xaml.Media.Imaging.BitmapImage { DecodePixelWidth = 96, DecodePixelType = Microsoft.UI.Xaml.Media.Imaging.DecodePixelType.Logical, UriSource = new Uri(resolvedIconPath) };
									sw2Task.GameIcon = bmp;
									sw2Task.IconBitmap = bmp;
								}
								catch { }
							}

							sw2Task.Id = $"T{Tasks.Count + 1:D3}";
							Tasks.Add(sw2Task);
							RecalculateStats();
							App.Logger.Log($"Добавлена задача Nintendo Switch 2: {sw2Info.GameName} [{sw2Info.TitleId}]", LogLevel.Success);
						});
					}
				}
				return;
			}

			if (!isDirectory)
			{
				string ext = Path.GetExtension(path).ToLowerInvariant();
				if (ext == ".zip" || ext == ".rar" || ext == ".7z")
				{
					string tempDir = Path.Combine(Path.GetTempPath(), "StormArchives_" + Guid.NewGuid().ToString("N").Substring(0, 8));
					Directory.CreateDirectory(tempDir);
					TempCleanupService.RegisterActiveTempDirectory(tempDir);
					App.RunOnUI(delegate
					{
						App.Logger.Log("Предварительная распаковка архива " + Path.GetFileName(path) + "...");
					});
					bool extracted = false;
					if (ext == ".zip")
					{
						try
						{
							ZipFile.ExtractToDirectory(path, tempDir, overwriteFiles: true);
							extracted = true;
						}
						catch (Exception ex)
						{
							App.Logger.Log("Ошибка распаковки ZIP: " + ex.Message, LogLevel.Error);
						}
					}
					else
					{
						string sevenZipPath = GetSevenZipPath();
						if (File.Exists(sevenZipPath))
						{
							try
							{
								Process proc = new Process();
								proc.StartInfo.FileName = sevenZipPath;
								proc.StartInfo.Arguments = $"x \"{path}\" -o\"{tempDir}\" -y -aoa -mmt=on -bso0 -bsp0";
								proc.StartInfo.UseShellExecute = false;
								proc.StartInfo.CreateNoWindow = true;
								proc.Start();
								await proc.WaitForExitAsync();
								if (proc.ExitCode == 0)
								{
									extracted = true;
								}
							}
							catch (Exception ex)
							{
								App.Logger.Log("Ошибка распаковки через 7z.exe: " + ex.Message, LogLevel.Error);
							}
						}
						else
						{
							App.Logger.Log("Для распаковки " + ext + " требуется наличие tools\\7z.exe", LogLevel.Warning);
						}
					}
					if (extracted)
					{
						App.Logger.Log("Архив " + Path.GetFileName(path) + " успешно распакован во временную папку. Добавление содержимого...", LogLevel.Success);
						await AddDroppedFileAsync(tempDir);
					}
					// Исключаем добавление самого архива отдельной задачей!
					return;
				}

				if (!GameExtensions.Contains(ext))
				{
					App.Logger.Log($"Файл «{Path.GetFileName(path)}» пропущен (не является игровым форматом).", LogLevel.Warning);
					return;
				}
			}

			if (_currentPageType == "Verify")
			{
				List<string> verifyFiles = new List<string>();
				if (isDirectory)
				{
					List<string> allFiles = (await Task.Run(() => SafeGetGameFiles(path))).Where((string f) => GameExtensions.Contains(Path.GetExtension(f))).ToList();
					if (allFiles.Count == 0)
					{
						App.Logger.Log($"Папка «{Path.GetFileName(path)}» не содержит игровых файлов - задача не создана.", LogLevel.Info);
						return;
					}
					verifyFiles.AddRange(allFiles);
				}
				else
				{
					verifyFiles.Add(path);
				}
				foreach (string file in verifyFiles)
				{
					SwitchFormatInfo verifyMeta = await GetInternalTitleInfoAsync(file);
					await AddOrUpdateTask(new List<string> { file }, file, Path.GetDirectoryName(file) ?? file, verifyMeta.IconBytes);
				}
			}
			else
			{
				if (isDirectory)
				{
					List<string> gameFiles = (await Task.Run(() => SafeGetGameFiles(path))).Where((string f) => GameExtensions.Contains(Path.GetExtension(f))).ToList();
					if (gameFiles.Count == 0)
					{
						App.Logger.Log($"Папка «{Path.GetFileName(path)}» не содержит поддерживаемых игровых файлов (NSP/NSZ/XCI/XCZ/3DS/CIA/CXI) - задача не создана.", LogLevel.Info);
						return; // НЕ СОЗДАВАТЬ ЗАДАЧУ ИЗ ПАПКИ БЕЗ ИГРОВЫХ ФАЙЛОВ!
					}

					bool hasRootGameFiles = false;
					try
					{
						hasRootGameFiles = Directory.EnumerateFiles(path).Any(f => 
							GameExtensions.Contains(Path.GetExtension(f)));
					}
					catch { }

					List<(string Path, string? TitleId, string Type, string TopFolder, byte[]? IconBytes)> filesMeta = new();
					var semaphore = new SemaphoreSlim(4);
					var metaTasks = gameFiles.Select(async delegate(string f)
					{
						await semaphore.WaitAsync();
						try
						{
							string relPath = Path.GetRelativePath(path, f);
							string topFolder;
							if (hasRootGameFiles)
							{
								topFolder = "ROOT";
							}
							else
							{
								var parts = relPath.Split(Path.DirectorySeparatorChar);
								string firstSeg = parts.Length > 0 ? parts[0] : "ROOT";
								// Объединяем подпапки компонентов (base, update, updates, patch, dlc, dlcdata) в один корень игры
								if (firstSeg.Equals("base", StringComparison.OrdinalIgnoreCase) ||
								    firstSeg.Equals("basedata", StringComparison.OrdinalIgnoreCase) ||
								    firstSeg.Equals("update", StringComparison.OrdinalIgnoreCase) ||
								    firstSeg.Equals("updates", StringComparison.OrdinalIgnoreCase) ||
								    firstSeg.Equals("patch", StringComparison.OrdinalIgnoreCase) ||
								    firstSeg.Equals("patches", StringComparison.OrdinalIgnoreCase) ||
								    firstSeg.Equals("dlc", StringComparison.OrdinalIgnoreCase) ||
								    firstSeg.Equals("dlcs", StringComparison.OrdinalIgnoreCase) ||
								    firstSeg.Equals("dlcdata", StringComparison.OrdinalIgnoreCase))
								{
									topFolder = "ROOT";
								}
								else
								{
									topFolder = firstSeg;
								}
							}
							string? tid = null;
							string ctype = "";
							byte[]? iconBytes = null;
							if (!Directory.Exists(f))
							{
								SwitchFormatInfo meta = await GetInternalTitleInfoAsync(f);
								tid = meta.TitleId;
								ctype = meta.ContentType;
								iconBytes = meta.IconBytes;
							}
							return (Path: f, TitleId: tid, Type: ctype, TopFolder: topFolder, IconBytes: iconBytes);
						}
						finally
						{
							semaphore.Release();
						}
					}).ToList();
					filesMeta.AddRange(await Task.WhenAll(metaTasks));
					var topFolderTids = (from m in filesMeta
						where m.TitleId != null && m.TitleId.Length == 16
						group m by m.TopFolder).ToDictionary(g => g.Key, g => (from m in g
						group m by GetTitleGroupPrefix(m.TitleId) into x
						orderby x.Count() descending
						select x).First().Key);
					var groups = filesMeta.GroupBy(m =>
					{
						string text = "UNKNOWN";
						if (m.TitleId != null && m.TitleId.Length == 16)
						{
							text = GetTitleGroupPrefix(m.TitleId);
						}
						else if (topFolderTids.TryGetValue(m.TopFolder, out string? value) && value != null)
						{
							text = value;
						}
						return text + "_" + m.TopFolder;
					});
					foreach (var group in groups)
					{
						var filesInGroup = group.ToList();
						if (_currentPageType == "Update")
						{
							filesInGroup = filesInGroup.Where(m =>
							{
								if (Directory.Exists(m.Path)) return false;
								if (m.TitleId != null && m.TitleId.Length == 16)
								{
									bool is3dsTid = m.TitleId.StartsWith("0004", StringComparison.OrdinalIgnoreCase);
									bool flag = m.Type == "Application" || (is3dsTid ? m.TitleId.StartsWith("00040000", StringComparison.OrdinalIgnoreCase) : m.TitleId.EndsWith("000"));
									bool flag2 = m.Type == "Patch" || (is3dsTid ? m.TitleId.StartsWith("0004000E", StringComparison.OrdinalIgnoreCase) : (m.TitleId.EndsWith("00") && m.TitleId[13] != '0'));
									if (!flag && !flag2)
									{
										App.Logger.Log("Пропущено дополнение: " + Path.GetFileName(m.Path), LogLevel.Warning);
										return false;
									}
								}
								return true;
							}).ToList();
						}
						if (filesInGroup.Count > 0)
						{
							string taskBasePath = ((group.First().Item4 == "ROOT") ? path : Path.Combine(path, group.First().Item4));
							await AddOrUpdateTask(filesInGroup.Select(m => m.Path).ToList(), group.Key, taskBasePath, filesInGroup.FirstOrDefault(m => m.IconBytes != null && m.IconBytes.Length > 64).IconBytes);
						}
					}
					return;
				}

				// Standalone game file
				SwitchFormatInfo fileMeta = await GetInternalTitleInfoAsync(path);
				string baseTid = ((fileMeta.TitleId != null && fileMeta.TitleId.Length == 16) ? GetTitleGroupPrefix(fileMeta.TitleId) : path);
				if (_currentPageType == "Update")
				{
					if (fileMeta.TitleId != null && fileMeta.TitleId.Length == 16)
					{
						bool is3dsTid = fileMeta.TitleId.StartsWith("0004", StringComparison.OrdinalIgnoreCase);
						bool isBase = fileMeta.ContentType == "Application" || (is3dsTid ? fileMeta.TitleId.StartsWith("00040000", StringComparison.OrdinalIgnoreCase) : fileMeta.TitleId.EndsWith("000"));
						bool isUpdate = fileMeta.ContentType == "Patch" || (is3dsTid ? fileMeta.TitleId.StartsWith("0004000E", StringComparison.OrdinalIgnoreCase) : (fileMeta.TitleId.EndsWith("00") && fileMeta.TitleId[13] != '0'));
						if (!isBase && !isUpdate)
						{
							App.Logger.Log("Пропущено дополнение: " + Path.GetFileName(path), LogLevel.Warning);
							return;
						}
					}
				}
				await AddOrUpdateTask(new List<string> { path }, baseTid, Path.GetDirectoryName(path) ?? path, fileMeta.IconBytes);
			}
		});
	}

	private string DetermineSourceFormat(List<string> filePaths)
	{
		if (filePaths == null || filePaths.Count == 0) return "MULTI";

		var validFiles = filePaths.Where(f => !Directory.Exists(f)).ToList();
		var hasMods = filePaths.Any(f => Directory.Exists(f));
		if (validFiles.Count == 0 || hasMods) return "MULTI";

		var exts = validFiles
			.Select(f =>
			{
				string e = Path.GetExtension(f).ToUpperInvariant().TrimStart('.');
				if (e == "CCI") return "3DS";
				return e;
			})
			.Where(e => !string.IsNullOrEmpty(e))
			.Distinct()
			.ToList();

		if (exts.Count == 1)
		{
			string singleExt = exts[0];
			if (singleExt == "NSP" || singleExt == "NSZ" || singleExt == "XCI" || singleExt == "XCZ" || singleExt == "NUP" ||
			    singleExt == "3DS" || singleExt == "CCI" || singleExt == "CIA" || singleExt == "CXI" || singleExt == "CFA" ||
			    singleExt == "APP" || singleExt == "3DSX" || singleExt == "ELF" || singleExt == "AXF" || singleExt == "ARTIC" ||
			    singleExt == "ZCCI" || singleExt == "ZCIA" || singleExt == "ZCXI" || singleExt == "Z3DSX" || singleExt == "Z3DS" ||
			    singleExt == "BCCI" || singleExt == "BCXI" || singleExt == "BCIA")
			{
				return singleExt;
			}
		}

		return "MULTI";
	}

	private async Task AddOrUpdateTask(List<string> files, string groupId, string basePath, byte[]? iconBytes = null)
	{
		if (files == null || files.Count == 0)
		{
			return;
		}

		// Snapshot UI-bound settings before background I/O & header parsing
		string pageTypeSnap = _currentPageType;
		string selectedFmtSnap = SelectedFormat;
		int selectedIdx3dsSnap = SelectedFormatIndex3ds;
		bool complexFoldersSnap = App.Settings.Current.ComplexFolders;
		int multiBuildModeSnap = App.Settings.Current.MultiContentBuildMode;
		string pageOutFolderSnap = GetOutPathForPage(pageTypeSnap);

		var prepared = await Task.Run(() =>
		{
			bool is3ds = files.Any(f => Nintendo3dsService.Is3dsExtension(Path.GetExtension(f)));
			string targetFmt = is3ds
				? FormatNames3ds[Math.Clamp(selectedIdx3dsSnap, 0, FormatNames3ds.Length - 1)]
				: selectedFmtSnap;
			if (string.IsNullOrEmpty(targetFmt))
				targetFmt = is3ds ? "BCCI" : "NSP";

			var fileStats = new Dictionary<string, (long Size, bool IsDir, bool RomFs, bool ExeFs, int SortOrder)>(StringComparer.OrdinalIgnoreCase);
			bool rFs = false;
			bool eFs = false;
			long totalBytes = 0;
			int fileOnlyCount = 0;
			string detectedTitleId = string.Empty;
			string detectedGameName = string.Empty;

			foreach (var f in files)
			{
				bool isDir = Directory.Exists(f);
				bool existsFile = !isDir && File.Exists(f);
				long sz = CalculateSize(f);
				bool fRom = false;
				bool fExe = false;
				int sortOrd = isDir ? 3 : 2;

				if (isDir)
				{
					var (r, e) = InspectModDirectoryCapabilities(f);
					fRom = r;
					fExe = e;
				}
				else if (existsFile)
				{
					fileOnlyCount++;
					string extLow = Path.GetExtension(f).ToLowerInvariant();
					if (extLow is ".pak" or ".sarc" or ".zs" || f.EndsWith(".sarc.zs", StringComparison.OrdinalIgnoreCase)) fRom = true;
					if (extLow is ".ips" or ".bps" or ".pchtxt") fExe = true;

					try
					{
						if (is3ds)
						{
							var n3ds = App.Nintendo3ds.Parse3dsFile(f);
							bool isApp = n3ds.ContentType == "Application" || (!string.IsNullOrEmpty(n3ds.TitleId) && n3ds.TitleId.StartsWith("00040000", StringComparison.OrdinalIgnoreCase));
							if (isApp)
								sortOrd = 0;
							if (!string.IsNullOrWhiteSpace(n3ds.TitleId) && (string.IsNullOrEmpty(detectedTitleId) || isApp))
								detectedTitleId = n3ds.TitleId.Trim().ToUpperInvariant();
							if (!string.IsNullOrWhiteSpace(n3ds.GameName) && (string.IsNullOrEmpty(detectedGameName) || isApp))
								detectedGameName = n3ds.GameName.Trim();
						}
						else
						{
							var swInfo = App.SwitchFormat.ParseNsp(f);
							bool isApp = string.Equals(swInfo.ContentType, "Application", StringComparison.OrdinalIgnoreCase) ||
								(!string.IsNullOrEmpty(swInfo.TitleId) && swInfo.TitleId.EndsWith("000", StringComparison.OrdinalIgnoreCase));
							if (isApp)
								sortOrd = 0;
							else if (string.Equals(swInfo.ContentType, "Patch", StringComparison.OrdinalIgnoreCase) ||
								(!string.IsNullOrEmpty(swInfo.TitleId) && swInfo.TitleId.EndsWith("800", StringComparison.OrdinalIgnoreCase)))
								sortOrd = 1;
							if (!string.IsNullOrWhiteSpace(swInfo.TitleId) && (string.IsNullOrEmpty(detectedTitleId) || isApp))
								detectedTitleId = swInfo.TitleId.Trim().ToUpperInvariant();
							if (!string.IsNullOrWhiteSpace(swInfo.GameName) && (string.IsNullOrEmpty(detectedGameName) || isApp))
								detectedGameName = swInfo.GameName.Trim();
						}
					}
					catch { }
				}

				if (fRom) rFs = true;
				if (fExe) eFs = true;
				totalBytes += sz;
				fileStats[f] = (sz, isDir, fRom, fExe, sortOrd);
			}

			string firstFile = files[0];
			bool firstIsDir = fileStats.TryGetValue(firstFile, out var fs0) && fs0.IsDir;
			string ext = DetermineSourceFormat(files);

			string outputName;
			if (files.Count > 1)
			{
				string baseGame = files.FirstOrDefault(fp => fileStats.TryGetValue(fp, out var st) && st.SortOrder == 0) ?? files[0];
				outputName = Path.GetFileNameWithoutExtension(baseGame);
			}
			else
			{
				outputName = (firstIsDir ? Path.GetFileName(firstFile) : Path.GetFileNameWithoutExtension(firstFile)) ?? "Game";
			}

			if (complexFoldersSnap && !string.IsNullOrEmpty(basePath))
			{
				string dirName2 = Path.GetFileName(basePath) ?? string.Empty;
				if (dirName2.StartsWith("["))
				{
					string parentDir = Path.GetFileName(Path.GetDirectoryName(basePath) ?? string.Empty);
					if (!string.IsNullOrEmpty(parentDir))
						outputName = parentDir + " " + dirName2;
				}
				else
				{
					try
					{
						string[] subDirs = Directory.GetDirectories(basePath, "[*");
						if (subDirs.Length != 0)
						{
							string subDirName = Path.GetFileName(subDirs[0]);
							outputName = dirName2 + " " + subDirName;
						}
					}
					catch { }
				}
			}

			string dbLogInfo = string.Empty;
			if (!is3ds && groupId != null && groupId.Length >= 12 && Regex.IsMatch(groupId.Substring(0, 12), "^[0-9a-fA-F]{12}$"))
			{
				string tid16 = groupId.Substring(0, 12).ToUpper() + "000";
				if (App.TitleDb.TryGetTitleInfo(tid16, out var entry) && entry != null)
				{
					if (!string.IsNullOrEmpty(entry.Name))
					{
						if (string.IsNullOrWhiteSpace(detectedGameName))
							detectedGameName = entry.Name.Trim();
						string safeName = string.Join("_", entry.Name.Split(Path.GetInvalidFileNameChars())).Replace(" ", "_");
						safeName = StormSwitchBox.Services.NszCompressionService.SanitizeFileName(safeName);
						outputName = safeName;
						if (pageTypeSnap == "Multi")
							outputName += "_Multi";
						else if (pageTypeSnap == "Update")
							outputName += "_Update";
					}
					int totalDlc = App.TitleDb.GetDlcCount(tid16);
					string remoteVer = entry.Version ?? string.Empty;
					dbLogInfo += "\n[NSWDB] Игра найдена: " + entry.Name;
					if (!string.IsNullOrEmpty(remoteVer))
						dbLogInfo += "\n[NSWDB] Актуальная версия патча: " + remoteVer;
					if (totalDlc > 0)
						dbLogInfo += $"\n[NSWDB] Всего выпущено DLC: {totalDlc}";
				}
			}

			List<string> inputFiles = new List<string>(files);
			if (inputFiles.Count > 1 && !is3ds)
			{
				inputFiles = inputFiles
					.OrderBy(f => fileStats.TryGetValue(f, out var st) ? st.SortOrder : 2)
					.ThenBy(f => f, StringComparer.OrdinalIgnoreCase)
					.ToList();
			}
			List<string> filesList = inputFiles
				.Where(p => !(fileStats.TryGetValue(p, out var st) && st.IsDir))
				.Select(p => Path.GetFileName(p) ?? p)
				.ToList();

			bool isSwitch2 = (groupId?.StartsWith("04", StringComparison.OrdinalIgnoreCase) == true)
				|| inputFiles.Any(f => (fileStats.TryGetValue(f, out var st) && st.IsDir && Switch2DumpHelper.IsSwitch2OrExtractedGameDumpDirectory(f))
					|| (File.Exists(f) && (Path.GetFileName(f).Contains("[04", StringComparison.OrdinalIgnoreCase)
						|| System.Text.RegularExpressions.Regex.IsMatch(Path.GetFileName(f), @"\b04[0-9A-Fa-f]{14}\b"))));

			string outFolder = isSwitch2
				? (!string.IsNullOrEmpty(App.Settings.Current.OutputFolderSwitch2) ? App.Settings.Current.OutputFolderSwitch2 : (!string.IsNullOrEmpty(App.Settings.Current.LastOutPath_Switch2) ? App.Settings.Current.LastOutPath_Switch2 : App.Settings.Current.OutputFolder))
				: (is3ds
					? (!string.IsNullOrEmpty(App.Settings.Current.OutputFolder3ds) ? App.Settings.Current.OutputFolder3ds : (!string.IsNullOrEmpty(App.Settings.Current.LastOutPath_3ds) ? App.Settings.Current.LastOutPath_3ds : App.Settings.Current.OutputFolder))
					: App.Settings.Current.OutputFolder);

			if (string.IsNullOrEmpty(outFolder))
				outFolder = pageOutFolderSnap;
			if (string.IsNullOrEmpty(outFolder) && inputFiles.Count > 0)
				outFolder = Path.GetDirectoryName(inputFiles[0]) ?? string.Empty;

			if (string.IsNullOrEmpty(detectedTitleId) && !string.IsNullOrWhiteSpace(groupId))
			{
				var mTid16 = Regex.Match(groupId, @"(?i)(?<![0-9a-f])([0-9a-f]{16})(?![0-9a-f])");
				if (mTid16.Success)
					detectedTitleId = mTid16.Groups[1].Value.ToUpperInvariant();
				else if (!is3ds && groupId.Length >= 12 && Regex.IsMatch(groupId.Substring(0, 12), "^[0-9a-fA-F]{12}$"))
					detectedTitleId = groupId.Substring(0, 12).ToUpperInvariant() + "000";
			}

			return (is3ds, targetFmt, fileStats, totalBytes, fileOnlyCount, ext, outputName, dbLogInfo, inputFiles, filesList, rFs, eFs, isSwitch2, outFolder, detectedTitleId, detectedGameName);
		}).ConfigureAwait(false);

		var tcs = new TaskCompletionSource(TaskCreationOptions.RunContinuationsAsynchronously);
		App.RunOnUI(delegate
		{
			try
			{
				bool is3ds = prepared.is3ds;
				string targetFmt = prepared.targetFmt;

				ProcessingTask? existingTask = null;
				string? groupBase = (groupId != null && groupId.Length >= 12) ? GetTitleGroupPrefix(groupId) : null;
				if ((pageTypeSnap == "Update" || pageTypeSnap == "Multi") && groupBase != null)
				{
					existingTask = Tasks.FirstOrDefault((ProcessingTask t) =>
						t.GroupId != null &&
						t.GroupId.Length >= 12 &&
						GetTitleGroupPrefix(t.GroupId) == groupBase &&
						t.Operation == pageTypeSnap &&
						string.Equals(t.TargetFormat, targetFmt, StringComparison.OrdinalIgnoreCase) &&
						t.Status == "Ожидание");

					if (existingTask != null && existingTask.InputFiles.Count > 0 && !string.IsNullOrEmpty(basePath))
					{
						string firstInput = existingTask.InputFiles[0];
						string existingDir = Directory.Exists(firstInput) ? firstInput : (Path.GetDirectoryName(firstInput) ?? "");
						string normalizedBase = Directory.Exists(basePath) ? basePath : (Path.GetDirectoryName(basePath) ?? basePath);

						bool isSameSource = string.Equals(existingDir.TrimEnd('\\', '/'), normalizedBase.TrimEnd('\\', '/'), StringComparison.OrdinalIgnoreCase)
							|| existingTask.InputFiles.Any(f => files.Contains(f, StringComparer.OrdinalIgnoreCase))
							|| existingDir.StartsWith(normalizedBase, StringComparison.OrdinalIgnoreCase)
							|| normalizedBase.StartsWith(existingDir, StringComparison.OrdinalIgnoreCase);

						if (!isSameSource)
							existingTask = null;
					}
				}
				else if (pageTypeSnap != "Verify")
				{
					existingTask = Tasks.FirstOrDefault((ProcessingTask t) =>
						t.Operation == pageTypeSnap &&
						string.Equals(t.TargetFormat, targetFmt, StringComparison.OrdinalIgnoreCase) &&
						t.Status == "Ожидание" &&
						t.InputFiles.Count == files.Count &&
						files.All(f => t.InputFiles.Contains(f, StringComparer.OrdinalIgnoreCase)));
				}

				if (existingTask != null)
				{
					if (string.IsNullOrWhiteSpace(existingTask.TitleId) && !string.IsNullOrWhiteSpace(prepared.detectedTitleId))
						existingTask.TitleId = prepared.detectedTitleId;
					if (string.IsNullOrWhiteSpace(existingTask.GameName) && !string.IsNullOrWhiteSpace(prepared.detectedGameName))
						existingTask.GameName = prepared.detectedGameName;
					if (existingTask.GameIcon == null && iconBytes != null && iconBytes.Length > 64)
					{
						existingTask.IconBytes = iconBytes;
						HistoryService.SaveTaskIconToCache(existingTask, iconBytes);
					}

					int added = 0;
					long addedBytes = 0;
					foreach (string f in files)
					{
						if (!existingTask.InputFiles.Contains<string>(f, StringComparer.OrdinalIgnoreCase))
						{
							existingTask.InputFiles.Add(f);
							if (prepared.fileStats.TryGetValue(f, out var st))
							{
								addedBytes += st.Size;
								if (!st.IsDir)
									existingTask.FilesList.Add(Path.GetFileName(f) ?? f);
							}
							else
							{
								existingTask.FilesList.Add(Path.GetFileName(f) ?? f);
							}
							added++;
						}
					}
					if (added > 0)
					{
						existingTask.SourceSizeBytes += addedBytes;
						existingTask.FilesCount = existingTask.FilesList.Count.ToString();
						existingTask.SourceFormat = DetermineSourceFormat(existingTask.InputFiles);
						string[] dirs = existingTask.InputFiles.Select(path => Path.GetDirectoryName(path)).Where(d => d != null).Select(d => d!).Distinct().ToArray();
						existingTask.InputFolders = string.Join("; ", dirs);
						if (prepared.rFs) existingTask.HasRomFs = "1";
						if (prepared.eFs) existingTask.HasExeFs = "1";
						bool mergedRom = existingTask.HasRomFs == "1";
						bool mergedExe = existingTask.HasExeFs == "1";
						if ((mergedRom || mergedExe || existingTask.InputFiles.Count > 1) && existingTask.Operation != "Verify" && existingTask.Operation != "Homebrew" && existingTask.Operation != "Unpack" && existingTask.Operation != "Pack" && existingTask.Operation != "Convert" && existingTask.Operation != "Update" && pageTypeSnap != "Pack" && pageTypeSnap != "Convert" && pageTypeSnap != "Update")
						{
							existingTask.Operation = "Multi";
							existingTask.SourceFormat = "MULTI";
						}
						App.Logger.Log($"К задаче {existingTask.Id} добавлены новые файлы ({added} шт.)");
						App.TicketHarvester.HarvestTicketsBackground(files);
					}
					else
					{
						App.Logger.Log($"Задача {existingTask.OutputFileName} уже в списке (целевой формат: {existingTask.TargetFormat}).");
					}
				}
				else
				{
					ObservableCollection<ProcessingTask> targetList = pageTypeSnap == "Verify" ? VerifyTasks : Tasks;
					string effectiveOp = pageTypeSnap;
					string effectiveSrcFmt = prepared.ext;
					var inputFiles = prepared.inputFiles;
					if ((prepared.rFs || prepared.eFs || inputFiles.Count > 1) && pageTypeSnap != "Verify" && pageTypeSnap != "Homebrew" && pageTypeSnap != "Unpack" && pageTypeSnap != "Pack" && pageTypeSnap != "Convert" && pageTypeSnap != "Update")
					{
						effectiveOp = "Multi";
						effectiveSrcFmt = "MULTI";
					}
					ProcessingTask task = new ProcessingTask
					{
						Id = $"T{targetList.Count + 1:D3}",
						GroupId = (groupId ?? ""),
						TitleId = prepared.detectedTitleId,
						GameName = prepared.detectedGameName,
						Operation = effectiveOp,
						SourceFormat = effectiveSrcFmt,
						IsSwitch2Task = prepared.isSwitch2,
						Is3dsTask = is3ds,
						BuildMode = multiBuildModeSnap,
						TargetFormat = targetFmt,
						SourceSizeBytes = prepared.totalBytes,
						TargetSize = "-",
						SizeDifference = "-",
						CompressionLevel = ProcessingTask.ComputeDefaultCompressionLevel(targetFmt, prepared.isSwitch2),
						FilesCount = prepared.fileOnlyCount.ToString(),
						InputFiles = inputFiles,
						FilesList = prepared.filesList,
						HasRomFs = (prepared.rFs ? "1" : "-"),
						HasExeFs = (prepared.eFs ? "1" : "-"),
						Status = "Ожидание",
						Progress = 0.0,
						InputFolders = string.Join("; ", inputFiles.Select((string path) => Path.GetDirectoryName(path) ?? string.Empty).Where(d => !string.IsNullOrEmpty(d)).Distinct()),
						OutputFolder = prepared.outFolder,
						OutputFileName = prepared.outputName,
						DeleteSourceAfterVerify = prepared.isSwitch2 ? App.Settings.Current.Switch2DeleteSourceOnSuccess : App.Settings.Current.DeleteSourceOnSuccess,
						LogDetails = "Готов к обработке..." + prepared.dbLogInfo
					};
					targetList.Add(task);
					if (iconBytes != null && iconBytes.Length > 64)
					{
						task.IconBytes = iconBytes;
						HistoryService.SaveTaskIconToCache(task, iconBytes);
					}
					else
					{
						HistoryService.TryLoadIconForTask(task);
					}
					App.Logger.Log($"Добавлена задача: {prepared.outputName} ({prepared.fileOnlyCount} файлов)");
					App.TicketHarvester.HarvestTicketsBackground(inputFiles);
				}
				tcs.SetResult();
			}
			catch (Exception ex)
			{
				tcs.SetException(ex);
			}
		});
		await tcs.Task.ConfigureAwait(false);
		if (iconBytes == null || iconBytes.Length == 0 || string.IsNullOrEmpty(groupId) || !(pageTypeSnap != "Verify"))
		{
			return;
		}
		string safeGroupId = string.Join("_", groupId.Split(Path.GetInvalidFileNameChars()));
		if (string.IsNullOrEmpty(safeGroupId))
		{
			return;
		}
		_ = Task.Run(delegate
		{
			try
			{
				string text = StormSwitchBox.Services.HistoryService.GetIconsDirectory();
				string path = Path.Combine(text, safeGroupId + ".png");
				File.WriteAllBytes(path, iconBytes);

				var match = System.Text.RegularExpressions.Regex.Match(groupId, @"(?i)\b([0-9a-f]{16})\b");
				if (match.Success)
				{
					string tid = match.Groups[1].Value.ToUpperInvariant();
					File.WriteAllBytes(Path.Combine(text, $"{tid}.png"), iconBytes);
				}
				else if (groupId.Length >= 12)
				{
					string prefix = groupId.Substring(0, 12).ToUpperInvariant();
					if (System.Text.RegularExpressions.Regex.IsMatch(prefix, @"^[0-9A-F]{12}$"))
					{
						File.WriteAllBytes(Path.Combine(text, $"{prefix}.png"), iconBytes);
					}
				}
			}
			catch
			{
			}
		});
	}

	private string GetOutPathForPage(string pageType)
	{
		string result = pageType switch
		{
			"Update" => App.Settings.Current.LastOutPath_Update, 
			"Unpack" => App.Settings.Current.LastOutPath_Unpack, 
			"Pack" => App.Settings.Current.LastOutPath_Pack, 
			"Convert" => App.Settings.Current.LastOutPath_Convert, 
			"Multi" => App.Settings.Current.LastOutPath_Multi, 
			"Homebrew" => App.Settings.Current.LastOutPath_Homebrew, 
			"ThreeDs" => !string.IsNullOrEmpty(App.Settings.Current.OutputFolder3ds) ? App.Settings.Current.OutputFolder3ds : App.Settings.Current.LastOutPath_3ds,
			_ => "", 
		};
		if (string.IsNullOrEmpty(result))
		{
			result = App.Settings.Current.OutputFolder;
		}
		return result;
	}

	private void DeleteTask(ProcessingTask? task)
	{
		if (task == null)
		{
			return;
		}
		ObservableCollection<ProcessingTask> targetList = task.Operation == "Verify" ? VerifyTasks : Tasks;
		if (!targetList.Contains(task))
		{
			return;
		}
		App.RunOnUI(delegate
		{
			try
			{
				targetList.Remove(task);
				task.Dispose();
				_isDirty = true;
				App.Logger.Log("Задача " + task.Id + " удалена");
				for (int i = 0; i < targetList.Count; i++)
				{
					targetList[i].Id = $"T{i + 1:D3}";
				}
			}
			catch (Exception ex)
			{
				App.Logger.Log("Ошибка при удалении задачи: " + ex.Message, LogLevel.Error);
			}
		});
	}

	private void ClearTasks()
	{
		if (_currentPageType == "Verify")
		{
			foreach (var t in VerifyTasks) t.Dispose();
			VerifyTasks.Clear();
			App.Logger.Log("Список проверок очищен");
		}
		else
		{
			foreach (var t in Tasks) t.Dispose();
			Tasks.Clear();
			_isDirty = true;
			SavePersistedTasks();
			App.Logger.Log("Список задач очищен");
		}
	}

	private void StopAllTasks()
	{
		App.Logger.Log("Остановка всех запущенных задач...", LogLevel.Warning);
		List<ProcessingTask> list = Tasks.Concat(VerifyTasks).ToList();
		foreach (ProcessingTask item in list)
		{
			if (item.IsRunning && item.Cts != null)
			{
				item.Cts.Cancel();
				item.Status = "Отменен";
				item.IsRunning = false;
				item.LogDetails += "\nЗадача была отменена пользователем.";
			}
		}
		Task.Run(() => 
		{
			Thread.Sleep(300);
			TempCleanupService.PurgeActiveTempDirectories();
		});
	}

	private void StartAllTasks()
	{
		Task.Run(async () => await StartAllTasksAsync());
	}

	public async Task StartAllTasksAsync()
	{
		App.Logger.Log("Запуск фоновой обработки очереди задач...");
		if (_isProcessingQueue)
		{
			return;
		}
		_isProcessingQueue = true;
		bool flag = _currentPageType == "Verify";
		ObservableCollection<ProcessingTask> targetList = (flag ? VerifyTasks : Tasks);
		int executedCount = 0;
		try
		{
			while (_isProcessingQueue)
			{
				int maxConcurrent = App.Settings.Current.ConcurrentTasks;
				if (maxConcurrent < 1)
				{
					maxConcurrent = 1;
				}
				int runningCount = 0;
				ProcessingTask? nextTask = null;
				bool hasWaitTasks = false;
				TaskCompletionSource<bool> tcs = new TaskCompletionSource<bool>();
				App.RunOnUI(delegate
				{
					int localRunning = targetList.Count((ProcessingTask t) => t.IsRunning);
					int totalActiveBuilds = Math.Max(localRunning, BuildConcurrencyCoordinator.ActiveBuildWorkers);
					runningCount = localRunning;
					hasWaitTasks = targetList.Any((ProcessingTask t) => t.Status == "Ожидание" || (t.IsPaused && !t.HasActiveWorker));
					if (totalActiveBuilds < maxConcurrent)
					{
						var runningTasks = targetList.Where((ProcessingTask t) => t.IsRunning).ToList();
						nextTask = targetList.FirstOrDefault((ProcessingTask t) => 
							(t.Status == "Ожидание" || (t.IsPaused && !t.HasActiveWorker)) && 
							!runningTasks.Any(r => HasResourceConflict(t, r)));

						if (nextTask != null)
						{
							if (!nextTask.IsPaused)
							{
								nextTask.Status = "Подготовка...";
								nextTask.IsRunning = true;
							}
						}
					}
					tcs.SetResult(result: true);
				});
				if (App.MainDispatcher != null)
				{
					await tcs.Task;
				}
				if (nextTask != null)
				{
					executedCount++;
					if (nextTask.IsPaused && !nextTask.HasActiveWorker)
					{
						ResumeTask(nextTask);
					}
					else
					{
						var taskToRun = nextTask;
						_ = Task.Run(() => ExecuteTaskSafelyAsync(taskToRun));
					}
				}
				else
				{
					if (!hasWaitTasks && runningCount == 0)
					{
						break;
					}
					await Task.Delay(500);
				}
			}
			if (executedCount > 0)
			{
				int failed = targetList.Count(t => t.Status == "Ошибка");
				string notifyMsg = (failed > 0)
					? $"Обработка завершена. Успешно: {executedCount - failed}, Ошибок: {failed}"
					: $"Обработка успешно завершена ({executedCount} задач)!";

				App.ShowToastNotification($"STORM SWITCH BOX {App.AppVersionString}", notifyMsg);
				App.RunOnUI(() =>
				{
					if (App.MainWindow is MainWindow mw)
					{
						mw.NotifyTaskBatchCompleted(notifyMsg);
						mw.UpdateTrayTooltip("Все задачи выполнены");
					}
				});
			}
		}
		catch (Exception ex)
		{
			App.Logger.Log("Критическая ошибка в главном цикле очереди: " + ex.Message, LogLevel.Error);
		}
		finally
		{
			_isProcessingQueue = false;
		}
	}

	private static bool HasResourceConflict(ProcessingTask a, ProcessingTask b)
	{
		if (a == null || b == null) return false;

		// 1. Проверка совпадения базового TitleID (GroupId)
		if (!string.IsNullOrEmpty(a.GroupId) && !string.IsNullOrEmpty(b.GroupId) &&
			a.GroupId.Length >= 12 && b.GroupId.Length >= 12 &&
			string.Equals(a.GroupId.Substring(0, 12), b.GroupId.Substring(0, 12), StringComparison.OrdinalIgnoreCase))
		{
			return true;
		}

		// 2. Проверка пересечения входных файлов
		if (a.InputFiles != null && b.InputFiles != null && a.InputFiles.Count > 0 && b.InputFiles.Count > 0)
		{
			if (a.InputFiles.Any(fa => b.InputFiles.Contains(fa, StringComparer.OrdinalIgnoreCase)))
			{
				return true;
			}
		}

		// 3. Проверка совпадения папки и базового имени выходного файла
		if (!string.IsNullOrEmpty(a.OutputFolder) && !string.IsNullOrEmpty(b.OutputFolder) &&
			string.Equals(a.OutputFolder, b.OutputFolder, StringComparison.OrdinalIgnoreCase))
		{
			if (!string.IsNullOrEmpty(a.OutputFileName) && !string.IsNullOrEmpty(b.OutputFileName) &&
				string.Equals(a.OutputFileName, b.OutputFileName, StringComparison.OrdinalIgnoreCase))
			{
				return true;
			}
		}

		return false;
	}

	private static string GetPersistedTasksPath()
	{
		string dir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "STORM SWITCH BOX");
		Directory.CreateDirectory(dir);
		return Path.Combine(dir, "persisted_tasks.json");
	}

	public void SavePersistedTasks()
	{
		_isDirty = true;
		Interlocked.Increment(ref _persistRequestVersion);
		if (Interlocked.CompareExchange(ref _persistLoopActive, 1, 0) == 0)
		{
			_ = RunCoalescedPersistLoopAsync();
		}
	}

	private async Task RunCoalescedPersistLoopAsync()
	{
		try
		{
			while (true)
			{
				// Коалесцируем всплески обновлений задач за 350 мс в одну атомарную запись
				await Task.Delay(350).ConfigureAwait(false);
				int targetVersion = Volatile.Read(ref _persistRequestVersion);

				List<PersistedTaskSnapshot>? snapshots = await CapturePersistedSnapshotsAsync().ConfigureAwait(false);
				if (snapshots != null)
				{
					await _persistSemaphore.WaitAsync().ConfigureAwait(false);
					try
					{
						await WritePersistedSnapshotsAsync(snapshots).ConfigureAwait(false);
					}
					finally
					{
						_persistSemaphore.Release();
					}
				}

				if (Volatile.Read(ref _persistRequestVersion) == targetVersion)
				{
					break;
				}
			}
		}
		catch (Exception ex)
		{
			App.Logger?.Log($"[Задачник] Ошибка сохранения задач: {ex.Message}", LogLevel.Warning);
		}
		finally
		{
			int lastSeen = Volatile.Read(ref _persistRequestVersion);
			Volatile.Write(ref _persistLoopActive, 0);
			if (Volatile.Read(ref _persistRequestVersion) != lastSeen &&
			    Interlocked.CompareExchange(ref _persistLoopActive, 1, 0) == 0)
			{
				_ = RunCoalescedPersistLoopAsync();
			}
		}
	}

	private Task<List<PersistedTaskSnapshot>?> CapturePersistedSnapshotsAsync()
	{
		if (App.MainDispatcher != null && !App.MainDispatcher.HasThreadAccess)
		{
			var tcs = new TaskCompletionSource<List<PersistedTaskSnapshot>?>(TaskCreationOptions.RunContinuationsAsynchronously);
			if (!App.MainDispatcher.TryEnqueue(() =>
			{
				try { tcs.TrySetResult(BuildPersistedSnapshotsOnUI()); }
				catch { tcs.TrySetResult(null); }
			}))
			{
				tcs.TrySetResult(null);
			}
			return tcs.Task;
		}
		return Task.FromResult<List<PersistedTaskSnapshot>?>(BuildPersistedSnapshotsOnUI());
	}

	private List<PersistedTaskSnapshot> BuildPersistedSnapshotsOnUI()
	{
		_isDirty = false;
		List<ProcessingTask> taskList = Tasks.ToList();

		var unfinishedTasks = taskList.Where(t =>
			t.IsRunning || t.IsPaused ||
			(t.Status != "Успешно" && t.Status != "Готово" && t.Status != "Отменено" && t.Status != "Отменен")
		).ToList();

		return unfinishedTasks.Select(t =>
		{
			var snap = new PersistedTaskSnapshot
			{
				Id = t.Id,
				GameName = t.GameName,
				Operation = t.Operation,
				SourceFormat = t.SourceFormat,
				TargetFormat = t.TargetFormat,
				Status = t.Status,
				Progress = t.Progress,
				SourceSize = t.SourceSize,
				TargetSize = t.TargetSize,
				OutputFolder = t.OutputFolder,
				OutputFileName = t.OutputFileName,
				LogDetails = (t.LogDetails != null && t.LogDetails.Length > 4000) ? t.LogDetails.Substring(t.LogDetails.Length - 4000) : (t.LogDetails ?? string.Empty),
				GroupId = t.GroupId,
				InputFiles = new List<string>(t.InputFiles ?? new List<string>()),
				FilesList = new List<string>(t.FilesList ?? new List<string>()),
				IsRuTrackerTask = t.IsRuTrackerTask,
				KeepExactOutputFileName = t.KeepExactOutputFileName,
				DeleteSourceAfterVerify = t.DeleteSourceAfterVerify,
				HasCustomDeleteSourceSetting = t.HasCustomDeleteSourceSetting,
				ProtectedLocalInputPaths = new List<string>(t.ProtectedLocalInputPaths ?? new List<string>()),

				SourceSizeBytes = t.SourceSizeBytes,
				SizeDifference = t.SizeDifference,
				CompressionLevel = t.CompressionLevel,
				FilesCount = t.FilesCount,
				InputFolders = t.InputFolders,
				TitleId = t.TitleId,
				Is3dsTask = t.Is3dsTask,
				IsSwitch2Task = t.IsSwitch2Task,
				BuildMode = t.BuildMode,
				HasRomFs = t.HasRomFs,
				HasExeFs = t.HasExeFs,
				HasSaveData = t.HasSaveData,
				SaveDataFolder = t.SaveDataFolder,
				SaveFilesCount = t.SaveFilesCount,
				ModNameRomFs = t.ModNameRomFs,
				ModNameExeFs = t.ModNameExeFs,
				IconBytes = null,
				CustomMetadata = CloneMetadataLight(t.CustomMetadata)
			};

			if (t.IconBytes != null && t.IconBytes.Length > 64)
			{
				var cachedTaskRef = t;
				var cachedIconCopy = t.IconBytes;
				_ = Task.Run(() =>
				{
					try { HistoryService.SaveTaskIconToCache(cachedTaskRef, cachedIconCopy); } catch { }
				});
			}

			if (t.IsRuTrackerTask && t.RuTrackerPayload != null)
			{
				var payload = t.RuTrackerPayload;
				string ih = payload.Topic?.InfoHash ?? string.Empty;
				if (string.IsNullOrWhiteSpace(ih) && payload.MagnetLink != null)
					ih = payload.MagnetLink.InfoHashes.V1OrV2.ToHex().ToUpperInvariant();
				if (string.IsNullOrWhiteSpace(ih) && payload.TorrentBytes != null && payload.TorrentBytes.Length > 64 &&
					MonoTorrent.Torrent.TryLoad(payload.TorrentBytes, out var parsedTor) && parsedTor != null)
					ih = parsedTor.InfoHashes.V1OrV2.ToHex().ToUpperInvariant();

				string cleanHash = (ih ?? string.Empty).Trim().ToUpperInvariant();
				string cachePath = cleanHash.Length == 40 ? RuTrackerModService.GetCachedTorrentFilePath(cleanHash) : string.Empty;
				if (cleanHash.Length == 40 && payload.TorrentBytes != null && payload.TorrentBytes.Length > 64)
				{
					byte[] torBytesCopy = payload.TorrentBytes;
					_ = Task.Run(() =>
					{
						try { RuTrackerModService.TrySaveCachedTorrentBytes(cleanHash, torBytesCopy); } catch { }
					});
				}

				snap.RuTrackerSnapshot = new RuTrackerTaskSnapshot
				{
					TopicId = payload.Topic?.TopicId ?? "",
					TopicTitle = payload.Topic?.Title ?? t.GameName,
					Category = payload.Topic?.Category ?? "",
					Seeds = payload.Topic?.Seeds ?? 0,
					MagnetUri = payload.MagnetLink?.ToV1String() ?? payload.MagnetLink?.ToString() ?? payload.Topic?.MagnetUri ?? "",
					InfoHash = cleanHash,
					DirectTorrentUrl = payload.Topic?.DirectTorrentUrl ?? "",
					TorrentCachePath = cachePath,
					TorrentBytes = null,
					TorrentFiles = payload.TorrentFiles.Select(tf => new PersistedTorrentFileItem
					{
						RelativePath = tf.RelativePath,
						Length = tf.Length,
						IsSelected = tf.IsSelected,
						CategoryBadge = tf.CategoryBadge,
						IsRealTorrentFile = tf.IsRealTorrentFile,
						IsLocalPcFile = tf.IsLocalPcFile,
						LocalPcPath = tf.LocalPcPath,
						IsLocalDirectory = tf.IsLocalDirectory
					}).ToList(),
					CloudLinks = new List<string>(payload.CloudLinks ?? new List<string>()),
					TargetReleaseDir = payload.TargetReleaseDir,
					CustomModTitle = payload.CustomModTitle,
					AutoBuild = payload.AutoBuild,
					HasTorrentSource = payload.HasTorrentSource,
					SharedReleaseDir = payload.SharedReleaseDir,
					AppendAutoTags = payload.AppendAutoTags,
					SlotNumber = payload.SlotNumber,
					TotalSlots = payload.TotalSlots,
					SlotGameTitle = payload.SlotGameTitle,
					PosterUrl = payload.PosterUrl,
					LocalPcInputPaths = new List<string>(payload.LocalPcInputPaths ?? new List<string>())
				};
			}
			return snap;
		}).ToList();
	}

	private static void DeletePersistedFilesSafe(string p)
	{
		try { if (File.Exists(p)) { SafeFileOperations.ResetFileAttributesSafe(p); File.Delete(p); } } catch { }
		try
		{
			string? dir = Path.GetDirectoryName(p);
			if (!string.IsNullOrEmpty(dir) && Directory.Exists(dir))
			{
				foreach (var stale in Directory.GetFiles(dir, "persisted_tasks.json*.tmp"))
				{
					try { SafeFileOperations.ResetFileAttributesSafe(stale); File.Delete(stale); } catch { }
				}
			}
		}
		catch { }
	}

	private static async Task WritePersistedSnapshotsAsync(List<PersistedTaskSnapshot> snapshots)
	{
		string p = GetPersistedTasksPath();
		if (snapshots.Count == 0)
		{
			DeletePersistedFilesSafe(p);
			return;
		}

		string json = System.Text.Json.JsonSerializer.Serialize(snapshots, _persistJsonOptions);
		await SafeFileOperations.WriteAllTextAtomicAsync(p, json).ConfigureAwait(false);
	}

	public void SaveTasksOnExit()
	{
		try
		{
			foreach (var task in Tasks)
			{
				if (task.IsRunning && !task.IsPaused)
				{
					task.Pause();
					task.Status = "⏸ Сохранено на паузе";
				}
			}
			Interlocked.Increment(ref _persistRequestVersion);
			var snapshots = BuildPersistedSnapshotsOnUI();
			bool acquired = _persistSemaphore.Wait(3000);
			try
			{
				string p = GetPersistedTasksPath();
				if (snapshots.Count == 0)
				{
					DeletePersistedFilesSafe(p);
				}
				else
				{
					string json = System.Text.Json.JsonSerializer.Serialize(snapshots, _persistJsonOptions);
					SafeFileOperations.WriteAllTextAtomic(p, json);
				}
			}
			finally
			{
				if (acquired) _persistSemaphore.Release();
			}
		}
		catch { }
	}

	private static GameMetadataEditModel? CloneMetadataLight(GameMetadataEditModel? src)
	{
		if (src == null) return null;
		return new GameMetadataEditModel
		{
			TitleId = src.TitleId,
			Version = src.Version,
			TitleNameRussian = src.TitleNameRussian,
			TitleNameEnglish = src.TitleNameEnglish,
			Publisher = src.Publisher,
			SourceFilePath = src.SourceFilePath,
			CustomIconPath = src.CustomIconPath,
			OriginalIconBytes = null,
			CustomIconBytes = null,
			RawNacpBytes = null,
			TempExtractDir = src.TempExtractDir,
			ModNameRomFs = src.ModNameRomFs,
			ModNameExeFs = src.ModNameExeFs,
			HasRomFs = src.HasRomFs,
			HasExeFs = src.HasExeFs,
			Is3ds = src.Is3ds,
			BadgeRus = src.BadgeRus,
			Badge60Fps = src.Badge60Fps,
			BadgeMod = src.BadgeMod,
			BadgeAllDlc = src.BadgeAllDlc,
			CustomBadgeText = src.CustomBadgeText,
			BadgePosition = src.BadgePosition,
			CustomAudioWavPath = src.CustomAudioWavPath
		};
	}

	public void LoadPersistedTasks()
	{
		try
		{
			RuTrackerDownloadQueueService.Instance.EnsureInitialized();

			string p = GetPersistedTasksPath();
			List<PersistedTaskSnapshot>? snapshots = null;
			if (File.Exists(p))
			{
				string json = File.ReadAllText(p);
				snapshots = System.Text.Json.JsonSerializer.Deserialize<List<PersistedTaskSnapshot>>(json);
				DeletePersistedFilesSafe(p);
			}

			var rtSnapshots = new List<PersistedTaskSnapshot>();
			int localRestartCount = 0;

			if (snapshots != null && snapshots.Count > 0)
			{
				foreach (var snap in snapshots)
				{
					if (snap.IsRuTrackerTask && snap.RuTrackerSnapshot != null)
					{
						if (snap.RuTrackerSnapshot.TorrentBytes == null &&
							(!string.IsNullOrWhiteSpace(snap.RuTrackerSnapshot.InfoHash) || !string.IsNullOrWhiteSpace(snap.RuTrackerSnapshot.TorrentCachePath)))
						{
							try
							{
								string cp = !string.IsNullOrWhiteSpace(snap.RuTrackerSnapshot.TorrentCachePath)
									? snap.RuTrackerSnapshot.TorrentCachePath
									: RuTrackerModService.GetCachedTorrentFilePath(snap.RuTrackerSnapshot.InfoHash);
								if (!string.IsNullOrEmpty(cp) && File.Exists(cp) && new FileInfo(cp).Length > 64)
								{
									snap.RuTrackerSnapshot.TorrentBytes = File.ReadAllBytes(cp);
								}
							}
							catch { }
						}
						rtSnapshots.Add(snap);
						continue;
					}

					if (snap.Status == "Успешно" || snap.Status == "Готово" || snap.Status == "Отменено" || snap.Status == "Отменен")
						continue;
					if (RuTrackerDownloadQueueService.HasBuiltOutputOnDisk(snap.TargetFormat, snap.OutputFolder, snap.TitleId, null, snap.GameName))
						continue;

					var validInputs = (snap.InputFiles ?? new List<string>()).Where(f => File.Exists(f) || Directory.Exists(f)).ToList();
					if (validInputs.Count == 0)
						continue;

					bool restoredDeleteSource = (snap.IsRuTrackerTask || snap.RuTrackerSnapshot != null || snap.HasCustomDeleteSourceSetting)
						? snap.DeleteSourceAfterVerify
						: (snap.IsSwitch2Task ? App.Settings.Current.Switch2DeleteSourceOnSuccess : App.Settings.Current.DeleteSourceOnSuccess);

					var task = new ProcessingTask
					{
						Id = Guid.NewGuid().ToString("N").Substring(0, 8),
						GameName = snap.GameName,
						Operation = snap.Operation,
						SourceFormat = snap.SourceFormat,
						TargetFormat = snap.TargetFormat,
						Status = "Ожидание",
						Progress = 0,
						SourceSize = snap.SourceSize,
						TargetSize = string.Empty,
						OutputFolder = snap.OutputFolder,
						OutputFileName = snap.OutputFileName,
						LogDetails = "[Автоперезапуск] Незавершённая задача очищена и добавлена заново после запуска программы.",
						GroupId = snap.GroupId,
						InputFiles = validInputs,
						FilesList = snap.FilesList ?? new List<string>(),
						IsRuTrackerTask = false,
						KeepExactOutputFileName = snap.KeepExactOutputFileName,
						DeleteSourceAfterVerify = restoredDeleteSource,
						HasCustomDeleteSourceSetting = snap.HasCustomDeleteSourceSetting,
						ProtectedLocalInputPaths = new List<string>(snap.ProtectedLocalInputPaths ?? new List<string>()),
						IsRunning = false,
						IsPaused = false,
						HasActiveWorker = false,
						SourceSizeBytes = snap.SourceSizeBytes,
						SizeDifference = string.Empty,
						CompressionLevel = snap.CompressionLevel,
						FilesCount = snap.FilesCount,
						InputFolders = snap.InputFolders,
						TitleId = snap.TitleId,
						Is3dsTask = snap.Is3dsTask,
						IsSwitch2Task = snap.IsSwitch2Task,
						BuildMode = snap.BuildMode,
						HasRomFs = snap.HasRomFs,
						HasExeFs = snap.HasExeFs,
						HasSaveData = snap.HasSaveData,
						SaveDataFolder = snap.SaveDataFolder,
						SaveFilesCount = snap.SaveFilesCount,
						ModNameRomFs = snap.ModNameRomFs,
						ModNameExeFs = snap.ModNameExeFs,
						IconBytes = null,
						CustomMetadata = CloneMetadataLight(snap.CustomMetadata)
					};
					task.PauseEvent.Set();

					if (string.IsNullOrWhiteSpace(task.TitleId))
					{
						task.TitleId = HistoryService.ExtractTitleId(task) ?? string.Empty;
					}

					task.EnsureSourceMetricsPopulated();
					HistoryService.TryLoadIconForTask(task);
					Tasks.Add(task);
					localRestartCount++;
				}
			}

			try
			{
				RuTrackerDownloadQueueService.Instance.BindRestoredTasksFromViewModel(this, rtSnapshots);
			}
			catch { }

			if (localRestartCount > 0 || rtSnapshots.Count > 0)
			{
				SavePersistedTasks();
				App.Logger?.Log($"[Задачник] Незавершённые задачи очищены и перезапущены заново (локальных: {localRestartCount}, RuTracker: {rtSnapshots.Count}).", LogLevel.Info);
			}

			if (localRestartCount > 0)
			{
				_ = Task.Run(async () =>
				{
					await Task.Delay(1200).ConfigureAwait(false);
					try { await StartAllTasksAsync().ConfigureAwait(false); } catch { }
				});
			}
		}
		catch (Exception ex)
		{
			App.Logger?.Log($"[Задачник] Ошибка загрузки сохраненных задач: {ex.Message}", LogLevel.Warning);
		}
	}

	public void PauseTask(ProcessingTask task)
	{
		task.Pause();
		SavePersistedTasks();
	}

	public void ResumeTask(ProcessingTask task)
	{
		task.EnsureSourceMetricsPopulated();
		if (task.GameIcon == null)
		{
			HistoryService.TryLoadIconForTask(task);
		}

		if (task.IsRuTrackerTask && task.RuTrackerPayload != null && !task.HasActiveWorker)
		{
			if (RuTrackerDownloadQueueService.Instance.TryResumeTaskFromViewModel(task, this))
			{
				SavePersistedTasks();
				return;
			}
		}

		if (!task.HasActiveWorker)
		{
			task.HasActiveWorker = true;
			task.IsPaused = false;
			task.IsRunning = true;
			task.PauseEvent.Set();
			task.Status = "Возобновление...";
			var cts = new CancellationTokenSource();
			task.Cts = cts;

			task.OnPauseRequested = () =>
			{
				task.Pause();
				SavePersistedTasks();
			};
			task.OnResumeRequested = () =>
			{
				task.Resume();
				SavePersistedTasks();
			};
			task.OnCancelRequested = () =>
			{
				task.Cancel();
				SavePersistedTasks();
			};

			if (task.IsRuTrackerTask && task.RuTrackerPayload != null)
			{
				_ = Task.Run(async () =>
				{
					await Views.Dialogs.RuTrackerModDownloaderDialog.ExecuteRuTrackerPipelineAsync(task, task.RuTrackerPayload, this, App.RuTrackerMod);
					SavePersistedTasks();
				});
			}
			else
			{
				_ = Task.Run(async () =>
				{
					await ExecuteTaskSafelyAsync(task);
					SavePersistedTasks();
				});
			}
		}
		else
		{
			task.Resume();
		}
		SavePersistedTasks();
	}

	public void SetTaskDeleteSourceAfterVerify(ProcessingTask? task, bool deleteSource)
	{
		if (task == null || !task.CanChangeDeleteSourceAfterVerify)
			return;

		task.DeleteSourceAfterVerify = deleteSource;
		task.HasCustomDeleteSourceSetting = true;

		bool synced = Services.RuTrackerDownloadQueueService.Instance.SyncDeleteSourceFromTask(task, deleteSource);
		if (!synced)
		{
			string msg = deleteSource
				? "Режим задачи обновлён вручную: исходные файлы будут удалены после успешной проверки."
				: "Режим задачи обновлён вручную: исходные файлы останутся на диске.";
			task.LogDetails += $"\n{msg}";
			App.Logger?.Log($"[{task.OutputFileName}] {msg}", LogLevel.Info);
			SavePersistedTasks();
		}
	}

	private async Task ExecuteTaskSafelyAsync(ProcessingTask task)
	{
		task.HasActiveWorker = true;
		bool buildSlotAcquired = false;
		var slotToken = task.Cts?.Token ?? CancellationToken.None;
		try
		{
			await BuildConcurrencyCoordinator.AcquireBuildSlotAsync(slotToken).ConfigureAwait(false);
			buildSlotAcquired = true;

			App.RunOnUI(() =>
			{
				task.EnsureSourceMetricsPopulated();
				if (task.GameIcon == null)
				{
					HistoryService.TryLoadIconForTask(task);
				}
			});

			await ExecuteTaskAsync(task);
			App.RunOnUI(delegate
			{
				if (task.Status != "Отменено" && task.Status != "Ошибка" && task.Status != "Отменен")
				{
					if (task.Status == "Подготовка..." || task.Status == "Сжатие..." || task.Status == "Распаковка..." || task.Status == "Сборка..." || task.Status == "Ожидание" || string.IsNullOrEmpty(task.Status))
					{
						task.Status = "Успешно";
					}
				}
				task.IsRunning = false;

				task.EnsureFinalMetricsPopulated();

				// Удаление исходных файлов после успешной проверки выходного контейнера (отдельно для RuTracker и основных задач)
				bool defaultDeleteSetting = task.IsSwitch2Task
					? App.Settings.Current.Switch2DeleteSourceOnSuccess
					: App.Settings.Current.DeleteSourceOnSuccess;
				bool shouldDeleteSource = (task.IsRuTrackerTask || task.RuTrackerPayload != null || task.HasCustomDeleteSourceSetting)
					? task.DeleteSourceAfterVerify
					: defaultDeleteSetting;
				if ((task.Status == "Успешно" || task.Status == "Готово") && shouldDeleteSource && task.InputFiles != null)
				{
					static bool IsPathInsideDirectory(string filePath, string? dirPath)
					{
						if (string.IsNullOrWhiteSpace(filePath) || string.IsNullOrWhiteSpace(dirPath))
							return false;
						try
						{
							string normFile = System.IO.Path.GetFullPath(filePath);
							string normDir = System.IO.Path.GetFullPath(dirPath).TrimEnd('\\', '/');
							return normFile.Equals(normDir, StringComparison.OrdinalIgnoreCase) ||
								normFile.StartsWith(normDir + System.IO.Path.DirectorySeparatorChar, StringComparison.OrdinalIgnoreCase);
						}
						catch { return false; }
					}

					foreach (var file in task.InputFiles)
					{
						try
						{
							if (task.ProtectedLocalInputPaths != null && task.ProtectedLocalInputPaths.Any(p => IsPathInsideDirectory(file, p)))
							{
								App.Logger.Log($"[Очистка] Локальный файл с ПК сохранён (не удаляется): {System.IO.Path.GetFileName(file)}", LogLevel.Info);
								continue;
							}

							if (task.IsRuTrackerTask && task.RuTrackerPayload != null)
							{
								bool insideTarget = IsPathInsideDirectory(file, task.RuTrackerPayload.TargetReleaseDir);
								bool insideShared = IsPathInsideDirectory(file, task.RuTrackerPayload.SharedReleaseDir);
								if (!insideTarget && !insideShared)
								{
									App.Logger.Log($"[Очистка] Внешний файл вне папки раздачи сохранён (не удаляется): {System.IO.Path.GetFileName(file)}", LogLevel.Info);
									continue;
								}
							}

							if (System.IO.File.Exists(file))
							{
								// Проверяем: используется ли этот же файл другими ожидающими или выполняющимися задачами
								bool isNeededByOtherTasks = Tasks.Any(otherTask =>
									otherTask != task &&
									(otherTask.Status == "Ожидание" || otherTask.IsRunning) &&
									otherTask.InputFiles != null &&
									otherTask.InputFiles.Contains(file, StringComparer.OrdinalIgnoreCase));

								if (!isNeededByOtherTasks)
								{
									System.IO.File.Delete(file);
									App.Logger.Log($"[Очистка] Исходный файл удален: {System.IO.Path.GetFileName(file)}", LogLevel.Info);
								}
								else
								{
									App.Logger.Log($"[Очистка] Исходный файл {System.IO.Path.GetFileName(file)} пока сохранен (используется другими задачами в очереди).", LogLevel.Debug);
								}
							}
						}
						catch (Exception delEx)
						{
							App.Logger.Log($"[Очистка] Не удалось удалить исходный файл {System.IO.Path.GetFileName(file)}: {delEx.Message}", LogLevel.Warning);
						}
					}

					// Если у задачи RuTracker остались временные папки раздачи (Part_... или общая папка релиза), безопасно удаляем их
					if (task.RuTrackerPayload != null)
					{
						try
						{
							string safeOutDir = Views.Dialogs.RuTrackerModDownloaderDialog.ResolveRuTrackerFinalOutputFolder(task.TargetFormat, task.TitleId, task.OutputFolder);
							if (!string.IsNullOrWhiteSpace(task.RuTrackerPayload.TargetReleaseDir))
							{
								Views.Dialogs.RuTrackerModDownloaderDialog.CleanupRuTrackerReleaseDirectory(task.RuTrackerPayload.TargetReleaseDir, safeOutDir);
							}
							if (!string.IsNullOrWhiteSpace(task.RuTrackerPayload.SharedReleaseDir) &&
								!string.Equals(task.RuTrackerPayload.SharedReleaseDir, task.RuTrackerPayload.TargetReleaseDir, StringComparison.OrdinalIgnoreCase))
							{
								bool neededBySibling = Tasks.Any(other =>
									other != task &&
									other.Status != "Успешно" &&
									other.Status != "Готово" &&
									other.Status != "Отменено" &&
									other.RuTrackerPayload != null &&
									string.Equals(other.RuTrackerPayload.SharedReleaseDir, task.RuTrackerPayload.SharedReleaseDir, StringComparison.OrdinalIgnoreCase));
								if (!neededBySibling)
								{
									Views.Dialogs.RuTrackerModDownloaderDialog.CleanupRuTrackerReleaseDirectory(task.RuTrackerPayload.SharedReleaseDir, safeOutDir);
								}
							}
						}
						catch { }
					}
				}

				AppendStyledSummary(task, task.Status);
				HistoryService.AddToHistory(task);

				if (App.Settings.Current.EnableSoundNotifications && (task.Status == "Успешно" || task.Status == "Готово"))
				{
					try { System.Media.SystemSounds.Asterisk.Play(); } catch { }
				}
			});
		}
		catch (OperationCanceledException)
		{
			App.RunOnUI(delegate
			{
				task.Status = "Отменено";
				task.IsRunning = false;
				task.LogDetails += "\n⚠️ [Отмена] Задача была отменена пользователем.";
				AppendStyledSummary(task, task.Status);
				HistoryService.AddToHistory(task);
			});
		}
		catch (Exception ex)
		{
			Exception ex2 = ex;
			Exception ex3 = ex2;
			App.RunOnUI(delegate
			{
				task.Status = "Ошибка";
				task.IsRunning = false;
				ProcessingTask processingTask = task;
				string errMsg = !string.IsNullOrWhiteSpace(ex3.Message) ? ex3.Message : ex3.GetType().Name;
				if (ex3.InnerException != null && !string.IsNullOrWhiteSpace(ex3.InnerException.Message))
				{
					errMsg += $" ({ex3.InnerException.Message})";
				}
				processingTask.LogDetails = processingTask.LogDetails + "\nКритическая ошибка: " + errMsg;
				AppendStyledSummary(task, task.Status);
				HistoryService.AddToHistory(task);
			});
		}
		finally
		{
			if (buildSlotAcquired)
				BuildConcurrencyCoordinator.ReleaseBuildSlot();
			task.HasActiveWorker = false;
			App.RunOnUI(() => SavePersistedTasks());
		}
	}

	private void AppendStyledSummary(ProcessingTask task, string status)
	{
		var sb = new System.Text.StringBuilder();
		sb.AppendLine();
		sb.AppendLine("╔════════════════════════════════════════════════════════════╗");
		sb.AppendLine("║                РЕЗУЛЬТАТ ВЫПОЛНЕНИЯ РАБОТЫ                 ║");
		sb.AppendLine("╚════════════════════════════════════════════════════════════╝");
		
		string opName = task.OperationDisplay;
		sb.AppendLine($"  ▶ Операция: {opName}");
		
		string statusEmoji = (status == "Успешно" || status == "Готово" || status == "Ок" || status == "Да") ? "✅" : "❌";
		sb.AppendLine($"  ▶ Статус: {statusEmoji} {status}");
		
		if (!string.IsNullOrEmpty(task.GameName))
		{
			sb.AppendLine($"  ▶ Игра: {task.GameName}");
		}
		
		if (task.InputFiles != null && task.InputFiles.Count > 0)
		{
			sb.AppendLine("  ▶ Входные файлы:");
			foreach (var file in task.InputFiles)
			{
				sb.AppendLine($"     • {System.IO.Path.GetFileName(file)}");
			}
		}
		else if (!string.IsNullOrEmpty(task.InputFolders))
		{
			sb.AppendLine("  ▶ Входные папки:");
			var folders = task.InputFolders.Split(';');
			foreach (var folder in folders)
			{
				if (!string.IsNullOrEmpty(folder.Trim()))
				{
					sb.AppendLine($"     • {folder.Trim()}");
				}
			}
		}
		
		if (task.Operation == "Unpack")
		{
			sb.AppendLine($"  ▶ Распаковано в папку: {task.OutputFolder}");
		}
		else if (!string.IsNullOrEmpty(task.OutputFolder))
		{
			string primaryExt = task.GetPrimaryExtension();
			string outName = string.IsNullOrEmpty(task.OutputFileName) ? "Packed" : task.OutputFileName;
			if (!outName.EndsWith(primaryExt, StringComparison.OrdinalIgnoreCase))
			{
				outName += primaryExt;
			}
			string outPath = System.IO.Path.Combine(task.OutputFolder, outName);
			if (task.IsDualFormat)
			{
				string secExt = task.GetSecondaryExtension();
				string secPath = System.IO.Path.Combine(task.OutputFolder, System.IO.Path.GetFileNameWithoutExtension(outName) + secExt);
				sb.AppendLine("  ▶ Выходные файлы:");
				sb.AppendLine($"     • {outPath}");
				sb.AppendLine($"     • {secPath}");
			}
			else
			{
				sb.AppendLine($"  ▶ Выходной файл: {outPath}");
			}
		}
		
		sb.AppendLine("  ▶ Подробности:");
		if (status == "Успешно" || status == "Готово")
		{
			switch (task.Operation)
			{
				case "Unpack":
					sb.AppendLine("     ✓ Успешно произведена распаковка файлов игрового контейнера.");
					sb.AppendLine("     ✓ Файлы RomFS и ExeFS извлечены с заменой в указанную директорию.");
					break;
				case "Pack":
					sb.AppendLine($"     ✓ Произведена упаковка папки в контейнер {task.TargetFormat.ToUpper()}.");
					sb.AppendLine("     ✓ Все файлы RomFS/ExeFS успешно собраны в единый пакет.");
					break;
				case "Convert":
					sb.AppendLine($"     ✓ Произведена конвертация исходного файла в формат {task.TargetFormat.ToUpper()}.");
					sb.AppendLine("     ✓ Структура разделов и метаданные сохранены.");
					break;
				case "Update":
					sb.AppendLine("     ✓ Сшито обновление с базовым файлом игры (HardPatch).");
					sb.AppendLine("     ✓ Изменения успешно интегрированы в выходной файл.");
					break;
				case "Multi":
					sb.AppendLine("     ✓ Сшито базовое приложение, обновления и DLC в единый пакет.");
					sb.AppendLine($"     ✓ Сгенерирован мульти-контент в формате {task.TargetFormat.ToUpper()}.");
					break;
				case "Verify":
					sb.AppendLine("     ✓ Произведена верификация структуры и целостности контейнера.");
					sb.AppendLine($"     ✓ Тип: {task.VerifyType} | Структура: {task.VerifyStructure}");
					break;
				default:
					sb.AppendLine("     ✓ Обработка успешно завершена.");
					break;
			}
		}
		else
		{
			sb.AppendLine("     ❌ Во время обработки произошла ошибка. Проверьте лог выше.");
		}
		
		sb.AppendLine("══════════════════════════════════════════════════════════════");
		task.LogDetails += sb.ToString();
	}

	private async Task ExecuteTaskAsync(ProcessingTask task)
	{
		CancellationTokenSource cts = new CancellationTokenSource();
		task.Cts = cts;

		if (task.Is3dsTask)
		{
			task.IsRunning = true;
			try
			{
				if (task.Operation == "Verify")
				{
					bool allValid = true;
					string z3dsSummary = string.Empty;
					foreach (string f in task.InputFiles)
					{
						if (cts.IsCancellationRequested) break;
						string extLower = Path.GetExtension(f).ToLowerInvariant();
						if (ThreeDsBundleService.IsBundleExtension(extLower) || ThreeDsBundleService.IsBundleFile(f))
						{
							var bcheck = ThreeDsBundleService.VerifyBundleIntegrity(f);
							if (!bcheck.IsValid) allValid = false;
							z3dsSummary = bcheck.Details;
						}
						else if (extLower == ".elf" || extLower == ".axf")
						{
							byte[] hdr4 = new byte[4];
							using (var fsElf = File.OpenRead(f))
							{
								bool ok = fsElf.Read(hdr4, 0, 4) == 4 && hdr4[0] == 0x7F && hdr4[1] == (byte)'E' && hdr4[2] == (byte)'L' && hdr4[3] == (byte)'F';
								if (!ok) allValid = false;
								z3dsSummary = ok ? $"Корректный ARM11 {extLower.TrimStart('.').ToUpperInvariant()} (0x7F ELF)" : "Повреждён заголовок ELF/AXF";
							}
						}
						else if (extLower == ".artic")
						{
							string uriTxt = File.ReadAllText(f, System.Text.Encoding.UTF8).Trim();
							bool ok = uriTxt.StartsWith("articbase://", StringComparison.OrdinalIgnoreCase)
								|| uriTxt.StartsWith("articinio://", StringComparison.OrdinalIgnoreCase)
								|| uriTxt.StartsWith("articinin://", StringComparison.OrdinalIgnoreCase);
							if (!ok) allValid = false;
							z3dsSummary = ok ? $"Указатель сетевого стриминга Artic Base: {uriTxt}" : "Некорректный URI в .artic (ожидается articbase://)";
						}
						else if (Z3dsService.IsZ3dsFile(f))
						{
							var zcheck = Z3dsService.VerifyZ3dsIntegrity(f);
							if (!zcheck.IsValid) allValid = false;
							z3dsSummary = zcheck.Details;
						}
						var meta = await App.Nintendo3ds.Parse3dsFileAsync(f);
						task.VerifyType = meta.ContentType;
						task.VerifyStructure = meta.FileFormat;
						task.VerifyTitleId = meta.TitleId;
						task.VerifyVersion = meta.Version;
					}
					if (!cts.IsCancellationRequested)
					{
						App.RunOnUI(() =>
						{
							task.Status = allValid ? "Корректна" : "Ошибка";
							task.IsRunning = false;
							task.LogDetails += allValid
								? $"\n✅ [3DS Verify] Структура файла корректна. {(string.IsNullOrEmpty(z3dsSummary) ? "" : z3dsSummary)}"
								: $"\n❌ [3DS Verify] Проверка не пройдена. {z3dsSummary}";
						});
					}
					return;
				}
				if (task.Operation == "Update" || task.Operation == "Multi")
				{
					string outExt = task.GetPrimaryExtension().TrimStart('.');
					string outPath = Path.Combine(task.OutputFolder, task.OutputFileName + "." + outExt);
					await PreAnalyzeFilesAsync(task, task.InputFiles);
					await App.Nintendo3ds.Build3dsMultiContentAsync(task, task.InputFiles, outPath, task.TargetFormat ?? "3DS", cts.Token);
					return;
				}
				if (task.Operation == "Unpack")
				{
					string inputPath = task.InputFiles.FirstOrDefault() ?? "";
					string outBaseFolder = ResolveSafeOutputDirectory(task, "3DS_Unpack", inputPath, "Unpack_3DS");
					string outName = !string.IsNullOrWhiteSpace(task.OutputFileName) ? task.OutputFileName : Path.GetFileNameWithoutExtension(inputPath);
					string sanitizedName = ProcessingTask.SanitizeFileName(outName);
					string finalUnpackDir = outBaseFolder.EndsWith("_Unpacked", StringComparison.OrdinalIgnoreCase)
						? outBaseFolder
						: Path.Combine(outBaseFolder, $"{sanitizedName}_Unpacked");
					Directory.CreateDirectory(finalUnpackDir);
					task.OutputFolder = finalUnpackDir;
					await App.Nintendo3ds.Unpack3dsContainerAsync(task, inputPath, finalUnpackDir, cts.Token);
					long dirSize = GetDirectoryTotalSize(finalUnpackDir);
					task.TargetSize = ProcessingTask.FormatSize(dirSize);
					task.EnsureFinalMetricsPopulated(finalUnpackDir);
					return;
				}
				if (task.Operation == "Pack")
				{
					string inputFolder = task.InputFolders.Split(';').FirstOrDefault()?.Trim() ?? "";
					string outFolder = ResolveSafeOutputDirectory(task, "3DS_Pack", inputFolder, "Pack_3DS");
					task.OutputFolder = outFolder;
					await App.Nintendo3ds.Pack3dsContainerAsync(task, inputFolder, outFolder, task.OutputFileName, cts.Token);
					return;
				}
				if (task.Operation == "Convert")
				{
					string inputPath = task.InputFiles.FirstOrDefault() ?? "";
					await App.Nintendo3ds.Convert3dsContainerAsync(task, inputPath, task.OutputFolder, task.TargetFormat ?? "3DS", cts.Token);
					return;
				}
			}
			catch (Exception ex)
			{
				App.RunOnUI(() =>
				{
					task.IsRunning = false;
					task.Status = "Ошибка";
					task.LogDetails += "\n❌ " + ex.Message;
				});
			}
			return;
		}
		if (task.Operation == "Verify")
		{
			task.IsRunning = true;
			List<string> inputFiles = task.InputFiles;
			foreach (string f in inputFiles)
			{
				if (cts.IsCancellationRequested)
				{
					break;
				}
				if (f.EndsWith(".nup", StringComparison.OrdinalIgnoreCase) || NupContainerService.IsNupFile(f))
				{
					var nupInfo = NupContainerService.InspectNupFile(f);
					if (nupInfo != null)
					{
						App.RunOnUI(delegate
						{
							task.VerifyType = "NUP v1.0 Container";
							task.VerifyStructure = $"Пакетов: {nupInfo.PackageCount} | Файлов: {nupInfo.FileCount} (дедуп: {nupInfo.DeduplicatedFileCount})";
							task.VerifyTitleId = nupInfo.TitleId;
							task.VerifyVersion = nupInfo.DisplayVersion;
							task.LogDetails += $"\n[NUP Проверка] Контейнер NUP v1.0 валиден: {Path.GetFileName(f)}\n  • Игра: {nupInfo.GameTitle}\n  • Издатель: {nupInfo.Publisher}\n  • Версия: {nupInfo.DisplayVersion}\n  • TitleID: {nupInfo.TitleId}\n  • Состав: {nupInfo.PackageBreakdown}\n  • Исходный размер: {ProcessingTask.FormatSize((long)nupInfo.TotalUncompressedSize)}\n  • Сжатый размер: {ProcessingTask.FormatSize((long)nupInfo.TotalCompressedSize)}\n";
						});
					}
					else
					{
						App.RunOnUI(delegate
						{
							task.VerifyType = "NUP Container (Invalid)";
							task.VerifyStructure = "Ошибка заголовка NUP";
							task.LogDetails += $"\n[NUP Ошибка] Файл поврежден или не является NUP v1.0: {Path.GetFileName(f)}\n";
						});
					}
					continue;
				}
				await App.SwitchFormat.VerifyNspAsync(task, f, cts.Token);
			}
			if (!cts.IsCancellationRequested)
			{
				App.RunOnUI(delegate
				{
					task.Status = "Успешно";
					task.IsRunning = false;
				});
			}
			return;
		}
		if (task.Operation == "Update")
		{
			task.IsRunning = true;
			List<string> inputFiles2 = task.InputFiles;
			string outPath = Path.Combine(task.OutputFolder, task.OutputFileName + task.GetPrimaryExtension());
			
			// Предварительный анализ файлов
			await PreAnalyzeFilesAsync(task, inputFiles2);

			// Запуск сборки с умным выбором (Smart Processing: нативное сшивание для легких патчей или HardPatch для тяжелых патчей/модов)
			await App.MultiContent.BuildMultiContentAsync(task, inputFiles2, outPath, patchFirmware: false, cts.Token);
			return;
		}
		if (task.Operation == "Multi" || (task.Operation != "Verify" && task.Operation != "Unpack" && task.Operation != "Pack" && task.Operation != "Homebrew" && task.Operation != "Convert" && task.Operation != "Update" && (task.HasRomFs == "1" || task.HasRomFs == "Да" || task.HasExeFs == "1" || task.HasExeFs == "Да" || task.InputFiles.Count > 1 || task.InputFiles.Any(p => Directory.Exists(p)))))
		{
			task.Operation = "Multi";
			task.IsRunning = true;
			List<string> inputFiles3 = task.InputFiles;
			string outPath2 = Path.Combine(task.OutputFolder, task.OutputFileName + task.GetPrimaryExtension());
			
			// Предварительный анализ файлов
			await PreAnalyzeFilesAsync(task, inputFiles3);
			
			await App.MultiContent.BuildMultiContentAsync(task, inputFiles3, outPath2, patchFirmware: App.Settings.Current.ForceMultiRebuild, cts.Token);
			return;
		}
		if (task.Operation == "Homebrew")
		{
			task.IsRunning = true;
			try
			{
				await App.Homebrew.BuildHomebrewAsync(task, cts.Token);
			}
			catch (Exception ex)
			{
				task.IsRunning = false;
				task.Status = "Ошибка";
				task.LogDetails += $"\n[Ошибка] Сборка Homebrew прервана: {ex.Message}\n";
				App.Logger.Log($"[TasksViewModel] Сбой сборки задачи {task.Id} ({task.OutputFileName}): {ex}", LogLevel.Error);
			}
			return;
		}
		if (task.Operation == "Unpack")
		{
			string? inputPath = task.InputFiles.FirstOrDefault();
			if (inputPath == null)
			{
				return;
			}
			string outBaseFolder = ResolveSafeOutputDirectory(task, "Unpack", inputPath, "Unpack");
			string outName = !string.IsNullOrWhiteSpace(task.OutputFileName) ? task.OutputFileName : Path.GetFileNameWithoutExtension(inputPath);
			string sanitizedName = ProcessingTask.SanitizeFileName(outName);
			string finalUnpackDir = outBaseFolder.EndsWith("_Unpacked", StringComparison.OrdinalIgnoreCase)
				? outBaseFolder
				: Path.Combine(outBaseFolder, $"{sanitizedName}_Unpacked");
			Directory.CreateDirectory(finalUnpackDir);
			task.OutputFolder = finalUnpackDir;

			task.IsRunning = true;
			task.Status = "Распаковка...";
			try
			{
				if (!File.Exists(inputPath))
				{
					throw new FileNotFoundException($"Исходный файл для распаковки не найден: {inputPath}");
				}
				if (inputPath.EndsWith(".nup", StringComparison.OrdinalIgnoreCase) || NupContainerService.IsNupFile(inputPath))
				{
					await NupContainerService.ExtractNupToDirectoryAsync(inputPath, finalUnpackDir, new Progress<(double pct, string status)>(p => App.RunOnUI(() => { task.Progress = p.pct; task.Status = p.status; })), cts.Token);
				}
				else
				{
					await App.SwitchFormat.UnpackContainerAsync(task, inputPath, finalUnpackDir, cts.Token);
				}
				long dirSize = GetDirectoryTotalSize(finalUnpackDir);
				task.TargetSize = ProcessingTask.FormatSize(dirSize);
				task.EnsureFinalMetricsPopulated(finalUnpackDir);
				App.RunOnUI(delegate
				{
					task.IsRunning = false;
					task.Status = "Готово";
					task.LogDetails += $"\nРаспаковка успешно завершена в: {finalUnpackDir}";
				});
			}
			catch (Exception ex)
			{
				Exception ex2 = ex;
				Exception ex3 = ex2;
				App.RunOnUI(delegate
				{
					task.IsRunning = false;
					task.Status = "Ошибка";
					task.LogDetails += $"\n❌ {ex3.Message}";
				});
			}
			return;
		}
		if (task.Operation == "Pack")
		{
			string? inputFolder = task.InputFolders.Split(';').FirstOrDefault()?.Trim();
			string outBaseFolder2 = ResolveSafeOutputDirectory(task, "Pack", inputFolder, "Pack");
			task.OutputFolder = outBaseFolder2;
			task.IsRunning = true;
			task.Status = "Сборка...";
			try
			{
				string expectedOutPath = Path.Combine(outBaseFolder2, string.IsNullOrEmpty(task.OutputFileName) ? "Packed.nsp" : task.OutputFileName);
				if (!expectedOutPath.EndsWith(".nsp", StringComparison.OrdinalIgnoreCase))
				{
					expectedOutPath += ".nsp";
				}
				task.PauseEvent.Wait(cts.Token);
				await App.SwitchFormat.PackContainerAsync(task, inputFolder ?? "", outBaseFolder2, task.OutputFileName, cts.Token);
				bool isPackTargetXci = task.TargetFormat.Equals("XCI", StringComparison.OrdinalIgnoreCase) || 
				                       task.TargetFormat.Equals("XCZ", StringComparison.OrdinalIgnoreCase) ||
				                       task.TargetFormat.Equals("XCI + XCZ", StringComparison.OrdinalIgnoreCase);

				bool isPackDual = task.TargetFormat.Equals("NSP + NSZ", StringComparison.OrdinalIgnoreCase) || 
				                  task.TargetFormat.Equals("XCI + XCZ", StringComparison.OrdinalIgnoreCase);

				if (isPackTargetXci)
				{
					task.PauseEvent.Wait(cts.Token);
					await App.SwitchFormat.ConvertContainerAsync(task, expectedOutPath, outBaseFolder2, "XCI", cts.Token);
					string expectedXci = Path.ChangeExtension(expectedOutPath, ".xci");
					if ((task.TargetFormat.Equals("XCZ", StringComparison.OrdinalIgnoreCase) || task.TargetFormat.Equals("XCI + XCZ", StringComparison.OrdinalIgnoreCase)) && File.Exists(expectedXci))
					{
						task.PauseEvent.Wait(cts.Token);
						await App.NszCompression.CompressToNszAsync(task, expectedXci, outBaseFolder2, cts.Token);
						string finalXcz = Path.ChangeExtension(expectedXci, ".xcz");
						string generatedNsz = Path.ChangeExtension(expectedXci, ".nsz");
						if (File.Exists(generatedNsz))
						{
							finalXcz = await StormSwitchBox.Services.SafeFileOperations.SafeMoveOrReplaceFileAsync(generatedNsz, finalXcz, task, cts.Token);
						}
						if (!isPackDual && File.Exists(finalXcz) && new FileInfo(finalXcz).Length > 0)
						{
							try { File.Delete(expectedXci); } catch { }
						}
					}
					if (!task.TargetFormat.Equals("NSP + NSZ", StringComparison.OrdinalIgnoreCase) && !task.TargetFormat.Equals("NSP", StringComparison.OrdinalIgnoreCase) &&
					    File.Exists(expectedXci) && new FileInfo(expectedXci).Length > 0)
					{
						try { File.Delete(expectedOutPath); } catch { }
					}
				}
				else if (task.TargetFormat.Equals("NSZ", StringComparison.OrdinalIgnoreCase) || task.TargetFormat.Equals("NSP + NSZ", StringComparison.OrdinalIgnoreCase))
				{
					task.PauseEvent.Wait(cts.Token);
					await App.NszCompression.CompressToNszAsync(task, expectedOutPath, outBaseFolder2, cts.Token);
					string expectedNsz = Path.ChangeExtension(expectedOutPath, ".nsz");
					if (task.TargetFormat.Equals("NSZ", StringComparison.OrdinalIgnoreCase) && File.Exists(expectedNsz) && new FileInfo(expectedNsz).Length > 0)
					{
						try { File.Delete(expectedOutPath); } catch { }
					}
				}
				else if (task.TargetFormat.Equals("NUP", StringComparison.OrdinalIgnoreCase))
				{
					task.PauseEvent.Wait(cts.Token);
					string expectedNup = Path.ChangeExtension(expectedOutPath, ".nup");
					int zstdLvl = task.IsSwitch2Task ? App.Settings.Current.Switch2CompressionLevel : App.Settings.Current.CompressionLevel;
					var nupProg = new Progress<(double pct, string status)>(p => App.RunOnUI(() =>
					{
						task.Progress = Math.Clamp(p.pct, 0, 99);
						if (!string.IsNullOrWhiteSpace(p.status)) task.Status = p.status;
					}));
					if (!string.IsNullOrEmpty(inputFolder) && Directory.Exists(inputFolder) &&
					    (Directory.Exists(Path.Combine(inputFolder, "exefs")) || Directory.Exists(Path.Combine(inputFolder, "romfs")) ||
					     Directory.Exists(Path.Combine(inputFolder, "base")) || Directory.Exists(Path.Combine(inputFolder, "basedata"))))
					{
						await NupContainerService.PackSwitchDumpToNupAsync(inputFolder, expectedNup, zstdLvl, nupProg, cts.Token);
						if (File.Exists(expectedOutPath)) { try { File.Delete(expectedOutPath); } catch { } }
					}
					else
					{
						await NupContainerService.ConvertContainerToNupAsync(expectedOutPath, expectedNup, zstdLvl, nupProg, cts.Token);
						if (File.Exists(expectedNup) && new FileInfo(expectedNup).Length > 0 && File.Exists(expectedOutPath))
						{
							try { File.Delete(expectedOutPath); } catch { }
						}
					}
					if (File.Exists(expectedNup))
					{
						task.EnsureFinalMetricsPopulated(expectedNup);
					}
				}
				App.RunOnUI(delegate
				{
					task.IsRunning = false;
					task.Status = "Готово";
					task.LogDetails += "\nУпаковка успешно завершена.";
				});
			}
			catch (Exception ex4)
			{
				Exception ex2 = ex4;
				Exception ex5 = ex2;
				App.RunOnUI(delegate
				{
					task.IsRunning = false;
					task.Status = "Ошибка";
					ProcessingTask processingTask = task;
					processingTask.LogDetails = processingTask.LogDetails + "\n" + ex5.Message;
				});
			}
			return;
		}
		task.IsRunning = true;
		if (task.InputFiles.Count > 1)
		{
			string outPathMulti = Path.Combine(task.OutputFolder, task.OutputFileName + task.GetPrimaryExtension());
			await PreAnalyzeFilesAsync(task, task.InputFiles);
			await App.MultiContent.BuildMultiContentAsync(task, task.InputFiles, outPathMulti, patchFirmware: App.Settings.Current.ForceMultiRebuild, cts.Token);
			return;
		}
		string inputPath2 = task.InputFiles.FirstOrDefault() ?? "";
		if (string.IsNullOrEmpty(inputPath2) || !File.Exists(inputPath2))
		{
			App.RunOnUI(delegate
			{
				task.IsRunning = false;
				task.Status = "Ошибка";
				task.LogDetails += $"\n🔴 [Ошибка] Исходный файл не найден: {inputPath2}";
			});
			return;
		}
		if (inputPath2.EndsWith(".nup", StringComparison.OrdinalIgnoreCase) || NupContainerService.IsNupFile(inputPath2))
		{
			string outPathNup = Path.Combine(task.OutputFolder, task.OutputFileName + task.GetPrimaryExtension());
			await Switch2DumpHelper.CompileNupToSwitch2ContainerAsync(task, inputPath2, outPathNup, cts.Token);
			return;
		}
		string tempDecompDirConvert = "";
		try
		{
			string workingInput = inputPath2;
			if (inputPath2.EndsWith(".nsz", StringComparison.OrdinalIgnoreCase) || inputPath2.EndsWith(".xcz", StringComparison.OrdinalIgnoreCase))
			{
				bool needsDecompression = true;
				if ((task.TargetFormat.Equals("NSZ", StringComparison.OrdinalIgnoreCase) && inputPath2.EndsWith(".nsz", StringComparison.OrdinalIgnoreCase)) ||
				    (task.TargetFormat.Equals("XCZ", StringComparison.OrdinalIgnoreCase) && inputPath2.EndsWith(".xcz", StringComparison.OrdinalIgnoreCase)))
				{
					bool isSolid = Core.NSZ.StormNczStorage.ContainsSolidNcz(inputPath2, App.Keys.CurrentKeyset);
					if (!isSolid)
					{
						needsDecompression = false;
					}
					else
					{
						App.RunOnUI(() => task.LogDetails += "\n⚡ [Zero-Solid Guard] Входной архив содержит Solid NCZ: пересжатие в 1 МБ Block NCZBLOCK...");
					}
				}

				if (needsDecompression)
				{
					App.RunOnUI(delegate
					{
						task.LogDetails += "\nВходной файл сжат. Запуск предварительной декомпрессии...";
					});
					tempDecompDirConvert = Path.Combine(Path.GetTempPath(), "StormDecomp_" + Guid.NewGuid().ToString("N").Substring(0, 8));
					Directory.CreateDirectory(tempDecompDirConvert);
					TempCleanupService.RegisterActiveTempDirectory(tempDecompDirConvert);
					task.PauseEvent.Wait(cts.Token);
					string? decompResult = await App.NszCompression.DecompressNszAsync(task, inputPath2, tempDecompDirConvert, cts.Token);
					if (!string.IsNullOrEmpty(decompResult) && File.Exists(decompResult))
					{
						workingInput = decompResult;
					}
					else
					{
						throw new InvalidOperationException("Не удалось распаковать NSZ/XCZ контейнер в NSP/XCI (проверьте prod.keys и целостность архива).");
					}
				}
			}
			bool isConvertTargetXci = task.TargetFormat.Equals("XCI", StringComparison.OrdinalIgnoreCase) || 
			                          task.TargetFormat.Equals("XCZ", StringComparison.OrdinalIgnoreCase) ||
			                          task.TargetFormat.Equals("XCI + XCZ", StringComparison.OrdinalIgnoreCase);

			bool isConvertDual = task.TargetFormat.Equals("NSP + NSZ", StringComparison.OrdinalIgnoreCase) || 
			                     task.TargetFormat.Equals("XCI + XCZ", StringComparison.OrdinalIgnoreCase);

			if (isConvertTargetXci)
			{
				task.PauseEvent.Wait(cts.Token);
				await App.SwitchFormat.ConvertContainerAsync(task, workingInput, task.OutputFolder, "XCI", cts.Token);
				if (!task.TargetFormat.Equals("XCZ", StringComparison.OrdinalIgnoreCase) && !task.TargetFormat.Equals("XCI + XCZ", StringComparison.OrdinalIgnoreCase))
				{
					return;
				}
				string expectedXci2 = Path.ChangeExtension(Path.Combine(task.OutputFolder, Path.GetFileName(workingInput)), ".xci");
				if (!File.Exists(expectedXci2))
				{
					return;
				}
				task.PauseEvent.Wait(cts.Token);
				await App.NszCompression.CompressToNszAsync(task, expectedXci2, task.OutputFolder, cts.Token);
				string finalXcz2 = Path.ChangeExtension(expectedXci2, ".xcz");
				string generatedNsz2 = Path.ChangeExtension(expectedXci2, ".nsz");
				if (File.Exists(generatedNsz2))
				{
					finalXcz2 = await StormSwitchBox.Services.SafeFileOperations.SafeMoveOrReplaceFileAsync(generatedNsz2, finalXcz2, task, cts.Token);
				}
				// Удаляем промежуточный XCI только если выходной XCZ 100% верифицирован и XCI не является исходным файлом пользователя
				if (!isConvertDual && File.Exists(finalXcz2) && new FileInfo(finalXcz2).Length > 0 &&
				    !string.Equals(Path.GetFullPath(expectedXci2), Path.GetFullPath(inputPath2), StringComparison.OrdinalIgnoreCase))
				{
					try { File.Delete(expectedXci2); } catch { }
				}
				return;
			}
			if (task.TargetFormat.Equals("NUP", StringComparison.OrdinalIgnoreCase))
			{
				task.PauseEvent.Wait(cts.Token);
				await App.NupContainer.ConvertContainerToNupAsync(task, workingInput, task.OutputFolder, cts.Token);
				return;
			}
			if (task.TargetFormat.Equals("NSZ", StringComparison.OrdinalIgnoreCase) || task.TargetFormat.Equals("NSP + NSZ", StringComparison.OrdinalIgnoreCase))
			{
				string intermediateNsp = workingInput;
				if (!workingInput.EndsWith(".nsp", StringComparison.OrdinalIgnoreCase))
				{
					task.PauseEvent.Wait(cts.Token);
					await App.SwitchFormat.ConvertContainerAsync(task, workingInput, task.OutputFolder, "NSP", cts.Token);
					intermediateNsp = Path.ChangeExtension(Path.Combine(task.OutputFolder, Path.GetFileName(workingInput)), ".nsp");
				}
				else
				{
					string destNsp = Path.Combine(task.OutputFolder, Path.GetFileName(workingInput));
					if (!string.Equals(Path.GetFullPath(workingInput), Path.GetFullPath(destNsp), StringComparison.OrdinalIgnoreCase))
					{
						task.PauseEvent.Wait(cts.Token);
						File.Copy(workingInput, destNsp, overwrite: true);
						intermediateNsp = destNsp;
					}
				}
				task.PauseEvent.Wait(cts.Token);
				await App.NszCompression.CompressToNszAsync(task, intermediateNsp, task.OutputFolder, cts.Token);
				string expectedNsz = Path.ChangeExtension(intermediateNsp, ".nsz");
				// Удаляем промежуточный NSP только если целевой NSZ 100% создан, размер > 0 и intermediateNsp не совпадает с оригинальным входом
				if (task.TargetFormat.Equals("NSZ", StringComparison.OrdinalIgnoreCase) &&
				    File.Exists(expectedNsz) && new FileInfo(expectedNsz).Length > 0 &&
				    !string.Equals(Path.GetFullPath(intermediateNsp), Path.GetFullPath(inputPath2), StringComparison.OrdinalIgnoreCase))
				{
					try { File.Delete(intermediateNsp); } catch { }
				}
				App.RunOnUI(delegate
				{
					task.Status = "Успешно";
					task.IsRunning = false;
					task.Progress = 100.0;
				});
				return;
			}
			else
			{
				if (!task.TargetFormat.Equals("NSP", StringComparison.OrdinalIgnoreCase))
				{
					return;
				}
				if (!workingInput.EndsWith(".nsp", StringComparison.OrdinalIgnoreCase))
				{
					task.PauseEvent.Wait(cts.Token);
					await App.SwitchFormat.ConvertContainerAsync(task, workingInput, task.OutputFolder, "NSP", cts.Token);
					return;
				}
				string destPath = Path.Combine(task.OutputFolder, Path.GetFileName(workingInput));
				if (!string.Equals(Path.GetFullPath(workingInput), Path.GetFullPath(destPath), StringComparison.OrdinalIgnoreCase))
				{
					task.PauseEvent.Wait(cts.Token);
					App.RunOnUI(delegate
					{
						task.LogDetails += "\nКопирование в выходную директорию (с 16MB буферизацией)...";
					});
					using FileStream sourceStream = new FileStream(workingInput, FileMode.Open, FileAccess.Read, FileShare.Read, 16777216);
					using FileStream destStream = new FileStream(destPath, FileMode.Create, FileAccess.Write, FileShare.None, 16777216);
					await sourceStream.CopyToAsync(destStream);
				}
				App.RunOnUI(delegate
				{
					task.Status = "Успешно";
					task.IsRunning = false;
					task.Progress = 100.0;
				});
				return;
			}
		}
		catch (Exception ex6)
		{
			Exception ex2 = ex6;
			Exception ex7 = ex2;
			App.RunOnUI(delegate
			{
				task.Status = "Ошибка";
				task.IsRunning = false;
				ProcessingTask processingTask = task;
				processingTask.LogDetails = processingTask.LogDetails + "\n" + ex7.Message;
			});
		}
		finally
		{
			task.HasActiveWorker = false;
			SavePersistedTasks();
			if (task.Operation == "Convert" && !string.IsNullOrEmpty(tempDecompDirConvert))
			{
				TempCleanupService.ForceDeleteDirectory(tempDecompDirConvert);
			}
		}
	}

	/// <summary>
	/// Предварительный анализ файлов перед обработкой.
	/// Сканирует NSP/NSZ для определения структуры, типов контента,
	/// мульти-программных тайтлов, наличия NCZ и тикетов.
	/// </summary>
	private async Task PreAnalyzeFilesAsync(ProcessingTask task, List<string> inputFiles)
	{
		await Task.Run(() =>
		{
			try
			{
				var sb = new System.Text.StringBuilder();
				sb.AppendLine("╔══════════════════════════════════════════╗");
				sb.AppendLine("║      📊 ПРЕДВАРИТЕЛЬНЫЙ АНАЛИЗ ФАЙЛОВ     ║");
				sb.AppendLine("╚══════════════════════════════════════════╝");
				
				int totalNspFiles = 0;
				int totalNcaCount = 0;
				int totalNczCount = 0;
				int totalTickets = 0;
				var allTitleIds = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
				var contentTypes = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase); // titleId -> type
				bool hasMultiProgram = false;

				foreach (var filePath in inputFiles)
				{
					if (Directory.Exists(filePath)) // romfs/exefs mod folder
					{
						sb.AppendLine($"\n📁 {Path.GetFileName(filePath)}  [Папка модов]");
						continue;
					}
					if (!File.Exists(filePath)) continue;
					
					string ext = Path.GetExtension(filePath).ToLower();
					if (Nintendo3dsService.Is3dsExtension(ext))
					{
						totalNspFiles++;
						string fileName3ds = Path.GetFileName(filePath);
						var info3ds = App.Nintendo3ds.Parse3dsFile(filePath);
						string type3ds = info3ds.ContentType ?? "Application";
						string tid3ds = (info3ds.TitleId ?? "").Trim().ToUpperInvariant();
						string ver3ds = info3ds.Version ?? "v0";
						string typeLabel3ds = type3ds switch
						{
							"Application" => "🎮 ИГРА 3DS",
							"Patch" => "🔄 ОБНОВЛЕНИЕ 3DS",
							"AddOnContent" => "📦 DLC 3DS",
							_ => $"❓ {type3ds}"
						};
						sb.AppendLine($"\n{typeLabel3ds}  {fileName3ds}");
						sb.AppendLine($"  ├ TitleID:     {tid3ds}");
						sb.AppendLine($"  ├ ProductCode: {info3ds.ProductCode}");
						if (Z3dsService.TryReadHeaderAndMetadata(filePath, out var zh3ds, out _, out int zFrames))
						{
							sb.AppendLine($"  ├ Z3DS:        v{zh3ds.Version} ({zh3ds.UnderlyingFormatDisplay}), кадров: {zFrames}");
						}
						sb.AppendLine($"  └ Версия:      {ver3ds}  Размер: {ProcessingTask.FormatSize(new FileInfo(filePath).Length)}");
						if (!string.IsNullOrEmpty(tid3ds)) allTitleIds.Add(tid3ds);
						continue;
					}
					if (ext == ".nup" || NupContainerService.IsNupFile(filePath))
					{
						totalNspFiles++;
						string fileNameNup = Path.GetFileName(filePath);
						var nupInfo = NupContainerService.InspectNupFile(filePath);
						if (nupInfo != null)
						{
							string typeLabelNup = nupInfo.ContentType switch
							{
								"Application" => "🎮 ИГРА (NUP)",
								"Patch" => "🔄 ОБНОВЛЕНИЕ (NUP)",
								"AddOnContent" => "📦 DLC (NUP)",
								_ => $"📦 NUP ({nupInfo.ContentType})"
							};
							sb.AppendLine($"\n{typeLabelNup}  {fileNameNup}");
							sb.AppendLine($"  ├ TitleID:     {nupInfo.TitleId}");
							sb.AppendLine($"  ├ Версия:      {nupInfo.Version}  Размер: {ProcessingTask.FormatSize(new FileInfo(filePath).Length)}");
							sb.AppendLine($"  └ Пакетов:     {nupInfo.Packages.Count}  Файлов: {nupInfo.FileCount}");
							if (!string.IsNullOrEmpty(nupInfo.TitleId)) allTitleIds.Add(nupInfo.TitleId);
						}
						continue;
					}
					if (ext != ".nsp" && ext != ".nsz" && ext != ".xci" && ext != ".xcz") continue;
					
					totalNspFiles++;
					string fileName = Path.GetFileName(filePath);
					
					try
					{
						var info = App.SwitchFormat.ParseNsp(filePath);
						string type = info.ContentType ?? "Unknown";
						string tid = (info.TitleId ?? "").Trim().ToUpperInvariant();
						string ver = info.Version ?? "?";
						
						// Классификация с точным распознаванием монолитов и мультиконтента
						string typeLabel = info.IsMonolithicHardPatch
							? $"🎮 ИГРА (Monolithic Hard-Patch v{info.EmbeddedPatchVersion})"
							: (info.HasBaseCnmt && info.HasPatchCnmt)
								? $"🎮 ИГРА (Multi-Content v{info.EmbeddedPatchVersion})"
								: (type switch
								{
									"Application" => "🎮 ИГРА",
									"Patch" => "🔄 ОБНОВЛЕНИЕ",
									"AddOnContent" => "📦 DLC",
									_ => $"❓ {type}"
								});
						
						sb.AppendLine($"\n{typeLabel}  {fileName}");
						sb.AppendLine($"  ├ TitleID: {tid}");
						sb.AppendLine($"  ├ Версия:  {ver}");
						
						if (!string.IsNullOrEmpty(tid))
						{
							allTitleIds.Add(tid);
							if (!contentTypes.ContainsKey(tid))
								contentTypes[tid] = type;
						}
						
						// Глубокий анализ: подсчёт NCA внутри контейнера
						int ncaInFile = 0;
						int nczInFile = 0;
						int tikInFile = 0;
						var titleIdsInFile = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
						
						try
						{
							using var fs = new FileStream(filePath, FileMode.Open, FileAccess.Read, FileShare.ReadWrite | FileShare.Delete);
							using var pfs = new PartitionFileSystem(fs.AsStorage());
							foreach (var entry in pfs.EnumerateEntries())
							{
								if (entry.Type == LibHac.Fs.DirectoryEntryType.Directory) continue;
								string name = entry.Name;
								if (name.EndsWith(".nca", StringComparison.OrdinalIgnoreCase))
								{
									ncaInFile++;
									// Извлечение TitleID из CNMT-NCA (содержит TitleID в имени)
									if (name.Contains(".cnmt.nca", StringComparison.OrdinalIgnoreCase))
									{
										// Формат CNMT: <hash>.cnmt.nca - TitleID недоступен из имени
										// Используем ParseNsp выше для основного TitleID
									}
								}
								else if (name.EndsWith(".ncz", StringComparison.OrdinalIgnoreCase))
								{
									nczInFile++;
									ncaInFile++; // NCZ = сжатый NCA
								}
								else if (name.EndsWith(".tik", StringComparison.OrdinalIgnoreCase))
								{
									tikInFile++;
									// TitleID из тикета: первые 16 символов имени файла
									if (name.Length >= 16)
									{
										string tikTid = name.Substring(0, 16).ToUpperInvariant();
										if (System.Text.RegularExpressions.Regex.IsMatch(tikTid, @"^[0-9A-F]{16}$"))
											titleIdsInFile.Add(tikTid);
									}
								}
							}
						}
						catch { }
						
						totalNcaCount += ncaInFile;
						totalNczCount += nczInFile;
						totalTickets += tikInFile;
						
						sb.AppendLine($"  ├ NCA: {ncaInFile}" + (nczInFile > 0 ? $"  NCZ: {nczInFile} (сжатые)" : ""));
						sb.AppendLine($"  └ Тикеты: {tikInFile}  Размер: {ProcessingTask.FormatSize(new FileInfo(filePath).Length)}");
						
						// Детект мульти-программного тайтла: проверяем наличие нескольких РАЗНЫХ Application TitleID (>2)
						// Тикеты DLC и старых версий не являются признаком мульти-программы
						if (type == "Application" && titleIdsInFile.Count(id => id.EndsWith("000", StringComparison.OrdinalIgnoreCase)) > 1)
						{
							hasMultiProgram = true;
							sb.AppendLine($"  ⚠️ МУЛЬТИ-ПРОГРАММНЫЙ СБОРНИК: найдено {titleIdsInFile.Count} игровых программ!");
						}
					}
					catch (Exception ex)
					{
						sb.AppendLine($"\n❓ {fileName}  [Не удалось проанализировать: {ex.Message}]");
					}
				}
				
				// Итоговая сводка
				sb.AppendLine("\n══════════════════════════════════════════");
				sb.AppendLine($"📊 Итого: {totalNspFiles} файлов | {totalNcaCount} NCA | {totalNczCount} NCZ | {totalTickets} тикетов");
				sb.AppendLine($"📊 Уникальных TitleID: {allTitleIds.Count}");
				
				if (hasMultiProgram)
				{
					sb.AppendLine("⚠️ Обнаружен мульти-программный тайтл - yanu-cli будет пропущен");
					task.IsMultiProgramTitle = true;
				}
				
				if (totalNczCount > 0)
				{
					sb.AppendLine($"📦 Обнаружены сжатые NCZ ({totalNczCount} шт.) - потребуется декомпрессия");
				}
				
				sb.AppendLine("══════════════════════════════════════════\n");
				
				task.PreAnalysisLog = sb.ToString();
				
				App.RunOnUI(() =>
				{
					task.LogDetails = sb.ToString();
				});
				
				App.Logger.Log($"[PreAnalysis] {task.OutputFileName}: {totalNspFiles} files, {totalNcaCount} NCA, multiProgram={hasMultiProgram}", LogLevel.Info);
			}
			catch (Exception ex)
			{
				App.Logger.Log($"[PreAnalysis] Ошибка: {ex.Message}", LogLevel.Warning);
			}
		});
	}

	public static string ResolveSafeOutputDirectory(ProcessingTask task, string pageKey, string? inputPath, string defaultSubFolder)
	{
		bool IsValidDirectoryRoot(string? path)
		{
			if (string.IsNullOrWhiteSpace(path)) return false;
			try
			{
				string full = Path.GetFullPath(path);
				string? root = Path.GetPathRoot(full);
				return !string.IsNullOrEmpty(root) && Directory.Exists(root);
			}
			catch { return false; }
		}

		if (IsValidDirectoryRoot(task.OutputFolder))
		{
			Directory.CreateDirectory(task.OutputFolder);
			return task.OutputFolder;
		}

		try
		{
			string pagePath = App.Settings.Current.GetOutPathForPage(pageKey);
			if (IsValidDirectoryRoot(pagePath))
			{
				Directory.CreateDirectory(pagePath);
				return pagePath;
			}
		}
		catch { }

		try
		{
			string globalOut = App.Settings.Current.OutputFolder;
			if (IsValidDirectoryRoot(globalOut))
			{
				Directory.CreateDirectory(globalOut);
				return globalOut;
			}
		}
		catch { }

		if (!string.IsNullOrWhiteSpace(inputPath))
		{
			try
			{
				string? inDir = Directory.Exists(inputPath) ? inputPath : Path.GetDirectoryName(inputPath);
				if (IsValidDirectoryRoot(inDir))
				{
					return inDir!;
				}
			}
			catch { }
		}

		string docs = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.MyDocuments), "STORM SWITCH BOX", defaultSubFolder);
		try { Directory.CreateDirectory(docs); } catch { }
		return docs;
	}

	private static long GetDirectoryTotalSize(string dirPath)
	{
		if (string.IsNullOrEmpty(dirPath) || !Directory.Exists(dirPath)) return 0;
		try
		{
			var dInfo = new DirectoryInfo(dirPath);
			return dInfo.EnumerateFiles("*", SearchOption.AllDirectories).Sum(fi => fi.Length);
		}
		catch { return 0; }
	}

	public void RecalculateStats()
	{
		OnPropertyChanged(nameof(IsAnyTaskRunning));
	}
}
