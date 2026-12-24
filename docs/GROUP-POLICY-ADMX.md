# Policy reference (ADMX, Group Policy and Intune)

What each policy of Atlas does, what happens in each state and what it writes in the registry. The templates are in [`packaging/admx`](../packaging/admx), in the `-admx-policies.zip` package of each release and in `C:\Program Files\Atlas ScreenShot\Policies`, with texts in English, Portuguese and Spanish. How to import them: [INTUNE-DEPLOYMENT.md](INTUNE-DEPLOYMENT.md#policies).

## How to read this page

- **Enabled, Disabled and Not configured** are the states that Intune and the Group Policy Editor show. In policies with fields, Disabled is the same as Not configured.
- **Also as a default (✓)** means that there is a second policy with the same name, in the folder *Default values (people can change them)*. It defines how the option comes, and what a person chooses is worth more.
- **Registry and OMA-URI** has an example ready to copy. In policies that only turn something on and off, use `/d 0` and `<disabled/>` to disable.

## Where the values go

| | Mandatory | Default value |
| --- | --- | --- |
| Computer | `HKLM\Software\Policies\AtlasScreenShot` | `HKLM\Software\Policies\AtlasScreenShot\Recommended` |
| User | `HKCU\Software\Policies\AtlasScreenShot` | `HKCU\Software\Policies\AtlasScreenShot\Recommended` |

The name and the type of a value are the same in the four keys. A change applies at once, without restarting Atlas.

## Who decides each option

The first one that is defined is used:

1. Mandatory policy of the computer
2. Mandatory policy of the user
3. What the person chose, in `%APPDATA%\AtlasScreenShot\settings.json`
4. Default value of the computer
5. Default value of the user
6. Options of the installer, in `HKLM\Software\AtlasScreenShot\Defaults`
7. How Atlas comes

`PrimaryPrintHotkeyPreset` and `PrimaryPrintHotkey` count as one setting: a value of the computer for either one replaces both values of the user.

## Every policy

<!-- policies -->

There are 53 policies. The 36 marked with ✓ also exist as a default value.

- [General rule](#general-rule)
- [Capture and shortcuts](#capture-and-shortcuts)
- [Appearance and language](#appearance-and-language)
- [Startup and files](#startup-and-files)
- [Markup and data protection](#markup-and-data-protection)
- [Updates](#updates)
- [Keep Atlas always running](#keep-atlas-always-running)
- [Branding and interface](#branding-and-interface)

### General rule

#### What the policies mean

Decides whether the policies of this folder are mandatory. To choose option by option, leave it as Mandatory and also use the folder “Default values (people can change them)”.

With Default value, the shortcuts, the protection and what has no option in the program, such as blocking saving to disk, are still mandatory. Whoever opens Atlas for the first time keeps the values that they can change, even after the policy goes away.

| Choice (`PolicyEnforcementMode`) | Registry value |
| --- | --- |
| Mandatory: people cannot change what a policy defines | `0` |
| Default value: people can change it, except shortcuts, protection and blocks | `1` |
| Kiosk: mandatory, and the window only shows the capture page | `2` |

**Not configured:** Mandatory is used.

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v PolicyEnforcementMode /t REG_DWORD /d 0 /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot/Pol_PolicyEnforcementMode
```

Value (string):

```xml
<enabled/>
<data id="El_PolicyEnforcementMode" value="0"/>
```

</details>

### Capture and shortcuts

Print Screen key, shortcuts, capture mode and what happens after a capture.

| Policy | Registry value | Also as a default |
| --- | --- | --- |
| [Print Screen always opens Atlas](#print-screen-always-opens-atlas) | `ForcePrintScreenKey` | ✓ |
| [Capture with the Print Screen key](#capture-with-the-print-screen-key) | `ReplacePrintScreen` | ✓ |
| [Also capture with Win + Shift + S](#also-capture-with-win--shift--s) | `InterceptWinShiftS` | ✓ |
| [Print Screen compatibility with laptops](#print-screen-compatibility-with-laptops) | `AllowPrintScreenFallbacks` | ✓ |
| [Lock every shortcut](#lock-every-shortcut) | `LockHotkeys` |  |
| [Main shortcut](#main-shortcut) | `PrimaryPrintHotkeyPreset`, `PrimaryPrintHotkey` | ✓ |
| [Shortcuts of each action](#shortcuts-of-each-action) | `RegionHotkey` + 10 | ✓ |
| [Default capture mode](#default-capture-mode) | `DefaultCaptureMode` | ✓ |
| [Delay before the capture](#delay-before-the-capture) | `DefaultDelaySeconds` | ✓ |
| [What happens after the selection](#what-happens-after-the-selection) | `PostCaptureWorkflow` | ✓ |
| [Include the mouse pointer](#include-the-mouse-pointer) | `IncludeCursor` | ✓ |
| [Thumbnail after the capture](#thumbnail-after-the-capture) | `ShowNotifications` | ✓ |

#### Print Screen always opens Atlas

It also exists as a default value, which people can change.

The Print Screen key opens Atlas even when the main shortcut is another one.

This is the policy that makes Atlas the capture program of the computer: the option that gives the key back to Windows is locked, and Atlas turns the capture of Windows itself on the Print Screen key off again when somebody turns it on in Settings › Accessibility › Keyboard.

| State | What happens |
| --- | --- |
| Enabled | Print Screen always belongs to Atlas. |
| Disabled | Print Screen only opens Atlas when it is the main shortcut or when the policy “Capture with the Print Screen key” is enabled. |
| Not configured | Each person decides. It comes turned off. |

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v ForcePrintScreenKey /t REG_DWORD /d 1 /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_CaptureHotkeys/Pol_ForcePrintScreenKey
```

OMA-URI, default value that people can change:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_CaptureHotkeys_Recommended/Pol_ForcePrintScreenKey_Recommended
```

Value (string):

```xml
<enabled/>
```

</details>

#### Capture with the Print Screen key

It also exists as a default value, which people can change.

Decides who answers the Print Screen key: Atlas or the Windows Snipping Tool.

| State | What happens |
| --- | --- |
| Enabled | Print Screen opens Atlas. |
| Disabled | Print Screen stays with Windows. |
| Not configured | Each person decides. It comes turned on. |

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v ReplacePrintScreen /t REG_DWORD /d 1 /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_CaptureHotkeys/Pol_ReplacePrintScreen
```

OMA-URI, default value that people can change:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_CaptureHotkeys_Recommended/Pol_ReplacePrintScreen_Recommended
```

Value (string):

```xml
<enabled/>
```

</details>

#### Also capture with Win + Shift + S

It also exists as a default value, which people can change.

Win + Shift + S opens Atlas instead of the Snipping Tool. Many laptops send that combination when somebody presses Fn + Print.

| State | What happens |
| --- | --- |
| Enabled | Win + Shift + S opens Atlas. |
| Disabled | Win + Shift + S stays with Windows. |
| Not configured | Each person decides. It comes turned off. |

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v InterceptWinShiftS /t REG_DWORD /d 1 /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_CaptureHotkeys/Pol_InterceptWinShiftS
```

OMA-URI, default value that people can change:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_CaptureHotkeys_Recommended/Pol_InterceptWinShiftS_Recommended
```

Value (string):

```xml
<enabled/>
```

</details>

#### Print Screen compatibility with laptops

It also exists as a default value, which people can change.

Understands Fn + Print, Shift + Print and keyboards that only tell Windows when the key is released.

| State | What happens |
| --- | --- |
| Enabled | Those keys also open Atlas. |
| Disabled | Only the exact combination opens Atlas. |
| Not configured | Each person decides. It comes turned on. |

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v AllowPrintScreenFallbacks /t REG_DWORD /d 1 /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_CaptureHotkeys/Pol_AllowPrintScreenFallbacks
```

OMA-URI, default value that people can change:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_CaptureHotkeys_Recommended/Pol_AllowPrintScreenFallbacks_Recommended
```

Value (string):

```xml
<enabled/>
```

</details>

#### Lock every shortcut

Nobody changes the shortcuts or the Print Screen options in the application.

| State | What happens |
| --- | --- |
| Enabled | The shortcuts are locked: the ones defined by policy are used and, for the others, the ones that were already in use. |
| Disabled | Each person chooses the shortcuts that no policy defines. |
| Not configured | The same as Disabled. |

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v LockHotkeys /t REG_DWORD /d 1 /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_CaptureHotkeys/Pol_LockHotkeys
```

Value (string):

```xml
<enabled/>
```

</details>

#### Main shortcut

It also exists as a default value, which people can change.

Combination that opens the capture in the default mode. Choose it from the list or write another one in the text field, which is worth more than the list. Fn + Print Screen also turns on the laptop compatibility and Win + Shift + S.

| Choice (`PrimaryPrintHotkeyPreset`) | Registry value |
| --- | --- |
| Print Screen (recommended) | `PrintScreen` |
| Fn + Print Screen (laptops) | `Fn+PrintScreen` |
| Ctrl + Shift + S | `Ctrl+Shift+S` |
| Ctrl + Shift + P | `Ctrl+Shift+P` |
| F12 | `F12` |
| F10 | `F10` |
| Alt + Print Screen | `Alt+PrintScreen` |
| Ctrl + Print Screen | `Ctrl+PrintScreen` |
| Shift + Print Screen | `Shift+PrintScreen` |
| Another one, written in the field below | `Custom` |

| Field | Registry value | Accepts | Starts with |
| --- | --- | --- | --- |
| Another combination (optional, for example Ctrl+Alt+K) | `PrimaryPrintHotkey` | text of up to 64 characters | empty |

**Not configured:** Each person decides. It comes with Print Screen.

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v PrimaryPrintHotkeyPreset /t REG_SZ /d "Custom" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v PrimaryPrintHotkey /t REG_SZ /d "Ctrl+Alt+K" /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_CaptureHotkeys/Pol_PrimaryPrintHotkey
```

OMA-URI, default value that people can change:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_CaptureHotkeys_Recommended/Pol_PrimaryPrintHotkey_Recommended
```

Value (string):

```xml
<enabled/>
<data id="El_PrimaryPrintHotkeyPreset" value="Custom"/>
<data id="El_PrimaryPrintHotkey" value="Ctrl+Alt+K"/>
```

</details>

#### Shortcuts of each action

It also exists as a default value, which people can change.

One field for each action. Write the keys with the plus sign: Ctrl+Shift+S, Alt+PrintScreen, F9. An empty field defines nothing, and people go on choosing that shortcut. None leaves the action without a shortcut.

| Field | Registry value | Accepts | Starts with |
| --- | --- | --- | --- |
| Capture an area | `RegionHotkey` | text of up to 64 characters | `Ctrl+Shift+S` |
| Capture a circle | `CircularHotkey` | text of up to 64 characters | `Ctrl+Shift+C` |
| Capture a freeform area | `FreeformHotkey` | text of up to 64 characters | `Ctrl+Shift+L` |
| Repeat the last area | `RepeatLastRegionHotkey` | text of up to 64 characters | `Ctrl+Shift+R` |
| Capture a window | `WindowHotkey` | text of up to 64 characters | `Alt+PrintScreen` |
| Capture one screen | `MonitorHotkey` | text of up to 64 characters | `Ctrl+Alt+PrintScreen` |
| Capture all screens | `FullScreenHotkey` | text of up to 64 characters | `Ctrl+PrintScreen` |
| Capture with a delay | `DelayedCaptureHotkey` | text of up to 64 characters | `Ctrl+Shift+D` |
| Copy text from the screen | `QuickOcrHotkey` | text of up to 64 characters | `Ctrl+Shift+O` |
| Color picker | `ColorPickerHotkey` | text of up to 64 characters | `Ctrl+Shift+P` |
| Open the window of Atlas | `OpenAppHotkey` | text of up to 64 characters | `Ctrl+Shift+A` |

**Not configured:** Each person decides. They come with the values already shown in the fields.

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v RegionHotkey /t REG_SZ /d "Ctrl+Shift+S" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v CircularHotkey /t REG_SZ /d "Ctrl+Shift+C" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v FreeformHotkey /t REG_SZ /d "Ctrl+Shift+L" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v RepeatLastRegionHotkey /t REG_SZ /d "Ctrl+Shift+R" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v WindowHotkey /t REG_SZ /d "Alt+PrintScreen" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v MonitorHotkey /t REG_SZ /d "Ctrl+Alt+PrintScreen" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v FullScreenHotkey /t REG_SZ /d "Ctrl+PrintScreen" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DelayedCaptureHotkey /t REG_SZ /d "Ctrl+Shift+D" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v QuickOcrHotkey /t REG_SZ /d "Ctrl+Shift+O" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v ColorPickerHotkey /t REG_SZ /d "Ctrl+Shift+P" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v OpenAppHotkey /t REG_SZ /d "Ctrl+Shift+A" /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_CaptureHotkeys/Pol_SecondaryHotkeys
```

OMA-URI, default value that people can change:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_CaptureHotkeys_Recommended/Pol_SecondaryHotkeys_Recommended
```

Value (string):

```xml
<enabled/>
<data id="El_RegionHotkey" value="Ctrl+Shift+S"/>
<data id="El_CircularHotkey" value="Ctrl+Shift+C"/>
<data id="El_FreeformHotkey" value="Ctrl+Shift+L"/>
<data id="El_RepeatLastRegionHotkey" value="Ctrl+Shift+R"/>
<data id="El_WindowHotkey" value="Alt+PrintScreen"/>
<data id="El_MonitorHotkey" value="Ctrl+Alt+PrintScreen"/>
<data id="El_FullScreenHotkey" value="Ctrl+PrintScreen"/>
<data id="El_DelayedCaptureHotkey" value="Ctrl+Shift+D"/>
<data id="El_QuickOcrHotkey" value="Ctrl+Shift+O"/>
<data id="El_ColorPickerHotkey" value="Ctrl+Shift+P"/>
<data id="El_OpenAppHotkey" value="Ctrl+Shift+A"/>
```

</details>

#### Default capture mode

It also exists as a default value, which people can change.

Mode used by the main shortcut and by a click on the tray icon.

| Choice (`DefaultCaptureMode`) | Registry value |
| --- | --- |
| Area | `Region` |
| Circle | `Circular` |
| Window | `Window` |
| One screen | `Monitor` |
| All screens | `FullScreen` |
| Freeform | `Freeform` |

**Not configured:** Each person decides. It comes with Area.

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DefaultCaptureMode /t REG_SZ /d "Window" /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_CaptureHotkeys/Pol_DefaultCaptureMode
```

OMA-URI, default value that people can change:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_CaptureHotkeys_Recommended/Pol_DefaultCaptureMode_Recommended
```

Value (string):

```xml
<enabled/>
<data id="El_DefaultCaptureMode" value="Window"/>
```

</details>

#### Delay before the capture

It also exists as a default value, which people can change.

Seconds to wait before each capture, from 0 to 30. It gives time to open a menu that has to be in the picture.

| Field | Registry value | Accepts | Starts with |
| --- | --- | --- | --- |
| Seconds (0 to 30) | `DefaultDelaySeconds` | number from 0 to 30 | `0` |

**Not configured:** Each person decides. It comes with 0.

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DefaultDelaySeconds /t REG_DWORD /d 3 /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_CaptureHotkeys/Pol_DefaultDelaySeconds
```

OMA-URI, default value that people can change:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_CaptureHotkeys_Recommended/Pol_DefaultDelaySeconds_Recommended
```

Value (string):

```xml
<enabled/>
<data id="El_DefaultDelaySeconds" value="3"/>
```

</details>

#### What happens after the selection

It also exists as a default value, which people can change.

What Atlas does when the mouse button is released.

| Choice (`PostCaptureWorkflow`) | Registry value |
| --- | --- |
| Show the markup tools | `Annotate` |
| Copy and finish | `QuickCopy` |
| Save, copy and finish | `QuickSaveAndCopy` |
| Open in the editor | `OpenStudio` |

**Not configured:** Each person decides. It comes with the markup tools.

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v PostCaptureWorkflow /t REG_SZ /d "QuickCopy" /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_CaptureHotkeys/Pol_PostCaptureWorkflow
```

OMA-URI, default value that people can change:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_CaptureHotkeys_Recommended/Pol_PostCaptureWorkflow_Recommended
```

Value (string):

```xml
<enabled/>
<data id="El_PostCaptureWorkflow" value="QuickCopy"/>
```

</details>

#### Include the mouse pointer

Since version 2.0.2. It also exists as a default value, which people can change.

Draws the mouse pointer in the picture. Handy for tutorials.

| State | What happens |
| --- | --- |
| Enabled | The pointer shows in the captures. |
| Disabled | The pointer never shows. |
| Not configured | Each person decides. It comes turned off. |

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v IncludeCursor /t REG_DWORD /d 1 /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_CaptureHotkeys/Pol_IncludeCursor
```

OMA-URI, default value that people can change:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_CaptureHotkeys_Recommended/Pol_IncludeCursor_Recommended
```

Value (string):

```xml
<enabled/>
```

</details>

#### Thumbnail after the capture

Since version 2.0.2. It also exists as a default value, which people can change.

Card in the corner of the screen to edit, drag, pin or open the folder. Error messages always show.

| State | What happens |
| --- | --- |
| Enabled | The card shows after each capture. |
| Disabled | The capture ends without a message. |
| Not configured | Each person decides. It comes turned on. |

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v ShowNotifications /t REG_DWORD /d 1 /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_CaptureHotkeys/Pol_ShowNotifications
```

OMA-URI, default value that people can change:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_CaptureHotkeys_Recommended/Pol_ShowNotifications_Recommended
```

Value (string):

```xml
<enabled/>
```

</details>

### Appearance and language

Language, theme, accent color and what shows up during the selection.

| Policy | Registry value | Also as a default |
| --- | --- | --- |
| [Language of the application](#language-of-the-application) | `AppLanguage` | ✓ |
| [Light or dark theme](#light-or-dark-theme) | `AppThemeMode` | ✓ |
| [Accent color](#accent-color) | `ThemeAccentPreset`, `ThemeAccentColor` | ✓ |
| [Loupe during the selection](#loupe-during-the-selection) | `ShowMagnifierLoupe` | ✓ |
| [Guide lines during the selection](#guide-lines-during-the-selection) | `ShowCrosshairGuides` | ✓ |
| [Capture sound](#capture-sound) | `PlayCaptureSound` | ✓ |
| [Frame background in the editor](#frame-background-in-the-editor) | `DefaultStudioBackdrop` | ✓ |

#### Language of the application

It also exists as a default value, which people can change.

Language of the windows, menus and messages of Atlas.

| Choice (`AppLanguage`) | Registry value |
| --- | --- |
| Same as Windows | `Auto` |
| Portuguese (Brazil) | `pt-BR` |
| Spanish | `es-ES` |
| English | `en-US` |

**Not configured:** Each person decides. It comes in the language of Windows.

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v AppLanguage /t REG_SZ /d "en-US" /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AppearanceLanguage/Pol_AppLanguage
```

OMA-URI, default value that people can change:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_AppearanceLanguage_Recommended/Pol_AppLanguage_Recommended
```

Value (string):

```xml
<enabled/>
<data id="El_AppLanguage" value="en-US"/>
```

</details>

#### Light or dark theme

It also exists as a default value, which people can change.

Theme of the windows of Atlas.

| Choice (`AppThemeMode`) | Registry value |
| --- | --- |
| Same as Windows | `System` |
| Dark | `Dark` |
| Light | `Light` |

**Not configured:** Each person decides. It comes like Windows.

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v AppThemeMode /t REG_SZ /d "Dark" /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AppearanceLanguage/Pol_AppThemeMode
```

OMA-URI, default value that people can change:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_AppearanceLanguage_Recommended/Pol_AppThemeMode_Recommended
```

Value (string):

```xml
<enabled/>
<data id="El_AppThemeMode" value="Dark"/>
```

</details>

#### Accent color

It also exists as a default value, which people can change.

Color of the buttons and selections. Choose it from the list or write the color of the company as #RRGGBB, which is worth more than the list.

| Choice (`ThemeAccentPreset`) | Registry value |
| --- | --- |
| Blue (#3B82F6) | `#3B82F6` |
| Cyan (#06B6D4) | `#06B6D4` |
| Gold (#D99B26) | `#D99B26` |
| Emerald (#10B981) | `#10B981` |
| Violet (#8B5CF6) | `#8B5CF6` |
| Red (#EF4444) | `#EF4444` |
| Rose (#F43F5E) | `#F43F5E` |
| Indigo (#6366F1) | `#6366F1` |
| Orange (#F97316) | `#F97316` |
| Gray (#64748B) | `#64748B` |

| Field | Registry value | Accepts | Starts with |
| --- | --- | --- | --- |
| Another color (optional, for example #2563EB) | `ThemeAccentColor` | text of up to 16 characters | empty |

**Not configured:** Each person decides. It comes with the blue of Atlas.

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v ThemeAccentPreset /t REG_SZ /d "#10B981" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v ThemeAccentColor /t REG_SZ /d "#2563EB" /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AppearanceLanguage/Pol_ThemeAccentColor
```

OMA-URI, default value that people can change:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_AppearanceLanguage_Recommended/Pol_ThemeAccentColor_Recommended
```

Value (string):

```xml
<enabled/>
<data id="El_ThemeAccentPreset" value="#10B981"/>
<data id="El_ThemeAccentColor" value="#2563EB"/>
```

</details>

#### Loupe during the selection

It also exists as a default value, which people can change.

Magnifies the pixels and shows the color under the pointer.

| State | What happens |
| --- | --- |
| Enabled | The loupe shows. |
| Disabled | The loupe does not show. |
| Not configured | Each person decides. It comes turned on. |

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v ShowMagnifierLoupe /t REG_DWORD /d 1 /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AppearanceLanguage/Pol_ShowMagnifierLoupe
```

OMA-URI, default value that people can change:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_AppearanceLanguage_Recommended/Pol_ShowMagnifierLoupe_Recommended
```

Value (string):

```xml
<enabled/>
```

</details>

#### Guide lines during the selection

It also exists as a default value, which people can change.

Crosshair across the screen that helps to align the area.

| State | What happens |
| --- | --- |
| Enabled | The lines show. |
| Disabled | The lines do not show. |
| Not configured | Each person decides. It comes turned on. |

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v ShowCrosshairGuides /t REG_DWORD /d 1 /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AppearanceLanguage/Pol_ShowCrosshairGuides
```

OMA-URI, default value that people can change:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_AppearanceLanguage_Recommended/Pol_ShowCrosshairGuides_Recommended
```

Value (string):

```xml
<enabled/>
```

</details>

#### Capture sound

It also exists as a default value, which people can change.

A discreet click when the capture is done.

| State | What happens |
| --- | --- |
| Enabled | The sound plays. |
| Disabled | No sound. |
| Not configured | Each person decides. It comes turned off. |

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v PlayCaptureSound /t REG_DWORD /d 1 /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AppearanceLanguage/Pol_PlayCaptureSound
```

OMA-URI, default value that people can change:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_AppearanceLanguage_Recommended/Pol_PlayCaptureSound_Recommended
```

Value (string):

```xml
<enabled/>
```

</details>

#### Frame background in the editor

It also exists as a default value, which people can change.

Colored background around the captures opened in the editor. With a background defined, the frame comes turned on.

| Choice (`DefaultStudioBackdrop`) | Registry value |
| --- | --- |
| None | `None` |
| Obsidian (dark) | `Obsidian` |
| Aurora (indigo and cyan) | `Aurora` |
| Oceanic (blue) | `Oceanic` |
| Emerald (green) | `Emerald` |
| Sunset (amber and red) | `Sunset` |
| Slate (light gray) | `Slate` |

**Not configured:** Each person decides. It comes without a background.

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DefaultStudioBackdrop /t REG_SZ /d "Aurora" /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AppearanceLanguage/Pol_DefaultStudioBackdrop
```

OMA-URI, default value that people can change:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_AppearanceLanguage_Recommended/Pol_DefaultStudioBackdrop_Recommended
```

Value (string):

```xml
<enabled/>
<data id="El_DefaultStudioBackdrop" value="Aurora"/>
```

</details>

### Startup and files

Start with Windows, clipboard, folder, name and format of the files.

| Policy | Registry value | Also as a default |
| --- | --- | --- |
| [Start with Windows](#start-with-windows) | `StartWithWindows` | ✓ |
| [Start in the tray only](#start-in-the-tray-only) | `StartMinimizedInTray` | ✓ |
| [Keep running when the window closes](#keep-running-when-the-window-closes) | `CloseToTray` | ✓ |
| [Copy automatically](#copy-automatically) | `AutoCopyToClipboard` | ✓ |
| [Save automatically](#save-automatically) | `AutoSaveCaptures` | ✓ |
| [Folder of the captures](#folder-of-the-captures) | `DefaultSaveFolder` | ✓ |
| [Name of the files](#name-of-the-files) | `DefaultFileNamePattern` | ✓ |
| [Picture format](#picture-format) | `DefaultImageFormat` | ✓ |
| [JPEG quality](#jpeg-quality) | `JpegQuality` | ✓ |

#### Start with Windows

It also exists as a default value, which people can change.

The shortcuts only work while Atlas is open. With this option it opens by itself, in the tray, when somebody signs in.

| State | What happens |
| --- | --- |
| Enabled | Atlas always starts with Windows. |
| Disabled | Atlas does not start by itself, unless the protection requires it. |
| Not configured | Each person decides. It comes turned on. |

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v StartWithWindows /t REG_DWORD /d 1 /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_StartupStorage/Pol_StartWithWindows
```

OMA-URI, default value that people can change:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_StartupStorage_Recommended/Pol_StartWithWindows_Recommended
```

Value (string):

```xml
<enabled/>
```

</details>

#### Start in the tray only

Since version 2.0.2. It also exists as a default value, which people can change.

Decides whether the window of Atlas shows when it starts with Windows.

| State | What happens |
| --- | --- |
| Enabled | Only the tray icon shows. |
| Disabled | The window also opens. |
| Not configured | Each person decides. It comes turned on. |

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v StartMinimizedInTray /t REG_DWORD /d 1 /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_StartupStorage/Pol_StartMinimizedInTray
```

OMA-URI, default value that people can change:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_StartupStorage_Recommended/Pol_StartMinimizedInTray_Recommended
```

Value (string):

```xml
<enabled/>
```

</details>

#### Keep running when the window closes

Since version 2.0.2. It also exists as a default value, which people can change.

Closing the window leaves Atlas in the tray, with the shortcuts working. The protection policies already require it.

| State | What happens |
| --- | --- |
| Enabled | Atlas stays in the tray. |
| Disabled | Closing the window ends Atlas, and people cannot turn on “No way to exit”. |
| Not configured | Each person decides. It comes turned on. |

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v CloseToTray /t REG_DWORD /d 1 /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_StartupStorage/Pol_CloseToTray
```

OMA-URI, default value that people can change:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_StartupStorage_Recommended/Pol_CloseToTray_Recommended
```

Value (string):

```xml
<enabled/>
```

</details>

#### Copy automatically

It also exists as a default value, which people can change.

Every finished capture goes to the clipboard.

| State | What happens |
| --- | --- |
| Enabled | The capture is ready to paste. |
| Disabled | People copy it when they want to. |
| Not configured | Each person decides. It comes turned on. |

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v AutoCopyToClipboard /t REG_DWORD /d 1 /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_StartupStorage/Pol_AutoCopyToClipboard
```

OMA-URI, default value that people can change:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_StartupStorage_Recommended/Pol_AutoCopyToClipboard_Recommended
```

Value (string):

```xml
<enabled/>
```

</details>

#### Save automatically

It also exists as a default value, which people can change.

Keeps a copy of every capture in the folder defined in “Folder of the captures”.

| State | What happens |
| --- | --- |
| Enabled | Every capture becomes a file. |
| Disabled | Only what people save becomes a file. |
| Not configured | Each person decides. It comes turned off. |

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v AutoSaveCaptures /t REG_DWORD /d 1 /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_StartupStorage/Pol_AutoSaveCaptures
```

OMA-URI, default value that people can change:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_StartupStorage_Recommended/Pol_AutoSaveCaptures_Recommended
```

Value (string):

```xml
<enabled/>
```

</details>

#### Folder of the captures

It also exists as a default value, which people can change.

Where the files are saved. It accepts Windows variables, for example %OneDriveCommercial%\Captures.

It is the folder of automatic saving and the one that “Save as” opens. In that window, people can still choose another one.

| Field | Registry value | Accepts | Starts with |
| --- | --- | --- | --- |
| Folder | `DefaultSaveFolder` | text of up to 260 characters | `%USERPROFILE%\Pictures\Atlas ScreenShot` |

**Not configured:** Each person decides. It comes with %USERPROFILE%\Pictures\Atlas ScreenShot.

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DefaultSaveFolder /t REG_SZ /d "%OneDriveCommercial%\Capturas" /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_StartupStorage/Pol_DefaultSaveFolder
```

OMA-URI, default value that people can change:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_StartupStorage_Recommended/Pol_DefaultSaveFolder_Recommended
```

Value (string):

```xml
<enabled/>
<data id="El_DefaultSaveFolder" value="%OneDriveCommercial%\Capturas"/>
```

</details>

#### Name of the files

It also exists as a default value, which people can change.

Pattern of the name, without the extension. Atlas replaces {company}, {user}, {machine}, {date}, {time} and {seq} with the values of the moment.

It is the name of automatic saving and the one that “Save as” suggests. In that window, people can still write another one.

| Field | Registry value | Accepts | Starts with |
| --- | --- | --- | --- |
| Pattern of the name | `DefaultFileNamePattern` | text of up to 120 characters | `{company}_{date}_{time}_{seq}` |

**Not configured:** Each person decides. It comes with the name of Atlas, the date and the time.

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DefaultFileNamePattern /t REG_SZ /d "{company}_{user}_{date}_{time}" /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_StartupStorage/Pol_DefaultFileNamePattern
```

OMA-URI, default value that people can change:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_StartupStorage_Recommended/Pol_DefaultFileNamePattern_Recommended
```

Value (string):

```xml
<enabled/>
<data id="El_DefaultFileNamePattern" value="{company}_{user}_{date}_{time}"/>
```

</details>

#### Picture format

It also exists as a default value, which people can change.

PNG opens anywhere. WebP is also lossless and smaller. JPEG is the smallest, with some loss.

It is the format of automatic saving and the one that “Save as” suggests. In that window, people can still choose another one.

| Choice (`DefaultImageFormat`) | Registry value |
| --- | --- |
| PNG | `PNG` |
| WebP | `WEBP` |
| JPEG | `JPEG` |
| BMP | `BMP` |

**Not configured:** Each person decides. It comes with PNG.

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DefaultImageFormat /t REG_SZ /d "WEBP" /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_StartupStorage/Pol_DefaultImageFormat
```

OMA-URI, default value that people can change:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_StartupStorage_Recommended/Pol_DefaultImageFormat_Recommended
```

Value (string):

```xml
<enabled/>
<data id="El_DefaultImageFormat" value="WEBP"/>
```

</details>

#### JPEG quality

It also exists as a default value, which people can change.

From 50 to 100. It only applies to JPEG files.

| Field | Registry value | Accepts | Starts with |
| --- | --- | --- | --- |
| Quality (50 to 100) | `JpegQuality` | number from 50 to 100 | `94` |

**Not configured:** Each person decides. It comes with 94.

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v JpegQuality /t REG_DWORD /d 90 /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_StartupStorage/Pol_JpegQuality
```

OMA-URI, default value that people can change:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_StartupStorage_Recommended/Pol_JpegQuality_Recommended
```

Value (string):

```xml
<enabled/>
<data id="El_JpegQuality" value="90"/>
```

</details>

### Markup and data protection

Watermark, blocking of saving to disk, reading of text and codes, and style of the markup.

| Policy | Registry value | Also as a default |
| --- | --- | --- |
| [Block saving to disk](#block-saving-to-disk) | `DisableSaveToDisk` |  |
| [Watermark on every capture](#watermark-on-every-capture) | `EnforceWatermark` | ✓ |
| [Text of the watermark](#text-of-the-watermark) | `WatermarkTemplate` | ✓ |
| [Turn off text reading (OCR)](#turn-off-text-reading-ocr) | `DisableOcr` |  |
| [Turn off code reading](#turn-off-code-reading) | `DisableQrScanner` |  |
| [Turn off pinning to the screen](#turn-off-pinning-to-the-screen) | `DisablePinToScreen` |  |
| [Number of recent captures](#number-of-recent-captures) | `MaxHistoryItems` |  |
| [First step number](#first-step-number) | `DefaultStepStartNumber` | ✓ |
| [Style of the markup](#style-of-the-markup) | `DefaultStrokeColor`, `DefaultStrokeThickness`, `BeautyFrameByDefault` | ✓ |
| [Strength of blur, pixelate and spotlight](#strength-of-blur-pixelate-and-spotlight) | `BlurStrength`, `DimOpacityPercent` | ✓ |

#### Block saving to disk

For places with confidential data. The captures only go to the clipboard: no saving, no opening of the folder and no dragging to other programs.

| State | What happens |
| --- | --- |
| Enabled | Atlas neither saves nor exports files. People can still paste the picture in another program and save it there. The recent captures do not go from one version to the next. |
| Disabled | People can save. |
| Not configured | The same as Disabled. |

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DisableSaveToDisk /t REG_DWORD /d 1 /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AnnotationsGovernance/Pol_DisableSaveToDisk
```

Value (string):

```xml
<enabled/>
```

</details>

#### Watermark on every capture

It also exists as a default value, which people can change.

Stamps a text in the corner of the picture. As long as the policy “Text of the watermark” does not set the text, each person can change it.

| State | What happens |
| --- | --- |
| Enabled | Every capture has the stamp, and nobody removes it in the editor. Only a picture with less than 90 points of width and less than 50 of height has no room for it. |
| Disabled | No capture has the stamp. |
| Not configured | Each person decides. It comes turned off. |

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v EnforceWatermark /t REG_DWORD /d 1 /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AnnotationsGovernance/Pol_EnforceWatermark
```

OMA-URI, default value that people can change:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_AnnotationsGovernance_Recommended/Pol_EnforceWatermark_Recommended
```

Value (string):

```xml
<enabled/>
```

</details>

#### Text of the watermark

It also exists as a default value, which people can change.

Atlas replaces {company}, {user}, {machine}, {date} and {time} with the values of the moment. It only shows with the watermark turned on.

| Field | Registry value | Accepts | Starts with |
| --- | --- | --- | --- |
| Text | `WatermarkTemplate` | text of up to 160 characters | `{user} · {machine} · {date} {time}` |

**Not configured:** Each person decides. It comes with the user, the computer, the date and the time.

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v WatermarkTemplate /t REG_SZ /d "{company} · {user} · {date} {time}" /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AnnotationsGovernance/Pol_WatermarkTemplate
```

OMA-URI, default value that people can change:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_AnnotationsGovernance_Recommended/Pol_WatermarkTemplate_Recommended
```

Value (string):

```xml
<enabled/>
<data id="El_WatermarkTemplate" value="{company} · {user} · {date} {time}"/>
```

</details>

#### Turn off text reading (OCR)

Removes the buttons and the shortcut that copy the text of a picture. The reading is done on the computer itself and never sends anything.

| State | What happens |
| --- | --- |
| Enabled | Nobody copies text from the screen with Atlas. |
| Disabled | Text reading works. |
| Not configured | The same as Disabled. |

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DisableOcr /t REG_DWORD /d 1 /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AnnotationsGovernance/Pol_DisableOcr
```

Value (string):

```xml
<enabled/>
```

</details>

#### Turn off code reading

Removes the buttons that read QR codes and barcodes. It does not depend on the policy of text reading.

| State | What happens |
| --- | --- |
| Enabled | Nobody reads codes with Atlas. |
| Disabled | Code reading works. |
| Not configured | The same as Disabled. |

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DisableQrScanner /t REG_DWORD /d 1 /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AnnotationsGovernance/Pol_DisableQrScanner
```

Value (string):

```xml
<enabled/>
```

</details>

#### Turn off pinning to the screen

Removes the option of leaving a capture floating over the other windows.

| State | What happens |
| --- | --- |
| Enabled | Nobody pins captures. |
| Disabled | Pinning works. |
| Not configured | The same as Disabled. |

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DisablePinToScreen /t REG_DWORD /d 1 /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AnnotationsGovernance/Pol_DisablePinToScreen
```

Value (string):

```xml
<enabled/>
```

</details>

#### Number of recent captures

Captures kept in the Recent page, from 0 to 100. They live in memory only and are gone when Atlas closes. With 0, nothing is kept.

| Field | Registry value | Accepts | Starts with |
| --- | --- | --- | --- |
| Captures (0 to 100) | `MaxHistoryItems` | number from 0 to 100 | `24` |

**Not configured:** 24 are kept.

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v MaxHistoryItems /t REG_DWORD /d 10 /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AnnotationsGovernance/Pol_MaxHistoryItems
```

Value (string):

```xml
<enabled/>
<data id="El_MaxHistoryItems" value="10"/>
```

</details>

#### First step number

It also exists as a default value, which people can change.

Number where the numbered steps tool begins, from 1 to 999.

| Field | Registry value | Accepts | Starts with |
| --- | --- | --- | --- |
| First number (1 to 999) | `DefaultStepStartNumber` | number from 1 to 999 | `1` |

**Not configured:** Each person decides. It comes with 1.

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DefaultStepStartNumber /t REG_DWORD /d 10 /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AnnotationsGovernance/Pol_DefaultStepStartNumber
```

OMA-URI, default value that people can change:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_AnnotationsGovernance_Recommended/Pol_DefaultStepStartNumber_Recommended
```

Value (string):

```xml
<enabled/>
<data id="El_DefaultStepStartNumber" value="10"/>
```

</details>

#### Style of the markup

It also exists as a default value, which people can change.

Color and thickness that arrows, shapes and numbers begin with, and whether each capture in the editor comes with the frame.

| Field | Registry value | Accepts | Starts with |
| --- | --- | --- | --- |
| Color (#RRGGBB) | `DefaultStrokeColor` | text of up to 16 characters | `#EF4444` |
| Thickness (1 to 12) | `DefaultStrokeThickness` | number from 1 to 12 | `3` |
| Use the frame in each capture in the editor | `BeautyFrameByDefault` | `1` (on) or `0` (off) | `0` |

**Not configured:** Each person decides. It comes in red, with thickness 3 and without the frame.

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DefaultStrokeColor /t REG_SZ /d "#EF4444" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DefaultStrokeThickness /t REG_DWORD /d 5 /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v BeautyFrameByDefault /t REG_DWORD /d 1 /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AnnotationsGovernance/Pol_DefaultAnnotationStyle
```

OMA-URI, default value that people can change:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_AnnotationsGovernance_Recommended/Pol_DefaultAnnotationStyle_Recommended
```

Value (string):

```xml
<enabled/>
<data id="El_DefaultStrokeColor" value="#EF4444"/>
<data id="El_DefaultStrokeThickness" value="5"/>
<data id="El_BeautyFrameByDefault" value="true"/>
```

</details>

#### Strength of blur, pixelate and spotlight

It also exists as a default value, which people can change.

Strength that the effects begin with. Blur and pixelate can be reversed: for confidential data, tell people to use the redaction bar (K key), which removes the pixels.

| Field | Registry value | Accepts | Starts with |
| --- | --- | --- | --- |
| Blur and pixelate (4 to 28) | `BlurStrength` | number from 4 to 28 | `14` |
| Darkness around the spotlight (20 to 85%) | `DimOpacityPercent` | number from 20 to 85 | `55` |

**Not configured:** Each person decides. It comes with 14 and 55%.

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v BlurStrength /t REG_DWORD /d 20 /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DimOpacityPercent /t REG_DWORD /d 70 /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AnnotationsGovernance/Pol_PrivacyRedactionDefaults
```

OMA-URI, default value that people can change:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_AnnotationsGovernance_Recommended/Pol_PrivacyRedactionDefaults_Recommended
```

Value (string):

```xml
<enabled/>
<data id="El_BlurStrength" value="20"/>
<data id="El_DimOpacityPercent" value="70"/>
```

</details>

### Updates

Whether Atlas updates itself, how often it looks and where it downloads from. Set these policies for the computer: a task of the system does the installation, and it does not read the policies of the user.

| Policy | Registry value | Also as a default |
| --- | --- | --- |
| [Allow updates by Atlas](#allow-updates-by-atlas) | `EnableAutoUpdate` |  |
| [When there is a new version](#when-there-is-a-new-version) | `AutoUpdateMode` | ✓ |
| [Hours between checks](#hours-between-checks) | `UpdateCheckIntervalHours` | ✓ |
| [Another update address](#another-update-address) | `CustomUpdateUrl` |  |

#### Allow updates by Atlas

Main switch. Disable it when each version is sent by Intune or by another tool.

| State | What happens |
| --- | --- |
| Enabled | Atlas looks for new versions, the way defined in “When there is a new version”. |
| Disabled | Atlas never looks for or installs versions. |
| Not configured | The same as Enabled. |

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v EnableAutoUpdate /t REG_DWORD /d 1 /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_UpdatesMaintenance/Pol_EnableAutoUpdate
```

Value (string):

```xml
<enabled/>
```

</details>

#### When there is a new version

It also exists as a default value, which people can change.

What Atlas does when it finds a new version. In MSI installations the system makes the change, without windows and without asking for an administrator, when nobody is capturing.

| Choice (`AutoUpdateMode`) | Registry value |
| --- | --- |
| Install silently | `AutoInstall` |
| Only tell the person | `NotifyOnly` |
| Only when the person checks | `ManualOnly` |
| Never look | `Disabled` |

**Not configured:** It installs silently, and each person can change that.

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v AutoUpdateMode /t REG_SZ /d "NotifyOnly" /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_UpdatesMaintenance/Pol_AutoUpdateMode
```

OMA-URI, default value that people can change:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_UpdatesMaintenance_Recommended/Pol_AutoUpdateMode_Recommended
```

Value (string):

```xml
<enabled/>
<data id="El_AutoUpdateMode" value="NotifyOnly"/>
```

</details>

#### Hours between checks

It also exists as a default value, which people can change.

From 1 to 720 hours (30 days).

| Field | Registry value | Accepts | Starts with |
| --- | --- | --- | --- |
| Hours (1 to 720) | `UpdateCheckIntervalHours` | number from 1 to 720 | `24` |

**Not configured:** Once a day, and each person can change that.

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v UpdateCheckIntervalHours /t REG_DWORD /d 12 /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_UpdatesMaintenance/Pol_UpdateCheckIntervalHours
```

OMA-URI, default value that people can change:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_UpdatesMaintenance_Recommended/Pol_UpdateCheckIntervalHours_Recommended
```

Value (string):

```xml
<enabled/>
<data id="El_UpdateCheckIntervalHours" value="12"/>
```

</details>

#### Another update address

For whoever keeps the versions in a server of the company: an https:// address or owner/repository on GitHub. The server has to follow the format described in the documentation.

| Field | Registry value | Accepts | Starts with |
| --- | --- | --- | --- |
| Address | `CustomUpdateUrl` | text of up to 260 characters | `sesantanajr/Atlas-ScreenShot` |

**Not configured:** Atlas uses the official page on GitHub.

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v CustomUpdateUrl /t REG_SZ /d "https://atualizacoes.contoso.com/atlas" /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_UpdatesMaintenance/Pol_CustomUpdateUrl
```

Value (string):

```xml
<enabled/>
<data id="El_CustomUpdateUrl" value="https://atualizacoes.contoso.com/atlas"/>
```

</details>

### Keep Atlas always running

Keeps people from closing Atlas and brings it back when it is ended. Shutting Windows down, signing out and updating Atlas are never blocked.

| Policy | Registry value | Also as a default |
| --- | --- | --- |
| [Protection profile](#protection-profile) | `ProtectionProfile` |  |
| [Remove the way to exit](#remove-the-way-to-exit) | `PreventUserExit` |  |
| [Reopen when it is ended](#reopen-when-it-is-ended) | `EnableWatchdogGuardian` |  |
| [Block ending the task](#block-ending-the-task) | `ProtectProcessDacl` |  |
| [Icon always visible in the tray](#icon-always-visible-in-the-tray) | `AlwaysShowTrayIcon` | ✓ |

#### Protection profile

Turns on the protections below all at once. Use Maximum to have Atlas always open. A single policy of this folder is worth more than the profile.

The profile None does not undo the protection that came from the setup or that the person turned on. To undo it, disable “Remove the way to exit”.

| Choice (`ProtectionProfile`) | Registry value |
| --- | --- |
| 0 - None: people can exit | `0` |
| 1 - Tray: no way to exit, starts with Windows, icon always visible | `1` |
| 2 - Maximum: the same, and Atlas comes back by itself and cannot be ended without an administrator | `2` |

**Not configured:** The same as None.

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v ProtectionProfile /t REG_DWORD /d 2 /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_SecurityPersistence/Pol_ProtectionProfile
```

Value (string):

```xml
<enabled/>
<data id="El_ProtectionProfile" value="2"/>
```

</details>

#### Remove the way to exit

Removes Exit from the tray menu, refuses --quit and --uninstall from people who are not administrators, starts Atlas with Windows and keeps the icon visible. By itself it also turns on the next two protections, unless the profile is 1.

| State | What happens |
| --- | --- |
| Enabled | People cannot exit Atlas. |
| Disabled | People can exit, even with a protection profile. |
| Not configured | The protection profile decides. Without one, the person does. |

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v PreventUserExit /t REG_DWORD /d 1 /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_SecurityPersistence/Pol_PreventUserExit
```

Value (string):

```xml
<enabled/>
```

</details>

#### Reopen when it is ended

A second process of Atlas itself waits and opens it again in about one second. When both are ended, a scheduled task of Windows opens Atlas within one minute.

| State | What happens |
| --- | --- |
| Enabled | Atlas comes back by itself. |
| Disabled | Atlas stays closed until somebody opens it. |
| Not configured | The protection profile decides. Without one, the person does. |

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v EnableWatchdogGuardian /t REG_DWORD /d 1 /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_SecurityPersistence/Pol_EnableWatchdogGuardian
```

Value (string):

```xml
<enabled/>
```

</details>

#### Block ending the task

People who are not administrators get “Access is denied” when they end Atlas in the Task Manager. The system and the administrators still can.

| State | What happens |
| --- | --- |
| Enabled | Only an administrator ends the task. |
| Disabled | Anybody ends the task. |
| Not configured | The protection profile decides. Without one, the person does. |

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v ProtectProcessDacl /t REG_DWORD /d 1 /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_SecurityPersistence/Pol_ProtectProcessDacl
```

Value (string):

```xml
<enabled/>
```

</details>

#### Icon always visible in the tray

It also exists as a default value, which people can change.

Keeps the icon beside the clock, out of the hidden icons menu of Windows 11.

| State | What happens |
| --- | --- |
| Enabled | The icon goes back to the taskbar when somebody hides it. |
| Disabled | Windows and the person decide. |
| Not configured | Each person decides. It comes turned on. |

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v AlwaysShowTrayIcon /t REG_DWORD /d 1 /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_SecurityPersistence/Pol_AlwaysShowTrayIcon
```

OMA-URI, default value that people can change:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_SecurityPersistence_Recommended/Pol_AlwaysShowTrayIcon_Recommended
```

Value (string):

```xml
<enabled/>
```

</details>

### Branding and interface

Name and logo of the company, support button and parts of the window that can be hidden.

| Policy | Registry value | Also as a default |
| --- | --- | --- |
| [Name and logo of the company](#name-and-logo-of-the-company) | `CompanyName`, `CustomAppSubtitle`, `CustomLogoPath` |  |
| [Support button](#support-button) | `CustomSupportLabel`, `CustomSupportUrl` |  |
| [Click on the tray icon](#click-on-the-tray-icon) | `TrayClickAction` | ✓ |
| [Hide the Updates page](#hide-the-updates-page) | `HideUpdateSettings` |  |
| [Hide the About page](#hide-the-about-page) | `HideAboutSection` |  |

#### Name and logo of the company

They show at the top of the window and in the tray. The name is also used for {company} in the files and in the watermark. The logo is a PNG, JPEG or ICO of up to 5 MB in a local disk: network addresses are ignored. Keep it in a folder that only administrators can change.

| Field | Registry value | Accepts | Starts with |
| --- | --- | --- | --- |
| Name of the company | `CompanyName` | text of up to 64 characters | empty |
| Line below the name (optional) | `CustomAppSubtitle` | text of up to 96 characters | empty |
| File of the logo (optional, for example %ProgramData%\Contoso\logo.png) | `CustomLogoPath` | text of up to 260 characters | empty |

**Not configured:** The name of Atlas shows.

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v CompanyName /t REG_SZ /d "Contoso" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v CustomAppSubtitle /t REG_SZ /d "TI Contoso" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v CustomLogoPath /t REG_SZ /d "%ProgramData%\Contoso\logo.png" /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_EnterpriseBranding/Pol_CompanyBranding
```

Value (string):

```xml
<enabled/>
<data id="El_CompanyName" value="Contoso"/>
<data id="El_CustomAppSubtitle" value="TI Contoso"/>
<data id="El_CustomLogoPath" value="%ProgramData%\Contoso\logo.png"/>
```

</details>

#### Support button

Button in the menu of the window and in the tray that opens the help desk or an e-mail. It accepts https:, http: and mailto:.

| Field | Registry value | Accepts | Starts with |
| --- | --- | --- | --- |
| Text of the button | `CustomSupportLabel` | text of up to 48 characters | `IT support` |
| Address (for example https://support.contoso.com) | `CustomSupportUrl` | text of up to 260 characters | empty |

**Not configured:** There is no support button.

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v CustomSupportLabel /t REG_SZ /d "IT support" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v CustomSupportUrl /t REG_SZ /d "https://suporte.contoso.com" /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_EnterpriseBranding/Pol_CompanySupportLink
```

Value (string):

```xml
<enabled/>
<data id="El_CustomSupportLabel" value="IT support"/>
<data id="El_CustomSupportUrl" value="https://suporte.contoso.com"/>
```

</details>

#### Click on the tray icon

It also exists as a default value, which people can change.

What a click on the icon does. The right button always opens the menu.

| Choice (`TrayClickAction`) | Registry value |
| --- | --- |
| Take a capture | `StartCapture` |
| Open the window of Atlas | `OpenHub` |
| Copy text from the screen | `QuickOcr` |
| Repeat the last area | `RepeatLastRegion` |

**Not configured:** Each person decides. It comes taking a capture.

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v TrayClickAction /t REG_SZ /d "OpenHub" /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_EnterpriseBranding/Pol_TrayClickAction
```

OMA-URI, default value that people can change:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_EnterpriseBranding_Recommended/Pol_TrayClickAction_Recommended
```

Value (string):

```xml
<enabled/>
<data id="El_TrayClickAction" value="OpenHub"/>
```

</details>

#### Hide the Updates page

Removes the page and the update messages from the window. It does not turn the updates off: the policies of Updates do that.

| State | What happens |
| --- | --- |
| Enabled | The page does not show. |
| Disabled | The page shows. |
| Not configured | The same as Disabled. |

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v HideUpdateSettings /t REG_DWORD /d 1 /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_EnterpriseBranding/Pol_HideUpdateSettings
```

Value (string):

```xml
<enabled/>
```

</details>

#### Hide the About page

Removes the About page from the menu of the window.

| State | What happens |
| --- | --- |
| Enabled | The page does not show. |
| Disabled | The page shows. |
| Not configured | The same as Disabled. |

<details>
<summary>Registry and OMA-URI</summary>

Registry, to test on one computer:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v HideAboutSection /t REG_DWORD /d 1 /f
```

OMA-URI, mandatory policy:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_EnterpriseBranding/Pol_HideAboutSection
```

Value (string):

```xml
<enabled/>
```

</details>

<!-- /policies -->

## Coming from older templates

Nothing has to change. Revision 2.1 keeps every name, value and category of the 1.x templates and of revision 2.0. It adds four policies (`IncludeCursor`, `ShowNotifications`, `StartMinimizedInTray` and `CloseToTray`) and the folder of the default values. Atlas 2.0.1 and older ignore what is new.

Group Policy accepts the new files over the old ones. In Intune, an imported ADMX that has profiles in use cannot be replaced: keep the old one, or remove the profiles, import the new one and create them again.

`UpdateChannel`, removed in 1.2.6, is still ignored.
