using System;
using System.Collections.Generic;
using System.Linq;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Controls.Primitives;
using System.Windows.Input;
using System.Windows.Interop;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using Atlas.ScreenShot.Core;
using Atlas.ScreenShot.Localization;
using CaptureMode = Atlas.ScreenShot.Core.CaptureMode;
using Microsoft.Win32;
using Drawing = System.Drawing;

namespace Atlas.ScreenShot.Views
{
    public enum CaptureResultAction
    {
        None,
        Copy,
        Save,
        Pin,
        OpenEditor
    }

    public partial class CaptureOverlayWindow : Window
    {
        private static readonly string[] Palette = { "#EF4444", "#F97316", "#FACC15", "#22C55E", "#06B6D4", "#3B82F6", "#A855F7", "#FFFFFF", "#0F172A" };

        private readonly CapturedScreenData _screen;
        private readonly int _initialStepStart;
        private readonly List<NativeMethods.WindowSnapshotInfo> _windows;

        private CaptureMode _mode;
        private bool _isSelecting;
        private bool _selectionLocked;
        private Point _dragStart;
        private Rect _selectedLogicalRect;
        private readonly List<Point> _freeformPoints = new List<Point>();
        private NativeMethods.WindowSnapshotInfo _hoveredWindow;
        private string _lastPixelHex = "#000000";
        private bool _updatingStepBox;
        private double _dpiX = 1.0;
        private double _dpiY = 1.0;

        public BitmapSource ResultBitmap { get; private set; }
        public CaptureMode FinalCaptureMode => _mode;
        public CaptureResultAction ResultAction { get; private set; } = CaptureResultAction.None;
        public string SavedPath { get; private set; }

        public CaptureOverlayWindow(CapturedScreenData screen, CaptureMode initialMode, int stepStartNumber, bool isDemoSnapshot = false)
        {
            InitializeComponent();
            _screen = screen;
            _mode = initialMode;
            _initialStepStart = AppSettings.ClampStepStart(stepStartNumber);
            _windows = isDemoSnapshot ? new List<NativeMethods.WindowSnapshotInfo>() : NativeMethods.EnumerateVisibleWindows(IntPtr.Zero);

            BackdropImage.Source = screen.WpfBitmap;
            BuildColorSwatches();

            var eff = ConfigStore.Effective;
            AnnotCanvas.CurrentColorHex = eff.StrokeColor;
            AnnotCanvas.CurrentThickness = eff.StrokeThickness;
            AnnotCanvas.DimOpacity = eff.DimOpacity;
            AnnotCanvas.BlurStrength = eff.BlurStrength;
            AnnotCanvas.AddPresentationFrame = eff.BeautyFrameByDefault;
            AnnotCanvas.WatermarkText = eff.EnableWatermark ? AppSettings.ExpandWatermark(eff.WatermarkTemplate) : null;
            BtnBeautyFrame.IsChecked = eff.BeautyFrameByDefault;
            BtnWatermark.IsChecked = eff.EnableWatermark;
            BtnWatermark.IsEnabled = !PolicyManager.IsSettingLocked("EnforceWatermark");
            AnnotCanvas.StateChanged += SyncStepTextBox;

            BtnOcr.Visibility = eff.DisableOcr ? Visibility.Collapsed : Visibility.Visible;
            BtnPin.Visibility = eff.DisablePinToScreen ? Visibility.Collapsed : Visibility.Visible;

            SyncModeButtons();

            if (!isDemoSnapshot)
            {
                Loaded += OnOverlayLoaded;
                MouseLeftButtonDown += OnOverlayMouseDown;
                MouseMove += OnOverlayMouseMove;
                MouseLeftButtonUp += OnOverlayMouseUp;
                KeyDown += OnOverlayKeyDown;
            }
        }

