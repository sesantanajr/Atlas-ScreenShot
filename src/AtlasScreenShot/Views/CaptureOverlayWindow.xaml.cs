using System;
using System.Collections.Generic;
using System.Linq;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Controls.Primitives;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using Atlas.ScreenShot.Core;
using Atlas.ScreenShot.Localization;
using CaptureMode = Atlas.ScreenShot.Core.CaptureMode;
using Microsoft.Win32;

namespace Atlas.ScreenShot.Views
{
    public enum CaptureResultAction
    {
        None,
        Copy,
        Save,
        SaveAndCopy,
        Pin,
        OpenEditor,
        QuickOcr
    }

    public partial class CaptureOverlayWindow : Window
    {
        // Curated harmonious 9-color studio palette
        private static readonly string[] Palette = { "#F43F5E", "#FB923C", "#FACC15", "#10B981", "#06B6D4", "#3B82F6", "#8B5CF6", "#F8FAFC", "#1E293B" };

        private readonly CapturedScreenData _screen;
        private readonly int _initialStepStart;
        private readonly List<NativeMethods.WindowSnapshotInfo> _windows;
        private readonly List<Tuple<string, Border>> _swatchBorders = new List<Tuple<string, Border>>();
        private readonly bool _isDemoSnapshot;
        private readonly bool _autoLockLastRegion;

        private CaptureMode _mode;
        private bool _quickOcrMode;
        private bool _isSelecting;
        private bool _selectionLocked;
        private string _activeResizeHandle;
        private bool _isPanningLockedCrop;
        private Rect _resizeOriginalRect;
        private Point _resizeStartPoint;
        private bool _showLoupe = true;
        private bool _showCrosshair = true;
        private Point _dragStart;
        private Point _lastDragPos;
        private Rect _selectedLogicalRect;
        private readonly List<Point> _freeformPoints = new List<Point>();
        private NativeMethods.WindowSnapshotInfo _hoveredWindow;
        private NativeMethods.MonitorDescriptor _hoveredMonitor;
        private string _lastPixelHex = "#0D1117";
        private bool _updatingStepBox;
        private double _scaleX = 1.0;
        private double _scaleY = 1.0;
        private int _lastTopBarMonitorIndex = -1;

        public BitmapSource ResultBitmap { get; private set; }
        public CaptureMode FinalCaptureMode => _mode;
        public CaptureResultAction ResultAction { get; private set; } = CaptureResultAction.None;
        public string SavedPath { get; private set; }
        public Rect FinalSelectedLogicalRect => _selectedLogicalRect;

        public CaptureOverlayWindow(CapturedScreenData screen, CaptureMode initialMode, int stepStartNumber, bool isDemoSnapshot = false, bool quickOcrMode = false, bool autoLockLastRegion = false)
        {
            InitializeComponent();
            _screen = screen;
            _mode = initialMode;
            _quickOcrMode = quickOcrMode;
            _autoLockLastRegion = autoLockLastRegion;
            _initialStepStart = AppSettings.ClampStepStart(stepStartNumber);
            _isDemoSnapshot = isDemoSnapshot;
            _windows = isDemoSnapshot ? new List<NativeMethods.WindowSnapshotInfo>() : NativeMethods.EnumerateVisibleWindows(IntPtr.Zero);

            BackdropImage.Source = screen.WpfBitmap;
            BuildColorSwatches();

            var eff = ConfigStore.Effective;
            _showLoupe = isDemoSnapshot || eff.ShowMagnifierLoupe;
            _showCrosshair = isDemoSnapshot || eff.ShowCrosshairGuides;
            ApplySelectionAccentTheme(eff.AccentColor);

            AnnotCanvas.CurrentColorHex = eff.StrokeColor == "#EF4444" ? "#F43F5E" : eff.StrokeColor;
            AnnotCanvas.CurrentThickness = eff.StrokeThickness;
            AnnotCanvas.DimOpacity = eff.DimOpacity;
            AnnotCanvas.BlurStrength = eff.BlurStrength;
            AnnotCanvas.AddPresentationFrame = eff.BeautyFrameByDefault;
            AnnotCanvas.WatermarkText = eff.EnableWatermark ? AppSettings.ExpandWatermark(eff.WatermarkTemplate) : null;
            BtnBeautyFrame.IsChecked = eff.BeautyFrameByDefault;
            BtnWatermark.IsChecked = eff.EnableWatermark;
            BtnWatermark.IsEnabled = !PolicyManager.IsSettingLocked("EnforceWatermark");
            AnnotCanvas.StateChanged += SyncStepTextBox;

            HighlightActiveSwatch(AnnotCanvas.CurrentColorHex);
            SyncThicknessButtons(AnnotCanvas.CurrentThickness);

            BtnOcr.Visibility = eff.DisableOcr ? Visibility.Collapsed : Visibility.Visible;
            if (BtnQr != null) BtnQr.Visibility = eff.DisableQrScanner ? Visibility.Collapsed : Visibility.Visible;
            ModeOcrBtn.Visibility = eff.DisableOcr ? Visibility.Collapsed : Visibility.Visible;
            ModeOcrBtn.IsChecked = _quickOcrMode;
            BtnPin.Visibility = eff.DisablePinToScreen ? Visibility.Collapsed : Visibility.Visible;
            if (BtnSave != null) BtnSave.Visibility = eff.DisableSaveToDisk ? Visibility.Collapsed : Visibility.Visible;
            if (TxtHudDelay != null) TxtHudDelay.Text = $"{eff.DefaultDelaySeconds}s";
            if (!isDemoSnapshot && BtnHudLastRegion != null && App.CurrentApp != null && !App.CurrentApp.LastCapturedLogicalRect.IsEmpty)
                BtnHudLastRegion.Visibility = Visibility.Visible;

            SyncModeButtons();

            if (!isDemoSnapshot)
            {
                MultiMonitorHelper.PinWindowToVirtualScreen(this, _screen);
                Loaded += OnOverlayLoaded;
                SizeChanged += (s, e) => RefreshScaleFactors();
                MouseLeftButtonDown += OnOverlayMouseDown;
                MouseMove += OnOverlayMouseMove;
                MouseLeftButtonUp += OnOverlayMouseUp;
                KeyDown += OnOverlayKeyDown;
            }
        }

        private double LogicalViewportWidth => RootGrid.ActualWidth > 10 ? RootGrid.ActualWidth : (Width > 10 ? Width : _screen.VirtualWidth);
        private double LogicalViewportHeight => RootGrid.ActualHeight > 10 ? RootGrid.ActualHeight : (Height > 10 ? Height : _screen.VirtualHeight);

