<#
.SYNOPSIS
    A version 2.x updates itself in silence, open beside the clock and without anybody asking, and survives a package that
    breaks halfway.
#>
param(
    [Parameter(Mandatory)][string]$Release,
    [Parameter(Mandatory)][string]$Version,
    # Folders with the version that comes after it: one that works and one that breaks at the end.
    [Parameter(Mandatory)][string]$Next,
    [Parameter(Mandatory)][string]$Broken,
    [Parameter(Mandatory)][string]$NextVersion,
    # The policy ProtectionProfile. With 2 nobody can close the program, and a companion opens it again.
    [int]$Protection = 0,
    # The program of the person stops answering when the update is about to begin.
    [switch]$Hung
)
. "$PSScriptRoot\common.ps1"
Add-Type -Namespace Atlas -Name Native -MemberDefinition '[DllImport("ntdll.dll")] public static extern int NtSuspendProcess(IntPtr process);'
$Crowd = $null

try {
    # The setup opens the program, which looks for a newer version after some seconds. On a slow computer that is before ours
    # is served, and the real one of GitHub would be installed in the middle of the test.
    Set-Policy "CustomUpdateUrl" $Address
    Invoke-Msi "install-$Version" @("/i", "`"$((Resolve-Path "$Release\Atlas-ScreenShot-$Version-x64.msi").Path)`"", "THEME=Light", "PROTECTIONPROFILE=1")
    Assert-Settled $Version
    Close-Program
    if ($Protection) { Set-Policy "ProtectionProfile" $Protection }

    Start-Releases $Broken $NextVersion
    $since = Get-Date
    $program = Open-Program
    Write-Host (Wait-Setup $since 1603)
    $end = (Get-Date).AddMinutes(3)
    do { Start-Sleep -Seconds 1; $s = Get-Updater } while ($s.State -ne "failed" -and (Get-Date) -lt $end)
    Assert ($s.State -eq "failed" -and $s.Version -eq $NextVersion) "the failure was written ($($s.State) $($s.Message))"
    Assert-Settled $Version
    Assert-Reopened $program $Version

    # A company that made the list again on its own server: the PowerShell of Windows writes it in UTF-16.
    $list = Join-Path (Resolve-Path $Next).Path "SHA256SUMS.txt"
    [System.IO.File]::WriteAllText($list, [System.IO.File]::ReadAllText($list), [System.Text.Encoding]::Unicode)
    # A computer in use has hundreds of programs open, and the ones of GitHub are almost empty. The package of 2.0.0 looks at
    # all of them before it leaves, and nothing in the next version can change that.
    if ($Version -ne "2.0.0") {
        $Crowd = 1..200 | ForEach-Object { Start-Process ping.exe -ArgumentList "-n", "900", "127.0.0.1" -WindowStyle Hidden -PassThru }
    }
    Start-Releases $Next $NextVersion
    $since = Get-Date
    # Somebody who does not want to close it by mistake. The setup is not a mistake.
    $program = Open-Program '{"PreventUserExit":true}'
    if ($Hung) {
        $end = (Get-Date).AddMinutes(2)
        while (-not (Select-String -Path $ServerLog -Pattern "GET .*\.msi 200" -Quiet) -and (Get-Date) -lt $end) { Start-Sleep -Milliseconds 100 }
        Assert ([Atlas.Native]::NtSuspendProcess((Get-Process -Id $program).Handle) -eq 0) "the program stopped answering"
    }
    Write-Host (Wait-Setup $since)
    if ($Version -ne "2.0.0") {
        Assert (-not $InUse) "the program had left when Windows Installer looked at the files"
        $look = Get-LongestLook $since
        Assert ($look -le 3000) "it did not look at every program of the computer ($look ms)"
        $refused = Get-Logs | Where-Object LastWriteTime -ge $since | Select-String -Pattern $Refusal
        Assert (-not $refused) "nobody told the setup that the program would stay open ($refused)"
    }
    $end = (Get-Date).AddMinutes(3)
    do { Start-Sleep -Seconds 1; $s = Get-Updater } while ($s.State -ne "installed" -and (Get-Date) -lt $end)
    Assert ($s.State -eq "installed" -and $s.Version -eq $NextVersion) "the update was written ($($s.State) $($s.Message))"
    Assert-Settled $NextVersion
    Assert-Reopened $program $NextVersion
    $d = Get-ItemProperty "$Key\Defaults"
    Assert ("$($d.ThemeMode) $($d.ProtectionProfile)" -eq "Light 1") "the options were kept"
    Remove-Everything
}
catch { Show-Evidence; throw }
finally {
    Stop-Releases
    if ($Crowd) { Stop-Process -InputObject $Crowd -Force -ErrorAction SilentlyContinue }
}
Write-Host "From $Version to $NextVersion in silence: ok"