        private void OnOverlayLoaded(object sender, RoutedEventArgs e)
        {
            var src = PresentationSource.FromVisual(this);
            if (src?.CompositionTarget != null)
            {
                _dpiX = src.CompositionTarget.TransformToDevice.M11;
                _dpiY = src.CompositionTarget.TransformToDevice.M22;
            }

            Left = _screen.VirtualLeft / _dpiX;
            Top = _screen.VirtualTop / _dpiY;
            Width = _screen.VirtualWidth / _dpiX;
            Height = _screen.VirtualHeight / _dpiY;

            UpdateDimVeil(Rect.Empty);
            Activate();
            Focus();

            if (_mode == CaptureMode.FullScreen)
            {
                LockSelection(new Rect(0, 0, Width, Height));
            }
            else if (_mode == CaptureMode.Monitor)
            {
                var mon = ScreenCaptureService.GetMonitorBoundsUnderCursor();
                var r = new Rect(
                    (mon.Left - _screen.VirtualLeft) / _dpiX,
                    (mon.Top - _screen.VirtualTop) / _dpiY,
                    mon.Width / _dpiX,
                    mon.Height / _dpiY);
                LockSelection(r);
            }
        }

        /// <summary>Used by SnapshotRunner to produce real CI screenshots of the active overlay with annotations.</summary>
        internal void ConfigureDemoSnapshot(Rect selectionRect, List<AnnotationItem> demoItems, int displayNextStep)
        {
            _dpiX = 1.0;
            _dpiY = 1.0;
            Width = _screen.VirtualWidth;
            Height = _screen.VirtualHeight;
            LockSelection(selectionRect);
            foreach (var item in demoItems)
                AnnotCanvas.AddItemProgrammatically(item);
            AnnotCanvas.SetNextStepNumber(displayNextStep);
            foreach (var b in new[] { BtnSelect, BtnSpotlight, BtnBlur, BtnPixelate, BtnArrow, BtnRect, BtnEllipse, BtnLine, BtnPen, BtnHighlight, BtnText, BtnStep })
                b.IsChecked = ReferenceEquals(b, BtnStep);
            SyncStepTextBox();
        }

        private void BuildColorSwatches()
        {
            ColorSwatches.Children.Clear();
            foreach (var hex in Palette)
            {
                var btn = new Button
                {
                    Width = 20,
                    Height = 20,
                    Margin = new Thickness(2.5, 0, 2.5, 0),
                    Tag = hex,
                    Cursor = Cursors.Hand
                };
                var ct = new ControlTemplate(typeof(Button));
                var bd = new FrameworkElementFactory(typeof(Border));
                bd.SetValue(Border.CornerRadiusProperty, new CornerRadius(10));
                bd.SetValue(Border.BackgroundProperty, new SolidColorBrush(AnnotationRenderer.ParseColor(hex, Colors.Red)));
                bd.SetValue(Border.BorderBrushProperty, Brushes.White);
                bd.SetValue(Border.BorderThicknessProperty, new Thickness(1.5));
                ct.VisualTree = bd;
                btn.Template = ct;
                btn.Click += (s, e) => AnnotCanvas.CurrentColorHex = (string)((Button)s).Tag;
                ColorSwatches.Children.Add(btn);
            }
        }

        private void SyncModeButtons()
        {
            ModeRegionBtn.IsChecked = _mode == CaptureMode.Region;
            ModeCircularBtn.IsChecked = _mode == CaptureMode.Circular;
            ModeFreeformBtn.IsChecked = _mode == CaptureMode.Freeform;
            ModeWindowBtn.IsChecked = _mode == CaptureMode.Window;
            ModeMonitorBtn.IsChecked = _mode == CaptureMode.Monitor;
            ModeFullBtn.IsChecked = _mode == CaptureMode.FullScreen;

            if (_mode == CaptureMode.Window) TxtModeHint.Text = Loc.Get("Overlay_WindowHint");
            else if (_mode == CaptureMode.Freeform) TxtModeHint.Text = Loc.Get("Overlay_FreeformHint");
            else TxtModeHint.Text = Loc.Get("Overlay_DragHint");
        }

