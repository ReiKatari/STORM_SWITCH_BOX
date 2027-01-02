using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Globalization;
using System.IO;
using System.IO.Compression;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Security.Cryptography.X509Certificates;
using System.Text.Json;
using System.Text.Json.Nodes;
using System.Threading;
using System.Threading.Tasks;
using System.Windows.Forms;
using Microsoft.Win32;

namespace StormSwitchBox.Installer
{
    public sealed class VolumetricButton : Button
    {
        public Color PrimaryColor { get; set; } = Color.FromArgb(139, 92, 246);
        public Color SecondaryColor { get; set; } = Color.FromArgb(6, 182, 212);
        public bool IsPrimary { get; set; } = false;
        public bool IsDayTheme { get; set; } = false;
        private bool _hover = false;
        private bool _pressed = false;

        public VolumetricButton()
        {
            SetStyle(ControlStyles.AllPaintingInWmPaint | ControlStyles.OptimizedDoubleBuffer | ControlStyles.ResizeRedraw | ControlStyles.UserPaint, true);
            FlatStyle = FlatStyle.Flat;
            FlatAppearance.BorderSize = 0;
            UseMnemonic = false;
            Cursor = Cursors.Hand;
        }

        protected override void OnMouseEnter(EventArgs e) { _hover = true; Invalidate(); base.OnMouseEnter(e); }
        protected override void OnMouseLeave(EventArgs e) { _hover = false; _pressed = false; Invalidate(); base.OnMouseLeave(e); }
        protected override void OnMouseDown(MouseEventArgs mevent) { _pressed = true; Invalidate(); base.OnMouseDown(mevent); }
        protected override void OnMouseUp(MouseEventArgs mevent) { _pressed = false; Invalidate(); base.OnMouseUp(mevent); }

        protected override void OnPaint(PaintEventArgs pevent)
        {
            var g = pevent.Graphics;
            g.SmoothingMode = SmoothingMode.AntiAlias;
            g.Clear(InstallerForm.ResolveOpaqueBackColor(Parent, IsDayTheme ? Color.FromArgb(241, 245, 249) : Color.FromArgb(10, 9, 28)));
            InstallerForm.PaintOpticalDotGrid(g, this, IsDayTheme);

            int offset = _pressed ? 2 : (_hover ? -1 : 0);
            Rectangle rect = new Rectangle(1, 2 + Math.Max(0, offset), Width - 3, Height - 5);
            using var path = InstallerForm.GetRoundedRectPath(rect, 6);

            if (!_pressed)
            {
                Rectangle shadowRect = new Rectangle(1, 4, Width - 3, Height - 5);
                using var shadowPath = InstallerForm.GetRoundedRectPath(shadowRect, 6);
                using var shadowBrush = new SolidBrush(IsDayTheme ? Color.FromArgb(32, 15, 23, 42) : Color.FromArgb(140, 0, 0, 0));
                g.FillPath(shadowBrush, shadowPath);
            }

            Color c1;
            Color c2;
            Color textFg;
            Color borderCol;
            if (IsPrimary)
            {
                (c1, c2) = InstallerForm.ResolvePrimaryButtonGradient(PrimaryColor);
                if (_hover)
                {
                    c1 = Color.FromArgb(
                        Math.Min(255, c1.R + 14),
                        Math.Min(255, c1.G + 14),
                        Math.Min(255, c1.B + 14));
                }
                textFg = Color.White;
                borderCol = Color.FromArgb(_hover ? 175 : 105, 255, 255, 255);
            }
            else if (IsDayTheme)
            {
                c1 = _hover ? Color.FromArgb(241, 245, 249) : Color.White;
                c2 = _hover ? Color.FromArgb(226, 232, 240) : Color.FromArgb(238, 242, 249);
                textFg = Color.FromArgb(15, 23, 42);
                borderCol = _hover ? PrimaryColor : Color.FromArgb(148, 163, 184);
            }
            else
            {
                c1 = Color.FromArgb(_hover ? 52 : 38, _hover ? 42 : 31, _hover ? 90 : 68);
                c2 = Color.FromArgb(23, 19, 43);
                textFg = ForeColor;
                borderCol = Color.FromArgb(_hover ? 140 : 88, 255, 255, 255);
            }

            using (var grad = new LinearGradientBrush(rect, c1, c2, 135f))
            {
                g.FillPath(grad, path);
            }
            using (var topPen = new Pen(borderCol, 1.2f))
            {
                g.DrawPath(topPen, path);
            }

            var flags = TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter | TextFormatFlags.NoPrefix;
            if (RightToLeft == RightToLeft.Yes) flags |= TextFormatFlags.RightToLeft;
            TextRenderer.DrawText(g, Text, Font, rect, Enabled ? textFg : Color.FromArgb(148, 163, 184), flags);
        }
    }

    public sealed class StormCheckBox : CheckBox
    {
        public Color AccentColor { get; set; } = Color.FromArgb(139, 92, 246);
        public Color InputBackColor { get; set; } = Color.FromArgb(24, 22, 62);
        public bool IsDayTheme { get; set; } = false;
        private bool _hover = false;

        public StormCheckBox()
        {
            SetStyle(ControlStyles.AllPaintingInWmPaint | ControlStyles.OptimizedDoubleBuffer | ControlStyles.ResizeRedraw | ControlStyles.UserPaint, true);
            AutoSize = false;
            Height = 26;
            Width = 784;
            UseMnemonic = false;
            Cursor = Cursors.Hand;
        }

        protected override void OnMouseEnter(EventArgs e) { _hover = true; Invalidate(); base.OnMouseEnter(e); }
        protected override void OnMouseLeave(EventArgs e) { _hover = false; Invalidate(); base.OnMouseLeave(e); }
        protected override void OnCheckedChanged(EventArgs e) { Invalidate(); base.OnCheckedChanged(e); }

        protected override void OnPaint(PaintEventArgs pevent)
        {
            var g = pevent.Graphics;
            g.SmoothingMode = SmoothingMode.AntiAlias;
            g.Clear(InstallerForm.ResolveOpaqueBackColor(Parent, IsDayTheme ? Color.FromArgb(241, 245, 249) : Color.FromArgb(10, 9, 28)));
            InstallerForm.PaintOpticalDotGrid(g, this, IsDayTheme);

            int boxSize = 16;
            int by = (Height - boxSize) / 2;
            bool rtl = RightToLeft == RightToLeft.Yes;
            var boxRect = rtl ? new Rectangle(Width - boxSize - 2, by, boxSize, boxSize) : new Rectangle(1, by, boxSize, boxSize);
            using var boxPath = InstallerForm.GetRoundedRectPath(boxRect, 4);

            // Solid accent square with zero checkmarks (STORM Law)
            if (Checked)
            {
                using var fill = new SolidBrush(AccentColor);
                g.FillPath(fill, boxPath);
                using var topPen = new Pen(Color.FromArgb(95, 255, 255, 255), 1f);
                g.DrawPath(topPen, boxPath);
            }
            else
            {
                Color bg = IsDayTheme ? Color.White : InputBackColor;
                Color border = _hover ? AccentColor : (IsDayTheme ? Color.FromArgb(100, 116, 139) : Color.FromArgb(148, 136, 188));
                using var fill = new SolidBrush(bg);
                g.FillPath(fill, boxPath);
                using var pen = new Pen(border, 1.5f);
                g.DrawPath(pen, boxPath);
            }

            var textRect = rtl
                ? new Rectangle(2, 0, Math.Max(10, Width - boxSize - 12), Height)
                : new Rectangle(boxSize + 10, 0, Math.Max(10, Width - boxSize - 12), Height);
            var flags = TextFormatFlags.VerticalCenter | TextFormatFlags.NoPrefix | TextFormatFlags.SingleLine | (rtl ? (TextFormatFlags.Right | TextFormatFlags.RightToLeft) : TextFormatFlags.Left);
            TextRenderer.DrawText(g, Text, Font, textRect, ForeColor, flags);
        }
    }

    public sealed class StormRadioButton : RadioButton
    {
        public Color AccentColor { get; set; } = Color.FromArgb(139, 92, 246);
        public Color InputBackColor { get; set; } = Color.FromArgb(24, 22, 62);
        public bool IsDayTheme { get; set; } = false;
        private bool _hover = false;

        public StormRadioButton()
        {
            SetStyle(ControlStyles.AllPaintingInWmPaint | ControlStyles.OptimizedDoubleBuffer | ControlStyles.ResizeRedraw | ControlStyles.UserPaint, true);
            AutoSize = false;
            Height = 24;
            Width = 784;
            UseMnemonic = false;
            Cursor = Cursors.Hand;
        }

        protected override void OnMouseEnter(EventArgs e) { _hover = true; Invalidate(); base.OnMouseEnter(e); }
        protected override void OnMouseLeave(EventArgs e) { _hover = false; Invalidate(); base.OnMouseLeave(e); }
        protected override void OnCheckedChanged(EventArgs e) { Invalidate(); base.OnCheckedChanged(e); }

        protected override void OnPaint(PaintEventArgs pevent)
        {
            var g = pevent.Graphics;
            g.SmoothingMode = SmoothingMode.AntiAlias;
            g.Clear(InstallerForm.ResolveOpaqueBackColor(Parent, IsDayTheme ? Color.FromArgb(241, 245, 249) : Color.FromArgb(10, 9, 28)));
            InstallerForm.PaintOpticalDotGrid(g, this, IsDayTheme);

            int size = 16;
            int cy = (Height - size) / 2;
            bool rtl = RightToLeft == RightToLeft.Yes;
            var outer = rtl ? new Rectangle(Width - size - 2, cy, size, size) : new Rectangle(1, cy, size, size);

            Color fillBg = IsDayTheme ? Color.White : InputBackColor;
            Color border = (Checked || _hover) ? AccentColor : (IsDayTheme ? Color.FromArgb(100, 116, 139) : Color.FromArgb(148, 136, 188));
            using (var bgBrush = new SolidBrush(fillBg))
            {
                g.FillEllipse(bgBrush, outer);
            }
            using (var pen = new Pen(border, Checked ? 2f : 1.5f))
            {
                g.DrawEllipse(pen, outer);
            }
            if (Checked)
            {
                var dot = new Rectangle(outer.X + 4, outer.Y + 4, size - 8, size - 8);
                using var dotBrush = new SolidBrush(AccentColor);
                g.FillEllipse(dotBrush, dot);
            }

            var textRect = rtl
                ? new Rectangle(2, 0, Math.Max(10, Width - size - 12), Height)
                : new Rectangle(size + 10, 0, Math.Max(10, Width - size - 12), Height);
            var flags = TextFormatFlags.VerticalCenter | TextFormatFlags.NoPrefix | TextFormatFlags.SingleLine | (rtl ? (TextFormatFlags.Right | TextFormatFlags.RightToLeft) : TextFormatFlags.Left);
            TextRenderer.DrawText(g, Text, Font, textRect, ForeColor, flags);
        }
    }

    public sealed class StormTextBox : Control
    {
        private readonly TextBox _inner;
        private Color _inputBackColor = Color.FromArgb(24, 22, 62);
        private bool _hover = false;
        private bool _focused = false;

        public Color InputBackColor
        {
            get => _inputBackColor;
            set
            {
                _inputBackColor = value;
                if (_inner != null) _inner.BackColor = value;
                Invalidate();
            }
        }
        public Color AccentColor { get; set; } = Color.FromArgb(139, 92, 246);
        public bool IsDayTheme { get; set; } = false;

        [System.Diagnostics.CodeAnalysis.AllowNull]
        public override string Text
        {
            get => _inner?.Text ?? "";
            set
            {
                if (_inner != null && _inner.Text != (value ?? ""))
                    _inner.Text = value ?? "";
            }
        }

        public StormTextBox()
        {
            SetStyle(ControlStyles.AllPaintingInWmPaint | ControlStyles.OptimizedDoubleBuffer | ControlStyles.ResizeRedraw | ControlStyles.UserPaint, true);
            Height = 32;
            Cursor = Cursors.IBeam;
            _inner = new TextBox
            {
                BorderStyle = BorderStyle.None,
                Multiline = false,
                BackColor = _inputBackColor,
                ForeColor = Color.White,
                RightToLeft = RightToLeft.No
            };
            _inner.GotFocus += (s, e) => { _focused = true; Invalidate(); };
            _inner.LostFocus += (s, e) => { _focused = false; Invalidate(); };
            _inner.MouseEnter += (s, e) => { _hover = true; Invalidate(); };
            _inner.MouseLeave += (s, e) => { _hover = false; Invalidate(); };
            _inner.TextChanged += (s, e) => OnTextChanged(e);
            Controls.Add(_inner);
            CenterInnerTextBox();
        }

        public void CenterInnerTextBox()
        {
            if (_inner == null) return;
            const int padX = 12;
            int boxTop = 2;
            int boxH = Math.Max(16, Height - 5);
            _inner.Width = Math.Max(20, Width - padX * 2);
            int y = boxTop + Math.Max(1, (boxH - _inner.PreferredHeight) / 2);
            _inner.Location = new Point(padX, y);
        }

        protected override void OnMouseEnter(EventArgs e) { _hover = true; Invalidate(); base.OnMouseEnter(e); }
        protected override void OnMouseLeave(EventArgs e) { _hover = false; Invalidate(); base.OnMouseLeave(e); }
        protected override void OnMouseDown(MouseEventArgs e) { _inner?.Focus(); base.OnMouseDown(e); }
        protected override void OnResize(EventArgs e) { base.OnResize(e); CenterInnerTextBox(); }
        protected override void OnHandleCreated(EventArgs e) { base.OnHandleCreated(e); CenterInnerTextBox(); }
        protected override void OnFontChanged(EventArgs e)
        {
            base.OnFontChanged(e);
            if (_inner != null && !_inner.IsDisposed)
            {
                _inner.Font = Font;
                CenterInnerTextBox();
            }
        }
        protected override void OnForeColorChanged(EventArgs e)
        {
            base.OnForeColorChanged(e);
            if (_inner != null) _inner.ForeColor = ForeColor;
        }
        protected override void OnRightToLeftChanged(EventArgs e)
        {
            base.OnRightToLeftChanged(e);
            // Keep file paths strictly LTR so drive letters never reorder
            if (_inner != null) _inner.RightToLeft = RightToLeft.No;
        }

        protected override void OnPaint(PaintEventArgs pevent)
        {
            var g = pevent.Graphics;
            g.SmoothingMode = SmoothingMode.AntiAlias;
            g.Clear(InstallerForm.ResolveOpaqueBackColor(Parent, IsDayTheme ? Color.FromArgb(241, 245, 249) : Color.FromArgb(10, 9, 28)));
            InstallerForm.PaintOpticalDotGrid(g, this, IsDayTheme);

            Rectangle rect = new Rectangle(1, 2, Width - 3, Height - 5);
            using var path = InstallerForm.GetRoundedRectPath(rect, 6);

            Rectangle shadowRect = new Rectangle(1, 4, Width - 3, Height - 5);
            using (var shadowPath = InstallerForm.GetRoundedRectPath(shadowRect, 6))
            using (var shadowBrush = new SolidBrush(IsDayTheme ? Color.FromArgb(22, 15, 23, 42) : Color.FromArgb(120, 0, 0, 0)))
            {
                g.FillPath(shadowBrush, shadowPath);
            }

            using (var fill = new SolidBrush(_inputBackColor))
            {
                g.FillPath(fill, path);
            }

            using (var innerShade = new Pen(IsDayTheme ? Color.FromArgb(22, 15, 23, 42) : Color.FromArgb(80, 0, 0, 0), 1f))
            {
                g.DrawLine(innerShade, rect.X + 10, rect.Y + 1, rect.Right - 10, rect.Y + 1);
            }

            if (_focused)
            {
                using var glowPen = new Pen(Color.FromArgb(65, AccentColor), 2.4f);
                g.DrawPath(glowPen, path);
                using var borderPen = new Pen(AccentColor, 1.4f);
                g.DrawPath(borderPen, path);
            }
            else if (_hover)
            {
                using var borderPen = new Pen(Color.FromArgb(185, AccentColor), 1.3f);
                g.DrawPath(borderPen, path);
            }
            else
            {
                Color borderCol = IsDayTheme ? Color.FromArgb(148, 163, 184) : Color.FromArgb(88, 76, 134);
                using var borderPen = new Pen(borderCol, 1.2f);
                g.DrawPath(borderPen, path);
            }
        }
    }

    public sealed class StormProgressBar : Control
    {
        private int _targetValue = 0;
        private float _displayValue = 0f;
        private int _lastEmittedPercent = -1;
        private float _phase = 0f;
        private bool _isCompleted = false;
        private Color _accentColor = Color.FromArgb(139, 92, 246);
        private Color _trackBackColor = Color.FromArgb(24, 22, 62);
        private bool _isDayTheme = false;
        private readonly System.Windows.Forms.Timer _animTimer;

        public event Action<int>? DisplayPercentChanged;

        public StormProgressBar()
        {
            SetStyle(
                ControlStyles.AllPaintingInWmPaint
                | ControlStyles.OptimizedDoubleBuffer
                | ControlStyles.ResizeRedraw
                | ControlStyles.UserPaint,
                true);
            Size = new Size(788, 16);
            TabStop = false;
            _animTimer = new System.Windows.Forms.Timer { Interval = 16 };
            _animTimer.Tick += (_, _) => OnAnimTick();
        }

        [System.ComponentModel.DesignerSerializationVisibility(System.ComponentModel.DesignerSerializationVisibility.Hidden)]
        public int Value
        {
            get => _targetValue;
            set
            {
                int clamped = Math.Clamp(value, 0, 100);
                _targetValue = clamped;
                EnsureTimerState();
                Invalidate();
            }
        }

        public float DisplayValue => _displayValue;

        [System.ComponentModel.DesignerSerializationVisibility(System.ComponentModel.DesignerSerializationVisibility.Hidden)]
        public bool IsCompleted
        {
            get => _isCompleted;
            set
            {
                if (_isCompleted != value)
                {
                    _isCompleted = value;
                    Invalidate();
                }
            }
        }

        [System.ComponentModel.DesignerSerializationVisibility(System.ComponentModel.DesignerSerializationVisibility.Hidden)]
        public Color AccentColor
        {
            get => _accentColor;
            set { _accentColor = value; Invalidate(); }
        }

        [System.ComponentModel.DesignerSerializationVisibility(System.ComponentModel.DesignerSerializationVisibility.Hidden)]
        public Color TrackBackColor
        {
            get => _trackBackColor;
            set { _trackBackColor = value; Invalidate(); }
        }

        [System.ComponentModel.DesignerSerializationVisibility(System.ComponentModel.DesignerSerializationVisibility.Hidden)]
        public bool IsDayTheme
        {
            get => _isDayTheme;
            set { _isDayTheme = value; Invalidate(); }
        }

        public void ResetInstant(int val = 0)
        {
            int clamped = Math.Clamp(val, 0, 100);
            _targetValue = clamped;
            _displayValue = clamped;
            _isCompleted = false;
            _phase = 0f;
            EmitPercentIfChanged(clamped);
            EnsureTimerState();
            Invalidate();
        }

        public async Task WaitForSmoothReachAsync(int target, int maxMs = 360)
        {
            int clamped = Math.Clamp(target, 0, 100);
            Value = clamped;
            var sw = Stopwatch.StartNew();
            while (!IsDisposed && sw.ElapsedMilliseconds < maxMs && Math.Abs(_displayValue - clamped) > 0.5f)
            {
                StepEasing();
                Invalidate();
                await Task.Delay(16);
            }
            if (!IsDisposed)
            {
                _displayValue = clamped;
                _targetValue = clamped;
                EmitPercentIfChanged(clamped);
                Invalidate();
            }
        }

        internal void AdvanceAnimationForTest(float phaseDelta, float? forceDisplayValue = null)
        {
            _phase += phaseDelta;
            if (forceDisplayValue.HasValue)
            {
                float clamped = Math.Clamp(forceDisplayValue.Value, 0f, 100f);
                _displayValue = clamped;
                _targetValue = (int)Math.Round(clamped);
                EmitPercentIfChanged(_targetValue);
            }
            Invalidate();
        }

        protected override void OnVisibleChanged(EventArgs e)
        {
            base.OnVisibleChanged(e);
            EnsureTimerState();
        }

        protected override void OnHandleCreated(EventArgs e)
        {
            base.OnHandleCreated(e);
            EnsureTimerState();
        }

        protected override void Dispose(bool disposing)
        {
            if (disposing)
            {
                _animTimer.Stop();
                _animTimer.Dispose();
            }
            base.Dispose(disposing);
        }

        private void EnsureTimerState()
        {
            bool shouldRun = Visible && IsHandleCreated && !IsDisposed && !DesignMode;
            if (shouldRun && !_animTimer.Enabled) _animTimer.Start();
            else if (!shouldRun && _animTimer.Enabled) _animTimer.Stop();
        }

        private void EmitPercentIfChanged(int pct)
        {
            if (pct != _lastEmittedPercent)
            {
                _lastEmittedPercent = pct;
                DisplayPercentChanged?.Invoke(pct);
            }
        }

        private void StepEasing()
        {
            _phase += _isCompleted ? 0.055f : 0.095f;
            if (_phase > 6283f) _phase -= 6283f;
            float diff = _targetValue - _displayValue;
            if (Math.Abs(diff) < 0.25f)
            {
                _displayValue = _targetValue;
            }
            else
            {
                _displayValue += Math.Sign(diff) * Math.Max(0.7f, Math.Abs(diff) * 0.22f);
            }
            EmitPercentIfChanged(Math.Clamp((int)Math.Round(_displayValue), 0, 100));
        }

        private void OnAnimTick()
        {
            if (IsDisposed || !Visible) { _animTimer.Stop(); return; }
            StepEasing();
            Invalidate();
        }

        private static GraphicsPath CreatePillPath(RectangleF r)
        {
            var path = new GraphicsPath();
            float d = Math.Max(2f, Math.Min(r.Height, r.Width));
            path.AddArc(r.X, r.Y, d, d, 90, 180);
            path.AddArc(r.Right - d, r.Y, d, d, 270, 180);
            path.CloseFigure();
            return path;
        }

