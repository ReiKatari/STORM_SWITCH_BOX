using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Drawing.Text;
using System.IO;
using System.Text;
using StormSwitchBox.Models;

namespace StormSwitchBox.Services
{
    /// <summary>
    /// Студия кастомизации 3DS баннеров и Switch иконок.
    /// Студия кастомизации 3DS баннеров и Switch иконок.
    /// Студия кастомизации 3DS баннеров и Switch иконок.
    /// Студия кастомизации 3DS баннеров и Switch иконок.
    /// </summary>
    public static class IconBadgeStudioService
    {
        public static byte[] RenderIconWithBadges(
            byte[]? baseIconBytes,
            int targetSize,
            bool badgeRus,
            bool badge60Fps,
            bool badgeMod,
            bool badgeAllDlc,
            string? customBadge,
            string position = "BottomRight",
            bool outputPng = true)
        {
            using var canvas = new Bitmap(targetSize, targetSize, PixelFormat.Format32bppArgb);
            using var g = Graphics.FromImage(canvas);
            g.SmoothingMode = SmoothingMode.AntiAlias;
            g.InterpolationMode = InterpolationMode.HighQualityBicubic;
            g.PixelOffsetMode = PixelOffsetMode.HighQuality;
            g.TextRenderingHint = TextRenderingHint.AntiAliasGridFit;

            if (baseIconBytes != null && baseIconBytes.Length > 0)
            {
                try
                {
                    using var ms = new MemoryStream(baseIconBytes);
                    using var srcImg = Image.FromStream(ms);
                    g.DrawImage(srcImg, new Rectangle(0, 0, targetSize, targetSize));
                }
                catch
                {
                    DrawFallbackIconBackground(g, targetSize);
                }
            }
            else
            {
                DrawFallbackIconBackground(g, targetSize);
            }

            var badges = new List<(string Text, Color BgStart, Color BgEnd)>();
            if (badgeRus) badges.Add(("RUS", Color.FromArgb(235, 225, 29, 72), Color.FromArgb(235, 159, 18, 57)));
            if (badge60Fps) badges.Add(("60FPS", Color.FromArgb(235, 16, 185, 129), Color.FromArgb(235, 4, 120, 87)));
            if (badgeMod) badges.Add(("MOD", Color.FromArgb(235, 124, 58, 237), Color.FromArgb(235, 91, 33, 182)));
            if (badgeAllDlc) badges.Add(("DLC", Color.FromArgb(235, 217, 119, 6), Color.FromArgb(235, 180, 83, 9)));
            if (!string.IsNullOrWhiteSpace(customBadge))
            {
                string clean = customBadge.Trim();
                if (clean.Length > 10) clean = clean.Substring(0, 10);
                badges.Add((clean.ToUpperInvariant(), Color.FromArgb(235, 2, 132, 199), Color.FromArgb(235, 3, 105, 161)));
            }

            if (badges.Count > 0)
            {
                if (string.Equals(position, "BottomBar", StringComparison.OrdinalIgnoreCase))
                {
                    DrawBottomRibbon(g, targetSize, badges);
                }
                else
                {
                    DrawCornerPills(g, targetSize, badges, position);
                }
            }

            using var outMs = new MemoryStream();
            if (outputPng)
            {
                canvas.Save(outMs, ImageFormat.Png);
                return outMs.ToArray();
            }
            else
            {
                canvas.Save(outMs, ImageFormat.Png);
                return SmartShrinkService.OptimizeSwitchIconJpeg(outMs.ToArray());
            }
        }

        private static void DrawFallbackIconBackground(Graphics g, int size)
        {
            using var brush = new LinearGradientBrush(
                new Rectangle(0, 0, size, size),
                Color.FromArgb(255, 30, 41, 59),
                Color.FromArgb(255, 15, 23, 42),
                45f);
            g.FillRectangle(brush, 0, 0, size, size);
        }

