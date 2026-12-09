using Microsoft.UI.Xaml;
using StormSwitchBox.Services;

namespace StormSwitchBox
{
    public partial class App : Application
    {
        public static string AppVersionString { get; } = GetAssemblyVersionString();
        private static int _toolsUnblockedOnce = 0;

        private static string GetAssemblyVersionString()
        {
            try
            {
                var v = System.Reflection.Assembly.GetExecutingAssembly().GetName().Version;
                if (v != null) return $"{v.Major}.{v.Minor}.{Math.Max(0, v.Build)}";
            }
            catch { }
            return "8.2.22";
        }
        public static Window? MainWindow { get; private set; }
        public static IntPtr MainWindowHandle { get; set; }

        // Глобальные сервисы
        public static Microsoft.UI.Dispatching.DispatcherQueue? MainDispatcher { get; private set; }
        public static SettingsService Settings { get; } = new SettingsService();
        public static LogService Logger { get; } = new LogService();
        public static KeysService Keys { get; } = new KeysService();
        public static SwitchFormatService SwitchFormat { get; } = new SwitchFormatService(Keys);
        public static NszCompressionService NszCompression { get; } = new NszCompressionService(SwitchFormat);
        public static MultiContentService MultiContent { get; } = new MultiContentService(Keys);
        public static HardPatchEngine HardPatch { get; } = new HardPatchEngine(Keys);
        public static HomebrewService Homebrew { get; } = new HomebrewService(Keys);
        public static TitleDbService TitleDb { get; } = new TitleDbService();
        public static ControlEditorService ControlEditor { get; } = new ControlEditorService();
        public static TicketHarvesterService TicketHarvester { get; } = new TicketHarvesterService();
        public static WatchFolderService WatchFolderService { get; } = new WatchFolderService();
        public static Nintendo3dsService Nintendo3ds { get; } = new Nintendo3dsService();
        public static NintendoLibraryService NintendoLibrary { get; } = new NintendoLibraryService();
        public static DbiInstallService DbiInstall { get; } = new DbiInstallService();
        public static GraphicsPatchService GraphicsPatch { get; } = new GraphicsPatchService();
        public static RuTrackerModService RuTrackerMod { get; } = new RuTrackerModService();
        public static NupContainerService NupContainer { get; } = new NupContainerService();
        public static LocalizationService Localization => LocalizationService.Instance;
        private static StormSwitchBox.ViewModels.TasksViewModel? _tasksVM;
        public static StormSwitchBox.ViewModels.TasksViewModel TasksVM => _tasksVM ??= new StormSwitchBox.ViewModels.TasksViewModel();

        public static event Action<StormSwitchBox.Models.ProcessingTask>? TaskCompleted;
        public static event Action<string>? CatalogFileUpdated;

        public static void NotifyCatalogFileUpdated(string filePath)
        {
            if (!string.IsNullOrWhiteSpace(filePath))
                CatalogFileUpdated?.Invoke(filePath);
        }

        public static void RunOnUI(Action action)
        {
            if (MainDispatcher != null)
            {
                MainDispatcher.TryEnqueue(() =>
                {
                    try
                    {
                        action();
                    }
                    catch (Exception ex)
                    {
                        string loc = ex.TargetSite != null ? $" ({ex.TargetSite.DeclaringType?.Name}.{ex.TargetSite.Name})" : "";
                        Logger?.Log($"[UI Exception Intercepted] {ex.Message}{loc}", Models.LogLevel.Warning);
                    }
                });
            }
            else
            {
                try
                {
                    action();
                }
                catch (Exception ex)
                {
                    string loc = ex.TargetSite != null ? $" ({ex.TargetSite.DeclaringType?.Name}.{ex.TargetSite.Name})" : "";
                    Logger?.Log($"[UI Exception Intercepted] {ex.Message}{loc}", Models.LogLevel.Warning);
                }
            }
        }