        private void ModeSwitch_Click(object sender, RoutedEventArgs e)
        {
            if (!(sender is ToggleButton btn)) return;
            if (!Enum.TryParse<CaptureMode>(btn.Tag?.ToString(), out var newMode)) return;
            _mode = newMode;
            SyncModeButtons();

            if (_mode == CaptureMode.FullScreen)
            {
                LockSelection(new Rect(0, 0, Width, Height));
            }
            else if (_mode == CaptureMode.Monitor)
            {
                var mon = ScreenCaptureService.GetMonitorBoundsUnderCursor();
                var r = new Rect(
                    (mon.Left - _screen.VirtualLeft) / _dpiX,
                    (mon.Top - _screen.VirtualTop) / _dpiY,
                    mon.Width / _dpiX,
                    mon.Height / _dpiY);
                LockSelection(r);
            }
        }

        private void OnOverlayMouseDown(object sender, MouseButtonEventArgs e)
        {
            if (_selectionLocked) return;
            if (IsClickInsideElement(TopModeBar, e)) return;

            Point pos = e.GetPosition(RootGrid);
            if (_mode == CaptureMode.Window && _hoveredWindow != null)
            {
                var r = WindowBoundsToLogical(_hoveredWindow.Bounds);
                if (r.Width >= 16 && r.Height >= 16)
                {
                    LockSelection(r);
                    return;
                }
            }

            _isSelecting = true;
            _dragStart = pos;
            _freeformPoints.Clear();
            if (_mode == CaptureMode.Freeform)
            {
                _freeformPoints.Add(pos);
                FreeformOutline.Points = new PointCollection(_freeformPoints);
                FreeformOutline.Visibility = Visibility.Visible;
            }
            CaptureMouse();
        }

        private void OnOverlayMouseMove(object sender, MouseEventArgs e)
        {
            if (_selectionLocked) return;
            Point pos = e.GetPosition(RootGrid);

            if (!_isSelecting)
            {
                UpdateLoupe(pos);
                if (_mode == CaptureMode.Window)
                    HighlightWindowUnder(pos);
                return;
            }

            if (_mode == CaptureMode.Freeform)
            {
                if (_freeformPoints.Count == 0 || (pos - _freeformPoints[_freeformPoints.Count - 1]).Length >= 3)
                {
                    _freeformPoints.Add(pos);
                    FreeformOutline.Points = new PointCollection(_freeformPoints);
                }
                UpdateLoupe(pos);
                return;
            }

            Point end = pos;
            if ((Keyboard.Modifiers & ModifierKeys.Shift) == ModifierKeys.Shift)
            {
                double side = Math.Max(Math.Abs(pos.X - _dragStart.X), Math.Abs(pos.Y - _dragStart.Y));
                end = new Point(_dragStart.X + Math.Sign(pos.X - _dragStart.X) * side,
                                _dragStart.Y + Math.Sign(pos.Y - _dragStart.Y) * side);
            }

            var rect = new Rect(_dragStart, end);
            ShowSelectionPreview(rect);
            UpdateLoupe(pos);
        }

        private void OnOverlayMouseUp(object sender, MouseButtonEventArgs e)
        {
            if (!_isSelecting || _selectionLocked) return;
            _isSelecting = false;
            ReleaseMouseCapture();

            if (_mode == CaptureMode.Freeform)
            {
                if (_freeformPoints.Count >= 5)
                {
                    double minX = _freeformPoints.Min(p => p.X);
                    double minY = _freeformPoints.Min(p => p.Y);
                    double maxX = _freeformPoints.Max(p => p.X);
                    double maxY = _freeformPoints.Max(p => p.Y);
                    var bounds = new Rect(minX, minY, Math.Max(16, maxX - minX), Math.Max(16, maxY - minY));
                    LockSelection(bounds);
                }
                return;
            }

            Point pos = e.GetPosition(RootGrid);
            if ((Keyboard.Modifiers & ModifierKeys.Shift) == ModifierKeys.Shift)
            {
                double side = Math.Max(Math.Abs(pos.X - _dragStart.X), Math.Abs(pos.Y - _dragStart.Y));
                pos = new Point(_dragStart.X + Math.Sign(pos.X - _dragStart.X) * side,
                                _dragStart.Y + Math.Sign(pos.Y - _dragStart.Y) * side);
            }

            var rect = new Rect(_dragStart, pos);
            if (rect.Width >= 10 && rect.Height >= 10)
            {
                LockSelection(rect);
            }
        }

