using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using Microsoft.UI.Windowing;
using StormSwitchBox.Views;
using Windows.Graphics;
using WinForms = System.Windows.Forms;

namespace StormSwitchBox
{
    public sealed partial class MainWindow : Window
    {
        private WinForms.NotifyIcon? _notifyIcon;
        private System.Drawing.Icon? _trayIcon;
        private System.Drawing.Font? _trayBaseFont;
        private System.Drawing.Font? _trayBoldFont;
        private Action? _langChangedHandler;
        private bool _initialThemeAppliedAfterLoad;

        private static class Win32
        {
            [System.Runtime.InteropServices.DllImport("user32.dll")]
            public static extern bool ShowWindow(System.IntPtr hWnd, int nCmdShow);
            
            [System.Runtime.InteropServices.DllImport("user32.dll")]
            public static extern bool SetForegroundWindow(System.IntPtr hWnd);

            [System.Runtime.InteropServices.DllImport("user32.dll", SetLastError = true)]
            public static extern bool ChangeWindowMessageFilterEx(IntPtr hWnd, uint message, uint action, IntPtr pChangeFilterStruct);

            [System.Runtime.InteropServices.DllImport("user32.dll", SetLastError = true)]
            public static extern bool ChangeWindowMessageFilter(uint message, uint action);
            
            public const int SW_RESTORE = 9;
            public const uint MSGFLT_ALLOW = 1;
            public const uint WM_DROPFILES = 0x0233;
            public const uint WM_COPYDATA = 0x004A;
            public const uint WM_COPYGLOBALDATA = 0x0049;
        }

        public MainWindow()
        {
            this.InitializeComponent();
            this.Title = "STORM SWITCH BOX";
            this.ExtendsContentIntoTitleBar = true; // Современный заголовок окна

            var hWnd = WinRT.Interop.WindowNative.GetWindowHandle(this);
            App.MainWindowHandle = hWnd;
            
            // Разрешаем сообщения Drag-and-Drop между уровнями привилегий (обход UIPI при запуске от имени Администратора)
            try
            {
                Win32.ChangeWindowMessageFilterEx(hWnd, Win32.WM_DROPFILES, Win32.MSGFLT_ALLOW, IntPtr.Zero);
                Win32.ChangeWindowMessageFilterEx(hWnd, Win32.WM_COPYDATA, Win32.MSGFLT_ALLOW, IntPtr.Zero);
                Win32.ChangeWindowMessageFilterEx(hWnd, Win32.WM_COPYGLOBALDATA, Win32.MSGFLT_ALLOW, IntPtr.Zero);
                Win32.ChangeWindowMessageFilter(Win32.WM_DROPFILES, Win32.MSGFLT_ALLOW);
                Win32.ChangeWindowMessageFilter(Win32.WM_COPYDATA, Win32.MSGFLT_ALLOW);
                Win32.ChangeWindowMessageFilter(Win32.WM_COPYGLOBALDATA, Win32.MSGFLT_ALLOW);
            }
            catch { }

            var windowId = Microsoft.UI.Win32Interop.GetWindowIdFromWindow(hWnd);
            var appWindow = Microsoft.UI.Windowing.AppWindow.GetFromWindowId(windowId);
            appWindow.SetIcon(System.IO.Path.Combine(System.AppContext.BaseDirectory, "assets", "storm_switch_box.ico"));
            
            // Безопасное включение фонового эффекта в зависимости от ОС (Mica на Win11, Acrylic на Win10)
            if (Microsoft.UI.Composition.SystemBackdrops.MicaController.IsSupported())
            {
                this.SystemBackdrop = new MicaBackdrop();
            }
            else if (Microsoft.UI.Composition.SystemBackdrops.DesktopAcrylicController.IsSupported())
            {
                this.SystemBackdrop = new DesktopAcrylicBackdrop();
            }
            
            // Восстанавливаем размеры и позицию окна из настроек
            RestoreWindowState();
            
            // Инициализируем системный трей
            InitializeTrayIcon();
            this.AppWindow.Closing += AppWindow_Closing;

            // Применяем сохраненную тему и акцентный цвет с явной передачей текущего окна (пока App.MainWindow ещё null)
            Services.ThemeService.ApplyTheme(App.Settings.Current.AppTheme, this);
            Services.ThemeService.ApplyFlowDirection(App.Localization.CurrentLanguage, this);
            if (this.Content is FrameworkElement rootFe)
            {
                rootFe.Loaded += (_, _) =>
                {
                    if (_initialThemeAppliedAfterLoad) return;
                    _initialThemeAppliedAfterLoad = true;
                    Services.ThemeService.ApplyTheme(App.Settings.Current.AppTheme, this);
                    Services.ThemeService.ApplyFlowDirection(App.Localization.CurrentLanguage, this);
                };
            }

            // Инициализация локализации
            UpdateLocalization();
            _langChangedHandler = () => App.RunOnUI(UpdateLocalization);
            App.Localization.LanguageChanged += _langChangedHandler;

            // Загружаем историю обработок
            _ = StormSwitchBox.Services.HistoryService.LoadHistoryAsync();
            // Инициализируем планировщик задач и автоперезапуск незавершённых задач при старте
            _ = App.TasksVM;
            
            // По умолчанию загружаем Мульти-контент
            SelectNavigationItemByTag("Multi");
        }

