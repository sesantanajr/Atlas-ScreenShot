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
        public void EveryRememberedProperty_KeepsCommandLineValueOverRegistry()
        {
            var doc = LoadWxs();
            var remembered = doc.Descendants(Wix + "Property")
                .Where(p => p.Element(Wix + "RegistrySearch") != null)
                .ToList();
            Assert.True(remembered.Count >= 20, "Expected the public MSI options to be remembered");

            var setProps = doc.Descendants(Wix + "SetProperty").ToList();
            foreach (var prop in remembered)
            {
                string id = (string)prop.Attribute("Id");
                var search = prop.Element(Wix + "RegistrySearch");
                Assert.Equal("HKLM", (string)search.Attribute("Root"));
                Assert.Equal(@"Software\AtlasScreenShot\Defaults", (string)search.Attribute("Key"));
                Assert.Equal("raw", (string)search.Attribute("Type"));
                Assert.Null(prop.Attribute("Value")); // a fixed default would be applied before the registry is read
                Assert.Equal("yes", (string)prop.Attribute("Secure"));

                // Saved before AppSearch, restored after it
                Assert.Contains(setProps, s => (string)s.Attribute("Id") == "AtlasCmdLine" + id &&
                                                (string)s.Attribute("Value") == "[" + id + "]" &&
                                                (string)s.Attribute("Before") == "AppSearch");
                Assert.Contains(setProps, s => (string)s.Attribute("Id") == id &&
                                                (string)s.Attribute("Value") == "[AtlasCmdLine" + id + "]" &&
                                                (string)s.Attribute("After") == "AppSearch");

                // The registry value the property is read from is the one the MSI writes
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
