<p align="center">
  <strong>🇺🇸 English</strong> · <a href="Implantacao-Corporativa-Intune-e-ADMX">🇧🇷 Português (Brasil)</a> · <a href="Despliegue-Corporativo-Intune-y-ADMX">🇪🇸 Español</a>
</p>

> [Manual](Home) › **Enterprise: Intune and ADMX**

# Enterprise: Intune and ADMX

Install Atlas on many computers, define how it works and keep it up to date, with Intune, Group Policy or any tool that installs an MSI.

## The shortest path

1. Download the MSI and the `-admx-policies.zip` package from the [page of the latest version](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest).
2. [Publish the MSI in Intune](#publish-in-intune) for a pilot group.
3. [Import the ADMX templates](#import-the-admx-templates) and create a profile with the policies you need.
4. Check a computer with `AtlasScreenShot.exe --status` or in the **Organization** page.
5. Extend it to the other groups. The next versions arrive by themselves.

## Publish in Intune

### As a line-of-business app

In **Apps › Windows › Add › Line-of-business app**, upload the MSI. In the command-line arguments, write only the options you want to define:

```text
/qn /norestart DEFAULTLANG=en-US COMPANYNAME="Contoso"
```

All of them are in [Installer options](Updates-and-Silent-Install#installer-options).

### As a Win32 app

Best for Autopilot, dependencies and detection rules. Pack the MSI and the [scripts](https://github.com/sesantanajr/Atlas-ScreenShot/tree/main/packaging/intune) with `IntuneWinAppUtil.exe`.

| Field | Value |
| --- | --- |
| Install | `powershell.exe -ExecutionPolicy Bypass -File Install-AtlasScreenShot.ps1 -Language en-US -CompanyName "Contoso"` |
| Uninstall | `powershell.exe -ExecutionPolicy Bypass -File Uninstall-AtlasScreenShot.ps1` |
| Install behavior | System |
| Detection | `Detect-AtlasScreenShot.ps1`, in 64 bits |

The install script gives the MSI only what you write. What was configured before stays.

### Remediations

`Detect-AtlasScreenShotHealth.ps1` checks that Atlas answers and has at least the minimum version. `Remediate-AtlasScreenShot.ps1` updates it right away. Run both as the system, in 64 bits.

## Coming from version 1.x

- **On 1.2.7**, the update is silent.
- **On 1.2.6 or older**, the old version asks for an administrator. Deploy the MSI with Intune so that nobody sees that question.
- `AtlasGuardian.exe` no longer exists. Update the rules of AppLocker, WDAC and antivirus programs that name that file or the hash of `AtlasScreenShot.exe`.
- The policies of 1.x keep working, without importing the template again.

## Updates under control

| I want | Set |
| --- | --- |
| Everything to update itself | Nothing: it is the default |
| To test before it goes out | `AutoUpdateMode` = `Disabled` on the others, and publish the MSI when you approve it |
| To use my own server | `CustomUpdateUrl` = `https://…` |
| To hide the update options | `HideUpdateSettings` |

These are policies **of the computer**: a task of the system does the installation, and it ignores the policies and preferences of the user. The last result is in `HKLM\Software\AtlasScreenShot\Updater`.

**Your own server.** It has to redirect `/releases/latest` to `/releases/tag/vX.Y.Z` and serve, under `/releases/download/vX.Y.Z/`, the MSI, the portable ZIP and `SHA256SUMS.txt`. Copy `SHA256SUMS.txt.sig` too, if there is one. `owner/repository` is also accepted, for a copy on GitHub.

## Import the ADMX templates

| Tool | Steps |
| --- | --- |
| Intune | **Devices › Configuration › Import ADMX**. Upload `AtlasScreenShot.admx` and `en-US\AtlasScreenShot.adml`. Then create a profile with **Imported Administrative templates** |
| Domain | Copy the `.admx` and the language folders to `\\domain\SYSVOL\domain\Policies\PolicyDefinitions` |
| One computer | Copy them to `C:\Windows\PolicyDefinitions` |

The templates are also in `C:\Program Files\Atlas ScreenShot\Policies`.

## Who decides each option

From top to bottom, the first one that is defined wins:

1. Policy of the computer: `HKLM\Software\Policies\AtlasScreenShot`
2. Policy of the user: `HKCU\Software\Policies\AtlasScreenShot`
3. Choice of the person
4. Installer options
5. Default of Atlas

A change in a policy applies at once, without restarting Atlas. When the policy is removed, the choice of the person comes back.

`PolicyEnforcementMode` changes what a policy means:

| Value | Effect |
| --- | --- |
| `0` | Mandatory. The option is shown with a padlock (default) |
| `1` | Suggestion: it is the starting value, and the person can change it. Shortcuts and protection are still mandatory |
| `2` | Mandatory, and only the capture page is shown (kiosk) |

![Organization page](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/en-US/organization.png)

## Main policies

There are 49. The complete list, with the names and types of the registry, is in the [policy reference](https://github.com/sesantanajr/Atlas-ScreenShot/blob/main/docs/GROUP-POLICY-ADMX.md).

### Protect data

| Policy | Effect |
| --- | --- |
| `DisableSaveToDisk` | Clipboard only: no saving, no open folder and no dragging out |
| `EnforceWatermark` and `WatermarkTemplate` | Watermark on every capture, for example `{user} · {machine} · {date} {time}` |
| `DisableOcr` | No copying of text from the screen |
| `DisableQrScanner` | No code reading |
| `DisablePinToScreen` | No pinning |
| `MaxHistoryItems` = `0` | No recent captures |

### Standardize

| Policy | Effect |
| --- | --- |
| `PrimaryPrintHotkeyPreset` | Main shortcut. Use `Custom` with `PrimaryPrintHotkey` for another combination |
| `LockHotkeys` | Nobody changes the shortcuts |
| `DefaultSaveFolder` | Folder of the captures. Accepts variables, such as `%OneDriveCommercial%\Captures` |
| `DefaultFileNamePattern` | Name of the files: `{company}`, `{user}`, `{machine}`, `{date}`, `{time}`, `{seq}` |
| `DefaultImageFormat` | `PNG`, `WEBP`, `JPEG` or `BMP` |
| `AppLanguage` and `AppThemeMode` | Language and theme |

### Use your brand

| Policy | Effect |
| --- | --- |
| `CompanyName` and `CustomAppSubtitle` | Name and line below it at the top of the window |
| `CustomLogoPath` | PNG, JPEG or ICO on a local disk, smaller than 5 MB. Network addresses are ignored. Use a folder that only administrators can change |
| `CustomSupportLabel` and `CustomSupportUrl` | Support button in the window and in the tray |
| `HideAboutSection` | Hides the About page |

## Keep Atlas always running

`ProtectionProfile` turns on a set of protections:

| Profile | What happens |
| --- | --- |
| `0` | Nothing special: people can exit |
| `1` | No way to exit, and Atlas starts with Windows |
| `2` | The same, plus: a second process reopens Atlas if it is ended, and people without administrator rights cannot end the task |

`PreventUserExit`, `EnableWatchdogGuardian` and `ProtectProcessDacl` adjust each item. `PreventUserExit` alone is the same as profile 2.

This prevents the usual ways to end it, not an administrator. Shutting Windows down, signing out and updating Atlas keep working. The details are in [protection](https://github.com/sesantanajr/Atlas-ScreenShot/blob/main/docs/ENTERPRISE-HARDENING.md).

---

| Previous | Home | Next |
| :--- | :---: | ---: |
| [← Updates and silent install](Updates-and-Silent-Install) | [Manual](Home) | [Troubleshooting and FAQ →](Troubleshooting-and-FAQ) |
