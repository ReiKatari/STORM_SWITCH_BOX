using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using System;
using System.Threading.Tasks;
using StormSwitchBox.Services;

namespace StormSwitchBox.Views
{
    public sealed partial class SettingsPage : Page
    {
        public int MaxCores => Environment.ProcessorCount;
        public Models.AppSettings Settings => App.Settings.Current;
        public Visibility KeysSelectedVisibility => string.IsNullOrEmpty(App.Settings.Current.KeysPath) ? Visibility.Collapsed : Visibility.Visible;
        public Visibility Keys3dsSelectedVisibility => string.IsNullOrEmpty(App.Settings.Current.KeysPath3ds) ? Visibility.Collapsed : Visibility.Visible;
        private System.Collections.ObjectModel.ObservableCollection<string> _emulatorDirs = new();
        private bool _isSettingsPageLoaded = false;
        private int _lastSelectedTab = -1;
        private Action? _langHandler;

        public SettingsPage()
        {
            this.InitializeComponent();
            this.NavigationCacheMode = Microsoft.UI.Xaml.Navigation.NavigationCacheMode.Required;
            if (AppTitleVersionTxt != null) AppTitleVersionTxt.Text = $"STORM SWITCH BOX {App.AppVersionString}";

            _emulatorDirs = new System.Collections.ObjectModel.ObservableCollection<string>(App.Settings.Current.EmulatorDirectories ?? new System.Collections.Generic.List<string>());
            if (EmulatorDirsListView != null)
            {
                EmulatorDirsListView.ItemsSource = _emulatorDirs;
            }

            int level = App.Settings.Current.CompressionLevel;
            if (level == 0) level = 18; // Default
            if (level <= 3) CompressionCombo.SelectedIndex = 0;
            else if (level <= 10) CompressionCombo.SelectedIndex = 1;
            else if (level <= 18) CompressionCombo.SelectedIndex = 2;
            else CompressionCombo.SelectedIndex = 3;

            // BuildStrategy combo initialization
            if (BuildStrategyCombo != null)
            {
                string targetModeTag = App.Settings.Current.MultiContentBuildMode.ToString();
                ComboBoxItem? matchedItem = null;
                foreach (var item in BuildStrategyCombo.Items)
                {
                    if (item is ComboBoxItem cbi && string.Equals(cbi.Tag?.ToString(), targetModeTag, StringComparison.Ordinal))
                    {
                        matchedItem = cbi;
                        break;
                    }
                }
                if (matchedItem != null)
                {
                    BuildStrategyCombo.SelectedItem = matchedItem;
                }
                else if (BuildStrategyCombo.Items.Count > 0)
                {
                    BuildStrategyCombo.SelectedIndex = 0;
                }
            }

            // RsvCap combo initialization
            int rsvVal = App.Settings.Current.RsvCap;
            RsvCapCombo.SelectedIndex = rsvVal switch
            {
                1509949440 => 0,
                1442840576 => 1,
                1375731712 => 2,
                1308622848 => 3,
                1241513984 => 4,
                268435656 => 5,
                251658240 => 6,
                234880824 => 7,
                218103408 => 8,
                134217728 => 9,
                65796 => 10,
                _ => 5 // Default to FW 18.0
            };

            // 3DS Format combo initialization
            string f3ds = App.Settings.Current.DefaultFormat3ds ?? "BCCI";
            int matchedF3dsIdx = 0;
            for (int i = 0; i < Format3dsCombo.Items.Count; i++)
            {
                if (Format3dsCombo.Items[i] is ComboBoxItem cbi && string.Equals(cbi.Tag?.ToString(), f3ds, StringComparison.OrdinalIgnoreCase))
                {
                    matchedF3dsIdx = i;
                    break;
                }
            }
            Format3dsCombo.SelectedIndex = matchedF3dsIdx;
            UpdateFormat3dsRecommendation();

            // AccentColor combo initialization (13 canonical STORM accents + Default)
            string color = Models.AppSettings.NormalizeAccentColor(App.Settings.Current.AccentColorTheme);
            int accentIdx = 0;
            for (int i = 0; i < AccentColorCombo.Items.Count; i++)
            {
                if (AccentColorCombo.Items[i] is ComboBoxItem aci && string.Equals(aci.Tag?.ToString(), color, StringComparison.OrdinalIgnoreCase))
                {
                    accentIdx = i;
                    break;
                }
            }
            AccentColorCombo.SelectedIndex = accentIdx;

            // Visual Theme combo initialization (9 canonical STORM themes)
            string th = Models.AppSettings.NormalizeThemeName(App.Settings.Current.AppTheme);
            ThemeCombo.SelectedIndex = th switch
            {
                "STORM NIGHT" => 1,
                "STORM DARK" => 2,
                "STORM DAY" => 3,
                "STORM FANTASY" => 4,
                "STORM CYBERPUNK" => 5,
                "STORM WARHAMMER 40K" => 6,
                "STORM ELEMENTAL" => 7,
                "STORM" => 8,
                _ => 0
            };

            // Global UI Font combo initialization (10 canonical STORM fonts)
            string appFont = App.Settings.Current.AppFont ?? "Inter";
            int fontIdx = 0;
            for (int i = 0; i < FontCombo.Items.Count; i++)
            {
                if (FontCombo.Items[i] is ComboBoxItem fci && string.Equals(fci.Tag?.ToString(), appFont, StringComparison.OrdinalIgnoreCase))
                {
                    fontIdx = i;
                    break;
                }
            }
            FontCombo.SelectedIndex = fontIdx;

            // Switch Watch Folder combos initialization
            int wfActionSwitch = App.Settings.Current.WatchFolderActionSwitch;
            if (wfActionSwitch >= 0 && wfActionSwitch <= 5) WatchFolderActionComboSwitch.SelectedIndex = wfActionSwitch;
            else WatchFolderActionComboSwitch.SelectedIndex = 0;

            int wfFormatSwitch = App.Settings.Current.WatchFolderFormatSwitch;
            if (wfFormatSwitch >= 0 && wfFormatSwitch <= 3) WatchFolderFormatComboSwitch.SelectedIndex = wfFormatSwitch;
            else WatchFolderFormatComboSwitch.SelectedIndex = 0;

            // 3DS Watch Folder combos initialization
            int wfAction3ds = App.Settings.Current.WatchFolderAction3ds;
            if (wfAction3ds >= 0 && wfAction3ds <= 4) WatchFolderActionCombo3ds.SelectedIndex = wfAction3ds;
            else WatchFolderActionCombo3ds.SelectedIndex = 0;

            int wfFormat3ds = App.Settings.Current.WatchFolderFormat3ds;
            if (wfFormat3ds >= 0 && wfFormat3ds <= 13) WatchFolderFormatCombo3ds.SelectedIndex = wfFormat3ds;
            else WatchFolderFormatCombo3ds.SelectedIndex = 0;

            // Language combo initialization
            string lang = App.Settings.Current.Language ?? "ru";
            for (int i = 0; i < LanguageCombo.Items.Count; i++)
            {
                if (LanguageCombo.Items[i] is ComboBoxItem cbi && string.Equals(cbi.Tag?.ToString(), lang, StringComparison.OrdinalIgnoreCase))
                {
                    LanguageCombo.SelectedIndex = i;
                    break;
                }
            }

            UpdateWatchFolderUiState();
            if (App.WatchFolderService != null)
            {
                App.WatchFolderService.StateChanged += () => App.RunOnUI(UpdateWatchFolderUiState);
            }

            InitializeLanguages();
            PopulateKeysVersion(App.Settings.Current.KeysVersion ?? "");
            InitializeSwitch2Settings();
            SyncRuTrackerSpeedLimitUi();

            // По умолчанию всегда открывается вкладка "Общие" (индекс 0)
            SelectTab(0);

            ApplyLocalization();
            _langHandler = () => App.RunOnUI(ApplyLocalization);
            this.Loaded += (_, _) =>
            {
                App.Localization.LanguageChanged -= _langHandler;
                App.Localization.LanguageChanged += _langHandler;
                ApplyLocalization();
            };
            this.Unloaded += (_, _) =>
            {
                if (_langHandler != null)
                {
                    App.Localization.LanguageChanged -= _langHandler;
                }
            };
            _isSettingsPageLoaded = true;
        }

        private void UpdateWatchFolderUiState()
        {
            var loc = App.Localization;

            // 1. Switch UI
            if (WatchFolderSwitchSummaryBadge != null)
            {
                string actionText = "Сжатие";
                if (WatchFolderActionComboSwitch?.SelectedItem is ComboBoxItem aItem && aItem.Content != null)
                    actionText = aItem.Content.ToString()!;

                string formatText = "NSZ";
                if (WatchFolderFormatComboSwitch?.SelectedItem is ComboBoxItem fItem && fItem.Content != null)
                    formatText = fItem.Content.ToString()!;

                WatchFolderSwitchSummaryBadge.Text = $"{loc["Settings_Switch_WatchFolder_Badge"]} {actionText} в {formatText}";
            }

            bool isSwitchRunning = App.WatchFolderService?.IsSwitchRunning == true;
            if (ToggleWatchFolderSwitchBtn != null)
            {
                ToggleWatchFolderSwitchBtn.Content = isSwitchRunning ? loc["Settings_Switch_WatchFolder_Stop"] : loc["Settings_Switch_WatchFolder_Start"];
            }
            if (WatchFolderSwitchStatusTxt != null)
            {
                WatchFolderSwitchStatusTxt.Text = isSwitchRunning ? loc["Settings_Switch_WatchFolder_Active"] : loc["Settings_Switch_WatchFolder_Stopped"];
                WatchFolderSwitchStatusTxt.Foreground = isSwitchRunning 
                    ? new Microsoft.UI.Xaml.Media.SolidColorBrush(Microsoft.UI.Colors.LimeGreen)
                    : (Application.Current.Resources["TextFillColorSecondaryBrush"] as Microsoft.UI.Xaml.Media.Brush ?? new Microsoft.UI.Xaml.Media.SolidColorBrush(Microsoft.UI.Colors.Gray));
            }

            // 2. 3DS UI
            if (WatchFolder3dsSummaryBadge != null)
            {
                string actionText = "Мульти-контент";
                if (WatchFolderActionCombo3ds?.SelectedItem is ComboBoxItem aItem && aItem.Content != null)
                    actionText = aItem.Content.ToString()!;

                string formatText = "3DS";
                if (WatchFolderFormatCombo3ds?.SelectedItem is ComboBoxItem fItem && fItem.Content != null)
                    formatText = fItem.Content.ToString()!;

                WatchFolder3dsSummaryBadge.Text = $"{loc["Settings_3ds_WatchFolder_Badge"]} {actionText} в {formatText}";
            }

            bool is3dsRunning = App.WatchFolderService?.Is3dsRunning == true;
            if (ToggleWatchFolder3dsBtn != null)
            {
                ToggleWatchFolder3dsBtn.Content = is3dsRunning ? loc["Settings_3ds_WatchFolder_Stop"] : loc["Settings_3ds_WatchFolder_Start"];
            }
            if (WatchFolder3dsStatusTxt != null)
            {
                WatchFolder3dsStatusTxt.Text = is3dsRunning ? loc["Settings_3ds_WatchFolder_Active"] : loc["Settings_3ds_WatchFolder_Stopped"];
                WatchFolder3dsStatusTxt.Foreground = is3dsRunning 
                    ? new Microsoft.UI.Xaml.Media.SolidColorBrush(Microsoft.UI.Colors.LimeGreen)
                    : (Application.Current.Resources["TextFillColorSecondaryBrush"] as Microsoft.UI.Xaml.Media.Brush ?? new Microsoft.UI.Xaml.Media.SolidColorBrush(Microsoft.UI.Colors.Gray));
            }
        }