        private void SelectNavigationItemByTag(string tag)
        {
            if (MainNavigation == null || string.IsNullOrEmpty(tag)) return;
            foreach (var obj in MainNavigation.MenuItems)
            {
                if (obj is NavigationViewItem item && string.Equals(item.Tag?.ToString(), tag, StringComparison.OrdinalIgnoreCase))
                {
                    MainNavigation.SelectedItem = item;
                    return;
                }
            }
            foreach (var obj in MainNavigation.FooterMenuItems)
            {
                if (obj is NavigationViewItem item && string.Equals(item.Tag?.ToString(), tag, StringComparison.OrdinalIgnoreCase))
                {
                    MainNavigation.SelectedItem = item;
                    return;
                }
            }
        }

        private void RestoreWindowState()
        {
            var settings = App.Settings.Current;
            var appWindow = this.AppWindow;
            
            int width = settings.WindowWidth >= 1140 ? settings.WindowWidth : 1280;
            int height = settings.WindowHeight >= 680 ? settings.WindowHeight : 800;
            appWindow.Resize(new SizeInt32(width, height));
            
            var point = new PointInt32(settings.WindowX, settings.WindowY);
            var displayArea = Microsoft.UI.Windowing.DisplayArea.GetFromPoint(point, Microsoft.UI.Windowing.DisplayAreaFallback.Nearest);
            
            if (displayArea != null && settings.WindowX >= 0 && settings.WindowY >= 0 &&
                settings.WindowX < (displayArea.WorkArea.X + displayArea.WorkArea.Width - 100) &&
                settings.WindowY < (displayArea.WorkArea.Y + displayArea.WorkArea.Height - 100))
            {
                appWindow.Move(point);
            }
            else
            {
                var primaryArea = Microsoft.UI.Windowing.DisplayArea.Primary;
                if (primaryArea != null)
                {
                    int centerX = primaryArea.WorkArea.X + (primaryArea.WorkArea.Width - width) / 2;
                    int centerY = primaryArea.WorkArea.Y + (primaryArea.WorkArea.Height - height) / 2;
                    appWindow.Move(new PointInt32(Math.Max(0, centerX), Math.Max(0, centerY)));
                }
            }
        }

        public void NavigateToAction(string action, string[] paths, string? format = null)
        {
            var tag = (action ?? string.Empty).ToLowerInvariant() switch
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

            SelectNavigationItemByTag(tag);
            NavigateContentPage(typeof(Views.TasksPage), new Views.TasksStartupArgs { Action = tag, Paths = paths, Format = format });
        }

        private void SaveWindowState()
        {
            var settings = App.Settings.Current;
            var appWindow = this.AppWindow;
            
            settings.WindowWidth = appWindow.Size.Width;
            settings.WindowHeight = appWindow.Size.Height;
            settings.WindowX = appWindow.Position.X;
            settings.WindowY = appWindow.Position.Y;
            
            _ = App.Settings.SaveAsync();
        }