        private void RefreshScaleFactors()
        {
            if (_isDemoSnapshot)
            {
                _scaleX = 1.0;
                _scaleY = 1.0;
                return;
            }

            double fbX = 1.0, fbY = 1.0;
            var src = PresentationSource.FromVisual(this);
            if (src?.CompositionTarget != null)
            {
                fbX = src.CompositionTarget.TransformToDevice.M11;
                fbY = src.CompositionTarget.TransformToDevice.M22;
            }

            MultiMonitorHelper.ComputeScaleFactors(
                RootGrid.ActualWidth,
                RootGrid.ActualHeight,
                _screen.VirtualWidth,
                _screen.VirtualHeight,
                fbX,
                fbY,
                out _scaleX,
                out _scaleY);
        }

        private void ApplySelectionAccentTheme(string accentHex)
        {
            var col = AnnotationRenderer.ParseColor(accentHex, Color.FromRgb(59, 130, 246));
            var stroke = new SolidColorBrush(col);
            SelectionRectOutline.Stroke = stroke;
            SelectionEllipseOutline.Stroke = stroke;
            FreeformOutline.Stroke = stroke;
            AnnotationFrame.BorderBrush = stroke;
            foreach (var h in new[] { HandleNW, HandleN, HandleNE, HandleE, HandleSE, HandleS, HandleSW, HandleW })
                h.Stroke = stroke;
        }

        private void OnOverlayLoaded(object sender, RoutedEventArgs e)
        {
            RefreshScaleFactors();
            UpdateDimVeil(Rect.Empty);

            Point cursorLogical = GetCurrentCursorLogicalPosition();
            PositionTopModeBarForPoint(cursorLogical, force: true);

            Activate();
            Focus();

            if (_autoLockLastRegion && TrySnapToLastCapturedRegion())
                return;

            if (_mode == CaptureMode.FullScreen)
            {
                LockSelection(new Rect(0, 0, LogicalViewportWidth, LogicalViewportHeight));
            }
            else if (_mode == CaptureMode.Monitor)
            {
                if (_screen.Monitors == null || _screen.Monitors.Count <= 1)
                {
                    var mon = ScreenCaptureService.GetMonitorBoundsUnderCursor();
                    var r = MultiMonitorHelper.PhysicalToLogicalRect(
                        new NativeMethods.RECT { Left = mon.Left, Top = mon.Top, Right = mon.Right, Bottom = mon.Bottom },
                        _screen.VirtualLeft, _screen.VirtualTop, _scaleX, _scaleY, LogicalViewportWidth, LogicalViewportHeight);
                    LockSelection(r);
                }
                else
                {
                    HighlightMonitorUnder(cursorLogical);
                }
            }
        }

        private Point GetCurrentCursorLogicalPosition()
        {
            if (NativeMethods.GetCursorPos(out var pt))
            {
                double lx = (pt.X - _screen.VirtualLeft) / Math.Max(0.01, _scaleX);
                double ly = (pt.Y - _screen.VirtualTop) / Math.Max(0.01, _scaleY);
                return new Point(Math.Max(0, Math.Min(LogicalViewportWidth, lx)), Math.Max(0, Math.Min(LogicalViewportHeight, ly)));
            }
            return new Point(LogicalViewportWidth / 2.0, LogicalViewportHeight / 2.0);
        }

        private void PositionTopModeBarForPoint(Point logicalPt, bool force = false)
        {
            var monRect = MultiMonitorHelper.GetMonitorLogicalBoundsForPoint(
                logicalPt,
                _screen.Monitors,
                _screen.VirtualLeft,
                _screen.VirtualTop,
                _scaleX,
                _scaleY,
                LogicalViewportWidth,
                LogicalViewportHeight,
                out var mon);

            int monIdx = mon?.Index ?? 0;
            if (!force && monIdx == _lastTopBarMonitorIndex) return;
            _lastTopBarMonitorIndex = monIdx;

            TopModeBar.Measure(new Size(double.PositiveInfinity, double.PositiveInfinity));
            double barW = TopModeBar.DesiredSize.Width > 10 ? TopModeBar.DesiredSize.Width : 660;
            double barH = TopModeBar.DesiredSize.Height > 10 ? TopModeBar.DesiredSize.Height : 82;

            double desiredX = monRect.Left + (monRect.Width - barW) / 2.0;
            double desiredY = monRect.Top + 20.0;
            var clamped = MultiMonitorHelper.ClampPopupToMonitor(desiredX, desiredY, barW, barH, monRect, 12.0);
            Canvas.SetLeft(TopModeBar, clamped.X);
            Canvas.SetTop(TopModeBar, clamped.Y);
        }

        /// <summary>Used by SnapshotRunner to render the exact Pre-Selection Capture HUD + Circular Optical Loupe.</summary>
        internal void ConfigureDemoPreSelectionHud(Point simulatedCursor, Rect activeDragPreview)
        {
            _scaleX = 1.0;
            _scaleY = 1.0;
            Width = _screen.VirtualWidth;
            Height = _screen.VirtualHeight;
            _selectionLocked = false;
            TopModeBar.Visibility = Visibility.Visible;
            AnnotationHostLayer.Visibility = Visibility.Collapsed;
            ToolbarLayer.Visibility = Visibility.Collapsed;
            PositionTopModeBarForPoint(simulatedCursor, force: true);
            if (!activeDragPreview.IsEmpty)
                ShowSelectionPreview(activeDragPreview);
            else
                UpdateDimVeil(Rect.Empty);
            UpdateCrosshairGuides(simulatedCursor);
            UpdateLoupe(simulatedCursor);
        }

        /// <summary>Used by SnapshotRunner to produce real CI screenshots of the active overlay with annotations.</summary>
        internal void ConfigureDemoSnapshot(Rect selectionRect, List<AnnotationItem> demoItems, int displayNextStep)
        {
            _scaleX = 1.0;
            _scaleY = 1.0;
            Width = _screen.VirtualWidth;
            Height = _screen.VirtualHeight;
            LockSelection(selectionRect);
            foreach (var item in demoItems)
                AnnotCanvas.AddItemProgrammatically(item);
            AnnotCanvas.SetNextStepNumber(displayNextStep);
            foreach (var b in GetAllToolButtons())
                b.IsChecked = ReferenceEquals(b, BtnStep);
            SyncStepTextBox();
        }

        private ToggleButton[] GetAllToolButtons() => new[]
        {
            BtnSelect, BtnSpotlight, BtnBlur, BtnPixelate,
            BtnArrow, BtnRect, BtnEllipse, BtnLine, BtnMeasure, BtnPen, BtnHighlight, BtnText, BtnStep
        };