        private static void DrawBottomRibbon(Graphics g, int size, List<(string Text, Color BgStart, Color BgEnd)> badges)
        {
            string combined = string.Join(" \u2022 ", badges.ConvertAll(b => b.Text));
            int barHeight = Math.Max(12, (int)(size * 0.19f));
            int y = size - barHeight;

            using var barBrush = new LinearGradientBrush(
                new Rectangle(0, y, size, barHeight),
                badges[0].BgStart,
                badges[badges.Count - 1].BgEnd,
                0f);
            g.FillRectangle(barBrush, 0, y, size, barHeight);

            using var topPen = new Pen(Color.FromArgb(200, 255, 255, 255), Math.Max(1f, size / 128f));
            g.DrawLine(topPen, 0, y, size, y);

            float fontSize = Math.Max(6.5f, barHeight * 0.54f);
            using var font = new Font("Segoe UI", fontSize, FontStyle.Bold, GraphicsUnit.Pixel);
            using var sf = new StringFormat { Alignment = StringAlignment.Center, LineAlignment = StringAlignment.Center };
            using var shadowBrush = new SolidBrush(Color.FromArgb(180, 0, 0, 0));
            using var textBrush = new SolidBrush(Color.White);

            g.DrawString(combined, font, shadowBrush, new RectangleF(1, y + 1, size, barHeight), sf);
            g.DrawString(combined, font, textBrush, new RectangleF(0, y, size, barHeight), sf);
        }

        private static void DrawCornerPills(Graphics g, int size, List<(string Text, Color BgStart, Color BgEnd)> badges, string position)
        {
            bool isRight = position.Contains("Right", StringComparison.OrdinalIgnoreCase) || string.IsNullOrEmpty(position);
            bool isBottom = position.Contains("Bottom", StringComparison.OrdinalIgnoreCase) || string.IsNullOrEmpty(position);

            float scale = size / 256f;
            float margin = Math.Max(2f, 8f * scale);
            float spacing = Math.Max(2f, 5f * scale);
            float pillHeight = Math.Max(11f, 34f * scale);
            float fontSize = Math.Max(7f, 19f * scale);
            float radius = Math.Max(3f, 8f * scale);

            using var font = new Font("Segoe UI", fontSize, FontStyle.Bold, GraphicsUnit.Pixel);
            using var sf = new StringFormat { Alignment = StringAlignment.Center, LineAlignment = StringAlignment.Center };

            float currentY = isBottom ? (size - margin - pillHeight) : margin;

            foreach (var badge in badges)
            {
                SizeF textSize = g.MeasureString(badge.Text, font);
                float padX = Math.Max(4f, 12f * scale);
                float pillWidth = Math.Min(size - margin * 2, Math.Max(pillHeight * 1.3f, textSize.Width + padX));
                float x = isRight ? (size - margin - pillWidth) : margin;

                var rect = new RectangleF(x, currentY, pillWidth, pillHeight);
                var shadowRect = new RectangleF(x + Math.Max(1f, 2f * scale), currentY + Math.Max(1f, 2f * scale), pillWidth, pillHeight);

                using (var shadowPath = CreateRoundedRectangle(shadowRect, radius))
                using (var shadowBrush = new SolidBrush(Color.FromArgb(140, 0, 0, 0)))
                {
                    g.FillPath(shadowBrush, shadowPath);
                }

                using (var path = CreateRoundedRectangle(rect, radius))
                using (var bgBrush = new LinearGradientBrush(rect, badge.BgStart, badge.BgEnd, 90f))
                using (var borderPen = new Pen(Color.FromArgb(220, 255, 255, 255), Math.Max(1f, 1.8f * scale)))
                {
                    g.FillPath(bgBrush, path);
                    g.DrawPath(borderPen, path);
                }

                using (var textShadow = new SolidBrush(Color.FromArgb(160, 0, 0, 0)))
                using (var textBrush = new SolidBrush(Color.White))
                {
                    g.DrawString(badge.Text, font, textShadow, new RectangleF(rect.X + 1f, rect.Y + 1f, rect.Width, rect.Height), sf);
                    g.DrawString(badge.Text, font, textBrush, rect, sf);
                }

                if (isBottom)
                {
                    currentY -= (pillHeight + spacing);
                    if (currentY < 0) break;
                }
                else
                {
                    currentY += (pillHeight + spacing);
                    if (currentY + pillHeight > size) break;
                }
            }
        }