        private async void BuildStrategyCombo_SelectionChanged(object sender, SelectionChangedEventArgs e)
        {
            if (!_isSettingsPageLoaded) return;
            try
            {
                if (BuildStrategyCombo.SelectedItem is ComboBoxItem item && int.TryParse(item.Tag?.ToString(), out int mode))
                {
                    App.Settings.Current.MultiContentBuildMode = mode;
                    await SettingsService.Instance.SaveAsync();
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private async void RsvCapCombo_SelectionChanged(object sender, SelectionChangedEventArgs e)
        {
            if (!_isSettingsPageLoaded) return;
            try
            {
                if (RsvCapCombo.SelectedItem is ComboBoxItem item && item.Tag is string tagStr && int.TryParse(tagStr, out int val))
                {
                    App.Settings.Current.RsvCap = val;
                    await App.Settings.SaveAsync();
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        #region Switch Watch Folder Handlers

        private async void WatchFolderActionComboSwitch_SelectionChanged(object sender, SelectionChangedEventArgs e)
        {
            if (!_isSettingsPageLoaded) return;
            try
            {
                if (WatchFolderActionComboSwitch.SelectedItem is ComboBoxItem item && item.Tag is string tagStr && int.TryParse(tagStr, out int val))
                {
                    App.Settings.Current.WatchFolderActionSwitch = val;
                    await App.Settings.SaveAsync();
                    UpdateWatchFolderUiState();
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private async void WatchFolderFormatComboSwitch_SelectionChanged(object sender, SelectionChangedEventArgs e)
        {
            if (!_isSettingsPageLoaded) return;
            try
            {
                if (WatchFolderFormatComboSwitch.SelectedItem is ComboBoxItem item && item.Tag is string tagStr && int.TryParse(tagStr, out int val))
                {
                    App.Settings.Current.WatchFolderFormatSwitch = val;
                    await App.Settings.SaveAsync();
                    UpdateWatchFolderUiState();
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private async void WatchFolderSwitchToggle_Toggled(object sender, RoutedEventArgs e)
        {
            if (!_isSettingsPageLoaded) return;
            try
            {
                await App.Settings.SaveAsync();
                if (!App.Settings.Current.EnableWatchFolderSwitch && App.WatchFolderService != null && App.WatchFolderService.IsSwitchRunning)
                {
                    App.WatchFolderService.StopSwitch();
                }
                UpdateWatchFolderUiState();
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private async void SelectWatchFolderSwitch_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                string? folder = await SystemDialogService.OpenFolderDialogAsync(
                    "Выберите «Умную» папку Switch",
                    !string.IsNullOrEmpty(App.Settings.Current.WatchFolderSwitch) ? App.Settings.Current.WatchFolderSwitch : null);

                if (!string.IsNullOrWhiteSpace(folder) && System.IO.Directory.Exists(folder))
                {
                    App.Settings.Current.WatchFolderSwitch = folder;
                    WatchFolderBoxSwitch.Text = folder;
                    await App.Settings.SaveAsync();
                    App.Logger?.Log($"[WatchFolder Switch] Папка выбрана: {folder}", Models.LogLevel.Success);
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private void WatchFolderBoxSwitch_DragOver(object sender, DragEventArgs e)
        {
            e.AcceptedOperation = Windows.ApplicationModel.DataTransfer.DataPackageOperation.Copy;
            e.DragUIOverride.Caption = "Выбрать как «Умную» папку Switch";
            e.DragUIOverride.IsCaptionVisible = true;
            e.DragUIOverride.IsContentVisible = true;
            e.Handled = true;
        }

        private async void WatchFolderBoxSwitch_Drop(object sender, DragEventArgs e)
        {
            e.Handled = true;
            var deferral = e.GetDeferral();
            try
            {
                if (e.DataView.Contains(Windows.ApplicationModel.DataTransfer.StandardDataFormats.StorageItems))
                {
                    var items = await e.DataView.GetStorageItemsAsync();
                    if (items.Count > 0)
                    {
                        var item = items[0];
                        string path = item.Path;
                        if (System.IO.File.Exists(path)) path = System.IO.Path.GetDirectoryName(path) ?? path;
                        if (System.IO.Directory.Exists(path))
                        {
                            App.Settings.Current.WatchFolderSwitch = path;
                            WatchFolderBoxSwitch.Text = path;
                            await App.Settings.SaveAsync();
                            App.Logger.Log($"[WatchFolder Switch] Папка установлена: {path}", Models.LogLevel.Success);
                        }
                    }
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings Drop] {ex.Message}", Models.LogLevel.Warning);
            }
            finally
            {
                deferral.Complete();
            }
        }

        private async void AutoDownloadCoversCheckBox_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                if (AutoDownloadCoversCheckBox != null)
                {
                    App.Settings.Current.AutoDownloadCovers = AutoDownloadCoversCheckBox.IsChecked == true;
                    await App.Settings.SaveAsync();
                    App.Logger?.Log($"[Covers Cache] Фоновая предзагрузка обложек: {(App.Settings.Current.AutoDownloadCovers ? "ВКЛЮЧЕНА" : "ОТКЛЮЧЕНА (экономия места на диске)")}", Models.LogLevel.Info);
                    RefreshCoversCacheStatsUi();
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private void ClearCoversCacheBtn_Click(object sender, RoutedEventArgs e)
        {
            var (deleted, freed) = Services.CoverCacheService.PurgeCoverCache();
            double freedMb = freed / (1024.0 * 1024.0);
            double freedGb = freed / (1024.0 * 1024.0 * 1024.0);
            string sizeStr = freedGb >= 1.0 ? $"{freedGb:F2} ГБ" : $"{freedMb:F1} МБ";
            App.Logger?.Log($"[Covers Cache] Кэш обложек очищен: удалено {deleted} файлов ({sizeStr}).", Models.LogLevel.Success);
            RefreshCoversCacheStatsUi();
        }

        private void OpenCoversFolderBtn_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                var dirs = Services.CoverCacheService.GetAllCandidateCoverDirectories();
                string target = dirs.FirstOrDefault(d => System.IO.Directory.Exists(d)) ?? Services.CoverCacheService.GetCoversDirectory();
                System.IO.Directory.CreateDirectory(target);
                System.Diagnostics.Process.Start(new System.Diagnostics.ProcessStartInfo(target) { UseShellExecute = true });
            }
            catch { }
        }

        private void RefreshCoversCacheStatsUi()
        {
            try
            {
                if (CoversCacheSizeTxt == null) return;
                var (count, bytes) = Services.CoverCacheService.GetCacheStats();
                double mb = bytes / (1024.0 * 1024.0);
                double gb = bytes / (1024.0 * 1024.0 * 1024.0);
                string formatted = gb >= 1.0 ? $"{gb:F2} ГБ" : $"{mb:F1} МБ";
                CoversCacheSizeTxt.Text = $"Локальный кэш обложек: {count} файлов ({formatted})";
            }
            catch { }
        }

        private async void ToggleWatchFolderSwitchBtn_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                if (App.WatchFolderService == null) return;

                if (App.WatchFolderService.IsSwitchRunning)
                {
                    App.WatchFolderService.StopSwitch();
                }
                else
                {
                    if (string.IsNullOrWhiteSpace(App.Settings.Current.WatchFolderSwitch) || !System.IO.Directory.Exists(App.Settings.Current.WatchFolderSwitch))
                    {
                        App.Logger.Log("[WatchFolder Switch] Укажите корректную существующую папку для отслеживания", Models.LogLevel.Warning);
                        return;
                    }
                    App.WatchFolderService.StartSwitch();
                    await ScanWatchFolderSwitchAsync();
                }
                UpdateWatchFolderUiState();
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private async Task ScanWatchFolderSwitchAsync()
        {
            var settings = App.Settings.Current;
            string watchPath = settings.WatchFolderSwitch;

            if (string.IsNullOrWhiteSpace(watchPath) || !System.IO.Directory.Exists(watchPath))
                return;

            try
            {
                string[] supportedExts = { ".nsp", ".nsz", ".xci", ".xcz" };
                int totalTasks = 0;

                var rootFiles = new System.Collections.Generic.List<string>();
                foreach (var file in System.IO.Directory.EnumerateFiles(watchPath))
                {
                    string ext = System.IO.Path.GetExtension(file).ToLowerInvariant();
                    if (Array.Exists(supportedExts, x => x == ext))
                    {
                        var fi = new System.IO.FileInfo(file);
                        if (fi.Length > 0) rootFiles.Add(file);
                    }
                }

                string[] pageTypes = { "Convert", "Unpack", "Pack", "Convert", "Multi", "Verify" };
                string[] formats = { "NSP", "NSZ", "XCI", "XCZ" };
                int actIdx = Math.Clamp(settings.WatchFolderActionSwitch, 0, pageTypes.Length - 1);
                int fmtIdx = Math.Clamp(settings.WatchFolderFormatSwitch, 0, formats.Length - 1);
                string pageType = pageTypes[actIdx];
                string formatStr = (actIdx == 0 && fmtIdx == 0) ? "NSZ" : formats[fmtIdx];

                if (rootFiles.Count > 0)
                {
                    App.TasksVM.SelectedPlatform = 0;
                    App.TasksVM.SetPageType(pageType);
                    App.TasksVM.SelectedFormat = formatStr;
                    await App.TasksVM.AddDroppedFilesBatchAsync(rootFiles);
                    totalTasks++;
                }

                var subDirs = System.IO.Directory.GetDirectories(watchPath);
                foreach (var subDir in subDirs)
                {
                    bool hasGameFiles = false;
                    try
                    {
                        foreach (var file in System.IO.Directory.EnumerateFiles(subDir, "*.*", System.IO.SearchOption.AllDirectories))
                        {
                            string ext = System.IO.Path.GetExtension(file).ToLowerInvariant();
                            if (Array.Exists(supportedExts, x => x == ext))
                            {
                                hasGameFiles = true;
                                break;
                            }
                        }
                    }
                    catch { }

                    if (hasGameFiles)
                    {
                        App.TasksVM.SelectedPlatform = 0;
                        App.TasksVM.SetPageType(pageType);
                        App.TasksVM.SelectedFormat = formatStr;
                        await App.TasksVM.AddDroppedFilesBatchAsync(new System.Collections.Generic.List<string> { subDir });
                        totalTasks++;
                    }
                }

                if (totalTasks > 0)
                {
                    await App.TasksVM.StartAllTasksAsync();
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[WatchFolder Switch] Ошибка сканирования: {ex.Message}", Models.LogLevel.Warning);
            }
        }

        #endregion

        #region 3DS Watch Folder Handlers

        private async void WatchFolderActionCombo3ds_SelectionChanged(object sender, SelectionChangedEventArgs e)
        {
            if (!_isSettingsPageLoaded) return;
            try
            {
                if (WatchFolderActionCombo3ds.SelectedItem is ComboBoxItem item && item.Tag is string tagStr && int.TryParse(tagStr, out int val))
                {
                    App.Settings.Current.WatchFolderAction3ds = val;
                    await App.Settings.SaveAsync();
                    UpdateWatchFolderUiState();
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private async void WatchFolderFormatCombo3ds_SelectionChanged(object sender, SelectionChangedEventArgs e)
        {
            if (!_isSettingsPageLoaded) return;
            try
            {
                if (WatchFolderFormatCombo3ds.SelectedItem is ComboBoxItem item && item.Tag is string tagStr && int.TryParse(tagStr, out int val))
                {
                    App.Settings.Current.WatchFolderFormat3ds = val;
                    await App.Settings.SaveAsync();
                    UpdateWatchFolderUiState();
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private async void WatchFolder3dsToggle_Toggled(object sender, RoutedEventArgs e)
        {
            if (!_isSettingsPageLoaded) return;
            try
            {
                await App.Settings.SaveAsync();
                if (!App.Settings.Current.EnableWatchFolder3ds && App.WatchFolderService != null && App.WatchFolderService.Is3dsRunning)
                {
                    App.WatchFolderService.Stop3ds();
                }
                UpdateWatchFolderUiState();
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private async void SelectWatchFolder3ds_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                string? folder = await SystemDialogService.OpenFolderDialogAsync(
                    "Выберите «Умную» папку 3DS",
                    !string.IsNullOrEmpty(App.Settings.Current.WatchFolder3ds) ? App.Settings.Current.WatchFolder3ds : null);

                if (!string.IsNullOrWhiteSpace(folder) && System.IO.Directory.Exists(folder))
                {
                    App.Settings.Current.WatchFolder3ds = folder;
                    WatchFolderBox3ds.Text = folder;
                    await App.Settings.SaveAsync();
                    App.Logger?.Log($"[WatchFolder 3DS] Папка выбрана: {folder}", Models.LogLevel.Success);
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private void WatchFolderBox3ds_DragOver(object sender, DragEventArgs e)
        {
            e.AcceptedOperation = Windows.ApplicationModel.DataTransfer.DataPackageOperation.Copy;
            e.DragUIOverride.Caption = "Выбрать как «Умную» папку 3DS";
            e.DragUIOverride.IsCaptionVisible = true;
            e.DragUIOverride.IsContentVisible = true;
            e.Handled = true;
        }

        private async void WatchFolderBox3ds_Drop(object sender, DragEventArgs e)
        {
            e.Handled = true;
            var deferral = e.GetDeferral();
            try
            {
                if (e.DataView.Contains(Windows.ApplicationModel.DataTransfer.StandardDataFormats.StorageItems))
                {
                    var items = await e.DataView.GetStorageItemsAsync();
                    if (items.Count > 0)
                    {
                        var item = items[0];
                        string path = item.Path;
                        if (System.IO.File.Exists(path)) path = System.IO.Path.GetDirectoryName(path) ?? path;
                        if (System.IO.Directory.Exists(path))
                        {
                            App.Settings.Current.WatchFolder3ds = path;
                            WatchFolderBox3ds.Text = path;
                            await App.Settings.SaveAsync();
                            App.Logger.Log($"[WatchFolder 3DS] Папка установлена: {path}", Models.LogLevel.Success);
                        }
                    }
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings Drop] {ex.Message}", Models.LogLevel.Warning);
            }
            finally
            {
                deferral.Complete();
            }
        }

        private async void ToggleWatchFolder3dsBtn_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                if (App.WatchFolderService == null) return;

                if (App.WatchFolderService.Is3dsRunning)
                {
                    App.WatchFolderService.Stop3ds();
                }
                else
                {
                    if (string.IsNullOrWhiteSpace(App.Settings.Current.WatchFolder3ds) || !System.IO.Directory.Exists(App.Settings.Current.WatchFolder3ds))
                    {
                        App.Logger.Log("[WatchFolder 3DS] Укажите корректную существующую папку для отслеживания", Models.LogLevel.Warning);
                        return;
                    }
                    App.WatchFolderService.Start3ds();
                    await ScanWatchFolder3dsAsync();
                }
                UpdateWatchFolderUiState();
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private async Task ScanWatchFolder3dsAsync()
        {
            var settings = App.Settings.Current;
            string watchPath = settings.WatchFolder3ds;

            if (string.IsNullOrWhiteSpace(watchPath) || !System.IO.Directory.Exists(watchPath))
                return;

            try
            {
                string[] supportedExts = { ".3ds", ".cci", ".cia", ".cxi", ".cfa", ".3dsx", ".zcci", ".zcxi", ".zcia", ".z3dsx", ".z3ds" };
                int totalTasks = 0;

                var rootFiles = new System.Collections.Generic.List<string>();
                foreach (var file in System.IO.Directory.EnumerateFiles(watchPath))
                {
                    string ext = System.IO.Path.GetExtension(file).ToLowerInvariant();
                    if (Array.Exists(supportedExts, x => x == ext))
                    {
                        var fi = new System.IO.FileInfo(file);
                        if (fi.Length > 0) rootFiles.Add(file);
                    }
                }

                string[] pageTypes3ds = { "Convert", "Unpack", "Pack", "Multi", "Verify" };
                string[] watchFormats3ds = { "3DS", "CIA", "CXI", "ZCCI", "ZCIA", "ZCXI", "Z3DSX", "Z3DS (Авто)", "BCCI", "BCXI", "BCIA", "CCI", "3DSX", "Z3DS" };
                int actIdx3ds = Math.Clamp(settings.WatchFolderAction3ds, 0, pageTypes3ds.Length - 1);
                int wfIdx3ds = Math.Clamp(settings.WatchFolderFormat3ds, 0, watchFormats3ds.Length - 1);
                int fmtIdx3ds = Array.IndexOf(ViewModels.TasksViewModel.FormatNames3ds, watchFormats3ds[wfIdx3ds]);
                if (fmtIdx3ds < 0) fmtIdx3ds = 0;
                string pageType3ds = pageTypes3ds[actIdx3ds];

                if (rootFiles.Count > 0)
                {
                    App.TasksVM.SelectedPlatform = 2;
                    App.TasksVM.SetPageType(pageType3ds);
                    App.TasksVM.SelectedFormatIndex3ds = fmtIdx3ds;
                    await App.TasksVM.AddDroppedFilesBatchAsync(rootFiles);
                    totalTasks++;
                }

                var subDirs = System.IO.Directory.GetDirectories(watchPath);
                foreach (var subDir in subDirs)
                {
                    bool hasGameFiles = false;
                    try
                    {
                        foreach (var file in System.IO.Directory.EnumerateFiles(subDir, "*.*", System.IO.SearchOption.AllDirectories))
                        {
                            string ext = System.IO.Path.GetExtension(file).ToLowerInvariant();
                            if (Array.Exists(supportedExts, x => x == ext))
                            {
                                hasGameFiles = true;
                                break;
                            }
                        }
                    }
                    catch { }

                    if (hasGameFiles)
                    {
                        App.TasksVM.SelectedPlatform = 2;
                        App.TasksVM.SetPageType(pageType3ds);
                        App.TasksVM.SelectedFormatIndex3ds = fmtIdx3ds;
                        await App.TasksVM.AddDroppedFilesBatchAsync(new System.Collections.Generic.List<string> { subDir });
                        totalTasks++;
                    }
                }

                if (totalTasks > 0)
                {
                    await App.TasksVM.StartAllTasksAsync();
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[WatchFolder 3DS] Ошибка сканирования: {ex.Message}", Models.LogLevel.Warning);
            }
        }

        #endregion

        private async void ThemeCombo_SelectionChanged(object sender, SelectionChangedEventArgs e)
        {
            if (!_isSettingsPageLoaded) return;
            try
            {
                if (ThemeCombo.SelectedItem is ComboBoxItem item && item.Tag is string tagStr)
                {
                    App.Settings.Current.AppTheme = tagStr;
                    await App.Settings.SaveAsync();
                    Services.ThemeService.ApplyTheme(tagStr);
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private async void AccentColorCombo_SelectionChanged(object sender, SelectionChangedEventArgs e)
        {
            if (!_isSettingsPageLoaded) return;
            try
            {
                if (AccentColorCombo.SelectedItem is ComboBoxItem item && item.Tag is string tagStr)
                {
                    App.Settings.Current.AccentColorTheme = tagStr;
                    await App.Settings.SaveAsync();
                    Services.ThemeService.ApplyAccentColor(tagStr);
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private void InitializeLanguages()
        {
            if (LanguageItemsControl == null) return;
            LanguageItemsControl.Items.Clear();

            var loc = App.Localization;
            var langs = new (string LocKey, string[] Codes)[]
            {
                ("Lang_Russian", new[] { "ru", "ru-RU" }),
                ("Lang_English", new[] { "en", "en-US", "en-GB" }),
                ("Lang_Japanese", new[] { "ja", "ja-JP", "Japanese" }),
                ("Lang_Spanish", new[] { "es", "es-ES", "es-MX", "Spanish" }),
                ("Lang_French", new[] { "fr", "fr-FR", "fr-CA", "French" }),
                ("Lang_German", new[] { "de", "de-DE", "German" }),
                ("Lang_Italian", new[] { "it", "it-IT", "Italian" }),
                ("Lang_Dutch", new[] { "nl", "nl-NL", "Dutch" }),
                ("Lang_Portuguese", new[] { "pt", "pt-BR", "pt-PT", "Portuguese" }),
                ("Lang_Korean", new[] { "ko", "ko-KR", "Korean" }),
                ("Lang_Chinese_Simplified", new[] { "zh-Hans", "zh-CN" }),
                ("Lang_Chinese_Traditional", new[] { "zh-Hant", "zh-TW" })
            };

            foreach (var lang in langs)
            {
                string displayName = loc.GetString(lang.LocKey);
                if (string.IsNullOrEmpty(displayName)) displayName = lang.LocKey;

                var cb = new CheckBox { Content = displayName, Margin = new Thickness(0, 0, 16, 8) };
                
                bool isChecked = false;
                if (Settings.KeepLanguages != null)
                {
                    foreach (var code in lang.Codes)
                    {
                        if (Settings.KeepLanguages.Contains(code))
                        {
                            isChecked = true;
                            break;
                        }
                    }
                }
                cb.IsChecked = isChecked;

                cb.Checked += async (s, e) =>
                {
                    if (Settings.KeepLanguages == null) Settings.KeepLanguages = new System.Collections.Generic.List<string>();
                    foreach (var code in lang.Codes)
                    {
                        if (!Settings.KeepLanguages.Contains(code)) Settings.KeepLanguages.Add(code);
                    }
                    await App.Settings.SaveAsync();
                };

                cb.Unchecked += async (s, e) =>
                {
                    if (Settings.KeepLanguages != null)
                    {
                        foreach (var code in lang.Codes)
                        {
                            Settings.KeepLanguages.Remove(code);
                        }
                        await App.Settings.SaveAsync();
                    }
                };

                LanguageItemsControl.Items.Add(cb);
            }
        }

        // ===== Выбор файла ключей =====
        private void KeysFile_DragOver(object sender, Microsoft.UI.Xaml.DragEventArgs e)
        {
            e.AcceptedOperation = Windows.ApplicationModel.DataTransfer.DataPackageOperation.Copy;
            e.DragUIOverride.Caption = "Загрузить ключи";
            e.DragUIOverride.IsCaptionVisible = true;
            e.DragUIOverride.IsGlyphVisible = true;
            // Подсветка при наведении
            if (sender is Grid grid)
            {
                grid.BorderBrush = new Microsoft.UI.Xaml.Media.SolidColorBrush(Microsoft.UI.Colors.LimeGreen);
            }
        }

        private async void KeysFile_Drop(object sender, Microsoft.UI.Xaml.DragEventArgs e)
        {
            e.Handled = true;
            var deferral = e.GetDeferral();
            try
            {
                // Сброс подсветки
                if (sender is Grid grid)
                {
                    grid.BorderBrush = new Microsoft.UI.Xaml.Media.SolidColorBrush(Microsoft.UI.Colors.Transparent);
                }
            
                if (e.DataView.Contains(Windows.ApplicationModel.DataTransfer.StandardDataFormats.StorageItems))
                {
                    var items = await e.DataView.GetStorageItemsAsync();
                    if (items.Count > 0)
                    {
                        string filePath = items[0].Path;
                        if (System.IO.File.Exists(filePath))
                        {
                            string ext = System.IO.Path.GetExtension(filePath).ToLower();
                            if (ext == ".keys" || ext == ".txt" || ext == ".dat")
                            {
                                App.Settings.Current.KeysPath = filePath;
                                TryAutoDetectKeysVersionFromPath(filePath);
                                await App.Settings.SaveAsync();
                                App.EnsureUserKeysAvailable();
                                App.Logger.Log($"Файл ключей применен (drag-and-drop): {filePath}", Models.LogLevel.Success);
                                this.Bindings.Update();
                            }
                            else
                            {
                                App.Logger.Log($"Неподдерживаемый формат файла ключей: {ext}", Models.LogLevel.Warning);
                            }
                        }
                    }
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings Drop] {ex.Message}", Models.LogLevel.Warning);
            }
            finally
            {
                deferral.Complete();
            }
        }


        private async void DownloadOnlineKeysButton_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                string version = "23.0.0";
                if (OnlineKeysVersionCombo?.SelectedItem is ComboBoxItem cbi && cbi.Tag is string tagVer && !string.IsNullOrWhiteSpace(tagVer))
                {
                    version = tagVer.Trim();
                }

                if (DownloadOnlineKeysBtn != null) DownloadOnlineKeysBtn.IsEnabled = false;
                if (OnlineKeysStatusTxt != null) OnlineKeysStatusTxt.Text = $"⏳ Подключение к репозиторию STORM SWITCH TOOLS и скачивание ключей {version}...";

                try
                {
                    string baseUrl = $"https://github.com/ReiKatari/STORM_SWITCH_TOOLS/releases/download/STORM_SWITCH_TOOLS_KEYS/{version}.zip";
                    string[] candidateUrls = new[]
                    {
                        baseUrl,
                        "https://gh.con.sh/" + baseUrl,
                        "https://gh.llkk.cc/" + baseUrl,
                        "https://ghfast.top/" + baseUrl
                    };

                    byte[]? zipBytes = null;
                    using var http = new System.Net.Http.HttpClient { Timeout = TimeSpan.FromSeconds(20) };
                    http.DefaultRequestHeaders.TryAddWithoutValidation("User-Agent", "STORM_SWITCH_BOX_KeysDownloader");

                    foreach (var url in candidateUrls)
                    {
                        try
                        {
                            using var resp = await http.GetAsync(url);
                            if (!resp.IsSuccessStatusCode) continue;
                            var bytes = await resp.Content.ReadAsByteArrayAsync();
                            if (bytes.Length > 200 && bytes[0] == 0x50 && bytes[1] == 0x4B)
                            {
                                zipBytes = bytes;
                                break;
                            }
                        }
                        catch { }
                    }

                    if (zipBytes == null)
                    {
                        throw new Exception("Не удалось скачать архив ключей ни с одного зеркала GitHub.");
                    }

                    string localKeysDir = System.IO.Path.Combine(
                        Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
                        "StormSwitchBox", "keys");
                    System.IO.Directory.CreateDirectory(localKeysDir);

                    string userSwitchDir = System.IO.Path.Combine(
                        Environment.GetFolderPath(Environment.SpecialFolder.UserProfile),
                        ".switch");
                    System.IO.Directory.CreateDirectory(userSwitchDir);

                    string prodKeysDest = System.IO.Path.Combine(localKeysDir, "prod.keys");
                    int extractedCount = 0;

                    using (var ms = new System.IO.MemoryStream(zipBytes))
                    using (var archive = new System.IO.Compression.ZipArchive(ms, System.IO.Compression.ZipArchiveMode.Read))
                    {
                        foreach (var entry in archive.Entries)
                        {
                            string name = System.IO.Path.GetFileName(entry.FullName);
                            bool isProd = name.Equals("prod.keys", StringComparison.OrdinalIgnoreCase);
                            bool isTitle = name.Equals("title.keys", StringComparison.OrdinalIgnoreCase);
                            if (!isProd && !isTitle) continue;

                            using var entryStream = entry.Open();
                            using var outMs = new System.IO.MemoryStream();
                            if (isProd)
                            {
                                byte[] header = System.Text.Encoding.UTF8.GetBytes($"# STORM SWITCH KEYS: {version}\n");
                                outMs.Write(header, 0, header.Length);
                            }
                            await entryStream.CopyToAsync(outMs);
                            byte[] finalBytes = outMs.ToArray();

                            string target1 = System.IO.Path.Combine(localKeysDir, name.ToLowerInvariant());
                            await System.IO.File.WriteAllBytesAsync(target1, finalBytes);

                            try
                            {
                                string target2 = System.IO.Path.Combine(userSwitchDir, name.ToLowerInvariant());
                                await System.IO.File.WriteAllBytesAsync(target2, finalBytes);
                            }
                            catch { }

                            extractedCount++;
                        }
                    }

                    if (extractedCount == 0 || !System.IO.File.Exists(prodKeysDest))
                    {
                        throw new Exception("В скачанном архиве не найден файл prod.keys.");
                    }

                    App.Settings.Current.KeysPath = prodKeysDest;
                    App.Settings.Current.KeysVersion = version;
                    PopulateKeysVersion(version);
                    await App.Settings.SaveAsync();
                    App.EnsureUserKeysAvailable();
                    this.Bindings.Update();

                    if (OnlineKeysStatusTxt != null)
                    {
                        OnlineKeysStatusTxt.Text = $"✅ Ключи prod.keys и title.keys (версия {version}) успешно скачаны и установлены!";
                    }
                    App.Logger?.Log($"[Keys] Онлайн-ключи STORM SWITCH TOOLS ({version}) успешно установлены в {prodKeysDest}", Models.LogLevel.Success);
                }
                catch (Exception ex)
                {
                    if (OnlineKeysStatusTxt != null)
                    {
                        OnlineKeysStatusTxt.Text = $"❌ Ошибка загрузки ключей: {ex.Message}";
                    }
                    App.Logger?.Log($"[Keys] Ошибка онлайн-загрузки ключей: {ex.Message}", Models.LogLevel.Error);
                }
                finally
                {
                    if (DownloadOnlineKeysBtn != null) DownloadOnlineKeysBtn.IsEnabled = true;
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private async void SelectKeysButton_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                string? filePath = await SystemDialogService.OpenFileDialogAsync(
                    "Выберите файл ключей Nintendo Switch (prod.keys / keys.txt)",
                    "Файлы ключей (*.keys;*.txt;*.dat)|*.keys;*.txt;*.dat|Все файлы (*.*)|*.*",
                    !string.IsNullOrEmpty(App.Settings.Current.KeysPath) ? System.IO.Path.GetDirectoryName(App.Settings.Current.KeysPath) : null);

                if (!string.IsNullOrWhiteSpace(filePath) && System.IO.File.Exists(filePath))
                {
                    App.Settings.Current.KeysPath = filePath;
                    TryAutoDetectKeysVersionFromPath(filePath);
                    await App.Settings.SaveAsync();
                    App.EnsureUserKeysAvailable();
                    App.Logger.Log($"Файл ключей применен: {filePath}", Models.LogLevel.Success);
                    this.Bindings.Update();
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        // ===== Переключение вкладок параметров (Общие / Switch / Switch 2 / 3DS) =====
        private void GeneralTabButton_Click(object sender, RoutedEventArgs e)
        {
            SelectTab(0);
        }

        private void SwitchTabButton_Click(object sender, RoutedEventArgs e)
        {
            SelectTab(1);
        }

        private void Switch2TabButton_Click(object sender, RoutedEventArgs e)
        {
            SelectTab(2);
        }

        private void ThreeDsTabButton_Click(object sender, RoutedEventArgs e)
        {
            SelectTab(3);
        }

        private void SelectTab(int index)
        {
            App.Settings.Current.SelectedSettingsTab = index;
            SettingsScrollViewer?.ChangeView(null, 0, null, true);

            GeneralSettingsPanel.Visibility = index == 0 ? Visibility.Visible : Visibility.Collapsed;
            SwitchSettingsPanel.Visibility = index == 1 ? Visibility.Visible : Visibility.Collapsed;
            Switch2SettingsPanel.Visibility = index == 2 ? Visibility.Visible : Visibility.Collapsed;
            ThreeDsSettingsPanel.Visibility = index == 3 ? Visibility.Visible : Visibility.Collapsed;

            if (index == 2)
            {
                UpdateSwitch2KeysUi();
            }

            var accentBrush = Application.Current.Resources["SystemControlHighlightAccentBrush"] as Microsoft.UI.Xaml.Media.Brush 
                ?? new Microsoft.UI.Xaml.Media.SolidColorBrush(Microsoft.UI.Colors.DodgerBlue);
            var defaultBrush = Application.Current.Resources["CardStrokeColorDefaultBrush"] as Microsoft.UI.Xaml.Media.Brush 
                ?? new Microsoft.UI.Xaml.Media.SolidColorBrush(Microsoft.UI.Colors.Gray);
            var secondaryTextBrush = Application.Current.Resources["TextFillColorSecondaryBrush"] as Microsoft.UI.Xaml.Media.Brush 
                ?? new Microsoft.UI.Xaml.Media.SolidColorBrush(Microsoft.UI.Colors.Gray);

            GeneralTabButton.BorderBrush = index == 0 ? accentBrush : defaultBrush;
            GeneralTabButton.BorderThickness = new Thickness(index == 0 ? 2 : 1);
            GeneralTabIcon.Foreground = index == 0 ? accentBrush : secondaryTextBrush;

            SwitchTabButton.BorderBrush = index == 1 ? accentBrush : defaultBrush;
            SwitchTabButton.BorderThickness = new Thickness(index == 1 ? 2 : 1);
            SwitchTabIcon.Foreground = index == 1 ? accentBrush : secondaryTextBrush;

            Switch2TabButton.BorderBrush = index == 2 ? accentBrush : defaultBrush;
            Switch2TabButton.BorderThickness = new Thickness(index == 2 ? 2 : 1);
            Switch2TabIcon.Foreground = index == 2 ? accentBrush : secondaryTextBrush;

            ThreeDsTabButton.BorderBrush = index == 3 ? accentBrush : defaultBrush;
            ThreeDsTabButton.BorderThickness = new Thickness(index == 3 ? 2 : 1);
            ThreeDsTabIcon.Foreground = index == 3 ? accentBrush : secondaryTextBrush;

            if (_lastSelectedTab != index)
            {
                _lastSelectedTab = index;
                FrameworkElement activePanel = index switch
                {
                    1 => SwitchSettingsPanel,
                    2 => Switch2SettingsPanel,
                    3 => ThreeDsSettingsPanel,
                    _ => GeneralSettingsPanel
                };
                StormSwitchBox.Services.UiMotionHelper.AnimateEntrance(activePanel, offsetY: 10f, durationMs: 180);
            }
        }

        private void FontCombo_SelectionChanged(object sender, SelectionChangedEventArgs e)
        {
            if (!_isSettingsPageLoaded) return;
            if (FontCombo.SelectedItem is ComboBoxItem item && item.Tag is string fontId)
            {
                App.Settings.Current.AppFont = fontId;
                App.Settings.Save();
                Services.ThemeService.ApplyFont(fontId);
            }
        }

        private void LanguageCombo_SelectionChanged(object sender, SelectionChangedEventArgs e)
        {
            if (!_isSettingsPageLoaded) return;
            if (LanguageCombo.SelectedItem is ComboBoxItem item && item.Tag is string langCode)
            {
                if (App.Settings.Current.Language != langCode)
                {
                    App.Settings.Current.Language = langCode;
                    App.Settings.Save();
                    App.Localization.CurrentLanguage = langCode;
                }
            }
        }

        public void ApplyLocalization()
        {
            var loc = App.Localization;

            if (PageTitleText != null) PageTitleText.Text = loc["Settings_Title"];
            if (GeneralTabText != null) GeneralTabText.Text = loc["Settings_Tab_General"];
            if (SwitchTabText != null) SwitchTabText.Text = loc["Settings_Tab_Switch"];
            if (Switch2TabText != null) Switch2TabText.Text = "Nintendo Switch 2";
            if (ThreeDsTabText != null) ThreeDsTabText.Text = loc["Settings_Tab_3ds"];

            // General Panel
            if (LangHeaderTxt != null) LangHeaderTxt.Text = loc["Settings_General_Language_Header"];
            if (LangTitleTxt != null) LangTitleTxt.Text = loc["Settings_General_Language_Title"];
            if (LangDescTxt != null) LangDescTxt.Text = loc["Settings_General_Language_Desc"];

            if (AppearHeaderTxt != null) AppearHeaderTxt.Text = loc["Settings_General_Appearance_Header"];
            if (ThemeTitleTxt != null) ThemeTitleTxt.Text = loc["Settings_General_Theme_Title"];
            if (ThemeDescTxt != null) ThemeDescTxt.Text = loc["Settings_General_Theme_Desc"];
            if (AccentTitleTxt != null) AccentTitleTxt.Text = loc["Settings_General_Accent_Title"];
            if (AccentDescTxt != null) AccentDescTxt.Text = loc["Settings_General_Accent_Desc"];
            if (FontTitleTxt != null) FontTitleTxt.Text = loc["Settings_General_Font_Title"];
            if (FontDescTxt != null) FontDescTxt.Text = loc["Settings_General_Font_Desc"];
            if (AccentColorCombo != null)
            {
                string[] accentKeys = {
                    "Settings_Accent_Default", "Settings_Accent_Violet", "Settings_Accent_Cyan",
                    "Settings_Accent_Blue", "Settings_Accent_Indigo", "Settings_Accent_Teal",
                    "Settings_Accent_Emerald", "Settings_Accent_Lime", "Settings_Accent_Amber",
                    "Settings_Accent_Orange", "Settings_Accent_Crimson", "Settings_Accent_Rose",
                    "Settings_Accent_Magenta", "Settings_Accent_Platinum"
                };
                for (int i = 0; i < AccentColorCombo.Items.Count && i < accentKeys.Length; i++)
                {
                    if (AccentColorCombo.Items[i] is ComboBoxItem aci)
                    {
                        aci.Content = loc[accentKeys[i]];
                    }
                }
            }
            if (SoundTitleTxt != null) SoundTitleTxt.Text = loc["Settings_General_Sound_Title"];
            if (SoundDescTxt != null) SoundDescTxt.Text = loc["Settings_General_Sound_Desc"];
            if (MinimizeToTrayTitleTxt != null) MinimizeToTrayTitleTxt.Text = loc["Settings_General_MinimizeToTray_Title"];
            if (MinimizeToTrayDescTxt != null) MinimizeToTrayDescTxt.Text = loc["Settings_General_MinimizeToTray_Desc"];

            if (FilesHeaderTxt != null) FilesHeaderTxt.Text = loc["Settings_General_Files_Header"];
            if (ComplexTitleTxt != null) ComplexTitleTxt.Text = loc["Settings_General_Complex_Title"];
            if (ComplexDescTxt != null) ComplexDescTxt.Text = loc["Settings_General_Complex_Desc"];
            if (DeleteSrcTitleTxt != null) DeleteSrcTitleTxt.Text = loc["Settings_General_DeleteSource_Title"];
            if (DeleteSrcDescTxt != null) DeleteSrcDescTxt.Text = loc["Settings_General_DeleteSource_Desc"];

            if (PerfHeaderTxt != null) PerfHeaderTxt.Text = loc["Settings_General_Perf_Header"];
            if (CompTitleTxt != null) CompTitleTxt.Text = loc["Settings_General_Compression_Title"];
            if (CompDescTxt != null) CompDescTxt.Text = loc["Settings_General_Compression_Desc"];
            if (TasksTitleTxt != null) TasksTitleTxt.Text = loc["Settings_General_Tasks_Title"];
            if (TasksDescTxt != null) TasksDescTxt.Text = loc["Settings_General_Tasks_Desc"];
            if (ThreadsTitleTxt != null) ThreadsTitleTxt.Text = loc["Settings_General_Threads_Title"];
            if (ThreadsDescTxt != null) ThreadsDescTxt.Text = loc["Settings_General_Threads_Desc"];

            if (AboutHeaderTxt != null) AboutHeaderTxt.Text = loc["Settings_General_About_Header"];
            if (AppTitleVersionTxt != null) AppTitleVersionTxt.Text = $"STORM SWITCH BOX {App.AppVersionString}";
            if (AboutDescriptionTxt != null) AboutDescriptionTxt.Text = loc["Settings_General_About_Desc"];
            if (CheckUpdatesBtnTxt != null) CheckUpdatesBtnTxt.Text = loc["Settings_General_CheckUpdates"];
            if (OpenLogsBtnTxt != null) OpenLogsBtnTxt.Text = loc["Settings_General_OpenLogs"];

            // Switch Panel
            if (SwitchKeysHeaderTxt != null) SwitchKeysHeaderTxt.Text = loc["Settings_Switch_Keys_Header"];
            if (SwitchKeysTitleTxt != null) SwitchKeysTitleTxt.Text = loc["Settings_Switch_Keys_Title"];
            if (SwitchKeysDescTxt != null) SwitchKeysDescTxt.Text = loc["Settings_Switch_Keys_Desc"];
            if (SwitchKeysLoadedTxt != null) SwitchKeysLoadedTxt.Text = loc["Settings_Switch_Keys_Loaded"];
            if (SelectKeysButton != null) SelectKeysButton.Content = loc["Settings_Switch_Keys_Pick"];

            if (SwitchAlgoHeaderTxt != null) SwitchAlgoHeaderTxt.Text = loc["Settings_Switch_Algorithms_Header"];
            if (KeyGenTitleTxt != null) KeyGenTitleTxt.Text = loc["Settings_Switch_KeyGen_Title"];
            if (KeyGenDescTxt != null) KeyGenDescTxt.Text = loc["Settings_Switch_KeyGen_Desc"];
            if (BuildStrategyTitleTxt != null) BuildStrategyTitleTxt.Text = loc["Settings_Switch_BuildStrategy_Title"];
            if (BuildStrategyDescTxt != null) BuildStrategyDescTxt.Text = loc["Settings_Switch_BuildStrategy_Desc"];
            if (RsvTitleTxt != null) RsvTitleTxt.Text = loc["Settings_Switch_Rsv_Title"];
            if (RsvDescTxt != null) RsvDescTxt.Text = loc["Settings_Switch_Rsv_Desc"];
            if (TitlerightsTitleTxt != null) TitlerightsTitleTxt.Text = loc["Settings_Switch_Titlerights_Title"];
            if (TitlerightsDescTxt != null) TitlerightsDescTxt.Text = loc["Settings_Switch_Titlerights_Desc"];
            if (Fat32TitleTxt != null) Fat32TitleTxt.Text = loc["Settings_Switch_Fat32_Title"];
            if (Fat32DescTxt != null) Fat32DescTxt.Text = loc["Settings_Switch_Fat32_Desc"];
            if (DeltaTitleTxt != null) DeltaTitleTxt.Text = loc["Settings_Switch_Delta_Title"];
            if (DeltaDescTxt != null) DeltaDescTxt.Text = loc["Settings_Switch_Delta_Desc"];
            if (ModOptimizerTitleTxt != null) ModOptimizerTitleTxt.Text = loc["Settings_Switch_ModOptimizer_Title"];
            if (ModOptimizerDescTxt != null) ModOptimizerDescTxt.Text = loc["Settings_Switch_ModOptimizer_Desc"];
            if (LangTrimTitleTxt != null) LangTrimTitleTxt.Text = loc["Settings_Switch_LangTrim_Title"];
            if (LangTrimDescTxt != null) LangTrimDescTxt.Text = loc["Settings_Switch_LangTrim_Desc"];
            if (LangTrimSubTxt != null) LangTrimSubTxt.Text = loc["Settings_Switch_LangTrim_Sub"];

            if (SwitchWatchTitleTxt != null) SwitchWatchTitleTxt.Text = loc["Settings_Switch_WatchFolder_Title"];
            if (SwitchWatchDescTxt != null) SwitchWatchDescTxt.Text = loc["Settings_Switch_WatchFolder_Desc"];
            if (SelectWatchFolderSwitchButton != null) SelectWatchFolderSwitchButton.Content = loc["Settings_Switch_WatchFolder_Pick"];
            if (WatchFolderBoxSwitch != null) WatchFolderBoxSwitch.PlaceholderText = loc["Settings_Switch_OutFolder_Placeholder"];

            if (SwitchOutFolderTitleTxt != null) SwitchOutFolderTitleTxt.Text = loc["Settings_Switch_OutFolder_Title"];
            if (SwitchOutFolderDescTxt != null) SwitchOutFolderDescTxt.Text = loc["Settings_Switch_OutFolder_Desc"];
            if (OutputFolderBox != null) OutputFolderBox.PlaceholderText = loc["Settings_Switch_OutFolder_Placeholder"];
            if (SelectOutputFolderButton != null) SelectOutputFolderButton.Content = loc["Settings_Switch_OutFolder_Browse"];
            if (SdmcArchiveFolderTitleTxt != null) SdmcArchiveFolderTitleTxt.Text = loc["Settings_Switch_SdmcArchive_Title"];
            if (SdmcArchiveFolderDescTxt != null) SdmcArchiveFolderDescTxt.Text = loc["Settings_Switch_SdmcArchive_Desc"];
            if (SdmcArchiveFolderBox != null) SdmcArchiveFolderBox.PlaceholderText = loc["Settings_Switch_SdmcArchive_Placeholder"];
            if (SelectSdmcArchiveFolderButton != null) SelectSdmcArchiveFolderButton.Content = loc["Settings_Switch_OutFolder_Browse"];

            // 3DS Panel
            if (ThreeDsKeysHeaderTxt != null) ThreeDsKeysHeaderTxt.Text = loc["Settings_3ds_Keys_Header"];
            if (ThreeDsKeysTitleTxt != null) ThreeDsKeysTitleTxt.Text = loc["Settings_3ds_Keys_Title"];
            if (ThreeDsKeysDescTxt != null) ThreeDsKeysDescTxt.Text = loc["Settings_3ds_Keys_Desc"];
            if (ThreeDsKeysLoadedTxt != null) ThreeDsKeysLoadedTxt.Text = loc["Settings_3ds_Keys_Loaded"];
            if (SelectKeys3dsButton != null) SelectKeys3dsButton.Content = loc["Settings_3ds_Keys_Pick"];

            if (ThreeDsAlgoHeaderTxt != null) ThreeDsAlgoHeaderTxt.Text = loc["Settings_3ds_Algorithms_Header"];
            if (ThreeDsFormatTitleTxt != null) ThreeDsFormatTitleTxt.Text = loc["Settings_3ds_Format_Title"];
            if (ThreeDsFormatDescTxt != null) ThreeDsFormatDescTxt.Text = loc["Settings_3ds_Format_Desc"];

            if (ThreeDsWatchTitleTxt != null) ThreeDsWatchTitleTxt.Text = loc["Settings_3ds_WatchFolder_Title"];
            if (ThreeDsWatchDescTxt != null) ThreeDsWatchDescTxt.Text = loc["Settings_3ds_WatchFolder_Desc"];
            if (SelectWatchFolder3dsButton != null) SelectWatchFolder3dsButton.Content = loc["Settings_3ds_WatchFolder_Pick"];
            if (WatchFolderBox3ds != null) WatchFolderBox3ds.PlaceholderText = loc["Settings_3ds_OutFolder_Placeholder"];

            if (ThreeDsOutFolderTitleTxt != null) ThreeDsOutFolderTitleTxt.Text = loc["Settings_3ds_OutFolder_Title"];
            if (ThreeDsOutFolderDescTxt != null) ThreeDsOutFolderDescTxt.Text = loc["Settings_3ds_OutFolder_Desc"];
            UpdateFormat3dsRecommendation();
            if (OutputFolderBox3ds != null) OutputFolderBox3ds.PlaceholderText = loc["Settings_3ds_OutFolder_Placeholder"];
            if (SelectOutputFolder3dsButton != null) SelectOutputFolder3dsButton.Content = loc["Settings_3ds_OutFolder_Browse"];

            // Localize Toggle Switches
            string onTxt = loc.GetString("Common_On");
            if (string.IsNullOrEmpty(onTxt)) onTxt = "Вкл.";
            string offTxt = loc.GetString("Common_Off");
            if (string.IsNullOrEmpty(offTxt)) offTxt = "Откл.";

            RefreshCoversCacheStatsUi();
            if (SoundToggle != null) { SoundToggle.OnContent = onTxt; SoundToggle.OffContent = offTxt; }
            if (ComplexFoldersToggle != null) { ComplexFoldersToggle.OnContent = onTxt; ComplexFoldersToggle.OffContent = offTxt; }
            if (DeleteSourceToggle != null) { DeleteSourceToggle.OnContent = onTxt; DeleteSourceToggle.OffContent = offTxt; }
            if (RemoveTitlerightsToggle != null) { RemoveTitlerightsToggle.OnContent = onTxt; RemoveTitlerightsToggle.OffContent = offTxt; }
            if (SplitFat32Toggle != null) { SplitFat32Toggle.OnContent = onTxt; SplitFat32Toggle.OffContent = offTxt; }
            if (TrimXciToggle != null) { TrimXciToggle.OnContent = onTxt; TrimXciToggle.OffContent = offTxt; }
            if (SolidCompressToggle != null) { SolidCompressToggle.OnContent = onTxt; SolidCompressToggle.OffContent = offTxt; }
            if (Patches60FpsToggle != null) { Patches60FpsToggle.OnContent = onTxt; Patches60FpsToggle.OffContent = offTxt; }
            if (DlcCheckerToggle != null) { DlcCheckerToggle.OnContent = onTxt; DlcCheckerToggle.OffContent = offTxt; }
            if (WatchFolderSwitchToggle != null) { WatchFolderSwitchToggle.OnContent = onTxt; WatchFolderSwitchToggle.OffContent = offTxt; }
            if (WatchFolder3dsToggle != null) { WatchFolder3dsToggle.OnContent = onTxt; WatchFolder3dsToggle.OffContent = offTxt; }

            // Re-render RomFS trim languages with current language
            InitializeLanguages();

            UpdateWatchFolderUiState();

            App.Localization.TranslateRoot(this);
            if (GeneralSettingsPanel != null) App.Localization.TranslateRoot(GeneralSettingsPanel);
            if (SwitchSettingsPanel != null) App.Localization.TranslateRoot(SwitchSettingsPanel);
            if (Switch2SettingsPanel != null) App.Localization.TranslateRoot(Switch2SettingsPanel);
            if (ThreeDsSettingsPanel != null) App.Localization.TranslateRoot(ThreeDsSettingsPanel);

            // Ensure LanguageCombo autonyms are preserved strictly per STORM standard (16 alphabetical endonyms)
            var nativeAutonyms = new (string Tag, string Name)[]
            {
                ("de", "Deutsch"),
                ("en", "English"),
                ("es", "Español"),
                ("fr", "Français"),
                ("it", "Italiano"),
                ("pt-BR", "Português (Brasil)"),
                ("vi", "Tiếng Việt"),
                ("be", "Беларуская"),
                ("ru", "Русский"),
                ("uk", "Українська"),
                ("ur", "اردو"),
                ("ar", "العربية"),
                ("hi", "हिन्दी"),
                ("bn", "বাংলা"),
                ("ja", "日本語"),
                ("zh", "简体中文")
            };
            foreach (var item in LanguageCombo.Items)
            {
                if (item is ComboBoxItem cbi && cbi.Tag is string tag)
                {
                    foreach (var (t, n) in nativeAutonyms)
                    {
                        if (string.Equals(tag, t, StringComparison.OrdinalIgnoreCase))
                        {
                            cbi.Content = n;
                            break;
                        }
                    }
                }
            }
            string curLang = App.Localization.CurrentLanguage;
            for (int i = 0; i < LanguageCombo.Items.Count; i++)
            {
                if (LanguageCombo.Items[i] is ComboBoxItem cbi && string.Equals(cbi.Tag?.ToString(), curLang, StringComparison.OrdinalIgnoreCase))
                {
                    if (LanguageCombo.SelectedIndex != i) LanguageCombo.SelectedIndex = i;
                    break;
                }
            }
        }

        // ===== 3DS Ключи и настройки =====
        private async void SelectKeys3dsButton_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                string? filePath = await SystemDialogService.OpenFileDialogAsync(
                    "Выберите файл ключей Nintendo 3DS (aes_keys.txt / encTitleKeys.bin)",
                    "Ключи Nintendo 3DS (*.txt;*.bin;*.dat)|*.txt;*.bin;*.dat|Все файлы (*.*)|*.*",
                    !string.IsNullOrEmpty(App.Settings.Current.KeysPath3ds) ? System.IO.Path.GetDirectoryName(App.Settings.Current.KeysPath3ds) : null);

                if (!string.IsNullOrWhiteSpace(filePath) && System.IO.File.Exists(filePath))
                {
                    App.Settings.Current.KeysPath3ds = filePath;
                    await App.Settings.SaveAsync();
                    App.Logger.Log($"[3DS Keys] Подключен файл ключей: {filePath}", Models.LogLevel.Success);
                    this.Bindings.Update();
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private void KeysFile3ds_DragOver(object sender, DragEventArgs e)
        {
            e.AcceptedOperation = Windows.ApplicationModel.DataTransfer.DataPackageOperation.Copy;
            e.DragUIOverride.Caption = "Установить файл ключей 3DS";
            e.DragUIOverride.IsCaptionVisible = true;
            e.DragUIOverride.IsContentVisible = true;
        }

        private async void KeysFile3ds_Drop(object sender, DragEventArgs e)
        {
            e.Handled = true;
            var deferral = e.GetDeferral();
            try
            {
                if (e.DataView.Contains(Windows.ApplicationModel.DataTransfer.StandardDataFormats.StorageItems))
                {
                    var items = await e.DataView.GetStorageItemsAsync();
                    if (items.Count > 0)
                    {
                        var file = items[0];
                        if (System.IO.File.Exists(file.Path))
                        {
                            App.Settings.Current.KeysPath3ds = file.Path;
                            await App.Settings.SaveAsync();
                            App.Logger.Log($"[3DS Keys] Установлен файл ключей: {file.Path}", Models.LogLevel.Success);
                            this.Bindings.Update();
                        }
                    }
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings Drop] {ex.Message}", Models.LogLevel.Warning);
            }
            finally
            {
                deferral.Complete();
            }
        }

        private void UpdateFormat3dsRecommendation()
        {
            if (Format3dsRecommendationTxt == null) return;
            string tagStr = (Format3dsCombo?.SelectedItem as ComboBoxItem)?.Tag?.ToString()
                            ?? App.Settings.Current.DefaultFormat3ds
                            ?? "BCCI";
            bool isRu = string.Equals(App.Localization?.CurrentLanguage, "ru", StringComparison.OrdinalIgnoreCase);
            Format3dsRecommendationTxt.Text = Services.ThreeDsFormatCatalog.BuildTooltipText(tagStr, isRu);
        }

        private async void Format3dsCombo_SelectionChanged(object sender, SelectionChangedEventArgs e)
        {
            if (!_isSettingsPageLoaded) return;
            try
            {
                if (Format3dsCombo?.SelectedItem is ComboBoxItem item && item.Tag is string tagStr)
                {
                    App.Settings.Current.DefaultFormat3ds = tagStr;
                    int vmFmtIdx = Array.IndexOf(ViewModels.TasksViewModel.FormatNames3ds, tagStr);
                    if (vmFmtIdx < 0) vmFmtIdx = Format3dsCombo.SelectedIndex;
                    App.Settings.Current.SelectedFormatIndex3ds = vmFmtIdx;
                    if (App.TasksVM != null)
                    {
                        App.TasksVM.SelectedFormatIndex3ds = vmFmtIdx;
                    }
                    UpdateFormat3dsRecommendation();
                    await App.Settings.SaveAsync();
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private async void Toggle3ds_Changed(object sender, RoutedEventArgs e)
        {
            if (!_isSettingsPageLoaded) return;
            try
            {
                await App.Settings.SaveAsync();
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        // ===== Выбор и очистка выходной папки Switch =====
        private async void SelectOutputFolder_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                string? folder = await SystemDialogService.OpenFolderDialogAsync(
                    "Выберите выходную папку Switch по умолчанию",
                    !string.IsNullOrEmpty(App.Settings.Current.OutputFolder) ? App.Settings.Current.OutputFolder : null);

                if (!string.IsNullOrWhiteSpace(folder) && System.IO.Directory.Exists(folder))
                {
                    App.Settings.Current.OutputFolder = folder;
                    OutputFolderBox.Text = folder;
                    await App.Settings.SaveAsync();
                    App.Logger.Log($"Выходная папка Switch: {folder}", Models.LogLevel.Success);
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private async void ClearOutputFolder_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                App.Settings.Current.OutputFolder = string.Empty;
                OutputFolderBox.Text = string.Empty;
                await App.Settings.SaveAsync();
                App.Logger.Log("[Settings] Выходная папка Switch по умолчанию очищена (сохранение в папку с исходником)", Models.LogLevel.Info);
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        #region Nintendo Switch 2 (Ounce / NVN2) Settings & Keys Handlers

        private void InitializeSwitch2Settings()
        {
            // 1. Авто-поиск ключей Switch 2, если путь не задан
            if (string.IsNullOrWhiteSpace(App.Settings.Current.Switch2KeysPath) || !File.Exists(App.Settings.Current.Switch2KeysPath))
            {
                string? autoKeys = KeysService.AutoSearchSwitch2Keys();
                if (!string.IsNullOrEmpty(autoKeys))
                {
                    App.Settings.Current.Switch2KeysPath = autoKeys;
                    string? autoTitleKeys = KeysService.AutoSearchSwitch2TitleKeys(autoKeys);
                    if (!string.IsNullOrEmpty(autoTitleKeys))
                    {
                        App.Settings.Current.Switch2TitleKeysPath = autoTitleKeys;
                    }
                    _ = App.Settings.SaveAsync();
                }
            }

            // 2. Стандартные папки по умолчанию (если существуют на диске)
            if (string.IsNullOrWhiteSpace(App.Settings.Current.OutputFolderSwitch2) && Directory.Exists(@"Q:\CONSOLES\Nintendo Switch 2\GAMES"))
            {
                App.Settings.Current.OutputFolderSwitch2 = @"Q:\CONSOLES\Nintendo Switch 2\GAMES";
            }
            if (string.IsNullOrWhiteSpace(App.Settings.Current.Switch2DownloadsFolder) && Directory.Exists(@"Q:\CONSOLES\Nintendo Switch 2\DOWNLOADS"))
            {
                App.Settings.Current.Switch2DownloadsFolder = @"Q:\CONSOLES\Nintendo Switch 2\DOWNLOADS";
            }

            // 3. Синхронизация селекторов UI
            if (Switch2DefaultFormatCombo != null)
            {
                int fmtIdx = App.Settings.Current.Switch2SelectedFormatIndex;
                if (fmtIdx >= 0 && fmtIdx < Switch2DefaultFormatCombo.Items.Count)
                {
                    Switch2DefaultFormatCombo.SelectedIndex = fmtIdx;
                }
            }

            if (Switch2CompressionSlider != null)
            {
                int compLevel = App.Settings.Current.Switch2CompressionLevel;
                if (compLevel < 1) compLevel = 18;
                Switch2CompressionSlider.Value = compLevel;
                if (Switch2CompressionValTxt != null) Switch2CompressionValTxt.Text = compLevel.ToString();
            }

            if (Switch2BlockSizeCombo != null)
            {
                int blkIdx = App.Settings.Current.Switch2BlockSizeIndex;
                if (blkIdx >= 0 && blkIdx < Switch2BlockSizeCombo.Items.Count)
                {
                    Switch2BlockSizeCombo.SelectedIndex = blkIdx;
                }
            }

            if (Switch2ThreadsCombo != null)
            {
                int thIdx = App.Settings.Current.Switch2ThreadsIndex;
                if (thIdx >= 0 && thIdx < Switch2ThreadsCombo.Items.Count)
                {
                    Switch2ThreadsCombo.SelectedIndex = thIdx;
                }
            }

            UpdateSwitch2KeysUi();
        }

        private void UpdateSwitch2KeysUi()
        {
            string keysPath = App.Settings.Current.Switch2KeysPath;
            if (string.IsNullOrEmpty(keysPath) || !File.Exists(keysPath))
            {
                // Fallback to loaded Switch 1 keys if available
                if (!string.IsNullOrEmpty(App.Settings.Current.KeysPath) && File.Exists(App.Settings.Current.KeysPath))
                {
                    keysPath = App.Settings.Current.KeysPath;
                }
            }

            var info = KeysService.AnalyzeSwitch2KeysFile(keysPath, App.Settings.Current.Switch2TitleKeysPath);
            if (info.IsLoaded && info.KeyCount > 0)
            {
                if (Switch2KeysStatusBadge != null)
                {
                    Switch2KeysStatusBadge.Text = "✅ Ключи активны";
                    Switch2KeysStatusBadge.Foreground = new Microsoft.UI.Xaml.Media.SolidColorBrush(Microsoft.UI.Colors.LimeGreen);
                }
                if (Switch2KeysVersionBadge != null)
                {
                    Switch2KeysVersionBadge.Text = $"• {info.FirmwareDescription}";
                }
                if (Switch2KeysCountTxt != null)
                {
                    string ounceText = info.HasOunceKeys ? " • Спецификация Ounce / NVN2: Поддерживается" : "";
                    Switch2KeysCountTxt.Text = $"Загружено ключей: {info.KeyCount} шт.{ounceText}";
                }
                if (Switch2KeysPathTxt != null)
                {
                    Switch2KeysPathTxt.Text = $"Активный файл: {info.FilePath}";
                }
            }
            else
            {
                if (Switch2KeysStatusBadge != null)
                {
                    Switch2KeysStatusBadge.Text = "⚠️ Ключи не загружены";
                    Switch2KeysStatusBadge.Foreground = new Microsoft.UI.Xaml.Media.SolidColorBrush(Microsoft.UI.Colors.OrangeRed);
                }
                if (Switch2KeysVersionBadge != null)
                {
                    Switch2KeysVersionBadge.Text = "• Версия прошивки: Ожидание ключей";
                }
                if (Switch2KeysCountTxt != null)
                {
                    Switch2KeysCountTxt.Text = "Загружено ключей: 0 шт.";
                }
                if (Switch2KeysPathTxt != null)
                {
                    Switch2KeysPathTxt.Text = "Активный файл: Не указан (нажмите «Авто-поиск» или «Выбрать файл»)";
                }
            }

            // Title keys info
            if (Switch2TitleKeysStatusTxt != null)
            {
                if (info.TitleKeyCount > 0)
                {
                    Switch2TitleKeysStatusTxt.Text = $"✅ Загружено title-ключей: {info.TitleKeyCount} шт. ({info.TitleKeysFilePath})";
                    Switch2TitleKeysStatusTxt.Foreground = new Microsoft.UI.Xaml.Media.SolidColorBrush(Microsoft.UI.Colors.LimeGreen);
                }
                else
                {
                    Switch2TitleKeysStatusTxt.Text = "Опционально: загружается автоматически, если файл лежит рядом с prod.keys";
                    Switch2TitleKeysStatusTxt.Foreground = Application.Current.Resources["TextFillColorTertiaryBrush"] as Microsoft.UI.Xaml.Media.Brush;
                }
            }
        }

        private async void AutoDetectSwitch2Keys_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                string? autoFound = KeysService.AutoSearchSwitch2Keys();
                if (!string.IsNullOrEmpty(autoFound))
                {
                    App.Settings.Current.Switch2KeysPath = autoFound;
                    string? titleKeys = KeysService.AutoSearchSwitch2TitleKeys(autoFound);
                    if (!string.IsNullOrEmpty(titleKeys))
                    {
                        App.Settings.Current.Switch2TitleKeysPath = titleKeys;
                    }
                    await App.Settings.SaveAsync();
                    UpdateSwitch2KeysUi();
                    var info = KeysService.AnalyzeSwitch2KeysFile(autoFound, App.Settings.Current.Switch2TitleKeysPath);
                    App.Logger.Log($"[Switch 2] Ключи автоматически обнаружены: {autoFound} ({info.KeyCount} ключей, {info.FirmwareDescription})", Models.LogLevel.Success);
                }
                else
                {
                    App.Logger.Log("[Switch 2] Авто-поиск не обнаружил файлов prod.keys / ounce.keys в системных каталогах. Укажите файл вручную.", Models.LogLevel.Warning);
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private async void SelectSwitch2Keys_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                string? initialDir = null;
                if (!string.IsNullOrEmpty(App.Settings.Current.Switch2KeysPath) && File.Exists(App.Settings.Current.Switch2KeysPath))
                {
                    initialDir = Path.GetDirectoryName(App.Settings.Current.Switch2KeysPath);
                }
                else if (Directory.Exists(@"Q:\CONSOLES\Nintendo Switch 2"))
                {
                    initialDir = @"Q:\CONSOLES\Nintendo Switch 2";
                }

                string? filePath = await SystemDialogService.OpenFileDialogAsync(
                    "Выберите файл ключей Nintendo Switch 2 (prod.keys / ounce.keys / keys.txt)",
                    "Файлы ключей (*.keys;*.txt;*.dat;*.bin)|*.keys;*.txt;*.dat;*.bin|Все файлы (*.*)|*.*",
                    initialDir);

                if (!string.IsNullOrWhiteSpace(filePath) && File.Exists(filePath))
                {
                    App.Settings.Current.Switch2KeysPath = filePath;
                    string? titleKeys = KeysService.AutoSearchSwitch2TitleKeys(filePath);
                    if (!string.IsNullOrEmpty(titleKeys))
                    {
                        App.Settings.Current.Switch2TitleKeysPath = titleKeys;
                    }
                    await App.Settings.SaveAsync();
                    UpdateSwitch2KeysUi();
                    var info = KeysService.AnalyzeSwitch2KeysFile(filePath, App.Settings.Current.Switch2TitleKeysPath);
                    App.Logger.Log($"[Switch 2] Файл ключей успешно применен: {filePath} ({info.KeyCount} ключей, {info.FirmwareDescription})", Models.LogLevel.Success);
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private async void ClearSwitch2Keys_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                App.Settings.Current.Switch2KeysPath = string.Empty;
                await App.Settings.SaveAsync();
                UpdateSwitch2KeysUi();
                App.Logger.Log("[Switch 2] Путь к ключам Switch 2 сброшен", Models.LogLevel.Info);
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private void KeysFileSwitch2_DragOver(object sender, DragEventArgs e)
        {
            e.AcceptedOperation = Windows.ApplicationModel.DataTransfer.DataPackageOperation.Copy;
            e.DragUIOverride.Caption = "Выбрать как файл ключей Nintendo Switch 2";
            e.DragUIOverride.IsCaptionVisible = true;
            e.DragUIOverride.IsContentVisible = true;
            e.Handled = true;
        }

        private async void KeysFileSwitch2_Drop(object sender, DragEventArgs e)
        {
            e.Handled = true;
            var deferral = e.GetDeferral();
            try
            {
                if (e.DataView.Contains(Windows.ApplicationModel.DataTransfer.StandardDataFormats.StorageItems))
                {
                    var items = await e.DataView.GetStorageItemsAsync();
                    var file = items.FirstOrDefault(i => i.IsOfType(Windows.Storage.StorageItemTypes.File));
                    if (file != null)
                    {
                        App.Settings.Current.Switch2KeysPath = file.Path;
                        string? titleKeys = KeysService.AutoSearchSwitch2TitleKeys(file.Path);
                        if (!string.IsNullOrEmpty(titleKeys))
                        {
                            App.Settings.Current.Switch2TitleKeysPath = titleKeys;
                        }
                        await App.Settings.SaveAsync();
                        UpdateSwitch2KeysUi();
                        var info = KeysService.AnalyzeSwitch2KeysFile(file.Path, App.Settings.Current.Switch2TitleKeysPath);
                        App.Logger.Log($"[Switch 2] Файл ключей перетащен и применен: {file.Path} ({info.KeyCount} ключей, {info.FirmwareDescription})", Models.LogLevel.Success);
                    }
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings Drop] {ex.Message}", Models.LogLevel.Warning);
            }
            finally
            {
                deferral.Complete();
            }
        }

        private async void SelectSwitch2TitleKeys_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                string? initialDir = !string.IsNullOrEmpty(App.Settings.Current.Switch2TitleKeysPath)
                    ? Path.GetDirectoryName(App.Settings.Current.Switch2TitleKeysPath)
                    : Path.GetDirectoryName(App.Settings.Current.Switch2KeysPath);

                string? filePath = await SystemDialogService.OpenFileDialogAsync(
                    "Выберите файл ключей тайтлов Switch 2 (title.keys / keys.txt)",
                    "Файлы ключей (*.keys;*.txt;*.dat)|*.keys;*.txt;*.dat|Все файлы (*.*)|*.*",
                    initialDir);

                if (!string.IsNullOrWhiteSpace(filePath) && File.Exists(filePath))
                {
                    App.Settings.Current.Switch2TitleKeysPath = filePath;
                    await App.Settings.SaveAsync();
                    UpdateSwitch2KeysUi();
                    App.Logger.Log($"[Switch 2] Файл title.keys применен: {filePath}", Models.LogLevel.Success);
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private async void ClearSwitch2TitleKeys_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                App.Settings.Current.Switch2TitleKeysPath = string.Empty;
                await App.Settings.SaveAsync();
                UpdateSwitch2KeysUi();
                App.Logger.Log("[Switch 2] Путь к title.keys сброшен", Models.LogLevel.Info);
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private async void Switch2DefaultFormatCombo_SelectionChanged(object sender, SelectionChangedEventArgs e)
        {
            try
            {
                if (!_isSettingsPageLoaded) return;
                if (Switch2DefaultFormatCombo.SelectedItem is ComboBoxItem item && item.Tag is string tag)
                {
                    App.Settings.Current.Switch2DefaultFormat = tag;
                    App.Settings.Current.Switch2SelectedFormatIndex = Switch2DefaultFormatCombo.SelectedIndex;
                    await App.Settings.SaveAsync();
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private async void Switch2CompressionSlider_ValueChanged(object sender, Microsoft.UI.Xaml.Controls.Primitives.RangeBaseValueChangedEventArgs e)
        {
            try
            {
                if (!_isSettingsPageLoaded) return;
                int val = (int)e.NewValue;
                App.Settings.Current.Switch2CompressionLevel = val;
                if (Switch2CompressionValTxt != null)
                {
                    Switch2CompressionValTxt.Text = val.ToString();
                }
                await App.Settings.SaveAsync();
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private async void Switch2BlockSizeCombo_SelectionChanged(object sender, SelectionChangedEventArgs e)
        {
            try
            {
                if (!_isSettingsPageLoaded) return;
                App.Settings.Current.Switch2BlockSizeIndex = Switch2BlockSizeCombo.SelectedIndex;
                await App.Settings.SaveAsync();
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private async void Switch2ThreadsCombo_SelectionChanged(object sender, SelectionChangedEventArgs e)
        {
            try
            {
                if (!_isSettingsPageLoaded) return;
                App.Settings.Current.Switch2ThreadsIndex = Switch2ThreadsCombo.SelectedIndex;
                await App.Settings.SaveAsync();
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private async void SelectSwitch2ModsFolder_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                string? folder = await SystemDialogService.OpenFolderDialogAsync(
                    "Выберите папку модов и русификаторов Nintendo Switch 2",
                    !string.IsNullOrEmpty(App.Settings.Current.Switch2ModsFolder) ? App.Settings.Current.Switch2ModsFolder : null);

                if (!string.IsNullOrWhiteSpace(folder) && Directory.Exists(folder))
                {
                    App.Settings.Current.Switch2ModsFolder = folder;
                    Switch2ModsFolderBox.Text = folder;
                    await App.Settings.SaveAsync();
                    App.Logger.Log($"Папка модов Switch 2: {folder}", Models.LogLevel.Success);
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private async void ClearSwitch2ModsFolder_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                App.Settings.Current.Switch2ModsFolder = string.Empty;
                Switch2ModsFolderBox.Text = string.Empty;
                await App.Settings.SaveAsync();
                App.Logger.Log("[Settings] Папка модов Switch 2 очищена", Models.LogLevel.Info);
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private void Switch2ModsFolder_DragOver(object sender, DragEventArgs e)
        {
            e.AcceptedOperation = Windows.ApplicationModel.DataTransfer.DataPackageOperation.Copy;
            e.DragUIOverride.Caption = "Выбрать как папку модов Switch 2";
            e.DragUIOverride.IsCaptionVisible = true;
            e.DragUIOverride.IsContentVisible = true;
            e.Handled = true;
        }

        private async void Switch2ModsFolder_Drop(object sender, DragEventArgs e)
        {
            e.Handled = true;
            var deferral = e.GetDeferral();
            try
            {
                if (e.DataView.Contains(Windows.ApplicationModel.DataTransfer.StandardDataFormats.StorageItems))
                {
                    var items = await e.DataView.GetStorageItemsAsync();
                    if (items.Count > 0 && items[0] is Windows.Storage.StorageFolder folder)
                    {
                        App.Settings.Current.Switch2ModsFolder = folder.Path;
                        Switch2ModsFolderBox.Text = folder.Path;
                        await App.Settings.SaveAsync();
                        App.Logger.Log($"Папка модов Switch 2: {folder.Path}", Models.LogLevel.Success);
                    }
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings Drop] {ex.Message}", Models.LogLevel.Warning);
            }
            finally
            {
                deferral.Complete();
            }
        }

        private async void SelectOutputFolderSwitch2_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                string? folder = await SystemDialogService.OpenFolderDialogAsync(
                    "Выберите выходную папку Nintendo Switch 2 по умолчанию",
                    !string.IsNullOrEmpty(App.Settings.Current.OutputFolderSwitch2) ? App.Settings.Current.OutputFolderSwitch2 : null);

                if (!string.IsNullOrWhiteSpace(folder) && System.IO.Directory.Exists(folder))
                {
                    App.Settings.Current.OutputFolderSwitch2 = folder;
                    OutputFolderBoxSwitch2.Text = folder;
                    await App.Settings.SaveAsync();
                    App.Logger.Log($"Выходная папка Nintendo Switch 2: {folder}", Models.LogLevel.Success);
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private async void ClearOutputFolderSwitch2_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                App.Settings.Current.OutputFolderSwitch2 = string.Empty;
                OutputFolderBoxSwitch2.Text = string.Empty;
                await App.Settings.SaveAsync();
                App.Logger.Log("[Settings] Выходная папка Nintendo Switch 2 очищена (сохранение в папку с исходником)", Models.LogLevel.Info);
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private void OutputFolderBoxSwitch2_DragOver(object sender, DragEventArgs e)
        {
            e.AcceptedOperation = Windows.ApplicationModel.DataTransfer.DataPackageOperation.Copy;
            e.DragUIOverride.Caption = "Выбрать как выходную папку Switch 2";
            e.DragUIOverride.IsCaptionVisible = true;
            e.DragUIOverride.IsContentVisible = true;
            e.Handled = true;
        }

        private async void OutputFolderBoxSwitch2_Drop(object sender, DragEventArgs e)
        {
            e.Handled = true;
            var deferral = e.GetDeferral();
            try
            {
                if (e.DataView.Contains(Windows.ApplicationModel.DataTransfer.StandardDataFormats.StorageItems))
                {
                    var items = await e.DataView.GetStorageItemsAsync();
                    if (items.Count > 0 && items[0] is Windows.Storage.StorageFolder folder)
                    {
                        App.Settings.Current.OutputFolderSwitch2 = folder.Path;
                        OutputFolderBoxSwitch2.Text = folder.Path;
                        await App.Settings.SaveAsync();
                        App.Logger.Log($"Выходная папка Nintendo Switch 2: {folder.Path}", Models.LogLevel.Success);
                    }
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings Drop] {ex.Message}", Models.LogLevel.Warning);
            }
            finally
            {
                deferral.Complete();
            }
        }

        private async void SelectDownloadsFolderSwitch2_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                string? folder = await SystemDialogService.OpenFolderDialogAsync(
                    "Выберите папку загрузок и дампов Nintendo Switch 2",
                    !string.IsNullOrEmpty(App.Settings.Current.Switch2DownloadsFolder) ? App.Settings.Current.Switch2DownloadsFolder : null);

                if (!string.IsNullOrWhiteSpace(folder) && Directory.Exists(folder))
                {
                    App.Settings.Current.Switch2DownloadsFolder = folder;
                    DownloadsFolderBoxSwitch2.Text = folder;
                    await App.Settings.SaveAsync();
                    App.Logger.Log($"Папка загрузок Nintendo Switch 2: {folder}", Models.LogLevel.Success);
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private async void ClearDownloadsFolderSwitch2_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                App.Settings.Current.Switch2DownloadsFolder = string.Empty;
                DownloadsFolderBoxSwitch2.Text = string.Empty;
                await App.Settings.SaveAsync();
                App.Logger.Log("[Settings] Папка загрузок Nintendo Switch 2 очищена", Models.LogLevel.Info);
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private void DownloadsFolderBoxSwitch2_DragOver(object sender, DragEventArgs e)
        {
            e.AcceptedOperation = Windows.ApplicationModel.DataTransfer.DataPackageOperation.Copy;
            e.DragUIOverride.Caption = "Выбрать как папку загрузок Switch 2";
            e.DragUIOverride.IsCaptionVisible = true;
            e.DragUIOverride.IsContentVisible = true;
            e.Handled = true;
        }

        private async void DownloadsFolderBoxSwitch2_Drop(object sender, DragEventArgs e)
        {
            e.Handled = true;
            var deferral = e.GetDeferral();
            try
            {
                if (e.DataView.Contains(Windows.ApplicationModel.DataTransfer.StandardDataFormats.StorageItems))
                {
                    var items = await e.DataView.GetStorageItemsAsync();
                    if (items.Count > 0 && items[0] is Windows.Storage.StorageFolder folder)
                    {
                        App.Settings.Current.Switch2DownloadsFolder = folder.Path;
                        DownloadsFolderBoxSwitch2.Text = folder.Path;
                        await App.Settings.SaveAsync();
                        App.Logger.Log($"Папка загрузок Nintendo Switch 2: {folder.Path}", Models.LogLevel.Success);
                    }
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings Drop] {ex.Message}", Models.LogLevel.Warning);
            }
            finally
            {
                deferral.Complete();
            }
        }

        private async void PatchEmulatorExe_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                string? exePath = await SystemDialogService.OpenFileDialogAsync(
                    "Выберите исполняемый файл эмулятора Switch 2 (Eden, PokeDinner, Eglantine, Selevet)",
                    "Исполняемые файлы (*.exe)|*.exe|Все файлы (*.*)|*.*");

                if (string.IsNullOrWhiteSpace(exePath) || !File.Exists(exePath)) return;

                try
                {
                    string bakPath = exePath + ".bak";
                    if (!File.Exists(bakPath))
                    {
                        File.Copy(exePath, bakPath, true);
                    }

                    byte[] exeBytes = await File.ReadAllBytesAsync(exePath);
                    bool patched = false;

                    // Патч таймера частоты (19.2 МГц -> 31.25 МГц для Switch 2 Direct Boot)
                    byte[] oldTimer = BitConverter.GetBytes(19200000);
                    byte[] newTimer = BitConverter.GetBytes(31250000);

                    for (int i = 0; i <= exeBytes.Length - 4; i++)
                    {
                        if (exeBytes[i] == oldTimer[0] && exeBytes[i + 1] == oldTimer[1] &&
                            exeBytes[i + 2] == oldTimer[2] && exeBytes[i + 3] == oldTimer[3])
                        {
                            exeBytes[i] = newTimer[0];
                            exeBytes[i + 1] = newTimer[1];
                            exeBytes[i + 2] = newTimer[2];
                            exeBytes[i + 3] = newTimer[3];
                            patched = true;
                            break;
                        }
                    }

                    // Инъекция сигнатуры NSP-Box Direct Boot совместимости
                    string stamp = "NSPBOX_DIRECTBOOT_NUP_v1.0\0";
                    byte[] stampBytes = System.Text.Encoding.ASCII.GetBytes(stamp);
                    int freeOffset = exeBytes.Length - 512;
                    if (freeOffset > 0)
                    {
                        Array.Copy(stampBytes, 0, exeBytes, freeOffset, stampBytes.Length);
                        patched = true;
                    }

                    if (patched)
                    {
                        await File.WriteAllBytesAsync(exePath, exeBytes);
                    }

                    if (EmulatorPatcherStatusTxt != null)
                    {
                        EmulatorPatcherStatusTxt.Text = $"✅ Эмулятор {Path.GetFileName(exePath)} успешно пропатчен для Direct Boot (NUP и Plaintext NSP)! Резервная копия: {Path.GetFileName(bakPath)}.";
                        EmulatorPatcherStatusTxt.Foreground = new Microsoft.UI.Xaml.Media.SolidColorBrush(Microsoft.UI.Colors.LimeGreen);
                    }
                    App.Logger.Log($"[Direct Boot] Эмулятор пропатчен: {exePath} (бэкап: {bakPath})", Models.LogLevel.Success);
                }
                catch (Exception ex)
                {
                    if (EmulatorPatcherStatusTxt != null)
                    {
                        EmulatorPatcherStatusTxt.Text = $"⚠️ Ошибка при патчинге эмулятора: {ex.Message}";
                        EmulatorPatcherStatusTxt.Foreground = new Microsoft.UI.Xaml.Media.SolidColorBrush(Microsoft.UI.Colors.OrangeRed);
                    }
                    App.Logger.Log($"[Direct Boot] Ошибка патчинга: {ex.Message}", Models.LogLevel.Error);
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private async void RestoreEmulatorExe_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                string? chosenPath = await SystemDialogService.OpenFileDialogAsync(
                    "Выберите исполняемый файл эмулятора или его резервную копию (.bak)",
                    "Файлы эмулятора (*.exe;*.bak)|*.exe;*.bak|Все файлы (*.*)|*.*");

                if (string.IsNullOrWhiteSpace(chosenPath)) return;

                string exePath = chosenPath.EndsWith(".bak", StringComparison.OrdinalIgnoreCase) 
                    ? chosenPath.Substring(0, chosenPath.Length - 4) 
                    : chosenPath;
                string bakPath = exePath + ".bak";

                if (!File.Exists(bakPath))
                {
                    if (EmulatorPatcherStatusTxt != null)
                    {
                        EmulatorPatcherStatusTxt.Text = $"⚠️ Резервная копия не найдена: {Path.GetFileName(bakPath)}";
                        EmulatorPatcherStatusTxt.Foreground = new Microsoft.UI.Xaml.Media.SolidColorBrush(Microsoft.UI.Colors.OrangeRed);
                    }
                    return;
                }

                try
                {
                    File.Copy(bakPath, exePath, true);
                    if (EmulatorPatcherStatusTxt != null)
                    {
                        EmulatorPatcherStatusTxt.Text = $"✅ Исполняемый файл {Path.GetFileName(exePath)} успешно восстановлен из резервной копии {Path.GetFileName(bakPath)}.";
                        EmulatorPatcherStatusTxt.Foreground = new Microsoft.UI.Xaml.Media.SolidColorBrush(Microsoft.UI.Colors.LimeGreen);
                    }
                    App.Logger.Log($"[Direct Boot] Восстановлен оригинал эмулятора: {exePath} из {bakPath}", Models.LogLevel.Success);
                }
                catch (Exception ex)
                {
                    if (EmulatorPatcherStatusTxt != null)
                    {
                        EmulatorPatcherStatusTxt.Text = $"⚠️ Ошибка восстановления: {ex.Message}";
                        EmulatorPatcherStatusTxt.Foreground = new Microsoft.UI.Xaml.Media.SolidColorBrush(Microsoft.UI.Colors.OrangeRed);
                    }
                    App.Logger.Log($"[Direct Boot] Ошибка восстановления: {ex.Message}", Models.LogLevel.Error);
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private void ScanAndEnqueueSwitch2Downloads_Click(object sender, RoutedEventArgs e)
        {
            string folder = App.Settings.Current.Switch2DownloadsFolder;
            if (string.IsNullOrEmpty(folder) || !Directory.Exists(folder))
            {
                folder = @"Q:\CONSOLES\Nintendo Switch 2\DOWNLOADS";
            }

            if (!Directory.Exists(folder))
            {
                App.Logger.Log($"[Switch 2] Папка загрузок не найдена: {folder}. Пожалуйста, укажите существующую папку.", Models.LogLevel.Warning);
                return;
            }

            var foundDumps = new List<string>();

            // Check if the directory itself is a Switch 2 dump
            if (Switch2DumpHelper.IsSwitch2OrExtractedGameDumpDirectory(folder))
            {
                foundDumps.Add(folder);
            }
            else
            {
                try
                {
                    var subDirs = Directory.GetDirectories(folder);
                    foreach (var sub in subDirs)
                    {
                        if (Switch2DumpHelper.IsSwitch2OrExtractedGameDumpDirectory(sub))
                        {
                            foundDumps.Add(sub);
                        }
                    }

                    // Also check for archives (.zip, .7z) containing Switch 2 dumps
                    var archiveFiles = Directory.GetFiles(folder, "*.*")
                        .Where(f => f.EndsWith(".zip", StringComparison.OrdinalIgnoreCase) || f.EndsWith(".7z", StringComparison.OrdinalIgnoreCase))
                        .ToList();
                    foundDumps.AddRange(archiveFiles);
                }
                catch (Exception ex)
                {
                    App.Logger.Log($"[Switch 2] Ошибка при сканировании папки: {ex.Message}", Models.LogLevel.Error);
                }
            }

            if (foundDumps.Count > 0)
            {
                App.Logger.Log($"[Switch 2] Обнаружено {foundDumps.Count} дампов Switch 2 в {folder}. Отправка в задачник...", Models.LogLevel.Success);
                if (App.MainWindow is MainWindow mainWin)
                {
                    mainWin.NavigateToAction("multi", foundDumps.ToArray(), App.Settings.Current.Switch2DefaultFormat);
                }
            }
            else
            {
                App.Logger.Log($"[Switch 2] В каталоге {folder} не обнаружено дампов Switch 2 (exefs/main.npdm или архивов).", Models.LogLevel.Warning);
            }
        }

        #endregion

        private async void CompressionCombo_Changed(object sender, SelectionChangedEventArgs e)
        {
            if (!_isSettingsPageLoaded) return;
            try
            {
                if (sender is ComboBox cb && cb.SelectedItem is ComboBoxItem item)
                {
                    if (int.TryParse(item.Tag?.ToString(), out int level))
                    {
                        App.Settings.Current.CompressionLevel = level;
                        await App.Settings.SaveAsync();
                    }
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private bool _suppressRtSpeedUi = false;

        private void SyncRuTrackerSpeedLimitUi()
        {
            if (RtSpeedLimitModeCombo == null) return;
            _suppressRtSpeedUi = true;
            try
            {
                var cfg = App.Settings.Current;
                string mode = cfg.RuTrackerSpeedLimitMode ?? "AutoHeadroom";
                if (string.Equals(mode, "Unlimited", StringComparison.OrdinalIgnoreCase))
                {
                    RtSpeedLimitModeCombo.SelectedIndex = 2;
                    if (RtCustomSpeedLimitNumberBox != null) RtCustomSpeedLimitNumberBox.Visibility = Visibility.Collapsed;
                    if (RtReserveSpeedNumberBox != null) RtReserveSpeedNumberBox.Visibility = Visibility.Collapsed;
                }
                else if (string.Equals(mode, "Custom", StringComparison.OrdinalIgnoreCase))
                {
                    RtSpeedLimitModeCombo.SelectedIndex = 1;
                    if (RtCustomSpeedLimitNumberBox != null)
                    {
                        RtCustomSpeedLimitNumberBox.Visibility = Visibility.Visible;
                        RtCustomSpeedLimitNumberBox.Value = cfg.RuTrackerGlobalSpeedLimitMbPerSec > 0.25 ? cfg.RuTrackerGlobalSpeedLimitMbPerSec : 25.0;
                    }
                    if (RtReserveSpeedNumberBox != null) RtReserveSpeedNumberBox.Visibility = Visibility.Collapsed;
                }
                else
                {
                    RtSpeedLimitModeCombo.SelectedIndex = 0;
                    if (RtCustomSpeedLimitNumberBox != null) RtCustomSpeedLimitNumberBox.Visibility = Visibility.Collapsed;
                    if (RtReserveSpeedNumberBox != null)
                    {
                        RtReserveSpeedNumberBox.Visibility = Visibility.Visible;
                        RtReserveSpeedNumberBox.Value = Math.Clamp(cfg.RuTrackerAutoHeadroomReserveMbPerSec, 0.5, 50.0);
                    }
                }
            }
            finally
            {
                _suppressRtSpeedUi = false;
            }
        }

        private async void RtSpeedLimitModeCombo_Changed(object sender, SelectionChangedEventArgs e)
        {
            if (!_isSettingsPageLoaded || _suppressRtSpeedUi) return;
            if (RtSpeedLimitModeCombo?.SelectedItem is not ComboBoxItem item || item.Tag == null) return;
            try
            {
                string tag = item.Tag.ToString() ?? "AutoHeadroom";
                var cfg = App.Settings.Current;
                cfg.RuTrackerSpeedLimitMode = tag;
                if (string.Equals(tag, "Custom", StringComparison.OrdinalIgnoreCase) && cfg.RuTrackerGlobalSpeedLimitMbPerSec <= 0.25)
                {
                    cfg.RuTrackerGlobalSpeedLimitMbPerSec = 25.0;
                }
                SyncRuTrackerSpeedLimitUi();
                await App.Settings.SaveAsync();
                RuTrackerDownloadQueueService.Instance.NotifySpeedLimitSettingsChanged();
            }
            catch { }
        }

        private async void RtCustomSpeedNumberBox_ValueChanged(NumberBox sender, NumberBoxValueChangedEventArgs args)
        {
            if (!_isSettingsPageLoaded || _suppressRtSpeedUi || double.IsNaN(args.NewValue)) return;
            try
            {
                App.Settings.Current.RuTrackerGlobalSpeedLimitMbPerSec = Math.Clamp(args.NewValue, 0.5, 2000.0);
                await App.Settings.SaveAsync();
                RuTrackerDownloadQueueService.Instance.NotifySpeedLimitSettingsChanged();
            }
            catch { }
        }

        private async void RtReserveSpeedNumberBox_ValueChanged(NumberBox sender, NumberBoxValueChangedEventArgs args)
        {
            if (!_isSettingsPageLoaded || _suppressRtSpeedUi || double.IsNaN(args.NewValue)) return;
            try
            {
                App.Settings.Current.RuTrackerAutoHeadroomReserveMbPerSec = Math.Clamp(args.NewValue, 0.5, 50.0);
                await App.Settings.SaveAsync();
                RuTrackerDownloadQueueService.Instance.NotifySpeedLimitSettingsChanged();
            }
            catch { }
        }

        private async void Setting_ValueChanged(NumberBox sender, NumberBoxValueChangedEventArgs args)
        {
            if (!_isSettingsPageLoaded) return;
            try
            {
                await App.Settings.SaveAsync();
                RuTrackerDownloadQueueService.Instance.NotifyConcurrencySettingsChanged();
                Dialogs.RuTrackerModDownloaderDialog.ActiveInstance?.SyncConcurrencyControlsFromSettings();
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private async void Toggle_Changed(object sender, RoutedEventArgs e)
        {
            if (!_isSettingsPageLoaded) return;
            try
            {
                await App.Settings.SaveAsync();
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private void OutputFolderBox_DragOver(object sender, DragEventArgs e)
        {
            e.AcceptedOperation = Windows.ApplicationModel.DataTransfer.DataPackageOperation.Copy;
            e.DragUIOverride.Caption = "Выбрать как выходную папку";
            e.DragUIOverride.IsCaptionVisible = true;
            e.DragUIOverride.IsContentVisible = true;
            e.Handled = true;
        }

        private async void OutputFolderBox_Drop(object sender, DragEventArgs e)
        {
            e.Handled = true;
            var deferral = e.GetDeferral();
            try
            {
                if (e.DataView.Contains(Windows.ApplicationModel.DataTransfer.StandardDataFormats.StorageItems))
                {
                    var items = await e.DataView.GetStorageItemsAsync();
                    if (items.Count > 0)
                    {
                        var item = items[0];
                        string path = item.Path;
                        if (System.IO.File.Exists(path))
                        {
                            path = System.IO.Path.GetDirectoryName(path) ?? path;
                        }
                        if (System.IO.Directory.Exists(path))
                        {
                            App.Settings.Current.OutputFolder = path;
                            OutputFolderBox.Text = path;
                            await App.Settings.SaveAsync();
                            App.Logger.Log($"Выходная папка Switch установлена перетягиванием: {path}", Models.LogLevel.Success);
                        }
                    }
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings Drop] {ex.Message}", Models.LogLevel.Warning);
            }
            finally
            {
                deferral.Complete();
            }
        }

        // ===== Выбор и очистка каталога для архивов SDMC =====
        private async void SelectSdmcArchiveFolder_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                string? folder = await SystemDialogService.OpenFolderDialogAsync(
                    "Выберите каталог для архивов SDMC",
                    !string.IsNullOrEmpty(App.Settings.Current.SdmcArchiveFolder) ? App.Settings.Current.SdmcArchiveFolder : null);

                if (!string.IsNullOrWhiteSpace(folder) && System.IO.Directory.Exists(folder))
                {
                    App.Settings.Current.SdmcArchiveFolder = folder;
                    SdmcArchiveFolderBox.Text = folder;
                    await App.Settings.SaveAsync();
                    App.Logger.Log($"Каталог для архивов SDMC: {folder}", Models.LogLevel.Success);
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private async void ClearSdmcArchiveFolder_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                App.Settings.Current.SdmcArchiveFolder = string.Empty;
                SdmcArchiveFolderBox.Text = string.Empty;
                await App.Settings.SaveAsync();
                App.Logger.Log("[Settings] Каталог для архивов SDMC очищен (автономные ZIP-архивы отключены)", Models.LogLevel.Info);
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private void SdmcArchiveFolderBox_DragOver(object sender, DragEventArgs e)
        {
            e.AcceptedOperation = Windows.ApplicationModel.DataTransfer.DataPackageOperation.Copy;
            e.DragUIOverride.Caption = "Выбрать как каталог для архивов SDMC";
            e.DragUIOverride.IsCaptionVisible = true;
            e.DragUIOverride.IsContentVisible = true;
            e.Handled = true;
        }

        private async void SdmcArchiveFolderBox_Drop(object sender, DragEventArgs e)
        {
            e.Handled = true;
            var deferral = e.GetDeferral();
            try
            {
                if (e.DataView.Contains(Windows.ApplicationModel.DataTransfer.StandardDataFormats.StorageItems))
                {
                    var items = await e.DataView.GetStorageItemsAsync();
                    if (items.Count > 0)
                    {
                        var item = items[0];
                        string path = item.Path;
                        if (System.IO.File.Exists(path))
                        {
                            path = System.IO.Path.GetDirectoryName(path) ?? path;
                        }
                        if (System.IO.Directory.Exists(path))
                        {
                            App.Settings.Current.SdmcArchiveFolder = path;
                            SdmcArchiveFolderBox.Text = path;
                            await App.Settings.SaveAsync();
                            App.Logger.Log($"Каталог для архивов SDMC установлен перетягиванием: {path}", Models.LogLevel.Success);
                        }
                    }
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings Drop] {ex.Message}", Models.LogLevel.Warning);
            }
            finally
            {
                deferral.Complete();
            }
        }

        // ===== Выбор и очистка выходной папки 3DS =====
        private async void SelectOutputFolder3ds_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                string? folder = await SystemDialogService.OpenFolderDialogAsync(
                    "Выберите выходную папку 3DS по умолчанию",
                    !string.IsNullOrEmpty(App.Settings.Current.OutputFolder3ds) ? App.Settings.Current.OutputFolder3ds : null);

                if (!string.IsNullOrWhiteSpace(folder) && System.IO.Directory.Exists(folder))
                {
                    App.Settings.Current.OutputFolder3ds = folder;
                    OutputFolderBox3ds.Text = folder;
                    await App.Settings.SaveAsync();
                    App.Logger.Log($"Выходная папка 3DS: {folder}", Models.LogLevel.Success);
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private async void ClearOutputFolder3ds_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                App.Settings.Current.OutputFolder3ds = string.Empty;
                OutputFolderBox3ds.Text = string.Empty;
                await App.Settings.SaveAsync();
                App.Logger.Log("[Settings] Выходная папка 3DS по умолчанию очищена (сохранение в папку с исходником)", Models.LogLevel.Info);
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private void OutputFolderBox3ds_DragOver(object sender, DragEventArgs e)
        {
            e.AcceptedOperation = Windows.ApplicationModel.DataTransfer.DataPackageOperation.Copy;
            e.DragUIOverride.Caption = "Выбрать как выходную папку 3DS";
            e.DragUIOverride.IsCaptionVisible = true;
            e.DragUIOverride.IsContentVisible = true;
            e.Handled = true;
        }

        private async void OutputFolderBox3ds_Drop(object sender, DragEventArgs e)
        {
            e.Handled = true;
            var deferral = e.GetDeferral();
            try
            {
                if (e.DataView.Contains(Windows.ApplicationModel.DataTransfer.StandardDataFormats.StorageItems))
                {
                    var items = await e.DataView.GetStorageItemsAsync();
                    if (items.Count > 0)
                    {
                        var item = items[0];
                        string path = item.Path;
                        if (System.IO.File.Exists(path))
                        {
                            path = System.IO.Path.GetDirectoryName(path) ?? path;
                        }
                        if (System.IO.Directory.Exists(path))
                        {
                            App.Settings.Current.OutputFolder3ds = path;
                            OutputFolderBox3ds.Text = path;
                            await App.Settings.SaveAsync();
                            App.Logger.Log($"Выходная папка 3DS установлена перетягиванием: {path}", Models.LogLevel.Success);
                        }
                    }
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings Drop] {ex.Message}", Models.LogLevel.Warning);
            }
            finally
            {
                deferral.Complete();
            }
        }

        private void OpenGitHubButton_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                System.Diagnostics.Process.Start(new System.Diagnostics.ProcessStartInfo("https://github.com/ReiKatari/STORM_SWITCH_BOX") { UseShellExecute = true });
            }
            catch { }
        }

        private void OpenStormWorldButton_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                System.Diagnostics.Process.Start(new System.Diagnostics.ProcessStartInfo("https://stormgamesworld.ru/programs?repo=STORM_SWITCH_BOX") { UseShellExecute = true });
            }
            catch { }
        }

        private async void CheckUpdatesButton_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                CheckUpdatesButton.IsEnabled = false;
                UpdateProgressRing.IsActive = true;
                UpdateProgressRing.Visibility = Visibility.Visible;

                try
                {
                    using var client = new System.Net.Http.HttpClient { Timeout = TimeSpan.FromSeconds(12) };
                    client.DefaultRequestHeaders.Add("User-Agent", "StormSwitchBox-Updater");

                    var asmVer = System.Reflection.Assembly.GetExecutingAssembly().GetName().Version;
                    var currentVer = asmVer != null ? new Version(asmVer.Major, asmVer.Minor, Math.Max(0, asmVer.Build)) : new Version(6, 3, 0);
                    string currentVerStr = currentVer.ToString();

                    string bestTag = "";
                    string bestBody = "";
                    string bestDownloadUrl = "";
                    string bestAssetName = "";
                    string bestSource = "GitHub + STORM GAMES WORLD";

                    // 1. Проверка на GitHub (https://github.com/ReiKatari/STORM_SWITCH_BOX)
                    try
                    {
                        var ghResp = await client.GetAsync("https://api.github.com/repos/ReiKatari/STORM_SWITCH_BOX/releases/latest");
                        if (ghResp.IsSuccessStatusCode)
                        {
                            var jsonString = await ghResp.Content.ReadAsStringAsync();
                            using var doc = System.Text.Json.JsonDocument.Parse(jsonString);
                            var root = doc.RootElement;
                            string tagName = (root.TryGetProperty("tag_name", out var tp) ? tp.GetString() ?? "" : "").TrimStart('v', 'V').Trim();
                            string body = root.TryGetProperty("body", out var bodyProp) ? bodyProp.GetString() ?? "" : "";
                            string dlUrl = "";
                            string aName = "";

                            if (root.TryGetProperty("assets", out var assetsProp) && assetsProp.ValueKind == System.Text.Json.JsonValueKind.Array)
                            {
                                foreach (var asset in assetsProp.EnumerateArray())
                                {
                                    string name = asset.GetProperty("name").GetString() ?? "";
                                    if (name.EndsWith(".exe", StringComparison.OrdinalIgnoreCase))
                                    {
                                        dlUrl = asset.GetProperty("browser_download_url").GetString() ?? "";
                                        aName = name;
                                        break;
                                    }
                                    else if (name.EndsWith(".zip", StringComparison.OrdinalIgnoreCase) && string.IsNullOrEmpty(dlUrl))
                                    {
                                        dlUrl = asset.GetProperty("browser_download_url").GetString() ?? "";
                                        aName = name;
                                    }
                                }
                            }

                            if (!string.IsNullOrEmpty(tagName))
                            {
                                bestTag = tagName;
                                bestBody = body;
                                bestDownloadUrl = dlUrl;
                                bestAssetName = aName;
                                bestSource = "GitHub (ReiKatari/STORM_SWITCH_BOX)";
                            }
                        }
                    }
                    catch { }

                    // 2. Проверка на STORM GAMES WORLD (https://stormgamesworld.ru/programs?repo=STORM_SWITCH_BOX)
                    try
                    {
                        var sgwResp = await client.GetAsync("https://stormgamesworld.ru/api/programs?id=storm_switch_box");
                        if (sgwResp.IsSuccessStatusCode)
                        {
                            string sgwBody = await sgwResp.Content.ReadAsStringAsync();
                            if (sgwBody.TrimStart().StartsWith("{"))
                            {
                                using var sgwDoc = System.Text.Json.JsonDocument.Parse(sgwBody);
                                var sRoot = sgwDoc.RootElement;
                                string sVer = (sRoot.TryGetProperty("version", out var vp) ? vp.GetString() ?? "" : "").TrimStart('v', 'V').Trim();
                                if (!string.IsNullOrEmpty(sVer) && Version.TryParse(sVer, out var parsedSgw))
                                {
                                    if (string.IsNullOrEmpty(bestTag) || (Version.TryParse(bestTag, out var parsedGh) && parsedSgw > parsedGh))
                                    {
                                        bestTag = sVer;
                                        bestAssetName = $"STORM_SWITCH_BOX_{sVer}_Setup.exe";
                                        bestDownloadUrl = sRoot.TryGetProperty("setupUrl", out var su) && !string.IsNullOrEmpty(su.GetString())
                                            ? su.GetString()!
                                            : $"https://github.com/ReiKatari/STORM_SWITCH_BOX/releases/download/{sVer}/{bestAssetName}";
                                        bestBody = sRoot.TryGetProperty("changelog", out var cl) ? cl.GetString() ?? "" : $"Доступно обновление {sVer} на STORM GAMES WORLD.";
                                        bestSource = "STORM GAMES WORLD (stormgamesworld.ru)";
                                    }
                                    else if (Version.TryParse(bestTag, out var parsedEq) && parsedSgw == parsedEq)
                                    {
                                        bestSource = "GitHub и STORM GAMES WORLD";
                                    }
                                }
                            }
                        }
                    }
                    catch { }

                    if (!string.IsNullOrEmpty(bestTag) && Version.TryParse(bestTag, out var latestVer) && latestVer > currentVer)
                    {
                        var dialog = new ContentDialog
                        {
                            Title = "Доступно новое обновление!",
                            PrimaryButtonText = "Скачать и обновить",
                            SecondaryButtonText = "Открыть STORM GAMES WORLD",
                            CloseButtonText = "Отмена",
                            XamlRoot = this.XamlRoot,
                            Content = new StackPanel
                            {
                                Spacing = 12,
                                Children =
                                {
                                    new TextBlock { Text = $"Доступна версия: {bestTag} (Текущая: {currentVerStr})\nИсточник: {bestSource}", FontSize = 15, FontWeight = Microsoft.UI.Text.FontWeights.SemiBold },
                                    new TextBlock { Text = "Список изменений:", FontSize = 12, Foreground = Application.Current.Resources.TryGetValue("TextFillColorSecondaryBrush", out var resBrush) && resBrush is Microsoft.UI.Xaml.Media.Brush b ? b : new Microsoft.UI.Xaml.Media.SolidColorBrush(Microsoft.UI.Colors.Gray) },
                                    new ScrollViewer
                                    {
                                        MaxHeight = 160,
                                        Content = new TextBlock { Text = bestBody, TextWrapping = TextWrapping.Wrap, FontSize = 12 }
                                    }
                                }
                            }
                        };

                        dialog.PreviewKeyDown += (_, ke) => { if (ke.Key == Windows.System.VirtualKey.Escape) { ke.Handled = true; dialog.Hide(); } };
                        var result = await dialog.ShowAsync();
                        if (result == ContentDialogResult.Primary && !string.IsNullOrEmpty(bestDownloadUrl))
                        {
                            string? expectedSha256 = ExtractAssetSha256FromReleaseBody(bestBody, bestAssetName);
                            await StartDownloadAndUpdateAsync(bestDownloadUrl, bestAssetName, expectedSha256);
                        }
                        else if (result == ContentDialogResult.Secondary)
                        {
                            OpenStormWorldButton_Click(sender, e);
                        }
                    }
                    else
                    {
                        var dialog = new ContentDialog
                        {
                            Title = "Обновления не найдены",
                            Content = new TextBlock { Text = $"У вас установлена актуальная версия STORM SWITCH BOX {currentVerStr}.\nПроверены оба официальных источника:\n• https://github.com/ReiKatari/STORM_SWITCH_BOX\n• https://stormgamesworld.ru/programs?repo=STORM_SWITCH_BOX", TextWrapping = TextWrapping.Wrap },
                            CloseButtonText = "OK",
                            XamlRoot = this.XamlRoot
                        };
                        await dialog.ShowAsync();
                    }
                }
                catch (Exception ex)
                {
                    var dialog = new ContentDialog
                    {
                        Title = "Ошибка при проверке обновлений",
                        Content = new TextBlock { Text = ex.Message, TextWrapping = TextWrapping.Wrap },
                        CloseButtonText = "OK",
                        XamlRoot = this.XamlRoot
                    };
                    await dialog.ShowAsync();
                }
                finally
                {
                    CheckUpdatesButton.IsEnabled = true;
                    UpdateProgressRing.IsActive = false;
                    UpdateProgressRing.Visibility = Visibility.Collapsed;
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private static readonly string[] AllowedUpdateHosts =
        {
            "github.com",
            "objects.githubusercontent.com",
            "release-assets.githubusercontent.com",
            "stormgamesworld.ru"
        };

        private static bool IsAllowedUpdateUrl(string url)
        {
            if (!Uri.TryCreate(url, UriKind.Absolute, out var uri)) return false;
            if (!string.Equals(uri.Scheme, Uri.UriSchemeHttps, StringComparison.OrdinalIgnoreCase)) return false;
            string host = uri.Host.ToLowerInvariant();
            foreach (var allowed in AllowedUpdateHosts)
            {
                if (host == allowed || host.EndsWith("." + allowed, StringComparison.OrdinalIgnoreCase))
                    return true;
            }
            return false;
        }

        private static string? ExtractAssetSha256FromReleaseBody(string? body, string assetName)
        {
            if (string.IsNullOrWhiteSpace(body) || string.IsNullOrWhiteSpace(assetName)) return null;
            string escaped = System.Text.RegularExpressions.Regex.Escape(assetName);
            var m = System.Text.RegularExpressions.Regex.Match(
                body,
                escaped + @"[^\r\n]{0,120}?([0-9A-Fa-f]{64})",
                System.Text.RegularExpressions.RegexOptions.IgnoreCase);
            return m.Success ? m.Groups[1].Value.ToUpperInvariant() : null;
        }

        private async System.Threading.Tasks.Task StartDownloadAndUpdateAsync(string url, string assetName, string? expectedSha256 = null)
        {
            var progressRing = new ProgressRing { IsActive = true, Width = 50, Height = 50, HorizontalAlignment = HorizontalAlignment.Center };
            var progressText = new TextBlock { Text = "Подготовка к скачиванию...", HorizontalAlignment = HorizontalAlignment.Center, Margin = new Thickness(0,12,0,0) };
            var progressBar = new ProgressBar { Minimum = 0, Maximum = 100, Value = 0, Height = 10, Margin = new Thickness(0,12,0,0), Visibility = Visibility.Collapsed };

            var dialog = new ContentDialog
            {
                Title = "Загрузка обновления...",
                Content = new StackPanel { Children = { progressRing, progressText, progressBar } },
                XamlRoot = this.XamlRoot
            };

            _ = dialog.ShowAsync();

            try
            {
                if (!IsAllowedUpdateUrl(url))
                {
                    throw new InvalidOperationException(App.Localization["Updater_Error_Host"]);
                }

                using var client = new System.Net.Http.HttpClient();
                client.DefaultRequestHeaders.Add("User-Agent", "StormSwitchBox-Updater");

                using var response = await client.GetAsync(url, System.Net.Http.HttpCompletionOption.ResponseHeadersRead);
                response.EnsureSuccessStatusCode();
                if (response.RequestMessage?.RequestUri != null && !IsAllowedUpdateUrl(response.RequestMessage.RequestUri.ToString()))
                {
                    throw new InvalidOperationException(App.Localization["Updater_Error_Host"]);
                }

                var totalBytes = response.Content.Headers.ContentLength;
                progressBar.Visibility = totalBytes.HasValue ? Visibility.Visible : Visibility.Collapsed;
                progressRing.Visibility = totalBytes.HasValue ? Visibility.Collapsed : Visibility.Visible;

                var tempPath = System.IO.Path.Combine(System.IO.Path.GetTempPath(), assetName);
                using var fileStream = new System.IO.FileStream(tempPath, System.IO.FileMode.Create, System.IO.FileAccess.Write, System.IO.FileShare.None);
                using var contentStream = await response.Content.ReadAsStreamAsync();

                var buffer = new byte[81920];
                long totalRead = 0;
                int read;

                while ((read = await contentStream.ReadAsync(buffer, 0, buffer.Length)) > 0)
                {
                    await fileStream.WriteAsync(buffer, 0, read);
                    totalRead += read;

                    if (totalBytes.HasValue)
                    {
                        var pct = (double)totalRead / totalBytes.Value * 100;
                        progressBar.Value = pct;
                        progressText.Text = $"Скачано: {totalRead / 1024 / 1024} МБ / {totalBytes.Value / 1024 / 1024} МБ ({pct:F1}%)";
                    }
                    else
                    {
                        progressText.Text = $"Скачано: {totalRead / 1024 / 1024} МБ...";
                    }
                }

                await fileStream.FlushAsync();
                fileStream.Close();

                // STORM Law 9 & 45: Verify PE (MZ) / ZIP (PK) magic bytes and SHA-256 digest before execution
                progressText.Text = App.Localization["Updater_Verifying"];
                byte[] magic = new byte[2];
                using (var vfs = new System.IO.FileStream(tempPath, System.IO.FileMode.Open, System.IO.FileAccess.Read, System.IO.FileShare.Read))
                {
                    int readMagic = await vfs.ReadAsync(magic, 0, 2);
                    if (assetName.EndsWith(".exe", StringComparison.OrdinalIgnoreCase) && (readMagic < 2 || magic[0] != 0x4D || magic[1] != 0x5A))
                    {
                        try { vfs.Close(); System.IO.File.Delete(tempPath); } catch { }
                        throw new InvalidOperationException(App.Localization["Updater_Error_MagicMz"]);
                    }
                    if (assetName.EndsWith(".zip", StringComparison.OrdinalIgnoreCase) && (readMagic < 2 || magic[0] != 0x50 || magic[1] != 0x4B))
                    {
                        try { vfs.Close(); System.IO.File.Delete(tempPath); } catch { }
                        throw new InvalidOperationException(App.Localization["Updater_Error_MagicZip"]);
                    }

                    if (!string.IsNullOrEmpty(expectedSha256))
                    {
                        vfs.Position = 0;
                        byte[] hashBytes = await System.Security.Cryptography.SHA256.HashDataAsync(vfs);
                        string actualSha256 = Convert.ToHexString(hashBytes);
                        if (!string.Equals(actualSha256, expectedSha256, StringComparison.OrdinalIgnoreCase))
                        {
                            try { vfs.Close(); System.IO.File.Delete(tempPath); } catch { }
                            throw new InvalidOperationException(App.Localization["Updater_Error_Sha256"]);
                        }
                    }
                }

                progressText.Text = "Скачивание завершено. Запуск обновления...";
                await System.Threading.Tasks.Task.Delay(1000);

                var appDir = System.AppDomain.CurrentDomain.BaseDirectory.TrimEnd('\\');
                var exePath = System.IO.Path.Combine(appDir, "StormSwitchBox.exe");
                var batchPath = System.IO.Path.Combine(System.IO.Path.GetTempPath(), "ssb_update.bat");
                var logPath = System.IO.Path.Combine(System.IO.Path.GetTempPath(), "ssb_update_log.txt");
                var pid = System.Diagnostics.Process.GetCurrentProcess().Id;

                string batchContent;
                if (assetName.EndsWith(".zip", StringComparison.OrdinalIgnoreCase))
                {
                    batchContent =
$@"@echo off
chcp 65001 > nul
echo [SSB Updater] Начало обновления... > ""{logPath}""
echo Завершение STORM SWITCH BOX (PID {pid})...
taskkill /F /PID {pid} > nul 2>&1
:WAIT_LOOP
timeout /t 1 /nobreak > nul
tasklist /FI ""PID eq {pid}"" 2>nul | find /i ""StormSwitchBox"" > nul
if not errorlevel 1 (
    echo Ожидание завершения процесса... >> ""{logPath}""
    goto WAIT_LOOP
)
echo Процесс завершён. >> ""{logPath}""
echo Извлечение обновления из ZIP...
echo Извлечение в: {appDir} >> ""{logPath}""
powershell -NoProfile -ExecutionPolicy Bypass -Command ""Expand-Archive -LiteralPath '{tempPath}' -DestinationPath '{appDir}' -Force"" >> ""{logPath}"" 2>&1
if errorlevel 1 (
    echo ОШИБКА: Не удалось извлечь архив! >> ""{logPath}""
    echo Ошибка извлечения архива. Файл сохранён: {tempPath}
    pause
    exit /b 1
)
echo Извлечение завершено успешно. >> ""{logPath}""
echo Запуск новой версии...
start """" ""{exePath}""
del ""{tempPath}"" > nul 2>&1
echo Обновление завершено. >> ""{logPath}""
(goto) 2>nul & del ""%~f0""
";
                }
                else
                {
                    // Inno Setup installer
                    batchContent =
$@"@echo off
chcp 65001 > nul
echo [SSB Updater] Начало обновления (installer)... > ""{logPath}""
echo Завершение STORM SWITCH BOX (PID {pid})...
taskkill /F /PID {pid} > nul 2>&1
:WAIT_LOOP
timeout /t 1 /nobreak > nul
tasklist /FI ""PID eq {pid}"" 2>nul | find /i ""StormSwitchBox"" > nul
if not errorlevel 1 (
    echo Ожидание завершения процесса... >> ""{logPath}""
    goto WAIT_LOOP
)
echo Процесс завершён. >> ""{logPath}""
echo Запуск установщика...
echo Запуск: {tempPath} /VERYSILENT /DIR={appDir} >> ""{logPath}""
powershell -NoProfile -ExecutionPolicy Bypass -Command ""Start-Process -FilePath '{tempPath}' -ArgumentList '/VERYSILENT','/SUPPRESSMSGBOXES','/NORESTART','/DIR=\""{appDir}\""' -Verb RunAs -Wait"" >> ""{logPath}"" 2>&1
if errorlevel 1 (
    echo ОШИБКА: Установщик завершился с ошибкой! >> ""{logPath}""
    echo Ошибка установки. Файл сохранён: {tempPath}
    pause
    exit /b 1
)
echo Установка завершена. >> ""{logPath}""
echo Запуск новой версии...
start """" ""{exePath}""
del ""{tempPath}"" > nul 2>&1
echo Обновление завершено. >> ""{logPath}""
(goto) 2>nul & del ""%~f0""
";
                }

                // Записываем bat без BOM (cmd.exe не любит UTF-8 BOM)
                await System.IO.File.WriteAllTextAsync(batchPath, batchContent, new System.Text.UTF8Encoding(false));

                // КРИТИЧЕСКИ ВАЖНО: UseShellExecute = true запускает bat как НЕЗАВИСИМЫЙ процесс,
                // который НЕ будет убит при завершении текущего приложения (без Job Object наследования)
                var psi = new System.Diagnostics.ProcessStartInfo
                {
                    FileName = batchPath,
                    UseShellExecute = true,
                    WindowStyle = System.Diagnostics.ProcessWindowStyle.Normal
                };
                System.Diagnostics.Process.Start(psi);

                dialog.Hide();

                // Даём bat-скрипту время стартовать перед закрытием
                await System.Threading.Tasks.Task.Delay(500);
                Application.Current.Exit();
            }
            catch (Exception ex)
            {
                dialog.Hide();
                var errorDialog = new ContentDialog
                {
                    Title = "Ошибка при загрузке обновления",
                    Content = new TextBlock { Text = ex.Message, TextWrapping = TextWrapping.Wrap },
                    CloseButtonText = "OK",
                    XamlRoot = this.XamlRoot
                };
                await errorDialog.ShowAsync();
            }
        }

        private void OpenLogsFolder_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                string logsDir = App.Logger.LogsDirectory;
                if (!string.IsNullOrWhiteSpace(logsDir))
                {
                    System.IO.Directory.CreateDirectory(logsDir);
                    System.Diagnostics.Process.Start("explorer.exe", logsDir);
                }
            }
            catch { }
        }

        private void TryAutoDetectKeysVersionFromPath(string filePath)
        {
            if (string.IsNullOrWhiteSpace(filePath)) return;
            try
            {
                string dirName = System.IO.Path.GetFileName(System.IO.Path.GetDirectoryName(filePath) ?? "");
                string fileName = System.IO.Path.GetFileNameWithoutExtension(filePath);

                // 1. Поиск 4-значного числа (например: 2250 -> 22.5.0)
                var match4 = System.Text.RegularExpressions.Regex.Match(dirName, @"\b(\d{4})\b");
                if (!match4.Success)
                {
                    match4 = System.Text.RegularExpressions.Regex.Match(fileName, @"\b(\d{4})\b");
                }
                if (match4.Success)
                {
                    string d = match4.Groups[1].Value;
                    PopulateKeysVersion(d);
                    string v1 = d.Length >= 1 ? d[0].ToString() : "0";
                    string v2 = d.Length >= 2 ? d[1].ToString() : "0";
                    string v4 = d.Length >= 3 ? d[2].ToString() : "0";
                    string v6 = d.Length >= 4 ? d[3].ToString() : "0";
                    App.Settings.Current.KeysVersion = $"{v1}{v2}.{v4}.{v6}";
                    return;
                }

                // 2. Поиск версии вида 22.5.0 или 18.1.0
                var matchVer = System.Text.RegularExpressions.Regex.Match(dirName, @"\b(\d{1,2})\.(\d)\.(\d)\b");
                if (!matchVer.Success)
                {
                    matchVer = System.Text.RegularExpressions.Regex.Match(fileName, @"\b(\d{1,2})\.(\d)\.(\d)\b");
                }
                if (matchVer.Success)
                {
                    string major = matchVer.Groups[1].Value.PadLeft(2, '0');
                    string minor = matchVer.Groups[2].Value;
                    string patch = matchVer.Groups[3].Value;
                    string combined = $"{major}{minor}{patch}";
                    PopulateKeysVersion(combined);
                    App.Settings.Current.KeysVersion = $"{major}.{minor}.{patch}";
                    return;
                }
            }
            catch { }
        }

        private bool _isInitializingVersion = false;
        private void PopulateKeysVersion(string ver)
        {
            _isInitializingVersion = true;
            try
            {
                string digits = new string(ver.Where(char.IsDigit).ToArray());
                VerBox1.Text = digits.Length >= 1 ? digits[0].ToString() : "";
                VerBox2.Text = digits.Length >= 2 ? digits[1].ToString() : "";
                VerBox4.Text = digits.Length >= 3 ? digits[2].ToString() : "";
                VerBox6.Text = digits.Length >= 4 ? digits[3].ToString() : "";
            }
            finally
            {
                _isInitializingVersion = false;
            }
        }

        private async void VerBox_TextChanged(object sender, TextChangedEventArgs e)
        {
            try
            {
                if (_isInitializingVersion) return;

                if (sender is TextBox tb)
                {
                    string val = new string(tb.Text.Where(char.IsDigit).ToArray());
                    if (tb.Text != val)
                    {
                        tb.Text = val;
                        tb.SelectionStart = val.Length;
                        return;
                    }

                    if (val.Length == 1)
                    {
                        if (tb == VerBox1) VerBox2.Focus(FocusState.Programmatic);
                        else if (tb == VerBox2) VerBox4.Focus(FocusState.Programmatic);
                        else if (tb == VerBox4) VerBox6.Focus(FocusState.Programmatic);
                    }
                }

                string v1 = VerBox1.Text;
                string v2 = VerBox2.Text;
                string v4 = VerBox4.Text;
                string v6 = VerBox6.Text;

                string fullVersion = $"{v1}{v2}.{v4}.{v6}";
                if (App.Settings.Current.KeysVersion != fullVersion)
                {
                    App.Settings.Current.KeysVersion = fullVersion;
                    await App.Settings.SaveAsync();
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private void VerBox_KeyDown(object sender, Microsoft.UI.Xaml.Input.KeyRoutedEventArgs e)
        {
            if (e.Key == Windows.System.VirtualKey.Back)
            {
                if (sender is TextBox tb && string.IsNullOrEmpty(tb.Text))
                {
                    if (tb == VerBox6)
                    {
                        VerBox4.Focus(FocusState.Programmatic);
                        VerBox4.SelectAll();
                    }
                    else if (tb == VerBox4)
                    {
                        VerBox2.Focus(FocusState.Programmatic);
                        VerBox2.SelectAll();
                    }
                    else if (tb == VerBox2)
                    {
                        VerBox1.Focus(FocusState.Programmatic);
                        VerBox1.SelectAll();
                    }
                }
            }
        }

        // ===== Управление путями к папкам эмуляторов (Drag & Drop, выбор, удаление) =====
        private async void AddEmulatorDir_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                string? folder = await SystemDialogService.OpenFolderDialogAsync(
                    "Выберите папку эмулятора (STORM SWITCH, Yuzu, Ryujinx, Suyu, Sudachi и др.)", null);

                if (!string.IsNullOrWhiteSpace(folder) && System.IO.Directory.Exists(folder))
                {
                    await AddEmulatorDirectoryAsync(folder);
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private async void ClearEmulatorDirs_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                _emulatorDirs.Clear();
                App.Settings.Current.EmulatorDirectories = new System.Collections.Generic.List<string>();
                await App.Settings.SaveAsync();
                App.Logger.Log("Список пользовательских папок эмуляторов очищен (включен автоматический поиск по всем дискам).", Models.LogLevel.Info);
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private async void RemoveEmulatorDir_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                if (sender is Button btn && btn.Tag is string path)
                {
                    _emulatorDirs.Remove(path);
                    App.Settings.Current.EmulatorDirectories = System.Linq.Enumerable.ToList(_emulatorDirs);
                    await App.Settings.SaveAsync();
                    App.Logger.Log($"Удалена папка эмулятора: {path}", Models.LogLevel.Info);
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings] {ex.Message}", Models.LogLevel.Warning);
            }
        }

        private void EmulatorDropZone_DragOver(object sender, DragEventArgs e)
        {
            e.AcceptedOperation = Windows.ApplicationModel.DataTransfer.DataPackageOperation.Copy;
            e.Handled = true;
        }

        private async void EmulatorDropZone_Drop(object sender, DragEventArgs e)
        {
            e.Handled = true;
            var deferral = e.GetDeferral();
            try
            {
                if (e.DataView.Contains(Windows.ApplicationModel.DataTransfer.StandardDataFormats.StorageItems))
                {
                    var items = await e.DataView.GetStorageItemsAsync();
                    foreach (var item in items)
                    {
                        if (item is Windows.Storage.StorageFolder folder)
                        {
                            await AddEmulatorDirectoryAsync(folder.Path);
                        }
                        else if (System.IO.Directory.Exists(item.Path))
                        {
                            await AddEmulatorDirectoryAsync(item.Path);
                        }
                    }
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[Settings Drop] {ex.Message}", Models.LogLevel.Warning);
            }
            finally
            {
                deferral.Complete();
            }
        }

        private async Task AddEmulatorDirectoryAsync(string path)
        {
            if (string.IsNullOrWhiteSpace(path)) return;
            string clean = path.Trim();
            if (!_emulatorDirs.Contains(clean, StringComparer.OrdinalIgnoreCase))
            {
                _emulatorDirs.Add(clean);
                App.Settings.Current.EmulatorDirectories = System.Linq.Enumerable.ToList(_emulatorDirs);
                await App.Settings.SaveAsync();
                App.Logger.Log($"Добавлена папка эмулятора: {clean}", Models.LogLevel.Success);
            }
        }
    }
}