        private void HighlightWindowUnder(Point logicalPos)
        {
            int physX = _screen.VirtualLeft + (int)Math.Round(logicalPos.X * _dpiX);
            int physY = _screen.VirtualTop + (int)Math.Round(logicalPos.Y * _dpiY);

            var found = _windows.FirstOrDefault(w =>
                physX >= w.Bounds.Left && physX <= w.Bounds.Right &&
                physY >= w.Bounds.Top && physY <= w.Bounds.Bottom);

            _hoveredWindow = found;
            if (found != null)
            {
                var r = WindowBoundsToLogical(found.Bounds);
                ShowSelectionPreview(r, found.Title);
            }
        }

        private Rect WindowBoundsToLogical(NativeMethods.RECT b)
        {
            double x = Math.Max(0, (b.Left - _screen.VirtualLeft) / _dpiX);
            double y = Math.Max(0, (b.Top - _screen.VirtualTop) / _dpiY);
            double r = Math.Min(Width, (b.Right - _screen.VirtualLeft) / _dpiX);
            double bt = Math.Min(Height, (b.Bottom - _screen.VirtualTop) / _dpiY);
            return new Rect(x, y, Math.Max(0, r - x), Math.Max(0, bt - y));
        }

        private void ShowSelectionPreview(Rect rect, string labelOverride = null)
        {
            UpdateDimVeil(rect);
            SelectionRectOutline.Visibility = _mode == CaptureMode.Circular ? Visibility.Collapsed : Visibility.Visible;
            SelectionEllipseOutline.Visibility = _mode == CaptureMode.Circular ? Visibility.Visible : Visibility.Collapsed;

            var outline = _mode == CaptureMode.Circular ? (FrameworkElement)SelectionEllipseOutline : SelectionRectOutline;
            Canvas.SetLeft(outline, rect.X);
            Canvas.SetTop(outline, rect.Y);
            outline.Width = rect.Width;
            outline.Height = rect.Height;

            int pw = Math.Max(1, (int)Math.Round(rect.Width * _dpiX));
            int ph = Math.Max(1, (int)Math.Round(rect.Height * _dpiY));
            TxtSelectionInfo.Text = string.IsNullOrEmpty(labelOverride) ? $"{pw} × {ph} px" : $"{labelOverride}  ({pw} × {ph} px)";
            InfoPill.Visibility = Visibility.Visible;
            Canvas.SetLeft(InfoPill, Math.Max(8, rect.X));
            Canvas.SetTop(InfoPill, rect.Y >= 36 ? rect.Y - 32 : rect.Y + 8);
        }

        private void UpdateDimVeil(Rect cutout)
        {
            var full = new RectangleGeometry(new Rect(0, 0, Math.Max(1, Width), Math.Max(1, Height)));
            if (cutout.IsEmpty || cutout.Width < 2 || cutout.Height < 2)
            {
                DimVeil.Data = full;
                return;
            }
            Geometry hole = _mode == CaptureMode.Circular
                ? (Geometry)new EllipseGeometry(cutout)
                : new RectangleGeometry(cutout);
            DimVeil.Data = new CombinedGeometry(GeometryCombineMode.Exclude, full, hole);
        }