        public static Task RunOnUIAsync(Func<Task> action)
        {
            var tcs = new TaskCompletionSource<bool>(TaskCreationOptions.RunContinuationsAsynchronously);
            async void Execute()
            {
                try
                {
                    await action();
                    tcs.TrySetResult(true);
                }
                catch (Exception ex)
                {
                    string loc = ex.TargetSite != null ? $" ({ex.TargetSite.DeclaringType?.Name}.{ex.TargetSite.Name})" : "";
                    Logger?.Log($"[UI Exception Intercepted] {ex.Message}{loc}", Models.LogLevel.Warning);
                    tcs.TrySetResult(false);
                }
            }

            if (MainDispatcher == null || MainDispatcher.HasThreadAccess)
            {
                Execute();
            }
            else if (!MainDispatcher.TryEnqueue(Execute))
            {
                tcs.TrySetResult(false);
            }
            return tcs.Task;
        }

        public static void NotifyTaskCompleted(StormSwitchBox.Models.ProcessingTask task)
        {
            RunOnUI(() => TaskCompleted?.Invoke(task));
        }

        private static System.Threading.Mutex? _singleInstanceMutex;
        private static readonly string PipeName = "StormSwitchBox_SingleInstancePipe";

        public App()
        {
            UnblockApplicationFilesAsync();
            this.InitializeComponent();
            this.UnhandledException += App_UnhandledException;

            AppDomain.CurrentDomain.UnhandledException += (s, ev) =>
            {
                try
                {
                    try { Settings?.Save(); } catch { }
                    JobObjectManager.KillAllToolProcesses();
                    TempCleanupService.PurgeActiveTempDirectories();
                    var ex = ev.ExceptionObject as Exception;
                    Logger?.Log($"[Критический сбой] {ex?.Message}\n{ex?.StackTrace}", Models.LogLevel.Error);
                    System.IO.File.AppendAllText(
                        System.IO.Path.Combine(System.AppDomain.CurrentDomain.BaseDirectory, "crash.log"),
                        $"[{DateTime.Now:yyyy-MM-dd HH:mm:ss}] AppDomain: {ex}\n\n");
                }
                catch { }
            };

            TaskScheduler.UnobservedTaskException += (s, ev) =>
            {
                ev.SetObserved();
                try
                {
                    Logger?.Log($"[Фоновое исключение Task] {ev.Exception?.Message}", Models.LogLevel.Warning);
                    System.IO.File.AppendAllText(
                        System.IO.Path.Combine(System.AppDomain.CurrentDomain.BaseDirectory, "crash.log"),
                        $"[{DateTime.Now:yyyy-MM-dd HH:mm:ss}] TaskScheduler: {ev.Exception}\n\n");
                }
                catch { }
            };
        }

        private static void UnblockApplicationFilesAsync()
        {
            Task.Run(() =>
            {
                try
                {
                    string baseDir = System.AppContext.BaseDirectory;
                    string toolsDir = System.IO.Path.Combine(baseDir, "tools");

                    // 1. Быстро разблокируем основные исполняемые файлы в корне
                    if (System.IO.Directory.Exists(baseDir))
                    {
                        foreach (var file in System.IO.Directory.EnumerateFiles(baseDir, "*.*", System.IO.SearchOption.TopDirectoryOnly))
                        {
                            if (file.EndsWith(".exe", StringComparison.OrdinalIgnoreCase) || 
                                file.EndsWith(".dll", StringComparison.OrdinalIgnoreCase) ||
                                file.EndsWith(".pri", StringComparison.OrdinalIgnoreCase))
                            {
                                DeleteZoneStream(file);
                            }
                        }
                    }

                    // 2. Разблокируем утилиты в tools/
                    if (System.IO.Directory.Exists(toolsDir))
                    {
                        foreach (var file in System.IO.Directory.EnumerateFiles(toolsDir, "*.*", System.IO.SearchOption.AllDirectories))
                        {
                            if (file.EndsWith(".exe", StringComparison.OrdinalIgnoreCase) || 
                                file.EndsWith(".dll", StringComparison.OrdinalIgnoreCase))
                            {
                                DeleteZoneStream(file);
                            }
                        }
                    }
                }
                catch { }
            });
        }

        [System.Runtime.InteropServices.DllImport("kernel32.dll", CharSet = System.Runtime.InteropServices.CharSet.Unicode, SetLastError = true)]
        private static extern bool DeleteFile(string lpFileName);

        private static void DeleteZoneStream(string filePath)
        {
            try
            {
                string streamPath = filePath + ":Zone.Identifier";
                DeleteFile(streamPath);
            }
            catch { }
        }