        private static GraphicsPath CreateRoundedRectangle(RectangleF rect, float radius)
        {
            var path = new GraphicsPath();
            float d = Math.Min(radius * 2, Math.Min(rect.Width, rect.Height));
            if (d <= 1f)
            {
                path.AddRectangle(rect);
                return path;
            }
            path.AddArc(rect.X, rect.Y, d, d, 180, 90);
            path.AddArc(rect.Right - d, rect.Y, d, d, 270, 90);
            path.AddArc(rect.Right - d, rect.Bottom - d, d, d, 0, 90);
            path.AddArc(rect.X, rect.Bottom - d, d, d, 90, 90);
            path.CloseFigure();
            return path;
        }

        /// <summary>
        /// Студия кастомизации 3DS баннеров и Switch иконок.
        /// Студия кастомизации 3DS баннеров и Switch иконок.
        /// </summary>
        public static byte[] BuildSmdhBytes(
            byte[]? existingSmdh,
            string shortTitle,
            string longTitle,
            string publisher,
            byte[]? iconImageBytes,
            string? russianTitle = null)
        {
            byte[] smdh = (existingSmdh != null && existingSmdh.Length >= 0x36C0)
                ? (byte[])existingSmdh.Clone()
                : new byte[0x36C0];

            // Magic "SMDH"
            smdh[0] = (byte)'S';
            smdh[1] = (byte)'M';
            smdh[2] = (byte)'D';
            smdh[3] = (byte)'H';

            // If new SMDH, set default Region Lock Free (0x7FFFFFFF at 0x2018) and visible/rating flags
            if (existingSmdh == null || existingSmdh.Length < 0x36C0)
            {
                Array.Copy(BitConverter.GetBytes(0x7FFFFFFFu), 0, smdh, 0x2018, 4); // Region Free
                Array.Copy(BitConverter.GetBytes(0x0000000Fu), 0, smdh, 0x2028, 4); // Visible + Record Usage
            }

            string sTitle = string.IsNullOrWhiteSpace(shortTitle) ? "3DS Game" : shortTitle.Trim();
            string lTitle = string.IsNullOrWhiteSpace(longTitle) ? sTitle : longTitle.Trim();
            string rTitle = !string.IsNullOrWhiteSpace(russianTitle) ? russianTitle.Trim() : sTitle;
            string pub = string.IsNullOrWhiteSpace(publisher) ? "Nintendo" : publisher.Trim();

            byte[] shortBytes = Encoding.Unicode.GetBytes(sTitle);
            byte[] longBytes = Encoding.Unicode.GetBytes(lTitle);
            byte[] rusBytes = Encoding.Unicode.GetBytes(rTitle);
            byte[] pubBytes = Encoding.Unicode.GetBytes(pub);

            for (int slot = 0; slot < 16; slot++)
            {
                int slotOffset = 0x08 + slot * 0x200;
                Array.Clear(smdh, slotOffset, 0x200);
                byte[] slotShort = slot == 10 ? rusBytes : shortBytes;
                byte[] slotLong = slot == 10 ? rusBytes : longBytes;
                Array.Copy(slotShort, 0, smdh, slotOffset, Math.Min(slotShort.Length, 0x7E));
                Array.Copy(slotLong, 0, smdh, slotOffset + 0x80, Math.Min(slotLong.Length, 0xFE));
                Array.Copy(pubBytes, 0, smdh, slotOffset + 0x180, Math.Min(pubBytes.Length, 0x7E));
            }

            if (iconImageBytes != null && iconImageBytes.Length > 0)
            {
                try
                {
                    using var ms = new MemoryStream(iconImageBytes);
                    using var srcImg = Image.FromStream(ms);

                    byte[] smallRgb565 = EncodeSmdhTiledRgb565(srcImg, 24);
                    Array.Copy(smallRgb565, 0, smdh, 0x2040, 0x480);

                    byte[] largeRgb565 = EncodeSmdhTiledRgb565(srcImg, 48);
                    Array.Copy(largeRgb565, 0, smdh, 0x24C0, 0x1200);
                }
                catch (Exception ex)
                {
                    App.Logger.Log($"[IconStudio] Ошибка кодирования SMDH RGB565 иконки: {ex.Message}", LogLevel.Warning);
                }
            }

            return smdh;
        }

