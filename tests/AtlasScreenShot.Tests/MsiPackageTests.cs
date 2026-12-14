using System;
using System.IO;
using System.Linq;
using System.Xml.Linq;
using Atlas.ScreenShot.Core;
using Xunit;

namespace Atlas.ScreenShot.Tests
{
    /// <summary>Static checks of packaging/msi/AtlasScreenShot.wxs (the MSI itself is tested by the CI on Windows).</summary>
    public class MsiPackageTests
    {
        private static readonly XNamespace Wix = "http://wixtoolset.org/schemas/v4/wxs";

        private static XDocument LoadWxs()
        {
            var dir = new DirectoryInfo(AppContext.BaseDirectory);
            while (dir != null && !File.Exists(Path.Combine(dir.FullName, "packaging", "msi", "AtlasScreenShot.wxs")))
                dir = dir.Parent;
            Assert.NotNull(dir);
            return XDocument.Load(Path.Combine(dir.FullName, "packaging", "msi", "AtlasScreenShot.wxs"));
        }

        [Fact]
        public void NoCustomAction_RecreatesAnExistingRegistryKey()
        {
            // PowerShell's New-Item -Force deletes an existing registry key with all its subkeys before creating it
            // again: run by the old package during an upgrade, it erased HKLM\Software\AtlasScreenShot.
            XDocument doc = LoadWxs();
            var commands = doc.Descendants(Wix + "CustomAction")
                .Select(ca => (string)ca.Attribute("ExeCommand"))
                .Where(cmd => !string.IsNullOrEmpty(cmd))
                .ToList();

            Assert.NotEmpty(commands);
            foreach (string cmd in commands)
            {
                foreach (string statement in cmd.Split(';'))
                {
                    bool createsRegistryKey = statement.Contains("New-Item", StringComparison.OrdinalIgnoreCase)
                        && statement.Contains("HKLM:", StringComparison.OrdinalIgnoreCase);
                    Assert.False(createsRegistryKey && statement.Contains("-Force", StringComparison.OrdinalIgnoreCase),
                        "New-Item -Force on a registry key: " + statement.Trim());
                }
            }
        }

        [Fact]
        public void EveryRememberedProperty_KeepsCommandLineValueOverRegistry()
        {
            var doc = LoadWxs();
            var searches = doc.Descendants(Wix + "Property")
                .Where(p => p.Element(Wix + "RegistrySearch") != null)
                .ToList();
            Assert.True(searches.Count >= 20, "Expected the public MSI options to be remembered");

            var setProps = doc.Descendants(Wix + "SetProperty").ToList();
            // The window between FindRelatedProducts (25) and AppSearch (50) only fits 24 actions
            Assert.DoesNotContain(setProps, s => (string)s.Attribute("Before") == "AppSearch");

            foreach (var remembered in searches)
            {
                string rememberedId = (string)remembered.Attribute("Id");
                // WiX: a search property must be public (all uppercase)
                Assert.Equal(rememberedId.ToUpperInvariant(), rememberedId);
                Assert.StartsWith("REMEMBERED_", rememberedId);
                string id = rememberedId.Substring("REMEMBERED_".Length);

                var search = remembered.Element(Wix + "RegistrySearch");
                Assert.Equal("HKLM", (string)search.Attribute("Root"));
                Assert.Equal(@"Software\AtlasScreenShot\Defaults", (string)search.Attribute("Key"));
                Assert.Equal("raw", (string)search.Attribute("Type"));

                // The public property has no fixed value (it would hide the remembered one) and reaches the server
                var prop = doc.Descendants(Wix + "Property").Single(p => (string)p.Attribute("Id") == id);
                Assert.Null(prop.Attribute("Value"));
                Assert.Equal("yes", (string)prop.Attribute("Secure"));

                // The remembered value applies only when the property was not passed on the command line
                var use = setProps.Single(s => (string)s.Attribute("Id") == id && (string)s.Attribute("Value") == "[" + rememberedId + "]");
                Assert.Equal("AppSearch", (string)use.Attribute("After"));
                Assert.Equal("NOT " + id + " AND " + rememberedId, (string)use.Attribute("Condition"));

                // A default, when there is one, applies last and only to an empty property
                var defaults = setProps.Where(s => (string)s.Attribute("Id") == id && (string)s.Attribute("Value") != "[" + rememberedId + "]").ToList();
                Assert.True(defaults.Count <= 1);
                foreach (var d in defaults)
                {
                    Assert.Equal("CostInitialize", (string)d.Attribute("Before"));
                    Assert.Equal("NOT " + id, (string)d.Attribute("Condition"));
                }

                // The registry value it is read from is the one the MSI writes
                string regName = (string)search.Attribute("Name");
                Assert.Contains(doc.Descendants(Wix + "RegistryValue"),
                    v => (string)v.Attribute("Name") == regName && (string)v.Attribute("Value") == "[" + id + "]");
            }
        }

        [Fact]
        public void UpdaterTask_IsRegisteredOnInstallAndKeptDuringUpgrades()
        {
            var doc = LoadWxs();
            string taskName = MachineUpdater.TaskPath.Split('\\').Last();
            var register = doc.Descendants(Wix + "CustomAction").Single(c => (string)c.Attribute("Id") == "RegisterUpdaterScheduledTask");
            Assert.Contains(taskName, (string)register.Attribute("ExeCommand"));
            Assert.Contains("S-1-5-18", (string)register.Attribute("ExeCommand"));
            Assert.Contains("--update --silent", (string)register.Attribute("ExeCommand"));
            Assert.Equal("no", (string)register.Attribute("Impersonate"));

            var remove = doc.Descendants(Wix + "Custom").Single(c => (string)c.Attribute("Action") == "RemoveUpdaterScheduledTask");
            Assert.Contains("NOT UPGRADINGPRODUCTCODE", (string)remove.Attribute("Condition"));
        }
    }
}
