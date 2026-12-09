using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Input;
using Microsoft.UI.Xaml.Navigation;
using StormSwitchBox.ViewModels;
using System.Collections.ObjectModel;
using StormSwitchBox.Models;
using StormSwitchBox.Services;
using System;
using System.Text;
using Microsoft.UI.Xaml.Media;

namespace StormSwitchBox.Views
{
    public sealed partial class TasksPage : Page
    {
        public TasksViewModel ViewModel => App.TasksVM;

        public ObservableCollection<LogMessage> AppLogs => App.Logger.Logs;
        private Action? _langHandler;

        public TasksPage()
        {
            this.InitializeComponent();
            this.NavigationCacheMode = Microsoft.UI.Xaml.Navigation.NavigationCacheMode.Required;
            FormatComboBox.SelectedIndex = App.Settings.Current.SelectedFormatIndex;

            _langHandler = () => App.RunOnUI(ApplyLocalization);

            this.Loaded += (s, e) =>
            {
                if (App.Settings.Current.LogPanelHeight > 50)
                {
                    LogRow.Height = new GridLength(App.Settings.Current.LogPanelHeight);
                }
                App.Localization.LanguageChanged -= _langHandler;
                App.Localization.LanguageChanged += _langHandler;
                ApplyLocalization();
            };

            this.Unloaded += (s, e) =>
            {
                if (_langHandler != null)
                {
                    App.Localization.LanguageChanged -= _langHandler;
                }
            };

            // Перехватываем PointerPressed ДО того, как DataGrid его обработает и изменит Selection
            TasksGrid.AddHandler(Microsoft.UI.Xaml.UIElement.PointerPressedEvent, new Microsoft.UI.Xaml.Input.PointerEventHandler(TasksGrid_PointerPressed), true);

            ApplyLocalization();
        }

        private void LogResizer_DragDelta(object sender, Microsoft.UI.Xaml.Controls.Primitives.DragDeltaEventArgs e)
        {
            double newHeight = LogRow.Height.Value - e.VerticalChange;
            if (newHeight >= 50 && newHeight <= 500)
            {
                LogRow.Height = new GridLength(newHeight);
            }
        }

        private async void LogResizer_DragCompleted(object sender, Microsoft.UI.Xaml.Controls.Primitives.DragCompletedEventArgs e)
        {
            try
            {
                App.Settings.Current.LogPanelHeight = LogRow.Height.Value;
                await App.Settings.SaveAsync();
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[TasksPage] {ex.Message}", LogLevel.Warning);
            }
        }

        private void LogResizerThumb_PointerEntered(object sender, Microsoft.UI.Xaml.Input.PointerRoutedEventArgs e)
        {
            this.ProtectedCursor = Microsoft.UI.Input.InputSystemCursor.Create(Microsoft.UI.Input.InputSystemCursorShape.SizeNorthSouth);
        }

        private void LogResizerThumb_PointerExited(object sender, Microsoft.UI.Xaml.Input.PointerRoutedEventArgs e)
        {
            this.ProtectedCursor = Microsoft.UI.Input.InputSystemCursor.Create(Microsoft.UI.Input.InputSystemCursorShape.Arrow);
        }

