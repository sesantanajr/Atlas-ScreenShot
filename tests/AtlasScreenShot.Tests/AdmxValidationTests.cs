using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text.RegularExpressions;
using System.Xml.Linq;
using Xunit;

namespace Atlas.ScreenShot.Tests
{
    public class AdmxValidationTests
    {
        private static string FindRepoRoot()
        {
            var dir = new DirectoryInfo(AppDomain.CurrentDomain.BaseDirectory);
            while (dir != null)
            {
                if (File.Exists(Path.Combine(dir.FullName, "packaging", "admx", "AtlasScreenShot.admx")))
                    return dir.FullName;
                dir = dir.Parent;
            }
            throw new DirectoryNotFoundException("Could not locate packaging/admx/AtlasScreenShot.admx");
        }

        [Fact]
        public void AdmxAndAllThreeAdmlFiles_AreValidAndIntuneCompatible()
        {
            string root = FindRepoRoot();
            string admxPath = Path.Combine(root, "packaging", "admx", "AtlasScreenShot.admx");
            XNamespace ns = "http://schemas.microsoft.com/GroupPolicy/2006/07/PolicyDefinitions";
            var admx = XDocument.Load(admxPath);

            string admxRev = (string)admx.Root?.Attribute("revision") ?? string.Empty;
            Assert.Matches(@"^[0-9]{1,4}\.[0-9]{1,5}$", admxRev);
            Assert.Equal("1.26", admxRev);

            // Intune ADMX Import requirement: registry keys must NOT target Software\Microsoft\*
            var policyKeys = admx.Descendants(ns + "policy").Select(p => (string)p.Attribute("key")).ToList();
            Assert.True(policyKeys.Count >= 49, $"Expected >= 49 ADMX policies (UpdateChannel removed in v1.2.6), found {policyKeys.Count}");
            Assert.DoesNotContain(admx.Descendants(ns + "policy"), p => (string)p.Attribute("name") == "Pol_UpdateChannel");
            Assert.All(policyKeys, k => Assert.StartsWith(@"Software\Policies\AtlasScreenShot", k, StringComparison.OrdinalIgnoreCase));

            // Collect every $(string.X) and $(presentation.Y) reference in ADMX
            string rawAdmx = File.ReadAllText(admxPath);
            var strRefs = Regex.Matches(rawAdmx, @"\$\(string\.([A-Za-z0-9_]+)\)").Cast<Match>().Select(m => m.Groups[1].Value).Distinct().ToList();
            var presRefs = Regex.Matches(rawAdmx, @"\$\(presentation\.([A-Za-z0-9_]+)\)").Cast<Match>().Select(m => m.Groups[1].Value).Distinct().ToList();
            Assert.NotEmpty(strRefs);
            Assert.NotEmpty(presRefs);

            foreach (var lang in new[] { "pt-BR", "es-ES", "en-US" })
            {
                string admlPath = Path.Combine(root, "packaging", "admx", lang, "AtlasScreenShot.adml");
                Assert.True(File.Exists(admlPath), $"Missing ADML: {admlPath}");
                var adml = XDocument.Load(admlPath);
                Assert.Equal("1.26", (string)adml.Root?.Attribute("revision"));

                var stringIds = new HashSet<string>(adml.Descendants(ns + "string").Select(s => (string)s.Attribute("id")));
                var presIds = new HashSet<string>(adml.Descendants(ns + "presentation").Select(p => (string)p.Attribute("id")));

                foreach (var sr in strRefs)
                    Assert.Contains(sr, stringIds);
                foreach (var pr in presRefs)
                    Assert.Contains(pr, presIds);
            }
        }
    }
}
