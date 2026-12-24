<p align="center">
  <strong>🇺🇸 English</strong> · <a href="Atualizacoes-e-Instalacao-Silenciosa">🇧🇷 Português (Brasil)</a> · <a href="Actualizaciones-e-Instalacion-Silenciosa">🇪🇸 Español</a>
</p>

> [Manual](Home) › **Updates and silent install**

# Updates and silent install

Atlas updates itself, with no windows and no questions. There is nothing for you to do.

## How it works

1. Once a day, Atlas asks GitHub whether there is a new version. Nothing about you is sent.
2. If there is one, it waits until no capture, editor or pinned picture is open.
3. The package comes over HTTPS and is checked. If it is not identical to the published one, it is thrown away.
4. Atlas closes, is updated and comes back to the tray in a few seconds. Recent captures are kept. Only when leaving 2.0.0, and only that once, this can take about two minutes on computers with many programs open.

If the installation fails, the previous version keeps working, and Atlas tries again later. To know why, click **Update now** in the **Updates** page.

![Updates page](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/en-US/updates.png)

### Choose what it does

In **Updates › When there is a new version**:

| Option | What it does |
| --- | --- |
| **Install silently** | Looks and installs (default) |
| **Only tell me** | Looks and shows a notice. You decide when to install |
| **Only when I check** | Looks only when you click **Check now** |
| **Never look** | Does not look. Use it when another tool updates the computer |

## From version 1.x to 2