        private void BuildColorSwatches()
        {
            ColorSwatches.Children.Clear();
            _swatchBorders.Clear();
            foreach (var hex in Palette)
            {
                var dotBorder = new Border
                {
                    Width = 17,
                    Height = 17,
                    CornerRadius = new CornerRadius(8.5),
                    Background = new SolidColorBrush(AnnotationRenderer.ParseColor(hex, Colors.Red)),
                    BorderBrush = new SolidColorBrush(Color.FromArgb(110, 255, 255, 255)),
                    BorderThickness = new Thickness(1)
                };

                var btn = new Button
                {
                    Width = 24,
                    Height = 24,
                    Margin = new Thickness(1.5, 0, 1.5, 0),
                    Tag = hex,
                    Cursor = Cursors.Hand,
                    Background = Brushes.Transparent,
                    BorderThickness = new Thickness(0),
                    Content = dotBorder
                };
                var ct = new ControlTemplate(typeof(Button));
                var cp = new FrameworkElementFactory(typeof(ContentPresenter));
                cp.SetValue(HorizontalAlignmentProperty, HorizontalAlignment.Center);
                cp.SetValue(VerticalAlignmentProperty, VerticalAlignment.Center);
                ct.VisualTree = cp;
                btn.Template = ct;
                btn.Click += (s, e) =>
                {
                    string chosen = (string)((Button)s).Tag;
                    AnnotCanvas.CurrentColorHex = chosen;
                    HighlightActiveSwatch(chosen);
                };
                _swatchBorders.Add(Tuple.Create(hex, dotBorder));
                ColorSwatches.Children.Add(btn);
            }
        }

        private void HighlightActiveSwatch(string activeHex)
        {
            foreach (var pair in _swatchBorders)
            {
                bool active = string.Equals(pair.Item1, activeHex, StringComparison.OrdinalIgnoreCase);
                pair.Item2.Width = active ? 21 : 16;
                pair.Item2.Height = active ? 21 : 16;
                pair.Item2.CornerRadius = new CornerRadius(active ? 10.5 : 8);
                pair.Item2.BorderBrush = active ? Brushes.White : new SolidColorBrush(Color.FromArgb(110, 255, 255, 255));
                pair.Item2.BorderThickness = new Thickness(active ? 2.2 : 1.0);
            }
        }

        private void SyncThicknessButtons(double thickness)
        {
            BtnThickS.IsChecked = thickness <= 2.5;
            BtnThickM.IsChecked = thickness > 2.5 && thickness <= 5.5;
            BtnThickL.IsChecked = thickness > 5.5;
        }

        private void SyncModeButtons()
        {
            ModeRegionBtn.IsChecked = _mode == CaptureMode.Region;
            ModeCircularBtn.IsChecked = _mode == CaptureMode.Circular;
            ModeFreeformBtn.IsChecked = _mode == CaptureMode.Freeform;
            ModeWindowBtn.IsChecked = _mode == CaptureMode.Window;
            ModeMonitorBtn.IsChecked = _mode == CaptureMode.Monitor;
            ModeFullBtn.IsChecked = _mode == CaptureMode.FullScreen;
            ModeOcrBtn.IsChecked = _quickOcrMode;

            if (_quickOcrMode) TxtModeHint.Text = Loc.Get("Overlay_QuickOcrHint");
            else if (_mode == CaptureMode.Window) TxtModeHint.Text = Loc.Get("Overlay_WindowHint");
            else if (_mode == CaptureMode.Freeform) TxtModeHint.Text = Loc.Get("Overlay_FreeformHint");
            else if (_mode == CaptureMode.Monitor && _screen.Monitors != null && _screen.Monitors.Count > 1) TxtModeHint.Text = Loc.Get("Overlay_MonitorHint");
            else TxtModeHint.Text = Loc.Get("Overlay_DragHint");
        }

        private void ModeOcr_Click(object sender, RoutedEventArgs e)
        {
            _quickOcrMode = ModeOcrBtn.IsChecked == true;
            if (_quickOcrMode) _mode = CaptureMode.Region;
            SyncModeButtons();
        }

        private void ModeSwitch_Click(object sender, RoutedEventArgs e)
        {
            if (!(sender is ToggleButton btn)) return;
            if (!Enum.TryParse<CaptureMode>(btn.Tag?.ToString(), out var newMode)) return;
            _mode = newMode;
            SyncModeButtons();
            RefreshScaleFactors();

            if (_mode == CaptureMode.FullScreen)
            {
                LockSelection(new Rect(0, 0, LogicalViewportWidth, LogicalViewportHeight));
            }
            else if (_mode == CaptureMode.Monitor)
            {
                if (_screen.Monitors == null || _screen.Monitors.Count <= 1)
                {
                    var mon = ScreenCaptureService.GetMonitorBoundsUnderCursor();
                    var r = MultiMonitorHelper.PhysicalToLogicalRect(
                        new NativeMethods.RECT { Left = mon.Left, Top = mon.Top, Right = mon.Right, Bottom = mon.Bottom },
                        _screen.VirtualLeft, _screen.VirtualTop, _scaleX, _scaleY, LogicalViewportWidth, LogicalViewportHeight);
                    LockSelection(r);
                }
                else
                {
                    HighlightMonitorUnder(GetCurrentCursorLogicalPosition());
                }
            }
            else
            {
                HideSelectionChrome();
                UpdateDimVeil(Rect.Empty);
                // Window mode: highlight the window under the cursor right away, not only after the mouse moves
                if (_mode == CaptureMode.Window) HighlightWindowUnder(GetCurrentCursorLogicalPosition());
            }
        }

        private void CycleHudDelay_Click(object sender, RoutedEventArgs e)
        {
            if (PolicyManager.IsSettingLocked("DefaultDelaySeconds")) return;
            int cur = ConfigStore.UserSettings.DefaultDelaySeconds;
            int next = cur == 0 ? 3 : cur == 3 ? 5 : 0;
            ConfigStore.UserSettings.DefaultDelaySeconds = next;
            ConfigStore.Save(raiseEvent: false);
            if (TxtHudDelay != null) TxtHudDelay.Text = $"{next}s";
        }

        private void CopyHoverColor_Click(object sender, RoutedEventArgs e)
        {
            if (ClipboardHelper.TrySetText(_lastPixelHex))
                TxtModeHint.Text = Loc.Format("ColorPicker_Copied", _lastPixelHex);
        }

        private void HudLastRegion_Click(object sender, RoutedEventArgs e)
        {
            TrySnapToLastCapturedRegion();
        }