        [System.Runtime.InteropServices.DllImport("user32.dll")]
        private static extern bool ShowWindow(IntPtr hWnd, int nCmdShow);

        [System.Runtime.InteropServices.DllImport("user32.dll")]
        private static extern bool SetForegroundWindow(IntPtr hWnd);

        private static void ActivateRunningProcessWindow()
        {
            try
            {
                var current = System.Diagnostics.Process.GetCurrentProcess();
                var processes = System.Diagnostics.Process.GetProcessesByName(current.ProcessName);
                foreach (var p in processes)
                {
                    if (p.Id != current.Id && p.MainWindowHandle != IntPtr.Zero)
                    {
                        ShowWindow(p.MainWindowHandle, 9); // SW_RESTORE
                        SetForegroundWindow(p.MainWindowHandle);
                        break;
                    }
                }
            }
            catch { }
        }

        protected override async void OnLaunched(Microsoft.UI.Xaml.LaunchActivatedEventArgs args)
        {
            // Single Instance Check (do NOT touch settings, JobObject or temp dirs before confirming primary instance)
            bool isFirstInstance = false;
            try
            {
                _singleInstanceMutex = new System.Threading.Mutex(true, @"Global\STORM_SWITCH_BOX_SingleInstanceMutex", out isFirstInstance);
            }
            catch (System.Threading.AbandonedMutexException)
            {
                // Предыдущий экземпляр аварийно завершился, мы перехватываем владение мьютексом
                isFirstInstance = true;
            }
            catch (Exception ex)
            {
                Logger?.Log($"[Mutex] Предупреждение инициализации мьютекса: {ex.Message}", Models.LogLevel.Warning);
                isFirstInstance = true;
            }

            if (!isFirstInstance)
            {
                // Отправляем сигнал активному экземпляру для фокусировки окна и показа уведомления
                try
                {
                    using var client = new System.IO.Pipes.NamedPipeClientStream(".", PipeName, System.IO.Pipes.PipeDirection.Out);
                    client.Connect(800);
                    using var writer = new System.IO.StreamWriter(client, System.Text.Encoding.UTF8);
                    writer.WriteLine("__ACTIVATE_SINGLE_INSTANCE__|" + string.Join("|", Environment.GetCommandLineArgs()));
                    writer.Flush();
                }
                catch { }

                // Активируем окно первого экземпляра через Win32 API
                ActivateRunningProcessWindow();

                Environment.Exit(0);
                return;
            }

            JobObjectManager.InitializeJobForCurrentProcess();
            AppDomain.CurrentDomain.ProcessExit += (s, e) =>
            {
                if (Settings?.IsLoaded == true)
                {
                    try { Settings.Save(); } catch { }
                }
                JobObjectManager.KillAllToolProcesses();
                TempCleanupService.PurgeActiveTempDirectories();
            };

            Services.TempCleanupService.PurgeStaleTempDirectories();

            // Start NamedPipe Server to listen for other instances
            _ = Task.Run(async () =>
            {
                while (true)
                {
                    try
                    {
                        using var server = new System.IO.Pipes.NamedPipeServerStream(PipeName, System.IO.Pipes.PipeDirection.In);
                        server.WaitForConnection();
                        using var reader = new System.IO.StreamReader(server, System.Text.Encoding.UTF8);
                        string? line = reader.ReadLine();
                        if (!string.IsNullOrWhiteSpace(line))
                        {
                            if (line.StartsWith("__ACTIVATE_SINGLE_INSTANCE__"))
                            {
                                string remaining = line.Substring("__ACTIVATE_SINGLE_INSTANCE__|".Length);
                                string[] incomingArgs = remaining.Split('|');
                                RunOnUI(() =>
                                {
                                    if (MainWindow is MainWindow mw)
                                    {
                                        mw.RestoreWindow();
                                        mw.ShowSingleInstanceAlert();
                                    }
                                    else
                                    {
                                        MainWindow?.Activate();
                                    }
                                    if (incomingArgs.Length > 1)
                                    {
                                        ProcessCommandLineArgs(incomingArgs);
                                    }
                                });
                            }
                            else
                            {
                                string[] incomingArgs = line.Split('|');
                                RunOnUI(() => ProcessCommandLineArgs(incomingArgs));
                            }
                        }
                    }
                    catch
                    {
                        await Task.Delay(500);
                    }
                }
            });

            // Сохраняем UI диспетчер для возможности обновления интерфейса из фоновых потоков (Task.Run)
            MainDispatcher = Microsoft.UI.Dispatching.DispatcherQueue.GetForCurrentThread();
            InitializeForumBrowserBypass();

            // Загружаем настройки перед показом окна
            try
            {
                await Settings.LoadAsync();
            }
            catch (Exception ex)
            {
                Logger?.Log($"Ошибка загрузки настроек: {ex.Message}", Models.LogLevel.Warning);
            }
            Localization.CurrentLanguage = Models.AppSettings.NormalizeLanguageCode(Settings?.Current?.Language);
            Logger?.Log("Приложение запущено. Настройки загружены.", Models.LogLevel.Info);

            if (Settings?.Current?.EnableWatchFolderSwitch == true)
            {
                WatchFolderService.StartSwitch();
            }
            if (Settings?.Current?.EnableWatchFolder3ds == true)
            {
                WatchFolderService.Start3ds();
            }

            try
            {
                Microsoft.Windows.AppNotifications.AppNotificationManager.Default.Register();
            }
            catch (Exception ex)
            {
                Logger?.Log($"Ошибка регистрации AppNotificationManager: {ex.Message}", Models.LogLevel.Warning);
            }

            // Проверяем и загружаем ключи пользователя с автоматическим поиском prod.keys
            if (Keys.EnsureLoadedWithAutoDiscovery())
            {
                try
                {
                    EnsureUserKeysAvailable();
                }
                catch { }
            }
            else
            {
                Logger?.Log("Файл криптографических ключей prod.keys не найден. Пожалуйста, укажите его в параметрах.", Models.LogLevel.Warning);
            }

            // Handle current process args
            string[] cmdArgs = Environment.GetCommandLineArgs();
            if (!ProcessCommandLineArgs(cmdArgs))
            {
                MainWindow = new MainWindow();
                MainWindow.Activate();
            }

            _ = System.Threading.Tasks.Task.Run(() => Services.RuTrackerSeedingService.Instance.LoadAndResumePersistedAsync());
        }