        protected override async void OnNavigatedTo(NavigationEventArgs e)
        {
            try
            {
                base.OnNavigatedTo(e);
                if (e.Parameter is TasksStartupArgs startupArgs)
                {
                    // Вызов из контекстного меню: задать тип страницы, добавить файлы и запустить
                    ViewModel.SetPageType(startupArgs.Action);
                    TasksGrid.Visibility = Visibility.Visible;
                    TasksGrid.ItemsSource = ViewModel.Tasks;
                    if (VerifyGrid != null)
                    {
                        VerifyGrid.Visibility = Visibility.Collapsed;
                    }

                    // Применить переданный формат, если он указан
                    if (!string.IsNullOrEmpty(startupArgs.Format))
                    {
                        int formatIndex = startupArgs.Format.Trim().ToUpperInvariant() switch
                        {
                            "NSP" => 0,
                            "NSZ" => 1,
                            "XCI" => 2,
                            "XCZ" => 3,
                            "NUP" => 4,
                            "NSP + NSZ" => 5,
                            "XCI + XCZ" => 6,
                            _ => -1
                        };
                        if (formatIndex >= 0)
                        {
                            FormatComboBox.SelectedIndex = formatIndex;
                        }
                    }
                
                    // Добавить файлы из аргументов командной строки
                    if (startupArgs.Paths.Length > 0)
                    {
                        await ViewModel.AddDroppedFilesBatchAsync(new System.Collections.Generic.List<string>(startupArgs.Paths));
                    
                        // Автоматически запустить обработку
                        if (ViewModel.Tasks.Count > 0)
                        {
                            ViewModel.StartAllTasksCommand.Execute(null);
                        }
                    }
                }
                else if (e.Parameter is string pageType)
                {
                    ViewModel.SetPageType(pageType);
                    if (pageType == "Verify")
                    {
                        TasksGrid.Visibility = Visibility.Collapsed;
                        if (VerifyGrid != null)
                        {
                            VerifyGrid.Visibility = Visibility.Visible;
                            VerifyGrid.ItemsSource = ViewModel.VerifyTasks;
                        }
                    }
                    else
                    {
                        TasksGrid.Visibility = Visibility.Visible;
                        TasksGrid.ItemsSource = ViewModel.Tasks;
                        if (VerifyGrid != null)
                        {
                            VerifyGrid.Visibility = Visibility.Collapsed;
                        }
                    }
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[TasksPage] {ex.Message}", LogLevel.Warning);
            }
        }

        private object? _itemAtPointerPressed;
        private ProcessingTask? _activeDetailTask;

        private void TasksGrid_PointerPressed(object sender, Microsoft.UI.Xaml.Input.PointerRoutedEventArgs e)
        {
            var grid = sender as CommunityToolkit.WinUI.UI.Controls.DataGrid;
            if (grid == null) return;

            var originalSource = e.OriginalSource as FrameworkElement;
            if (originalSource == null) return;

            var row = FindParent<CommunityToolkit.WinUI.UI.Controls.DataGridRow>(originalSource);
            if (row != null && row.DataContext is ProcessingTask rowTask)
            {
                var point = e.GetCurrentPoint(grid);
                if (point.Properties.IsRightButtonPressed)
                {
                    grid.SelectedItem = rowTask;
                    _activeDetailTask = rowTask;
                    UpdateDetailsVisibility();
                    return;
                }

                if (grid.SelectedItem == rowTask)
                {
                    _activeDetailTask = null;
                    grid.SelectedItem = null;
                    UpdateDetailsVisibility();
                    e.Handled = true;
                    return;
                }
            }
            _itemAtPointerPressed = grid.SelectedItem;
        }

        private void DataGrid_Tapped(object sender, Microsoft.UI.Xaml.Input.TappedRoutedEventArgs e)
        {
            // Нажатия на строки обрабатываются в PointerPressed для более надежного переключения
        }

        private void TasksGrid_SelectionChanged(object sender, SelectionChangedEventArgs e)
        {
            var grid = sender as CommunityToolkit.WinUI.UI.Controls.DataGrid;
            if (grid?.SelectedItem is ProcessingTask selectedTask)
            {
                _activeDetailTask = selectedTask;
                UpdateDetailsVisibility();

                // Снимаем выбор с другого грида, чтобы избежать рассинхронизации
                if (grid == TasksGrid && VerifyGrid != null) VerifyGrid.SelectedItem = null;
                if (grid == VerifyGrid && TasksGrid != null) TasksGrid.SelectedItem = null;
            }
            else
            {
                // Если выбор сбросился, проверяем, существует ли еще выбранная задача
                bool stillExists = _activeDetailTask != null && (ViewModel.Tasks.Contains(_activeDetailTask) || ViewModel.VerifyTasks.Contains(_activeDetailTask));
                if (!stillExists)
                {
                    _activeDetailTask = null;
                    UpdateDetailsVisibility();
                }
                else
                {
                    // Сохраняем визуальное выделение в гриде, если оно пропало из-за рендеринга виртуализации
                    if (grid != null && grid.SelectedItem == null && _activeDetailTask != null)
                    {
                        var taskToSelect = _activeDetailTask;
                        App.MainDispatcher?.TryEnqueue(() =>
                        {
                            if (grid.SelectedItem == null && (ViewModel.Tasks.Contains(taskToSelect) || ViewModel.VerifyTasks.Contains(taskToSelect)))
                            {
                                grid.SelectedItem = taskToSelect;
                            }
                        });
                    }
                }
            }
        }

        private void UpdateDetailsVisibility()
        {
            if (_activeDetailTask != null)
            {
                if (NoSelectionPlaceholder != null) NoSelectionPlaceholder.Visibility = Visibility.Collapsed;
                if (DetailsContainer != null)
                {
                    DetailsContainer.Visibility = Visibility.Visible;
                    DetailsContainer.DataContext = _activeDetailTask;
                    if (ParamsColumn != null)
                    {
                        ParamsColumn.Width = _activeDetailTask.Operation == "Verify" ? new GridLength(0) : new GridLength(680);
                    }
                }
                if (DetailsPivot != null) DetailsPivot.SelectedIndex = 1;
            }
            else
            {
                if (NoSelectionPlaceholder != null) NoSelectionPlaceholder.Visibility = Visibility.Visible;
                if (DetailsContainer != null)
                {
                    DetailsContainer.Visibility = Visibility.Collapsed;
                    if (DetailsPivot != null) DetailsPivot.SelectedIndex = 0;
                }
            }
        }

        private ProcessingTask? GetTargetTask(object sender)
        {
            if (sender is FrameworkElement elem)
            {
                if (elem.Tag is ProcessingTask tagTask) return tagTask;
                if (elem.DataContext is ProcessingTask dcTask) return dcTask;
            }
            if (TasksGrid?.SelectedItem is ProcessingTask selTask) return selTask;
            if (VerifyGrid?.SelectedItem is ProcessingTask selVerTask) return selVerTask;
            if (_activeDetailTask != null) return _activeDetailTask;
            return null;
        }

        private void TasksContextFlyout_Opening(object sender, object e)
        {
            var task = TasksGrid?.SelectedItem as ProcessingTask ?? _activeDetailTask;
            if (PauseContextMenuItem != null)
            {
                PauseContextMenuItem.Visibility = (task != null && task.IsRunning && !task.IsPaused) ? Visibility.Visible : Visibility.Collapsed;
            }
            if (ResumeContextMenuItem != null)
            {
                ResumeContextMenuItem.Visibility = (task != null && task.IsRunning && task.IsPaused) ? Visibility.Visible : Visibility.Collapsed;
            }
            if (DeleteSourceContextMenuItem != null)
            {
                DeleteSourceContextMenuItem.IsChecked = task?.DeleteSourceAfterVerify == true;
                DeleteSourceContextMenuItem.IsEnabled = task?.CanChangeDeleteSourceAfterVerify == true;
            }
        }

        private void TaskDeleteSourceCheckBox_Click(object sender, RoutedEventArgs e)
        {
            if (_activeDetailTask != null && sender is CheckBox cb)
            {
                ViewModel.SetTaskDeleteSourceAfterVerify(_activeDetailTask, cb.IsChecked == true);
            }
        }

        private void ToggleTaskDeleteSource_Click(object sender, RoutedEventArgs e)
        {
            var task = GetTargetTask(sender) ?? _activeDetailTask;
            if (task != null)
            {
                ViewModel.SetTaskDeleteSourceAfterVerify(task, !task.DeleteSourceAfterVerify);
            }
        }

        private void CopyLog_Click(object sender, RoutedEventArgs e)
        {
            var task = GetTargetTask(sender);
            if (task != null && !string.IsNullOrEmpty(task.LogDetails))
            {
                var dp = new Windows.ApplicationModel.DataTransfer.DataPackage();
                dp.SetText(task.LogDetails);
                Windows.ApplicationModel.DataTransfer.Clipboard.SetContent(dp);
                App.Logger.Log("Журнал задачи скопирован в буфер обмена.", LogLevel.Info);
            }
        }

                private async void InstallViaDbi_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                var task = GetTargetTask(sender);
                if (task == null) return;

                string targetFile = "";
                string outDir = string.IsNullOrEmpty(task.OutputFolder) ? App.Settings.Current.OutputFolder : task.OutputFolder;
                if (System.IO.Directory.Exists(outDir))
                {
                    var files = System.IO.Directory.GetFiles(outDir, "*.*")
                        .Where(f => f.EndsWith(".nsp", StringComparison.OrdinalIgnoreCase) ||
                                    f.EndsWith(".nsz", StringComparison.OrdinalIgnoreCase) ||
                                    f.EndsWith(".xci", StringComparison.OrdinalIgnoreCase) ||
                                    f.EndsWith(".xcz", StringComparison.OrdinalIgnoreCase))
                        .OrderByDescending(f => System.IO.File.GetLastWriteTimeUtc(f))
                        .ToList();
                    targetFile = files.FirstOrDefault() ?? "";
                }

                if (string.IsNullOrEmpty(targetFile) || !System.IO.File.Exists(targetFile))
                {
                    targetFile = task.InputFiles?.FirstOrDefault(f => System.IO.File.Exists(f)) ?? "";
                }

                if (string.IsNullOrEmpty(targetFile) || !System.IO.File.Exists(targetFile))
                {
                    var noFileDlg = new ContentDialog
                    {
                        Title = "Файл не найден",
                        Content = "Не удалось найти скомпилированный файл игры для установки. Убедитесь, что задача завершена успешно.",
                        CloseButtonText = "ОК",
                        XamlRoot = this.XamlRoot
                    };
                    await noFileDlg.ShowAsync();
                    return;
                }

                if (App.DbiInstall.DetectDbiMtp(out dynamic? mtpFolder, out string statusMsg))
                {
                    var confirmDlg = new ContentDialog
                    {
                        Title = "Установка по USB (DBI MTP)",
                        Content = $"Обнаружена консоль Nintendo Switch!\n\nФайл: {System.IO.Path.GetFileName(targetFile)}\n\nНачать передачу и установку на карту памяти через DBI?",
                        PrimaryButtonText = "Установить",
                        CloseButtonText = "Отмена",
                        DefaultButton = ContentDialogButton.Primary,
                        XamlRoot = this.XamlRoot
                    };

                    var res = await confirmDlg.ShowAsync();
                    if (res == ContentDialogResult.Primary)
                    {
                        try
                        {
                            await App.DbiInstall.InstallViaMtpAsync(targetFile, task, System.Threading.CancellationToken.None);
                        }
                        catch (Exception ex)
                        {
                            var errDlg = new ContentDialog
                            {
                                Title = "Ошибка установки",
                                Content = ex.Message,
                                CloseButtonText = "Закрыть",
                                XamlRoot = this.XamlRoot
                            };
                            await errDlg.ShowAsync();
                        }
                    }
                }
                else
                {
                    string ip = App.DbiInstall.GetLocalIpAddress();
                    string folder = System.IO.Path.GetDirectoryName(targetFile) ?? outDir;
                    App.DbiInstall.StartHttpServer(folder, 8080);

                    var networkDlg = new ContentDialog
                    {
                        Title = "Установка на Switch (DBI)",
                        Content = $"Режим DBI MTP Responder не обнаружен на USB.\n\nЗапущен локальный сетевой сервер для установки по Wi-Fi:\n• URL: http://{ip}:8080/\n• Каталог: {folder}\n\nИнструкция для Switch:\n1. В DBI выберите: «Install title from Web / HTTP».\n2. Введите адрес: http://{ip}:8080/\n3. Выберите игру из списка для установки.",
                        PrimaryButtonText = "Открыть в браузере",
                        CloseButtonText = "Готово",
                        XamlRoot = this.XamlRoot
                    };

                    var res = await networkDlg.ShowAsync();
                    if (res == ContentDialogResult.Primary)
                    {
                        try
                        {
                            System.Diagnostics.Process.Start(new System.Diagnostics.ProcessStartInfo
                            {
                                FileName = "http://localhost:8080/",
                                UseShellExecute = true
                            });
                        }
                        catch { }
                    }
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[TasksPage] {ex.Message}", LogLevel.Warning);
            }
        }

        private void OpenOutputFolder_Click(object sender, RoutedEventArgs e)
        {
            var task = GetTargetTask(sender);
            if (task == null) return;

            string folderToOpen = task.OutputFolder;
            if (string.IsNullOrEmpty(folderToOpen) || !System.IO.Directory.Exists(folderToOpen))
            {
                folderToOpen = App.Settings.Current.OutputFolder;
            }

            if (!string.IsNullOrEmpty(folderToOpen) && System.IO.Directory.Exists(folderToOpen))
            {
                try
                {
                    System.Diagnostics.Process.Start(new System.Diagnostics.ProcessStartInfo
                    {
                        FileName = folderToOpen,
                        UseShellExecute = true
                    });
                }
                catch (Exception ex)
                {
                    App.Logger.Log($"Не удалось открыть папку: {ex.Message}", LogLevel.Warning);
                }
            }
        }

