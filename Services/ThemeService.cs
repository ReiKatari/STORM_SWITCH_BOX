using Microsoft.UI;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using System;
using System.Collections.Generic;
using Windows.UI;

namespace StormSwitchBox.Services
{
    public static class ThemeService
    {
        public static readonly (string Id, string Label)[] SupportedFonts = new[]
        {
            ("Inter", "Inter"),
            ("Plus Jakarta Sans", "Plus Jakarta Sans"),
            ("Geist", "Geist Sans"),
            ("Manrope", "Manrope"),
            ("Outfit", "Outfit"),
            ("Montserrat", "Montserrat"),
            ("Rubik", "Rubik"),
            ("Orbitron", "Orbitron"),
            ("JetBrains Mono", "JetBrains Mono"),
            ("Cascadia Code", "Cascadia Code"),
        };

        private static readonly Dictionary<string, string> FontFallbacks = new(StringComparer.OrdinalIgnoreCase)
        {
            ["Inter"] = "Inter, Segoe UI Variable, Segoe UI",
            ["Plus Jakarta Sans"] = "Plus Jakarta Sans, Candara, Segoe UI",
            ["Geist"] = "Geist, Bahnschrift, Segoe UI",
            ["Manrope"] = "Manrope, Calibri, Segoe UI",
            ["Outfit"] = "Outfit, Corbel, Segoe UI",
            ["Montserrat"] = "Montserrat, Trebuchet MS, Segoe UI",
            ["Rubik"] = "Rubik, Verdana, Segoe UI",
            ["Orbitron"] = "Orbitron, Tahoma, Segoe UI",
            ["JetBrains Mono"] = "JetBrains Mono, Cascadia Mono, Consolas",
            ["Cascadia Code"] = "Cascadia Code, Consolas, Courier New",
        };