The old version finds and installs the new one. Preferences, shortcuts and policies are kept. Only from 1.2.3 to 1.2.6, with the installer, [preferences may go back to the defaults](Troubleshooting-and-FAQ#my-preferences-went-back-to-the-defaults) one last time.

| Installed version | What to expect |
| --- | --- |
| **1.2.7**, installer | Silent |
| **1.2.1 to 1.2.6**, installer | Windows asks for an administrator one last time |
| **1.1.0 and 1.2.0**, installer | Click **Check for updates now**, in the System tab, or install the MSI over it |
| **1.1.0 or later**, portable | Silent |
| **1.0.0** | It does not update itself: install the MSI over it |

> [!IMPORTANT]
> Up to 1.2.6, if the permission is refused or nobody answers, the old version does not ask again. In that case, click **Check for updates now** or install the MSI over it.

## Silent installation

In an administrator terminal, or as the system:

```powershell
msiexec /i Atlas-ScreenShot-2.0.2-x64.msi /qn /norestart
```

Atlas opens in the tray, for whoever is signed in, as soon as the installation ends. If something fails, run it again with `/l*v install.log` to get a log.

In PowerShell, that command returns before the end. To wait, see the exit code and leave Atlas configured:

```powershell
(Start-Process msiexec.exe -Wait -PassThru -ArgumentList '/i Atlas-ScreenShot-2.0.2-x64.msi /qn /norestart THEME=Dark DEFAULTLANG=en-US COMPANYNAME="Contoso Ltd"').ExitCode
```

The code `0` is success. So is `3010`, which says that Windows has to be restarted. The installer never restarts it by itself.

The installation closes Atlas and opens it again. Another program that is reading a file of Atlas at that moment, such as a script or an inventory, stays open. Windows only closes programs that know how to come back, and opens them again.

If that program does not let the file go, the code is `3010`: the new version is installed, and the previous one stays in use until somebody **restarts** Windows. Turning it off and on may not be enough. Atlas says so in the **Updates** page, and there is no need to install it again. When Atlas updates itself, it waits up to ten minutes for the other program before it begins.

**Leaving 1.x is different**, because the old version does not open again after the change: the silent installation closes whoever is reading. Windows only allows that in the same session. When Intune or the task of Atlas installs, working as the system, a program that the person opened stays. If it does not let the file go, the code is `3010`, and Atlas only opens after Windows restarts.

### Installer options

They are **starting values** for whoever uses Atlas for the first time on the computer; each person can change them later. The language that somebody chooses in the pages of the setup is also applied to them. To enforce a value, use [policies](Enterprise-Intune-and-ADMX-Policies).

| Option | Default | Values |
| --- | --- | --- |
| `AUTOSTART` | `1` | Start with Windows |
| `REPLACEPRINTSCREEN` | `1` | Capture with `Print Screen` |
| `FORCEPRINTSCREEN` | `0` | `Print Screen` always captures |
| `INTERCEPTWINSHIFTS` | `0` | Also capture with `Win+Shift+S` |
| `CAPTUREMODE` | `Region` | `Region`, `Window`, `Monitor`, `FullScreen`, `Freeform`, `Circular` |
| `WORKFLOW` | `Annotate` | `Annotate`, `QuickCopy`, `QuickSaveAndCopy`, `OpenStudio` |
| `DELAYSECONDS` | `0` | `0` to `30` |
| `JPEGQUALITY` | `94` | `50` to `100` |
| `DEFAULTLANG` | `Auto` | `Auto`, `pt-BR`, `en-US`, `es-ES` |
| `THEME` | `System` | `System`, `Light`, `Dark` |
| `ACCENT` | `4F6BF6` | Color in hexadecimal, without `#` |
| `TRAYCLICKACTION` | `StartCapture` | `StartCapture`, `OpenHub`, `QuickOcr`, `RepeatLastRegion` |
| `ALWAYSSHOWTRAY` | `1` | Icon always visible |
| `DISABLESAVETODISK` | `0` | Clipboard only |
| `DISABLEQR` | `0` | No code reading |
| `ENABLEAUTOUPDATE` | `1` | Look for updates |
| `AUTOUPDATEMODE` | `AutoInstall` | `AutoInstall`, `NotifyOnly`, `ManualOnly`, `Disabled` |
| `PROTECTIONPROFILE` | `0` | `0`, `1` or `2`. See [protection profiles](Enterprise-Intune-and-ADMX-Policies#keep-atlas-always-running) |
| `PREVENTEXIT` | `0` | No way to exit |
| `ENABLEWATCHDOG` | `0` | Reopen if it is ended |
| `PROTECTDACL` | `0` | Harder to end |
| `COMPANYNAME` | empty | Name of the company |
| `SUPPORTLABEL` | empty | Text of the support button |
| `SUPPORTURL` | empty | Address of the button: `https:`, `http:` or `mailto:` |
| `GUARDIANTASK` | `1` | `0` does not create the task that opens Atlas when somebody signs in |

Where nothing else is said, `1` turns it on and `0` turns it off. The installer **remembers the options**: an upgrade keeps what was chosen before, and only changes what is in the command line.

`DISABLESAVETODISK` and `DISABLEQR` are the exception: they apply to everybody on the computer, and nobody changes them in the program. `LOCKHOTKEYS`, from 1.x, is still accepted, but it locks nothing: use the policy **Lock every shortcut** for that.

### Uninstall

```powershell
msiexec /x Atlas-ScreenShot-2.0.2-x64.msi /qn /norestart
```

## Without an administrator

The portable copy can also be installed from the command line, only for the person who is signed in:

```powershell
.\AtlasScreenShot.exe --install --silent
```

```powershell
.\AtlasScreenShot.exe --uninstall
```

## Command line

| Command | What it does |
| --- | --- |
| `--capture` | Captures now. Accepts a mode: `--capture Window` |
| `--background` | Opens only the icon next to the clock |
| `--update` | Looks for a new version and installs it. With `--silent`, without windows |
| `--status` | Shows a diagnosis in JSON |
| `--quit` | Closes Atlas |
| `--language es-ES` | Changes the language of Atlas for whoever runs it: `en-US`, `pt-BR`, `es-ES` or `Auto` |
| `--start-with-windows on` | Turns the start with Windows `on` or `off` for whoever runs it |
| `--version` | Shows the version |
| `--help` | Shows this list |

---

| Previous | Home | Next |
| :--- | :---: | ---: |
| [← Shortcuts and preferences](Shortcuts-Settings-and-Updates) | [Manual](Home) | [Enterprise: Intune and ADMX →](Enterprise-Intune-and-ADMX-Policies) |