        [System.Runtime.InteropServices.DllImport("user32.dll")]
        private static extern IntPtr GetActiveWindow();

        private void InitializePicker(object picker)
        {
            IntPtr hwnd = IntPtr.Zero;
            try
            {
                if (App.MainWindow != null)
                {
                    hwnd = WinRT.Interop.WindowNative.GetWindowHandle(App.MainWindow);
                }
            }
            catch { }

            if (hwnd == IntPtr.Zero)
            {
                hwnd = GetActiveWindow();
            }
            WinRT.Interop.InitializeWithWindow.Initialize(picker, hwnd);
        }

        private async void AddFiles_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                var picker = new Windows.Storage.Pickers.FileOpenPicker();
                picker.SuggestedStartLocation = Windows.Storage.Pickers.PickerLocationId.Desktop;
                picker.FileTypeFilter.Add(".nsp");
                picker.FileTypeFilter.Add(".nsz");
                picker.FileTypeFilter.Add(".nup");
                picker.FileTypeFilter.Add(".xci");
                picker.FileTypeFilter.Add(".xcz");
                picker.FileTypeFilter.Add(".nro");
                picker.FileTypeFilter.Add(".bcci");
                picker.FileTypeFilter.Add(".bcxi");
                picker.FileTypeFilter.Add(".bcia");
                picker.FileTypeFilter.Add(".3ds");
                picker.FileTypeFilter.Add(".cci");
                picker.FileTypeFilter.Add(".cia");
                picker.FileTypeFilter.Add(".cxi");
                picker.FileTypeFilter.Add(".cfa");
                picker.FileTypeFilter.Add(".app");
                picker.FileTypeFilter.Add(".3dsx");
                picker.FileTypeFilter.Add(".elf");
                picker.FileTypeFilter.Add(".axf");
                picker.FileTypeFilter.Add(".artic");
                picker.FileTypeFilter.Add(".zcci");
                picker.FileTypeFilter.Add(".zcxi");
                picker.FileTypeFilter.Add(".zcia");
                picker.FileTypeFilter.Add(".z3dsx");
                picker.FileTypeFilter.Add(".z3ds");
                picker.FileTypeFilter.Add(".zip");
                picker.FileTypeFilter.Add(".rar");
                picker.FileTypeFilter.Add(".7z");
                picker.FileTypeFilter.Add(".npdm");
                picker.FileTypeFilter.Add(".nso");
                picker.FileTypeFilter.Add(".nacp");
                picker.FileTypeFilter.Add(".nca");
                picker.FileTypeFilter.Add(".ncz");
                picker.FileTypeFilter.Add(".nup");

                InitializePicker(picker);

                var files = await picker.PickMultipleFilesAsync();
                if (files != null && files.Count > 0)
                {
                    int initialCount = ViewModel.Tasks.Count;
                    var paths = files.Select(file => file.Path).ToList();
                    await ViewModel.AddDroppedFilesBatchAsync(paths);
                    var newTasks = ViewModel.Tasks.Skip(initialCount).ToList();
                    if (newTasks.Count > 0)
                    {
                        await CheckExistingFilesAsync(newTasks);
                    }
                }
            }
            catch (Exception ex)
            {
                App.Logger.Log("Ошибка при выборе файлов: " + ex.Message, LogLevel.Error);
            }
        }

        private async void AddFolder_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                var folderPath = await SystemDialogService.OpenFolderDialogAsync("Выберите папку для добавления файлов");
                if (!string.IsNullOrWhiteSpace(folderPath) && Directory.Exists(folderPath))
                {
                    int initialCount = ViewModel.Tasks.Count;
                    await ViewModel.AddDroppedFilesBatchAsync(new List<string> { folderPath });
                    var newTasks = ViewModel.Tasks.Skip(initialCount).ToList();
                    if (newTasks.Count > 0)
                    {
                        await CheckExistingFilesAsync(newTasks);
                    }
                }
            }
            catch (Exception ex)
            {
                App.Logger.Log("Ошибка при выборе папки: " + ex.Message, LogLevel.Error);
            }
        }

        private DateTime _lastLogAutoScrollUtc = DateTime.MinValue;
        private Microsoft.UI.Dispatching.DispatcherQueueTimer? _taskSearchDebounceTimer;

        private void TaskLogTextBlock_SizeChanged(object sender, SizeChangedEventArgs e)
        {
            var now = DateTime.UtcNow;
            if ((now - _lastLogAutoScrollUtc).TotalMilliseconds < 150)
                return;

            if (sender is FrameworkElement fe && FindParent<ScrollViewer>(fe) is ScrollViewer sv)
            {
                // Авто-скролл без анимации и только когда пользователь уже у низа (или лог короткий)
                if (sv.ScrollableHeight < 400 || sv.VerticalOffset >= sv.ScrollableHeight - 80)
                {
                    _lastLogAutoScrollUtc = now;
                    sv.ChangeView(null, sv.ScrollableHeight, null, true);
                }
            }
        }

        private static T? FindParent<T>(DependencyObject? child) where T : DependencyObject
        {
            if (child == null) return null;
            DependencyObject? parentObject = VisualTreeHelper.GetParent(child);
            if (parentObject == null) return null;
            if (parentObject is T parent) return parent;
            return FindParent<T>(parentObject);
        }

        // ===== Видимость столбцов =====
        private void ColumnVisibility_Checked(object sender, RoutedEventArgs e)
        {
            if (sender is CheckBox cb && int.TryParse(cb.Tag?.ToString(), out int colIndex))
            {
                if (TasksGrid != null && colIndex >= 0 && colIndex < TasksGrid.Columns.Count)
                {
                    TasksGrid.Columns[colIndex].Visibility = Visibility.Visible;
                }
            }
        }

        private void ColumnVisibility_Unchecked(object sender, RoutedEventArgs e)
        {
            if (sender is CheckBox cb && int.TryParse(cb.Tag?.ToString(), out int colIndex))
            {
                if (TasksGrid != null && colIndex >= 0 && colIndex < TasksGrid.Columns.Count)
                {
                    TasksGrid.Columns[colIndex].Visibility = Visibility.Collapsed;
                }
            }
        }

        // ===== Свернуть все =====
        private void CollapseAll_Click(object sender, RoutedEventArgs e)
        {
            _activeDetailTask = null;
            UpdateDetailsVisibility();
            if (TasksGrid != null) TasksGrid.SelectedItem = null;
            if (VerifyGrid != null) VerifyGrid.SelectedItem = null;
        }

        private void TrayBackgroundButton_Click(object sender, RoutedEventArgs e)
        {
            if (App.MainWindow is MainWindow mw)
            {
                mw.MinimizeToTray();
            }
        }

        // ===== Фильтрация таблицы =====
        private void TaskSearchBox_TextChanged(object sender, TextChangedEventArgs e)
        {
            if (_taskSearchDebounceTimer == null)
            {
                _taskSearchDebounceTimer = DispatcherQueue.CreateTimer();
                _taskSearchDebounceTimer.Interval = TimeSpan.FromMilliseconds(150);
                _taskSearchDebounceTimer.IsRepeating = false;
                _taskSearchDebounceTimer.Tick += (_, _) => ApplyTaskFilters();
            }
            _taskSearchDebounceTimer.Stop();
            _taskSearchDebounceTimer.Start();
        }
        private void TaskOpFilter_Changed(object sender, SelectionChangedEventArgs e) => ApplyTaskFilters();

        private void ApplyTaskFilters()
        {
            string search = TaskSearchBox?.Text?.Trim().ToLower() ?? "";
            string opFilter = (TaskOpFilter?.SelectedItem as ComboBoxItem)?.Tag?.ToString() ?? "";

            if (string.IsNullOrEmpty(search) && string.IsNullOrEmpty(opFilter))
            {
                TasksGrid.ItemsSource = ViewModel.Tasks;
                return;
            }

            var filtered = new System.Collections.Generic.List<ProcessingTask>();
            foreach (var task in ViewModel.Tasks)
            {
                bool visible = true;
                if (!string.IsNullOrEmpty(search))
                {
                    bool matchName = (task.OutputFileName ?? "").ToLower().Contains(search);
                    bool matchOp = (task.OperationDisplay ?? "").ToLower().Contains(search);
                    visible = matchName || matchOp;
                }
                if (visible && !string.IsNullOrEmpty(opFilter))
                    visible = string.Equals(task.Operation, opFilter, System.StringComparison.OrdinalIgnoreCase);
                if (visible) filtered.Add(task);
            }
            TasksGrid.ItemsSource = filtered;
        }

        // ===== Переключение платформы =====
        private void PlatformToggle_Click(object sender, RoutedEventArgs e)
        {
            ViewModel.TogglePlatform();
        }

        // ===== Смена формата Switch =====
        private void FormatComboBox_SelectionChanged(object sender, SelectionChangedEventArgs e)
        {
            if (sender is ComboBox cb && cb.SelectedItem is ComboBoxItem item)
            {
                string format = item.Content?.ToString() ?? "NSZ";
                ViewModel.SelectedFormat = format;
                ViewModel.SelectedFormatIndex = cb.SelectedIndex;
                App.Settings.Current.SelectedFormatIndex = cb.SelectedIndex;
                _ = App.Settings.SaveAsync();
            }
        }

        // ===== Смена формата 3DS =====
        private void FormatComboBox3ds_SelectionChanged(object sender, SelectionChangedEventArgs e)
        {
            if (sender is ComboBox cb && cb.SelectedItem is ComboBoxItem item)
            {
                string format = item.Tag?.ToString() ?? item.Content?.ToString() ?? "BCCI";
                ViewModel.SelectedFormatIndex3ds = cb.SelectedIndex;
                App.Settings.Current.SelectedFormatIndex3ds = cb.SelectedIndex;
                App.Settings.Current.DefaultFormat3ds = format;
                _ = App.Settings.SaveAsync();
            }
        }

        private void Format3dsGuideFlyout_Opening(object sender, object e)
        {
            if (Format3dsGuideTextBlock != null)
            {
                bool isRu = string.Equals(App.Localization?.CurrentLanguage, "ru", StringComparison.OrdinalIgnoreCase);
                Format3dsGuideTextBlock.Text = ThreeDsFormatCatalog.BuildFullGuideText(isRu);
            }
        }

                // ===== Пауза задачи =====
        private void PauseTask_Click(object sender, RoutedEventArgs e)
        {
            var task = GetTargetTask(sender);
            if (task != null)
            {
                (DataContext as TasksViewModel ?? App.TasksVM)?.PauseTask(task);
                App.Logger.Log($"[Задачник] Задача поставлена на паузу: {task.GameName}", LogLevel.Info);
            }
        }

        // ===== Возобновление задачи =====
        private void ResumeTask_Click(object sender, RoutedEventArgs e)
        {
            var task = GetTargetTask(sender);
            if (task != null)
            {
                (DataContext as TasksViewModel ?? App.TasksVM)?.ResumeTask(task);
                App.Logger.Log($"[Задачник] Задача возобновлена: {task.GameName}", LogLevel.Info);
            }
        }