        private void NavigateContentPage(Type pageType, object? parameter = null)
        {
            bool samePageType = ContentFrame.Content?.GetType() == pageType;
            if (samePageType && pageType == typeof(TasksPage))
            {
                ContentFrame.Navigate(pageType, parameter, new Microsoft.UI.Xaml.Media.Animation.SuppressNavigationTransitionInfo());
                return;
            }

            ContentFrame.Navigate(pageType, parameter, new Microsoft.UI.Xaml.Media.Animation.EntranceNavigationTransitionInfo());
            if (ContentFrame.Content is UIElement contentEl)
            {
                Services.UiMotionHelper.AnimateEntrance(contentEl, offsetY: 10f, durationMs: 170);
            }
        }

        private void MainNavigation_SelectionChanged(NavigationView sender, NavigationViewSelectionChangedEventArgs args)
        {
            if (args.IsSettingsSelected)
            {
                NavigateContentPage(typeof(SettingsPage));
            }
            else if (args.SelectedItemContainer != null)
            {
                var tag = args.SelectedItemContainer.Tag?.ToString();
                if (!string.IsNullOrEmpty(tag))
                {
                    if (tag == "History")
                    {
                        NavigateContentPage(typeof(HistoryPage));
                    }
                    else if (tag == "Catalog")
                    {
                        NavigateContentPage(typeof(CatalogPage));
                    }
                    else if (tag == "GameLibrary")
                    {
                        NavigateContentPage(typeof(GameLibraryPage));
                    }
                    else if (tag == "Instruction")
                    {
                        NavigateContentPage(typeof(InstructionPage));
                    }
                    else
                    {
                        NavigateContentPage(typeof(TasksPage), tag);
                    }
                }
            }
        }

        private sealed class StormTrayColorTable : WinForms.ProfessionalColorTable
        {
            public override System.Drawing.Color ToolStripDropDownBackground => System.Drawing.Color.FromArgb(0x14, 0x10, 0x26);
            public override System.Drawing.Color MenuBorder => System.Drawing.Color.FromArgb(0x8B, 0x5C, 0xF6);
            public override System.Drawing.Color MenuItemBorder => System.Drawing.Color.FromArgb(0x8B, 0x5C, 0xF6);
            public override System.Drawing.Color MenuItemSelected => System.Drawing.Color.FromArgb(0x2E, 0x26, 0x52);
            public override System.Drawing.Color MenuItemSelectedGradientBegin => System.Drawing.Color.FromArgb(0x2E, 0x26, 0x52);
            public override System.Drawing.Color MenuItemSelectedGradientEnd => System.Drawing.Color.FromArgb(0x2E, 0x26, 0x52);
            public override System.Drawing.Color MenuItemPressedGradientBegin => System.Drawing.Color.FromArgb(0x2E, 0x26, 0x52);
            public override System.Drawing.Color MenuItemPressedGradientEnd => System.Drawing.Color.FromArgb(0x2E, 0x26, 0x52);
            public override System.Drawing.Color SeparatorDark => System.Drawing.Color.FromArgb(0x3D, 0x30, 0x5C);
            public override System.Drawing.Color SeparatorLight => System.Drawing.Color.FromArgb(0x3D, 0x30, 0x5C);
            public override System.Drawing.Color ImageMarginGradientBegin => System.Drawing.Color.FromArgb(0x14, 0x10, 0x26);
            public override System.Drawing.Color ImageMarginGradientMiddle => System.Drawing.Color.FromArgb(0x14, 0x10, 0x26);
            public override System.Drawing.Color ImageMarginGradientEnd => System.Drawing.Color.FromArgb(0x14, 0x10, 0x26);
        }