        private static byte[] EncodeSmdhTiledRgb565(Image source, int size)
        {
            using var bmp = new Bitmap(size, size, PixelFormat.Format32bppArgb);
            using (var g = Graphics.FromImage(bmp))
            {
                g.SmoothingMode = SmoothingMode.AntiAlias;
                g.InterpolationMode = InterpolationMode.HighQualityBicubic;
                g.PixelOffsetMode = PixelOffsetMode.HighQuality;
                g.Clear(Color.Black);
                g.DrawImage(source, new Rectangle(0, 0, size, size));
            }

            int tilesPerSide = size / 8;
            byte[] output = new byte[size * size * 2];
            int outOffset = 0;

            for (int ty = 0; ty < tilesPerSide; ty++)
            {
                for (int tx = 0; tx < tilesPerSide; tx++)
                {
                    for (int py = 0; py < 8; py++)
                    {
                        for (int px = 0; px < 8; px++)
                        {
                            int mortonIdx = Morton2D(px, py);
                            int tileBytePos = outOffset + mortonIdx * 2;
                            Color c = bmp.GetPixel(tx * 8 + px, ty * 8 + py);
                            ushort r5 = (ushort)((c.R >> 3) & 0x1F);
                            ushort g6 = (ushort)((c.G >> 2) & 0x3F);
                            ushort b5 = (ushort)((c.B >> 3) & 0x1F);
                            ushort rgb565 = (ushort)((r5 << 11) | (g6 << 5) | b5);
                            output[tileBytePos] = (byte)(rgb565 & 0xFF);
                            output[tileBytePos + 1] = (byte)((rgb565 >> 8) & 0xFF);
                        }
                    }
                    outOffset += 64 * 2;
                }
            }

            return output;
        }

        private static int Morton2D(int x, int y)
        {
            x = (x | (x << 2)) & 0x33;
            x = (x | (x << 1)) & 0x55;
            y = (y | (y << 2)) & 0x33;
            y = (y | (y << 1)) & 0x55;
            return x | (y << 1);
        }

