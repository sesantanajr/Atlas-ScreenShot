using System;
using System.Collections.Generic;
using System.Linq;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using Atlas.ScreenShot.Core;
using CaptureMode = Atlas.ScreenShot.Core.CaptureMode;

namespace Atlas.ScreenShot.Controls
{
    public sealed class StepCounterController
    {
        public int StartNumber { get; private set; }
        public int NextNumber { get; private set; }

        public StepCounterController(int startNumber = 1)
        {
            StartNumber = AppSettings.ClampStepStart(startNumber);
            NextNumber = StartNumber;
        }

        public void SetNextNumber(int value)
        {
            NextNumber = AppSettings.ClampStepStart(value);
        }

        public void Reset(int? startOverride = null)
        {
            if (startOverride.HasValue)
                StartNumber = AppSettings.ClampStepStart(startOverride.Value);
            NextNumber = StartNumber;
        }

        public int ConsumeNext()
        {
            int n = NextNumber;
            NextNumber = AppSettings.ClampStepStart(NextNumber + 1);
            return n;
        }

        public void SyncAfterUndo(AnnotationItem undoneItem)
        {
            if (undoneItem != null && undoneItem.Tool == AnnotationTool.StepMarker)
                NextNumber = AppSettings.ClampStepStart(undoneItem.StepNumber);
        }

        public void SyncAfterRedo(AnnotationItem redoneItem)
        {
            if (redoneItem != null && redoneItem.Tool == AnnotationTool.StepMarker)
                NextNumber = AppSettings.ClampStepStart(redoneItem.StepNumber + 1);
        }
    }

    /// <summary>
    /// Interactive high-DPI vector + pixel-effect annotation surface used both inside CaptureOverlayWindow
    /// and standalone EditorWindow.
    /// </summary>
    public sealed class AnnotationCanvas : Canvas
    {
        private BitmapSource _baseBitmap;
        private BitmapSource _pixelFxPreview;
        private readonly List<AnnotationItem> _items = new List<AnnotationItem>();
        private readonly Stack<List<AnnotationItem>> _undoStack = new Stack<List<AnnotationItem>>();
        private readonly Stack<List<AnnotationItem>> _redoStack = new Stack<List<AnnotationItem>>();

        private AnnotationItem _activeDraft;
        private AnnotationItem _selectedItem;
        private bool _isDraggingSelection;
        private bool _isResizingEnd;
        private Point _dragLastPoint;
        private TextBox _activeTextEditor;
        private AnnotationItem _editingTextItem;

        public StepCounterController StepCounter { get; } = new StepCounterController(1);

        public AnnotationTool CurrentTool { get; set; } = AnnotationTool.Arrow;
        public string CurrentColorHex { get; set; } = "#EF4444";
        public double CurrentThickness { get; set; } = 3.0;
        public double DimOpacity { get; set; } = 0.55;
        public int BlurStrength { get; set; } = 14;
        public bool FilledShapes { get; set; } = false;
        public bool SpotlightFocusMode { get; set; } = true;
        public CaptureMode ClipMode { get; set; } = CaptureMode.Region;
        public List<Point> FreeformClipPolygon { get; set; }
        public bool AddPresentationFrame { get; set; }
        public StudioFrameOptions StudioOptions { get; set; }
        public string WatermarkText { get; set; }

        public IReadOnlyList<AnnotationItem> Items => _items;
        public List<AnnotationItem> GetItemsSnapshot() => _items.Select(x => x.Clone()).ToList();
        public bool CanUndo => _undoStack.Count > 0;
        public bool CanRedo => _redoStack.Count > 0;

        public event Action StateChanged;

        public AnnotationCanvas()
        {
            Background = Brushes.Transparent;
            ClipToBounds = true;
            Focusable = true;
        }

        public void SetBaseImage(BitmapSource image, int stepStartNumber = 1)
        {
            _baseBitmap = image;
            _pixelFxPreview = image;
            _items.Clear();
            _undoStack.Clear();
            _redoStack.Clear();
            _selectedItem = null;
            _activeDraft = null;
            StepCounter.Reset(stepStartNumber);

            if (image != null)
            {
                Width = image.PixelWidth;
                Height = image.PixelHeight;
            }
            InvalidateVisual();
            StateChanged?.Invoke();
        }

        public void AddItemProgrammatically(AnnotationItem item)
        {
            if (item == null) return;
            PushUndoSnapshot();
            _items.Add(item);
            if (item.Tool == AnnotationTool.StepMarker)
                StepCounter.SetNextNumber(item.StepNumber + 1);
            RebuildPixelFxPreview();
            InvalidateVisual();
            StateChanged?.Invoke();
        }