        private void UpdateLoupe(Point pos)
        {
            if (_screen.PhysicalBitmap == null) return;
            int px = Math.Max(0, Math.Min(_screen.VirtualWidth - 1, (int)Math.Round(pos.X * _dpiX)));
            int py = Math.Max(0, Math.Min(_screen.VirtualHeight - 1, (int)Math.Round(pos.Y * _dpiY)));

            try
            {
                var pixel = _screen.PhysicalBitmap.GetPixel(px, py);
                _lastPixelHex = $"#{pixel.R:X2}{pixel.G:X2}{pixel.B:X2}";
                LoupeColorDot.Background = new SolidColorBrush(Color.FromRgb(pixel.R, pixel.G, pixel.B));
                TxtLoupeInfo.Text = $"{px},{py} {_lastPixelHex}";

                int half = 9;
                int rx = Math.Max(0, Math.Min(_screen.VirtualWidth - half * 2, px - half));
                int ry = Math.Max(0, Math.Min(_screen.VirtualHeight - half * 2, py - half));
                var cropped = new CroppedBitmap(_screen.WpfBitmap, new Int32Rect(rx, ry, Math.Min(half * 2, _screen.VirtualWidth - rx), Math.Min(half * 2, _screen.VirtualHeight - ry)));
                LoupeImage.Source = cropped;

                double lx = pos.X + 24;
                double ly = pos.Y + 24;
                if (lx + 150 > Width) lx = pos.X - 160;
                if (ly + 165 > Height) ly = pos.Y - 175;
                Canvas.SetLeft(LoupeCard, Math.Max(8, lx));
                Canvas.SetTop(LoupeCard, Math.Max(8, ly));
                LoupeCard.Visibility = Visibility.Visible;
            }
            catch { }
        }

        private void LockSelection(Rect logicalRect)
        {
            _selectionLocked = true;
            _selectedLogicalRect = logicalRect;
            Cursor = Cursors.Arrow;

            TopModeBar.Visibility = Visibility.Collapsed;
            LoupeCard.Visibility = Visibility.Collapsed;
            FreeformOutline.Visibility = Visibility.Collapsed;
            ShowSelectionPreview(logicalRect);

            var physRect = new Drawing.Rectangle(
                Math.Max(0, (int)Math.Round(logicalRect.X * _dpiX)),
                Math.Max(0, (int)Math.Round(logicalRect.Y * _dpiY)),
                Math.Max(1, (int)Math.Round(logicalRect.Width * _dpiX)),
                Math.Max(1, (int)Math.Round(logicalRect.Height * _dpiY)));

            List<Point> localFreeform = null;
            if (_mode == CaptureMode.Freeform && _freeformPoints.Count >= 3)
            {
                localFreeform = _freeformPoints
                    .Select(p => new Point((p.X - logicalRect.X) * _dpiX, (p.Y - logicalRect.Y) * _dpiY))
                    .ToList();
            }

            using (var croppedBmp = ScreenCaptureService.CropBitmap(_screen.PhysicalBitmap, physRect, _mode, localFreeform))
            {
                var wpfCropped = ScreenCaptureService.ToBitmapSource(croppedBmp);
                AnnotCanvas.ClipMode = _mode;
                AnnotCanvas.FreeformClipPolygon = localFreeform;
                AnnotCanvas.SetBaseImage(wpfCropped, _initialStepStart);
                AnnotCanvas.Width = logicalRect.Width;
                AnnotCanvas.Height = logicalRect.Height;
            }

            AnnotationFrame.CornerRadius = _mode == CaptureMode.Circular ? new CornerRadius(Math.Min(logicalRect.Width, logicalRect.Height) / 2.0) : new CornerRadius(0);
            Canvas.SetLeft(AnnotationFrame, logicalRect.X - 2);
            Canvas.SetTop(AnnotationFrame, logicalRect.Y - 2);
            AnnotationHostLayer.Visibility = Visibility.Visible;

            PositionFloatingToolbar(logicalRect);
            ToolbarLayer.Visibility = Visibility.Visible;
            SyncStepTextBox();
        }

