using Atlas.ScreenShot.Core;
using Xunit;

namespace Atlas.ScreenShot.Tests
{
    public class HotkeyParserTests
    {
        [Theory]
        [InlineData("PrintScreen", "PrintScreen")]
        [InlineData("Print Screen", "PrintScreen")]
        [InlineData("Print-Screen", "PrintScreen")]
        [InlineData("Print", "PrintScreen")]
        [InlineData("PrtSc", "PrintScreen")]
        [InlineData("PrtScn", "PrintScreen")]
        [InlineData("SysRq", "PrintScreen")]
        [InlineData("Impr Pant", "PrintScreen")]
        [InlineData("Fn+Print", "PrintScreen")]
        [InlineData("Fn+PrintScreen", "PrintScreen")]
        [InlineData("Print+Fn", "PrintScreen")]
        [InlineData("Ctrl+Fn+Print", "Ctrl+PrintScreen")]
        [InlineData("Alt+PrintScreen", "Alt+PrintScreen")]
        [InlineData("Ctrl+PrintScreen", "Ctrl+PrintScreen")]
        [InlineData("Shift+PrintScreen", "Shift+PrintScreen")]
        [InlineData("Ctrl+Shift+S", "Ctrl+Shift+S")]
        [InlineData("Ctrl+Shift+O", "Ctrl+Shift+O")]
        [InlineData("Ctrl+Shift+C", "Ctrl+Shift+C")]
        [InlineData("Ctrl+Alt+PrintScreen", "Ctrl+Alt+PrintScreen")]
        [InlineData("Shift+F10", "Shift+F10")]
        [InlineData("F12", "F12")]
        [InlineData("Fn+PrtSc", "PrintScreen")]
        [InlineData("Capturar Tela", "PrintScreen")]
        [InlineData("AltGr+PrintScreen", "Ctrl+Alt+PrintScreen")]
        [InlineData("Win+Shift+S", "Shift+Win+S")]
        [InlineData("Ctrl+Shift+L", "Ctrl+Shift+L")]
        [InlineData("Ctrl+Shift+R", "Ctrl+Shift+R")]
        [InlineData("Ctrl+Insert", "Ctrl+Insert")]
        [InlineData("Shift+Pause", "Shift+Pause")]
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
            Assert.False(HotkeyBinding.TryParse("Ctrl+InvalidKeyName", out _));
        }

        [Fact]
        public void NormalizeShortcutOrDefault_FallsBackCleanly()
        {
            Assert.Equal("PrintScreen", HotkeyBinding.NormalizeShortcutOrDefault("Fn + Print Screen", "F12"));
            Assert.Equal("PrintScreen", HotkeyBinding.NormalizeShortcutOrDefault("invalid", "PrintScreen"));
        }

        [Fact]
        public void FindDuplicateShortcuts_DetectsCustomShortcutConflicts()
        {
            var settings = new AppSettings
            {
                PrimaryPrintHotkey = "Ctrl+Shift+S",
                RegionHotkey = "Ctrl+Shift+S",
                FreeformHotkey = "F10",
                RepeatLastRegionHotkey = "F10"
            };

            var dupes = HotkeyManager.FindDuplicateShortcuts(settings);
            Assert.Contains("Ctrl+Shift+S", dupes);
            Assert.Contains("F10", dupes);
            Assert.Equal(2, dupes.Count);
        }
    }
}
