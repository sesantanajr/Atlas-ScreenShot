# Deploying with Microsoft Intune

The files are on the [page of each release](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest): the MSI, and `-admx-policies.zip` with the policies, the scripts of [`packaging/intune`](../packaging/intune) and this guide. The MSI needs no .NET or any other component.

1. Publish the MSI for a pilot group, as a [line-of-business app](#line-of-business-app) or as a [Win32 app](#win32-app).
2. Import the [policies](#policies) and create a profile.
3. Check a computer: `AtlasScreenShot.exe --status` answers in JSON, and the **Organization** page shows the policies in effect.
4. Extend it. The next versions install themselves, unless you decide [otherwise](#updates).

## Line-of-business app

**Apps › Windows › Add › Line-of-business app.** Upload `Atlas-ScreenShot-<version>-x64.msi`. In **Command-line arguments**, write only the options you want to define:

```text
/qn /norestart DEFAULTLANG=en-US THEME=Dark COMPANYNAME="Contoso" SUPPORTLABEL="IT support" SUPPORTURL="https://support.contoso.com"
```

All options, with defaults and values, are in the [wiki](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Updates-and-Silent-Install#installer-options). They are starting values: to enforce something, use a policy. They are written when a version is installed or replaced, and a repair does not change them. Set **Ignore app version** to **Yes**, because the program updates itself and Intune would otherwise report a different version as a failure.

## Win32 app

Choose it when you need Autopilot, dependencies or detection rules. Put the MSI, `Install-AtlasScreenShot.ps1` and `Uninstall-AtlasScreenShot.ps1` in a folder and pack it:

```powershell
.\IntuneWinAppUtil.exe -c .\source -s Install-AtlasScreenShot.ps1 -o .\output -q
```

| Field | Value |
| --- | --- |
| Install command | `powershell.exe -ExecutionPolicy Bypass -File Install-AtlasScreenShot.ps1 -Language en-US -CompanyName "Contoso"` |
| Uninstall command | `powershell.exe -ExecutionPolicy Bypass -File Uninstall-AtlasScreenShot.ps1` |
| Install behavior | System |
| Restart behavior | No specific action |
| Requirements | 64-bit, Windows 10 1809 |
| Detection rule | Custom script: `Detect-AtlasScreenShot.ps1`, in 64 bits. Change `$MinVersion` in the file when you require a newer version |

The install script gives the MSI only what you write in the command. Everything else keeps the value of the previous installation. Up to 1.2.7 the script imposed its own defaults in every upgrade.

Logs: `%ProgramData%\Microsoft\IntuneManagementExtension\Logs\AtlasScreenShot-Install.log` and `AtlasScreenShot-Uninstall.log`.

## Remediations

**Devices › Scripts and remediations › Create.** Run them as the system (*Run this script using the logged-on credentials*: **No**), in 64-bit PowerShell.

| Script | What it does |
| --- | --- |
| `Detect-AtlasScreenShotHealth.ps1` | Fails when Atlas is not installed, does not answer or is older than `$MinVersion` |
| `Remediate-AtlasScreenShot.ps1` | Updates it now and waits for the result |

`Register-AtlasGuardianScheduledTask.ps1`, a platform script, creates the scheduled tasks again if somebody deleted them. The installer already creates them.

## Policies

| Tool | How |
| --- | --- |
| Intune | **Devices › Configuration › Import ADMX.** Upload `AtlasScreenShot.admx` and `en-US\AtlasScreenShot.adml`. When it is **Available**, create a profile: **Windows 10 and later › Templates › Imported Administrative templates** |
| Group Policy, domain | Copy `AtlasScreenShot.admx` and the folders `en-US`, `pt-BR` and `es-ES` to `\\domain\SYSVOL\domain\Policies\PolicyDefinitions` |
| Group Policy, one computer | Copy them to `C:\Windows\PolicyDefinitions` |

Every value is described in the [policy reference](GROUP-POLICY-ADMX.md). A baseline for a company that worries about data leaving the computer:

| Policy | Value |
| --- | --- |
| `ProtectionProfile` | `1` |
| `DisableSaveToDisk` | `1` |
| `EnforceWatermark` | `1` |
| `CompanyName`, `CustomSupportLabel`, `CustomSupportUrl` | Yours |

## Updates

| You want | Do this |
| --- | --- |
| Atlas to update itself | Nothing. A task of the system installs each new version, without windows and without asking for an administrator |
| To approve each version | `AutoUpdateMode` = `Disabled` (computer), and publish each MSI in Intune |
| A pilot first | `Disabled` for everybody except the pilot group. When it is approved, publish the MSI for the others |
| To force an update now | Run `Remediate-AtlasScreenShot.ps1` |

The result of the last update is in `HKLM\Software\AtlasScreenShot\Updater`: `State` (`up-to-date`, `installing`, `installed`, `failed`, `skipped` or `disabled`), `Version`, `Message`, `LogPath` and `LastRunUtc`.

When an installation fails, the previous version keeps working and Atlas waits 12 hours to try again. It waits 24 hours when the files were not the ones of the release.

### Your own update server

Set `CustomUpdateUrl` (computer) to an HTTPS address, for example `https://updates.contoso.com/atlas`. The server has to:

- answer `HEAD` and `GET` of `<address>/releases/latest` with a redirect to `<address>/releases/tag/v<version>`;
- serve, under `<address>/releases/download/v<version>/`, the files of the release with their original names: `Atlas-ScreenShot-<version>-x64.msi`, `Atlas-ScreenShot-<version>-portable-x64.zip`, `SHA256SUMS.txt` and, when it exists, `SHA256SUMS.txt.sig`. If you make `SHA256SUMS.txt` again, any encoding that PowerShell writes works.

A small example is in [`tests/install/server.mjs`](../tests/install/server.mjs). The computers need to trust the certificate of the server.

## Upgrading from 1.x

- Publish the 2.0 MSI over the installed version, in the same app or in a new one. It replaces any 1.x version and keeps settings, installer options and policies.
- Computers on 1.2.7 update themselves silently. Computers on 1.2.6 or older would ask for an administrator, so the MSI from Intune is the best path for them.
- `AtlasGuardian.exe` no longer exists. Update the application control and antivirus rules that name it, or that use the hash of `AtlasScreenShot.exe`.
- The product code changes in every version. Detect by version or with the script, not by product code.

Going back to 1.x: uninstall 2.0 and install the old MSI. The installer does not accept an older version on top.