        /// <summary>
        /// Студия кастомизации 3DS баннеров и Switch иконок.
        /// Студия кастомизации 3DS баннеров и Switch иконок.
        /// </summary>
        public static byte[]? BuildBcwavFromAudioFile(string audioPath)
        {
            if (string.IsNullOrWhiteSpace(audioPath) || !File.Exists(audioPath)) return null;

            byte[] raw = File.ReadAllBytes(audioPath);
            if (raw.Length < 44) return null;

            // Обработка аудио и графики баннера
            if (raw[0] == 'C' && raw[1] == 'W' && raw[2] == 'A' && raw[3] == 'V')
            {
                return raw;
            }

            // Обработка аудио и графики баннера
            if (Encoding.ASCII.GetString(raw, 0, 4) != "RIFF" || Encoding.ASCII.GetString(raw, 8, 4) != "WAVE")
                return null;

            int audioFormat = 1;
            int channels = 1;
            int sampleRate = 22050;
            int bitsPerSample = 16;
            byte[]? pcmData = null;

            int pos = 12;
            while (pos + 8 <= raw.Length)
            {
                string chunkId = Encoding.ASCII.GetString(raw, pos, 4);
                int chunkSize = BitConverter.ToInt32(raw, pos + 4);
                pos += 8;
                if (chunkSize < 0 || pos + chunkSize > raw.Length) break;

                if (chunkId == "fmt " && chunkSize >= 16)
                {
                    audioFormat = BitConverter.ToUInt16(raw, pos);
                    channels = BitConverter.ToUInt16(raw, pos + 2);
                    sampleRate = BitConverter.ToInt32(raw, pos + 4);
                    bitsPerSample = BitConverter.ToUInt16(raw, pos + 14);
                    if (audioFormat == 0xFFFE && chunkSize >= 40)
                    {
                        audioFormat = BitConverter.ToUInt16(raw, pos + 24);
                    }
                }
                else if (chunkId == "data")
                {
                    pcmData = new byte[chunkSize];
                    Array.Copy(raw, pos, pcmData, 0, chunkSize);
                    break;
                }
                pos += chunkSize + (chunkSize & 1);
            }

            if (pcmData == null || pcmData.Length == 0) return null;

            // Конвертация в Mono PCM16 (поддержка 8/16/24/32-bit PCM и 32-bit IEEE Float + микширование стерео)
            var monoSamples = new List<short>();
            int bytesPerSample = Math.Max(1, bitsPerSample / 8);
            int channelCount = Math.Max(1, channels);
            int frameSize = bytesPerSample * channelCount;
            int maxSamples = Math.Min(pcmData.Length / frameSize, sampleRate * 3);

            for (int i = 0; i < maxSamples; i++)
            {
                int frameOffset = i * frameSize;
                if (frameOffset + frameSize > pcmData.Length) break;

                double sum = 0.0;
                for (int ch = 0; ch < channelCount; ch++)
                {
                    int off = frameOffset + ch * bytesPerSample;
                    double sampleVal = 0.0;

                    if (audioFormat == 3 && bitsPerSample == 32)
                    {
                        float f = BitConverter.ToSingle(pcmData, off);
                        if (float.IsNaN(f) || float.IsInfinity(f)) f = 0f;
                        sampleVal = Math.Clamp(f, -1.0f, 1.0f) * 32767.0;
                    }
                    else if (bitsPerSample == 8)
                    {
                        sampleVal = (pcmData[off] - 128) << 8;
                    }
                    else if (bitsPerSample == 16)
                    {
                        sampleVal = BitConverter.ToInt16(pcmData, off);
                    }
                    else if (bitsPerSample == 24)
                    {
                        int v = pcmData[off] | (pcmData[off + 1] << 8) | ((sbyte)pcmData[off + 2] << 16);
                        sampleVal = v >> 8;
                    }
                    else if (bitsPerSample == 32)
                    {
                        int v = BitConverter.ToInt32(pcmData, off);
                        sampleVal = v >> 16;
                    }

                    sum += sampleVal;
                }

                double mixed = Math.Clamp(sum / channelCount, short.MinValue, short.MaxValue);
                monoSamples.Add((short)Math.Round(mixed));
            }

            int numSamples = monoSamples.Count;
            int pcmBytesLen = numSamples * 2;
            int alignedPcmLen = (pcmBytesLen + 0x1F) & ~0x1F;

            // Обработка аудио и графики баннера
            int infoOffset = 0x40;
            int infoSize = 0x60;
            int dataOffset = infoOffset + infoSize;
            int dataSize = 0x20 + alignedPcmLen;
            int totalSize = dataOffset + dataSize;

            byte[] cwav = new byte[totalSize];
            using var ms = new MemoryStream(cwav);
            using var bw = new BinaryWriter(ms);

            // CWAV Header (0x40)
            bw.Write(Encoding.ASCII.GetBytes("CWAV"));
            bw.Write((ushort)0xFEFF); // Little Endian BOM
            bw.Write((ushort)0x0040); // Header size
            bw.Write((uint)0x02010000); // Version 2.1.0.0
            bw.Write((uint)totalSize);
            bw.Write((ushort)2); // 2 blocks (INFO, DATA)
            bw.Write((ushort)0);
            // INFO Ref
            bw.Write((ushort)0x7000);
            bw.Write((ushort)0);
            bw.Write((uint)infoOffset);
            bw.Write((uint)infoSize);
            // DATA Ref
            bw.Write((ushort)0x7001);
            bw.Write((ushort)0);
            bw.Write((uint)dataOffset);
            bw.Write((uint)dataSize);

            // INFO Block at 0x40 (0x60 bytes)
            ms.Position = infoOffset;
            bw.Write(Encoding.ASCII.GetBytes("INFO"));
            bw.Write((uint)infoSize);
            bw.Write((byte)1); // Encoding = 1 (PCM16)
            bw.Write((byte)0); // Loop = false
            bw.Write((ushort)0);
            bw.Write((uint)sampleRate);
            bw.Write((uint)0); // LoopStart
            bw.Write((uint)numSamples); // LoopEnd / FrameCount
            bw.Write((uint)0);
            bw.Write((uint)1); // 1 Channel
            bw.Write((ushort)0x7100); // ChannelInfo ref
            bw.Write((ushort)0);
            bw.Write((uint)0x14); // Offset from ChannelCount to ChannelInfo

            // ChannelInfo at infoOffset + 0x2C
            ms.Position = infoOffset + 0x2C;
            bw.Write((ushort)0x1F00); // Sample data ref inside DATA+0x08
            bw.Write((ushort)0);
            bw.Write((uint)0x18); // Offset inside DATA payload
            bw.Write((ushort)0); // No ADPCM info
            bw.Write((ushort)0);
            bw.Write((uint)0xFFFFFFFF);
            bw.Write((uint)0);

            // DATA Block at 0xA0
            ms.Position = dataOffset;
            bw.Write(Encoding.ASCII.GetBytes("DATA"));
            bw.Write((uint)dataSize);
            ms.Position = dataOffset + 0x20;
            foreach (short s in monoSamples)
            {
                bw.Write(s);
            }

            return cwav;
        }