        private void InitializeTrayIcon()
        {
            _notifyIcon = new WinForms.NotifyIcon();
            var iconPath = System.IO.Path.Combine(System.AppContext.BaseDirectory, "assets", "storm_switch_box.ico");
            if (System.IO.File.Exists(iconPath))
            {
                _trayIcon = new System.Drawing.Icon(iconPath);
                _notifyIcon.Icon = _trayIcon;
            }
            _notifyIcon.Text = "STORM SWITCH BOX";
            _notifyIcon.Visible = false;
            
            _notifyIcon.DoubleClick += (s, e) => RestoreWindow();
            _notifyIcon.MouseClick += (s, e) =>
            {
                if (e.Button == WinForms.MouseButtons.Left)
                {
                    RestoreWindow();
                }
            };
            
            _trayBaseFont = System.Drawing.SystemFonts.MenuFont ?? new System.Drawing.Font("Segoe UI", 9f, System.Drawing.FontStyle.Regular);
            _trayBoldFont = new System.Drawing.Font(_trayBaseFont.FontFamily, _trayBaseFont.Size, System.Drawing.FontStyle.Bold);

            var contextMenu = new WinForms.ContextMenuStrip
            {
                ShowImageMargin = false,
                BackColor = System.Drawing.Color.FromArgb(0x14, 0x10, 0x26),
                ForeColor = System.Drawing.Color.White,
                Font = _trayBaseFont,
                Renderer = new WinForms.ToolStripProfessionalRenderer(new StormTrayColorTable())
            };

            var restoreItem = new WinForms.ToolStripMenuItem(App.Localization.TranslateText("Развернуть STORM SWITCH BOX"), null, (s, e) => RestoreWindow())
            {
                Font = _trayBoldFont,
                ForeColor = System.Drawing.Color.White
            };
            var aboutItem = new WinForms.ToolStripMenuItem(App.Localization.TranslateText("О программе"), null, (s, e) =>
            {
                RestoreWindow();
                MainNavigation.SelectedItem = MainNavigation.SettingsItem;
                ContentFrame.Navigate(typeof(SettingsPage));
            })
            {
                ForeColor = System.Drawing.Color.White
            };
            var separator = new WinForms.ToolStripSeparator();
            var exitItem = new WinForms.ToolStripMenuItem(App.Localization.TranslateText("Выход"), null, (s, e) =>
            {
                DisposeTrayResources();
                SaveWindowState();
                try { App.TasksVM?.SaveTasksOnExit(); } catch { }
                try { App.Settings?.Save(); } catch { }
                Services.JobObjectManager.KillAllToolProcesses();
                Services.TempCleanupService.PurgeActiveTempDirectories();
                System.Environment.Exit(0);
            })
            {
                ForeColor = System.Drawing.Color.White
            };
            
            contextMenu.Items.Add(restoreItem);
            contextMenu.Items.Add(aboutItem);
            contextMenu.Items.Add(separator);
            contextMenu.Items.Add(exitItem);
            _notifyIcon.ContextMenuStrip = contextMenu;
        }

        private void DisposeTrayResources()
        {
            if (_notifyIcon != null)
            {
                try { _notifyIcon.Visible = false; } catch { }
                try { _notifyIcon.ContextMenuStrip?.Dispose(); } catch { }
                try { _notifyIcon.Dispose(); } catch { }
                _notifyIcon = null;
            }
            try { _trayIcon?.Dispose(); } catch { }
            _trayIcon = null;
            try { _trayBoldFont?.Dispose(); } catch { }
            _trayBoldFont = null;
            try { _trayBaseFont?.Dispose(); } catch { }
            _trayBaseFont = null;
        }