// ===== Отмена задачи =====
        private void CancelTask_Click(object sender, RoutedEventArgs e)
        {
            var task = GetTargetTask(sender);
            if (task != null)
            {
                task.Cancel();
                App.Logger.Log($"Задача отменена пользователем: {task.OutputFileName}", LogLevel.Warning);
                App.RunOnUI(() =>
                {
                    task.Status = "Отменено";
                    task.Speed = "";
                    task.LogDetails += "\n⚠️ [Пользователь] Обработка задачи была принудительно отменена.";
                });
            }
        }

        // ===== Редактирование иконки и названия игры =====
        private void SetBuildMode_Smart_Click(object sender, RoutedEventArgs e)
        {
            var task = GetTargetTask(sender);
            if (task != null)
            {
                task.BuildMode = 0;
                App.Logger.Log($"[Task] {task.GameName}: режим сборки изменен на 'Умный режим (Авто)'");
                App.RunOnUI(() => task.LogDetails += "\n⚙️ [Режим сборки] Установлен 'Умный режим (Авто)'");
            }
        }

        private void SetBuildMode_HardPatch_Click(object sender, RoutedEventArgs e)
        {
            var task = GetTargetTask(sender);
            if (task != null)
            {
                task.BuildMode = 1;
                App.Logger.Log($"[Task] {task.GameName}: режим сборки изменен на 'Принудительный HardPatch (Монолит)'");
                App.RunOnUI(() => task.LogDetails += "\n⚙️ [Режим сборки] Установлен 'Принудительный HardPatch (Монолитный RomFS)'");
            }
        }

        private void SetBuildMode_MultiContent_Click(object sender, RoutedEventArgs e)
        {
            var task = GetTargetTask(sender);
            if (task != null)
            {
                task.BuildMode = 2;
                App.Logger.Log($"[Task] {task.GameName}: режим сборки изменен на 'Прямой Multi-Content (Сшивание 1G+1U)'");
                App.RunOnUI(() => task.LogDetails += "\n⚙️ [Режим сборки] Установлен 'Прямой Multi-Content (Сшивание 1G+1U)'");
            }
        }

        // ===== Редактирование иконки и названия игры =====
        private async void EditMetadata_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                var task = GetTargetTask(sender);

                if (task == null)
                {
                    App.Logger.Log("Выберите задачу для редактирования метаданных.", LogLevel.Warning);
                    return;
                }

                string? sourceFile = task.InputFiles?.FirstOrDefault(f => System.IO.File.Exists(f) &&
                    (f.EndsWith(".nsp", StringComparison.OrdinalIgnoreCase) || 
                     f.EndsWith(".nsz", StringComparison.OrdinalIgnoreCase) || 
                     f.EndsWith(".xci", StringComparison.OrdinalIgnoreCase) ||
                     f.EndsWith(".xcz", StringComparison.OrdinalIgnoreCase) ||
                     Nintendo3dsService.Is3dsExtension(Path.GetExtension(f))));

                string? builtOutputFile = null;
                if (!string.IsNullOrWhiteSpace(task.OutputFolder) && !string.IsNullOrWhiteSpace(task.OutputFileName))
                {
                    string[] candidateExts = new[] { task.GetPrimaryExtension(), ".nsz", ".nsp", ".xci", ".xcz", ".bcci", ".bcxi", ".bcia", ".zcci", ".zcxi", ".zcia", ".z3dsx", ".z3ds", ".cci", ".3ds", ".cxi", ".cia", ".3dsx", ".app" };
                    foreach (var ext in candidateExts.Distinct(StringComparer.OrdinalIgnoreCase))
                    {
                        string candidatePath = Path.Combine(task.OutputFolder, task.OutputFileName + ext);
                        if (File.Exists(candidatePath))
                        {
                            builtOutputFile = candidatePath;
                            break;
                        }
                    }
                }

                if (string.IsNullOrEmpty(builtOutputFile) &&
                    task.InputFiles != null &&
                    task.InputFiles.Count == 1 &&
                    !string.IsNullOrEmpty(sourceFile) &&
                    File.Exists(sourceFile) &&
                    !string.IsNullOrWhiteSpace(task.OutputFolder))
                {
                    string srcDir = (Path.GetDirectoryName(sourceFile) ?? string.Empty).TrimEnd('\\', '/');
                    string outDir = task.OutputFolder.TrimEnd('\\', '/');
                    if (string.Equals(srcDir, outDir, StringComparison.OrdinalIgnoreCase))
                    {
                        string srcExt = Path.GetExtension(sourceFile);
                        string primaryExt = task.GetPrimaryExtension();
                        bool statusReady = !string.IsNullOrEmpty(task.Status) &&
                                           task.Status.StartsWith("Готово", StringComparison.OrdinalIgnoreCase);
                        if (statusReady || string.Equals(srcExt, primaryExt, StringComparison.OrdinalIgnoreCase))
                        {
                            builtOutputFile = sourceFile;
                        }
                    }
                }

                if (string.IsNullOrEmpty(sourceFile) && !string.IsNullOrEmpty(builtOutputFile))
                {
                    sourceFile = builtOutputFile;
                }

                string rawLabel = !string.IsNullOrWhiteSpace(task.GameName) ? task.GameName : task.OutputFileName;
                string cleanFallbackTitle = RuTrackerModService.ExtractCleanGameTitleFromFilePath(rawLabel);
                if (string.IsNullOrWhiteSpace(cleanFallbackTitle)) cleanFallbackTitle = rawLabel;

                string resolvedTid = !string.IsNullOrWhiteSpace(task.TitleId) ? task.TitleId : RuTrackerModService.ExtractTitleId(rawLabel);
                if (resolvedTid.Length == 16 && !resolvedTid.EndsWith("000", StringComparison.OrdinalIgnoreCase))
                {
                    resolvedTid = resolvedTid.Substring(0, 13) + "000";
                }

                string resolvedVersion = "1.0.0";
                var verMatch = System.Text.RegularExpressions.Regex.Match(rawLabel, @"\((?<dv>\d+\.\d+(?:\.\d+)?)\s*-\s*\d+");
                if (verMatch.Success)
                {
                    resolvedVersion = verMatch.Groups["dv"].Value;
                }

                string resolvedPublisher = task.Operation == "Homebrew" ? "Homebrew Developer" : "Nintendo";
                if (!string.IsNullOrEmpty(resolvedTid) && App.TitleDb != null && App.TitleDb.TryGetTitleInfo(resolvedTid, out var dbEntry) && dbEntry != null)
                {
                    if (!string.IsNullOrWhiteSpace(dbEntry.Name))
                        cleanFallbackTitle = dbEntry.Name.Trim();
                    if (!string.IsNullOrWhiteSpace(dbEntry.Publisher) && !string.IsNullOrWhiteSpace(dbEntry.Developer) &&
                        !string.Equals(dbEntry.Publisher.Trim(), dbEntry.Developer.Trim(), StringComparison.OrdinalIgnoreCase))
                    {
                        resolvedPublisher = $"{dbEntry.Publisher.Trim()} / {dbEntry.Developer.Trim()}";
                    }
                    else if (!string.IsNullOrWhiteSpace(dbEntry.Publisher))
                    {
                        resolvedPublisher = dbEntry.Publisher.Trim();
                    }
                    else if (!string.IsNullOrWhiteSpace(dbEntry.Developer))
                    {
                        resolvedPublisher = dbEntry.Developer.Trim();
                    }
                }

                byte[]? cachedIcon = null;
                try
                {
                    string iconsDir = HistoryService.GetIconsDirectory();
                    var iconCandidates = new List<string>();
                    if (!string.IsNullOrWhiteSpace(task.GroupId))
                        iconCandidates.Add(Path.Combine(iconsDir, $"{task.GroupId}.png"));
                    if (!string.IsNullOrWhiteSpace(resolvedTid))
                    {
                        iconCandidates.Add(Path.Combine(iconsDir, $"{resolvedTid}.png"));
                        iconCandidates.Add(Path.Combine(iconsDir, $"{TasksViewModel.GetTitleGroupPrefix(resolvedTid)}.png"));
                    }
                    foreach (var ic in iconCandidates)
                    {
                        if (File.Exists(ic))
                        {
                            cachedIcon = File.ReadAllBytes(ic);
                            if (cachedIcon.Length > 0) break;
                        }
                    }
                }
                catch { }

                GameMetadataEditModel? model = task.CustomMetadata ?? task.RuTrackerPayload?.CustomMetadata;
                if (model == null)
                {
                    if (!string.IsNullOrEmpty(sourceFile) && System.IO.File.Exists(sourceFile))
                    {
                        if (task.Is3dsTask || Nintendo3dsService.Is3dsExtension(Path.GetExtension(sourceFile)))
                        {
                            var info3ds = App.Nintendo3ds.Parse3dsFile(sourceFile);
                            model = new GameMetadataEditModel
                            {
                                SourceFilePath = sourceFile,
                                TitleId = !string.IsNullOrEmpty(info3ds?.TitleId) ? info3ds.TitleId : resolvedTid,
                                Version = !string.IsNullOrEmpty(info3ds?.Version) ? info3ds.Version : resolvedVersion,
                                TitleNameEnglish = !string.IsNullOrEmpty(info3ds?.GameName) ? info3ds.GameName : cleanFallbackTitle,
                                TitleNameRussian = !string.IsNullOrEmpty(info3ds?.GameName) ? info3ds.GameName : cleanFallbackTitle,
                                Publisher = !string.IsNullOrEmpty(info3ds?.Publisher) ? info3ds.Publisher : resolvedPublisher,
                                OriginalIconBytes = info3ds?.IconBytes ?? cachedIcon
                            };
                        }
                        else
                        {
                            model = await App.ControlEditor.ExtractMetadataAsync(sourceFile);
                        }
                    }

                    if (model == null)
                    {
                        model = new GameMetadataEditModel
                        {
                            SourceFilePath = sourceFile ?? task.InputFiles?.FirstOrDefault() ?? "",
                            TitleId = !string.IsNullOrEmpty(resolvedTid) ? resolvedTid : "0100000000000000",
                            TitleNameEnglish = cleanFallbackTitle,
                            TitleNameRussian = cleanFallbackTitle,
                            Publisher = resolvedPublisher,
                            Version = resolvedVersion,
                            OriginalIconBytes = cachedIcon
                        };
                    }
                }

                // Дообогащаем модель, если в ней остались плейсхолдеры или длинное имя файла с тегами
                if (string.IsNullOrWhiteSpace(model.TitleId) || model.TitleId == "0100000000000000")
                {
                    if (!string.IsNullOrWhiteSpace(resolvedTid))
                        model.TitleId = resolvedTid;
                }
                if (string.IsNullOrWhiteSpace(model.Version) || model.Version == "1.0.0")
                {
                    if (!string.IsNullOrWhiteSpace(resolvedVersion) && resolvedVersion != "1.0.0")
                        model.Version = resolvedVersion;
                }
                if (string.IsNullOrWhiteSpace(model.Publisher) || model.Publisher == "Nintendo")
                {
                    if (!string.IsNullOrWhiteSpace(resolvedPublisher) && resolvedPublisher != "Nintendo")
                        model.Publisher = resolvedPublisher;
                }
                if (model.TitleNameEnglish == rawLabel && rawLabel != cleanFallbackTitle)
                    model.TitleNameEnglish = cleanFallbackTitle;
                if (model.TitleNameRussian == rawLabel && rawLabel != cleanFallbackTitle)
                    model.TitleNameRussian = cleanFallbackTitle;
                if ((model.OriginalIconBytes == null || model.OriginalIconBytes.Length == 0) && cachedIcon != null && cachedIcon.Length > 0)
                    model.OriginalIconBytes = cachedIcon;

                model.Is3ds = task.Is3dsTask || (sourceFile != null && Nintendo3dsService.Is3dsExtension(Path.GetExtension(sourceFile)));
                model.HasRomFs = task.HasRomFs != "-";
                model.HasExeFs = task.HasExeFs != "-";
                model.ModNameRomFs = task.ModNameRomFs;
                model.ModNameExeFs = task.ModNameExeFs;

                var dialog = new Dialogs.ControlEditorDialog(model);
                var result = await dialog.ShowAsync();
                if (result == ContentDialogResult.Primary)
                {
                    task.CustomMetadata = model;
                    if (task.RuTrackerPayload != null)
                        task.RuTrackerPayload.CustomMetadata = model;
                    task.ModNameRomFs = model.ModNameRomFs;
                    task.ModNameExeFs = model.ModNameExeFs;

                    string newTitle = !string.IsNullOrEmpty(model.TitleNameRussian) ? model.TitleNameRussian : model.TitleNameEnglish;
                    if (!string.IsNullOrEmpty(newTitle) && string.IsNullOrEmpty(task.OutputFileName))
                    {
                        task.OutputFileName = newTitle;
                    }

                    byte[]? activeIconBytes = model.CustomIconBytes ?? model.OriginalIconBytes;
                    if (activeIconBytes != null && activeIconBytes.Length > 0)
                    {
                        using var ms = new System.IO.MemoryStream(activeIconBytes);
                        var bmp = new Microsoft.UI.Xaml.Media.Imaging.BitmapImage { DecodePixelWidth = 96, DecodePixelType = Microsoft.UI.Xaml.Media.Imaging.DecodePixelType.Logical };
                        bmp.SetSource(ms.AsRandomAccessStream());
                        task.GameIcon = bmp;

                        try
                        {
                            string iconsDir = HistoryService.GetIconsDirectory();
                            if (!string.IsNullOrEmpty(task.GroupId))
                            {
                                File.WriteAllBytes(Path.Combine(iconsDir, $"{task.GroupId}.png"), activeIconBytes);
                            }
                            if (!string.IsNullOrEmpty(model.TitleId) && model.TitleId != "0100000000000000")
                            {
                                File.WriteAllBytes(Path.Combine(iconsDir, $"{model.TitleId}.png"), activeIconBytes);
                            }
                        }
                        catch { }
                    }

                    // Если контейнер уже собран на диске (задача завершена), сразу вшиваем обновлённые NACP + иконку в готовый файл!
                    if (!string.IsNullOrEmpty(builtOutputFile) && File.Exists(builtOutputFile) && !task.IsRunning)
                    {
                        string targetContainer = builtOutputFile;
                        _ = Task.Run(async () =>
                        {
                            try
                            {
                                App.RunOnUI(() =>
                                {
                                    task.Status = "Обновление NACP...";
                                    task.LogDetails += $"\n🎨 [ControlEditor] Вшивание обновлённых метаданных (EN: «{model.TitleNameEnglish}», RU: «{model.TitleNameRussian}», Издатель: «{model.Publisher}») в {Path.GetFileName(targetContainer)}...\n";
                                });

                                bool patched;
                                if (model.Is3ds)
                                {
                                    patched = IconBadgeStudioService.Patch3dsSmdhInPlace(targetContainer, model);
                                }
                                else
                                {
                                    patched = await App.ControlEditor.ApplyCustomMetadataAsync(model, targetContainer, task, CancellationToken.None);
                                }

                                App.RunOnUI(() =>
                                {
                                    task.Status = patched ? "Готово" : "Готово (без патча NACP)";
                                    if (patched)
                                        task.LogDetails += $"✅ [ControlEditor] Иконка и названия NACP успешно обновлены в {Path.GetFileName(targetContainer)}!\n";
                                });
                                if (patched)
                                {
                                    App.NotifyCatalogFileUpdated(targetContainer);
                                }
                            }
                            catch (Exception ex)
                            {
                                App.Logger.Log($"[ControlEditor] Ошибка применения метаданных к готовому файлу: {ex.Message}", LogLevel.Warning);
                            }
                        });
                    }

                    App.Logger.Log($"Кастомные метаданные сохранены для задачи: {task.GameName}", LogLevel.Success);
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[TasksPage] {ex.Message}", LogLevel.Warning);
            }
        }

        // ===== Удаление задачи =====
        private void DeleteTask_Click(object sender, RoutedEventArgs e)
        {
            var task = GetTargetTask(sender);

            if (task != null && !task.IsRunning)
            {
                ViewModel.DeleteTaskCommand.Execute(task);
            }
        }

        // ===== Список файлов (широкий диалог с бэйджами) =====
        private async void FilesCount_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                if (sender is Button btn && btn.Tag is ProcessingTask task)
                {
                    var displayItems = (task.InputFiles != null && task.InputFiles.Count > 0)
                        ? task.InputFiles
                        : task.FilesList;

                    if (displayItems == null || displayItems.Count == 0) return;

                    var stackPanel = new StackPanel
                    {
                        Spacing = 8,
                        Margin = new Thickness(0, 4, 16, 16)
                    };

                    foreach (var itemPath in displayItems)
                    {
                        string fileName = System.IO.Path.GetFileName(itemPath);
                        var (label, bgBrushHex, fgBrushHex) = ClassifyFileForUi(fileName, itemPath);

                        string displayText;
                        if (System.IO.Directory.Exists(itemPath))
                        {
                            var (folderSize, fileCount) = await System.Threading.Tasks.Task.Run(() =>
                            {
                                long sz = StormToolResolver.CalculateDirectorySize(itemPath);
                                int cnt = 0;
                                try { cnt = System.IO.Directory.EnumerateFiles(itemPath, "*", System.IO.SearchOption.AllDirectories).Count(); } catch { }
                                return (sz, cnt);
                            });

                            string normPath = itemPath.Replace('/', '\\');
                            int atmoIdx = normPath.IndexOf(@"atmosphere\contents", StringComparison.OrdinalIgnoreCase);
                            string dirLabel = atmoIdx >= 0 ? normPath.Substring(atmoIdx) : fileName;

                            displayText = $"{dirLabel}  •  {ProcessingTask.FormatSize(folderSize)} ({fileCount} файлов)";
                        }
                        else if (System.IO.File.Exists(itemPath))
                        {
                            long fSize = 0;
                            try { fSize = new System.IO.FileInfo(itemPath).Length; } catch { }
                            displayText = $"{fileName}  •  {ProcessingTask.FormatSize(fSize)}";
                        }
                        else
                        {
                            displayText = fileName;
                        }

                        var rowGrid = new Grid
                        {
                            ColumnDefinitions =
                            {
                                new ColumnDefinition { Width = GridLength.Auto },
                                new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) }
                            },
                            Margin = new Thickness(0, 2, 0, 2)
                        };

                        var badgeBorder = new Border
                        {
                            Background = new Microsoft.UI.Xaml.Media.SolidColorBrush(ParseColor(bgBrushHex)),
                            CornerRadius = new CornerRadius(4),
                            Padding = new Thickness(8, 3, 8, 3),
                            Margin = new Thickness(0, 0, 12, 0),
                            VerticalAlignment = VerticalAlignment.Center
                        };

                        var badgeText = new TextBlock
                        {
                            Text = label,
                            Foreground = new Microsoft.UI.Xaml.Media.SolidColorBrush(ParseColor(fgBrushHex)),
                            FontSize = 11,
                            FontWeight = Microsoft.UI.Text.FontWeights.Bold
                        };
                        badgeBorder.Child = badgeText;
                        Grid.SetColumn(badgeBorder, 0);

                        var fileNameText = new TextBlock
                        {
                            Text = displayText,
                            FontFamily = new Microsoft.UI.Xaml.Media.FontFamily("Consolas"),
                            FontSize = 13,
                            VerticalAlignment = VerticalAlignment.Center,
                            IsTextSelectionEnabled = true,
                            TextWrapping = TextWrapping.Wrap
                        };
                        Grid.SetColumn(fileNameText, 1);

                        rowGrid.Children.Add(badgeBorder);
                        rowGrid.Children.Add(fileNameText);

                        stackPanel.Children.Add(rowGrid);
                    }

                    var scrollViewer = new ScrollViewer
                    {
                        MaxHeight = 680,
                        Padding = new Thickness(0, 0, 16, 20),
                        VerticalScrollBarVisibility = ScrollBarVisibility.Auto,
                        HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled,
                        Content = stackPanel
                    };

                    var dialog = new ContentDialog
                    {
                        Title = $"Список файлов ({displayItems.Count})",
                        CloseButtonText = "Закрыть",
                        XamlRoot = this.XamlRoot,
                        MinWidth = 1425,
                        MaxWidth = 1725,
                        Content = scrollViewer
                    };

                    await dialog.ShowAsync();
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[TasksPage] {ex.Message}", LogLevel.Warning);
            }
        }

        private static long CalculateFolderSize(string folderPath)
        {
            return StormToolResolver.CalculateDirectorySize(folderPath);
        }

        private static (string Label, string BgHex, string FgHex) ClassifyFileForUi(string fileName, string fullPath)
        {
            if (System.IO.Directory.Exists(fullPath))
            {
                string dirName = System.IO.Path.GetFileName(fullPath).ToLowerInvariant();
                if (dirName == "romfs" || fullPath.Contains("romfs", StringComparison.OrdinalIgnoreCase))
                    return ("RomFS", "#16A085", "#FFFFFF");
                if (dirName == "exefs" || fullPath.Contains("exefs", StringComparison.OrdinalIgnoreCase))
                    return ("ExeFS", "#2C3E50", "#FFFFFF");
                if (dirName == "save" || dirName == "saves" || dirName == "savedata" || dirName == "save_data" || dirName == "checkpoint" || dirName == "jksv" || dirName == "edizon")
                    return ("СОХРАНЕНИЯ", "#E67E22", "#FFFFFF");
                return ("ПАПКА ДАННЫХ", "#8E44AD", "#FFFFFF");
            }

            long sizeBytes = 0;
            try { if (System.IO.File.Exists(fullPath)) sizeBytes = new System.IO.FileInfo(fullPath).Length; } catch { }

            string ext = System.IO.Path.GetExtension(fullPath).ToLowerInvariant();

            if (ext == ".nro" || ext == ".ovl" || ext == ".elf")
            {
                return ("HOMEBREW", "#9B59B6", "#FFFFFF");
            }
            if (ext == ".ini" || ext == ".cfg" || ext == ".json" || ext == ".txt" || ext == ".xml")
            {
                return ("КОНФИГ", "#7F8C8D", "#FFFFFF");
            }
            if (ext == ".rpf" || ext == ".mpq" || ext == ".wad" || ext == ".pk3" || ext == ".pak" || ext == ".dat" || ext == ".bin" || ext == ".rom" || ext == ".iso" || ext == ".chd")
            {
                return ("РЕСУРСЫ", "#16A085", "#FFFFFF");
            }

            // Пакетные игровые форматы (Switch / 3DS)
            string tid = "";
            var match = System.Text.RegularExpressions.Regex.Match(fileName, @"\[([0-9A-Fa-f]{16})\]");
            if (match.Success) tid = match.Groups[1].Value.ToUpperInvariant();

            bool isDlc = (!string.IsNullOrEmpty(tid) && tid.Length == 16 && !tid.EndsWith("000") && !tid.EndsWith("800")) ||
                         ((ext == ".nsp" || ext == ".nsz" || ext == ".xci" || ext == ".xcz" || ext == ".cia" || ext == ".3ds" || ext == ".zcia" || ext == ".zcci") &&
                          (fileName.Contains("DLC", StringComparison.OrdinalIgnoreCase) || fileName.Contains("AddOn", StringComparison.OrdinalIgnoreCase)));

            if (isDlc)
            {
                if ((sizeBytes > 0 && sizeBytes < 1024 * 1024) || fileName.Contains("Unlock", StringComparison.OrdinalIgnoreCase))
                {
                    return ("РАЗБЛОКИРОВЩИК", "#D35400", "#FFFFFF");
                }
                return ("ДОПОЛНЕНИЕ", "#8E44AD", "#FFFFFF");
            }

            bool isPatch = (!string.IsNullOrEmpty(tid) && tid.Length == 16 && tid.EndsWith("800")) ||
                           (fileName.Contains("[v") && !fileName.Contains("[v0]")) ||
                           fileName.Contains("Update", StringComparison.OrdinalIgnoreCase) ||
                           fileName.Contains("Patch", StringComparison.OrdinalIgnoreCase);

            if (isPatch)
            {
                return ("ОБНОВЛЕНИЕ", "#2980B9", "#FFFFFF");
            }

            return ("ИГРА", "#27AE60", "#FFFFFF");
        }

        private static Windows.UI.Color ParseColor(string hex)
        {
            hex = hex.TrimStart('#');
            byte a = 255;
            byte r = Convert.ToByte(hex.Substring(0, 2), 16);
            byte g = Convert.ToByte(hex.Substring(2, 2), 16);
            byte b = Convert.ToByte(hex.Substring(4, 2), 16);
            return Windows.UI.Color.FromArgb(a, r, g, b);
        }

        private static Windows.UI.Color fgHexToColor(string hex)
        {
            return ParseColor(hex);
        }

        // ===== Выходная папка - Drag-and-Drop на TextBox =====
        private void OutputFolder_DragOver(object sender, DragEventArgs e)
        {
            e.AcceptedOperation = Windows.ApplicationModel.DataTransfer.DataPackageOperation.Copy;
            e.DragUIOverride.Caption = "Установить выходную папку";
            e.Handled = true;
        }

        private async void OutputFolder_Drop(object sender, DragEventArgs e)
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
                        // Если перетащили файл - берем его директорию
                        if (System.IO.File.Exists(path))
                            path = System.IO.Path.GetDirectoryName(path) ?? path;

                        if (sender is TextBox textBox)
                        {
                            textBox.Text = path;
                            var task = textBox.DataContext as ProcessingTask;
                            if (task != null) task.OutputFolder = path;
                        }
                    }
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[TasksPage Drop] {ex.Message}", LogLevel.Warning);
            }
            finally
            {
                deferral.Complete();
            }
        }

        // ===== Кнопка "Обзор..." для выходной папки задачи =====
        private async void BrowseOutputFolder_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                ProcessingTask? task = null;
                if (sender is Button btn) task = btn.Tag as ProcessingTask;

                try
                {
                    var folder = await SystemDialogService.OpenFolderDialogAsync(
                        "Выберите выходную папку задачи",
                        !string.IsNullOrEmpty(task?.OutputFolder) ? task.OutputFolder : null);

                    if (!string.IsNullOrWhiteSpace(folder) && Directory.Exists(folder) && task != null)
                    {
                        task.OutputFolder = folder;
                    }
                }
                catch (Exception ex)
                {
                    App.Logger.Log($"Ошибка при выборе выходной папки: {ex.Message}", LogLevel.Warning);
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[TasksPage] {ex.Message}", LogLevel.Warning);
            }
        }

        // ===== Drag-and-Drop основная зона =====
        private void Grid_DragOver(object sender, DragEventArgs e)
        {
            e.AcceptedOperation = Windows.ApplicationModel.DataTransfer.DataPackageOperation.Copy;
            e.DragUIOverride.Caption = "Добавить файлы в Задачник";
            e.DragUIOverride.IsCaptionVisible = true;
            e.DragUIOverride.IsContentVisible = true;
            e.DragUIOverride.IsGlyphVisible = true;
            e.Handled = true;
        }

        private async void Grid_Drop(object sender, DragEventArgs e)
        {
            e.Handled = true;
            var deferral = e.GetDeferral();
            var newTasks = new List<ProcessingTask>();
            try
            {
                LoadingOverlay.Visibility = Visibility.Visible;
                int initialCount = ViewModel.Tasks.Count;
                
                if (e.DataView.Contains(Windows.ApplicationModel.DataTransfer.StandardDataFormats.StorageItems))
                {
                    var items = await e.DataView.GetStorageItemsAsync();
                    if (items != null && items.Count > 0)
                    {
                        var paths = items.Select(item => item.Path).Where(p => !string.IsNullOrWhiteSpace(p)).ToList();
                        if (paths.Count > 0)
                        {
                            await ViewModel.AddDroppedFilesBatchAsync(paths);
                            newTasks = ViewModel.Tasks.Skip(initialCount).ToList();
                        }
                    }
                }
            }
            catch (Exception ex)
            {
                App.Logger.Log($"Ошибка при добавлении файлов: {ex.Message}", Models.LogLevel.Error);
            }
            finally
            {
                LoadingOverlay.Visibility = Visibility.Collapsed;
                deferral.Complete();
            }

            // Проверка существующих файлов только для новых задач
            if (newTasks.Count > 0)
            {
                await CheckExistingFilesAsync(newTasks);
            }
        }

        private async System.Threading.Tasks.Task CheckExistingFilesAsync(IEnumerable<ProcessingTask>? tasksToCheck = null)
        {
            var tasksToRemove = new List<ProcessingTask>();
            var candidates = tasksToCheck ?? ViewModel.Tasks.Where(t => t.Status == "Ожидание");

            foreach (var task in candidates)
            {
                if (task.Status != "Ожидание" || task.OverwriteConfirmed)
                    continue;

                // Распаковка и проверка не создают единый выходной файл с расширением TargetFormat
                if (task.Operation == "Unpack" || task.Operation == "Verify")
                    continue;

                if (string.IsNullOrWhiteSpace(task.OutputFolder) || string.IsNullOrWhiteSpace(task.OutputFileName))
                    continue;

                string ext = (task.TargetFormat ?? (task.Is3dsTask ? "3ds" : "nsp")).ToLowerInvariant();
                string outPath = System.IO.Path.Combine(task.OutputFolder, $"{task.OutputFileName}.{ext}");

                // Если путь совпадает с входным файлом задачи (напр. исходный NSP в папке OUT), это не конфликт выхода
                if (task.InputFiles.Contains(outPath, StringComparer.OrdinalIgnoreCase))
                    continue;

                if (System.IO.File.Exists(outPath))
                {
                    var dialog = new ContentDialog
                    {
                        Title = "Файл уже существует",
                        Content = $"В выходной папке уже есть файл:\n{task.OutputFileName}.{ext}\n\nЧто вы хотите сделать?",
                        PrimaryButtonText = "Заменить",
                        SecondaryButtonText = "Отменить задачу",
                        DefaultButton = ContentDialogButton.Secondary,
                        XamlRoot = this.XamlRoot
                    };

                    var result = await dialog.ShowAsync();
                    if (result == ContentDialogResult.Primary)
                    {
                        task.OverwriteConfirmed = true;
                    }
                    else if (result == ContentDialogResult.Secondary)
                    {
                        tasksToRemove.Add(task);
                    }
                }
            }

            foreach (var task in tasksToRemove)
            {
                if (!task.IsRunning)
                {
                    ViewModel.Tasks.Remove(task);
                }
            }
        }

        private void Grid_DragLeave(object sender, DragEventArgs e)
        {
            DropOverlay.Visibility = Visibility.Collapsed;
        }

        // ===== Drag выходного имени файла =====
        private void OutputName_DragOver(object sender, DragEventArgs e)
        {
            e.AcceptedOperation = Windows.ApplicationModel.DataTransfer.DataPackageOperation.Copy;
            e.DragUIOverride.Caption = "Установить выходное имя";
            e.Handled = true;
        }

        private async void OutputName_Drop(object sender, DragEventArgs e)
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
                        if (sender is TextBox textBox)
                        {
                            string name = System.IO.Path.GetFileNameWithoutExtension(item.Path);
                            textBox.Text = name;
                            var task = textBox.DataContext as ProcessingTask;
                            if (task != null) task.OutputFileName = name;
                        }
                    }
                }
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[TasksPage Drop] {ex.Message}", LogLevel.Warning);
            }
            finally
            {
                deferral.Complete();
            }
        }

        private void ClearLogs_Click(object sender, RoutedEventArgs e)
        {
            if (AppLogs != null) AppLogs.Clear();
        }

        private void CopyLogs_Click(object sender, RoutedEventArgs e)
        {
            if (AppLogs == null || AppLogs.Count == 0) return;
            var sb = new System.Text.StringBuilder();
            foreach (var log in AppLogs)
            {
                sb.AppendLine($"[{log.FormattedTime}] [{log.LevelLabel.Trim()}] {log.Message}");
            }
            var dp = new Windows.ApplicationModel.DataTransfer.DataPackage();
            dp.SetText(sb.ToString());
            Windows.ApplicationModel.DataTransfer.Clipboard.SetContent(dp);
        }

        private async void OpenRuTrackerDownloader_Click(object sender, RoutedEventArgs e)

        {
            try
            {

                var dlg = new Dialogs.RuTrackerModDownloaderDialog(ViewModel, null);

                await dlg.ShowAsync();

            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[TasksPage] {ex.Message}", LogLevel.Warning);
            }
        }



        private async void AttachCloudModToTask_Click(object sender, RoutedEventArgs e)

        {
            try
            {

                var task = GetTargetTask(sender);

                var dlg = new Dialogs.RuTrackerModDownloaderDialog(ViewModel, task);

                await dlg.ShowAsync();

            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[TasksPage] {ex.Message}", LogLevel.Warning);
            }
        }



        private async void OpenDirectConsoleSender_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                var task = GetTargetTask(sender);
                var filesToSend = new List<string>();

                if (task != null)
                {
                    string outDir = string.IsNullOrEmpty(task.OutputFolder) ? App.Settings.Current.OutputFolder : task.OutputFolder;
                    if (!string.IsNullOrEmpty(outDir) && System.IO.Directory.Exists(outDir))
                    {
                        var built = System.IO.Directory.GetFiles(outDir, "*.*")
                            .Where(f => DirectConsoleSenderService.IsSupportedPackage(f))
                            .OrderByDescending(f => System.IO.File.GetLastWriteTimeUtc(f))
                            .FirstOrDefault();
                        if (!string.IsNullOrEmpty(built))
                            filesToSend.Add(built);
                    }

                    if (filesToSend.Count == 0 && task.InputFiles != null)
                    {
                        filesToSend.AddRange(task.InputFiles.Where(f => System.IO.File.Exists(f) && DirectConsoleSenderService.IsSupportedPackage(f)));
                    }
                }
                else
                {
                    filesToSend.AddRange(ViewModel.Tasks
                        .SelectMany(t => t.InputFiles ?? new List<string>())
                        .Where(f => System.IO.File.Exists(f) && DirectConsoleSenderService.IsSupportedPackage(f))
                        .Distinct(StringComparer.OrdinalIgnoreCase));
                }

                var dlg = new Dialogs.DirectConsoleSenderDialog(filesToSend);
                await dlg.ShowAsync();
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[TasksPage] {ex.Message}", LogLevel.Warning);
            }
        }

        private async void OpenRomFsInspector_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                var task = GetTargetTask(sender);
                string? initialFile = task?.InputFiles?.FirstOrDefault(f => System.IO.File.Exists(f));
                var dlg = new Dialogs.RomFsInspectorDialog(initialFile);
                await dlg.ShowAsync();
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[TasksPage] {ex.Message}", LogLevel.Warning);
            }
        }

        private async void InspectTaskRomFs_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                var task = GetTargetTask(sender);
                string? initialFile = task?.InputFiles?.FirstOrDefault(f => System.IO.File.Exists(f));
                var dlg = new Dialogs.RomFsInspectorDialog(initialFile);
                await dlg.ShowAsync();
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[TasksPage] {ex.Message}", LogLevel.Warning);
            }
        }

        private async void OpenMultiCartridgeBuilder_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                var selectedFiles = ViewModel.Tasks
                    .SelectMany(t => t.InputFiles ?? new List<string>())
                    .Where(f => System.IO.File.Exists(f) && (f.EndsWith(".nsp", StringComparison.OrdinalIgnoreCase) || f.EndsWith(".nsz", StringComparison.OrdinalIgnoreCase) || f.EndsWith(".xci", StringComparison.OrdinalIgnoreCase) || f.EndsWith(".xcz", StringComparison.OrdinalIgnoreCase)))
                    .Distinct(StringComparer.OrdinalIgnoreCase)
                    .ToList();
                var dlg = new Dialogs.MultiCartridgeDialog(selectedFiles);
                await dlg.ShowAsync();
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[TasksPage] {ex.Message}", LogLevel.Warning);
            }
        }

        private async void OpenLibraryAuditor_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                var dlg = new Dialogs.LibraryAuditorDialog(ViewModel);
                await dlg.ShowAsync();
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[TasksPage] {ex.Message}", LogLevel.Warning);
            }
        }

        private async void Decrypt3dsTask_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                var task = GetTargetTask(sender);
                if (task == null) return;

                string? src3ds = task.InputFiles?.FirstOrDefault(f => System.IO.File.Exists(f) && Nintendo3dsService.Is3dsExtension(System.IO.Path.GetExtension(f)));
                if (string.IsNullOrEmpty(src3ds))
                {
                    App.Logger.Log("Для дешифровки выберите задачу Nintendo 3DS (.3ds, .cci, .cia, .cxi).", LogLevel.Warning);
                    return;
                }

                string outDir = !string.IsNullOrWhiteSpace(task.OutputFolder) ? task.OutputFolder : (System.IO.Path.GetDirectoryName(src3ds) ?? "");
                string ext = System.IO.Path.GetExtension(src3ds);
                string decOutPath = System.IO.Path.Combine(outDir, System.IO.Path.GetFileNameWithoutExtension(src3ds) + " [Decrypted]" + ext);

                task.IsRunning = true;
                task.Status = "Дешифровка 3DS...";
                var prog = new Progress<(double Percent, string Status)>(p =>
                {
                    task.Progress = p.Percent;
                    task.Status = p.Status;
                });

                bool ok = await Nintendo3dsCryptoService.Decrypt3dsFileAsync(src3ds, decOutPath, task, prog, System.Threading.CancellationToken.None);
                task.IsRunning = false;
                task.Progress = 100;
                task.Status = ok ? "Дешифровано" : "Без изменений";
            }
            catch (Exception ex)
            {
                App.Logger?.Log($"[TasksPage] {ex.Message}", LogLevel.Warning);
            }
        }

        public void ApplyLocalization()
        {
            var loc = App.Localization;
            if (AddButton != null) AddButton.Label = loc["Tasks_AddFiles"];
            if (AddFilesItem != null) AddFilesItem.Text = loc["Tasks_AddFiles"] + "...";
            if (AddFolderItem != null) AddFolderItem.Text = loc["Tasks_AddFolder"] + "...";
            if (StartAllButton != null) StartAllButton.Label = loc["Tasks_StartAll"];
            if (StopAllButton != null) StopAllButton.Label = loc["Tasks_StopAll"];
            if (ClearButton != null) ClearButton.Label = loc["Tasks_ClearList"];
            if (ColumnsFlyoutTitle != null) ColumnsFlyoutTitle.Text = loc.TranslateText("Отображение столбцов");

            App.Localization.TranslateRoot(this);
            if (ViewModel?.Tasks != null)
            {
                foreach (var t in ViewModel.Tasks)
                {
                    t.NotifyLocalizationChanged();
                }
            }
            if (ViewModel?.VerifyTasks != null)
            {
                foreach (var t in ViewModel.VerifyTasks)
                {
                    t.NotifyLocalizationChanged();
                }
            }
        }
    }
}