        private bool TrySnapToLastCapturedRegion()
        {
            var last = App.CurrentApp?.LastCapturedLogicalRect ?? Rect.Empty;
            if (last.IsEmpty || last.Width < 10 || last.Height < 10) return false;

            double x = Math.Max(0, Math.Min(LogicalViewportWidth - 16, last.X));
            double y = Math.Max(0, Math.Min(LogicalViewportHeight - 16, last.Y));
            double w = Math.Max(16, Math.Min(LogicalViewportWidth - x, last.Width));
            double h = Math.Max(16, Math.Min(LogicalViewportHeight - y, last.Height));
            _mode = CaptureMode.Region;
            SyncModeButtons();
            LockSelection(new Rect(x, y, w, h));
            return true;
        }

        private void Reselect_Click(object sender, RoutedEventArgs e)
        {
            _selectionLocked = false;
            _isSelecting = false;
            _activeResizeHandle = null;
            HandlesCanvas.IsHitTestVisible = false;
            _freeformPoints.Clear();
            Cursor = Cursors.Cross;

            if (_mode == CaptureMode.FullScreen)
                _mode = CaptureMode.Region;
            SyncModeButtons();

            AnnotationHostLayer.Visibility = Visibility.Collapsed;
            ToolbarLayer.Visibility = Visibility.Collapsed;
            HideSelectionChrome();
            UpdateDimVeil(Rect.Empty);
            TopModeBar.Visibility = Visibility.Visible;
            PositionTopModeBarForPoint(GetCurrentCursorLogicalPosition(), force: true);
        }

        private void HideSelectionChrome()
        {
            _hoveredWindow = null; // the next mouse move highlights the window under the cursor again
            SelectionRectOutline.Visibility = Visibility.Collapsed;
            SelectionEllipseOutline.Visibility = Visibility.Collapsed;
            FreeformOutline.Visibility = Visibility.Collapsed;
            InfoPill.Visibility = Visibility.Collapsed;
            SetHandlesVisibility(Visibility.Collapsed);
        }

        private void SetHandlesVisibility(Visibility v)
        {
            HandleNW.Visibility = v;
            HandleN.Visibility = v;
            HandleNE.Visibility = v;
            HandleE.Visibility = v;
            HandleSE.Visibility = v;
            HandleS.Visibility = v;
            HandleSW.Visibility = v;
            HandleW.Visibility = v;
        }

        private void UpdateSelectionHandles(Rect rect)
        {
            if (_mode == CaptureMode.Circular || _mode == CaptureMode.Freeform || rect.Width < 20 || rect.Height < 20)
            {
                SetHandlesVisibility(Visibility.Collapsed);
                return;
            }
            SetHandlesVisibility(Visibility.Visible);
            void Place(FrameworkElement h, double cx, double cy)
            {
                Canvas.SetLeft(h, cx - 5.5);
                Canvas.SetTop(h, cy - 5.5);
            }
            Place(HandleNW, rect.Left, rect.Top);
            Place(HandleN, rect.Left + rect.Width / 2.0, rect.Top);
            Place(HandleNE, rect.Right, rect.Top);
            Place(HandleE, rect.Right, rect.Top + rect.Height / 2.0);
            Place(HandleSE, rect.Right, rect.Bottom);
            Place(HandleS, rect.Left + rect.Width / 2.0, rect.Bottom);
            Place(HandleSW, rect.Left, rect.Bottom);
            Place(HandleW, rect.Left, rect.Top + rect.Height / 2.0);
        }

        private void ResizeHandle_MouseDown(object sender, MouseButtonEventArgs e)
        {
            if (!_selectionLocked || !(sender is FrameworkElement handle)) return;
            _activeResizeHandle = handle.Tag?.ToString();
            if (string.IsNullOrEmpty(_activeResizeHandle)) return;

            _resizeOriginalRect = _selectedLogicalRect;
            _resizeStartPoint = e.GetPosition(RootGrid);
            handle.CaptureMouse();
            e.Handled = true;
        }

        private void ApplyLockedCropAdjustment(Rect newRect)
        {
            double clampedX = Math.Max(0, Math.Min(LogicalViewportWidth - 16, newRect.X));
            double clampedY = Math.Max(0, Math.Min(LogicalViewportHeight - 16, newRect.Y));
            double clampedW = Math.Max(16, Math.Min(LogicalViewportWidth - clampedX, newRect.Width));
            double clampedH = Math.Max(16, Math.Min(LogicalViewportHeight - clampedY, newRect.Height));
            var adjusted = new Rect(clampedX, clampedY, clampedW, clampedH);

            double dx = _selectedLogicalRect.X - adjusted.X;
            double dy = _selectedLogicalRect.Y - adjusted.Y;
            _selectedLogicalRect = adjusted;

            var physRect = MultiMonitorHelper.LogicalToBitmapCropRect(
                adjusted, _screen.VirtualWidth, _screen.VirtualHeight, _scaleX, _scaleY);

            var existingItems = AnnotCanvas.GetItemsSnapshot();
            int nextStep = AnnotCanvas.StepCounter.NextNumber;

            BitmapSource wpfCropped;
            using (var croppedBmp = ScreenCaptureService.CropBitmap(_screen.PhysicalBitmap, physRect, _mode, null))
                wpfCropped = ScreenCaptureService.ToBitmapSource(croppedBmp);

            ShowSelectionPreview(adjusted);
            AnnotCanvas.SetBaseImage(wpfCropped, _initialStepStart);
            AnnotCanvas.Width = adjusted.Width;
            AnnotCanvas.Height = adjusted.Height;

            foreach (var item in existingItems)
            {
                item.Offset(dx, dy);
                AnnotCanvas.AddItemProgrammatically(item);
            }
            AnnotCanvas.SetNextStepNumber(nextStep);

            Canvas.SetLeft(AnnotationFrame, adjusted.X - 1.75);
            Canvas.SetTop(AnnotationFrame, adjusted.Y - 1.75);
            PositionFloatingToolbar(adjusted);
        }