        public void UpdateLocalization()
        {
            this.Title = "STORM SWITCH BOX";
            Services.ThemeService.ApplyFlowDirection(App.Localization.CurrentLanguage, this);

            if (_notifyIcon != null)
            {
                _notifyIcon.Text = "STORM SWITCH BOX";
                if (_notifyIcon.ContextMenuStrip != null && _notifyIcon.ContextMenuStrip.Items.Count >= 4)
                {
                    _notifyIcon.ContextMenuStrip.Items[0].Text = App.Localization.TranslateText("Развернуть STORM SWITCH BOX");
                    _notifyIcon.ContextMenuStrip.Items[1].Text = App.Localization.TranslateText("О программе");
                    _notifyIcon.ContextMenuStrip.Items[3].Text = App.Localization.TranslateText("Выход");
                }
            }

            if (NavUpdateItem != null) { NavUpdateItem.Content = App.Localization["Nav_Update"]; ToolTipService.SetToolTip(NavUpdateItem, App.Localization["Nav_Update"]); }
            if (NavUnpackItem != null) { NavUnpackItem.Content = App.Localization["Nav_Unpack"]; ToolTipService.SetToolTip(NavUnpackItem, App.Localization["Nav_Unpack"]); }
            if (NavPackItem != null) { NavPackItem.Content = App.Localization["Nav_Pack"]; ToolTipService.SetToolTip(NavPackItem, App.Localization["Nav_Pack"]); }
            if (NavConvertItem != null) { NavConvertItem.Content = App.Localization["Nav_Convert"]; ToolTipService.SetToolTip(NavConvertItem, App.Localization["Nav_Convert"]); }
            if (NavMultiItem != null) { NavMultiItem.Content = App.Localization["Nav_Multi"]; ToolTipService.SetToolTip(NavMultiItem, App.Localization["Nav_Multi"]); }
            if (NavHomebrewItem != null) { NavHomebrewItem.Content = App.Localization["Nav_Homebrew"]; ToolTipService.SetToolTip(NavHomebrewItem, App.Localization["Nav_Homebrew"]); }
            if (NavVerifyItem != null) { NavVerifyItem.Content = App.Localization["Nav_Verify"]; ToolTipService.SetToolTip(NavVerifyItem, App.Localization["Nav_Verify"]); }
            if (NavInstructionItem != null) { NavInstructionItem.Content = App.Localization["Nav_Instruction"]; ToolTipService.SetToolTip(NavInstructionItem, App.Localization["Nav_Instruction"]); }
            if (NavGameLibraryItem != null) { NavGameLibraryItem.Content = App.Localization["Nav_GameLibrary"]; ToolTipService.SetToolTip(NavGameLibraryItem, App.Localization["Nav_GameLibrary"]); }
            if (NavCatalogItem != null) { NavCatalogItem.Content = App.Localization["Nav_Catalog"]; ToolTipService.SetToolTip(NavCatalogItem, App.Localization["Nav_Catalog"]); }
            if (NavHistoryItem != null) { NavHistoryItem.Content = App.Localization["Nav_History"]; ToolTipService.SetToolTip(NavHistoryItem, App.Localization["Nav_History"]); }
            if (MainNavigation != null && MainNavigation.SettingsItem is NavigationViewItem settingsItem)
            {
                settingsItem.Content = App.Localization["Nav_Settings"];
                ToolTipService.SetToolTip(settingsItem, App.Localization["Nav_Settings"]);
            }
            App.Localization.TranslateRoot(this.Content as Microsoft.UI.Xaml.DependencyObject);

            if (ContentFrame?.Content is Microsoft.UI.Xaml.Controls.Page activePage)
            {
                App.Localization.TranslateRoot(activePage);
                if (activePage is SettingsPage sp) sp.ApplyLocalization();
                else if (activePage is TasksPage tp) tp.ApplyLocalization();
                else if (activePage is GameLibraryPage glp) glp.ApplyLocalization();
                else if (activePage is CatalogPage cp) cp.ApplyLocalization();
                else if (activePage is HistoryPage hp) hp.ApplyLocalization();
            }
        }

        private void AppWindow_Closing(AppWindow sender, AppWindowClosingEventArgs args)
        {
            SaveWindowState();
            if (App.Settings.Current.MinimizeToTrayOnClose)
            {
                args.Cancel = true;
                MinimizeToTray();
            }
        }

        public void MinimizeToTray()
        {
            this.AppWindow.Hide();
            if (_notifyIcon != null)
            {
                _notifyIcon.Visible = true;
                _notifyIcon.ShowBalloonTip(2000, "STORM SWITCH BOX", App.Localization.TranslateText("Приложение работает в фоновом режиме в системном трее."), WinForms.ToolTipIcon.Info);
            }
        }

        public void NotifyTaskBatchCompleted(string summaryMessage)
        {
            if (_notifyIcon != null)
            {
                _notifyIcon.Visible = true;
                _notifyIcon.ShowBalloonTip(4000, "STORM SWITCH BOX", App.Localization.TranslateText(summaryMessage), WinForms.ToolTipIcon.Info);
            }
        }

        public void UpdateTrayTooltip(string status)
        {
            if (_notifyIcon != null)
            {
                string text = $"STORM SWITCH BOX\n{status}";
                if (text.Length > 63) text = text.Substring(0, 63);
                _notifyIcon.Text = text;
            }
        }