        private static Color BlendColor(Color a, Color b, float t)
        {
            t = Math.Clamp(t, 0f, 1f);
            return Color.FromArgb(
                (int)Math.Round(a.A + (b.A - a.A) * t),
                (int)Math.Round(a.R + (b.R - a.R) * t),
                (int)Math.Round(a.G + (b.G - a.G) * t),
                (int)Math.Round(a.B + (b.B - a.B) * t));
        }

        private static Color ScaleColor(Color c, float factor, int alpha = 255)
        {
            return Color.FromArgb(
                Math.Clamp(alpha, 0, 255),
                Math.Clamp((int)Math.Round(c.R * factor), 0, 255),
                Math.Clamp((int)Math.Round(c.G * factor), 0, 255),
                Math.Clamp((int)Math.Round(c.B * factor), 0, 255));
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            Graphics g = e.Graphics;
            g.SmoothingMode = SmoothingMode.AntiAlias;
            g.PixelOffsetMode = PixelOffsetMode.HighQuality;

            Color parentBg = InstallerForm.ResolveOpaqueBackColor(Parent, BackColor);
            g.Clear(parentBg);
            InstallerForm.PaintOpticalDotGrid(g, this, IsDayTheme);

            if (Width < 8 || Height < 6) return;

            RectangleF trackRect = new RectangleF(0.5f, 1.0f, Width - 1.5f, Height - 2.5f);
            using var pillPath = CreatePillPath(trackRect);

            // Subtle outer ambient shadow under the capsule
            RectangleF shadowRect = new RectangleF(trackRect.X + 0.5f, trackRect.Y + 1.0f, trackRect.Width - 1f, trackRect.Height);
            using (var shadowPath = CreatePillPath(shadowRect))
            using (var shadowBrush = new SolidBrush(_isDayTheme ? Color.FromArgb(20, 15, 23, 42) : Color.FromArgb(95, 0, 0, 0)))
            {
                g.FillPath(shadowBrush, shadowPath);
            }

            // Recessed volumetric track
            Color trackTop = _isDayTheme ? Color.FromArgb(212, 221, 234) : ScaleColor(_trackBackColor, 0.72f);
            Color trackBot = _isDayTheme ? Color.FromArgb(232, 238, 246) : ScaleColor(_trackBackColor, 1.18f);
            using (var trackBrush = new LinearGradientBrush(trackRect, trackTop, trackBot, LinearGradientMode.Vertical))
            {
                g.FillPath(trackBrush, pillPath);
            }

            // Subtle diagonal storm-cloud ambient bands on track
            var savedTrackState = g.Save();
            g.SetClip(pillPath, CombineMode.Intersect);
            float stripeOffset = (_phase * 14f) % 44f;
            using (var trackCloudBrush = new SolidBrush(Color.FromArgb(_isDayTheme ? 18 : 22, _accentColor)))
            {
                for (float sx = -44f + stripeOffset; sx < trackRect.Right + 44f; sx += 44f)
                {
                    PointF[] band =
                    {
                        new PointF(sx, trackRect.Bottom + 1f),
                        new PointF(sx + 16f, trackRect.Bottom + 1f),
                        new PointF(sx + 28f, trackRect.Top - 1f),
                        new PointF(sx + 12f, trackRect.Top - 1f),
                    };
                    g.FillPolygon(trackCloudBrush, band);
                }
            }
            g.Restore(savedTrackState);

            float pct = Math.Clamp(_displayValue / 100f, 0f, 1f);
            float fillW = trackRect.Width * pct;
            bool isRtl = RightToLeft == RightToLeft.Yes;

            if (fillW >= 1.5f)
            {
                float fillX = isRtl ? (trackRect.Right - fillW) : trackRect.X;
                RectangleF fillRect = new RectangleF(fillX, trackRect.Y, fillW, trackRect.Height);

                var savedFillState = g.Save();
                g.SetClip(pillPath, CombineMode.Intersect);
                g.SetClip(fillRect, CombineMode.Intersect);

                // Layer 1: Aurora storm base gradient synced with active AccentColor
                Color stormCyan = _isCompleted ? Color.FromArgb(52, 211, 153) : Color.FromArgb(34, 211, 238);
                Color gradStart = ScaleColor(_accentColor, _isDayTheme ? 0.78f : 0.62f);
                Color gradMid = _isCompleted ? BlendColor(_accentColor, Color.FromArgb(16, 185, 129), 0.58f) : _accentColor;
                Color gradTip = BlendColor(stormCyan, Color.White, _isDayTheme ? 0.08f : 0.24f);
                Color gradHighlight = BlendColor(_accentColor, Color.White, 0.36f);

                float pulse = 0.5f + 0.5f * (float)Math.Sin(_phase * 0.9f);
                RectangleF gradRect = new RectangleF(
                    Math.Min(fillRect.X, trackRect.X),
                    trackRect.Y,
                    Math.Max(24f, fillRect.Width + 1f),
                    trackRect.Height);
                using (var baseBrush = new LinearGradientBrush(gradRect, gradStart, gradTip, isRtl ? 180f : 0f))
                {
                    var blend = new ColorBlend(4)
                    {
                        Positions = new[] { 0f, 0.38f + 0.14f * pulse, 0.76f, 1f },
                        Colors = new[] { gradStart, gradMid, BlendColor(gradMid, stormCyan, 0.65f), _isCompleted ? stormCyan : gradHighlight }
                    };
                    baseBrush.InterpolationColors = blend;
                    g.FillRectangle(baseBrush, fillRect);
                }

                // Layer 2: Two counter-drifting sinusoidal storm energy waves
                float midY = trackRect.Y + trackRect.Height * 0.52f;
                for (int w = 0; w < 2; w++)
                {
                    float speed = w == 0 ? 1.55f : -1.15f;
                    float freq = w == 0 ? 0.085f : 0.125f;
                    float amp = w == 0 ? 3.2f : 2.3f;
                    int waveAlpha = w == 0 ? 58 : 42;
                    Color waveCol = w == 0 ? Color.FromArgb(waveAlpha, 34, 211, 238) : Color.FromArgb(waveAlpha, 240, 249, 255);
                    if (_isCompleted && w == 0) waveCol = Color.FromArgb(54, 110, 231, 183);

                    int step = 8;
                    var pts = new List<PointF>();
                    for (float x = fillRect.X - step; x <= fillRect.Right + step; x += step)
                    {
                        float y = midY + (float)Math.Sin(x * freq + _phase * speed + w * 2.1f) * amp;
                        pts.Add(new PointF(x, y));
                    }
                    pts.Add(new PointF(fillRect.Right + step, trackRect.Bottom + 2f));
                    pts.Add(new PointF(fillRect.X - step, trackRect.Bottom + 2f));
                    using var waveBrush = new SolidBrush(waveCol);
                    g.FillPolygon(waveBrush, pts.ToArray());
                }

                // Layer 3: Procedural 2-pass electric lightning bolt inside the active storm fill
                if (fillW >= 22f)
                {
                    float boltIntensity = _isCompleted ? 0.55f : 1.0f;
                    int segStep = 12;
                    var boltPts = new List<PointF>();
                    int idx = 0;
                    for (float x = fillRect.X + 4f; x < fillRect.Right - 4f; x += segStep)
                    {
                        float h1 = (float)Math.Sin(idx * 2.7f + _phase * 2.4f);
                        float h2 = (float)Math.Cos(idx * 4.9f - _phase * 3.8f);
                        float h3 = (float)Math.Sin(idx * 7.3f + _phase * 1.9f);
                        float rawOffset = (h1 * 0.45f + h2 * 0.35f + h3 * 0.20f) * (trackRect.Height * 0.33f);
                        // Occasional sharper fork pulse along the bolt
                        float spike = (Math.Abs(Math.Sin(idx * 1.6f + _phase * 1.35f)) > 0.90) ? Math.Sign(h1 == 0 ? 1f : h1) * 2.2f : 0f;
                        float y = Math.Clamp(midY + rawOffset + spike, trackRect.Top + 2.2f, trackRect.Bottom - 2.2f);
                        boltPts.Add(new PointF(x, y));
                        idx++;
                    }
                    if (boltPts.Count >= 2)
                    {
                        var boltArr = boltPts.ToArray();
                        Color haloCol = _isCompleted
                            ? Color.FromArgb((int)(90 * boltIntensity), 110, 231, 183)
                            : Color.FromArgb((int)(120 * boltIntensity), 56, 189, 248);
                        Color coreCol = Color.FromArgb((int)(225 * boltIntensity), 240, 252, 255);
                        using var haloPen = new Pen(haloCol, 3.0f) { LineJoin = LineJoin.Round, StartCap = LineCap.Round, EndCap = LineCap.Round };
                        using var corePen = new Pen(coreCol, 1.15f) { LineJoin = LineJoin.Round, StartCap = LineCap.Round, EndCap = LineCap.Round };
                        g.DrawLines(haloPen, boltArr);
                        g.DrawLines(corePen, boltArr);
                    }
                }

                // Layer 4: Traveling angled comet shimmer sweep
                float sweepSpan = Math.Max(120f, fillW + 100f);
                float sweepPos = (_phase * 38f) % sweepSpan;
                float sweepX = isRtl ? (fillRect.Right + 50f - sweepPos) : (fillRect.X - 50f + sweepPos);
                RectangleF sweepRect = new RectangleF(sweepX - 42f, trackRect.Top, 84f, trackRect.Height);
                using (var sweepBrush = new LinearGradientBrush(sweepRect, Color.Transparent, Color.Transparent, LinearGradientMode.Horizontal))
                {
                    sweepBrush.InterpolationColors = new ColorBlend(3)
                    {
                        Positions = new[] { 0f, 0.5f, 1f },
                        Colors = new[]
                        {
                            Color.FromArgb(0, 255, 255, 255),
                            Color.FromArgb(_isCompleted ? 88 : 122, 255, 255, 255),
                            Color.FromArgb(0, 255, 255, 255)
                        }
                    };
                    PointF[] slant =
                    {
                        new PointF(sweepX - 36f, trackRect.Bottom + 1f),
                        new PointF(sweepX + 26f, trackRect.Bottom + 1f),
                        new PointF(sweepX + 42f, trackRect.Top - 1f),
                        new PointF(sweepX - 20f, trackRect.Top - 1f),
                    };
                    g.FillPolygon(sweepBrush, slant);
                }

                // Layer 5: Glowing leading plasma head + 2 micro-sparks while advancing
                if (pct > 0.01f && pct < 0.995f)
                {
                    float headX = isRtl ? fillRect.Left : fillRect.Right;
                    using (var auraBrush = new SolidBrush(Color.FromArgb(145, 56, 189, 248)))
                    {
                        g.FillEllipse(auraBrush, headX - 11f, trackRect.Top - 2f, 22f, trackRect.Height + 4f);
                    }
                    using (var coreBrush = new SolidBrush(Color.FromArgb(245, 240, 253, 255)))
                    {
                        g.FillEllipse(coreBrush, headX - 4.5f, midY - 4.5f, 9f, 9f);
                    }
                    float dir = isRtl ? 1f : -1f;
                    for (int s = 0; s < 2; s++)
                    {
                        float sx = headX + dir * (11f + s * 9f + (float)Math.Sin(_phase * 3.1f + s * 1.9f) * 3.5f);
                        float sy = midY + (float)Math.Cos(_phase * 4.2f + s * 2.4f) * 4.2f;
                        using var sparkBrush = new SolidBrush(Color.FromArgb(190 - s * 50, 224, 242, 254));
                        g.FillEllipse(sparkBrush, sx - 1.5f, sy - 1.5f, 3f, 3f);
                    }
                }

                // Layer 6: Top volumetric 3D glass specular rim
                RectangleF glossRect = new RectangleF(trackRect.X, trackRect.Y, trackRect.Width, Math.Max(2f, trackRect.Height * 0.48f));
                using (var glossBrush = new LinearGradientBrush(glossRect, Color.FromArgb(72, 255, 255, 255), Color.FromArgb(0, 255, 255, 255), LinearGradientMode.Vertical))
                {
                    g.FillRectangle(glossBrush, glossRect);
                }

                g.Restore(savedFillState);
            }

            // Crisp outer capsule border
            Color borderColor = _isCompleted
                ? Color.FromArgb(_isDayTheme ? 180 : 210, _isDayTheme ? Color.FromArgb(16, 185, 129) : Color.FromArgb(52, 211, 153))
                : (_isDayTheme ? BlendColor(Color.FromArgb(148, 163, 184), _accentColor, 0.35f) : Color.FromArgb(140, _accentColor));
            using (var borderPen = new Pen(borderColor, 1.15f))
            {
                g.DrawPath(borderPen, pillPath);
            }
        }
    }

    public sealed class StormComboBox : ComboBox
    {
        [StructLayout(LayoutKind.Sequential)]
        private struct RECT { public int Left, Top, Right, Bottom; }

        [StructLayout(LayoutKind.Sequential)]
        private struct POINT { public int X, Y; }

        [StructLayout(LayoutKind.Sequential)]
        private struct COMBOBOXINFO
        {
            public int cbSize;
            public RECT rcItem;
            public RECT rcButton;
            public int stateButton;
            public IntPtr hwndCombo;
            public IntPtr hwndEdit;
            public IntPtr hwndList;
        }