        public void SetNextStepNumber(int number)
        {
            StepCounter.SetNextNumber(number);
            StateChanged?.Invoke();
        }

        public void ResetStepNumber(int startNumber)
        {
            StepCounter.Reset(startNumber);
            StateChanged?.Invoke();
        }

        public void Undo()
        {
            CommitInlineText();
            if (_undoStack.Count == 0) return;
            AnnotationItem removedStep = _items.Count > 0 ? _items[_items.Count - 1] : null;
            _redoStack.Push(CloneList(_items));
            var prev = _undoStack.Pop();
            _items.Clear();
            _items.AddRange(prev);
            _selectedItem = null;
            if (removedStep != null && !_items.Any(x => x.Id == removedStep.Id))
                StepCounter.SyncAfterUndo(removedStep);
            RebuildPixelFxPreview();
            InvalidateVisual();
            StateChanged?.Invoke();
        }

        public void Redo()
        {
            CommitInlineText();
            if (_redoStack.Count == 0) return;
            _undoStack.Push(CloneList(_items));
            var next = _redoStack.Pop();
            AnnotationItem addedStep = next.LastOrDefault(x => !_items.Any(c => c.Id == x.Id));
            _items.Clear();
            _items.AddRange(next);
            _selectedItem = null;
            if (addedStep != null)
                StepCounter.SyncAfterRedo(addedStep);
            RebuildPixelFxPreview();
            InvalidateVisual();
            StateChanged?.Invoke();
        }

        public void ClearAll()
        {
            CommitInlineText();
            if (_items.Count == 0) return;
            PushUndoSnapshot();
            _items.Clear();
            _selectedItem = null;
            StepCounter.Reset();
            RebuildPixelFxPreview();
            InvalidateVisual();
            StateChanged?.Invoke();
        }

        public void DeleteSelected()
        {
            CommitInlineText();
            if (_selectedItem == null) return;
            PushUndoSnapshot();
            var removed = _selectedItem;
            _items.Remove(_selectedItem);
            _selectedItem = null;
            if (removed.Tool == AnnotationTool.StepMarker)
                StepCounter.SyncAfterUndo(removed);
            RebuildPixelFxPreview();
            InvalidateVisual();
            StateChanged?.Invoke();
        }

        private void GetCanvasToPixelScale(out double sx, out double sy)
        {
            sx = 1.0;
            sy = 1.0;
            if (_baseBitmap == null || _baseBitmap.PixelWidth <= 0 || _baseBitmap.PixelHeight <= 0) return;

            double logicalW = ActualWidth > 1 ? ActualWidth : (!double.IsNaN(Width) && Width > 1 ? Width : _baseBitmap.PixelWidth);
            double logicalH = ActualHeight > 1 ? ActualHeight : (!double.IsNaN(Height) && Height > 1 ? Height : _baseBitmap.PixelHeight);
            if (logicalW > 1) sx = _baseBitmap.PixelWidth / logicalW;
            if (logicalH > 1) sy = _baseBitmap.PixelHeight / logicalH;
        }

        public static AnnotationItem ScaleItemForPhysicalExport(AnnotationItem src, double sx, double sy)
        {
            var copy = src.Clone();
            double avg = (sx + sy) * 0.5;
            copy.Start = new Point(copy.Start.X * sx, copy.Start.Y * sy);
            copy.End = new Point(copy.End.X * sx, copy.End.Y * sy);
            copy.Thickness = Math.Max(1.0, copy.Thickness * avg);
            copy.FontSize = Math.Max(10.0, copy.FontSize * avg);
            copy.BlurStrength = Math.Max(4, (int)Math.Round(copy.BlurStrength * avg));
            if (copy.Points != null && copy.Points.Count > 0)
            {
                for (int i = 0; i < copy.Points.Count; i++)
                    copy.Points[i] = new Point(copy.Points[i].X * sx, copy.Points[i].Y * sy);
            }
            return copy;
        }

        public BitmapSource ExportRenderedBitmap()
        {
            CommitInlineText();
            GetCanvasToPixelScale(out double sx, out double sy);
            IList<AnnotationItem> exportItems = _items;
            if (Math.Abs(sx - 1.0) > 0.01 || Math.Abs(sy - 1.0) > 0.01)
            {
                exportItems = _items.Select(it => ScaleItemForPhysicalExport(it, sx, sy)).ToList();
            }
            return AnnotationRenderer.RenderFinalBitmap(
                _baseBitmap, exportItems, ClipMode, DimOpacity, FreeformClipPolygon,
                AddPresentationFrame, WatermarkText, StudioOptions);
        }