        public static void ApplyTheme(string themeName, Window? targetWindow = null)
        {
            themeName = Models.AppSettings.NormalizeThemeName(themeName);

            ElementTheme targetElementTheme = (themeName == "STORM DAY") ? ElementTheme.Light : ElementTheme.Dark;

            Color bg, cardBg, cardSecBg, cardBorder, textPrimary, textSecondary, textTertiary;

            switch (themeName)
            {
                case "STORM NIGHT":
                    bg = ParseHexColor("#000000");
                    cardBg = ParseHexColor("#0A0A0E");
                    cardSecBg = ParseHexColor("#14141C");
                    cardBorder = ParseHexColor("#252836");
                    textPrimary = ParseHexColor("#FFFFFF");
                    textSecondary = ParseHexColor("#A5A5B5");
                    textTertiary = ParseHexColor("#757585");
                    break;

                case "STORM DARK":
                    bg = ParseHexColor("#111318");
                    cardBg = ParseHexColor("#1A1E26");
                    cardSecBg = ParseHexColor("#262C38");
                    cardBorder = ParseHexColor("#3B4456");
                    textPrimary = ParseHexColor("#F8FAFC");
                    textSecondary = ParseHexColor("#94A3B8");
                    textTertiary = ParseHexColor("#64748B");
                    break;

                case "STORM DAY":
                    bg = ParseHexColor("#F8FAFC");
                    cardBg = ParseHexColor("#FFFFFF");
                    cardSecBg = ParseHexColor("#EEF2F7");
                    cardBorder = ParseHexColor("#CBD5E1");
                    textPrimary = ParseHexColor("#0F172A");
                    textSecondary = ParseHexColor("#475569");
                    textTertiary = ParseHexColor("#64748B");
                    break;

                case "STORM FANTASY":
                    bg = ParseHexColor("#0E1324");
                    cardBg = ParseHexColor("#161D35");
                    cardSecBg = ParseHexColor("#202948");
                    cardBorder = ParseHexColor("#4A3F26");
                    textPrimary = ParseHexColor("#FEF3C7");
                    textSecondary = ParseHexColor("#D4AF37");
                    textTertiary = ParseHexColor("#94A3B8");
                    break;

                case "STORM CYBERPUNK":
                    bg = ParseHexColor("#0B0A10");
                    cardBg = ParseHexColor("#141120");
                    cardSecBg = ParseHexColor("#1E1830");
                    cardBorder = ParseHexColor("#FF003C");
                    textPrimary = ParseHexColor("#F8FAFC");
                    textSecondary = ParseHexColor("#00F0FF");
                    textTertiary = ParseHexColor("#FCEE09");
                    break;

                case "STORM WARHAMMER 40K":
                    bg = ParseHexColor("#0C0A08");
                    cardBg = ParseHexColor("#181410");
                    cardSecBg = ParseHexColor("#241E18");
                    cardBorder = ParseHexColor("#5A4624");
                    textPrimary = ParseHexColor("#F5F0E6");
                    textSecondary = ParseHexColor("#CA8A04");
                    textTertiary = ParseHexColor("#991B1B");
                    break;

                case "STORM ELEMENTAL":
                    bg = ParseHexColor("#091318");
                    cardBg = ParseHexColor("#102028");
                    cardSecBg = ParseHexColor("#172E39");
                    cardBorder = ParseHexColor("#1E4B5A");
                    textPrimary = ParseHexColor("#ECFEFF");
                    textSecondary = ParseHexColor("#10B981");
                    textTertiary = ParseHexColor("#38BDF8");
                    break;

                case "STORM":
                    bg = ParseHexColor("#090814");
                    cardBg = ParseHexColor("#121026");
                    cardSecBg = ParseHexColor("#1D183D");
                    cardBorder = ParseHexColor("#6366F1");
                    textPrimary = ParseHexColor("#F8FAFC");
                    textSecondary = ParseHexColor("#38BDF8");
                    textTertiary = ParseHexColor("#A855F7");
                    break;

                case "STORM MIDNIGHT":
                default:
                    bg = ParseHexColor("#0D0B18");
                    cardBg = ParseHexColor("#17132B");
                    cardSecBg = ParseHexColor("#231D40");
                    cardBorder = ParseHexColor("#453678");
                    textPrimary = ParseHexColor("#F8FAFC");
                    textSecondary = ParseHexColor("#C4B5FD");
                    textTertiary = ParseHexColor("#8B7AA8");
                    break;
            }

            // Global and theme-scoped resource dictionaries
            SetResourceBrush("ApplicationPageBackgroundThemeBrush", bg);
            SetResourceBrush("SolidBackgroundFillColorBaseBrush", bg);
            SetResourceBrush("LayerFillColorDefaultBrush", cardBg);
            SetResourceBrush("NavigationViewDefaultPaneBackground", bg);
            SetResourceBrush("NavigationViewExpandedPaneBackground", bg);
            SetResourceBrush("NavigationViewTopPaneBackground", bg);
            SetResourceBrush("NavigationViewContentBackground", bg);
            SetResourceBrush("CardBackgroundFillColorDefaultBrush", cardBg);
            SetResourceBrush("CardBackgroundFillColorSecondaryBrush", cardSecBg);
            SetResourceBrush("CardStrokeColorDefaultBrush", cardBorder);
            SetResourceBrush("SurfaceStrokeColorDefaultBrush", cardBorder);
            SetResourceBrush("TextFillColorPrimaryBrush", textPrimary);
            SetResourceBrush("TextFillColorSecondaryBrush", textSecondary);
            SetResourceBrush("TextFillColorTertiaryBrush", textTertiary);
            SetResourceValue("DataGridColumnHeaderBackgroundColor", cardSecBg);
            SetResourceBrush("DataGridColumnHeaderForegroundBrush", textPrimary);

            var win = targetWindow ?? App.MainWindow;
            if (win != null)
            {
                try
                {
                    if (Microsoft.UI.Windowing.AppWindowTitleBar.IsCustomizationSupported())
                    {
                        var tb = win.AppWindow.TitleBar;
                        tb.ButtonBackgroundColor = Colors.Transparent;
                        tb.ButtonInactiveBackgroundColor = Colors.Transparent;
                        tb.ButtonForegroundColor = textPrimary;
                        tb.ButtonHoverForegroundColor = textPrimary;
                        tb.ButtonPressedForegroundColor = textPrimary;
                        tb.ButtonInactiveForegroundColor = textSecondary;
                        tb.ButtonHoverBackgroundColor = targetElementTheme == ElementTheme.Light
                            ? Color.FromArgb(24, 0, 0, 0)
                            : Color.FromArgb(28, 255, 255, 255);
                        tb.ButtonPressedBackgroundColor = targetElementTheme == ElementTheme.Light
                            ? Color.FromArgb(40, 0, 0, 0)
                            : Color.FromArgb(44, 255, 255, 255);
                    }
                }
                catch { }

                if (win.Content is FrameworkElement root)
                {
                    root.RequestedTheme = targetElementTheme;

                    if (root is Grid mainGrid)
                    {
                        mainGrid.Background = GetSolidBrush(bg);
                        foreach (var child in mainGrid.Children)
                        {
                            if (child is NavigationView nav)
                            {
                                nav.RequestedTheme = targetElementTheme;
                                nav.Background = GetSolidBrush(bg);
                            }
                        }
                    }
                }
            }

            ApplyAccentColor(App.Settings.Current.AccentColorTheme, win);
            ApplyFont(App.Settings.Current.AppFont, win);
        }

