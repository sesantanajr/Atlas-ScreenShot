// What the updater of 1.x finds around itself. The names below live in its own namespace, so they are used instead of
// the ones in System and its source compiles exactly as it was published. Nothing reaches the network, starts a process
// or touches the folders of whoever runs the test.
using System;
using System.Collections.Generic;
using System.IO;
using System.Net;
using System.Net.Http;
using System.Threading;
using System.Threading.Tasks;

namespace Atlas.ScreenShot
{
    public static class App
    {
        public static string AppVersion = "0.0.0";
    }
}

namespace Atlas.ScreenShot.Localization
{
    public static class Loc
    {
        public static string Get(string key) => key;
        public static string Format(string key, params object[] values) => key;
    }
}

namespace Atlas.ScreenShot.Core
{
    /// <summary>The computer of the test.</summary>
    public static class Scene
    {
        public static string Release, Version, Root;
        public static bool Msi, Elevated, OnlyApi, Damaged;
        public static readonly List<ProcessStartInfo> Started = new();
        public static readonly List<string> Asked = new();

        public static string Exe => Path.Combine(Root, "app", "AtlasScreenShot.exe");
    }

    public sealed class HttpClientHandler : HttpMessageHandler
    {
        private const string Repo = "https://github.com/sesantanajr/Atlas-ScreenShot/releases";
        public bool AllowAutoRedirect { get; set; }
        public DecompressionMethods AutomaticDecompression { get; set; }

        protected override Task<HttpResponseMessage> SendAsync(HttpRequestMessage request, CancellationToken ct)
        {
            string url = request.RequestUri.ToString();
            Scene.Asked.Add($"{request.Method} {url}");
            var answer = new HttpResponseMessage(HttpStatusCode.NotFound) { RequestMessage = request, Content = new StringContent("") };
            string tag = $"{Repo}/tag/v{Scene.Version}", files = $"{Repo}/download/v{Scene.Version}/";
            if (url == $"{Repo}/latest" && !Scene.OnlyApi)
            {
                // GitHub redirects to the page of the version, and the client follows it.
                answer.StatusCode = HttpStatusCode.OK;
                answer.RequestMessage = new HttpRequestMessage(request.Method, tag);
            }
            else if (url.StartsWith("https://api.github.com/repos/sesantanajr/Atlas-ScreenShot/releases", StringComparison.Ordinal))
            {
                string one = $"{{\"tag_name\":\"v{Scene.Version}\",\"draft\":false,\"prerelease\":false,\"html_url\":\"{tag}\"}}";
                answer.StatusCode = HttpStatusCode.OK;
                answer.Content = new StringContent(url.EndsWith("/latest", StringComparison.Ordinal) ? one : $"[{one}]");
            }
            else if (url.StartsWith(files, StringComparison.Ordinal))
            {
                string path = Path.Combine(Scene.Release, Path.GetFileName(url));
                if (File.Exists(path))
                {
                    byte[] bytes = File.ReadAllBytes(path);
                    if (Scene.Damaged && !path.EndsWith(".txt", StringComparison.Ordinal)) bytes[bytes.Length / 2] ^= 1;
                    answer.StatusCode = HttpStatusCode.OK;
                    answer.Content = new ByteArrayContent(bytes);
                }
            }
            return Task.FromResult(answer);
        }
    }

    public static class Environment
    {
        public enum SpecialFolder { LocalApplicationData, CommonApplicationData }
        public static string ProcessPath => Scene.Exe;
        public static string SystemDirectory => System.Environment.SystemDirectory;
        public static string GetFolderPath(SpecialFolder folder) => Path.Combine(Scene.Root, folder.ToString());
    }

    public sealed class WindowsPrincipal
    {
        public WindowsPrincipal(System.Security.Principal.WindowsIdentity _) { }
        public bool IsInRole(System.Security.Principal.WindowsBuiltInRole _) => Scene.Elevated;
    }

    public enum ProcessWindowStyle { Normal, Hidden }

    public sealed class ProcessStartInfo
    {
        public string FileName, Arguments = "", Verb = "", WorkingDirectory = "";
        public bool UseShellExecute, CreateNoWindow;
        public ProcessWindowStyle WindowStyle;
    }

    public sealed class Process : IDisposable
    {
        public sealed class Module { public string FileName => Scene.Exe; }
        public Module MainModule => new();
        public int Id => 4242;
        public int ExitCode => 0;
        public static Process GetCurrentProcess() => new();
        public static Process Start(ProcessStartInfo info) { Scene.Started.Add(info); return new(); }
        public Task WaitForExitAsync(CancellationToken ct = default) => Task.CompletedTask;
        public void Dispose() { }
    }

    public sealed class AppSettings
    {
        public bool EnableAutoUpdate = true, AllowPrerelease;
        public string AutoUpdateMode = "AutoInstall", UpdateChannel = "Stable", CustomUpdateUrl = "", LastUpdateCheckUtc = "";
        public int UpdateCheckIntervalHours = 24;
    }

    public static class ConfigStore
    {
        public static readonly AppSettings Effective = new();
        public static AppSettings UserSettings => Effective;
        public static void Save(bool raiseEvent = true) { }
    }

    public static class SelfInstallerService
    {
        public static bool IsMachineMsiInstalled() => Scene.Msi;
        public static void RefreshRegisteredVersion(string version) { }
    }

    public static class WatchdogService
    {
        public static void BeginMaintenanceWindow(TimeSpan time) { }
        public static void ClearMaintenanceWindow() { }
        public static void StopGuardianFromMainProcess() { }
    }

    public static class MachineUpdater
    {
        public static void WriteStatus(string state, string version, string message, string log) { }
    }
}
