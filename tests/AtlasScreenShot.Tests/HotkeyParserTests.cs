using Atlas.ScreenShot.Core;
using Xunit;

namespace Atlas.ScreenShot.Tests
{
    public class HotkeyParserTests
    {
        [Theory]
        [InlineData("PrintScreen", "PrintScreen")]
        [InlineData("Alt+PrintScreen", "Alt+PrintScreen")]
        [InlineData("Ctrl+PrintScreen", "Ctrl+PrintScreen")]
        [InlineData("Ctrl+Shift+S", "Ctrl+Shift+S")]
        [InlineData("Ctrl+Shift+C", "Ctrl+Shift+C")]
        [InlineData("Ctrl+Alt+PrintScreen", "Ctrl+Alt+PrintScreen")]
        [InlineData("Shift+F10", "Shift+F10")]
        public void TryParseAndFormat_RoundTripsCleanly(string input, string expected)
        {
            Assert.True(HotkeyBinding.TryParse(input, out var binding));
            Assert.True(binding.IsValid);
            Assert.Equal(expected, binding.Format());
        }

        [Fact]
        public void TryParse_RejectsEmptyOrInvalid()
        {
            Assert.False(HotkeyBinding.TryParse("", out _));
            Assert.False(HotkeyBinding.TryParse("Ctrl+Shift", out _));
        }
    }
}
