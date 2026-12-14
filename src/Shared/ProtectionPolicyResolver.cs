using System;
using System.Collections.Generic;
using System.IO;

namespace Atlas.ScreenShot.Shared
{
    /// <summary>
    /// Single source of truth for the anti-termination / Guardian decision.
    /// Compiled (linked) into BOTH AtlasScreenShot.exe and AtlasGuardian.exe so the two processes can never
    /// disagree about whether the Guardian is required. A disagreement used to make the app respawn a Guardian
    /// that immediately decided it was not needed and exited (2–5 processes per second, forever).
    /// </summary>
    internal static class ProtectionPolicyResolver
    {
        /// <summary>Guardian exit code meaning "policy says I am not required": the app must not respawn it.</summary>
        public const int GuardianExitNotRequired = 3;

        /// <summary>
        /// Derives the baseline from the MSI machine defaults (HKLM\Software\AtlasScreenShot\Defaults), used only when
        /// the user has no settings.json yet. The MSI always writes every property ("0" when not requested), so a
        /// protection profile can only raise the individual flags, never lower them.
        /// </summary>
        public static ProtectionState ResolveMsiDefaults(int? profile, bool preventExit, bool watchdog, bool dacl, bool autoStart)
        {
            int p = Clamp(profile ?? 0);
            if (p >= 1) preventExit = true;
            if (p >= 2) { watchdog = true; dacl = true; }
            if (preventExit) autoStart = true;
            return new ProtectionState(preventExit, watchdog, dacl, autoStart);
        }

        /// <summary>
        /// Applies the merged policy layer (HKCU then HKLM, HKLM wins; null = not configured) on top of the user's
        /// baseline. Protection policies are enforced in every mode; in SeedDefaults mode callers pass a null
        /// StartWithWindows policy, which is only a seed there.
        /// </summary>
        public static ProtectionState Resolve(
            bool basePreventExit, bool baseWatchdog, bool baseDacl, bool baseAutoStart,
            int? policyProfile, bool? policyPreventExit, bool? policyWatchdog, bool? policyDacl, bool? policyAutoStart)
        {
            bool preventExit = basePreventExit;
            bool watchdog = baseWatchdog;
            bool dacl = baseDacl;
            bool autoStart = policyAutoStart ?? baseAutoStart;

            int? profile = policyProfile.HasValue ? Clamp(policyProfile.Value) : (int?)null;

            if (profile.HasValue)
            {
                if (profile.Value >= 1) preventExit = true;
                if (profile.Value >= 2)
                {
                    watchdog = true;
                    dacl = true;
                }
            }

            if (policyPreventExit.HasValue)
            {
                preventExit = policyPreventExit.Value;
                // An explicit PreventUserExit=1 implies the resilient tier, except when the admin explicitly chose
                // the ManagedTray profile (1), which by definition keeps the Guardian off.
                if (policyPreventExit.Value && profile != 1)
                {
                    watchdog = true;
                    dacl = true;
                }
            }

            // Explicit per-feature policies always win over profile-derived values.
            if (policyWatchdog.HasValue) watchdog = policyWatchdog.Value;
            if (policyDacl.HasValue) dacl = policyDacl.Value;

            if (preventExit) autoStart = true;
            return new ProtectionState(preventExit, watchdog, dacl, autoStart);
        }

        private static int Clamp(int v) => v < 0 ? 0 : (v > 2 ? 2 : v);
    }

    internal readonly struct ProtectionState
    {
        public ProtectionState(bool preventExit, bool watchdog, bool dacl, bool autoStart)
        {
            PreventExit = preventExit;
            Watchdog = watchdog;
            Dacl = dacl;
            AutoStart = autoStart;
        }

        public bool PreventExit { get; }
        public bool Watchdog { get; }
        public bool Dacl { get; }
        public bool AutoStart { get; }

        /// <summary>The Guardian process is required if and only if the watchdog is on.</summary>
        public bool GuardianRequired => Watchdog;

        /// <summary>The scheduled logon task is needed when anything must come back at logon.</summary>
        public bool StartAtLogon => AutoStart || PreventExit || Watchdog;
    }

    /// <summary>
    /// Sliding-window circuit breaker for process respawns. Allows quick recovery from occasional kills but stops
    /// a crash loop: after <c>maxSpawns</c> inside <c>window</c>, it demands an exponentially growing pause.
    /// Pure logic with an injectable clock so it can be unit-tested.
    /// </summary>
    internal sealed class RespawnBreaker
    {
        private readonly Queue<DateTime> _spawns = new Queue<DateTime>();
        private readonly int _maxSpawns;
        private readonly TimeSpan _window;
        private readonly TimeSpan _maxPause;
        private int _trips;

        public RespawnBreaker(int maxSpawns, TimeSpan window, TimeSpan maxPause)
        {
            _maxSpawns = Math.Max(1, maxSpawns);
            _window = window;
            _maxPause = maxPause;
        }

        /// <summary>Returns how long the caller must wait before spawning again (Zero = spawn now).</summary>
        public TimeSpan NextDelay(DateTime nowUtc)
        {
            while (_spawns.Count > 0 && nowUtc - _spawns.Peek() > _window)
                _spawns.Dequeue();

            if (_spawns.Count < _maxSpawns)
            {
                if (_spawns.Count == 0) _trips = 0;
                return TimeSpan.Zero;
            }

            double seconds = 15 * Math.Pow(2, Math.Min(_trips, 10));
            var pause = TimeSpan.FromSeconds(Math.Min(seconds, _maxPause.TotalSeconds));
            return pause;
        }

        /// <summary>Records a spawn. Call after <see cref="NextDelay"/> returned Zero or its pause has elapsed.</summary>
        public void RecordSpawn(DateTime nowUtc, bool afterPause)
        {
            if (afterPause) _trips++;
            _spawns.Enqueue(nowUtc);
        }

        public bool IsTripped(DateTime nowUtc) => NextDelay(nowUtc) > TimeSpan.Zero;
    }

    /// <summary>Tiny size-capped local log for resilience events (no personal data, no keystrokes).</summary>
    internal static class ResilienceLog
    {
        private const long MaxBytes = 256 * 1024;
        private static readonly object Gate = new object();

        public static void Write(string source, string message)
        {
            try
            {
                string dir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "AtlasScreenShot", "Logs");
                Directory.CreateDirectory(dir);
                string path = Path.Combine(dir, "resilience.log");
                lock (Gate)
                {
                    var fi = new FileInfo(path);
                    if (fi.Exists && fi.Length > MaxBytes)
                    {
                        string old = path + ".1";
                        try { File.Delete(old); } catch { }
                        try { File.Move(path, old); } catch { }
                    }
                    File.AppendAllText(path, $"{DateTime.UtcNow:O} [{source}] {message}{Environment.NewLine}");
                }
            }
            catch { }
        }
    }
}