        private static bool ProcessCommandLineArgs(string[] cmdArgs)
        {
            string? cliAction = null;
            string? cliFormat = null;
            System.Collections.Generic.List<string> cliPaths = new();
            for (int i = 1; i < cmdArgs.Length; i++)
            {
                if (cmdArgs[i] == "--action" && i + 1 < cmdArgs.Length)
                {
                    cliAction = cmdArgs[++i];
                }
                else if (cmdArgs[i] == "--format" && i + 1 < cmdArgs.Length)
                {
                    cliFormat = cmdArgs[++i];
                }
                else if (!cmdArgs[i].StartsWith("--"))
                {
                    cliPaths.Add(cmdArgs[i]);
                }
            }

            if (cliAction != null && cliPaths.Count > 0)
            {
                if (MainWindow == null)
                {
                    MainWindow = new MainWindow();
                }
                if (MainWindow is MainWindow mw1) mw1.RestoreWindow(); else MainWindow.Activate();
                
                // Initialize the page and add tasks visually instead of background execution
                InitializeTasksFromCommandLine(cliAction, cliPaths.ToArray(), cliFormat);
                return true;
            }
            
            if (MainWindow != null)
            {
                if (MainWindow is MainWindow mw2) mw2.RestoreWindow(); else MainWindow.Activate();
            }
            return false;
        }

        public static void ShowToastNotification(string title, string message)
        {
            try
            {
                // Вызов вынесен в отдельный NoInlining-метод, чтобы JIT не пытался
                // разрешить тип AppNotificationBuilder при компиляции ЭТОГО метода.
                // Если DLL заблокирована WDAC/Smart App Control, исключение возникает
                // при JIT-компиляции внутреннего метода и ловится здесь.
                ShowToastNotificationImpl(title, message);
            }
            catch (Exception ex)
            {
                Logger.Log($"Не удалось показать уведомление: {ex.Message}", Models.LogLevel.Warning);
            }
        }