        private void OnOverlayMouseDown(object sender, MouseButtonEventArgs e)
        {
            if (_selectionLocked)
            {
                if ((Keyboard.Modifiers & ModifierKeys.Alt) == ModifierKeys.Alt &&
                    _mode != CaptureMode.Circular && _mode != CaptureMode.Freeform)
                {
                    _isPanningLockedCrop = true;
                    _resizeOriginalRect = _selectedLogicalRect;
                    _resizeStartPoint = e.GetPosition(RootGrid);
                    CaptureMouse();
                    e.Handled = true;
                }
                return;
            }
            if (IsClickInsideElement(TopModeBar, e)) return;

            RefreshScaleFactors();
            Point pos = e.GetPosition(RootGrid);

            if (_mode == CaptureMode.Monitor && _hoveredMonitor != null)
            {
                var monRect = MultiMonitorHelper.PhysicalToLogicalRect(
                    _hoveredMonitor.PhysicalBounds, _screen.VirtualLeft, _screen.VirtualTop, _scaleX, _scaleY, LogicalViewportWidth, LogicalViewportHeight);
                if (monRect.Width >= 16 && monRect.Height >= 16)
                {
                    LockSelection(monRect);
                    return;
                }
            }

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
            _lastDragPos = pos;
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
            if (_selectionLocked)
            {
                if (_isPanningLockedCrop && e.LeftButton == MouseButtonState.Pressed)
                {
                    Point cur = e.GetPosition(RootGrid);
                    double dx = cur.X - _resizeStartPoint.X;
                    double dy = cur.Y - _resizeStartPoint.Y;
                    ApplyLockedCropAdjustment(new Rect(_resizeOriginalRect.X + dx, _resizeOriginalRect.Y + dy, _resizeOriginalRect.Width, _resizeOriginalRect.Height));
                    return;
                }
                if (!string.IsNullOrEmpty(_activeResizeHandle) && e.LeftButton == MouseButtonState.Pressed)
                {
                    Point cur = e.GetPosition(RootGrid);
                    double dx = cur.X - _resizeStartPoint.X;
                    double dy = cur.Y - _resizeStartPoint.Y;
                    double left = _resizeOriginalRect.Left;
                    double top = _resizeOriginalRect.Top;
                    double right = _resizeOriginalRect.Right;
                    double bottom = _resizeOriginalRect.Bottom;

                    if (_activeResizeHandle.Contains("W")) left = Math.Min(right - 16, left + dx);
                    if (_activeResizeHandle.Contains("E")) right = Math.Max(left + 16, right + dx);
                    if (_activeResizeHandle.Contains("N")) top = Math.Min(bottom - 16, top + dy);
                    if (_activeResizeHandle.Contains("S")) bottom = Math.Max(top + 16, bottom + dy);

                    ApplyLockedCropAdjustment(new Rect(new Point(left, top), new Point(right, bottom)));
                }
                return;
            }
            RefreshScaleFactors();
            Point pos = e.GetPosition(RootGrid);

            if (!_isSelecting)
            {
                PositionTopModeBarForPoint(pos);
                if (_mode == CaptureMode.Monitor)
                {
                    LoupeCard.Visibility = Visibility.Collapsed;
                    HideCrosshairGuides();
                    HighlightMonitorUnder(pos);
                    return;
                }

                UpdateCrosshairGuides(pos);
                UpdateLoupe(pos);
                if (_mode == CaptureMode.Window)
                    HighlightWindowUnder(pos);
                return;
            }

            if (_mode == CaptureMode.Freeform)
            {
                HideCrosshairGuides();
                if (_freeformPoints.Count == 0 || (pos - _freeformPoints[_freeformPoints.Count - 1]).Length >= 3)
                {
                    _freeformPoints.Add(pos);
                    FreeformOutline.Points = new PointCollection(_freeformPoints);
                }
                UpdateLoupe(pos);
                return;
            }

            // Hold Spacebar while dragging to reposition the entire selection box on the fly
            if (Keyboard.IsKeyDown(Key.Space))
            {
                Vector delta = pos - _lastDragPos;
                _dragStart = new Point(_dragStart.X + delta.X, _dragStart.Y + delta.Y);
            }
            _lastDragPos = pos;

            Point end = pos;
            if ((Keyboard.Modifiers & ModifierKeys.Shift) == ModifierKeys.Shift)
            {
                double side = Math.Max(Math.Abs(pos.X - _dragStart.X), Math.Abs(pos.Y - _dragStart.Y));
                end = new Point(_dragStart.X + Math.Sign(pos.X - _dragStart.X) * side,
                                _dragStart.Y + Math.Sign(pos.Y - _dragStart.Y) * side);
            }

            var rect = new Rect(_dragStart, end);
            ShowSelectionPreview(rect);
            UpdateCrosshairGuides(pos);
            UpdateLoupe(pos);
        }