        private void PushUndoSnapshot()
        {
            _undoStack.Push(CloneList(_items));
            _redoStack.Clear();
        }

        private static List<AnnotationItem> CloneList(List<AnnotationItem> list)
        {
            return list.Select(i => i.Clone()).ToList();
        }

        private void RebuildPixelFxPreview()
        {
            if (_baseBitmap == null) return;
            var pixelFx = _items.Where(a => a.Tool == AnnotationTool.Blur || a.Tool == AnnotationTool.Pixelate).ToList();
            if (pixelFx.Count == 0)
            {
                _pixelFxPreview = _baseBitmap;
                return;
            }
            try
            {
                GetCanvasToPixelScale(out double sx, out double sy);
                double avg = (sx + sy) * 0.5;
                using (var skBmp = SkiaImageEngine.ToSKBitmap(_baseBitmap))
                {
                    foreach (var fx in pixelFx)
                    {
                        double x1 = fx.Start.X * sx, y1 = fx.Start.Y * sy;
                        double x2 = fx.End.X * sx, y2 = fx.End.Y * sy;
                        var r = new SkiaSharp.SKRectI(
                            Math.Max(0, (int)Math.Floor(Math.Min(x1, x2))),
                            Math.Max(0, (int)Math.Floor(Math.Min(y1, y2))),
                            Math.Min(skBmp.Width, (int)Math.Ceiling(Math.Max(x1, x2))),
                            Math.Min(skBmp.Height, (int)Math.Ceiling(Math.Max(y1, y2))));
                        if (r.Width < 2 || r.Height < 2) continue;
                        int scaledStrength = Math.Max(4, (int)Math.Round(fx.BlurStrength * avg));
                        if (fx.Tool == AnnotationTool.Blur)
                            SkiaImageEngine.ApplyGaussianBlur(skBmp, r, Math.Max(4f, scaledStrength * 0.85f));
                        else
                            SkiaImageEngine.ApplyMosaicPixelate(skBmp, r, Math.Max(6, scaledStrength));
                    }
                    _pixelFxPreview = SkiaImageEngine.ToBitmapSource(skBmp);
                }
            }
            catch
            {
                _pixelFxPreview = _baseBitmap;
            }
        }

        protected override void OnMouseLeftButtonDown(MouseButtonEventArgs e)
        {
            base.OnMouseLeftButtonDown(e);
            Focus();
            CommitInlineText();
            Point pos = e.GetPosition(this);

            if (CurrentTool == AnnotationTool.Select)
            {
                if (_selectedItem != null && (pos - _selectedItem.End).Length <= 12)
                {
                    PushUndoSnapshot();
                    _isResizingEnd = true;
                    _dragLastPoint = pos;
                    CaptureMouse();
                    return;
                }

                _selectedItem = HitTestItem(pos);
                if (_selectedItem != null)
                {
                    PushUndoSnapshot();
                    _isDraggingSelection = true;
                    _dragLastPoint = pos;
                    CaptureMouse();
                }
                InvalidateVisual();
                return;
            }

            if (CurrentTool == AnnotationTool.Text)
            {
                BeginInlineText(pos);
                return;
            }

            _selectedItem = null;
            _activeDraft = new AnnotationItem
            {
                Tool = CurrentTool,
                Start = pos,
                End = pos,
                ColorHex = CurrentColorHex,
                Thickness = CurrentThickness,
                Filled = FilledShapes,
                BlurStrength = BlurStrength,
                IsSpotlight = SpotlightFocusMode,
                StepNumber = CurrentTool == AnnotationTool.StepMarker ? StepCounter.NextNumber : 1
            };

            if (CurrentTool == AnnotationTool.Pen || CurrentTool == AnnotationTool.Highlighter)
                _activeDraft.Points.Add(pos);

            CaptureMouse();
            InvalidateVisual();
        }