        [DllImport("user32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool GetComboBoxInfo(IntPtr hwndCombo, ref COMBOBOXINFO pcbi);

        [DllImport("user32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool GetCursorPos(out POINT lpPoint);

        [DllImport("user32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool GetWindowRect(IntPtr hWnd, out RECT lpRect);

        [DllImport("user32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool GetClientRect(IntPtr hWnd, out RECT lpRect);

        [DllImport("user32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool ScreenToClient(IntPtr hWnd, ref POINT lpPoint);

        [DllImport("user32.dll", CharSet = CharSet.Auto)]
        private static extern IntPtr SendMessage(IntPtr hWnd, int msg, IntPtr wParam, IntPtr lParam);

        [DllImport("user32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool InvalidateRect(IntPtr hWnd, IntPtr lpRect, [MarshalAs(UnmanagedType.Bool)] bool bErase);

        private const int LB_GETCURSEL = 0x0188;
        private const int LB_ITEMFROMPOINT = 0x01A9;

        public Color PopupBackColor { get; set; } = Color.FromArgb(24, 22, 62);
        public Color PopupTextColor { get; set; } = Color.White;
        public Color AccentColor { get; set; } = Color.FromArgb(139, 92, 246);
        public bool IsDayTheme { get; set; } = false;
        public Font? RenderFont { get; set; }
        public Func<int, Color?>? SwatchResolver { get; set; }
        public bool SwatchIsCircle { get; set; } = false;
        public Func<int, Font?>? ItemFontResolver { get; set; }

        public event Action<int>? HoverPreviewChanged;
        public event Action<int>? CommittedIndexChanged;
        public event Action<int>? PreviewReverted;

        private int _committedIndex = -1;
        private int _previewIndex = -1;
        private bool _isDroppedDown = false;
        private bool _committedDuringDropDown = false;
        private bool _suppressEvents = false;
        private bool _drawPreviewQueued = false;
        private int _dropGen = 0;
        private IntPtr _hwndList = IntPtr.Zero;
        private POINT _lastCursorPos;
        private int _lastListCurSel = -1;
        private readonly System.Windows.Forms.Timer _hoverTimer;

        public int CommittedIndex => _committedIndex;

        public StormComboBox()
        {
            DrawMode = DrawMode.OwnerDrawFixed;
            DropDownStyle = ComboBoxStyle.DropDownList;
            FlatStyle = FlatStyle.Flat;
            ItemHeight = 22;
            MaxDropDownItems = 16;
            IntegralHeight = true;
            _hoverTimer = new System.Windows.Forms.Timer { Interval = 25 };
            _hoverTimer.Tick += HoverTimer_Tick;
        }

        public void SetCommittedIndex(int index)
        {
            _suppressEvents = true;
            try
            {
                _committedIndex = index;
                _previewIndex = index;
                if (index >= 0 && index < Items.Count)
                    SelectedIndex = index;
                else
                    SelectedIndex = -1;
            }
            finally
            {
                _suppressEvents = false;
            }
            Invalidate();
        }

        public void RepaintOpenList()
        {
            if (_hwndList != IntPtr.Zero)
                InvalidateRect(_hwndList, IntPtr.Zero, false);
            Invalidate();
        }

        private void AcquireListHandle()
        {
            _hwndList = IntPtr.Zero;
            if (!IsHandleCreated) return;
            var info = new COMBOBOXINFO { cbSize = Marshal.SizeOf<COMBOBOXINFO>() };
            if (GetComboBoxInfo(Handle, ref info))
                _hwndList = info.hwndList;
        }

        private bool IsCursorInsideListClient(out POINT clientPt)
        {
            clientPt = default;
            if (_hwndList == IntPtr.Zero) return false;
            if (!GetCursorPos(out POINT screenPt)) return false;
            if (!GetWindowRect(_hwndList, out RECT wrc)) return false;
            if (screenPt.X < wrc.Left || screenPt.X >= wrc.Right || screenPt.Y < wrc.Top || screenPt.Y >= wrc.Bottom)
                return false;
            clientPt = screenPt;
            if (!ScreenToClient(_hwndList, ref clientPt)) return false;
            if (!GetClientRect(_hwndList, out RECT crc)) return false;
            return clientPt.X >= 0 && clientPt.X < crc.Right && clientPt.Y >= 0 && clientPt.Y < crc.Bottom;
        }

        protected override void OnDropDown(EventArgs e)
        {
            if (_previewIndex != _committedIndex && _committedIndex >= 0)
                _previewIndex = _committedIndex;
            _dropGen++;
            _isDroppedDown = true;
            _committedDuringDropDown = false;
            _committedIndex = SelectedIndex;
            _previewIndex = _committedIndex;
            AcquireListHandle();
            GetCursorPos(out _lastCursorPos);
            _lastListCurSel = _hwndList != IntPtr.Zero ? SendMessage(_hwndList, LB_GETCURSEL, IntPtr.Zero, IntPtr.Zero).ToInt32() : -1;
            _hoverTimer.Start();
            base.OnDropDown(e);
        }

        private void HoverTimer_Tick(object? sender, EventArgs e)
        {
            if (!_isDroppedDown || !DroppedDown || IsDisposed)
            {
                _hoverTimer.Stop();
                return;
            }
            if (_hwndList == IntPtr.Zero) AcquireListHandle();
            if (_hwndList == IntPtr.Zero) return;

            GetCursorPos(out POINT pt);
            bool mouseMoved = pt.X != _lastCursorPos.X || pt.Y != _lastCursorPos.Y;
            int listCurSel = SendMessage(_hwndList, LB_GETCURSEL, IntPtr.Zero, IntPtr.Zero).ToInt32();
            int targetIdx = _previewIndex;

            if (IsCursorInsideListClient(out POINT clientPt))
            {
                int lparam = (clientPt.Y << 16) | (clientPt.X & 0xFFFF);
                int res = SendMessage(_hwndList, LB_ITEMFROMPOINT, IntPtr.Zero, new IntPtr(lparam)).ToInt32();
                int idx = res & 0xFFFF;
                int outside = (res >> 16) & 0xFFFF;
                if (outside == 0 && idx >= 0 && idx < Items.Count)
                {
                    if (mouseMoved || listCurSel == _lastListCurSel)
                        targetIdx = idx;
                    else if (listCurSel >= 0 && listCurSel < Items.Count)
                        targetIdx = listCurSel;
                }
            }
            else
            {
                if (listCurSel != _lastListCurSel && listCurSel >= 0 && listCurSel < Items.Count)
                    targetIdx = listCurSel;
                else if (mouseMoved && _committedIndex >= 0)
                    targetIdx = _committedIndex;
            }

            _lastCursorPos = pt;
            _lastListCurSel = listCurSel;

            if (targetIdx != _previewIndex && targetIdx >= 0 && targetIdx < Items.Count)
            {
                _previewIndex = targetIdx;
                HoverPreviewChanged?.Invoke(targetIdx);
                RepaintOpenList();
            }
        }

        protected override void OnSelectionChangeCommitted(EventArgs e)
        {
            _committedDuringDropDown = true;
            _committedIndex = SelectedIndex;
            _previewIndex = SelectedIndex;
            CommittedIndexChanged?.Invoke(SelectedIndex);
            base.OnSelectionChangeCommitted(e);
        }

        protected override void OnSelectedIndexChanged(EventArgs e)
        {
            if (_suppressEvents) return;
            if (_isDroppedDown)
            {
                if (SelectedIndex >= 0 && SelectedIndex != _previewIndex && SelectedIndex < Items.Count)
                {
                    _previewIndex = SelectedIndex;
                    HoverPreviewChanged?.Invoke(SelectedIndex);
                    RepaintOpenList();
                }
            }
            else
            {
                _committedIndex = SelectedIndex;
                _previewIndex = SelectedIndex;
                CommittedIndexChanged?.Invoke(SelectedIndex);
            }
            base.OnSelectedIndexChanged(e);
        }

        protected override void OnDropDownClosed(EventArgs e)
        {
            _hoverTimer.Stop();
            int gen = _dropGen;
            _isDroppedDown = false;
            _hwndList = IntPtr.Zero;
            if (_committedDuringDropDown)
            {
                _committedDuringDropDown = false;
                _committedIndex = SelectedIndex;
                _previewIndex = _committedIndex;
                CommittedIndexChanged?.Invoke(_committedIndex);
            }
            else if (IsHandleCreated && !IsDisposed)
            {
                // Defer to allow Win32 CBN_SELENDOK arriving immediately after CBN_CLOSEUP
                BeginInvoke(new Action(() => FinalizeDropDownClose(gen)));
            }
            else
            {
                FinalizeDropDownClose(gen);
            }
            base.OnDropDownClosed(e);
        }

        private void FinalizeDropDownClose(int gen)
        {
            if (IsDisposed || gen != _dropGen) return;
            if (_committedDuringDropDown)
            {
                _committedDuringDropDown = false;
                return;
            }
            if (SelectedIndex != _committedIndex && _committedIndex >= 0 && _committedIndex < Items.Count)
            {
                _suppressEvents = true;
                try { SelectedIndex = _committedIndex; }
                finally { _suppressEvents = false; }
            }
            bool needsRevert = _previewIndex != _committedIndex;
            _previewIndex = _committedIndex;
            if (needsRevert)
                PreviewReverted?.Invoke(_committedIndex);
            Invalidate();
        }

        internal void SimulateOpenDropDown()
        {
            _dropGen++;
            _isDroppedDown = true;
            _committedDuringDropDown = false;
            _committedIndex = SelectedIndex;
            _previewIndex = _committedIndex;
        }

        internal void SimulateHoverPreview(int index)
        {
            if (!_isDroppedDown || index < 0 || index >= Items.Count) return;
            if (index != _previewIndex)
            {
                _previewIndex = index;
                HoverPreviewChanged?.Invoke(index);
                RepaintOpenList();
            }
        }

        internal void SimulateCommitSelection(int index)
        {
            if (index < 0 || index >= Items.Count) return;
            _suppressEvents = true;
            try { SelectedIndex = index; }
            finally { _suppressEvents = false; }
            _committedDuringDropDown = true;
            _committedIndex = index;
            _previewIndex = index;
            _isDroppedDown = false;
            _dropGen++;
            CommittedIndexChanged?.Invoke(index);
            Invalidate();
        }

        internal void SimulateCancelDropDown()
        {
            int gen = _dropGen;
            _isDroppedDown = false;
            _committedDuringDropDown = false;
            FinalizeDropDownClose(gen);
        }

        protected override void OnDrawItem(DrawItemEventArgs e)
        {
            bool isEdit = e.State.HasFlag(DrawItemState.ComboBoxEdit);
            bool isSelected = e.State.HasFlag(DrawItemState.Selected);

            if (!isEdit && _isDroppedDown && isSelected && e.Index >= 0 && e.Index != _previewIndex && !_drawPreviewQueued && IsCursorInsideListClient(out _))
            {
                int idx = e.Index;
                _drawPreviewQueued = true;
                BeginInvoke(new Action(() =>
                {
                    _drawPreviewQueued = false;
                    if (_isDroppedDown && !IsDisposed && idx != _previewIndex && idx >= 0 && idx < Items.Count)
                    {
                        _previewIndex = idx;
                        HoverPreviewChanged?.Invoke(idx);
                    }
                }));
            }

            Color bg = PopupBackColor;
            if (!isEdit && isSelected)
            {
                int a = IsDayTheme ? 48 : 84;
                bg = Color.FromArgb(
                    (PopupBackColor.R * (255 - a) + AccentColor.R * a) / 255,
                    (PopupBackColor.G * (255 - a) + AccentColor.G * a) / 255,
                    (PopupBackColor.B * (255 - a) + AccentColor.B * a) / 255);
            }
            using (var bgBrush = new SolidBrush(bg))
            {
                e.Graphics.FillRectangle(bgBrush, e.Bounds);
            }

            if (!isEdit && isSelected)
            {
                using var barBrush = new SolidBrush(AccentColor);
                e.Graphics.FillRectangle(barBrush, e.Bounds.X, e.Bounds.Y, 3, e.Bounds.Height);
            }

            if (e.Index < 0 || e.Index >= Items.Count) return;

            int textX = e.Bounds.X + (isEdit ? 4 : 7);
            Color? swatch = SwatchResolver?.Invoke(e.Index);
            if (swatch.HasValue)
            {
                var swRect = new Rectangle(textX, e.Bounds.Y + (e.Bounds.Height - 10) / 2, 10, 10);
                e.Graphics.SmoothingMode = SmoothingMode.AntiAlias;
                using var swBrush = new SolidBrush(swatch.Value);
                using var swPen = new Pen(IsDayTheme ? Color.FromArgb(120, 15, 23, 42) : Color.FromArgb(140, 255, 255, 255), 1f);
                if (SwatchIsCircle)
                {
                    e.Graphics.FillEllipse(swBrush, swRect);
                    e.Graphics.DrawEllipse(swPen, swRect);
                }
                else
                {
                    e.Graphics.FillRectangle(swBrush, swRect);
                    e.Graphics.DrawRectangle(swPen, swRect);
                }
                textX += 16;
            }

            string text = Items[e.Index]?.ToString() ?? "";
            Font drawFont = (!isEdit ? ItemFontResolver?.Invoke(e.Index) : null) ?? RenderFont ?? Font;
            var textRect = new Rectangle(textX, e.Bounds.Y, Math.Max(8, e.Bounds.Right - textX - 4), e.Bounds.Height);
            TextRenderer.DrawText(e.Graphics, text, drawFont, textRect, PopupTextColor,
                TextFormatFlags.VerticalCenter | TextFormatFlags.Left | TextFormatFlags.EndEllipsis | TextFormatFlags.NoPrefix | TextFormatFlags.SingleLine);
        }

        protected override void Dispose(bool disposing)
        {
            if (disposing)
            {
                _hoverTimer.Stop();
                _hoverTimer.Dispose();
            }
            base.Dispose(disposing);
        }
    }

    internal static class EmbeddedFonts
    {
        [DllImport("gdi32.dll")]
        private static extern IntPtr AddFontMemResourceEx(IntPtr pbFont, uint cbFont, IntPtr pdv, [In] ref uint pcFonts);

        private static readonly List<System.Drawing.Text.PrivateFontCollection> _collections = new();
        private static readonly List<IntPtr> _pinnedBuffers = new();
        private static readonly List<IntPtr> _gdiHandles = new();
        private static readonly Dictionary<string, FontFamily> _families = new(StringComparer.OrdinalIgnoreCase);
        private static bool _loaded = false;

        private static string ExtractFamilyKey(string resName)
        {
            string file = resName;
            int idx = file.LastIndexOf('.');
            if (idx > 0)
            {
                string withoutExt = file.Substring(0, idx);
                int dot = withoutExt.LastIndexOf('.');
                if (dot >= 0) file = withoutExt.Substring(dot + 1);
                else file = withoutExt;
            }
            int us = file.IndexOf('_');
            return us > 0 ? file.Substring(0, us) : file;
        }

        public static void EnsureLoaded()
        {
            if (_loaded) return;
            _loaded = true;
            try
            {
                var asm = Assembly.GetExecutingAssembly();
                var byFamily = new Dictionary<string, System.Drawing.Text.PrivateFontCollection>(StringComparer.OrdinalIgnoreCase);
                foreach (var resName in asm.GetManifestResourceNames())
                {
                    if (!resName.EndsWith(".ttf", StringComparison.OrdinalIgnoreCase)) continue;
                    using var stream = asm.GetManifestResourceStream(resName);
                    if (stream == null) continue;
                    using var ms = new MemoryStream();
                    stream.CopyTo(ms);
                    byte[] data = ms.ToArray();
                    if (data.Length < 100) continue;

                    IntPtr ptr = Marshal.AllocCoTaskMem(data.Length);
                    Marshal.Copy(data, 0, ptr, data.Length);
                    _pinnedBuffers.Add(ptr);

                    string key = ExtractFamilyKey(resName);
                    if (!byFamily.TryGetValue(key, out var pfc))
                    {
                        pfc = new System.Drawing.Text.PrivateFontCollection();
                        byFamily[key] = pfc;
                        _collections.Add(pfc);
                    }
                    pfc.AddMemoryFont(ptr, data.Length);

                    uint cFonts = 1;
                    IntPtr hGdi = AddFontMemResourceEx(ptr, (uint)data.Length, IntPtr.Zero, ref cFonts);
                    if (hGdi != IntPtr.Zero) _gdiHandles.Add(hGdi);
                }
                foreach (var pfc in _collections)
                {
                    foreach (var ff in pfc.Families)
                    {
                        _families[ff.Name] = ff;
                    }
                }
            }
            catch (Exception ex) { Trace.WriteLine("[StormInstaller] best-effort: " + ex.Message); }
        }

        public static FontFamily? TryGet(string name)
        {
            EnsureLoaded();
            return _families.TryGetValue(name, out var ff) ? ff : null;
        }
    }

    internal sealed record LangPack(
        string Code,
        string Endonym,
        bool Rtl,
        string Subtitle,
        string ModeTitle,
        string ModeStandard,
        string ModePortable,
        string PathTitle,
        string Browse,
        string DropHint,
        string OptionsTitle,
        string OptDesktop,
        string OptStartMenu,
        string OptFirewall,
        string OptCert,
        string OptRunAfter,
        string Cancel,
        string CloseBtn,
        string Install,
        string DoneBtn,
        string StepStop,
        string StepCert,
        string StepExtract,
        string StepIntegrate,
        string StepFirewall,
        string StepDone,
        string ErrPrefix,
        string UninstDone,
        string UninstTitle,
        string WebView2Notice,
        string PortableProgramFilesWarn,
        string CancelInProgress,
        string InstallCancelled);

    internal sealed record ThemeDef(
        string Id,
        string DisplayName,
        Color Swatch,
        Color Bg,
        Color Header,
        Color Fg,
        Color InputBg,
        bool IsLight);

    public sealed class InstallerForm : Form
    {
        private const string AppDisplayName = "STORM SWITCH BOX";
        private const string AppVersion = "11.0.0";
        private const string AppFolderName = "STORM SWITCH BOX";
        private const string ExeName = "STORM SWITCH BOX.exe";
        private const string UninstallExeName = "Uninstall STORM SWITCH BOX.exe";
        internal const string UninstallSubKey = @"Software\Microsoft\Windows\CurrentVersion\Uninstall\STORM SWITCH BOX";
        internal const string LegacyUninstallSubKey = @"Software\Microsoft\Windows\CurrentVersion\Uninstall\STORM_SWITCH_BOX";
        internal const string StormAppsSubKey = @"Software\STORM\Apps\STORM_SWITCH_BOX";

        private static readonly LangPack[] Languages = BuildLanguages();

        private Panel headerPanel = null!;
        private Panel bodyPanel = null!;
        private Panel bottomPanel = null!;
        private Label lblTitle = null!;
        private Label lblSubtitle = null!;
        private Label lblModeTitle = null!;
        private StormRadioButton rbStandard = null!;
        private StormRadioButton rbPortable = null!;
        private Label lblPathTitle = null!;
        private StormTextBox txtInstallPath = null!;
        private VolumetricButton btnBrowse = null!;
        private Label lblDropHint = null!;
        private Label lblOptionsTitle = null!;

        private StormCheckBox chkDesktop = null!;
        private StormCheckBox chkStartMenu = null!;
        private StormCheckBox chkFirewall = null!;
        private StormCheckBox chkInstallCert = null!;
        private StormCheckBox chkRunAfter = null!;

        private StormComboBox cmbLang = null!;
        private StormComboBox cmbTheme = null!;
        private StormComboBox cmbAccent = null!;
        private StormComboBox cmbFont = null!;
        private readonly Dictionary<(string Key, bool IsEmbedded, float Size, FontStyle Style), Font> _fontPool = new();
        private readonly Dictionary<int, Font> _dropdownFontCache = new();
        private Icon? _appIcon;
        private int _committedLangIndex = 1;
        private string _committedTheme = "midnight";
        private int _committedAccentIndex = 0;
        private string _committedFont = "Century Gothic";

        private StormProgressBar progressBar = null!;
        private Label lblStatus = null!;
        private Label lblPercent = null!;
        private Label lblPrismFooter = null!;
        private VolumetricButton btnCancel = null!;
        private VolumetricButton btnInstall = null!;

        private Bitmap? _headerLogoBitmap;
        private CancellationTokenSource? _installCts;
        private System.Windows.Forms.Timer? _openFadeTimer;
        private Stopwatch? _openFadeWatch;
        private bool isInstalling = false;
        private bool isCompleted = false;
        private bool isDayTheme = false;
        private bool _isRtl = false;
        private bool _langExplicitlyChosen = false;
        private bool _userChangedAppearance = false;
        private bool _webView2Missing = false;
        private Color currentAccent = Color.FromArgb(139, 92, 246);
        private LangPack currentPack = Languages[1]; // en fallback
        private string? detectedInstallLocation;

        [DllImport("shell32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
        private static extern int SetCurrentProcessExplicitAppUserModelID(string appID);

        [DllImport("dwmapi.dll", PreserveSig = true)]
        private static extern int DwmSetWindowAttribute(IntPtr hwnd, int attr, ref int attrValue, int attrSize);

        [DllImport("shell32.dll")]
        private static extern void DragAcceptFiles(IntPtr hwnd, bool fAccept);

        [DllImport("ole32.dll")]
        private static extern int RevokeDragDrop(IntPtr hwnd);

        [DllImport("shell32.dll", CharSet = CharSet.Unicode)]
        private static extern uint DragQueryFile(IntPtr hDrop, uint iFile, System.Text.StringBuilder? lpszFile, int cch);

        [DllImport("shell32.dll")]
        private static extern void DragFinish(IntPtr hDrop);

        [DllImport("user32.dll", SetLastError = true)]
        private static extern bool ChangeWindowMessageFilterEx(IntPtr hWnd, uint message, uint action, IntPtr pChangeFilterStruct);

        [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool DeleteFileW(string name);

        private const uint MSGFLT_ALLOW = 1;
        private const uint WM_DROPFILES = 0x0233;
        private const uint WM_COPYDATA = 0x004A;
        private const uint WM_COPYGLOBALDATA = 0x0049;
        private const int WS_EX_COMPOSITED = 0x02000000;
        private const int DWMWA_USE_IMMERSIVE_DARK_MODE = 20;
        private const int DWMWA_WINDOW_CORNER_PREFERENCE = 33;
        private const int DWMWA_CAPTION_COLOR = 35;
        private const int DWMWCP_ROUND = 2;

        private static LangPack[] BuildLanguages() => new[]
        {
            // Strictly invariant alphabetical order by native endonym (Law #42)
            new LangPack("de", "Deutsch", false,
                $"Installationsassistent - {AppVersion}",
                "Installationsmodus:",
                $"Standardinstallation in C:\\Program Files\\{AppFolderName}",
                "Portabler Modus (.portable und data/-Ordner, ohne Registry)",
                "Zielordner (Drag-and-Drop aus dem Explorer):",
                "Durchsuchen...",
                "Ziehen Sie einen beliebigen Ordner aus dem Windows-Explorer direkt in dieses Fenster",
                "Integrationsoptionen:",
                $"Desktop-Verknüpfung erstellen ({AppDisplayName}.lnk)",
                "Im Startmenü registrieren",
                "Windows-Firewall-Ausnahmen hinzufügen (eingehend und ausgehend)",
                "Zertifikat STORM CERTIFICATE (SIGNATURE) registrieren",
                $"{AppDisplayName} nach der Installation starten",
                "Abbrechen", "Schließen", "Installieren", "Fertig",
                "Laufende Prozesse werden beendet...",
                "Zertifikat STORM CERTIFICATE (SIGNATURE) wird registriert...",
                $"Dateien von {AppDisplayName} werden entpackt...",
                "Verknüpfungen und Windows-Registrierung werden erstellt...",
                "Windows-Firewall-Regeln werden eingerichtet...",
                $"{AppDisplayName} wurde erfolgreich installiert!",
                "Fehler: ",
                $"{AppDisplayName} wurde erfolgreich deinstalliert.",
                $"{AppDisplayName} - Deinstallation",
                "Hinweis: Microsoft Edge WebView2 Runtime nicht erkannt (für die Desktop-Oberfläche erforderlich).",
                "Der portable Modus kann nicht in Program Files installiert werden. Es wurde ein beschreibbarer Benutzerordner gewählt.",
                "Installation wird abgebrochen...",
                "Installation vom Benutzer abgebrochen."),

            new LangPack("en", "English", false,
                $"Setup wizard - {AppVersion}",
                "Installation mode:",
                $"Standard installation to C:\\Program Files\\{AppFolderName}",
                "Portable mode (creates .portable and data/ folder, zero registry writes)",
                "Destination folder (drag-and-drop from Explorer supported):",
                "Browse...",
                "Drag and drop any folder from Windows Explorer directly into this window",
                "System integration options:",
                $"Create desktop shortcut ({AppDisplayName}.lnk)",
                "Add to Windows Start menu and apps list",
                "Add Windows Firewall exceptions (inbound and outbound)",
                "Register unified certificate STORM CERTIFICATE (SIGNATURE)",
                $"Launch {AppDisplayName} after installation",
                "Cancel", "Close", "Install", "Done",
                "Stopping running processes...",
                "Registering STORM CERTIFICATE (SIGNATURE)...",
                $"Extracting {AppDisplayName} files...",
                "Creating shortcuts and Windows registration...",
                "Configuring Windows Firewall rules...",
                $"{AppDisplayName} installed successfully!",
                "Error: ",
                $"{AppDisplayName} has been uninstalled.",
                $"{AppDisplayName} - Uninstall",
                "Notice: Microsoft Edge WebView2 Runtime not detected (required for desktop UI).",
                "Portable mode cannot target Program Files. Switched to a writable user folder.",
                "Cancelling installation...",
                "Installation cancelled by user."),

            new LangPack("es", "Español", false,
                $"Asistente de instalación - {AppVersion}",
                "Modo de instalación:",
                $"Instalación estándar en C:\\Program Files\\{AppFolderName}",
                "Modo portátil (carpeta data/ y .portable, sin registro)",
                "Carpeta de destino (soporta arrastrar y soltar):",
                "Examinar...",
                "Arrastre cualquier carpeta desde el Explorador de Windows a esta ventana",
                "Opciones de integración:",
                $"Crear acceso directo en el Escritorio ({AppDisplayName}.lnk)",
                "Añadir al menú Inicio de Windows",
                "Añadir excepciones al Firewall de Windows (entrada y salida)",
                "Registrar certificado STORM CERTIFICATE (SIGNATURE)",
                $"Iniciar {AppDisplayName} al finalizar",
                "Cancelar", "Cerrar", "Instalar", "Listo",
                "Deteniendo procesos en ejecución...",
                "Registrando STORM CERTIFICATE (SIGNATURE)...",
                $"Extrayendo archivos de {AppDisplayName}...",
                "Creando accesos directos y registro en Windows...",
                "Configurando reglas del Firewall de Windows...",
                $"{AppDisplayName} se instaló correctamente.",
                "Error: ",
                $"{AppDisplayName} ha sido desinstalado.",
                $"{AppDisplayName} - Desinstalación",
                "Aviso: no se detectó Microsoft Edge WebView2 Runtime (necesario para la interfaz de escritorio).",
                "El modo portátil no puede instalarse en Program Files. Se cambió a una carpeta de usuario escribible.",
                "Cancelando la instalación...",
                "Instalación cancelada por el usuario."),

            new LangPack("fr", "Français", false,
                $"Assistant d'installation - {AppVersion}",
                "Mode d'installation :",
                $"Installation standard dans C:\\Program Files\\{AppFolderName}",
                "Mode portable (dossiers .portable et data/, sans registre)",
                "Dossier de destination (glisser-déposer pris en charge) :",
                "Parcourir...",
                "Glissez-déposez un dossier depuis l'Explorateur Windows dans cette fenêtre",
                "Options d'intégration :",
                $"Créer un raccourci sur le Bureau ({AppDisplayName}.lnk)",
                "Ajouter au menu Démarrer de Windows",
                "Ajouter les exceptions du Pare-feu Windows (entrant et sortant)",
                "Enregistrer le certificat STORM CERTIFICATE (SIGNATURE)",
                $"Lancer {AppDisplayName} après l'installation",
                "Annuler", "Fermer", "Installer", "Terminé",
                "Arrêt des processus en cours...",
                "Enregistrement de STORM CERTIFICATE (SIGNATURE)...",
                $"Extraction des fichiers de {AppDisplayName}...",
                "Création des raccourcis et inscription Windows...",
                "Configuration des règles du Pare-feu Windows...",
                $"{AppDisplayName} a été installé avec succès !",
                "Erreur : ",
                $"{AppDisplayName} a été désinstallé.",
                $"{AppDisplayName} - Désinstallation",
                "Avis : Microsoft Edge WebView2 Runtime non détecté (requis pour l'interface de bureau).",
                "Le mode portable ne peut pas cibler Program Files. Basculé vers un dossier utilisateur accessible en écriture.",
                "Annulation de l'installation...",
                "Installation annulée par l'utilisateur."),

            new LangPack("it", "Italiano", false,
                $"Procedura d'installazione - {AppVersion}",
                "Modalità d'installazione:",
                $"Installazione standard in C:\\Program Files\\{AppFolderName}",
                "Modalità portatile (.portable e cartella data/, senza registro)",
                "Cartella di destinazione (drag-and-drop supportato):",
                "Sfoglia...",
                "Trascina una cartella da Esplora file direttamente in questa finestra",
                "Opzioni di integrazione:",
                $"Crea collegamento sul Desktop ({AppDisplayName}.lnk)",
                "Aggiungi al menu Start di Windows",
                "Aggiungi eccezioni a Windows Firewall (in entrata e in uscita)",
                "Registra certificato STORM CERTIFICATE (SIGNATURE)",
                $"Avvia {AppDisplayName} dopo l'installazione",
                "Annulla", "Chiudi", "Installa", "Fatto",
                "Arresto dei processi in esecuzione...",
                "Registrazione di STORM CERTIFICATE (SIGNATURE)...",
                $"Estrazione dei file di {AppDisplayName}...",
                "Creazione dei collegamenti e registrazione in Windows...",
                "Configurazione delle regole di Windows Firewall...",
                $"{AppDisplayName} installato correttamente!",
                "Errore: ",
                $"{AppDisplayName} è stato disinstallato.",
                $"{AppDisplayName} - Disinstallazione",
                "Avviso: Microsoft Edge WebView2 Runtime non rilevato (richiesto per l'interfaccia desktop).",
                "La modalità portatile non può essere installata in Program Files. Selezionata una cartella utente scrivibile.",
                "Annullamento dell'installazione...",
                "Installazione annullata dall'utente."),

            new LangPack("pt-BR", "Português (Brasil)", false,
                $"Assistente de instalação - {AppVersion}",
                "Modo de instalação:",
                $"Instalação padrão em C:\\Program Files\\{AppFolderName}",
                "Modo portátil (.portable e pasta data/, sem registro)",
                "Pasta de destino (suporta arrastar e soltar):",
                "Procurar...",
                "Arraste qualquer pasta do Explorador do Windows para esta janela",
                "Opções de integração:",
                $"Criar atalho na Área de Trabalho ({AppDisplayName}.lnk)",
                "Adicionar ao menu Iniciar do Windows",
                "Adicionar exceções no Firewall do Windows (entrada e saída)",
                "Registrar certificado STORM CERTIFICATE (SIGNATURE)",
                $"Iniciar {AppDisplayName} após a instalação",
                "Cancelar", "Fechar", "Instalar", "Concluído",
                "Encerrando processos em execução...",
                "Registrando STORM CERTIFICATE (SIGNATURE)...",
                $"Extraindo arquivos de {AppDisplayName}...",
                "Criando atalhos e registro no Windows...",
                "Configurando regras do Firewall do Windows...",
                $"{AppDisplayName} instalado com sucesso!",
                "Erro: ",
                $"{AppDisplayName} foi desinstalado.",
                $"{AppDisplayName} - Desinstalação",
                "Aviso: Microsoft Edge WebView2 Runtime não detectado (necessário para a interface desktop).",
                "O modo portátil não pode ser instalado em Program Files. Alterado para uma pasta gravável do usuário.",
                "Cancelando a instalação...",
                "Instalação cancelada pelo usuário."),

            new LangPack("vi", "Tiếng Việt", false,
                $"Trình cài đặt - {AppVersion}",
                "Chế độ cài đặt:",
                $"Cài đặt chuẩn vào C:\\Program Files\\{AppFolderName}",
                "Chế độ di động (.portable và thư mục data/, không ghi registry)",
                "Thư mục đích (hỗ trợ kéo và thả):",
                "Duyệt...",
                "Kéo và thả bất kỳ thư mục nào từ Windows Explorer vào cửa sổ này",
                "Tùy chọn tích hợp:",
                $"Tạo lối tắt trên Màn hình nền ({AppDisplayName}.lnk)",
                "Thêm vào menu Start của Windows",
                "Thêm ngoại lệ Tường lửa Windows (vào và ra)",
                "Đăng ký chứng chỉ STORM CERTIFICATE (SIGNATURE)",
                $"Mở {AppDisplayName} sau khi cài đặt",
                "Hủy", "Đóng", "Cài đặt", "Hoàn tất",
                "Đang dừng các tiến trình đang chạy...",
                "Đang đăng ký STORM CERTIFICATE (SIGNATURE)...",
                $"Đang giải nén tệp {AppDisplayName}...",
                "Đang tạo lối tắt và đăng ký Windows...",
                "Đang cấu hình quy tắc Tường lửa Windows...",
                $"Đã cài đặt {AppDisplayName} thành công!",
                "Lỗi: ",
                $"Đã gỡ cài đặt {AppDisplayName}.",
                $"{AppDisplayName} - Gỡ cài đặt",
                "Lưu ý: không tìm thấy Microsoft Edge WebView2 Runtime (cần thiết cho giao diện máy tính).",
                "Chế độ di động không thể cài vào Program Files. Đã chuyển sang thư mục người dùng có thể ghi.",
                "Đang hủy cài đặt...",
                "Người dùng đã hủy cài đặt."),

            new LangPack("be", "Беларуская", false,
                $"Майстар усталёўкі - {AppVersion}",
                "Рэжым усталёўкі:",
                $"Стандартная ўсталёўка ў C:\\Program Files\\{AppFolderName}",
                "Партатыўны рэжым (папка data/ і .portable, без рэестра)",
                "Папка прызначэння (падтрымліваецца Drag-and-Drop):",
                "Агляд...",
                "Перацягніце любую папку з Правадніка Windows прама ў гэтае акно",
                "Параметры інтэграцыі:",
                $"Стварыць ярлык на Працоўным стале ({AppDisplayName}.lnk)",
                "Дадаць у меню Пуск Windows",
                "Дадаць выключэнні Брандмаўэра Windows (уваходныя і выходныя)",
                "Зарэгістраваць сертыфікат STORM CERTIFICATE (SIGNATURE)",
                $"Запусціць {AppDisplayName} пасля ўсталёўкі",
                "Адмена", "Закрыць", "Усталяваць", "Гатова",
                "Спыненне запушчаных працэсаў...",
                "Рэгістрацыя сертыфіката STORM CERTIFICATE (SIGNATURE)...",
                $"Распакоўка файлаў {AppDisplayName}...",
                "Стварэнне ярлыкоў і рэгістрацыя ў Windows...",
                "Налада правілаў Брандмаўэра Windows...",
                $"{AppDisplayName} паспяхова ўсталяваны!",
                "Памылка: ",
                $"{AppDisplayName} выдалены.",
                $"{AppDisplayName} - Выдаленне",
                "Увага: Microsoft Edge WebView2 Runtime не знойдзены (патрабуецца для інтэрфейсу).",
                "Партатыўны рэжым нельга ўсталяваць у Program Files. Абрана даступная для запісу папка карыстальніка.",
                "Адмена ўсталёўкі...",
                "Усталёўка адменена карыстальнікам."),

            new LangPack("ru", "Русский", false,
                $"Мастер установки - {AppVersion}",
                "Режим установки:",
                $"Стандартная установка в C:\\Program Files\\{AppFolderName}",
                "Портативный режим (папка data/ и .portable, без реестра)",
                "Папка назначения (поддерживается Drag-and-Drop из Проводника):",
                "Обзор...",
                "Перетащите любую папку из Проводника Windows прямо в это окно",
                "Параметры интеграции:",
                $"Создать ярлык на Рабочем столе ({AppDisplayName}.lnk)",
                "Добавить в меню Пуск и список приложений Windows",
                "Добавить в исключения Брандмауэра Windows (входящие и исходящие)",
                "Зарегистрировать единый сертификат STORM CERTIFICATE (SIGNATURE)",
                $"Запустить {AppDisplayName} сразу после завершения установки",
                "Отмена", "Закрыть", "Установить", "Готово",
                "Остановка запущенных процессов...",
                "Регистрация сертификата STORM CERTIFICATE (SIGNATURE)...",
                $"Распаковка файлов {AppDisplayName}...",
                "Создание ярлыков и регистрация в Windows...",
                "Настройка правил Брандмауэра Windows...",
                $"{AppDisplayName} успешно установлен!",
                "Ошибка: ",
                $"{AppDisplayName} успешно удален.",
                $"{AppDisplayName} - Удаление",
                "Примечание: среда Microsoft Edge WebView2 Runtime не обнаружена (требуется для интерфейса).",
                "Портативный режим нельзя установить в Program Files. Выбрана доступная для записи папка пользователя.",
                "Отмена установки...",
                "Установка отменена пользователем."),

            new LangPack("uk", "Українська", false,
                $"Майстер встановлення - {AppVersion}",
                "Режим встановлення:",
                $"Стандартне встановлення в C:\\Program Files\\{AppFolderName}",
                "Портативний режим (папка data/ і .portable, без реєстру)",
                "Папка призначення (підтримується Drag-and-Drop):",
                "Огляд...",
                "Перетягніть будь-яку папку з Провідника Windows прямо в це вікно",
                "Параметри інтеграції:",
                $"Створити ярлик на Робочому столі ({AppDisplayName}.lnk)",
                "Додати в меню Пуск Windows",
                "Додати виключення Брандмауера Windows (вхідні та вихідні)",
                "Зареєструвати сертифікат STORM CERTIFICATE (SIGNATURE)",
                $"Запустити {AppDisplayName} після встановлення",
                "Скасувати", "Закрити", "Встановити", "Готово",
                "Зупинка запущених процесів...",
                "Реєстрація сертифіката STORM CERTIFICATE (SIGNATURE)...",
                $"Розпакування файлів {AppDisplayName}...",
                "Створення ярликів та реєстрація в Windows...",
                "Налаштування правил Брандмауера Windows...",
                $"{AppDisplayName} успішно встановлено!",
                "Помилка: ",
                $"{AppDisplayName} успішно видалено.",
                $"{AppDisplayName} - Видалення",
                "Примітка: Microsoft Edge WebView2 Runtime не виявлено (потрібно для інтерфейсу).",
                "Портативний режим не можна встановити в Program Files. Обрано доступну для запису папку користувача.",
                "Скасування встановлення...",
                "Встановлення скасовано користувачем."),

            new LangPack("ur", "اردو", true,
                $"سیٹ اپ وزرڈ - {AppVersion}",
                "تنصیب کا طریقہ:",
                $"معیاری تنصیب: C:\\Program Files\\{AppFolderName}",
                "پورٹ ایبل موڈ (.portable اور data/ فولڈر، رجسٹری کے بغیر)",
                "منزل فولڈر (ڈریگ اینڈ ڈراپ معاون):",
                "براؤز...",
                "ونڈوز ایکسپلورر سے کوئی بھی فولڈر براہ راست اس ونڈو میں کھینچ کر چھوڑیں",
                "انضمام کے اختیارات:",
                $"ڈیسک ٹاپ شارٹ کٹ بنائیں ({AppDisplayName}.lnk)",
                "ونڈوز اسٹارٹ مینو میں شامل کریں",
                "ونڈوز فائر وال استثناء شامل کریں (اندرونی اور بیرونی)",
                "سرٹیفکیٹ STORM CERTIFICATE (SIGNATURE) رجسٹر کریں",
                $"تنصیب کے بعد {AppDisplayName} چلائیں",
                "منسوخ", "بند کریں", "انسٹال کریں", "مکمل",
                "چلنے والے عمل روکے جا رہے ہیں...",
                "STORM CERTIFICATE (SIGNATURE) رجسٹر کیا جا رہا ہے...",
                $"{AppDisplayName} کی فائلیں نکالی جا رہی ہیں...",
                "شارٹ کٹس اور ونڈوز اندراج بنایا جا رہا ہے...",
                "ونڈوز فائر وال اصول ترتیب دیے جا رہے ہیں...",
                $"{AppDisplayName} کامیابی سے انسٹال ہو گیا!",
                "خرابی: ",
                $"{AppDisplayName} کو کامیابی سے ہٹا دیا گیا۔",
                $"{AppDisplayName} - ان انسٹال",
                "نوٹ: Microsoft Edge WebView2 Runtime نہیں ملا (ڈیسک ٹاپ انٹرفیس کے لیے درکار ہے)۔",
                "پورٹ ایبل موڈ کو Program Files میں انسٹال نہیں کیا جا سکتا۔ قابل تحریر صارف فولڈر منتخب کیا گیا ہے۔",
                "تنصیب منسوخ کی جا رہی ہے...",
                "صارف کی جانب سے تنصیب منسوخ کر دی گئی۔"),

            new LangPack("ar", "العربية", true,
                $"معالج التثبيت - {AppVersion}",
                "وضع التثبيت:",
                $"تثبيت قياسي في C:\\Program Files\\{AppFolderName}",
                "الوضع المحمول (.portable ومجلد data/ بدون السجل)",
                "مجلد الوجهة (يدعم السحب والإفلات):",
                "استعراض...",
                "اسحب أي مجلد من مستكشف Windows وأفلته داخل هذه النافذة",
                "خيارات التكامل:",
                $"إنشاء اختصار على سطح المكتب ({AppDisplayName}.lnk)",
                "إضافة إلى قائمة ابدأ في Windows",
                "إضافة استثناءات جدار حماية Windows (الوارد والصادر)",
                "تسجيل شهادة STORM CERTIFICATE (SIGNATURE)",
                $"تشغيل {AppDisplayName} بعد التثبيت",
                "إلغاء", "إغلاق", "تثبيت", "تم",
                "جارٍ إيقاف العمليات قيد التشغيل...",
                "جارٍ تسجيل STORM CERTIFICATE (SIGNATURE)...",
                $"جارٍ استخراج ملفات {AppDisplayName}...",
                "جارٍ إنشاء الاختصارات والتسجيل في Windows...",
                "جارٍ إعداد قواعد جدار حماية Windows...",
                $"تم تثبيت {AppDisplayName} بنجاح!",
                "خطأ: ",
                $"تمت إزالة تثبيت {AppDisplayName}.",
                $"{AppDisplayName} - إزالة التثبيت",
                "ملاحظة: لم يتم اكتشاف Microsoft Edge WebView2 Runtime (مطلوب لواجهة سطح المكتب).",
                "لا يمكن تثبيت الوضع المحمول داخل Program Files. تم التبديل إلى مجلد مستخدم قابل للكتابة.",
                "جارٍ إلغاء التثبيت...",
                "تم إلغاء التثبيت من قبل المستخدم."),

            new LangPack("hi", "हिन्दी", false,
                $"सेटअप विज़ार्ड - {AppVersion}",
                "इंस्टॉलेशन मोड:",
                $"मानक इंस्टॉलेशन (C:\\Program Files\\{AppFolderName})",
                "पोर्टेबल मोड (.portable और data/ फ़ोल्डर, बिना रजिस्ट्री)",
                "गंतव्य फ़ोल्डर (ड्रैग-एंड-ड्रॉप समर्थित):",
                "ब्राउज़...",
                "किसी भी फ़ोल्डर को सीधे इस विंडो में ड्रैग और ड्रॉप करें",
                "एकीकरण विकल्प:",
                $"डेस्कटॉप शॉर्टकट बनाएँ ({AppDisplayName}.lnk)",
                "Windows स्टार्ट मेनू में जोड़ें",
                "Windows फ़ायरवॉल अपवाद जोड़ें (इनबाउंड और आउटबाउंड)",
                "प्रमाणपत्र STORM CERTIFICATE (SIGNATURE) पंजीकृत करें",
                $"इंस्टॉलेशन के बाद {AppDisplayName} चलाएँ",
                "रद्द करें", "बंद करें", "इंस्टॉल करें", "पूर्ण",
                "चल रही प्रक्रियाएँ रोकी जा रही हैं...",
                "STORM CERTIFICATE (SIGNATURE) पंजीकृत हो रहा है...",
                $"{AppDisplayName} की फ़ाइलें निकाली जा रही हैं...",
                "शॉर्टकट और Windows पंजीकरण बनाया जा रहा है...",
                "Windows फ़ायरवॉल नियम सेट हो रहे हैं...",
                $"{AppDisplayName} सफलतापूर्वक इंस्टॉल हो गया!",
                "त्रुटि: ",
                $"{AppDisplayName} को सफलतापूर्वक हटा दिया गया।",
                $"{AppDisplayName} - अनइंस्टॉल",
                "सूचना: Microsoft Edge WebView2 Runtime नहीं मिला (डेस्कटॉप UI के लिए आवश्यक)।",
                "पोर्टेबल मोड को Program Files में इंस्टॉल नहीं किया जा सकता। लिखने योग्य उपयोगकर्ता फ़ोल्डर चुना गया है।",
                "इंस्टॉलेशन रद्द किया जा रहा है...",
                "उपयोगकर्ता द्वारा इंस्टॉलेशन रद्द किया गया।"),

            new LangPack("bn", "বাংলা", false,
                $"সেটআপ উইজার্ড - {AppVersion}",
                "ইনস্টলেশন মোড:",
                $"স্ট্যান্ডার্ড ইনস্টলেশন (C:\\Program Files\\{AppFolderName})",
                "পোর্টেবল মোড (.portable ও data/ ফোল্ডার, রেজিস্ট্রি ছাড়া)",
                "গন্তব্য ফোল্ডার (ড্র্যাগ-অ্যান্ড-ড্রপ সমর্থিত):",
                "ব্রাউজ...",
                "Windows এক্সপ্লোরার থেকে যেকোনো ফোল্ডার এই উইন্ডোতে টেনে আনুন",
                "ইন্টিগ্রেশন বিকল্প:",
                $"ডেস্কটপ শর্টকাট তৈরি করুন ({AppDisplayName}.lnk)",
                "Windows স্টার্ট মেনুতে যোগ করুন",
                "Windows ফায়ারওয়াল ব্যতিক্রম যোগ করুন (ইনবাউন্ড এবং আউটবাউন্ড)",
                "STORM CERTIFICATE (SIGNATURE) সার্টিফিকেট নিবন্ধন করুন",
                $"ইনস্টল শেষে {AppDisplayName} চালু করুন",
                "বাতিল", "বন্ধ করুন", "ইনস্টল করুন", "সম্পন্ন",
                "চলমান প্রসেস বন্ধ করা হচ্ছে...",
                "STORM CERTIFICATE (SIGNATURE) নিবন্ধন করা হচ্ছে...",
                $"{AppDisplayName} ফাইল এক্সট্রাক্ট করা হচ্ছে...",
                "শর্টকাট ও Windows নিবন্ধন তৈরি করা হচ্ছে...",
                "Windows ফায়ারওয়াল নিয়ম কনফিগার করা হচ্ছে...",
                $"{AppDisplayName} সফলভাবে ইনস্টল হয়েছে!",
                "ত্রুটি: ",
                $"{AppDisplayName} সফলভাবে আনইনস্টল হয়েছে।",
                $"{AppDisplayName} - আনইনস্টল",
                "বিজ্ঞপ্তি: Microsoft Edge WebView2 Runtime শনাক্ত হয়নি (ডেস্কটপ UI-এর জন্য প্রয়োজন)।",
                "পোর্টেবল মোড Program Files-এ ইনস্টল করা যাবে না। লেখার যোগ্য ব্যবহারকারীর ফোল্ডারে পরিবর্তন করা হয়েছে।",
                "ইনস্টলেশন বাতিল করা হচ্ছে...",
                "ব্যবহারকারীর দ্বারা ইনস্টলেশন বাতিল হয়েছে।"),

            new LangPack("ja", "日本語", false,
                $"セットアップウィザード - {AppVersion}",
                "インストールモード:",
                $"標準インストール (C:\\Program Files\\{AppFolderName})",
                "ポータブルモード (.portable と data/ を作成、レジストリ不使用)",
                "インストール先フォルダ (ドラッグとドロップ対応):",
                "参照...",
                "Windows エクスプローラーからフォルダをこのウィンドウにドロップできます",
                "統合オプション:",
                $"デスクトップにショートカットを作成 ({AppDisplayName}.lnk)",
                "Windows スタートメニューに追加",
                "Windows ファイアウォール例外を追加 (受信と送信)",
                "証明書 STORM CERTIFICATE (SIGNATURE) を登録",
                $"完了後に {AppDisplayName} を起動",
                "キャンセル", "閉じる", "インストール", "完了",
                "実行中のプロセスを終了しています...",
                "STORM CERTIFICATE (SIGNATURE) を登録しています...",
                $"{AppDisplayName} のファイルを展開しています...",
                "ショートカットと Windows 登録を作成しています...",
                "Windows ファイアウォール規則を設定しています...",
                $"{AppDisplayName} のインストールが完了しました！",
                "エラー: ",
                $"{AppDisplayName} をアンインストールしました。",
                $"{AppDisplayName} - アンインストール",
                "注意: Microsoft Edge WebView2 Runtime が見つかりません (デスクトップ UI に必要です)。",
                "ポータブルモードは Program Files にインストールできません。書き込み可能なユーザーフォルダに変更しました。",
                "インストールをキャンセルしています...",
                "インストールがユーザーによってキャンセルされました。"),

            new LangPack("zh", "简体中文", false,
                $"安装向导 - {AppVersion}",
                "安装模式：",
                $"标准安装至 C:\\Program Files\\{AppFolderName}",
                "便携模式 (.portable 与 data/ 目录，不写注册表)",
                "目标文件夹（支持拖放）：",
                "浏览...",
                "可将任意文件夹从 Windows 资源管理器直接拖入此窗口",
                "系统集成选项：",
                $"创建桌面快捷方式 ({AppDisplayName}.lnk)",
                "添加到 Windows 开始菜单",
                "添加 Windows 防火墙例外规则 (入站和出站)",
                "注册统一证书 STORM CERTIFICATE (SIGNATURE)",
                $"安装完成后启动 {AppDisplayName}",
                "取消", "关闭", "安装", "完成",
                "正在停止运行中的进程...",
                "正在注册 STORM CERTIFICATE (SIGNATURE)...",
                $"正在解压 {AppDisplayName} 文件...",
                "正在创建快捷方式与 Windows 注册项...",
                "正在配置 Windows 防火墙规则...",
                $"{AppDisplayName} 安装成功！",
                "错误: ",
                $"{AppDisplayName} 已卸载。",
                $"{AppDisplayName} - 卸载",
                "提示：未检测到 Microsoft Edge WebView2 Runtime（桌面界面需要此运行库）。",
                "便携模式不能安装到 Program Files 目录，已自动切换到可写的用户目录。",
                "正在取消安装...",
                "安装已被用户取消。")
        };

        protected override CreateParams CreateParams
        {
            get
            {
                CreateParams cp = base.CreateParams;
                cp.ExStyle |= WS_EX_COMPOSITED;
                return cp;
            }
        }

        public InstallerForm()
        {
            try { SetCurrentProcessExplicitAppUserModelID("STORM.SWITCH.BOX.INSTALLER"); } catch (Exception ex) { Trace.WriteLine("[StormInstaller] best-effort: " + ex.Message); }
            this.DoubleBuffered = true;
            this.SetStyle(ControlStyles.AllPaintingInWmPaint | ControlStyles.OptimizedDoubleBuffer | ControlStyles.UserPaint, true);
            this.Opacity = 0.0;
            this.SuspendLayout();
            try
            {
                detectedInstallLocation = DetectExistingInstall();
                LoadEmbeddedAssets();
                InitializeComponent();
                DetectAndApplyDefaultLanguage();
                ApplyFont("Century Gothic", isPreview: false);
                ApplyTheme("midnight", isPreview: false);
                ApplyAccent(0, isPreview: false);
                LoadEcosystemProfile();
                CheckWebView2Preflight();
            }
            finally
            {
                this.ResumeLayout(false);
                this.PerformLayout();
            }
        }

        private static readonly string[] AccentHexes =
        {
            "#8b5cf6", "#06b6d4", "#3b82f6", "#6366f1", "#14b8a6", "#10b981",
            "#84cc16", "#f59e0b", "#f97316", "#ef4444", "#f43f5e", "#ec4899", "#e2e8f0"
        };

        private static readonly string[] AccentKeys =
        {
            "violet", "cyan", "blue", "indigo", "teal", "emerald",
            "lime", "amber", "orange", "crimson", "rose", "pink", "platinum"
        };

        internal static (Color Top, Color Bot) ResolvePrimaryButtonGradient(Color accent)
        {
            int argb = accent.ToArgb();
            if (argb == Color.FromArgb(139, 92, 246).ToArgb()) return (Color.FromArgb(124, 58, 237), Color.FromArgb(109, 40, 217));
            if (argb == Color.FromArgb(6, 182, 212).ToArgb()) return (Color.FromArgb(14, 116, 144), Color.FromArgb(21, 94, 117));
            if (argb == Color.FromArgb(59, 130, 246).ToArgb()) return (Color.FromArgb(37, 99, 235), Color.FromArgb(29, 78, 216));
            if (argb == Color.FromArgb(99, 102, 241).ToArgb()) return (Color.FromArgb(79, 70, 229), Color.FromArgb(67, 56, 202));
            if (argb == Color.FromArgb(20, 184, 166).ToArgb()) return (Color.FromArgb(15, 118, 110), Color.FromArgb(17, 94, 89));
            if (argb == Color.FromArgb(16, 185, 129).ToArgb()) return (Color.FromArgb(4, 120, 87), Color.FromArgb(6, 95, 70));
            if (argb == Color.FromArgb(132, 204, 22).ToArgb()) return (Color.FromArgb(77, 124, 15), Color.FromArgb(63, 98, 18));
            if (argb == Color.FromArgb(245, 158, 11).ToArgb()) return (Color.FromArgb(180, 83, 9), Color.FromArgb(146, 64, 14));
            if (argb == Color.FromArgb(249, 115, 22).ToArgb()) return (Color.FromArgb(194, 65, 12), Color.FromArgb(154, 52, 18));
            if (argb == Color.FromArgb(239, 68, 68).ToArgb()) return (Color.FromArgb(220, 38, 38), Color.FromArgb(185, 28, 28));
            if (argb == Color.FromArgb(244, 63, 94).ToArgb()) return (Color.FromArgb(225, 29, 72), Color.FromArgb(190, 18, 60));
            if (argb == Color.FromArgb(236, 72, 153).ToArgb()) return (Color.FromArgb(219, 39, 119), Color.FromArgb(190, 24, 93));
            if (argb == Color.FromArgb(226, 232, 240).ToArgb()) return (Color.FromArgb(71, 85, 105), Color.FromArgb(51, 65, 85));
            return (
                Color.FromArgb(Math.Max(0, (int)(accent.R * 0.65)), Math.Max(0, (int)(accent.G * 0.65)), Math.Max(0, (int)(accent.B * 0.65))),
                Color.FromArgb(Math.Max(0, (int)(accent.R * 0.50)), Math.Max(0, (int)(accent.G * 0.50)), Math.Max(0, (int)(accent.B * 0.50)))
            );
        }

        private static readonly Color[] AccentPalette =
        {
            Color.FromArgb(139, 92, 246), Color.FromArgb(6, 182, 212), Color.FromArgb(59, 130, 246),
            Color.FromArgb(99, 102, 241), Color.FromArgb(20, 184, 166), Color.FromArgb(16, 185, 129),
            Color.FromArgb(132, 204, 22), Color.FromArgb(245, 158, 11), Color.FromArgb(249, 115, 22),
            Color.FromArgb(239, 68, 68), Color.FromArgb(244, 63, 94), Color.FromArgb(236, 72, 153),
            Color.FromArgb(226, 232, 240)
        };

        // 13 canonical STORM PRISM (5.0.0) themes (STORM MIDNIGHT default per DEF-038; exact light/dark polarity)
        private static readonly ThemeDef[] CanonicalThemes =
        {
            new("day", "STORM DAY", Color.FromArgb(248, 250, 253), Color.FromArgb(248, 250, 253), Color.FromArgb(237, 242, 248), Color.FromArgb(0, 0, 0), Color.White, true),
            new("night", "STORM NIGHT", Color.FromArgb(6, 7, 10), Color.FromArgb(6, 7, 10), Color.FromArgb(13, 16, 22), Color.White, Color.FromArgb(18, 22, 31), false),
            new("midnight", "STORM MIDNIGHT", Color.FromArgb(10, 9, 28), Color.FromArgb(10, 9, 28), Color.FromArgb(18, 16, 48), Color.White, Color.FromArgb(24, 22, 62), false),
            new("dream", "STORM DREAM", Color.FromArgb(228, 210, 252), Color.FromArgb(228, 210, 252), Color.FromArgb(214, 188, 249), Color.FromArgb(0, 0, 0), Color.FromArgb(247, 238, 255), true),
            new("elements", "STORM ELEMENTS", Color.FromArgb(239, 237, 228), Color.FromArgb(239, 237, 228), Color.FromArgb(228, 225, 213), Color.FromArgb(0, 0, 0), Color.FromArgb(252, 251, 247), true),
            new("gothic", "STORM GOTHIC", Color.FromArgb(16, 11, 20), Color.FromArgb(16, 11, 20), Color.FromArgb(26, 18, 33), Color.White, Color.FromArgb(33, 23, 43), false),
            new("energy", "STORM ENERGY", Color.FromArgb(9, 18, 30), Color.FromArgb(9, 18, 30), Color.FromArgb(16, 30, 48), Color.White, Color.FromArgb(21, 39, 62), false),
            new("blade", "STORM BLADE", Color.FromArgb(15, 18, 22), Color.FromArgb(15, 18, 22), Color.FromArgb(24, 28, 34), Color.White, Color.FromArgb(31, 37, 45), false),
            new("electro", "STORM ELECTRO", Color.FromArgb(6, 21, 34), Color.FromArgb(6, 21, 34), Color.FromArgb(11, 34, 54), Color.White, Color.FromArgb(16, 45, 71), false),
            new("fantasy", "STORM FANTASY", Color.FromArgb(19, 14, 36), Color.FromArgb(19, 14, 36), Color.FromArgb(29, 22, 54), Color.White, Color.FromArgb(37, 28, 69), false),
            new("cyberpunk_2077", "STORM CYBERPUNK 2077", Color.FromArgb(8, 7, 12), Color.FromArgb(8, 7, 12), Color.FromArgb(20, 8, 14), Color.White, Color.FromArgb(29, 12, 20), false),
            new("warhammer_40k", "STORM WARHAMMER 40K", Color.FromArgb(11, 9, 8), Color.FromArgb(11, 9, 8), Color.FromArgb(22, 16, 14), Color.White, Color.FromArgb(31, 22, 19), false),
            new("city", "STORM CITY", Color.FromArgb(185, 195, 209), Color.FromArgb(185, 195, 209), Color.FromArgb(168, 180, 197), Color.FromArgb(0, 0, 0), Color.FromArgb(211, 220, 231), true)
        };

        private static int TryResolveThemeIndex(string? raw)
        {
            if (string.IsNullOrWhiteSpace(raw)) return -1;
            string low = raw.Trim().ToLowerInvariant();
            string mapped = low switch
            {
                "t01" or "storm day" or "day" or "light" => "day",
                "t02" or "storm night" or "night" or "oled" or "storm dark" or "dark" => "night",
                "t03" or "storm midnight" or "midnight" => "midnight",
                "t04" or "storm dream" or "dream" => "dream",
                "t05" or "storm elements" or "elements" or "storm elemental" or "elemental" => "elements",
                "t06" or "storm gothic" or "gothic" => "gothic",
                "t07" or "storm energy" or "energy" or "storm" or "storm aurora" or "aurora" => "energy",
                "t08" or "storm blade" or "blade" => "blade",
                "t09" or "storm electro" or "electro" => "electro",
                "t10" or "storm fantasy" or "fantasy" => "fantasy",
                "t11" or "storm cyberpunk 2077" or "storm cyberpunk" or "cyberpunk_2077" or "cyberpunk 2077" or "cyberpunk" => "cyberpunk_2077",
                "t12" or "storm warhammer 40k" or "storm warhammer" or "warhammer_40k" or "warhammer 40k" or "warhammer" => "warhammer_40k",
                "t13" or "storm city" or "city" => "city",
                _ => ""
            };
            if (string.IsNullOrEmpty(mapped)) return -1;
            return Array.FindIndex(CanonicalThemes, t => t.Id.Equals(mapped, StringComparison.OrdinalIgnoreCase));
        }

        private static readonly string[] CanonicalFonts =
        {
            "Century Gothic", "Inter Variable", "Plus Jakarta Sans", "Geist Sans", "Manrope",
            "Outfit", "Montserrat", "Rubik", "Orbitron", "JetBrains Mono", "Fira Code"
        };

        private static readonly HashSet<string> InstalledFontNames = BuildInstalledFontSet();

        private static HashSet<string> BuildInstalledFontSet()
        {
            var set = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
            try
            {
                using var col = new System.Drawing.Text.InstalledFontCollection();
                foreach (var fam in col.Families) set.Add(fam.Name);
            }
            catch (Exception ex) { Trace.WriteLine("[StormInstaller] best-effort: " + ex.Message); }
            return set;
        }

        private static string ResolveSystemFont(params string[] candidates)
        {
            foreach (var name in candidates)
            {
                if (InstalledFontNames.Contains(name)) return name;
            }
            return "Segoe UI";
        }

        private static (FontFamily? EmbeddedFamily, string SystemName) ResolveFontSpec(string fontLabel)
        {
            return fontLabel switch
            {
                "Century Gothic" => (null, ResolveSystemFont("Century Gothic", "Trebuchet MS")),
                "Inter Variable" => (EmbeddedFonts.TryGet("Inter"), ResolveSystemFont("Inter", "Segoe UI")),
                "Plus Jakarta Sans" => (null, ResolveSystemFont("Bahnschrift", "Trebuchet MS", "Segoe UI")),
                "Geist Sans" => (EmbeddedFonts.TryGet("Geist"), ResolveSystemFont("Geist", "Calibri", "Segoe UI")),
                "Manrope" => (EmbeddedFonts.TryGet("Manrope"), ResolveSystemFont("Manrope", "Corbel", "Segoe UI")),
                "Outfit" => (null, ResolveSystemFont("Candara", "Georgia", "Segoe UI")),
                "Montserrat" => (EmbeddedFonts.TryGet("Montserrat"), ResolveSystemFont("Montserrat", "Trebuchet MS", "Segoe UI")),
                "Rubik" => (EmbeddedFonts.TryGet("Rubik"), ResolveSystemFont("Rubik", "Verdana", "Segoe UI")),
                "Orbitron" => (null, ResolveSystemFont("Orbitron", "Franklin Gothic Medium", "Segoe UI")),
                "JetBrains Mono" => (EmbeddedFonts.TryGet("JetBrains Mono"), ResolveSystemFont("JetBrains Mono", "Consolas", "Courier New")),
                "Fira Code" => (null, ResolveSystemFont("Fira Code", "Cascadia Code", "Consolas", "Courier New")),
                _ => (null, ResolveSystemFont("Century Gothic", "Segoe UI"))
            };
        }

        private Font? GetDropdownItemFont(int index)
        {
            if (index < 0 || index >= CanonicalFonts.Length) return null;
            if (_dropdownFontCache.TryGetValue(index, out var cached)) return cached;
            try
            {
                var spec = ResolveFontSpec(CanonicalFonts[index]);
                Font f;
                if (spec.EmbeddedFamily != null)
                {
                    f = new Font(spec.EmbeddedFamily, 8.8f, FontStyle.Regular);
                }
                else
                {
                    using var ff = new FontFamily(spec.SystemName);
                    f = new Font(ff, 8.8f, FontStyle.Regular);
                }
                _dropdownFontCache[index] = f;
                return f;
            }
            catch { return null; }
        }

        private static string ResolveFontFamilyName(string fontLabel)
        {
            var spec = ResolveFontSpec(fontLabel);
            return spec.EmbeddedFamily?.Name ?? spec.SystemName;
        }

        private static FontStyle ResolveAvailableStyle(FontFamily ff, FontStyle requested)
        {
            if (ff.IsStyleAvailable(requested)) return requested;
            if (ff.IsStyleAvailable(FontStyle.Regular)) return FontStyle.Regular;
            if (ff.IsStyleAvailable(FontStyle.Bold)) return FontStyle.Bold;
            if (ff.IsStyleAvailable(FontStyle.Italic)) return FontStyle.Italic;
            return FontStyle.Regular;
        }

        private Font GetOrCreateFont((FontFamily? EmbeddedFamily, string SystemName) spec, float size, FontStyle style = FontStyle.Regular)
        {
            try
            {
                if (spec.EmbeddedFamily != null)
                {
                    FontStyle actual = ResolveAvailableStyle(spec.EmbeddedFamily, style);
                    var key = (spec.EmbeddedFamily.Name, true, size, actual);
                    if (_fontPool.TryGetValue(key, out var existing)) return existing;
                    var created = new Font(spec.EmbeddedFamily, size, actual);
                    _fontPool[key] = created;
                    return created;
                }
                else
                {
                    using var ff = new FontFamily(spec.SystemName);
                    FontStyle actual = ResolveAvailableStyle(ff, style);
                    var key = (ff.Name, false, size, actual);
                    if (_fontPool.TryGetValue(key, out var existing)) return existing;
                    var created = new Font(ff, size, actual);
                    _fontPool[key] = created;
                    return created;
                }
            }
            catch (Exception ex)
            {
                Trace.WriteLine("[StormInstaller] font fallback: " + ex.Message);
                var fallbackKey = ("Segoe UI", false, size, FontStyle.Regular);
                if (_fontPool.TryGetValue(fallbackKey, out var existingFallback)) return existingFallback;
                var createdFallback = new Font("Segoe UI", size, FontStyle.Regular);
                _fontPool[fallbackKey] = createdFallback;
                return createdFallback;
            }
        }

        protected override void Dispose(bool disposing)
        {
            if (disposing)
            {
                if (_openFadeTimer != null)
                {
                    _openFadeTimer.Stop();
                    _openFadeTimer.Dispose();
                    _openFadeTimer = null;
                }
                _openFadeWatch = null;
                if (_appIcon != null)
                {
                    try { this.Icon = null; }
                    catch (Exception ex) { Trace.WriteLine("[StormInstaller] icon detach: " + ex.Message); }
                }
            }
            // DEF-048: base.Dispose(disposing) MUST run BEFORE disposing pooled fonts/bitmaps/icons
            base.Dispose(disposing);
            if (disposing)
            {
                foreach (var f in _fontPool.Values) f.Dispose();
                _fontPool.Clear();
                foreach (var f in _dropdownFontCache.Values) f.Dispose();
                _dropdownFontCache.Clear();
                _headerLogoBitmap?.Dispose();
                _headerLogoBitmap = null;
                if (_appIcon != null)
                {
                    _appIcon.Dispose();
                    _appIcon = null;
                }
            }
        }

        internal static string MapCultureToLanguageCode(CultureInfo? ui)
        {
            if (ui == null || string.IsNullOrWhiteSpace(ui.Name))
            {
                ui = CultureInfo.InstalledUICulture;
            }
            string name = ui?.Name ?? "";
            if (name.StartsWith("pt", StringComparison.OrdinalIgnoreCase)) return "pt-BR";
            if (name.StartsWith("zh", StringComparison.OrdinalIgnoreCase)) return "zh";
            string two = (ui?.TwoLetterISOLanguageName ?? "").ToLowerInvariant();
            foreach (var lp in Languages)
            {
                if (lp.Code.Equals(two, StringComparison.OrdinalIgnoreCase)) return lp.Code;
            }
            return "en";
        }

        internal static string DetectOsLanguageCode()
            => MapCultureToLanguageCode(CultureInfo.CurrentUICulture);

        internal static LangPack FindPack(string code)
        {
            foreach (var lp in Languages)
            {
                if (lp.Code.Equals(code, StringComparison.OrdinalIgnoreCase)) return lp;
            }
            return Languages[1]; // en
        }

        internal static string? DetectExistingInstall()
        {
            foreach (var root in new[] { Registry.CurrentUser, Registry.LocalMachine })
            {
                foreach (var sub in new[] { UninstallSubKey, LegacyUninstallSubKey })
                {
                    try
                    {
                        using var k = root.OpenSubKey(sub);
                        var loc = k?.GetValue("InstallLocation") as string;
                        if (!string.IsNullOrWhiteSpace(loc)) return loc;
                    }
                    catch (Exception ex) { Trace.WriteLine("[StormInstaller] best-effort: " + ex.Message); }
                }
            }
            return null;
        }

        private static void LogLaunchException(string stage, string exePath, Exception ex)
        {
            try
            {
                string logDir = Path.Combine(
                    Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
                    AppFolderName);
                Directory.CreateDirectory(logDir);
                string logPath = Path.Combine(logDir, "installer_launch.log");
                string line = $"[{DateTime.Now:yyyy-MM-dd HH:mm:ss}] [{stage}] exe=\"{exePath}\" error={ex}{Environment.NewLine}";
                File.AppendAllText(logPath, line);
            }
            catch (Exception innerEx) { Trace.WriteLine("[StormInstaller] best-effort: " + innerEx.Message); }
        }

        internal static void LaunchAppDeElevated(string exePath, string workingDir)
        {
            try
            {
                // Law 71: Launch newly installed app via medium-integrity Explorer shell so Explorer -> WebView2 Drag-and-Drop works without UIPI elevation mismatch
                var shellType = Type.GetTypeFromProgID("Shell.Application");
                if (shellType != null)
                {
                    dynamic? shell = Activator.CreateInstance(shellType);
                    if (shell != null)
                    {
                        shell.ShellExecute(exePath, "", workingDir, "open", 1);
                        return;
                    }
                }
            }
            catch (Exception ex)
            {
                LogLaunchException("Shell.Application", exePath, ex);
            }
            try
            {
                Process.Start(new ProcessStartInfo
                {
                    FileName = "explorer.exe",
                    Arguments = $"\"{exePath}\"",
                    UseShellExecute = true
                });
                return;
            }
            catch (Exception ex)
            {
                LogLaunchException("explorer.exe", exePath, ex);
            }
            try
            {
                Process.Start(new ProcessStartInfo
                {
                    FileName = exePath,
                    WorkingDirectory = workingDir,
                    UseShellExecute = true
                });
            }
            catch (Exception ex)
            {
                LogLaunchException("Process.Start", exePath, ex);
            }
        }

        internal static bool IsProtectedProgramFiles(string? dir)
        {
            if (string.IsNullOrWhiteSpace(dir)) return false;
            string norm = dir.Trim().Replace('/', '\\').TrimEnd('\\').ToLowerInvariant();
            foreach (var envKey in new[] { "ProgramFiles", "ProgramFiles(x86)", "ProgramW6432" })
            {
                string? pf = Environment.GetEnvironmentVariable(envKey);
                if (!string.IsNullOrWhiteSpace(pf))
                {
                    string pfn = pf.Trim().Replace('/', '\\').TrimEnd('\\').ToLowerInvariant();
                    if (norm == pfn || norm.StartsWith(pfn + "\\", StringComparison.Ordinal))
                        return true;
                }
            }
            return norm.EndsWith("\\program files", StringComparison.Ordinal)
                || norm.Contains("\\program files\\", StringComparison.Ordinal)
                || norm.EndsWith("\\program files (x86)", StringComparison.Ordinal)
                || norm.Contains("\\program files (x86)\\", StringComparison.Ordinal);
        }

        internal static string AppendAppFolderIfNeeded(string selectedDir)
        {
            string trimmed = selectedDir.Trim().TrimEnd(Path.DirectorySeparatorChar, Path.AltDirectorySeparatorChar);
            if (string.IsNullOrEmpty(trimmed)) return GetDefaultStandardPath(null);
            string leaf = Path.GetFileName(trimmed);
            if (leaf.Equals(AppFolderName, StringComparison.OrdinalIgnoreCase))
                return trimmed;
            return Path.Combine(trimmed, AppFolderName);
        }

        internal static string GetDefaultPortablePath()
        {
            string baseDir = AppDomain.CurrentDomain.BaseDirectory;
            if (!string.IsNullOrWhiteSpace(baseDir) && !IsProtectedProgramFiles(baseDir))
            {
                return AppendAppFolderIfNeeded(baseDir);
            }
            string localPrograms = Path.Combine(
                Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
                "Programs",
                AppFolderName);
            return localPrograms;
        }

        internal static string GetDefaultStandardPath(string? existing)
        {
            if (!string.IsNullOrWhiteSpace(existing)) return existing;
            return Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles), AppFolderName);
        }

        private void LoadEmbeddedAssets()
        {
            try
            {
                var asm = Assembly.GetExecutingAssembly();
                foreach (var name in asm.GetManifestResourceNames())
                {
                    if (name.EndsWith("app.ico", StringComparison.OrdinalIgnoreCase))
                    {
                        using var s = asm.GetManifestResourceStream(name);
                        if (s != null)
                        {
                            _appIcon = new Icon(s);
                            this.Icon = _appIcon;
                        }
                    }
                    else if (name.EndsWith("app_icon.png", StringComparison.OrdinalIgnoreCase))
                    {
                        using var s = asm.GetManifestResourceStream(name);
                        if (s != null)
                        {
                            using var ms = new MemoryStream();
                            s.CopyTo(ms);
                            ms.Position = 0;
                            using var fullBmp = new Bitmap(ms);
                            _headerLogoBitmap = new Bitmap(56, 56);
                            using var g = Graphics.FromImage(_headerLogoBitmap);
                            g.InterpolationMode = InterpolationMode.HighQualityBicubic;
                            g.SmoothingMode = SmoothingMode.AntiAlias;
                            g.DrawImage(fullBmp, 0, 0, 56, 56);
                        }
                    }
                }
            }
            catch (Exception ex) { Trace.WriteLine("[StormInstaller] best-effort: " + ex.Message); }
        }

        private void ApplyDwmWindowChrome(Color headerColor)
        {
            if (!IsHandleCreated) return;
            try
            {
                int dark = isDayTheme ? 0 : 1;
                DwmSetWindowAttribute(this.Handle, DWMWA_USE_IMMERSIVE_DARK_MODE, ref dark, sizeof(int));
            }
            catch (Exception ex) { Trace.WriteLine("[StormInstaller] dwm dark: " + ex.Message); }
            try
            {
                int round = DWMWCP_ROUND;
                DwmSetWindowAttribute(this.Handle, DWMWA_WINDOW_CORNER_PREFERENCE, ref round, sizeof(int));
            }
            catch (Exception ex) { Trace.WriteLine("[StormInstaller] dwm corners: " + ex.Message); }
            try
            {
                int colorRef = (headerColor.B << 16) | (headerColor.G << 8) | headerColor.R;
                DwmSetWindowAttribute(this.Handle, DWMWA_CAPTION_COLOR, ref colorRef, sizeof(int));
            }
            catch (Exception ex) { Trace.WriteLine("[StormInstaller] dwm caption: " + ex.Message); }
        }

        protected override void OnHandleCreated(EventArgs e)
        {
            base.OnHandleCreated(e);
            try
            {
                Color hdrColor = headerPanel != null ? headerPanel.BackColor : Color.FromArgb(18, 16, 48);
                ApplyDwmWindowChrome(hdrColor);
                // Law 71: Revoke OLE IDropTarget so elevated WM_DROPFILES delivery succeeds
                try { _ = RevokeDragDrop(this.Handle); } catch (Exception ex) { Trace.WriteLine("[StormInstaller] best-effort: " + ex.Message); }
                this.AllowDrop = false;
                DragAcceptFiles(this.Handle, true);
                ChangeWindowMessageFilterEx(this.Handle, WM_DROPFILES, MSGFLT_ALLOW, IntPtr.Zero);
                ChangeWindowMessageFilterEx(this.Handle, WM_COPYDATA, MSGFLT_ALLOW, IntPtr.Zero);
                ChangeWindowMessageFilterEx(this.Handle, WM_COPYGLOBALDATA, MSGFLT_ALLOW, IntPtr.Zero);
            }
            catch (Exception ex) { Trace.WriteLine("[StormInstaller] best-effort: " + ex.Message); }
        }

        protected override void OnShown(EventArgs e)
        {
            base.OnShown(e);
            this.PerformLayout();
            this.Update();
            if (SystemInformation.HighContrast)
            {
                this.Opacity = 1.0;
                return;
            }
            const double durationMs = 160.0;
            _openFadeWatch = Stopwatch.StartNew();
            _openFadeTimer?.Stop();
            _openFadeTimer?.Dispose();
            _openFadeTimer = new System.Windows.Forms.Timer { Interval = 12 };
            _openFadeTimer.Tick += (_, _) =>
            {
                if (IsDisposed || _openFadeWatch == null)
                {
                    _openFadeTimer?.Stop();
                    return;
                }
                double t = Math.Clamp(_openFadeWatch.Elapsed.TotalMilliseconds / durationMs, 0.0, 1.0);
                double eased = 1.0 - Math.Pow(1.0 - t, 3.0);
                this.Opacity = eased;
                if (t >= 1.0)
                {
                    this.Opacity = 1.0;
                    _openFadeTimer?.Stop();
                    _openFadeTimer?.Dispose();
                    _openFadeTimer = null;
                    _openFadeWatch = null;
                }
            };
            _openFadeTimer.Start();
        }

        protected override void WndProc(ref Message m)
        {
            if (m.Msg == (int)WM_DROPFILES)
            {
                IntPtr hDrop = m.WParam;
                uint count = DragQueryFile(hDrop, 0xFFFFFFFF, null, 0);
                if (count > 0)
                {
                    var sb = new System.Text.StringBuilder(1024);
                    DragQueryFile(hDrop, 0, sb, sb.Capacity);
                    string droppedPath = sb.ToString();
                    if (!string.IsNullOrEmpty(droppedPath))
                    {
                        if (File.Exists(droppedPath))
                            droppedPath = Path.GetDirectoryName(droppedPath) ?? droppedPath;
                        txtInstallPath.Text = AppendAppFolderIfNeeded(droppedPath);
                    }
                }
                DragFinish(hDrop);
                return;
            }
            base.WndProc(ref m);
        }

        public const int OpticalDotGridStepPx = 22;

        public sealed class BufferedPanel : Panel
        {
            public BufferedPanel()
            {
                DoubleBuffered = true;
                ResizeRedraw = true;
                SetStyle(ControlStyles.AllPaintingInWmPaint | ControlStyles.OptimizedDoubleBuffer | ControlStyles.UserPaint, true);
            }
        }

        public static void PaintOpticalDotGrid(Graphics g, Control ctrl, bool isDayTheme)
        {
            try
            {
                if (ctrl == null || ctrl.Width <= 0 || ctrl.Height <= 0) return;
                int step = OpticalDotGridStepPx;
                int offX = 0;
                int offY = 0;
                var form = ctrl.FindForm();
                if (form != null && form.IsHandleCreated && ctrl.IsHandleCreated)
                {
                    Point pForm = form.PointToScreen(Point.Empty);
                    Point pCtrl = ctrl.PointToScreen(Point.Empty);
                    offX = ((pCtrl.X - pForm.X) % step + step) % step;
                    offY = ((pCtrl.Y - pForm.Y) % step + step) % step;
                }
                int startX = -offX + step / 2;
                int startY = -offY + step / 2;
                if (startX < 0) startX += step;
                if (startY < 0) startY += step;
                Color dotCol = isDayTheme
                    ? Color.FromArgb(20, 15, 23, 42)
                    : Color.FromArgb(24, 226, 232, 240);
                using var brush = new SolidBrush(dotCol);
                for (int y = startY; y < ctrl.Height; y += step)
                {
                    for (int x = startX; x < ctrl.Width; x += step)
                    {
                        g.FillRectangle(brush, x, y, 1, 1);
                    }
                }
            }
            catch (Exception ex) { Trace.WriteLine("[StormInstaller] dot-grid: " + ex.Message); }
        }

        public static Color ResolveOpaqueBackColor(Control? control, Color fallback)
        {
            for (Control? cur = control; cur != null; cur = cur.Parent)
            {
                if (cur.BackColor != Color.Transparent && cur.BackColor.A == 255)
                    return cur.BackColor;
            }
            return fallback;
        }

        public static GraphicsPath GetRoundedRectPath(Rectangle rect, int radius)
        {
            var path = new GraphicsPath();
            int d = radius * 2;
            path.AddArc(rect.X, rect.Y, d, d, 180, 90);
            path.AddArc(rect.Right - d, rect.Y, d, d, 270, 90);
            path.AddArc(rect.Right - d, rect.Bottom - d, d, d, 0, 90);
            path.AddArc(rect.X, rect.Bottom - d, d, d, 90, 90);
            path.CloseFigure();
            return path;
        }

        private Font CreateTrackedContentFont(string family, float size, FontStyle style)
            => GetOrCreateFont((null, family), size, style);

        private void InitializeComponent()
        {
            this.Text = AppDisplayName;
            const int BaseOptionCount = 5;
            const int OptionStartY = 192;
            const int OptionHeight = 26;
            const int OptionStepY = 28;
            const int OptionCount = 5;
            int extraH = Math.Max(0, OptionCount - BaseOptionCount) * OptionStepY;
            this.ClientSize = new Size(840, 580 + extraH);
            this.StartPosition = FormStartPosition.CenterScreen;
            this.FormBorderStyle = FormBorderStyle.FixedDialog;
            this.MaximizeBox = false;
            this.AllowDrop = false;
            this.BackColor = Color.FromArgb(10, 9, 28);
            this.ForeColor = Color.FromArgb(248, 250, 252);
            this.Font = GetOrCreateFont((null, "Century Gothic"), 9.3f, FontStyle.Regular);

            headerPanel = new BufferedPanel
            {
                Location = new Point(0, 0),
                Size = new Size(840, 92),
                BackColor = Color.FromArgb(18, 16, 48)
            };
            headerPanel.Paint += (s, e) =>
            {
                e.Graphics.SmoothingMode = SmoothingMode.AntiAlias;
                e.Graphics.InterpolationMode = InterpolationMode.HighQualityBicubic;
                PaintOpticalDotGrid(e.Graphics, headerPanel, isDayTheme);
                if (_headerLogoBitmap != null)
                {
                    int logoX = _isRtl ? (headerPanel.Width - 20 - 54) : 20;
                    e.Graphics.DrawImage(_headerLogoBitmap, new Rectangle(logoX, 18, 54, 54));
                }
                using var rim = new Pen(Color.FromArgb(isDayTheme ? 200 : 38, 255, 255, 255), 1f);
                e.Graphics.DrawLine(rim, 0, 0, headerPanel.Width, 0);
                using var p = new Pen(currentAccent, 2f);
                e.Graphics.DrawLine(p, 0, headerPanel.Height - 1, headerPanel.Width, headerPanel.Height - 1);
            };

            var fTitle = GetOrCreateFont((null, "Century Gothic"), 15.0f, FontStyle.Bold);
            lblTitle = new Label
            {
                Text = AppDisplayName,
                Font = fTitle,
                ForeColor = Color.White,
                AutoSize = false,
                Size = new Size(330, 28),
                UseMnemonic = false,
                Location = new Point(88, 18)
            };
            headerPanel.Controls.Add(lblTitle);

            var fSubtitle = GetOrCreateFont((null, "Century Gothic"), 9.0f, FontStyle.Regular);
            lblSubtitle = new Label
            {
                Text = $"Setup wizard - {AppVersion}",
                Font = fSubtitle,
                ForeColor = Color.FromArgb(167, 139, 250),
                AutoSize = false,
                Size = new Size(330, 22),
                UseMnemonic = false,
                Location = new Point(90, 48)
            };
            headerPanel.Controls.Add(lblSubtitle);

            cmbLang = new StormComboBox
            {
                Location = new Point(432, 16),
                Size = new Size(194, 24),
                BackColor = Color.FromArgb(24, 22, 62),
                ForeColor = Color.White
            };
            foreach (var lp in Languages) cmbLang.Items.Add(lp.Endonym);
            cmbLang.HoverPreviewChanged += idx =>
                ApplyLanguage(Languages[Math.Clamp(idx, 0, Languages.Length - 1)], isPreview: true);
            cmbLang.CommittedIndexChanged += idx =>
            {
                _committedLangIndex = Math.Clamp(idx, 0, Languages.Length - 1);
                _langExplicitlyChosen = true;
                _userChangedAppearance = true;
                ApplyLanguage(Languages[_committedLangIndex], isPreview: false);
            };
            cmbLang.PreviewReverted += _ =>
                ApplyLanguage(Languages[_committedLangIndex], isPreview: false);
            headerPanel.Controls.Add(cmbLang);

            cmbTheme = new StormComboBox
            {
                Location = new Point(632, 16),
                Size = new Size(188, 24),
                BackColor = Color.FromArgb(24, 22, 62),
                ForeColor = Color.White,
                SwatchResolver = idx => (idx >= 0 && idx < CanonicalThemes.Length) ? CanonicalThemes[idx].Swatch : null
            };
            foreach (var td in CanonicalThemes) cmbTheme.Items.Add(td.DisplayName);
            cmbTheme.SetCommittedIndex(2);
            cmbTheme.HoverPreviewChanged += idx =>
            {
                int ci = Math.Clamp(idx, 0, CanonicalThemes.Length - 1);
                ApplyTheme(CanonicalThemes[ci].Id, isPreview: true);
            };
            cmbTheme.CommittedIndexChanged += idx =>
            {
                int ci = Math.Clamp(idx, 0, CanonicalThemes.Length - 1);
                _committedTheme = CanonicalThemes[ci].Id;
                _userChangedAppearance = true;
                ApplyTheme(_committedTheme, isPreview: false);
            };
            cmbTheme.PreviewReverted += _ =>
                ApplyTheme(_committedTheme, isPreview: false);
            headerPanel.Controls.Add(cmbTheme);

            cmbAccent = new StormComboBox
            {
                Location = new Point(432, 48),
                Size = new Size(194, 24),
                BackColor = Color.FromArgb(24, 22, 62),
                ForeColor = Color.White,
                SwatchIsCircle = true,
                SwatchResolver = idx => (idx >= 0 && idx < AccentPalette.Length) ? AccentPalette[idx] : null
            };
            cmbAccent.Items.AddRange(new object[]
            {
                "Violet (#8B5CF6)", "Cyan (#06B6D4)", "Electric Blue (#3B82F6)", "Royal Indigo (#6366F1)",
                "Teal Mint (#14B8A6)", "Emerald Green (#10B981)", "Neon Lime (#84CC16)", "Amber Gold (#F59E0B)",
                "Solar Orange (#F97316)", "Crimson Red (#EF4444)", "Rose Pink (#F43F5E)", "Magenta Fuchsia (#EC4899)",
                "Platinum Silver (#E2E8F0)"
            });
            cmbAccent.SetCommittedIndex(0);
            cmbAccent.HoverPreviewChanged += idx => ApplyAccent(idx, isPreview: true);
            cmbAccent.CommittedIndexChanged += idx =>
            {
                _committedAccentIndex = Math.Clamp(idx, 0, AccentPalette.Length - 1);
                _userChangedAppearance = true;
                ApplyAccent(_committedAccentIndex, isPreview: false);
            };
            cmbAccent.PreviewReverted += _ => ApplyAccent(_committedAccentIndex, isPreview: false);
            headerPanel.Controls.Add(cmbAccent);

            cmbFont = new StormComboBox
            {
                Location = new Point(632, 48),
                Size = new Size(188, 24),
                BackColor = Color.FromArgb(24, 22, 62),
                ForeColor = Color.White,
                ItemFontResolver = GetDropdownItemFont
            };
            cmbFont.Items.AddRange(CanonicalFonts);
            cmbFont.SetCommittedIndex(0);
            cmbFont.HoverPreviewChanged += idx =>
                ApplyFont(cmbFont.Items[idx]?.ToString() ?? _committedFont, isPreview: true);
            cmbFont.CommittedIndexChanged += idx =>
            {
                _committedFont = cmbFont.Items[idx]?.ToString() ?? "Century Gothic";
                _userChangedAppearance = true;
                ApplyFont(_committedFont, isPreview: false);
            };
            cmbFont.PreviewReverted += _ =>
                ApplyFont(_committedFont, isPreview: false);
            headerPanel.Controls.Add(cmbFont);
            this.Controls.Add(headerPanel);

            bodyPanel = new BufferedPanel
            {
                Location = new Point(22, 102),
                Size = new Size(796, 408 + extraH),
                BackColor = Color.FromArgb(10, 9, 28)
            };
            bodyPanel.Paint += (s, e) =>
            {
                PaintOpticalDotGrid(e.Graphics, bodyPanel, isDayTheme);
            };

            var fSec = GetOrCreateFont((null, "Century Gothic"), 9.5f, FontStyle.Bold);
            lblModeTitle = new Label { Font = fSec, Location = new Point(0, 0), UseMnemonic = false, AutoSize = false, Size = new Size(792, 22) };
            bodyPanel.Controls.Add(lblModeTitle);

            rbStandard = new StormRadioButton { Checked = true, Location = new Point(8, 24), Size = new Size(784, 24), BackColor = Color.FromArgb(10, 9, 28), ForeColor = Color.White };
            rbStandard.CheckedChanged += Mode_CheckedChanged;
            bodyPanel.Controls.Add(rbStandard);

            rbPortable = new StormRadioButton { Checked = false, Location = new Point(8, 50), Size = new Size(784, 24), BackColor = Color.FromArgb(10, 9, 28), ForeColor = Color.White };
            rbPortable.CheckedChanged += Mode_CheckedChanged;
            bodyPanel.Controls.Add(rbPortable);

            lblPathTitle = new Label { Font = fSec, Location = new Point(0, 82), UseMnemonic = false, AutoSize = false, Size = new Size(792, 22) };
            bodyPanel.Controls.Add(lblPathTitle);

            txtInstallPath = new StormTextBox
            {
                Text = GetDefaultStandardPath(detectedInstallLocation),
                Location = new Point(4, 103),
                Size = new Size(656, 32),
                BackColor = Color.FromArgb(10, 9, 28),
                InputBackColor = Color.FromArgb(24, 22, 62),
                ForeColor = Color.White,
                Font = CreateTrackedContentFont("Century Gothic", 9.5f, FontStyle.Regular)
            };
            bodyPanel.Controls.Add(txtInstallPath);

            btnBrowse = new VolumetricButton { Location = new Point(668, 103), Size = new Size(124, 32), BackColor = Color.FromArgb(10, 9, 28), ForeColor = Color.White };
            btnBrowse.Click += BtnBrowse_Click;
            bodyPanel.Controls.Add(btnBrowse);

            lblDropHint = new Label { Font = CreateTrackedContentFont("Century Gothic", 8.4f, FontStyle.Italic), Location = new Point(4, 138), UseMnemonic = false, AutoSize = false, Size = new Size(788, 20) };
            bodyPanel.Controls.Add(lblDropHint);

            lblOptionsTitle = new Label { Font = fSec, Location = new Point(0, 164), UseMnemonic = false, AutoSize = false, Size = new Size(792, 22) };
            bodyPanel.Controls.Add(lblOptionsTitle);

            // Single vertical column (STORM Law 62): canonical 5 options first, unique options strictly below
            chkDesktop = new StormCheckBox { Checked = true };
            chkStartMenu = new StormCheckBox { Checked = true };
            chkFirewall = new StormCheckBox { Checked = true };
            chkInstallCert = new StormCheckBox { Checked = true };
            chkRunAfter = new StormCheckBox { Checked = true };
            StormCheckBox[] allOptions = new[]
            {
                chkDesktop, chkStartMenu, chkFirewall, chkInstallCert, chkRunAfter
            };
            for (int i = 0; i < allOptions.Length; i++)
            {
                allOptions[i].Location = new Point(8, OptionStartY + i * OptionStepY);
                allOptions[i].Size = new Size(784, OptionHeight);
                allOptions[i].BackColor = Color.FromArgb(10, 9, 28);
                bodyPanel.Controls.Add(allOptions[i]);
            }

            progressBar = new StormProgressBar
            {
                Location = new Point(4, 340 + extraH),
                Size = new Size(788, 16),
                BackColor = Color.FromArgb(10, 9, 28),
                TrackBackColor = Color.FromArgb(24, 22, 62),
                AccentColor = currentAccent,
                Visible = false
            };
            bodyPanel.Controls.Add(progressBar);

            var fStatus = GetOrCreateFont((null, "Century Gothic"), 9.0f, FontStyle.Bold);
            lblStatus = new Label { Text = "", Location = new Point(4, 360 + extraH), Size = new Size(708, 24), Font = fStatus, UseMnemonic = false, Visible = false };
            bodyPanel.Controls.Add(lblStatus);

            lblPercent = new Label
            {
                Text = "0%",
                Location = new Point(712, 360 + extraH),
                Size = new Size(80, 24),
                Font = fStatus,
                TextAlign = ContentAlignment.TopRight,
                UseMnemonic = false,
                Visible = false
            };
            bodyPanel.Controls.Add(lblPercent);
            progressBar.DisplayPercentChanged += pct =>
            {
                if (!IsDisposed && lblPercent != null) lblPercent.Text = $"{pct}%";
            };
            this.Controls.Add(bodyPanel);

            bottomPanel = new BufferedPanel { Dock = DockStyle.Bottom, Height = 64, BackColor = Color.FromArgb(18, 16, 48) };
            bottomPanel.Paint += (s, e) =>
            {
                PaintOpticalDotGrid(e.Graphics, bottomPanel, isDayTheme);
                using var sep = new Pen(Color.FromArgb(isDayTheme ? 48 : 34, isDayTheme ? 15 : 255, isDayTheme ? 23 : 255, isDayTheme ? 42 : 255), 1f);
                e.Graphics.DrawLine(sep, 0, 0, bottomPanel.Width, 0);
            };
            lblPrismFooter = new Label
            {
                Text = $"STORM PRISM  |  {AppVersion}  |  STORM TEAM - All rights reserved",
                Font = CreateTrackedContentFont("Century Gothic", 7.8f, FontStyle.Regular),
                ForeColor = Color.FromArgb(160, 226, 232, 240),
                Location = new Point(22, 23),
                Size = new Size(478, 18),
                UseMnemonic = false,
                BackColor = Color.Transparent
            };
            bottomPanel.Controls.Add(lblPrismFooter);
            btnCancel = new VolumetricButton { Location = new Point(516, 13), Size = new Size(130, 38), ForeColor = Color.White };
            btnCancel.Click += (s, e) =>
            {
                if (isInstalling && !isCompleted)
                {
                    _installCts?.Cancel();
                    btnCancel.Enabled = false;
                    lblStatus.Text = currentPack.CancelInProgress;
                    return;
                }
                this.Close();
            };
            bottomPanel.Controls.Add(btnCancel);

            btnInstall = new VolumetricButton { Location = new Point(658, 13), Size = new Size(160, 38), IsPrimary = true, ForeColor = Color.White, Font = CreateTrackedContentFont("Century Gothic", 9.8f, FontStyle.Bold) };
            btnInstall.Click += BtnInstall_Click;
            bottomPanel.Controls.Add(btnInstall);
            this.Controls.Add(bottomPanel);
        }

        protected override void OnFormClosing(FormClosingEventArgs e)
        {
            if (isInstalling && !isCompleted)
            {
                _installCts?.Cancel();
                btnCancel.Enabled = false;
                lblStatus.Text = currentPack.CancelInProgress;
                e.Cancel = true;
                return;
            }
            base.OnFormClosing(e);
        }

        private void DetectAndApplyDefaultLanguage()
        {
            string code = DetectOsLanguageCode();
            int idx = Array.FindIndex(Languages, l => l.Code.Equals(code, StringComparison.OrdinalIgnoreCase));
            if (idx < 0) idx = Array.FindIndex(Languages, l => l.Code == "en");
            _committedLangIndex = idx;
            cmbLang.SetCommittedIndex(idx);
            ApplyLanguage(Languages[idx], isPreview: false);
        }

        private void ApplyLanguage(LangPack lp, bool isPreview = false)
        {
            if (!isPreview) currentPack = lp;
            _isRtl = lp.Rtl;
            var rtl = lp.Rtl ? RightToLeft.Yes : RightToLeft.No;
            if (this.RightToLeft != rtl) this.RightToLeft = rtl;

            lblSubtitle.Text = lp.Subtitle;
            lblModeTitle.Text = lp.ModeTitle;
            rbStandard.Text = lp.ModeStandard;
            rbPortable.Text = lp.ModePortable;
            lblPathTitle.Text = lp.PathTitle;
            btnBrowse.Text = lp.Browse;
            lblDropHint.Text = lp.DropHint;
            lblOptionsTitle.Text = lp.OptionsTitle;
            chkDesktop.Text = lp.OptDesktop;
            chkStartMenu.Text = lp.OptStartMenu;
            chkFirewall.Text = lp.OptFirewall;
            chkInstallCert.Text = lp.OptCert;
            chkRunAfter.Text = lp.OptRunAfter;
            btnCancel.Text = isCompleted ? lp.CloseBtn : lp.Cancel;
            btnInstall.Text = isCompleted ? lp.DoneBtn : lp.Install;

            if (_webView2Missing && !isInstalling && !isCompleted)
            {
                lblStatus.Text = lp.WebView2Notice;
            }

            foreach (Control c in new Control[]
            {
                lblModeTitle, rbStandard, rbPortable, lblPathTitle, lblDropHint, lblOptionsTitle,
                chkDesktop, chkStartMenu, chkFirewall, chkInstallCert, chkRunAfter, lblStatus,
                lblPercent, progressBar, btnBrowse, btnCancel, btnInstall, lblTitle, lblSubtitle
            })
            {
                if (c.RightToLeft != rtl) c.RightToLeft = rtl;
            }

            // Mirror header, path input/browse, progress row, and bottom buttons for RTL (ar/ur)
            if (lp.Rtl)
            {
                lblTitle.Location = new Point(422, 18);
                lblTitle.TextAlign = ContentAlignment.TopRight;
                lblSubtitle.Location = new Point(422, 48);
                lblSubtitle.TextAlign = ContentAlignment.TopRight;
                cmbTheme.Location = new Point(20, 16);
                cmbLang.Location = new Point(214, 16);
                cmbFont.Location = new Point(20, 48);
                cmbAccent.Location = new Point(214, 48);
                btnBrowse.Location = new Point(4, 103);
                txtInstallPath.Location = new Point(136, 103);
                lblStatus.Left = 84;
                lblPercent.Left = 4;
                lblPercent.TextAlign = ContentAlignment.TopLeft;
                btnInstall.Location = new Point(22, 13);
                btnCancel.Location = new Point(194, 13);
            }
            else
            {
                lblTitle.Location = new Point(88, 18);
                lblTitle.TextAlign = ContentAlignment.TopLeft;
                lblSubtitle.Location = new Point(90, 48);
                lblSubtitle.TextAlign = ContentAlignment.TopLeft;
                cmbLang.Location = new Point(432, 16);
                cmbTheme.Location = new Point(632, 16);
                cmbAccent.Location = new Point(432, 48);
                cmbFont.Location = new Point(632, 48);
                txtInstallPath.Location = new Point(4, 103);
                btnBrowse.Location = new Point(668, 103);
                lblStatus.Left = 4;
                lblPercent.Left = 712;
                lblPercent.TextAlign = ContentAlignment.TopRight;
                btnCancel.Location = new Point(516, 13);
                btnInstall.Location = new Point(658, 13);
            }

            headerPanel.Invalidate();
            bodyPanel.Invalidate();
            bottomPanel.Invalidate();
            progressBar.Invalidate();
            btnBrowse.Invalidate(); btnCancel.Invalidate(); btnInstall.Invalidate();
            rbStandard.Invalidate(); rbPortable.Invalidate();
            foreach (var cb in new[] { chkDesktop, chkStartMenu, chkFirewall, chkInstallCert, chkRunAfter })
                cb.Invalidate();
        }

        private void ApplyTheme(string theme, bool isPreview = false)
        {
            int idx = TryResolveThemeIndex(theme);
            ThemeDef td = idx >= 0 ? CanonicalThemes[idx] : CanonicalThemes[2];
            if (!isPreview) _committedTheme = td.Id;
            isDayTheme = td.IsLight;
            Color bg = td.Bg;
            Color hdr = td.Header;
            Color fg = td.Fg;
            Color inputBg = td.InputBg;
            this.BackColor = bg;
            headerPanel.BackColor = hdr;
            bodyPanel.BackColor = bg;
            bottomPanel.BackColor = hdr;
            lblTitle.ForeColor = fg; lblModeTitle.ForeColor = fg; lblPathTitle.ForeColor = fg; lblOptionsTitle.ForeColor = fg;
            lblDropHint.ForeColor = isDayTheme ? Color.FromArgb(3, 105, 161) : Color.FromArgb(56, 189, 248);
            lblSubtitle.ForeColor = isDayTheme ? Color.FromArgb(71, 85, 105) : currentAccent;
            txtInstallPath.BackColor = bg;
            txtInstallPath.InputBackColor = inputBg;
            txtInstallPath.IsDayTheme = isDayTheme;
            txtInstallPath.AccentColor = currentAccent;
            txtInstallPath.ForeColor = fg;
            txtInstallPath.Invalidate();
            Color cbBg = isDayTheme ? Color.White : Color.FromArgb(24, 22, 62);
            foreach (var cmb in new[] { cmbLang, cmbTheme, cmbAccent, cmbFont })
            {
                cmb.PopupBackColor = cbBg;
                cmb.PopupTextColor = fg;
                cmb.IsDayTheme = isDayTheme;
                cmb.AccentColor = currentAccent;
                if (!cmb.DroppedDown)
                {
                    cmb.BackColor = cbBg;
                    cmb.ForeColor = fg;
                }
                cmb.RepaintOpenList();
            }

            foreach (var rb in new[] { rbStandard, rbPortable })
            {
                rb.BackColor = bg;
                rb.InputBackColor = inputBg;
                rb.IsDayTheme = isDayTheme;
                rb.AccentColor = currentAccent;
                rb.ForeColor = fg;
                rb.Invalidate();
            }
            foreach (var cb in new[] { chkDesktop, chkStartMenu, chkFirewall, chkInstallCert, chkRunAfter })
            {
                cb.BackColor = bg;
                cb.InputBackColor = inputBg;
                cb.IsDayTheme = isDayTheme;
                cb.AccentColor = currentAccent;
                cb.ForeColor = fg;
                cb.Invalidate();
            }
            progressBar.BackColor = bg;
            progressBar.TrackBackColor = inputBg;
            progressBar.IsDayTheme = isDayTheme;
            progressBar.AccentColor = currentAccent;
            progressBar.Invalidate();
            if (isCompleted)
            {
                lblStatus.ForeColor = isDayTheme ? Color.FromArgb(4, 120, 87) : Color.FromArgb(52, 211, 153);
                lblPercent.ForeColor = lblStatus.ForeColor;
            }
            else if (_webView2Missing && !isInstalling)
            {
                lblStatus.ForeColor = isDayTheme ? Color.FromArgb(180, 83, 9) : Color.FromArgb(251, 191, 36);
                lblPercent.ForeColor = isDayTheme ? Color.FromArgb(71, 85, 105) : currentAccent;
            }
            else
            {
                lblStatus.ForeColor = isDayTheme ? Color.FromArgb(15, 23, 42) : Color.FromArgb(226, 232, 240);
                lblPercent.ForeColor = isDayTheme ? Color.FromArgb(71, 85, 105) : currentAccent;
            }

            btnBrowse.BackColor = bg;
            btnCancel.BackColor = hdr;
            btnInstall.BackColor = hdr;
            foreach (var btn in new[] { btnBrowse, btnCancel, btnInstall })
            {
                btn.IsDayTheme = isDayTheme;
                btn.ForeColor = isDayTheme ? Color.FromArgb(15, 23, 42) : Color.White;
                btn.Invalidate();
            }
            if (IsHandleCreated)
            {
                ApplyDwmWindowChrome(hdr);
            }
            headerPanel.Invalidate();
            bodyPanel.Invalidate();
            bottomPanel.Invalidate();
        }

        private void ApplyFont(string fontLabel, bool isPreview = false)
        {
            if (!isPreview) _committedFont = fontLabel;
            var spec = ResolveFontSpec(fontLabel);
            // DEF-048: Form-lifetime deduplicated _fontPool - zero Font disposal inside ApplyFont (no UAF crash!)
            lblTitle.Font = GetOrCreateFont(spec, 15.0f, FontStyle.Bold);
            lblSubtitle.Font = GetOrCreateFont(spec, 9.0f, FontStyle.Regular);
            var secFont = GetOrCreateFont(spec, 9.5f, FontStyle.Bold);
            lblModeTitle.Font = secFont;
            lblPathTitle.Font = secFont;
            lblOptionsTitle.Font = secFont;
            var optFont = GetOrCreateFont(spec, 9.1f, FontStyle.Regular);
            rbStandard.Font = optFont;
            rbPortable.Font = optFont;
            foreach (var cb in new[] { chkDesktop, chkStartMenu, chkFirewall, chkInstallCert, chkRunAfter })
                cb.Font = optFont;
            txtInstallPath.Font = GetOrCreateFont(spec, 9.5f, FontStyle.Regular);
            txtInstallPath.CenterInnerTextBox();
            btnBrowse.Font = GetOrCreateFont(spec, 9.3f, FontStyle.Regular);
            lblDropHint.Font = GetOrCreateFont(spec, 8.4f, FontStyle.Italic);
            lblStatus.Font = GetOrCreateFont(spec, 9.0f, FontStyle.Bold);
            lblPercent.Font = lblStatus.Font;
            btnCancel.Font = GetOrCreateFont(spec, 9.5f, FontStyle.Regular);
            btnInstall.Font = GetOrCreateFont(spec, 9.8f, FontStyle.Bold);
            if (lblPrismFooter != null) lblPrismFooter.Font = GetOrCreateFont(spec, 7.8f, FontStyle.Regular);
            var renderF = GetOrCreateFont(spec, 8.5f, FontStyle.Regular);
            foreach (var cmb in new[] { cmbLang, cmbTheme, cmbAccent, cmbFont })
                cmb.RenderFont = renderF;

            bool anyDropped = cmbLang.DroppedDown || cmbTheme.DroppedDown || cmbAccent.DroppedDown || cmbFont.DroppedDown;
            if (!isPreview && !anyDropped)
            {
                this.Font = GetOrCreateFont(spec, 9.3f, FontStyle.Regular);
                var cmbF = GetOrCreateFont(spec, 8.5f, FontStyle.Regular);
                cmbLang.Font = cmbF;
                cmbTheme.Font = cmbF;
                cmbAccent.Font = cmbF;
                cmbFont.Font = cmbF;
            }

            foreach (var cmb in new[] { cmbLang, cmbTheme, cmbAccent, cmbFont })
                cmb.RepaintOpenList();
            headerPanel.Invalidate(true);
            bodyPanel.Invalidate(true);
            bottomPanel.Invalidate(true);
        }

        private void ApplyAccent(int index, bool isPreview = false)
        {
            int clamped = Math.Clamp(index, 0, AccentPalette.Length - 1);
            if (!isPreview) _committedAccentIndex = clamped;
            currentAccent = AccentPalette[clamped];
            btnInstall.PrimaryColor = currentAccent;
            btnBrowse.PrimaryColor = currentAccent;
            btnCancel.PrimaryColor = currentAccent;
            txtInstallPath.AccentColor = currentAccent;
            txtInstallPath.Invalidate();
            progressBar.AccentColor = currentAccent;
            progressBar.Invalidate();
            if (!isDayTheme)
            {
                lblSubtitle.ForeColor = currentAccent;
                if (!isCompleted) lblPercent.ForeColor = currentAccent;
            }
            foreach (var rb in new[] { rbStandard, rbPortable })
            {
                rb.AccentColor = currentAccent;
                rb.Invalidate();
            }
            foreach (var cb in new[] { chkDesktop, chkStartMenu, chkFirewall, chkInstallCert, chkRunAfter })
            {
                cb.AccentColor = currentAccent;
                cb.Invalidate();
            }
            foreach (var cmb in new[] { cmbLang, cmbTheme, cmbAccent, cmbFont })
            {
                cmb.AccentColor = currentAccent;
                cmb.RepaintOpenList();
            }
            headerPanel.Invalidate(); btnInstall.Invalidate();
        }

        private void Mode_CheckedChanged(object? sender, EventArgs e)
        {
            if (isInstalling) return;
            if (rbPortable.Checked)
            {
                // Clean writable user path without PORTABLE or version suffix (never Program Files)
                txtInstallPath.Text = GetDefaultPortablePath();
                chkDesktop.Checked = false;
                chkStartMenu.Checked = false;
            }
            else
            {
                txtInstallPath.Text = GetDefaultStandardPath(detectedInstallLocation);
                chkDesktop.Checked = true;
                chkStartMenu.Checked = true;
            }
        }

        private void BtnBrowse_Click(object? sender, EventArgs e)
        {
            if (isInstalling) return;
            using var fbd = new FolderBrowserDialog { Description = AppDisplayName, UseDescriptionForTitle = true };
            if (fbd.ShowDialog() == DialogResult.OK)
                txtInstallPath.Text = AppendAppFolderIfNeeded(fbd.SelectedPath);
        }

        private async void BtnInstall_Click(object? sender, EventArgs e)
        {
            if (isCompleted)
            {
                this.Close();
                return;
            }
            if (isInstalling) return;

            string targetDir = txtInstallPath.Text.Trim();
            bool portable = rbPortable.Checked;
            if (string.IsNullOrEmpty(targetDir))
                targetDir = portable ? GetDefaultPortablePath() : GetDefaultStandardPath(detectedInstallLocation);

            if (portable && IsProtectedProgramFiles(targetDir))
            {
                txtInstallPath.Text = GetDefaultPortablePath();
                lblStatus.ForeColor = isDayTheme ? Color.FromArgb(180, 83, 9) : Color.FromArgb(251, 191, 36);
                lblStatus.Text = currentPack.PortableProgramFilesWarn;
                lblStatus.Visible = true;
                return;
            }

            isInstalling = true;
            btnInstall.Enabled = false;
            btnCancel.Enabled = true;
            _installCts?.Dispose();
            _installCts = new CancellationTokenSource();
            var ct = _installCts.Token;

            progressBar.ResetInstant(0);
            progressBar.Visible = true;
            lblPercent.Text = "0%";
            lblPercent.ForeColor = isDayTheme ? Color.FromArgb(71, 85, 105) : currentAccent;
            lblPercent.Visible = true;
            lblStatus.Visible = true;
            lblStatus.ForeColor = isDayTheme ? Color.FromArgb(15, 23, 42) : Color.FromArgb(226, 232, 240);

            try
            {
                lblStatus.Text = currentPack.StepStop;
                progressBar.Value = 10;
                await Task.Delay(60, ct);

                var opts = new InstallOptions(
                    targetDir,
                    portable,
                    chkDesktop.Checked,
                    chkStartMenu.Checked,
                    chkFirewall.Checked,
                    chkInstallCert.Checked);

                await Task.Run(() => PerformInstall(opts, (pct, stepKey) =>
                {
                    if (!IsDisposed && IsHandleCreated)
                    {
                        this.Invoke(new Action(() =>
                        {
                            progressBar.Value = Math.Clamp(pct, 0, 100);
                            lblStatus.Text = stepKey switch
                            {
                                "cert" => currentPack.StepCert,
                                "extract" => currentPack.StepExtract,
                                "integrate" => currentPack.StepIntegrate,
                                "firewall" => currentPack.StepFirewall,
                                _ => currentPack.StepStop
                            };
                        }));
                    }
                }, ct), ct);

                string targetExe = Path.Combine(targetDir, ExeName);
                // DEF-013: ONLY write ecosystem_profile.json if the user explicitly changed appearance in this installer
                if (_userChangedAppearance)
                {
                    SaveEcosystemProfile();
                }
                progressBar.IsCompleted = true;
                await progressBar.WaitForSmoothReachAsync(100, 360);
                lblPercent.Text = "100%";
                lblPercent.ForeColor = isDayTheme ? Color.FromArgb(4, 120, 87) : Color.FromArgb(52, 211, 153);
                lblStatus.ForeColor = lblPercent.ForeColor;
                lblStatus.Text = currentPack.StepDone;
                isCompleted = true;
                isInstalling = false;
                btnInstall.Text = currentPack.DoneBtn;
                btnInstall.Enabled = false;
                btnCancel.Text = currentPack.CloseBtn;
                btnCancel.Enabled = false;
                btnInstall.Invalidate();
                btnCancel.Invalidate();

                if (chkRunAfter.Checked && File.Exists(targetExe))
                {
                    LaunchAppDeElevated(targetExe, targetDir);
                    await Task.Delay(350);
                }
                else
                {
                    await Task.Delay(700);
                }
                this.Close();
            }
            catch (OperationCanceledException)
            {
                CleanupOldStormFiles(targetDir);
                progressBar.ResetInstant(0);
                progressBar.Visible = false;
                lblPercent.Visible = false;
                lblStatus.ForeColor = isDayTheme ? Color.FromArgb(180, 83, 9) : Color.FromArgb(251, 191, 36);
                lblStatus.Text = currentPack.InstallCancelled;
                isInstalling = false;
                btnInstall.Enabled = true;
                btnCancel.Enabled = true;
            }
            catch (Exception ex)
            {
                lblStatus.ForeColor = isDayTheme ? Color.FromArgb(190, 18, 60) : Color.FromArgb(244, 63, 94);
                lblStatus.Text = currentPack.ErrPrefix + ex.Message;
                isInstalling = false;
                btnInstall.Enabled = true;
                btnCancel.Enabled = true;
            }
            finally
            {
                _installCts?.Dispose();
                _installCts = null;
            }
        }

        private static string GetEcosystemProfilePath()
            => Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "STORM", "ecosystem_profile.json");

        private void LoadEcosystemProfile()
        {
            try
            {
                string path = GetEcosystemProfilePath();
                if (!File.Exists(path)) return;
                var node = JsonNode.Parse(File.ReadAllText(path));
                if (node is not JsonObject obj) return;
                // DEF-013: only adopt ecosystem appearance explicitly stamped by user action
                string? changeSource = obj["change_source"]?.GetValue<string>();
                if (!string.Equals(changeSource, "user_appearance", StringComparison.Ordinal)) return;

                string? themeRaw = obj["theme"]?.GetValue<string>();
                int tIdx = TryResolveThemeIndex(themeRaw);
                if (tIdx >= 0)
                {
                    cmbTheme.SetCommittedIndex(tIdx);
                    ApplyTheme(CanonicalThemes[tIdx].Id, isPreview: false);
                }

                string? accentRaw = obj["accent"]?.GetValue<string>();
                if (!string.IsNullOrWhiteSpace(accentRaw))
                {
                    string cleanAccent = accentRaw.Trim();
                    int aIdx = Array.FindIndex(AccentHexes, h => h.Equals(cleanAccent, StringComparison.OrdinalIgnoreCase));
                    if (aIdx < 0)
                        aIdx = Array.FindIndex(AccentKeys, k => k.Equals(cleanAccent, StringComparison.OrdinalIgnoreCase));
                    if (aIdx >= 0)
                    {
                        _committedAccentIndex = aIdx;
                        cmbAccent.SetCommittedIndex(aIdx);
                        ApplyAccent(aIdx, isPreview: false);
                    }
                }

                string? fontRaw = obj["font"]?.GetValue<string>();
                if (!string.IsNullOrWhiteSpace(fontRaw))
                {
                    string mappedFont = fontRaw.Trim() switch
                    {
                        var s when s.Equals("Inter", StringComparison.OrdinalIgnoreCase) => "Inter Variable",
                        var s when s.Equals("Geist", StringComparison.OrdinalIgnoreCase) => "Geist Sans",
                        var s when s.Equals("Rajdhani", StringComparison.OrdinalIgnoreCase) => "Orbitron",
                        var s when s.Equals("Cascadia Code", StringComparison.OrdinalIgnoreCase) => "Fira Code",
                        var s => s
                    };
                    int fIdx = Array.FindIndex(CanonicalFonts, f => f.Equals(mappedFont, StringComparison.OrdinalIgnoreCase));
                    if (fIdx >= 0)
                    {
                        cmbFont.SetCommittedIndex(fIdx);
                        ApplyFont(CanonicalFonts[fIdx], isPreview: false);
                    }
                }

                string? langRaw = obj["language"]?.GetValue<string>();
                if (!string.IsNullOrWhiteSpace(langRaw) && !langRaw.Trim().Equals("auto", StringComparison.OrdinalIgnoreCase))
                {
                    int lIdx = Array.FindIndex(Languages, l => l.Code.Equals(langRaw.Trim(), StringComparison.OrdinalIgnoreCase));
                    if (lIdx >= 0)
                    {
                        _committedLangIndex = lIdx;
                        _langExplicitlyChosen = true;
                        cmbLang.SetCommittedIndex(lIdx);
                        ApplyLanguage(Languages[lIdx], isPreview: false);
                    }
                }
            }
            catch (Exception ex)
            {
                Trace.WriteLine($"[StormInstaller] Failed to load ecosystem_profile.json: {ex.Message}");
            }
        }

        private void SaveEcosystemProfile()
        {
            try
            {
                string path = GetEcosystemProfilePath();
                string? dir = Path.GetDirectoryName(path);
                if (!string.IsNullOrEmpty(dir)) Directory.CreateDirectory(dir);

                JsonObject obj = new();
                if (File.Exists(path))
                {
                    try
                    {
                        if (JsonNode.Parse(File.ReadAllText(path)) is JsonObject existing)
                            obj = existing;
                    }
                    catch (Exception ex) { Trace.WriteLine("[StormInstaller] best-effort: " + ex.Message); }
                }

                long prevRev = 0;
                if (obj["appearance_rev"] is JsonValue revVal && revVal.TryGetValue<long>(out long parsedRev) && parsedRev > 0)
                    prevRev = parsedRev;

                string nowIso = DateTime.UtcNow.ToString("O", CultureInfo.InvariantCulture);
                int accentIdx = Math.Clamp(_committedAccentIndex, 0, AccentKeys.Length - 1);

                obj["theme"] = _committedTheme;
                obj["accent"] = AccentKeys[accentIdx];
                obj["font"] = _committedFont;
                obj["language"] = _langExplicitlyChosen ? Languages[Math.Clamp(_committedLangIndex, 0, Languages.Length - 1)].Code : "auto";
                obj["approved_preset"] = "STORM PRISM";
                obj["design_system_version"] = "5.0.0";
                obj["change_source"] = "user_appearance";
                obj["appearance_rev"] = prevRev + 1;
                obj["source_app"] = "STORM SWITCH BOX Installer";
                obj["updated_by"] = "STORM SWITCH BOX Installer";
                obj["updated_at"] = nowIso;
                obj["appearance_changed_at"] = nowIso;

                string tmp = path + ".tmp";
                File.WriteAllText(tmp, obj.ToJsonString(new JsonSerializerOptions { WriteIndented = true }));
                File.Move(tmp, path, overwrite: true);
            }
            catch (Exception ex)
            {
                Trace.WriteLine($"[StormInstaller] Failed to save ecosystem_profile.json: {ex.Message}");
            }
        }

        internal static bool IsWebView2RuntimeInstalled()
        {
            const string clientGuid = "{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}";
            var probes = new (RegistryHive Hive, RegistryView View, string SubKey)[]
            {
                (RegistryHive.LocalMachine, RegistryView.Registry32, $@"SOFTWARE\Microsoft\EdgeUpdate\Clients\{clientGuid}"),
                (RegistryHive.LocalMachine, RegistryView.Registry64, $@"SOFTWARE\Microsoft\EdgeUpdate\Clients\{clientGuid}"),
                (RegistryHive.CurrentUser, RegistryView.Default, $@"Software\Microsoft\EdgeUpdate\Clients\{clientGuid}"),
            };
            foreach (var (hive, view, subKey) in probes)
            {
                try
                {
                    using var baseKey = RegistryKey.OpenBaseKey(hive, view);
                    using var k = baseKey.OpenSubKey(subKey);
                    var pv = k?.GetValue("pv") as string;
                    if (!string.IsNullOrWhiteSpace(pv) && !pv.Trim().Equals("0.0.0.0", StringComparison.Ordinal))
                        return true;
                }
                catch (Exception ex) { Trace.WriteLine("[StormInstaller] best-effort: " + ex.Message); }
            }
            return false;
        }

        private void CheckWebView2Preflight()
        {
            _webView2Missing = !IsWebView2RuntimeInstalled();
            if (_webView2Missing)
            {
                Trace.WriteLine("[StormInstaller] Pre-flight check: Microsoft Edge WebView2 Runtime not detected in registry.");
                lblStatus.ForeColor = isDayTheme ? Color.FromArgb(180, 83, 9) : Color.FromArgb(251, 191, 36);
                lblStatus.Text = currentPack.WebView2Notice;
                lblStatus.Visible = true;
            }
        }

        internal static void CleanupOldStormFiles(string targetDir)
        {
            if (string.IsNullOrWhiteSpace(targetDir) || !Directory.Exists(targetDir)) return;
            try
            {
                foreach (var oldFile in Directory.EnumerateFiles(targetDir, "*.old_storm", SearchOption.AllDirectories))
                {
                    try { File.Delete(oldFile); } catch (Exception ex) { Trace.WriteLine("[StormInstaller] best-effort: " + ex.Message); }
                }
            }
            catch (Exception ex) { Trace.WriteLine("[StormInstaller] best-effort: " + ex.Message); }
        }

        internal sealed record InstallOptions(
            string TargetDir,
            bool Portable,
            bool DesktopShortcut,
            bool StartMenuShortcut,
            bool FirewallRules,
            bool InstallCert);

        private static void WriteUninstallRegistryEntry(RegistryKey root, string targetDir, string targetExe, string targetIco, string uninstExe)
        {
            try { root.DeleteSubKeyTree(LegacyUninstallSubKey, throwOnMissingSubKey: false); } catch (Exception ex) { Trace.WriteLine("[StormInstaller] best-effort: " + ex.Message); }
            using var key = root.CreateSubKey(UninstallSubKey);
            key?.SetValue("DisplayName", AppDisplayName);
            key?.SetValue("DisplayVersion", AppVersion);
            key?.SetValue("Publisher", "STORM TEAM");
            key?.SetValue("DisplayIcon", File.Exists(targetIco) ? $"{targetIco},0" : $"{targetExe},0");
            key?.SetValue("InstallLocation", targetDir);
            key?.SetValue("UninstallString", $"\"{uninstExe}\" --uninstall");
        }

        internal static void PerformInstall(InstallOptions opts, Action<int, string>? onProgress = null, CancellationToken ct = default)
        {
            if (opts.Portable && IsProtectedProgramFiles(opts.TargetDir))
                throw new InvalidOperationException("Portable mode cannot be installed inside Program Files.");

            ct.ThrowIfCancellationRequested();
            Directory.CreateDirectory(opts.TargetDir);
            CleanupOldStormFiles(opts.TargetDir);
            if (!IsWebView2RuntimeInstalled())
            {
                Trace.WriteLine("[StormInstaller] Pre-flight notice: Microsoft Edge WebView2 Runtime not detected in registry.");
            }
            onProgress?.Invoke(10, "stop");

            foreach (var pName in new[] { AppDisplayName, "StormSwitchBox" })
            {
                foreach (var p in Process.GetProcessesByName(pName))
                {
                    try { p.Kill(); p.WaitForExit(4000); } catch (Exception ex) { Trace.WriteLine("[StormInstaller] best-effort: " + ex.Message); }
                }
            }

            ct.ThrowIfCancellationRequested();
            string targetExe = Path.Combine(opts.TargetDir, ExeName);
            string targetCer = Path.Combine(opts.TargetDir, "STORM_CERTIFICATE.cer");

            if (opts.InstallCert)
            {
                onProgress?.Invoke(25, "cert");
                ExtractResource("STORM_CERTIFICATE.cer", targetCer);
                if (File.Exists(targetCer))
                {
                    try
                    {
                        using var cert = X509CertificateLoader.LoadCertificateFromFile(targetCer);
                        using var store = new X509Store(StoreName.Root, StoreLocation.LocalMachine);
                        store.Open(OpenFlags.ReadWrite);
                        store.Add(cert);
                    }
                    catch (Exception ex) { Trace.WriteLine("[StormInstaller] best-effort: " + ex.Message); }
                }
            }

            ct.ThrowIfCancellationRequested();
            onProgress?.Invoke(40, "extract");
            var asm = Assembly.GetExecutingAssembly();
            string root = Path.GetFullPath(opts.TargetDir).TrimEnd(Path.DirectorySeparatorChar, Path.AltDirectorySeparatorChar) + Path.DirectorySeparatorChar;
            bool foundPayload = false;
            foreach (var name in asm.GetManifestResourceNames())
            {
                if (!name.EndsWith("Payload.zip", StringComparison.OrdinalIgnoreCase)) continue;
                using var s = asm.GetManifestResourceStream(name);
                if (s == null) continue;
                using var zip = new ZipArchive(s, ZipArchiveMode.Read);
                if (zip.Entries.Count <= 0) continue;
                foundPayload = true;
                int total = zip.Entries.Count;
                int done = 0;
                foreach (var entry in zip.Entries)
                {
                    ct.ThrowIfCancellationRequested();
                    string outPath = Path.GetFullPath(Path.Combine(opts.TargetDir, entry.FullName.Replace('/', Path.DirectorySeparatorChar)));
                    if (!outPath.StartsWith(root, StringComparison.OrdinalIgnoreCase)) throw new InvalidOperationException("Blocked unsafe archive entry path: " + entry.FullName);
                    if (string.IsNullOrEmpty(entry.Name)) { Directory.CreateDirectory(outPath); continue; }
                    string? dir = Path.GetDirectoryName(outPath);
                    if (!string.IsNullOrEmpty(dir)) Directory.CreateDirectory(dir);
                    try
                    {
                        entry.ExtractToFile(outPath, overwrite: true);
                    }
                    catch (IOException)
                    {
                        if (File.Exists(outPath))
                        {
                            File.Move(outPath, outPath + ".old_storm", overwrite: true);
                        }
                        entry.ExtractToFile(outPath, overwrite: true);
                    }
                    done++;
                    onProgress?.Invoke(40 + (int)((float)done / total * 45), "extract");
                }
            }
            if (!foundPayload) throw new InvalidOperationException("Embedded Payload.zip is missing!");
            if (!File.Exists(targetExe)) throw new FileNotFoundException("Main executable missing after extraction", targetExe);

            ct.ThrowIfCancellationRequested();
            string targetIco = Path.Combine(opts.TargetDir, "AppIcon.ico");
            if (!File.Exists(targetIco)) targetIco = Path.Combine(opts.TargetDir, "Assets", "AppIcon.ico");

            if (opts.Portable)
            {
                File.WriteAllText(Path.Combine(opts.TargetDir, ".portable"), AppDisplayName + "\n");
                Directory.CreateDirectory(Path.Combine(opts.TargetDir, "data"));
            }
            else
            {
                foreach (var marker in new[] { ".portable", "portable.marker" })
                {
                    try
                    {
                        string mp = Path.Combine(opts.TargetDir, marker);
                        if (File.Exists(mp)) File.Delete(mp);
                    }
                    catch (Exception ex) { Trace.WriteLine("[StormInstaller] best-effort: " + ex.Message); }
                }
                try
                {
                    string legacyExe = Path.Combine(opts.TargetDir, "StormSwitchBox.exe");
                    if (File.Exists(legacyExe)) File.Delete(legacyExe);
                }
                catch (Exception ex) { Trace.WriteLine("[StormInstaller] best-effort: " + ex.Message); }
            }
            try { DeleteFileW(targetExe + ":Zone.Identifier"); } catch (Exception ex) { Trace.WriteLine("[StormInstaller] best-effort: " + ex.Message); }

            ct.ThrowIfCancellationRequested();
            onProgress?.Invoke(90, "integrate");
            if (opts.DesktopShortcut)
            {
                string desktop = Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory);
                CreateShortcut(Path.Combine(desktop, $"{AppDisplayName}.lnk"), targetExe, targetIco, AppDisplayName);
            }
            if (opts.StartMenuShortcut)
            {
                string programs = Environment.GetFolderPath(Environment.SpecialFolder.Programs);
                string startDir = Path.Combine(programs, AppFolderName);
                Directory.CreateDirectory(startDir);
                CreateShortcut(Path.Combine(startDir, $"{AppDisplayName}.lnk"), targetExe, targetIco, AppDisplayName);
            }
            if (!opts.Portable)
            {
                string uninstExe = Path.Combine(opts.TargetDir, UninstallExeName);
                try
                {
                    string selfExe = Environment.ProcessPath ?? "";
                    if (!string.IsNullOrEmpty(selfExe) && File.Exists(selfExe) &&
                        !Path.GetFullPath(selfExe).Equals(Path.GetFullPath(uninstExe), StringComparison.OrdinalIgnoreCase))
                    {
                        File.Copy(selfExe, uninstExe, overwrite: true);
                    }
                }
                catch (Exception ex) { Trace.WriteLine("[StormInstaller] best-effort: " + ex.Message); }

                try
                {
                    string legacyStartLnk = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Programs), $"{AppDisplayName}.lnk");
                    if (File.Exists(legacyStartLnk)) File.Delete(legacyStartLnk);
                }
                catch (Exception ex) { Trace.WriteLine("[StormInstaller] best-effort: " + ex.Message); }

                if (IsProtectedProgramFiles(opts.TargetDir))
                {
                    try
                    {
                        WriteUninstallRegistryEntry(Registry.LocalMachine, opts.TargetDir, targetExe, targetIco, uninstExe);
                        try { Registry.CurrentUser.DeleteSubKeyTree(UninstallSubKey, throwOnMissingSubKey: false); } catch (Exception ex) { Trace.WriteLine("[StormInstaller] best-effort: " + ex.Message); }
                        try { Registry.CurrentUser.DeleteSubKeyTree(LegacyUninstallSubKey, throwOnMissingSubKey: false); } catch (Exception ex) { Trace.WriteLine("[StormInstaller] best-effort: " + ex.Message); }
                    }
                    catch
                    {
                        WriteUninstallRegistryEntry(Registry.CurrentUser, opts.TargetDir, targetExe, targetIco, uninstExe);
                    }
                }
                else
                {
                    WriteUninstallRegistryEntry(Registry.CurrentUser, opts.TargetDir, targetExe, targetIco, uninstExe);
                }

                try
                {
                    using var appKey = Registry.CurrentUser.CreateSubKey(StormAppsSubKey);
                    appKey?.SetValue("DisplayName", AppDisplayName);
                    appKey?.SetValue("Version", AppVersion);
                    appKey?.SetValue("InstallLocation", opts.TargetDir);
                    appKey?.SetValue("ExePath", targetExe);
                }
                catch (Exception ex) { Trace.WriteLine("[StormInstaller] best-effort: " + ex.Message); }
            }

            if (opts.FirewallRules)
            {
                onProgress?.Invoke(95, "firewall");
                AddFirewallRules(targetExe, AppDisplayName);
            }

            CleanupOldStormFiles(opts.TargetDir);
        }

        internal static void PerformUninstall(string installDir, bool silent)
        {
            var lp = FindPack(DetectOsLanguageCode());
            CleanupOldStormFiles(installDir);
            foreach (var pName in new[] { AppDisplayName, "StormSwitchBox" })
            {
                foreach (var p in Process.GetProcessesByName(pName))
                {
                    try { p.Kill(); p.WaitForExit(1500); } catch (Exception ex) { Trace.WriteLine("[StormInstaller] best-effort: " + ex.Message); }
                }
            }

            RemoveFirewallRules(AppDisplayName);
            try
            {
                string desktopLnk = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory), $"{AppDisplayName}.lnk");
                if (File.Exists(desktopLnk)) File.Delete(desktopLnk);
            }
            catch (Exception ex) { Trace.WriteLine("[StormInstaller] best-effort: " + ex.Message); }
            try
            {
                string startDir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Programs), AppFolderName);
                if (Directory.Exists(startDir)) Directory.Delete(startDir, recursive: true);
            }
            catch (Exception ex) { Trace.WriteLine("[StormInstaller] best-effort: " + ex.Message); }
            try
            {
                Registry.CurrentUser.DeleteSubKeyTree(UninstallSubKey, throwOnMissingSubKey: false);
                Registry.CurrentUser.DeleteSubKeyTree(LegacyUninstallSubKey, throwOnMissingSubKey: false);
                Registry.CurrentUser.DeleteSubKeyTree(StormAppsSubKey, throwOnMissingSubKey: false);
                Registry.LocalMachine.DeleteSubKeyTree(UninstallSubKey, throwOnMissingSubKey: false);
                Registry.LocalMachine.DeleteSubKeyTree(LegacyUninstallSubKey, throwOnMissingSubKey: false);
                string legacyStartLnk = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Programs), $"{AppDisplayName}.lnk");
                if (File.Exists(legacyStartLnk)) File.Delete(legacyStartLnk);
            }
            catch (Exception ex) { Trace.WriteLine("[StormInstaller] best-effort: " + ex.Message); }

            if (!string.IsNullOrWhiteSpace(installDir) && Directory.Exists(installDir))
            {
                string full = Path.GetFullPath(installDir);
                // Safe self-cleanup using env var + static PowerShell script (zero command injection via quotes/Unicode)
                const string psScript = "Start-Sleep -Milliseconds 900; Remove-Item -LiteralPath $env:STORM_UNINST_DIR -Recurse -Force -ErrorAction SilentlyContinue";
                var psi = new ProcessStartInfo
                {
                    FileName = "powershell.exe",
                    UseShellExecute = false,
                    CreateNoWindow = true,
                    WindowStyle = ProcessWindowStyle.Hidden
                };
                psi.Environment["STORM_UNINST_DIR"] = full;
                psi.ArgumentList.Add("-NoProfile");
                psi.ArgumentList.Add("-NonInteractive");
                psi.ArgumentList.Add("-WindowStyle");
                psi.ArgumentList.Add("Hidden");
                psi.ArgumentList.Add("-Command");
                psi.ArgumentList.Add(psScript);
                try { Process.Start(psi); } catch (Exception ex) { Trace.WriteLine($"[StormInstaller] Uninstall self-cleanup spawn failed: {ex.Message}"); }
            }

            if (!silent)
            {
                MessageBox.Show(lp.UninstDone, lp.UninstTitle, MessageBoxButtons.OK, MessageBoxIcon.Information);
            }
        }

        private static void RunNetsh(params string[] args)
        {
            try
            {
                var psi = new ProcessStartInfo
                {
                    FileName = "netsh",
                    UseShellExecute = false,
                    CreateNoWindow = true
                };
                foreach (var a in args) psi.ArgumentList.Add(a);
                using var p = Process.Start(psi);
                p?.WaitForExit(4000);
            }
            catch (Exception ex) { Trace.WriteLine("[StormInstaller] best-effort: " + ex.Message); }
        }

        private static void AddFirewallRules(string exePath, string name)
        {
            RemoveFirewallRules(name);
            foreach (var dir in new[] { "in", "out" })
            {
                RunNetsh("advfirewall", "firewall", "add", "rule", $"name={name} ({dir})", $"dir={dir}", "action=allow", $"program={exePath}", "enable=yes");
            }
        }

        private static void RemoveFirewallRules(string name)
        {
            string[] ruleNames =
            {
                $"{name} (in)",
                $"{name} (out)",
                $"{name} TCP Ports In",
                $"{name} TCP Ports Out",
                $"{name} UDP Ports In",
                $"{name} UDP Ports Out",
                $"{name} Inbound",
                $"{name} Outbound",
                $"{name} TCP",
                $"{name} UDP"
            };
            foreach (var rn in ruleNames)
            {
                RunNetsh("advfirewall", "firewall", "delete", "rule", $"name={rn}");
            }
        }

        private static bool ExtractResource(string resName, string targetPath)
        {
            try
            {
                var asm = Assembly.GetExecutingAssembly();
                foreach (var n in asm.GetManifestResourceNames())
                {
                    if (n.EndsWith(resName, StringComparison.OrdinalIgnoreCase))
                    {
                        using var s = asm.GetManifestResourceStream(n);
                        if (s != null)
                        {
                            using var fs = File.Create(targetPath);
                            s.CopyTo(fs);
                            return true;
                        }
                        return false;
                    }
                }
            }
            catch (Exception ex) { Trace.WriteLine("[StormInstaller] best-effort: " + ex.Message); }
            return false;
        }

        private static void CreateShortcut(string lnkPath, string targetExe, string iconPath, string desc)
        {
            try
            {
                Type? shellType = Type.GetTypeFromProgID("WScript.Shell");
                if (shellType == null) return;
                dynamic shell = Activator.CreateInstance(shellType)!;
                dynamic sc = shell.CreateShortcut(lnkPath);
                sc.TargetPath = targetExe;
                sc.WorkingDirectory = Path.GetDirectoryName(targetExe) ?? "";
                sc.IconLocation = File.Exists(iconPath) ? $"{iconPath},0" : $"{targetExe},0";
                sc.Description = desc;
                sc.Save();
            }
            catch (Exception ex) { Trace.WriteLine("[StormInstaller] best-effort: " + ex.Message); }
        }
    }

    internal static class Program
    {
        [STAThread]
        private static void Main(string[] args)
        {
            using var mutex = new System.Threading.Mutex(true, @"Global\STORM_SWITCH_BOX_Installer_Mutex", out bool createdNew);
            if (!createdNew) return;
            bool uninstall = false;
            bool silent = false;
            string? customDir = null;
            foreach (var a in args)
            {
                if (a.Equals("--uninstall", StringComparison.OrdinalIgnoreCase) || a.Equals("/uninstall", StringComparison.OrdinalIgnoreCase))
                    uninstall = true;
                else if (a.Equals("/S", StringComparison.OrdinalIgnoreCase) || a.Equals("--silent", StringComparison.OrdinalIgnoreCase)
                    || a.Equals("/SILENT", StringComparison.OrdinalIgnoreCase) || a.Equals("/VERYSILENT", StringComparison.OrdinalIgnoreCase))
                    silent = true;
                else if (a.StartsWith("/DIR=", StringComparison.OrdinalIgnoreCase))
                    customDir = a.Substring(5).Trim('"');
            }

            if (uninstall)
            {
                string dir = "";
                foreach (var root in new[] { Registry.CurrentUser, Registry.LocalMachine })
                {
                    foreach (var sub in new[] { InstallerForm.UninstallSubKey, InstallerForm.LegacyUninstallSubKey })
                    {
                        try
                        {
                            using var k = root.OpenSubKey(sub);
                            var loc = k?.GetValue("InstallLocation") as string;
                            if (!string.IsNullOrWhiteSpace(loc))
                            {
                                dir = loc;
                                break;
                            }
                        }
                        catch (Exception ex) { Trace.WriteLine("[StormInstaller] best-effort: " + ex.Message); }
                    }
                    if (!string.IsNullOrWhiteSpace(dir)) break;
                }
                if (string.IsNullOrWhiteSpace(dir)) dir = AppDomain.CurrentDomain.BaseDirectory;
                InstallerForm.PerformUninstall(dir, silent);
                return;
            }

            bool autoRun = false;
            foreach (var a in args)
            {
                if (a.Equals("--auto", StringComparison.OrdinalIgnoreCase) || a.Equals("/auto", StringComparison.OrdinalIgnoreCase))
                    autoRun = true;
            }
            if (silent || autoRun)
            {
                string? existingDir = InstallerForm.DetectExistingInstall();
                string target = !string.IsNullOrWhiteSpace(customDir) ? customDir : (!string.IsNullOrWhiteSpace(existingDir) ? existingDir : InstallerForm.GetDefaultStandardPath(null));
                InstallerForm.PerformInstall(new InstallerForm.InstallOptions(target, false, true, true, true, true));
                if (autoRun)
                {
                    string exePath = Path.Combine(target, "STORM SWITCH BOX.exe");
                    if (File.Exists(exePath))
                    {
                        InstallerForm.LaunchAppDeElevated(exePath, target);
                    }
                }
                return;
            }

            Application.EnableVisualStyles();
            Application.SetCompatibleTextRenderingDefault(false);
            Application.SetHighDpiMode(HighDpiMode.PerMonitorV2);
            Application.Run(new InstallerForm());
        }
    }
}
