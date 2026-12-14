using System;
using System.Linq;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Data;
using System.Windows.Media;
using System.Windows.Shapes;

namespace Atlas.ScreenShot.Controls
{
    /// <summary>
    /// Lays out the header navigation pills in one row. When they do not fit with their labels (company badge and
    /// support button, or a narrow window), it measures them again with only their icons and shows each label as a
    /// tooltip. The mode is chosen while measuring, so a single layout pass settles it: choosing it in SizeChanged
    /// handlers read sizes cached before the change and made the layout swing between both modes.
    /// </summary>
    public sealed class AdaptiveNavPanel : Panel
    {
        /// <summary>Room kept free on both sides of the pills, so they never touch the controls next to them.</summary>
        private const double SideGap = 16;

        private bool _compact;

        protected override Size MeasureOverride(Size availableSize)
        {
            Size full = MeasurePills(false, availableSize.Height);
            if (full.Width + SideGap <= availableSize.Width) return full;
            return MeasurePills(true, availableSize.Height);
        }

        protected override Size ArrangeOverride(Size finalSize)
        {
            double x = 0;
            foreach (UIElement child in InternalChildren)
            {
                double width = child.DesiredSize.Width;
                child.Arrange(new Rect(x, 0, width, finalSize.Height));
                x += width;
            }
            return finalSize;
        }

        private Size MeasurePills(bool compact, double height)
        {
            SetCompact(compact);
            var constraint = new Size(double.PositiveInfinity, height);
            double width = 0, tallest = 0;
            foreach (UIElement child in InternalChildren)
            {
                child.Measure(constraint);
                width += child.DesiredSize.Width;
                tallest = Math.Max(tallest, child.DesiredSize.Height);
            }
            return new Size(width, tallest);
        }

        private void SetCompact(bool compact)
        {
            if (_compact == compact) return;
            _compact = compact;
            foreach (UIElement child in InternalChildren)
            {
                if (!(child is ContentControl pill) || !(pill.Content is Panel content)) continue;
                TextBlock label = content.Children.OfType<TextBlock>().FirstOrDefault();
                if (label == null) continue;

                label.Visibility = compact ? Visibility.Collapsed : Visibility.Visible;
                Path icon = content.Children.OfType<Path>().FirstOrDefault();
                if (icon != null) icon.Margin = compact ? new Thickness(0) : new Thickness(0, 0, 6, 0);
                if (compact) pill.SetBinding(FrameworkElement.ToolTipProperty, new Binding(nameof(TextBlock.Text)) { Source = label });
                else pill.ClearValue(FrameworkElement.ToolTipProperty);

                // The pill keeps its cached size until something on the way down to the label is marked dirty
                for (DependencyObject d = label; d != null && !ReferenceEquals(d, this); d = VisualTreeHelper.GetParent(d))
                    (d as UIElement)?.InvalidateMeasure();
            }
        }
    }
}