        protected override void OnMouseMove(MouseEventArgs e)
        {
            base.OnMouseMove(e);
            Point pos = e.GetPosition(this);

            if (_isResizingEnd && _selectedItem != null)
            {
                _selectedItem.End = pos;
                InvalidateVisual();
                return;
            }

            if (_isDraggingSelection && _selectedItem != null)
            {
                double dx = pos.X - _dragLastPoint.X;
                double dy = pos.Y - _dragLastPoint.Y;
                _selectedItem.Offset(dx, dy);
                _dragLastPoint = pos;
                InvalidateVisual();
                return;
            }

            if (_activeDraft == null) return;

            bool shift = (Keyboard.Modifiers & ModifierKeys.Shift) == ModifierKeys.Shift;
            if (_activeDraft.Tool == AnnotationTool.Pen || _activeDraft.Tool == AnnotationTool.Highlighter)
            {
                if (_activeDraft.Points.Count == 0 || (pos - _activeDraft.Points[_activeDraft.Points.Count - 1]).Length >= 2.0)
                    _activeDraft.Points.Add(pos);
                _activeDraft.End = pos;
            }
            else if (shift && (_activeDraft.Tool == AnnotationTool.Rectangle || _activeDraft.Tool == AnnotationTool.Ellipse))
            {
                double side = Math.Max(Math.Abs(pos.X - _activeDraft.Start.X), Math.Abs(pos.Y - _activeDraft.Start.Y));
                double sx = pos.X >= _activeDraft.Start.X ? 1 : -1;
                double sy = pos.Y >= _activeDraft.Start.Y ? 1 : -1;
                _activeDraft.End = new Point(_activeDraft.Start.X + sx * side, _activeDraft.Start.Y + sy * side);
            }
            else if (shift && (_activeDraft.Tool == AnnotationTool.Line || _activeDraft.Tool == AnnotationTool.Arrow))
            {
                double angle = Math.Atan2(pos.Y - _activeDraft.Start.Y, pos.X - _activeDraft.Start.X);
                double snapped = Math.Round(angle / (Math.PI / 4.0)) * (Math.PI / 4.0);
                double dist = (pos - _activeDraft.Start).Length;
                _activeDraft.End = new Point(_activeDraft.Start.X + Math.Cos(snapped) * dist, _activeDraft.Start.Y + Math.Sin(snapped) * dist);
            }
            else
            {
                _activeDraft.End = pos;
            }

            InvalidateVisual();
        }

        protected override void OnMouseLeftButtonUp(MouseButtonEventArgs e)
        {
            base.OnMouseLeftButtonUp(e);
            if (_isDraggingSelection || _isResizingEnd)
            {
                _isDraggingSelection = false;
                _isResizingEnd = false;
                ReleaseMouseCapture();
                RebuildPixelFxPreview();
                InvalidateVisual();
                StateChanged?.Invoke();
                return;
            }

            if (_activeDraft == null) return;
            ReleaseMouseCapture();

            var finished = _activeDraft;
            _activeDraft = null;

            bool keep = finished.Tool == AnnotationTool.StepMarker ||
                        (finished.Tool == AnnotationTool.Pen || finished.Tool == AnnotationTool.Highlighter
                            ? finished.Points.Count >= 2
                            : (finished.End - finished.Start).Length >= 4);

            if (keep)
            {
                PushUndoSnapshot();
                if (finished.Tool == AnnotationTool.StepMarker)
                    finished.StepNumber = StepCounter.ConsumeNext();
                _items.Add(finished);
                if (finished.Tool == AnnotationTool.Blur || finished.Tool == AnnotationTool.Pixelate)
                    RebuildPixelFxPreview();
                StateChanged?.Invoke();
            }

            InvalidateVisual();
        }

        protected override void OnKeyDown(KeyEventArgs e)
        {
            base.OnKeyDown(e);
            if (_activeTextEditor != null) return;

            if ((e.Key == Key.Delete || e.Key == Key.Back) && _selectedItem != null)
            {
                DeleteSelected();
                e.Handled = true;
            }
            else if (e.Key == Key.Z && (Keyboard.Modifiers & ModifierKeys.Control) == ModifierKeys.Control)
            {
                Undo();
                e.Handled = true;
            }
            else if (e.Key == Key.Y && (Keyboard.Modifiers & ModifierKeys.Control) == ModifierKeys.Control)
            {
                Redo();
                e.Handled = true;
            }
        }

        private AnnotationItem HitTestItem(Point pt)
        {
            for (int i = _items.Count - 1; i >= 0; i--)
            {
                var r = _items[i].GetBounds();
                r.Inflate(8, 8);
                if (r.Contains(pt)) return _items[i];
            }
            return null;
        }