        /// <summary>
        /// Студия кастомизации 3DS баннеров и Switch иконок.
        /// </summary>
        public static bool InjectBcwavIntoBannerBin(string bannerBinPath, byte[] bcwavBytes)
        {
            if (!File.Exists(bannerBinPath) || bcwavBytes == null || bcwavBytes.Length < 0x40)
                return false;

            try
            {
                byte[] banner = File.ReadAllBytes(bannerBinPath);
                if (banner.Length < 0x88 || Encoding.ASCII.GetString(banner, 0, 4) != "CBMD")
                    return false;

                int cwavOffset = BitConverter.ToInt32(banner, 0x84);
                if (cwavOffset <= 0 || cwavOffset > banner.Length)
                {
                    cwavOffset = (banner.Length + 0x1F) & ~0x1F;
                }

                byte[] newBanner = new byte[cwavOffset + bcwavBytes.Length];
                Array.Copy(banner, 0, newBanner, 0, Math.Min(banner.Length, cwavOffset));
                Array.Copy(bcwavBytes, 0, newBanner, cwavOffset, bcwavBytes.Length);
                Array.Copy(BitConverter.GetBytes((uint)cwavOffset), 0, newBanner, 0x84, 4);

                File.WriteAllBytes(bannerBinPath, newBanner);
                return true;
            }
            catch (Exception ex)
            {
                App.Logger.Log($"[IconStudio] Ошибка инъекции BCWAV в banner.bin: {ex.Message}", LogLevel.Warning);
                return false;
            }
        }

        /// <summary>
        /// Студия кастомизации 3DS баннеров и Switch иконок.
        /// </summary>
        public static void ApplyCustom3dsMetadataAndBannerToExtractedDir(GameMetadataEditModel model, string exefsDir, ProcessingTask? task = null)
        {
            if (model == null || !Directory.Exists(exefsDir)) return;

            try
            {
                string iconBinPath = Path.Combine(exefsDir, "icon.bin");
                byte[]? existingSmdh = File.Exists(iconBinPath) ? File.ReadAllBytes(iconBinPath) : null;

                byte[]? iconBytes = model.CustomIconBytes ?? model.OriginalIconBytes;
                if (model.HasBadges && model.CustomIconBytes == null && iconBytes != null)
                {
                    iconBytes = RenderIconWithBadges(
                        iconBytes,
                        48,
                        model.BadgeRus,
                        model.Badge60Fps,
                        model.BadgeMod,
                        model.BadgeAllDlc,
                        model.CustomBadgeText,
                        model.BadgePosition,
                        outputPng: true);
                }

                string engTitle = !string.IsNullOrWhiteSpace(model.TitleNameEnglish) ? model.TitleNameEnglish : model.TitleNameRussian;
                string rusTitle = !string.IsNullOrWhiteSpace(model.TitleNameRussian) ? model.TitleNameRussian : engTitle;
                byte[] newSmdh = BuildSmdhBytes(existingSmdh, engTitle, engTitle, model.Publisher, iconBytes, rusTitle);
                File.WriteAllBytes(iconBinPath, newSmdh);

                if (task != null)
                {
                    App.RunOnUI(() => task.LogDetails += $"\n🎨 [3DS Banner Studio] Обновлён SMDH паспорт и иконки 48x48/24x24: «{rusTitle}»");
                }

                if (!string.IsNullOrWhiteSpace(model.CustomAudioWavPath) && File.Exists(model.CustomAudioWavPath))
                {
                    string bannerBinPath = Path.Combine(exefsDir, "banner.bin");
                    byte[]? bcwav = BuildBcwavFromAudioFile(model.CustomAudioWavPath);
                    if (bcwav != null && File.Exists(bannerBinPath))
                    {
                        if (InjectBcwavIntoBannerBin(bannerBinPath, bcwav) && task != null)
                        {
                            App.RunOnUI(() => task.LogDetails += $"\n🎵 [3DS Banner Studio] Вшит кастомный аудио-джингл баннера ({Path.GetFileName(model.CustomAudioWavPath)}, {bcwav.Length} байт)");
                        }
                    }
                }
            }
            catch (Exception ex)
            {
                App.Logger.Log($"[IconStudio] Ошибка модификации 3DS ExeFS: {ex.Message}", LogLevel.Warning);
            }
        }