        private void PositionFloatingToolbar(Rect rect)
        {
            FloatingToolbar.Measure(new Size(double.PositiveInfinity, double.PositiveInfinity));
            double tbW = FloatingToolbar.DesiredSize.Width > 0 ? FloatingToolbar.DesiredSize.Width : 740;
            double tbH = FloatingToolbar.DesiredSize.Height > 0 ? FloatingToolbar.DesiredSize.Height : 84;

            double x = rect.Right - tbW;
            if (x < 12) x = Math.Max(12, rect.X);
            if (x + tbW > Width - 12) x = Math.Max(12, Width - tbW - 12);

            double y = rect.Bottom + 12;
            if (y + tbH > Height - 12)
                y = rect.Top - tbH - 12;
            if (y < 12)
                y = Math.Max(12, rect.Bottom - tbH - 12);

            Canvas.SetLeft(FloatingToolbar, x);
            Canvas.SetTop(FloatingToolbar, y);
        }

        private void OnOverlayKeyDown(object sender, KeyEventArgs e)
        {
            if (e.Key == Key.Escape)
            {
                Cancel_Click(null, null);
                e.Handled = true;
            }
            else if (!_selectionLocked && e.Key == Key.C)
            {
                try { Clipboard.SetText(_lastPixelHex); } catch { }
                e.Handled = true;
            }
            else if (_selectionLocked && e.Key == Key.Enter && !(Keyboard.FocusedElement is TextBox))
            {
                Copy_Click(null, null);
                e.Handled = true;
            }
            else if (_selectionLocked && e.Key == Key.C && (Keyboard.Modifiers & ModifierKeys.Control) != 0 && !(Keyboard.FocusedElement is TextBox))
            {
                Copy_Click(null, null);
                e.Handled = true;
            }
            else if (_selectionLocked && e.Key == Key.S && (Keyboard.Modifiers & ModifierKeys.Control) != 0)
            {
                Save_Click(null, null);
                e.Handled = true;
            }
            else if (_selectionLocked && e.Key == Key.Z && (Keyboard.Modifiers & ModifierKeys.Control) != 0)
            {
                AnnotCanvas.Undo();
                e.Handled = true;
            }
            else if (_selectionLocked && e.Key == Key.Y && (Keyboard.Modifiers & ModifierKeys.Control) != 0)
            {
                AnnotCanvas.Redo();
                e.Handled = true;
            }
        }

        private static bool IsClickInsideElement(FrameworkElement element, MouseButtonEventArgs e)
        {
            if (element.Visibility != Visibility.Visible) return false;
            Point pt = e.GetPosition(element);
            return pt.X >= 0 && pt.Y >= 0 && pt.X <= element.ActualWidth && pt.Y <= element.ActualHeight;
        }

        private void SyncStepTextBox()
        {
            _updatingStepBox = true;
            TxtStepNum.Text = AnnotCanvas.StepCounter.NextNumber.ToString();
            _updatingStepBox = false;
        }

        private void Tool_Click(object sender, RoutedEventArgs e)
        {
            if (!(sender is ToggleButton clicked)) return;
            foreach (var btn in new[] { BtnSelect, BtnSpotlight, BtnBlur, BtnPixelate, BtnArrow, BtnRect, BtnEllipse, BtnLine, BtnPen, BtnHighlight, BtnText, BtnStep })
                btn.IsChecked = ReferenceEquals(btn, clicked);
            if (Enum.TryParse<AnnotationTool>(clicked.Tag?.ToString(), out var tool))
                AnnotCanvas.CurrentTool = tool;
        }

        private void Thickness_Click(object sender, RoutedEventArgs e)
        {
            if (sender is Button b && double.TryParse(b.Tag?.ToString(), out double t))
                AnnotCanvas.CurrentThickness = t;
        }