        [System.Runtime.CompilerServices.MethodImpl(System.Runtime.CompilerServices.MethodImplOptions.NoInlining)]
        private static void ShowToastNotificationImpl(string title, string message)
        {
            var notification = new Microsoft.Windows.AppNotifications.Builder.AppNotificationBuilder()
                .AddText(title)
                .AddText(message)
                .BuildNotification();
            Microsoft.Windows.AppNotifications.AppNotificationManager.Default.Show(notification);
        }

        private static void InitializeTasksFromCommandLine(string action, string[] paths, string? format)
        {
            Logger.Log($"Запуск операции из командной строки: Action={action}, Format={format}", Models.LogLevel.Info);
            
            string tag = action switch
            {
                "update"   => "Update",
                "unpack"   => "Unpack",
                "pack"     => "Pack",
                "convert"  => "Convert",
                "multi"    => "Multi",
                "homebrew" => "Homebrew",
                "verify"   => "Verify",
                _          => "Multi"
            };

            // Setup TasksViewModel
            var vm = TasksVM;
            
            // Wait for main window to be fully initialized before navigating
            RunOnUI(async () =>
            {
                vm.SetPageType(tag);
                
                if (!string.IsNullOrEmpty(format))
                {
                    int formatIndex = format.ToUpper() switch
                    {
                        "NSP" => 0,
                        "NSZ" => 1,
                        "XCI" => 2,
                        "XCZ" => 3,
                        _ => -1
                    };
                    if (formatIndex >= 0)
                    {
                        vm.SelectedFormatIndex = formatIndex;
                    }
                }
                
                // Add paths asynchronously so UI doesn't freeze
                await vm.AddDroppedFilesBatchAsync(new System.Collections.Generic.List<string>(paths));
                
                if (vm.Tasks.Count > 0 || vm.VerifyTasks.Count > 0)
                {
                    ShowToastNotification("STORM SWITCH BOX", "Задача выполняется. Программа запущена.");
                    await vm.StartAllTasksAsync();
                }
            });
        }

        private void App_UnhandledException(object sender, Microsoft.UI.Xaml.UnhandledExceptionEventArgs e)
        {
            e.Handled = true;
            try { Settings?.Save(); } catch { }
            Logger?.Log($"[Перехвачено UI исключение] {e.Exception?.Message}\n{e.Exception?.StackTrace}", Models.LogLevel.Error);
            try
            {
                System.IO.File.AppendAllText(
                    System.IO.Path.Combine(System.AppDomain.CurrentDomain.BaseDirectory, "crash.log"),
                    $"[{DateTime.Now:yyyy-MM-dd HH:mm:ss}] WinUI Unhandled: {e.Exception}\n\n");
            }
            catch { }
        }

        public static void UnblockFile(string filePath)
        {
            DeleteZoneStream(filePath);
        }

        public static void UnblockAllTools()
        {
            try
            {
                string appDir = System.AppDomain.CurrentDomain.BaseDirectory;
                string toolsDir = System.IO.Path.Combine(appDir, "tools");
                if (!System.IO.Directory.Exists(toolsDir))
                {
                    string parentTools = System.IO.Path.Combine(appDir, "..", "..", "tools");
                    if (System.IO.Directory.Exists(parentTools)) toolsDir = parentTools;
                }

                if (System.IO.Directory.Exists(toolsDir))
                {
                    var files = System.IO.Directory.GetFiles(toolsDir, "*.*", System.IO.SearchOption.AllDirectories);
                    foreach (var f in files)
                    {
                        UnblockFile(f);
                    }
                }
            }
            catch { }
        }

