using System;
using System.Linq;
using System.Text.RegularExpressions;

namespace Atlas.ScreenShot.Core
{
    /// <summary>
    /// Pure, side-effect-free rules of the updater (versions, update source, release selection, checksums and
    /// msiexec results). Kept free of WPF/registry dependencies so they are unit-tested on any platform.
    /// </summary>
    public static class UpdateRules
    {
        public const string DefaultRepoSlug = "sesantanajr/Atlas-ScreenShot";

        public static bool IsNewerVersion(string candidate, string current)
        {
            int? cmp = CompareSemVer(candidate, current);
            return cmp.HasValue && cmp.Value > 0;
        }

        public static Version ParseSemVer(string raw)
        {
            return TrySplitSemVer(raw, out var core, out _) ? core : null;
        }

        /// <summary>
        /// SemVer 2.0 comparison: numeric core first, then a release outranks any pre-release of the same core
        /// (1.3.0 &gt; 1.3.0-beta.2 &gt; 1.3.0-beta.1). Previously the suffix was discarded, so a beta user never
        /// received the final release. Returns null when either side is not a version.
        /// </summary>
        public static int? CompareSemVer(string a, string b)
        {
            if (!TrySplitSemVer(a, out var coreA, out string preA) || !TrySplitSemVer(b, out var coreB, out string preB))
                return null;
            int c = coreA.CompareTo(coreB);
            if (c != 0) return c;
            if (string.IsNullOrEmpty(preA) && string.IsNullOrEmpty(preB)) return 0;
            if (string.IsNullOrEmpty(preA)) return 1;
            if (string.IsNullOrEmpty(preB)) return -1;

            string[] ia = preA.Split('.');
            string[] ib = preB.Split('.');
            for (int i = 0; i < Math.Min(ia.Length, ib.Length); i++)
            {
                bool na = long.TryParse(ia[i], out long xa);
                bool nb = long.TryParse(ib[i], out long xb);
                int r = na && nb ? xa.CompareTo(xb)
                      : na ? -1
                      : nb ? 1
                      : string.CompareOrdinal(ia[i], ib[i]);
                if (r != 0) return Math.Sign(r);
            }
            return ia.Length.CompareTo(ib.Length);
        }

        private static bool TrySplitSemVer(string raw, out Version core, out string preRelease)
        {
            core = null;
            preRelease = string.Empty;
            if (string.IsNullOrWhiteSpace(raw)) return false;
            var m = Regex.Match(raw.Trim(), @"^v?(?<ver>\d+\.\d+(?:\.\d+)?(?:\.\d+)?)(?:-(?<pre>[0-9A-Za-z.\-]+))?(?:\+[0-9A-Za-z.\-]+)?$", RegexOptions.IgnoreCase);
            if (!m.Success) return false;
            if (!Version.TryParse(m.Groups["ver"].Value, out var v)) return false;
            core = new Version(v.Major, v.Minor, Math.Max(0, v.Build), Math.Max(0, v.Revision));
            preRelease = m.Groups["pre"].Success ? m.Groups["pre"].Value : string.Empty;
            return true;
        }

        /// <summary>A plain numeric version (1.2.6): no pre-release suffix, no build metadata.</summary>
        public static bool IsStableVersion(string version)
        {
            return !string.IsNullOrWhiteSpace(version) &&
                   Regex.IsMatch(version.Trim(), @"^v?\d+\.\d+(?:\.\d+)?(?:\.\d+)?$", RegexOptions.IgnoreCase) &&
                   ParseSemVer(version) != null;
        }

        public static string ExtractVersionFromReleaseUrl(string url)
        {
            if (string.IsNullOrWhiteSpace(url)) return null;
            // Stable releases only: a tag with a pre-release suffix (v1.3.0-beta.1, v1.3.0-rc.1) is not an update.
            var m = Regex.Match(url, @"/releases/tag/v?(?<v>\d+\.\d+(?:\.\d+)?(?:\.\d+)?)/?$", RegexOptions.IgnoreCase);
            return m.Success ? m.Groups["v"].Value : null;
        }

        public static string FindExpectedSha256(string sha256SumsContent, string fileName)
        {
            if (string.IsNullOrWhiteSpace(sha256SumsContent) || string.IsNullOrWhiteSpace(fileName)) return null;
            foreach (var rawLine in sha256SumsContent.Split(new[] { '\r', '\n' }, StringSplitOptions.RemoveEmptyEntries))
            {
                var m = Regex.Match(rawLine.Trim(), @"^(?<hash>[0-9a-fA-F]{64})\s+\*?(?<name>.+)$");
                if (m.Success && m.Groups["name"].Value.Trim().Equals(fileName, StringComparison.OrdinalIgnoreCase))
                    return m.Groups["hash"].Value.ToUpperInvariant();
            }
            return null;
        }