        private void BeginInlineText(Point pos)
        {
            CommitInlineText();
            var item = new AnnotationItem
            {
                Tool = AnnotationTool.Text,
                Start = pos,
                End = pos,
                ColorHex = CurrentColorHex,
                FontSize = Math.Max(15, 13 + CurrentThickness * 1.5),
                Text = string.Empty
            };
            _editingTextItem = item;

            var tb = new TextBox
            {
                MinWidth = 120,
                FontSize = item.FontSize,
                FontWeight = FontWeights.SemiBold,
                Foreground = Brushes.White,
                Background = new SolidColorBrush(AnnotationRenderer.ParseColor(CurrentColorHex, Colors.Crimson)),
                BorderBrush = Brushes.White,
                BorderThickness = new Thickness(1.5),
                Padding = new Thickness(8, 4, 8, 4),
                CaretBrush = Brushes.White,
                AcceptsReturn = false
            };
            tb.KeyDown += (s, ev) =>
            {
                if (ev.Key == Key.Enter) { CommitInlineText(); ev.Handled = true; }
                else if (ev.Key == Key.Escape) { CancelInlineText(); ev.Handled = true; }
            };
            tb.LostFocus += (s, ev) => CommitInlineText();

            SetLeft(tb, pos.X);
            SetTop(tb, pos.Y);
            Children.Add(tb);
            _activeTextEditor = tb;
            tb.Focus();
        }

        public void CommitInlineText()
        {
            if (_activeTextEditor == null || _editingTextItem == null) return;
            var tb = _activeTextEditor;
            var item = _editingTextItem;
            _activeTextEditor = null;
            _editingTextItem = null;
            Children.Remove(tb);

            string text = (tb.Text ?? string.Empty).Trim();
            if (!string.IsNullOrEmpty(text))
            {
                PushUndoSnapshot();
                item.Text = text;
                _items.Add(item);
                InvalidateVisual();
                StateChanged?.Invoke();
            }
        }

        private void CancelInlineText()
        {
            if (_activeTextEditor == null) return;
            Children.Remove(_activeTextEditor);
            _activeTextEditor = null;
            _editingTextItem = null;
        }

        protected override void OnRender(DrawingContext dc)
        {
            base.OnRender(dc);
            if (_baseBitmap == null) return;

            double w = ActualWidth > 0 ? ActualWidth : _baseBitmap.PixelWidth;
            double h = ActualHeight > 0 ? ActualHeight : _baseBitmap.PixelHeight;
            var bounds = new Rect(0, 0, w, h);

            double dpiScale = VisualTreeHelper.GetDpi(this).PixelsPerDip;
            if (dpiScale <= 0) dpiScale = 1.0;

            bool clipped = false;
            if (ClipMode == CaptureMode.Circular)
            {
                dc.PushClip(new EllipseGeometry(bounds));
                clipped = true;
            }
            else if (ClipMode == CaptureMode.Freeform && FreeformClipPolygon != null && FreeformClipPolygon.Count >= 3)
            {
                var geo = new StreamGeometry();
                using (var ctx = geo.Open())
                {
                    ctx.BeginFigure(FreeformClipPolygon[0], true, true);
                    ctx.PolyLineTo(FreeformClipPolygon.Skip(1).ToList(), true, true);
                }
                geo.Freeze();
                dc.PushClip(geo);
                clipped = true;
            }

            dc.DrawImage(_pixelFxPreview ?? _baseBitmap, bounds);

            var all = _activeDraft != null ? _items.Concat(new[] { _activeDraft }).ToList() : _items;
            AnnotationRenderer.DrawSpotlightDimLayer(dc, all, bounds, DimOpacity);

            foreach (var item in all)
            {
                if (item.Tool == AnnotationTool.SpotlightDim) continue;
                if (item.Tool == AnnotationTool.Blur || item.Tool == AnnotationTool.Pixelate)
                {
                    if (ReferenceEquals(item, _activeDraft))
                    {
                        var dashPen = new Pen(Brushes.DeepSkyBlue, 1.8) { DashStyle = DashStyles.Dash };
                        dc.DrawRectangle(new SolidColorBrush(Color.FromArgb(45, 56, 189, 248)), dashPen, new Rect(item.Start, item.End));
                    }
                    continue;
                }
                AnnotationRenderer.DrawVectorAnnotation(dc, item, dpiScale);
            }

            if (clipped) dc.Pop();

            // Selection bounding box & resize handle
            if (_selectedItem != null)
            {
                var r = _selectedItem.GetBounds();
                r.Inflate(4, 4);
                var selPen = new Pen(new SolidColorBrush(Color.FromRgb(56, 210, 245)), 1.5) { DashStyle = DashStyles.Dash };
                dc.DrawRectangle(null, selPen, r);
                dc.DrawEllipse(Brushes.White, new Pen(new SolidColorBrush(Color.FromRgb(56, 210, 245)), 2), _selectedItem.End, 5.5, 5.5);
            }
        }
    }
}