        public static void EnsureUserKeysAvailable()
        {
            if (System.Threading.Interlocked.Exchange(ref _toolsUnblockedOnce, 1) == 0)
            {
                System.Threading.Tasks.Task.Run(UnblockAllTools);
            }

            if (!Keys.IsLoaded && !Keys.EnsureLoadedWithAutoDiscovery())
            {
                string configuredKeys = Settings.Current.KeysPath;
                if (string.IsNullOrEmpty(configuredKeys) || !System.IO.File.Exists(configuredKeys))
                {
                    throw new Exception("Криптографические ключи prod.keys не загружены. Укажите файл prod.keys в Параметрах.");
                }
            }

            string? userKeys = Keys.KeysFilePath;
            if (string.IsNullOrEmpty(userKeys) || !System.IO.File.Exists(userKeys))
            {
                userKeys = Settings.Current.KeysPath;
            }

            if (string.IsNullOrEmpty(userKeys) || !System.IO.File.Exists(userKeys))
            {
                throw new Exception("Криптографические ключи prod.keys не загружены. Укажите файл prod.keys в Параметрах.");
            }

            try
            {
                string localAppData = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
                string stormAppData = System.IO.Path.Combine(localAppData, "StormSwitchBox");
                try { System.IO.Directory.CreateDirectory(stormAppData); } catch { }
                try { System.IO.Directory.CreateDirectory(System.IO.Path.Combine(stormAppData, "temp")); } catch { }

                SwitchFormat.CleanKeysFile(userKeys);
                if (!Keys.IsLoaded)
                {
                    Keys.LoadKeys(userKeys);
                }

                // 1. Распространяем в профиль пользователя Windows (.switch) и создаем дубликат для совместимости
                string userProfileSwitch = System.IO.Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), ".switch");
                try
                {
                    if (!System.IO.Directory.Exists(userProfileSwitch)) System.IO.Directory.CreateDirectory(userProfileSwitch);
                    System.IO.File.Copy(userKeys, System.IO.Path.Combine(userProfileSwitch, "prod.keys"), true);
                    System.IO.File.Copy(userKeys, System.IO.Path.Combine(userProfileSwitch, "keys.txt"), true);
                }
                catch { }