        private void OnOverlayMouseUp(object sender, MouseButtonEventArgs e)
        {
            if (_selectionLocked && (_isPanningLockedCrop || !string.IsNullOrEmpty(_activeResizeHandle)))
            {
                _isPanningLockedCrop = false;
                _activeResizeHandle = null;
                Mouse.Capture(null);
                return;
            }
            if (!_isSelecting || _selectionLocked) return;
            _isSelecting = false;
            ReleaseMouseCapture();
            RefreshScaleFactors();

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

        private void HighlightMonitorUnder(Point logicalPos)
        {
            var monRect = MultiMonitorHelper.GetMonitorLogicalBoundsForPoint(
                logicalPos,
                _screen.Monitors,
                _screen.VirtualLeft,
                _screen.VirtualTop,
                _scaleX,
                _scaleY,
                LogicalViewportWidth,
                LogicalViewportHeight,
                out var mon);
            _hoveredMonitor = mon;
            string label = mon != null
                ? $"Monitor {mon.Index}{(mon.IsPrimary ? " ★" : "")}"
                : "Monitor";
            ShowSelectionPreview(monRect, label);
        }

        private void HighlightWindowUnder(Point logicalPos)
        {
            int physX = _screen.VirtualLeft + (int)Math.Round(logicalPos.X * _scaleX);
            int physY = _screen.VirtualTop + (int)Math.Round(logicalPos.Y * _scaleY);

            // RECT right/bottom are exclusive: the pixel just past a window belongs to whatever is next to it
            var found = _windows.FirstOrDefault(w =>
                physX >= w.Bounds.Left && physX < w.Bounds.Right &&
                physY >= w.Bounds.Top && physY < w.Bounds.Bottom);

            // Same window as on the last mouse move: nothing to redraw
            if (found != null && ReferenceEquals(found, _hoveredWindow)) return;

            _hoveredWindow = found;
            if (found != null)
            {
                var r = WindowBoundsToLogical(found.Bounds);
                ShowSelectionPreview(r, found.Title);
            }
            else
            {
                // No window under the cursor: drop the previous highlight instead of leaving it on screen
                HideSelectionChrome();
                UpdateDimVeil(Rect.Empty);
            }
        }

        private Rect WindowBoundsToLogical(NativeMethods.RECT b)
        {
            return MultiMonitorHelper.PhysicalToLogicalRect(
                b, _screen.VirtualLeft, _screen.VirtualTop, _scaleX, _scaleY, LogicalViewportWidth, LogicalViewportHeight);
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
            UpdateSelectionHandles(rect);

            int pw = Math.Max(1, (int)Math.Round(rect.Width * _scaleX));
            int ph = Math.Max(1, (int)Math.Round(rect.Height * _scaleY));
            TxtSelectionInfo.Text = string.IsNullOrEmpty(labelOverride) ? $"{pw} × {ph} px" : $"{labelOverride}  ({pw} × {ph} px)";
            InfoPill.Visibility = Visibility.Visible;

            var monRect = MultiMonitorHelper.GetMonitorLogicalBoundsForPoint(
                new Point(rect.Left + 4, rect.Top + 4),
                _screen.Monitors, _screen.VirtualLeft, _screen.VirtualTop, _scaleX, _scaleY,
                LogicalViewportWidth, LogicalViewportHeight, out _);

            double infoX = Math.Max(monRect.Left + 8, rect.X);
            double infoY = rect.Y >= monRect.Top + 38 ? rect.Y - 34 : rect.Y + 10;
            Canvas.SetLeft(InfoPill, infoX);
            Canvas.SetTop(InfoPill, infoY);
        }

        private void UpdateDimVeil(Rect cutout)
        {
            var full = new RectangleGeometry(new Rect(0, 0, Math.Max(1, LogicalViewportWidth), Math.Max(1, LogicalViewportHeight)));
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
            if (!_showLoupe || _screen.WpfBitmap == null)
            {
                if (LoupeCard != null) LoupeCard.Visibility = Visibility.Collapsed;
                return;
            }
            int px = Math.Max(0, Math.Min(_screen.VirtualWidth - 1, (int)Math.Round(pos.X * _scaleX)));
            int py = Math.Max(0, Math.Min(_screen.VirtualHeight - 1, (int)Math.Round(pos.Y * _scaleY)));

            try
            {
                if (_screen.TrySamplePixel(px, py, out byte r, out byte g, out byte b))
                {
                    _lastPixelHex = $"#{r:X2}{g:X2}{b:X2}";
                    var dotBrush = new SolidColorBrush(Color.FromRgb(r, g, b));
                    dotBrush.Freeze();
                    LoupeColorDot.Background = dotBrush;
                    TxtLoupeHex.Text = _lastPixelHex;
                }
                TxtLoupeCoords.Text = $"{px}, {py}";

                int half = 8;
                int rx = Math.Max(0, Math.Min(_screen.VirtualWidth - half * 2, px - half));
                int ry = Math.Max(0, Math.Min(_screen.VirtualHeight - half * 2, py - half));
                var cropped = new CroppedBitmap(_screen.WpfBitmap, new Int32Rect(rx, ry, Math.Min(half * 2, _screen.VirtualWidth - rx), Math.Min(half * 2, _screen.VirtualHeight - ry)));
                LoupeImage.Source = cropped;

                var monRect = MultiMonitorHelper.GetMonitorLogicalBoundsForPoint(
                    pos, _screen.Monitors, _screen.VirtualLeft, _screen.VirtualTop, _scaleX, _scaleY,
                    LogicalViewportWidth, LogicalViewportHeight, out _);

                double lx = pos.X + 24;
                double ly = pos.Y + 24;
                if (lx + 172 > monRect.Right - 8) lx = pos.X - 178;
                if (ly + 178 > monRect.Bottom - 8) ly = pos.Y - 184;
                var clamped = MultiMonitorHelper.ClampPopupToMonitor(lx, ly, 168, 174, monRect, 8.0);
                Canvas.SetLeft(LoupeCard, clamped.X);
                Canvas.SetTop(LoupeCard, clamped.Y);
                LoupeCard.Visibility = Visibility.Visible;
            }
            catch { }
        }

        private void UpdateCrosshairGuides(Point pos)
        {
            if (CrosshairH == null || CrosshairV == null) return;
            if (!_showCrosshair)
            {
                HideCrosshairGuides();
                return;
            }
            var monRect = MultiMonitorHelper.GetMonitorLogicalBoundsForPoint(
                pos, _screen.Monitors, _screen.VirtualLeft, _screen.VirtualTop, _scaleX, _scaleY,
                LogicalViewportWidth, LogicalViewportHeight, out _);
            CrosshairH.X1 = monRect.Left;
            CrosshairH.X2 = monRect.Right;
            CrosshairH.Y1 = pos.Y;
            CrosshairH.Y2 = pos.Y;
            CrosshairV.X1 = pos.X;
            CrosshairV.X2 = pos.X;
            CrosshairV.Y1 = monRect.Top;
            CrosshairV.Y2 = monRect.Bottom;
            CrosshairH.Visibility = Visibility.Visible;
            CrosshairV.Visibility = Visibility.Visible;
        }

        private void HideCrosshairGuides()
        {
            if (CrosshairH != null) CrosshairH.Visibility = Visibility.Collapsed;
            if (CrosshairV != null) CrosshairV.Visibility = Visibility.Collapsed;
        }

        private void LockSelection(Rect logicalRect)
        {
            RefreshScaleFactors();

            var physRect = MultiMonitorHelper.LogicalToBitmapCropRect(
                logicalRect, _screen.VirtualWidth, _screen.VirtualHeight, _scaleX, _scaleY);

            List<Point> localFreeform = null;
            if (_mode == CaptureMode.Freeform && _freeformPoints.Count >= 3)
            {
                localFreeform = _freeformPoints
                    .Select(p => new Point((p.X - logicalRect.X) * _scaleX, (p.Y - logicalRect.Y) * _scaleY))
                    .ToList();
            }

            BitmapSource wpfCropped;
            using (var croppedBmp = ScreenCaptureService.CropBitmap(_screen.PhysicalBitmap, physRect, _mode, localFreeform))
                wpfCropped = ScreenCaptureService.ToBitmapSource(croppedBmp);

            // Direct Screen OCR mode: extract text immediately on selection release!
            if (!_isDemoSnapshot && _quickOcrMode)
            {
                ResultBitmap = wpfCropped;
                ResultAction = CaptureResultAction.QuickOcr;
                Close();
                return;
            }

            // Practical 1-step workflows (Ctrl on release always copies immediately; Alt forces inline annotations)
            if (!_isDemoSnapshot)
            {
                bool ctrlHeld = (Keyboard.Modifiers & ModifierKeys.Control) == ModifierKeys.Control;
                bool altHeld = (Keyboard.Modifiers & ModifierKeys.Alt) == ModifierKeys.Alt;
                var wf = AppSettings.ParsePostCaptureWorkflow(ConfigStore.Effective.PostCaptureWorkflow);

                if (ctrlHeld || (!altHeld && wf == PostCaptureWorkflowMode.QuickCopy))
                {
                    ResultBitmap = ApplyDefaultPostEffects(wpfCropped, localFreeform);
                    ResultAction = CaptureResultAction.Copy;
                    Close();
                    return;
                }
                if (!altHeld && wf == PostCaptureWorkflowMode.QuickSaveAndCopy)
                {
                    ResultBitmap = ApplyDefaultPostEffects(wpfCropped, localFreeform);
                    ResultAction = CaptureResultAction.SaveAndCopy;
                    Close();
                    return;
                }
                if (!altHeld && wf == PostCaptureWorkflowMode.OpenStudio)
                {
                    ResultBitmap = wpfCropped;
                    ResultAction = CaptureResultAction.OpenEditor;
                    Close();
                    return;
                }
            }

            _selectionLocked = true;
            _selectedLogicalRect = logicalRect;
            HandlesCanvas.IsHitTestVisible = _mode != CaptureMode.Circular && _mode != CaptureMode.Freeform;
            Cursor = Cursors.Arrow;

            TopModeBar.Visibility = Visibility.Collapsed;
            LoupeCard.Visibility = Visibility.Collapsed;
            HideCrosshairGuides();
            FreeformOutline.Visibility = Visibility.Collapsed;
            ShowSelectionPreview(logicalRect);

            AnnotCanvas.ClipMode = _mode;
            AnnotCanvas.FreeformClipPolygon = localFreeform;
            AnnotCanvas.SetBaseImage(wpfCropped, _initialStepStart);
            AnnotCanvas.Width = logicalRect.Width;
            AnnotCanvas.Height = logicalRect.Height;

            AnnotationFrame.CornerRadius = _mode == CaptureMode.Circular ? new CornerRadius(Math.Min(logicalRect.Width, logicalRect.Height) / 2.0) : new CornerRadius(0);
            Canvas.SetLeft(AnnotationFrame, logicalRect.X - 1.75);
            Canvas.SetTop(AnnotationFrame, logicalRect.Y - 1.75);
            AnnotationHostLayer.Visibility = Visibility.Visible;

            PositionFloatingToolbar(logicalRect);
            ToolbarLayer.Visibility = Visibility.Visible;
            SyncStepTextBox();
        }

        private BitmapSource ApplyDefaultPostEffects(BitmapSource raw, List<Point> localFreeform)
        {
            var eff = ConfigStore.Effective;
            if (!eff.BeautyFrameByDefault && !eff.EnableWatermark) return raw;
            string wm = eff.EnableWatermark ? AppSettings.ExpandWatermark(eff.WatermarkTemplate) : null;
            return AnnotationRenderer.RenderFinalBitmap(raw, new List<AnnotationItem>(), _mode, eff.DimOpacity, localFreeform, eff.BeautyFrameByDefault, wm, null);
        }

        private void PositionFloatingToolbar(Rect rect)
        {
            FloatingToolbar.Measure(new Size(double.PositiveInfinity, double.PositiveInfinity));
            double tbW = FloatingToolbar.DesiredSize.Width > 0 ? FloatingToolbar.DesiredSize.Width : 860;
            double tbH = FloatingToolbar.DesiredSize.Height > 0 ? FloatingToolbar.DesiredSize.Height : 90;

            var anchorPoint = new Point(Math.Max(rect.Left, rect.Right - 4), Math.Max(rect.Top, rect.Bottom - 4));
            var monRect = MultiMonitorHelper.GetMonitorLogicalBoundsForPoint(
                anchorPoint, _screen.Monitors, _screen.VirtualLeft, _screen.VirtualTop, _scaleX, _scaleY,
                LogicalViewportWidth, LogicalViewportHeight, out _);

            double desiredX = rect.Right - tbW;
            if (desiredX < monRect.Left + 12) desiredX = rect.Left;

            double desiredY = rect.Bottom + 12;
            if (desiredY + tbH > monRect.Bottom - 12)
                desiredY = rect.Top - tbH - 12;
            if (desiredY < monRect.Top + 12)
                desiredY = Math.Min(monRect.Bottom - tbH - 12, rect.Bottom - tbH - 12);

            var clamped = MultiMonitorHelper.ClampPopupToMonitor(desiredX, desiredY, tbW, tbH, monRect, 12.0);
            Canvas.SetLeft(FloatingToolbar, clamped.X);
            Canvas.SetTop(FloatingToolbar, clamped.Y);
        }

        private void OnOverlayKeyDown(object sender, KeyEventArgs e)
        {
            if (e.Key == Key.Escape)
            {
                if (InspectorToast != null && InspectorToast.Visibility == Visibility.Visible)
                {
                    InspectorToast.Visibility = Visibility.Collapsed;
                    e.Handled = true;
                    return;
                }
                Cancel_Click(null, null);
                e.Handled = true;
            }
            else if (!_selectionLocked && Keyboard.Modifiers == ModifierKeys.None)
            {
                switch (e.Key)
                {
                    case Key.C:
                        CopyHoverColor_Click(null, null);
                        e.Handled = true;
                        break;
                    case Key.R:
                        if (TrySnapToLastCapturedRegion()) e.Handled = true;
                        break;
                    case Key.L:
                        _showLoupe = !_showLoupe;
                        UpdateLoupe(GetCurrentCursorLogicalPosition());
                        e.Handled = true;
                        break;
                    case Key.G:
                        _showCrosshair = !_showCrosshair;
                        UpdateCrosshairGuides(GetCurrentCursorLogicalPosition());
                        e.Handled = true;
                        break;
                    case Key.O:
                        if (!ConfigStore.Effective.DisableOcr)
                        {
                            ModeOcrBtn.IsChecked = !(ModeOcrBtn.IsChecked == true);
                            ModeOcr_Click(ModeOcrBtn, new RoutedEventArgs());
                            e.Handled = true;
                        }
                        break;
                    case Key.D1: ModeSwitch_Click(ModeRegionBtn, new RoutedEventArgs()); e.Handled = true; break;
                    case Key.D2: ModeSwitch_Click(ModeCircularBtn, new RoutedEventArgs()); e.Handled = true; break;
                    case Key.D3: ModeSwitch_Click(ModeFreeformBtn, new RoutedEventArgs()); e.Handled = true; break;
                    case Key.D4: ModeSwitch_Click(ModeWindowBtn, new RoutedEventArgs()); e.Handled = true; break;
                    case Key.D5: ModeSwitch_Click(ModeMonitorBtn, new RoutedEventArgs()); e.Handled = true; break;
                    case Key.D6: ModeSwitch_Click(ModeFullBtn, new RoutedEventArgs()); e.Handled = true; break;
                }
            }
            else if (_selectionLocked && (e.Key == Key.Left || e.Key == Key.Right || e.Key == Key.Up || e.Key == Key.Down) && !(Keyboard.FocusedElement is TextBox))
            {
                double step = (Keyboard.Modifiers & ModifierKeys.Control) != 0 ? 10.0 : 1.0;
                bool resize = (Keyboard.Modifiers & ModifierKeys.Shift) != 0;
                var r = _selectedLogicalRect;
                if (e.Key == Key.Left) r = resize ? new Rect(r.X, r.Y, Math.Max(16, r.Width - step), r.Height) : new Rect(r.X - step, r.Y, r.Width, r.Height);
                else if (e.Key == Key.Right) r = resize ? new Rect(r.X, r.Y, r.Width + step, r.Height) : new Rect(r.X + step, r.Y, r.Width, r.Height);
                else if (e.Key == Key.Up) r = resize ? new Rect(r.X, r.Y, r.Width, Math.Max(16, r.Height - step)) : new Rect(r.X, r.Y - step, r.Width, r.Height);
                else if (e.Key == Key.Down) r = resize ? new Rect(r.X, r.Y, r.Width, r.Height + step) : new Rect(r.X, r.Y + step, r.Width, r.Height);
                ApplyLockedCropAdjustment(r);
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
            else if (_selectionLocked && e.Key == Key.S && (Keyboard.Modifiers & ModifierKeys.Control) != 0 && !ConfigStore.Effective.DisableSaveToDisk)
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
            else if (_selectionLocked && e.Key == Key.R && (Keyboard.Modifiers & ModifierKeys.Control) != 0)
            {
                Reselect_Click(null, null);
                e.Handled = true;
            }
            else if (_selectionLocked && Keyboard.Modifiers == ModifierKeys.None && !(Keyboard.FocusedElement is TextBox))
            {
                switch (e.Key)
                {
                    case Key.V: SelectToolButton(BtnSelect, AnnotationTool.Select); e.Handled = true; break;
                    case Key.D: SelectToolButton(BtnSpotlight, AnnotationTool.SpotlightDim); e.Handled = true; break;
                    case Key.B: SelectToolButton(BtnBlur, AnnotationTool.Blur); e.Handled = true; break;
                    case Key.X: SelectToolButton(BtnPixelate, AnnotationTool.Pixelate); e.Handled = true; break;
                    case Key.A: SelectToolButton(BtnArrow, AnnotationTool.Arrow); e.Handled = true; break;
                    case Key.R: SelectToolButton(BtnRect, AnnotationTool.Rectangle); e.Handled = true; break;
                    case Key.E: SelectToolButton(BtnEllipse, AnnotationTool.Ellipse); e.Handled = true; break;
                    case Key.L: SelectToolButton(BtnLine, AnnotationTool.Line); e.Handled = true; break;
                    case Key.M: SelectToolButton(BtnMeasure, AnnotationTool.Measure); e.Handled = true; break;
                    case Key.P: SelectToolButton(BtnPen, AnnotationTool.Pen); e.Handled = true; break;
                    case Key.H: SelectToolButton(BtnHighlight, AnnotationTool.Highlighter); e.Handled = true; break;
                    case Key.T: SelectToolButton(BtnText, AnnotationTool.Text); e.Handled = true; break;
                    case Key.S: SelectToolButton(BtnStep, AnnotationTool.StepMarker); e.Handled = true; break;
                    case Key.O:
                        if (!ConfigStore.Effective.DisableOcr) { Ocr_Click(null, null); e.Handled = true; }
                        break;
                    case Key.Q:
                        if (!ConfigStore.Effective.DisableQrScanner) { Qr_Click(null, null); e.Handled = true; }
                        break;
                    case Key.Delete:
                    case Key.Back:
                        AnnotCanvas.DeleteSelected();
                        e.Handled = true;
                        break;
                }
            }
        }

        private void SelectToolButton(ToggleButton target, AnnotationTool tool)
        {
            foreach (var btn in GetAllToolButtons())
                btn.IsChecked = ReferenceEquals(btn, target);
            AnnotCanvas.CurrentTool = tool;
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
            foreach (var btn in GetAllToolButtons())
                btn.IsChecked = ReferenceEquals(btn, clicked);
            if (Enum.TryParse<AnnotationTool>(clicked.Tag?.ToString(), out var tool))
                AnnotCanvas.CurrentTool = tool;
        }

        private void Thickness_Click(object sender, RoutedEventArgs e)
        {
            if (sender is ToggleButton b && double.TryParse(b.Tag?.ToString(), out double t))
            {
                AnnotCanvas.CurrentThickness = t;
                SyncThicknessButtons(t);
            }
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
                    ShowInspectorToast(Loc.Get("Editor_OcrTitle"), Loc.Get("Editor_OcrEmpty"));
                }
                else
                {
                    ClipboardHelper.TrySetText(text);
                    ShowInspectorToast(Loc.Get("Editor_OcrCopied"), text);
                }
            }
            finally
            {
                BtnOcr.IsEnabled = true;
            }
        }