        /// <summary>
        /// Validates a custom update source: allows either a clean GitHub "owner/repo" slug or an explicit HTTPS URL.
        /// Rejects plain HTTP, file://, UNC, or script URIs to prevent MITM supply-chain tampering.
        /// </summary>
        public static bool TryResolveSafeUpdateEndpoint(string rawCustomUrl, out string repoSlug, out string repoBaseUrl)
        {
            repoSlug = DefaultRepoSlug;
            repoBaseUrl = $"https://github.com/{DefaultRepoSlug}";
            if (string.IsNullOrWhiteSpace(rawCustomUrl)) return true;

            string custom = rawCustomUrl.Trim().TrimEnd('/');
            if (custom.Contains("://") || custom.StartsWith(@"\\", StringComparison.OrdinalIgnoreCase))
            {
                if (!Uri.TryCreate(custom, UriKind.Absolute, out var uri) ||
                    !uri.Scheme.Equals("https", StringComparison.OrdinalIgnoreCase) ||
                    !string.IsNullOrEmpty(uri.UserInfo) || !string.IsNullOrEmpty(uri.Query) || !string.IsNullOrEmpty(uri.Fragment))
                    return false;

                // The REST API host is not a release base URL (it used to produce broken download links).
                if (uri.Host.Equals("api.github.com", StringComparison.OrdinalIgnoreCase))
                    return false;

                if (IsGitHubHost(uri.Host))
                {
                    // https://github.com/owner/repo  ->  slug owner/repo (the old code kept querying the DEFAULT repo)
                    var segs = uri.AbsolutePath.Trim('/').Split('/');
                    if (segs.Length != 2 || !Regex.IsMatch(segs[0] + "/" + segs[1], @"^[A-Za-z0-9_.\-]+/[A-Za-z0-9_.\-]+$"))
                        return false;
                    repoSlug = segs[0] + "/" + segs[1];
                    repoBaseUrl = $"https://github.com/{repoSlug}";
                    return true;
                }

                repoSlug = null; // GitHub-compatible mirror (Gitea/Forgejo/static): discovered by its own /releases/latest
                repoBaseUrl = custom;
                return true;
            }

            if (Regex.IsMatch(custom, @"^[A-Za-z0-9_.\-]+/[A-Za-z0-9_.\-]+$"))
            {
                repoSlug = custom;
                repoBaseUrl = $"https://github.com/{repoSlug}";
                return true;
            }
            return false;
        }

        /// <summary>Exact host match (the old substring test accepted hosts such as github.com.evil.example).</summary>
        public static bool IsGitHubHost(string host)
        {
            return string.Equals(host, "github.com", StringComparison.OrdinalIgnoreCase) ||
                   string.Equals(host, "www.github.com", StringComparison.OrdinalIgnoreCase);
        }

        public static bool IsGitHubBaseUrl(string baseUrl)
        {
            return Uri.TryCreate(baseUrl, UriKind.Absolute, out var u) && IsGitHubHost(u.Host);
        }

        /// <summary>
        /// Picks the highest stable release from GitHub release JSON (one object from /releases/latest, or an array):
        /// drafts, pre-releases and tags with a pre-release suffix are ignored.
        /// </summary>
        public static string PickLatestStableRelease(string releasesJson)
        {
            if (string.IsNullOrWhiteSpace(releasesJson)) return null;
            try
            {
                using (var doc = System.Text.Json.JsonDocument.Parse(releasesJson))
                {
                    var root = doc.RootElement;
                    var items = root.ValueKind == System.Text.Json.JsonValueKind.Array ? root.EnumerateArray().ToArray() : new[] { root };
                    string best = null;
                    foreach (var rel in items)
                    {
                        if (rel.ValueKind != System.Text.Json.JsonValueKind.Object) continue;
                        if (rel.TryGetProperty("draft", out var d) && d.ValueKind == System.Text.Json.JsonValueKind.True) continue;
                        if (rel.TryGetProperty("prerelease", out var p) && p.ValueKind == System.Text.Json.JsonValueKind.True) continue;
                        if (!rel.TryGetProperty("tag_name", out var t) || t.ValueKind != System.Text.Json.JsonValueKind.String) continue;
                        string ver = t.GetString()?.Trim().TrimStart('v', 'V');
                        if (!IsStableVersion(ver)) continue;
                        if (best == null || (CompareSemVer(ver, best) ?? 0) > 0)
                            best = ver;
                    }
                    return best;
                }
            }
            catch
            {
                return null;
            }
        }

        /// <summary>Maps msiexec exit codes (https://learn.microsoft.com/windows/win32/msi/error-codes).</summary>
        public static (bool Success, string Message, bool Retryable) InterpretMsiExitCode(int exitCode, string logPath, string userCancelledMessage = "Installation cancelled by the user.")
        {
            switch (exitCode)
            {
                case 0: return (true, "MSI update installed.", false);
                case 3010: return (true, "MSI update installed; a restart is required to finish.", false);
                case 1641: return (true, "MSI update installed; Windows is restarting.", false);
                case 1618: return (false, "Another installation is already in progress (1618). The update will be retried.", true);
                case 1602: return (false, userCancelledMessage, false);
                default: return (false, $"MSI update failed with exit code {exitCode}. Log: {logPath}", exitCode == 1603);
            }
        }

    }
}