        private void BeautyFrame_Click(object sender, RoutedEventArgs e)
        {
            AnnotCanvas.AddPresentationFrame = BtnBeautyFrame.IsChecked == true;
        }

        private void Watermark_Click(object sender, RoutedEventArgs e)
        {
            AnnotCanvas.WatermarkText = BtnWatermark.IsChecked == true
                ? AppSettings.ExpandWatermark(ConfigStore.Effective.WatermarkTemplate)
                : null;
        }

        private void StepMinus_Click(object sender, RoutedEventArgs e) => AnnotCanvas.SetNextStepNumber(AnnotCanvas.StepCounter.NextNumber - 1);
        private void StepPlus_Click(object sender, RoutedEventArgs e) => AnnotCanvas.SetNextStepNumber(AnnotCanvas.StepCounter.NextNumber + 1);
        private void StepReset_Click(object sender, RoutedEventArgs e) => AnnotCanvas.ResetStepNumber(_initialStepStart);

        private void TxtStepNum_TextChanged(object sender, TextChangedEventArgs e)
        {
            if (_updatingStepBox) return;
            if (int.TryParse(TxtStepNum.Text, out int val) && val >= 1 && val <= 999)
                AnnotCanvas.SetNextStepNumber(val);
        }

        private void Undo_Click(object sender, RoutedEventArgs e) => AnnotCanvas.Undo();
        private void Redo_Click(object sender, RoutedEventArgs e) => AnnotCanvas.Redo();

        private async void Ocr_Click(object sender, RoutedEventArgs e)
        {
            BtnOcr.IsEnabled = false;
            try
            {
                var img = AnnotCanvas.ExportRenderedBitmap();
                string text = await OcrService.ExtractTextAsync(img);
                if (string.IsNullOrWhiteSpace(text))
                {
                    MessageBox.Show(this, Loc.Get("Editor_OcrEmpty"), Loc.Get("Editor_OcrTitle"), MessageBoxButton.OK, MessageBoxImage.Information);
                }
                else
                {
                    Clipboard.SetText(text);
                    MessageBox.Show(this, text, Loc.Get("Editor_OcrTitle"), MessageBoxButton.OK, MessageBoxImage.Information);
                }
            }
            finally
            {
                BtnOcr.IsEnabled = true;
            }
        }

        private void Pin_Click(object sender, RoutedEventArgs e)
        {
            ResultBitmap = AnnotCanvas.ExportRenderedBitmap();
            ResultAction = CaptureResultAction.Pin;
            Close();
        }

        private void OpenEditor_Click(object sender, RoutedEventArgs e)
        {
            ResultBitmap = AnnotCanvas.ExportRenderedBitmap();
            ResultAction = CaptureResultAction.OpenEditor;
            Close();
        }

        private void Save_Click(object sender, RoutedEventArgs e)
        {
            var img = AnnotCanvas.ExportRenderedBitmap();
            var dlg = new SaveFileDialog
            {
                Filter = "PNG Image (*.png)|*.png|JPEG Image (*.jpg)|*.jpg|Bitmap (*.bmp)|*.bmp",
                FileName = ScreenCaptureService.BuildFileName(ConfigStore.Effective.FileNamePattern)
            };
            Topmost = false;
            if (dlg.ShowDialog(this) == true)
            {
                SavedPath = ScreenCaptureService.SaveBitmap(img, dlg.FileName);
                ResultBitmap = img;
                ResultAction = CaptureResultAction.Save;
                Close();
            }
            else
            {
                Topmost = true;
            }
        }

        private void Copy_Click(object sender, RoutedEventArgs e)
        {
            ResultBitmap = AnnotCanvas.ExportRenderedBitmap();
            ResultAction = CaptureResultAction.Copy;
            Close();
        }

        private void Cancel_Click(object sender, RoutedEventArgs e)
        {
            ResultBitmap = null;
            ResultAction = CaptureResultAction.None;
            Close();
        }
    }
}