        public static void ApplyAccentColor(string colorHex, Window? targetWindow = null)
        {
            colorHex = Models.AppSettings.NormalizeAccentColor(colorHex);
            string normalizedTheme = Models.AppSettings.NormalizeThemeName(App.Settings.Current.AppTheme);

            Color accentColor;
            if (string.IsNullOrEmpty(colorHex) || colorHex == "Default")
            {
                accentColor = normalizedTheme switch
                {
                    "STORM NIGHT" => ParseHexColor("#06B6D4"),
                    "STORM DARK" => ParseHexColor("#3B82F6"),
                    "STORM DAY" => ParseHexColor("#0284C7"),
                    "STORM FANTASY" => ParseHexColor("#F59E0B"),
                    "STORM CYBERPUNK" => ParseHexColor("#EC4899"),
                    "STORM WARHAMMER 40K" => ParseHexColor("#F59E0B"),
                    "STORM ELEMENTAL" => ParseHexColor("#10B981"),
                    "STORM" => ParseHexColor("#8B5CF6"),
                    _ => ParseHexColor("#8B5CF6")
                };
            }
            else
            {
                accentColor = ParseHexColor(colorHex);
            }

            Color dark1 = ChangeColorBrightness(accentColor, -0.15f);
            Color dark2 = ChangeColorBrightness(accentColor, -0.30f);
            Color light1 = ChangeColorBrightness(accentColor, 0.20f);
            Color light2 = ChangeColorBrightness(accentColor, 0.40f);

            SetResourceValue("SystemAccentColor", accentColor);
            SetResourceValue("SystemAccentColorDark1", dark1);
            SetResourceValue("SystemAccentColorDark2", dark2);
            SetResourceValue("SystemAccentColorLight1", light1);
            SetResourceValue("SystemAccentColorLight2", light2);

            SetResourceBrush("SystemControlHighlightAccentBrush", accentColor);
            SetResourceBrush("SystemControlHighlightListAccentLowBrush", Color.FromArgb(60, accentColor.R, accentColor.G, accentColor.B));
            SetResourceBrush("SystemAccentColorBrush", accentColor);

            SetResourceBrush("ToggleSwitchFillOn", accentColor);
            SetResourceBrush("ToggleSwitchFillOnPointerOver", light1);
            SetResourceBrush("ToggleSwitchFillOnPressed", dark1);
            SetResourceBrush("AccentButtonBackground", accentColor);
            SetResourceBrush("AccentButtonBackgroundPointerOver", light1);
            SetResourceBrush("AccentButtonBackgroundPressed", dark1);
            SetResourceBrush("SliderTrackValueFill", accentColor);
            SetResourceBrush("SliderTrackValueFillPointerOver", light1);
            SetResourceBrush("SliderTrackValueFillPressed", dark1);
            SetResourceBrush("SliderThumbBackground", accentColor);
            SetResourceBrush("SliderThumbBackgroundPointerOver", light1);
            SetResourceBrush("SliderThumbBackgroundPressed", dark1);
            SetResourceBrush("NavigationViewItemForegroundSelected", accentColor);
            SetResourceBrush("NavigationViewItemIconForegroundSelected", accentColor);

            RefreshUI(targetWindow);
        }

        public static void ApplyFont(string? fontId, Window? targetWindow = null)
        {
            string key = string.IsNullOrWhiteSpace(fontId) ? "Inter" : fontId.Trim();
            if (!FontFallbacks.TryGetValue(key, out string? familySpec))
            {
                familySpec = FontFallbacks["Inter"];
            }

            var family = new FontFamily(familySpec);
            SetResourceValue("ContentControlThemeFontFamily", family);
            SetResourceValue("StormUiFontFamily", family);

            var win = targetWindow ?? App.MainWindow;
            if (win?.Content is DependencyObject root)
            {
                ApplyFontRecursive(root, family);
            }
        }

        private static bool IsIconFont(FontFamily? ff)
        {
            string src = ff?.Source ?? "";
            if (string.IsNullOrEmpty(src)) return false;
            return src.Contains("Icons", StringComparison.OrdinalIgnoreCase)
                || src.Contains("MDL2", StringComparison.OrdinalIgnoreCase)
                || src.Contains("Symbol", StringComparison.OrdinalIgnoreCase);
        }