        /// <summary>
        /// Студия кастомизации 3DS баннеров и Switch иконок.
        /// </summary>
        public static bool Patch3dsSmdhInPlace(string filePath, GameMetadataEditModel model)
        {
            if (string.IsNullOrEmpty(filePath) || !File.Exists(filePath) || model == null) return false;
            try
            {
                using var fs = new FileStream(filePath, FileMode.Open, FileAccess.ReadWrite, FileShare.ReadWrite);
                byte[] buf = new byte[64 * 1024];
                long pos = 0;
                long smdhOffset = -1;

                while (pos < fs.Length - 0x36C0)
                {
                    fs.Position = pos;
                    int read = fs.Read(buf, 0, buf.Length);
                    if (read < 4) break;
                    for (int i = 0; i <= read - 4; i++)
                    {
                        if (buf[i] == 'S' && buf[i + 1] == 'M' && buf[i + 2] == 'D' && buf[i + 3] == 'H')
                        {
                            smdhOffset = pos + i;
                            break;
                        }
                    }
                    if (smdhOffset >= 0) break;
                    pos += read - 4;
                }

                if (smdhOffset < 0 || smdhOffset + 0x36C0 > fs.Length) return false;

                fs.Position = smdhOffset;
                byte[] existingSmdh = new byte[0x36C0];
                fs.Read(existingSmdh, 0, 0x36C0);

                byte[]? iconBytes = model.CustomIconBytes ?? model.OriginalIconBytes;
                if (model.HasBadges && model.CustomIconBytes == null && iconBytes != null)
                {
                    iconBytes = RenderIconWithBadges(iconBytes, 48, model.BadgeRus, model.Badge60Fps, model.BadgeMod, model.BadgeAllDlc, model.CustomBadgeText, model.BadgePosition, true);
                }

                string engTitle = !string.IsNullOrWhiteSpace(model.TitleNameEnglish) ? model.TitleNameEnglish : model.TitleNameRussian;
                string rusTitle = !string.IsNullOrWhiteSpace(model.TitleNameRussian) ? model.TitleNameRussian : engTitle;
                byte[] newSmdh = BuildSmdhBytes(existingSmdh, engTitle, engTitle, model.Publisher, iconBytes, rusTitle);

                fs.Position = smdhOffset;
                fs.Write(newSmdh, 0, 0x36C0);

                // Пересчитываем SHA-256 записи icon в ExeFS и ExeFS Superblock Hash в NCCH Header
                TryRecalculateNcchExefsHashes(fs, smdhOffset, newSmdh);
                return true;
            }
            catch
            {
                return false;
            }
        }

