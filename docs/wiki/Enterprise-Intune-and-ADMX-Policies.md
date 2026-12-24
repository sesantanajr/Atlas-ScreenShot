<p align="center">
  <strong>🇺🇸 English</strong> · <a href="Implantacao-Corporativa-Intune-e-ADMX">🇧🇷 Português (Brasil)</a> · <a href="Despliegue-Corporativo-Intune-y-ADMX">🇪🇸 Español</a>
</p>

> [Manual](Home) › **Enterprise: Intune and ADMX**

# Enterprise: Intune and ADMX

Install Atlas on many computers, decide how it works and keep it up to date, with Intune, Group Policy or any tool that installs an MSI.

| I want to | Go to |
| --- | --- |
| Install it on every computer | [Install with Intune](#install-with-intune) |
| Create the policies, with every step and pictures | [Policies: step by step](Policies-Step-by-Step) |
| Copy a ready-made configuration | [Recipes](Policies-Step-by-Step#recipes) |
| Know what each policy does | [Policy reference](Policy-Reference) |
| Decide who updates Atlas | [Updates under control](#updates-under-control) |

## The shortest path

1. On the [page of the latest version](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest), download the MSI and `-admx-policies.zip`, which has the templates and the scripts.
2. [Publish Atlas in Intune](#install-with-intune) for a pilot group.
3. [Import the template and create the profile](Policies-Step-by-Step#part-a-intune). Start with a [recipe](Policies-Step-by-Step#recipes).
4. On a computer of the pilot, [check that it arrived](Policies-Step-by-Step#check-that-it-arrived).
5. Extend it to the other groups.

## Windows versions

Atlas runs on Windows 10 1809 or newer, 64-bit, and needs neither .NET nor any other component.

| Windows | What to expect |
| --- | --- |
| Windows 11 24H2 or newer | Recommended. For 24H2, Microsoft has already ended support of the Home and Pro editions. Enterprise and Education have it until October 12, 2027 |
| Windows 11 on Arm | It works, through the emulation of Windows |
| Windows 10 22H2 | It works. Microsoft ended support on October 14, 2025, and only computers with [ESU](https://learn.microsoft.com/windows/whats-new/extended-security-updates) receive fixes |

Before it is published, each version of Atlas is installed, updated, controlled by policies and removed on clean virtual machines of GitHub, with Windows 11 25H2 on Arm, Windows Server 2025, which has the same base as Windows 11 24H2, and Windows Server 2022. Windows 10 is not part of these automatic tests: if your company still uses it, include one in the pilot.

## Install with Intune

### Win32 app

This is the recommended type: it has detection rules, dependencies and notifications, and works with Autopilot.

1. Create two folders, `atlas` and `ready`. In `atlas`, put only the MSI and, from the `intune` folder of the package, `Install-AtlasScreenShot.ps1` and `Uninstall-AtlasScreenShot.ps1`: everything in it goes into the app.
2. Create the `.intunewin` file with the [tool from Microsoft](https://learn.microsoft.com/intune/app-management/deployment/create-win32-package):

   ```powershell
   .\IntuneWinAppUtil.exe -c .\atlas -s Install-AtlasScreenShot.ps1 -o .\ready -q
   ```

3. In the [admin center](https://intune.microsoft.com), go to **Apps › All Apps › Create**, choose **Windows app (Win32)** and upload the file.
4. Fill in these fields and leave the others as they are:

   | Step | Field | Value |
   | --- | --- | --- |
   | Program | Install command | `powershell.exe -NoProfile -ExecutionPolicy Bypass -File Install-AtlasScreenShot.ps1 -Language en-US -CompanyName "Contoso"` |
   | Program | Uninstall command | `powershell.exe -NoProfile -ExecutionPolicy Bypass -File Uninstall-AtlasScreenShot.ps1` |
   | Program | Install behavior | **System** |
   | Program | Device restart behavior | **No specific action** |
   | Requirements | Operating system architecture | 64-bit and, if the company has Arm computers with Windows 11, ARM64 |
   | Requirements | Minimum operating system | Windows 10 1809, or the minimum version of your company |
   | Detection rules | Custom detection script | `Detect-AtlasScreenShot.ps1` |
   | Assignments | Required | The pilot group |

The install script gives the MSI only what you write in the command. What was already configured stays. The detection script accepts the version written in it or a newer one, so Atlas can update itself without Intune installing it again. The code `3010` says that the new version is installed and comes into use [when Windows restarts](Updates-and-Silent-Install#silent-installation); for the scripts, that computer is already up to date.

> **Did you publish 2.0.0 or 2.0.1 with these scripts?** In them, a removal requested by Intune answered that it had worked and removed nothing. Create the package again with the scripts of 2.0.2.

### Line-of-business app

Simpler: upload the MSI itself. Use it when you need none of the [installer options](Updates-and-Silent-Install#installer-options), because this type accepts only one argument. The language, the name of the company and the rest can come from the [policies](Policies-Step-by-Step).

1. In **Apps › All Apps › Create**, choose **Line-of-business app** and upload the MSI.
2. In **Command-line arguments**, write `/qn`, to install without windows. Atlas never restarts the computer, so nothing else is needed.
3. In **Ignore app version**, choose **Yes**, because Atlas updates itself.

**Choose Win32 if you may want to remove Atlas through Intune one day.** With this type, Windows only finds the exact version that it installed: after Atlas updates itself, the **Uninstall** assignment removes nothing. If you have already published it this way, take the assignments of the app away and send `Uninstall-AtlasScreenShot.ps1` in **Devices › Manage devices › Scripts and remediations › Platform scripts**, with **No** in the logged-on credentials and in the [signature check](https://learn.microsoft.com/intune/device-management/tools/run-powershell-scripts-windows). Delete the script from Intune afterwards.

Do not mix the two types on computers that go through Autopilot: Microsoft [warns](https://learn.microsoft.com/intune/device-enrollment/windows/setup-status-page) that installations can fail.

### Remediations

Optional. From time to time, Intune checks that Atlas is installed, answers and has the minimum version, and updates the ones that are old. A missing Atlas is installed by the **Required** assignment of the app, not by the remediation. And it does not update where **Allow updates by Atlas** is disabled. It [requires](https://learn.microsoft.com/intune/device-management/tools/deploy-remediations) a license of Windows Enterprise E3 or E5, Education A3 or A5, or VDA.

In **Devices › Manage devices › Scripts and remediations › Create script package**, upload `Detect-AtlasScreenShotHealth.ps1` as the detection and `Remediate-AtlasScreenShot.ps1` as the remediation. Do not use the logged-on credentials: both run as the system.

## Who decides each option

From top to bottom, the first one that is defined wins:

1. Mandatory policy of the computer
2. Mandatory policy of the user
3. Choice of the person
4. Default value of the computer
5. Default value of the user
6. [Installer options](Updates-and-Silent-Install#installer-options)
7. How Atlas comes

A **mandatory policy** locks the option, which appears with a padlock. A **default value** only says how the option comes: it applies to whoever never touched it, and the person can change it. Both take effect at once, without restarting Atlas. When the policy goes away, the choice of the person comes back.

![Shortcuts page with the Print Screen key decided by the company](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/en-US/shortcuts-managed.png)

Without administrator rights, nobody can change the policy keys of Windows. An administrator of the computer can, until your tool applies the policies again.

## Keep Atlas always running

The policy **Protection profile** (`ProtectionProfile`) turns on a set of protections:

| Profile | What happens |
| --- | --- |
| `0` | People can exit Atlas |
| `1` | No way to exit, and Atlas starts with Windows. If it is ended, it comes back in up to one minute |
| `2` | The same, and more: a second process reopens Atlas in about a second, and without administrator rights nobody can end the task |

`PreventUserExit`, `EnableWatchdogGuardian` and `ProtectProcessDacl` adjust each item. Defining only `PreventUserExit` is the same as profile 2.

This stops the usual ways of closing it, not an administrator. Shutting down Windows, signing out and updating Atlas keep working. The details are in [protection](https://github.com/sesantanajr/Atlas-ScreenShot/blob/main/docs/ENTERPRISE-HARDENING.md).

## Updates under control

| I want | Policy of the computer |
| --- | --- |
| Everything to update itself | None: this is the default |
| To test before releasing | **Allow updates by Atlas** disabled for every group except the pilot. When you approve it, publish the MSI for the others |
| To use my own server | **Another update address**, with `https://…` |
| To hide the page of the updates | **Hide the Updates page** |

A task of the system installs the updates, and it follows only the policies of the computer. The last result is in `HKLM\Software\AtlasScreenShot\Updater`.

**Your own server.** It has to redirect `/releases/latest` to `/releases/tag/vX.Y.Z` and serve, under `/releases/download/vX.Y.Z/`, the MSI, the portable ZIP and `SHA256SUMS.txt`. Copy `SHA256SUMS.txt.sig` too, if it exists. `owner/repository` also works, for a copy on GitHub.

## Coming from an earlier version

- **From 2.0.0:** the first update can take about two minutes on computers with many programs open. It happens only that once.
- **From 1.2.7:** the update is silent.
- **From 1.2.6 or older:** the old version asks for the permission of an administrator. Send the MSI with Intune so nobody sees the request.
- `AtlasGuardian.exe` no longer exists since 2.0. Update AppLocker, WDAC and antivirus rules that name that file or the hash of `AtlasScreenShot.exe`.
- The policies of 1.x are still valid, without importing the template again.

---

| Previous | Home | Next |
| :--- | :---: | ---: |
| [← Updates and silent install](Updates-and-Silent-Install) | [Manual](Home) | [Policies: step by step →](Policies-Step-by-Step) |