        public void RestoreWindow()
        {
            this.AppWindow.Show();
            if (this.AppWindow.Presenter is OverlappedPresenter presenter)
            {
                if (presenter.State == OverlappedPresenterState.Minimized)
                {
                    presenter.Restore();
                }
            }
            this.AppWindow.MoveInZOrderAtTop();
            
            var hWnd = WinRT.Interop.WindowNative.GetWindowHandle(this);
            Win32.ShowWindow(hWnd, Win32.SW_RESTORE);
            Win32.SetForegroundWindow(hWnd);
            
            if (_notifyIcon != null)
            {
                _notifyIcon.Visible = false;
            }
        }

        public void ShowSingleInstanceAlert()
        {
            RestoreWindow();
            if (GlobalAlertInfoBar != null)
            {
                GlobalAlertInfoBar.Title = "STORM SWITCH BOX";
                GlobalAlertInfoBar.Message = App.Localization.TranslateText("Приложение уже запущено. Повторный запуск заблокирован.");
                GlobalAlertInfoBar.Severity = InfoBarSeverity.Informational;
                GlobalAlertInfoBar.IsOpen = true;
                Services.UiMotionHelper.AnimateEntrance(GlobalAlertInfoBar, offsetY: -10f, durationMs: 180);

                _ = System.Threading.Tasks.Task.Run(async () =>
                {
                    await System.Threading.Tasks.Task.Delay(4000);
                    App.RunOnUI(() =>
                    {
                        if (GlobalAlertInfoBar != null) GlobalAlertInfoBar.IsOpen = false;
                    });
                });
            }
        }

        private void MainWindow_DragOver(object sender, DragEventArgs e)
        {
            if (ContentFrame.Content is Views.SettingsPage)
            {
                return;
            }

            e.AcceptedOperation = Windows.ApplicationModel.DataTransfer.DataPackageOperation.Copy;
            e.DragUIOverride.Caption = "Добавить файлы в Задачник";
            e.DragUIOverride.IsCaptionVisible = true;
            e.DragUIOverride.IsContentVisible = true;
            e.DragUIOverride.IsGlyphVisible = true;
            e.Handled = true;
        }

        private async void MainWindow_Drop(object sender, DragEventArgs e)
        {
            if (ContentFrame.Content is Views.SettingsPage)
            {
                return;
            }

            e.Handled = true;
            var deferral = e.GetDeferral();
            try
            {
                if (e.DataView.Contains(Windows.ApplicationModel.DataTransfer.StandardDataFormats.StorageItems))
                {
                    var items = await e.DataView.GetStorageItemsAsync();
                    if (items != null && items.Count > 0)
                    {
                        var paths = items.Select(item => item.Path).Where(p => !string.IsNullOrWhiteSpace(p)).ToList();
                        if (paths.Count > 0)
                        {
                            if (!(ContentFrame.Content is Views.TasksPage))
                            {
                                SelectNavigationItemByTag("Update");
                                NavigateContentPage(typeof(Views.TasksPage), "Update");
                            }
                            await App.TasksVM.AddDroppedFilesBatchAsync(paths);
                        }
                    }
                }
            }
            catch (Exception ex)
            {
                App.Logger.Log($"Ошибка перетаскивания файлов: {ex.Message}", Models.LogLevel.Error);
            }
            finally
            {
                deferral.Complete();
            }
        }

        private void Window_Closed(object sender, WindowEventArgs args)
        {
            if (_langChangedHandler != null)
            {
                App.Localization.LanguageChanged -= _langChangedHandler;
                _langChangedHandler = null;
            }

            // Сохраняем позицию и размер окна перед закрытием
            SaveWindowState();
            
            DisposeTrayResources();
            
            try { Services.RuTrackerSeedingService.Instance.ShutdownGracefully(); } catch { }
            try { App.TasksVM?.SaveTasksOnExit(); } catch { }
            try { Services.RuTrackerDownloadQueueService.Instance.FlushQueueStateSync(); } catch { }
            try { App.Settings?.Save(); } catch { }
            
            // Жестко завершаем процесс и все утилиты при закрытии
            Services.JobObjectManager.KillAllToolProcesses();
            Services.TempCleanupService.PurgeActiveTempDirectories();
            System.Environment.Exit(0);
        }
    }
}