        private static void TryRecalculateNcchExefsHashes(FileStream fs, long smdhOffset, byte[] newSmdh)
        {
            long ncchOffset = LocateOwningNcchOffset(fs, smdhOffset);
            if (ncchOffset < 0 || ncchOffset + 0x200 > fs.Length) return;

            byte[] ncchHdr = new byte[0x200];
            fs.Position = ncchOffset;
            if (fs.Read(ncchHdr, 0, 0x200) < 0x200) return;
            if (ncchHdr[0x100] != 'N' || ncchHdr[0x101] != 'C' || ncchHdr[0x102] != 'C' || ncchHdr[0x103] != 'H') return;

            uint exefsOffsetUnits = BitConverter.ToUInt32(ncchHdr, 0x1A0);
            uint exefsSizeUnits = BitConverter.ToUInt32(ncchHdr, 0x1A4);
            uint exefsHashRegionUnits = BitConverter.ToUInt32(ncchHdr, 0x1A8);
            if (exefsOffsetUnits == 0 || exefsSizeUnits == 0) return;

            long exefsOffset = ncchOffset + (long)exefsOffsetUnits * 0x200L;
            if (exefsOffset + 0x200 > fs.Length) return;

            byte[] exefsHdr = new byte[0x200];
            fs.Position = exefsOffset;
            if (fs.Read(exefsHdr, 0, 0x200) < 0x200) return;

            bool updatedIconHash = false;
            for (int i = 0; i < 10; i++)
            {
                string fname = Encoding.ASCII.GetString(exefsHdr, i * 16, 8).TrimEnd('\0');
                uint fOff = BitConverter.ToUInt32(exefsHdr, i * 16 + 8);
                uint fSize = BitConverter.ToUInt32(exefsHdr, i * 16 + 12);
                long absFileOff = exefsOffset + 0x200L + fOff;
                if (fname == "icon" && fSize >= 0x36C0 && absFileOff == smdhOffset && absFileOff + fSize <= fs.Length)
                {
                    byte[] iconPayload = new byte[fSize];
                    fs.Position = absFileOff;
                    fs.Read(iconPayload, 0, (int)fSize);
                    byte[] iconHash = System.Security.Cryptography.SHA256.HashData(iconPayload);
                    int hashSlotOff = 0x1E0 - i * 32; // Таблица хешей ExeFS хранится в обратном порядке (9..0)
                    Buffer.BlockCopy(iconHash, 0, exefsHdr, hashSlotOff, 32);
                    updatedIconHash = true;
                    break;
                }
            }

            if (!updatedIconHash) return;

            fs.Position = exefsOffset;
            fs.Write(exefsHdr, 0, 0x200);

            long hashRegionBytes = Math.Max(0x200L, (long)exefsHashRegionUnits * 0x200L);
            if (exefsOffset + hashRegionBytes <= fs.Length)
            {
                byte[] hashRegion = new byte[hashRegionBytes];
                fs.Position = exefsOffset;
                fs.Read(hashRegion, 0, (int)hashRegionBytes);
                byte[] superblockHash = System.Security.Cryptography.SHA256.HashData(hashRegion);
                fs.Position = ncchOffset + 0x1C0;
                fs.Write(superblockHash, 0, 32);
            }
        }

        private static long LocateOwningNcchOffset(FileStream fs, long smdhOffset)
        {
            if (fs.Length >= 0x200)
            {
                byte[] magic = new byte[4];
                fs.Position = 0x100;
                fs.Read(magic, 0, 4);
                string mStr = Encoding.ASCII.GetString(magic);
                if (mStr == "NCCH") return 0;
                if (mStr == "NCSD" && fs.Length >= 0x4200)
                {
                    byte[] partBuf = new byte[4];
                    fs.Position = 0x120;
                    fs.Read(partBuf, 0, 4);
                    uint part0Units = BitConverter.ToUInt32(partBuf, 0);
                    return (long)part0Units * 0x200L;
                }
            }

            // Поиск ближайшего NCCH заголовка перед smdhOffset (например внутри CIA)
            long searchStart = Math.Max(0, smdhOffset - 16L * 1024 * 1024);
            byte[] buf = new byte[64 * 1024];
            long bestNcch = -1;
            for (long pos = searchStart; pos < smdhOffset; pos += buf.Length - 0x200)
            {
                fs.Position = pos;
                int r = fs.Read(buf, 0, buf.Length);
                if (r < 0x104) break;
                for (int i = 0x100; i <= r - 4; i += 0x40)
                {
                    if (buf[i] == 'N' && buf[i + 1] == 'C' && buf[i + 2] == 'C' && buf[i + 3] == 'H')
                    {
                        long cand = pos + i - 0x100;
                        if (cand < smdhOffset) bestNcch = cand;
                    }
                }
            }
            return bestNcch;
        }
    }
}