        private void Qr_Click(object sender, RoutedEventArgs e)
        {
            var img = AnnotCanvas.ExportRenderedBitmap();
            var codes = QrCodeService.DecodeAll(img);
            if (codes.Count == 0)
            {
                ShowInspectorToast(Loc.Get("Editor_QrTitle"), Loc.Get("Editor_QrEmpty"));
            }
            else
            {
                string joined = string.Join(Environment.NewLine, codes);
                ClipboardHelper.TrySetText(joined);
                ShowInspectorToast(Loc.Get("Editor_QrCopied"), joined);
            }
        }

        private void ShowInspectorToast(string title, string body)
        {
            TxtInspectorTitle.Text = title;
            TxtInspectorBody.Text = body;
            InspectorToast.Visibility = Visibility.Visible;
        }

        private void CopyInspectorText_Click(object sender, RoutedEventArgs e)
        {
            if (!string.IsNullOrWhiteSpace(TxtInspectorBody.Text))
                ClipboardHelper.TrySetText(TxtInspectorBody.Text);
        }

        private void CloseInspector_Click(object sender, RoutedEventArgs e)
        {
            InspectorToast.Visibility = Visibility.Collapsed;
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
            if (ConfigStore.Effective.DisableSaveToDisk) return;
            var img = AnnotCanvas.ExportRenderedBitmap();
            var dlg = new SaveFileDialog
            {
                Filter = "PNG Image (*.png)|*.png|WebP Image (*.webp)|*.webp|JPEG Image (*.jpg)|*.jpg|Bitmap (*.bmp)|*.bmp",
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
