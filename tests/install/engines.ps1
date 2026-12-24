# The two ways that Windows has to receive the policies of a company, both used here for real: the engine that Intune talks
# to, asked by this computer instead of by a server, and Group Policy, with the files that its editor writes.

Add-Type -TypeDefinition @'
using System;
using System.Collections.Concurrent;
using System.Runtime.InteropServices;
using System.Threading;

public static class Mdm
{
    [DllImport("mdmlocalmanagement.dll", CharSet = CharSet.Unicode)] static extern uint RegisterDeviceWithLocalManagement(out uint already);
    [DllImport("mdmlocalmanagement.dll", CharSet = CharSet.Unicode)] static extern uint ApplyLocalManagementSyncML(string request, out IntPtr answer);
    [DllImport("kernel32.dll")] static extern IntPtr LocalFree(IntPtr p);

    /// The engine only answers to a thread of this kind, and PowerShell has the other one. It is always the same thread,
    /// because the engine forgets this computer when that thread ends.
    static readonly BlockingCollection<Action> Orders = new BlockingCollection<Action>();
    static Mdm()
    {
        var t = new Thread(() => { foreach (var order in Orders.GetConsumingEnumerable()) order(); });
        t.SetApartmentState(ApartmentState.MTA);
        t.IsBackground = true;
        t.Start();
    }

    static void There(Func<uint> ask)
    {
        uint result = 1;
        using (var done = new ManualResetEventSlim())
        {
            Orders.Add(() => { try { result = ask(); } finally { done.Set(); } });
            done.Wait();
        }
        if (result != 0) throw new Exception("The management engine answered 0x" + result.ToString("X8"));
    }

    public static void Connect() { There(() => RegisterDeviceWithLocalManagement(out _)); }

    public static string Send(string request)
    {
        string text = "";
        There(() =>
        {
            uint result = ApplyLocalManagementSyncML(request, out var answer);
            if (result == 0) { text = Marshal.PtrToStringUni(answer); LocalFree(answer); }
            return result;
        });
        return text;
    }
}
'@

# Without a server, Windows only obeys a computer that says it manages itself.
function Connect-Mdm {
    $key = "HKLM:\SYSTEM\CurrentControlSet\Services\EmbeddedMode\Parameters"
    if (-not (Test-Path $key)) { New-Item $key -Force | Out-Null }
    $id = [guid](Get-CimInstance Win32_ComputerSystemProduct).UUID
    $flags = [System.Security.Cryptography.SHA256]::HashData($id.ToByteArray())
    New-ItemProperty $key -Name "Flags" -PropertyType Binary -Value $flags -Force | Out-Null
    Restart-Service "embeddedmode" -Force
    [Mdm]::Connect()
}

# One order of a server. The answer is a number, like the ones of the web: 200 = done.
function Send-Mdm([ValidateSet("Replace", "Delete")][string]$verb, [string]$uri, [string]$data) {
    $item = if ($verb -eq "Replace") {
        "<Meta><Format xmlns=`"syncml:metinf`">chr</Format><Type xmlns=`"syncml:metinf`">text/plain</Type></Meta><Data><![CDATA[$data]]></Data>"
    }
    $answer = [xml][Mdm]::Send("<SyncBody><$verb><CmdID>1</CmdID><Item><Target><LocURI>$uri</LocURI></Target>$item</Item></$verb></SyncBody>")
    [int]@($answer.SyncML.SyncBody.Status)[-1].Data
}

# Writes the local policies of the computer and of the people, these and no other, and asks Windows to apply them.
function Set-GroupPolicy([hashtable]$computer = @{}, [hashtable]$person = @{}) {
    $folder = "$env:WINDIR\System32\GroupPolicy"
    $registry = "{35378EAC-683F-11D2-A89A-00C04FBBCFA2}"
    foreach ($part in @("Machine", $computer), @("User", $person)) {
        $to = New-Item -ItemType Directory -Path (Join-Path $folder $part[0]) -Force
        $bytes = [System.Collections.Generic.List[byte]]::new([byte[]](0x50, 0x52, 0x65, 0x67, 1, 0, 0, 0))
        $text = { param($s) $bytes.AddRange([System.Text.Encoding]::Unicode.GetBytes($s)) }
        foreach ($name in $part[1].Keys) {
            $v = $part[1][$name]
            $data = $v -is [int] ? [BitConverter]::GetBytes($v) : [System.Text.Encoding]::Unicode.GetBytes("$v`0")
            & $text "[Software\Policies\AtlasScreenShot`0;$name`0;"
            $bytes.AddRange([BitConverter]::GetBytes([int]($v -is [int] ? 4 : 1)))
            & $text ";"
            $bytes.AddRange([BitConverter]::GetBytes([int]$data.Length))
            & $text ";"
            $bytes.AddRange([byte[]]$data)
            & $text "]"
        }
        [System.IO.File]::WriteAllBytes((Join-Path $to "Registry.pol"), $bytes.ToArray())
    }
    # Windows only looks at policies with a number that it has not seen: the computer in the low half, the people in the other.
    $script:GroupPolicyVersion = 1 + [int]$script:GroupPolicyVersion
    Set-Content (Join-Path $folder "gpt.ini") -Encoding ascii @(
        "[General]"
        "gPCMachineExtensionNames=[$registry{D02B1F72-3407-48AE-BA88-E8213C6761F1}]"
        "gPCUserExtensionNames=[$registry{D02B1F73-3407-48AE-BA88-E8213C6761F1}]"
        "Version=$($script:GroupPolicyVersion * 0x10001)")
    gpupdate.exe /force /wait:60 | Out-Null
    Assert ($LASTEXITCODE -eq 0) "Windows applied the group policies"
}
