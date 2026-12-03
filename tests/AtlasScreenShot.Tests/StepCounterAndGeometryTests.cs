using System.Windows;
using Atlas.ScreenShot.Controls;
using Atlas.ScreenShot.Core;
using Xunit;

namespace Atlas.ScreenShot.Tests
{
    public class StepCounterAndGeometryTests
    {
        [Fact]
        public void StepCounter_RespectsCustomStartNumber_AndSyncsOnUndoRedo()
        {
            var counter = new StepCounterController(startNumber: 3);
            Assert.Equal(3, counter.NextNumber);

            int first = counter.ConsumeNext();
            int second = counter.ConsumeNext();
            int third = counter.ConsumeNext();

            Assert.Equal(3, first);
            Assert.Equal(4, second);
            Assert.Equal(5, third);
            Assert.Equal(6, counter.NextNumber);

            // Undoing step 5 returns NextNumber to 5
            var step5 = new AnnotationItem { Tool = AnnotationTool.StepMarker, StepNumber = 5 };
            counter.SyncAfterUndo(step5);
            Assert.Equal(5, counter.NextNumber);

            // Redoing step 5 moves NextNumber back to 6
            counter.SyncAfterRedo(step5);
            Assert.Equal(6, counter.NextNumber);

            // User manually jumps to step 10
            counter.SetNextNumber(10);
            Assert.Equal(10, counter.ConsumeNext());
            Assert.Equal(11, counter.NextNumber);

            // Reset returns to initial start number (3)
            counter.Reset();
            Assert.Equal(3, counter.NextNumber);
        }

        [Fact]
        public void AnnotationItem_OffsetAndBounds_RemainConsistent()
        {
            var item = new AnnotationItem
            {
                Tool = AnnotationTool.Rectangle,
                Start = new Point(10, 20),
                End = new Point(110, 80)
            };
            var b0 = item.GetBounds();
            Assert.Equal(100, b0.Width);
            Assert.Equal(60, b0.Height);

            item.Offset(25, -10);
            var b1 = item.GetBounds();
            Assert.Equal(35, b1.X);
            Assert.Equal(10, b1.Y);
            Assert.Equal(100, b1.Width);
            Assert.Equal(60, b1.Height);
        }
    }
}
