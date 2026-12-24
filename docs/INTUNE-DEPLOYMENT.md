# Deploying with Microsoft Intune

The short reference for administrators. The same subject with every step and pictures, in English, Portuguese and Spanish, is in the wiki: [Enterprise](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Enterprise-Intune-and-ADMX-Policies) and [Policies: step by step](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Policies-Step-by-Step).

The files are on the [page of each release](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest): the MSI, and `-admx-policies.zip` with the policies, the scripts of [`packaging/intune`](https://github.com/sesantanajr/Atlas-ScreenShot/tree/main/packaging/intune) and this guide. The MSI needs no .NET or any other component.

1. Publish the MSI for a pilot group, as a [Win32 app](#win32-app) or as a [line-of-business app](#line-of-business-app).
2. Import the [policies](#policies) and create a profile.
3. [Check a computer](#check-a-computer) of the pilot.
4. Extend it. The next versions install themselves, unless you decide [otherwise](#updates).

Atlas runs on Windows 10 1809 or newer, 64-bit. Windows 11 24H2 or newer is recommended. On Arm it needs Windows 11, which runs it through emulation.

## Win32 app

The recommended type: it has detection rules, dependencies and notifications, and works with Autopilot. Create two folders, `atlas` and `ready`. In `atlas`, put only the MSI, `Install-AtlasScreenShot.ps1` and `Uninstall-AtlasScreenShot.ps1`, because everything in it goes into the app. Then pack it:

```powershell
.\IntuneWinAppUtil.exe -c .\atlas -s Install-AtlasScreenShot.ps1 -o .\ready -q
```

**Apps › All Apps › Create › Windows app (Win32)**:

| Field | Value |
| --- | --- |
| Install command | `powershell.exe -NoProfile -ExecutionPolicy Bypass -File Install-AtlasScreenShot.ps1 -Language en-US -CompanyName "Contoso"` |
| Uninstall command | `powershell.exe -NoProfile -ExecutionPolicy Bypass -File Uninstall-AtlasScreenShot.ps1` |
| Install behavior | System |
| Device restart behavior | No specific action |
| Operating system architecture | 64-bit and, if you have Arm computers with Windows 11, ARM64 |
| Minimum operating system | Windows 10 1809, or the minimum of your company |
| Detection rule | Custom script: `Detect-AtlasScreenShot.ps1`. Change `$MinVersion` in the file when you require a newer version |

The install script gives the MSI only what you write in the command. Everything else keeps the value of the previous installation. Up to 1.2.7 the script imposed its own defaults in every upgrade.

The options are the parameters at the top of the script, and the [wiki](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Updates-and-Silent-Install#installer-options) describes each one. Almost all are starting values: to enforce something, use a policy. They are written when a version is installed or replaced, and a repair does not change them.

The code `3010` says that another program was reading a file of Atlas during the installation. The new version is installed. If that file was `AtlasScreenShot.exe`, the previous version stays in use until Windows restarts. The three scripts know it: the computer counts as up to date, and nothing is installed twice. Atlas 2.0.0 and 2.0.1 do not: whoever leaves them this way goes on looking for the same update, once a day, until the restart. From 2.0.2 on, if the restart does not bring the new version, the health script says so and the remediation installs it again.

The restart matters more when leaving 1.x, because that version does not open again: there is no Atlas until then. The task that opens Atlas when somebody signs in comes back with the next version, or with `Register-AtlasGuardianScheduledTask.ps1`.

Intune runs these commands in the 32-bit PowerShell, and the scripts work in it. **The uninstall script of 2.0.0 and 2.0.1 did not:** it answered that it had removed Atlas and removed nothing. Replace it if you published one of them.

Logs: `%ProgramData%\Microsoft\IntuneManagementExtension\Logs\AtlasScreenShot-Install.log` and `AtlasScreenShot-Uninstall.log`.

## Line-of-business app

Simpler: no script and no detection rule. This type [accepts only one argument](https://learn.microsoft.com/intune/app-management/deployment/add-lob-windows), so use it when you need no option of the installer. The language, the name of the company and the rest can come from the [policies](#policies).

**Apps › All Apps › Create › Line-of-business app.** Upload `Atlas-ScreenShot-<version>-x64.msi`, write `/qn` in **Command-line arguments**, and set **Ignore app version** to **Yes**, because the program updates itself and Intune would otherwise report a different version as a failure.

**Choose Win32 if you may want to remove Atlas through Intune one day.** With this type, Windows only finds the exact version that it installed: after Atlas updates itself, an **Uninstall** assignment removes nothing. If you have already published it this way, take the assignments of the app away and send `Uninstall-AtlasScreenShot.ps1` as a [platform script](https://learn.microsoft.com/intune/device-management/tools/run-powershell-scripts-windows), with **No** in the logged-on credentials and in the signature check. Delete the script from Intune afterwards.

Do not mix line-of-business and Win32 apps on computers that go through Autopilot: [Microsoft warns](https://learn.microsoft.com/intune/device-enrollment/windows/setup-status-page) that installations can fail.

## Remediations

Optional, and [licensed](https://learn.microsoft.com/intune/device-management/tools/deploy-remediations) with Windows Enterprise E3 or E5, Education A3 or A5, or VDA. **Devices › Manage devices › Scripts and remediations › Create script package.** Leave *Run this script using the logged-on credentials* in **No**, so that they run as the system.

| Script | What it does |
| --- | --- |
| `Detect-AtlasScreenShotHealth.ps1` | Fails when Atlas is not installed, does not answer or is older than `$MinVersion` |
| `Remediate-AtlasScreenShot.ps1` | Updates it now and waits up to 20 minutes for the result (`-TimeoutMinutes`) |

The remediation does not install a missing Atlas: the **Required** assignment of the app does. And it does not update where `EnableAutoUpdate` is `0`.

`Register-AtlasGuardianScheduledTask.ps1`, a platform script, creates the scheduled tasks again if somebody deleted them. The installer already creates them.

## Policies

| Tool | How |
| --- | --- |
| Intune | **Devices › Manage devices › Configuration › Import ADMX.** Upload `AtlasScreenShot.admx` and `en-US\AtlasScreenShot.adml`. When it is **Available**, create a profile: **Windows 10 and later › Templates › Imported Administrative templates** |
| Intune or another MDM, without importing | [OMA-URI](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Policies-Step-by-Step#part-c-oma-uri). The address and the value of each policy are in the [reference](GROUP-POLICY-ADMX.md) |
| Group Policy, domain | Copy `AtlasScreenShot.admx` and the folders `en-US`, `pt-BR` and `es-ES` to `\\domain\SYSVOL\domain\Policies\PolicyDefinitions` |
| Group Policy, one computer | Copy them to `C:\Windows\PolicyDefinitions` |

Prefer the policies of the **computer**: they win over the ones of the user, and they are the only ones that the update task follows. Each option can be **mandatory**, with a padlock in Atlas, or a **default value** that people can change. A change applies at once, without restarting Atlas.

A baseline to begin with. Every value is described in the [policy reference](GROUP-POLICY-ADMX.md), and there are [more recipes](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Policies-Step-by-Step#recipes) in the wiki.

| Policy | Value | Why |
| --- | --- | --- |
| `ProtectionProfile` | `2` | Atlas does not close, and comes back if it is ended |
| `ForcePrintScreenKey` | `1` | Print Screen always opens Atlas |
| `StartWithWindows` | `1` | The key only works while Atlas is open |
| `CompanyName`, `CustomSupportLabel`, `CustomSupportUrl` | Yours | People know whom to ask |
| `DisableSaveToDisk`, `EnforceWatermark` | `1` | Only if you worry about data leaving the computer |

## Check a computer

In PowerShell, as the person who is signed in:

```powershell
& "$env:ProgramFiles\Atlas ScreenShot\AtlasScreenShot.exe" --status | Out-String
```

The answer is JSON. A script that runs as the system sees only the policies of the computer. In Atlas, the **Organization** page shows the policies in effect, and has a button that copies the same report.

| Field | What it says |
| --- | --- |
| `version`, `running` | The version, and whether Atlas is open for this person |
| `machineMsiInstalled` | `true` when it was installed with the MSI |
| `activePolicyCount` | Values that Atlas is following. A policy with three fields counts as three |
| `recommendedPolicyCount` | How many of them are default values, which people can change |
| `unknownPolicies` | Names that do not exist, almost always a typing mistake |
| `windowsOpensSnippingWithPrintScreen` | `true` if the key still opens the Snipping Tool, `null` if nobody ever changed that option of Windows |
| `updaterTaskPresent`, `updaterState`, `updaterMessage` | Whether the update task exists, and its last result |
| `versionAfterRestart` | The version that is installed and comes into use when Windows restarts, after a code `3010`. Almost always empty |
| `protectionTaskPresent`, `protectionTaskEveryMinute` | Whether the task that opens Atlas exists, and whether it checks every minute that Atlas is open |

## Updates

| You want | Do this |
| --- | --- |
| Atlas to update itself | Nothing. A task of the system installs each new version, without windows and without asking for an administrator |
| To approve each version | `EnableAutoUpdate` = `0` (computer), and publish each MSI in Intune |
| A pilot first | `EnableAutoUpdate` = `0` for everybody except the pilot group. When you approve the version, publish its MSI for the others |
| To force an update now | Run `Remediate-AtlasScreenShot.ps1` |

The result of the last update is in `HKLM\Software\AtlasScreenShot\Updater`: `State` (`checking`, `downloading`, `waiting`, `installing`, `installed`, `up-to-date`, `failed`, `skipped` or `disabled`), `Version`, `Message`, `LogPath` and `LastRunUtc`.

`waiting` means that Windows is still finishing another installation, or that another program is reading Atlas. When an installation fails, the previous version keeps working and Atlas tries again in the next check, at least 12 hours later, or 24 when the files were not the ones of the release.

### Your own update server

Set `CustomUpdateUrl` (computer) to an HTTPS address, for example `https://updates.contoso.com/atlas`. The server has to:

- answer `HEAD` and `GET` of `<address>/releases/latest` with a redirect to `<address>/releases/tag/v<version>`;
- serve, under `<address>/releases/download/v<version>/`, the files of the release with their original names: `Atlas-ScreenShot-<version>-x64.msi`, `Atlas-ScreenShot-<version>-portable-x64.zip`, `SHA256SUMS.txt` and, when it exists, `SHA256SUMS.txt.sig`. If you make `SHA256SUMS.txt` again, any encoding that PowerShell writes works.

A small example is in [`tests/install/server.mjs`](https://github.com/sesantanajr/Atlas-ScreenShot/blob/main/tests/install/server.mjs). The computers need to trust the certificate of the server.

## Upgrading

- **From 2.0.0:** on computers with many programs open, the first update can take about two minutes, with Atlas closed. The cause is in the package of 2.0.0, so it happens only that once. Publishing the MSI outside working hours avoids it.
- **From 1.x:** publish the MSI over the installed version, in the same app or in a new one. It replaces any 1.x version and keeps settings, installer options and policies.
- Computers on 1.2.7 update themselves silently. Computers on 1.2.6 or older would ask for an administrator, so the MSI from Intune is the best path for them.
- `AtlasGuardian.exe` no longer exists. Update the application control and antivirus rules that name it, or that use the hash of `AtlasScreenShot.exe`.
- The product code changes in every version. Detect by version or with the script, not by product code.

Going back to 1.x: uninstall Atlas 2 and install the old MSI. If the removal ends with the code `3010`, restart Windows in between. The installer does not accept an older version on top.