                // 2. Распространяем в изолированную директорию LocalAppData
                try
                {
                    string localKeysDir = System.IO.Path.Combine(stormAppData, "keys");
                    if (!System.IO.Directory.Exists(localKeysDir)) System.IO.Directory.CreateDirectory(localKeysDir);
                    System.IO.File.Copy(userKeys, System.IO.Path.Combine(localKeysDir, "prod.keys"), true);
                    System.IO.File.Copy(userKeys, System.IO.Path.Combine(localKeysDir, "keys.txt"), true);
                }
                catch { }
            }
            catch (Exception ex)
            {
                Logger.Log($"Предупреждение при рассылке ключей: {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private static void InitializeForumBrowserBypass()
        {
            RuTrackerModService.ExternalBrowserBypassHandler = async (url, interactive, ct) =>
            {
                var tcs = new System.Threading.Tasks.TaskCompletionSource<(string? Html, string? DownloadedFilePath, string? CookieHeader)>();
                var dq = MainDispatcher;
                if (dq == null) return (null, null, null);

                dq.TryEnqueue(async () =>
                {
                    try
                    {
                        string profileDir = System.IO.Path.Combine(
                            Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
                            "StormSwitchBox",
                            "WebView2ForumProfile");
                        System.IO.Directory.CreateDirectory(profileDir);

                        var env = await Microsoft.Web.WebView2.Core.CoreWebView2Environment.CreateWithOptionsAsync(null, profileDir, null);

                        if (!interactive)
                        {
                            var hiddenWv = new Microsoft.UI.Xaml.Controls.WebView2();
                            using var timeoutCts = System.Threading.CancellationTokenSource.CreateLinkedTokenSource(ct);
                            timeoutCts.CancelAfter(TimeSpan.FromSeconds(7));

                            async void OnNavCompleted(object? s, Microsoft.Web.WebView2.Core.CoreWebView2NavigationCompletedEventArgs e)
                            {
                                try
                                {
                                    string html = await hiddenWv.ExecuteScriptAsync("document.documentElement.outerHTML");
                                    if (!string.IsNullOrEmpty(html) && html.StartsWith("\"") && html.EndsWith("\""))
                                    {
                                        html = System.Text.RegularExpressions.Regex.Unescape(html.Substring(1, html.Length - 2));
                                    }
                                    if (!RuTrackerModService.IsAntiBotChallengeOrErrorHtml(html) && hiddenWv.CoreWebView2 != null)
                                    {
                                        var cookies = await hiddenWv.CoreWebView2.CookieManager.GetCookiesAsync(url);
                                        string cookieHeader = string.Join("; ", cookies.Select(c => $"{c.Name}={c.Value}"));
                                        tcs.TrySetResult((html, null, cookieHeader));
                                    }
                                }
                                catch { }
                            }

                            using var reg = timeoutCts.Token.Register(() =>
                            {
                                tcs.TrySetResult((null, null, null));
                            });

                            try
                            {
                                await hiddenWv.EnsureCoreWebView2Async(env);
                                hiddenWv.NavigationCompleted += OnNavCompleted;
                                hiddenWv.Source = new Uri(url);
                                await tcs.Task;
                            }
                            finally
                            {
                                hiddenWv.NavigationCompleted -= OnNavCompleted;
                                try { hiddenWv.Close(); } catch { }
                            }
                        }
                        else
                        {
                            var win = new Window
                            {
                                Title = App.Localization.TranslateText("STORM SWITCH BOX - Проверка доступа к файлу")
                            };

                            var grid = new Microsoft.UI.Xaml.Controls.Grid
                            {
                                Background = new Microsoft.UI.Xaml.Media.SolidColorBrush(Windows.UI.Color.FromArgb(255, 15, 17, 23))
                            };
                            grid.RowDefinitions.Add(new Microsoft.UI.Xaml.Controls.RowDefinition { Height = new Microsoft.UI.Xaml.GridLength(44) });
                            grid.RowDefinitions.Add(new Microsoft.UI.Xaml.Controls.RowDefinition { Height = new Microsoft.UI.Xaml.GridLength(1, Microsoft.UI.Xaml.GridUnitType.Star) });

                            var headerText = new Microsoft.UI.Xaml.Controls.TextBlock
                            {
                                Text = "Пройдите проверку безопасности или выполните вход на сайт для загрузки файла:",
                                Foreground = new Microsoft.UI.Xaml.Media.SolidColorBrush(Windows.UI.Color.FromArgb(255, 241, 245, 249)),
                                FontSize = 13,
                                FontWeight = Microsoft.UI.Text.FontWeights.SemiBold,
                                VerticalAlignment = Microsoft.UI.Xaml.VerticalAlignment.Center,
                                Margin = new Microsoft.UI.Xaml.Thickness(16, 0, 16, 0)
                            };
                            Microsoft.UI.Xaml.Controls.Grid.SetRow(headerText, 0);
                            grid.Children.Add(headerText);

                            var wv = new Microsoft.UI.Xaml.Controls.WebView2();
                            Microsoft.UI.Xaml.Controls.Grid.SetRow(wv, 1);
                            grid.Children.Add(wv);

                            win.Content = grid;
                            win.AppWindow.Resize(new Windows.Graphics.SizeInt32(960, 680));
                            win.Activate();

                            await wv.EnsureCoreWebView2Async(env);

                            string? downloadedPath = null;
                            wv.CoreWebView2.DownloadStarting += (s, args) =>
                            {
                                string targetFolder = System.IO.Path.Combine(System.IO.Path.GetTempPath(), "StormSwitchBox_Downloads");
                                System.IO.Directory.CreateDirectory(targetFolder);
                                string fileName = !string.IsNullOrEmpty(args.ResultFilePath) ? System.IO.Path.GetFileName(args.ResultFilePath) : "mod_download.zip";
                                string targetFile = System.IO.Path.Combine(targetFolder, fileName);
                                args.ResultFilePath = targetFile;
                                downloadedPath = targetFile;
                                args.DownloadOperation.StateChanged += (os, oargs) =>
                                {
                                    if (args.DownloadOperation.State == Microsoft.Web.WebView2.Core.CoreWebView2DownloadState.Completed)
                                    {
                                        tcs.TrySetResult((null, downloadedPath, null));
                                        dq.TryEnqueue(() => { try { win.Close(); } catch { } });
                                    }
                                };
                            };

                            win.Closed += (s, args) =>
                            {
                                tcs.TrySetResult((null, downloadedPath, null));
                            };

                            wv.Source = new Uri(url);
                        }
                    }
                    catch
                    {
                        tcs.TrySetResult((null, null, null));
                    }
                });

                return await tcs.Task.ConfigureAwait(false);
            };
        }
    }
}