        private static void ApplyFontRecursive(DependencyObject obj, FontFamily family)
        {
            if (obj is FontIcon || obj is SymbolIcon || obj is PathIcon) return;

            if (obj is TextBlock tb)
            {
                if (!IsIconFont(tb.FontFamily))
                {
                    tb.FontFamily = family;
                }
            }
            else if (obj is Control ctl)
            {
                if (!IsIconFont(ctl.FontFamily))
                {
                    ctl.FontFamily = family;
                }
            }

            int count;
            try
            {
                count = VisualTreeHelper.GetChildrenCount(obj);
            }
            catch
            {
                return;
            }

            for (int i = 0; i < count; i++)
            {
                var child = VisualTreeHelper.GetChild(obj, i);
                if (child != null)
                {
                    ApplyFontRecursive(child, family);
                }
            }
        }

        public static void ApplyFlowDirection(string? langCode, Window? targetWindow = null)
        {
            bool isRtl = string.Equals(langCode, "ar", StringComparison.OrdinalIgnoreCase)
                      || string.Equals(langCode, "ur", StringComparison.OrdinalIgnoreCase);
            var dir = isRtl ? FlowDirection.RightToLeft : FlowDirection.LeftToRight;

            var win = targetWindow ?? App.MainWindow;
            if (win?.Content is FrameworkElement root)
            {
                root.FlowDirection = dir;
            }
        }

        private static ResourceDictionary GetOrCreateThemeDict(string key)
        {
            if (Application.Current.Resources.ThemeDictionaries.TryGetValue(key, out var existing) && existing is ResourceDictionary rd)
                return rd;
            var created = new ResourceDictionary();
            Application.Current.Resources.ThemeDictionaries[key] = created;
            return created;
        }

        private static void SetResourceValue(string key, object value)
        {
            Application.Current.Resources[key] = value;
            GetOrCreateThemeDict("Dark")[key] = value;
            GetOrCreateThemeDict("Light")[key] = value;
        }

        private static void SetResourceBrush(string key, Color color)
        {
            SetBrushInDictionary(Application.Current.Resources, key, color);
            SetBrushInDictionary(GetOrCreateThemeDict("Dark"), key, color);
            SetBrushInDictionary(GetOrCreateThemeDict("Light"), key, color);
        }

        private static void SetBrushInDictionary(ResourceDictionary dict, string key, Color color)
        {
            dict[key] = new SolidColorBrush(color);
        }

        private static SolidColorBrush GetSolidBrush(Color color)
        {
            return new SolidColorBrush(color);
        }

        private static void RefreshUI(Window? targetWindow = null)
        {
            var win = targetWindow ?? App.MainWindow;
            if (win?.Content is FrameworkElement root)
            {
                var currentTheme = root.RequestedTheme;
                var oppositeTheme = currentTheme == ElementTheme.Dark ? ElementTheme.Light : ElementTheme.Dark;
                root.RequestedTheme = oppositeTheme;
                root.RequestedTheme = currentTheme;
            }
        }

        private static Color ParseHexColor(string hex)
        {
            if (string.IsNullOrEmpty(hex)) return Colors.Transparent;
            hex = hex.TrimStart('#');
            if (hex.Length == 6)
            {
                byte r = Convert.ToByte(hex.Substring(0, 2), 16);
                byte g = Convert.ToByte(hex.Substring(2, 2), 16);
                byte b = Convert.ToByte(hex.Substring(4, 2), 16);
                return Color.FromArgb(255, r, g, b);
            }
            if (hex.Length == 8)
            {
                byte a = Convert.ToByte(hex.Substring(0, 2), 16);
                byte r = Convert.ToByte(hex.Substring(2, 2), 16);
                byte g = Convert.ToByte(hex.Substring(4, 2), 16);
                byte b = Convert.ToByte(hex.Substring(6, 2), 16);
                return Color.FromArgb(a, r, g, b);
            }
            return ParseHexColor("#8B5CF6");
        }

        private static Color ChangeColorBrightness(Color color, float correctionFactor)
        {
            float red = color.R;
            float green = color.G;
            float blue = color.B;

            if (correctionFactor < 0)
            {
                correctionFactor = 1 + correctionFactor;
                red *= correctionFactor;
                green *= correctionFactor;
                blue *= correctionFactor;
            }
            else
            {
                red = (255 - red) * correctionFactor + red;
                green = (255 - green) * correctionFactor + green;
                blue = (255 - blue) * correctionFactor + blue;
            }

            return Color.FromArgb(
                color.A,
                (byte)Math.Clamp((int)red, 0, 255),
                (byte)Math.Clamp((int)green, 0, 255),
                (byte)Math.Clamp((int)blue, 0, 255)
            );
        }
    }
}
