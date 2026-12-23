// Runs the updater of one version 1.x, as it was published, against the files of a new release:
//   LegacyUpdate <version 1.x> <folder of the release> <new version>
using System;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Security.Cryptography;
using System.Threading.Tasks;
using Atlas.ScreenShot;
using Atlas.ScreenShot.Core;

string old = args[0];
(Scene.Release, Scene.Version) = (Path.GetFullPath(args[1]), args[2]);
App.AppVersion = old;
string root = Directory.CreateTempSubdirectory("atlas-legacy-").FullName;
// The first versions download to the temporary folder.
foreach (string name in new[] { "TMP", "TEMP" }) System.Environment.SetEnvironmentVariable(name, root);
int failures = 0;

try
{
    string msi = $"Atlas-ScreenShot-{Scene.Version}-x64.msi", zip = $"Atlas-ScreenShot-{Scene.Version}-portable-x64.zip";
    string exe = Hash(ZipFile.OpenRead(Path.Combine(Scene.Release, zip)).GetEntry("AtlasScreenShot.exe")!.Open());

    await Case("finds the version", msi: false, elevated: false, async () =>
    {
        var found = await UpdateService.CheckForUpdatesAsync();
        Check(found.UpdateAvailable, found.ErrorMessage ?? "not seen as newer");
        Check(found.LatestRelease.Version == Scene.Version, found.LatestRelease.Version);
    });
    await Case("finds the version when only the API answers", msi: false, elevated: false, async () =>
    {
        Scene.OnlyApi = true;
        var found = await UpdateService.CheckForUpdatesAsync();
        Check(found.UpdateAvailable && found.LatestRelease.Version == Scene.Version, found.ErrorMessage ?? "not found");
    });
    foreach (bool elevated in new[] { true, false })
        await Case($"installs the MSI {(elevated ? "as the system" : "for a person")}", msi: true, elevated, async () =>
        {
            var (ok, message) = await Update();
            Check(ok, message);
            Check(Scene.Started.Count == 1, "nothing was started");
            string command = Command(Scene.Started[0]);
            Check(command.Contains(elevated ? "/qn" : "/passive") || Silent(old), command);
            Check(command.Contains("/norestart"), command);
            string file = command.Split('"').First(p => p.EndsWith(msi, StringComparison.OrdinalIgnoreCase));
            Check(Hash(File.OpenRead(file)) == Hash(File.OpenRead(Path.Combine(Scene.Release, msi))), "another file");
            Console.WriteLine($"      {(Scene.Started[0].Verb == "runas" ? "(asks for permission) " : "")}{command.Replace(root, "...")}");
        });
    await Case("replaces a portable copy", msi: false, elevated: false, async () =>
    {
        var (ok, message) = await Update();
        Check(ok, message);
        Check(Hash(File.OpenRead(Scene.Exe)) == exe, "the program is not the one in the package");
        Check(File.ReadAllText(Scene.Exe + ".old") == "version 1", "the previous program was not kept");
        // 2.x does not have a companion program: the old one stays until the new version puts it away.
        var started = Scene.Started.Single();
        Check(started.FileName == Scene.Exe && started.Arguments.StartsWith("--background"), started.Arguments);
        Console.WriteLine($"      opens the new one with {started.Arguments}");
    });
    await Case("refuses a damaged package", msi: false, elevated: false, async () =>
    {
        Scene.Damaged = true;
        var (ok, message) = await Update();
        Check(!ok && message.Contains("SHA-256"), $"accepted: {message}");
        Check(Scene.Started.Count == 0 && File.ReadAllText(Scene.Exe) == "version 1", "something changed");
    });
}
finally
{
    GC.Collect();
    GC.WaitForPendingFinalizers();
    Directory.Delete(root, true);
}
return failures;

// 1.1.0 and 1.2.0 run "msiexec /qn" for everybody. Without administrator rights Windows refuses it.
static bool Silent(string version) => version is "1.1.0" or "1.2.0";

async Task Case(string name, bool msi, bool elevated, Func<Task> test)
{
    (Scene.Msi, Scene.Elevated, Scene.OnlyApi, Scene.Damaged) = (msi, elevated, false, false);
    Scene.Started.Clear();
    Scene.Root = Path.Combine(root, Guid.NewGuid().ToString("N")[..8]);
    Directory.CreateDirectory(Path.GetDirectoryName(Scene.Exe)!);
    File.WriteAllText(Scene.Exe, "version 1");
    try
    {
        await test();
        Console.WriteLine($"  ok  {old}: {name}");
    }
    catch (Exception e)
    {
        failures++;
        Console.WriteLine($"FAIL  {old}: {name}: {e.Message}");
    }
}

async Task<(bool, string)> Update()
{
    var found = await UpdateService.CheckForUpdatesAsync();
    // The older ones answer with two values and the others with three.
    dynamic r = await UpdateService.DownloadAndApplyUpdateAsync(found.LatestRelease, silent: true);
    return ((bool)r.Item1, (string)r.Item2);
}

// The first versions write the command in a batch file.
static string Command(ProcessStartInfo p) =>
    p.FileName == "cmd.exe"
        ? File.ReadAllLines(p.Arguments.Split('"')[1]).Single(l => l.StartsWith("msiexec"))
        : $"{Path.GetFileName(p.FileName)} {p.Arguments}";

static void Check(bool ok, string message)
{
    if (!ok) throw new Exception(message);
}

static string Hash(Stream s)
{
    using (s) return Convert.ToHexString(SHA256.HashData(s));
}
