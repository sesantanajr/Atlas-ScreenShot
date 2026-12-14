<p align="center">
  <strong>🇺🇸 English</strong> · <a href="Atalhos-Configuracoes-e-Atualizacoes">🇧🇷 Português (Brasil)</a> · <a href="Atajos-Configuracion-y-Actualizaciones">🇪🇸 Español</a>
</p>

> [Wiki Home](Home) › **Shortcuts and settings**

# Shortcuts and settings

Change the global shortcuts, the default behavior and the look of Atlas ScreenShot. Changes take effect at once. There is no restart.

## Shortcuts

Open the **Shortcuts** tab. There are 12 global shortcuts.

![Shortcuts tab](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/settings-hotkeys.png)

| Action | Default |
| --- | --- |
| Primary capture (uses your default capture mode) | `PrintScreen`. Laptops: also `Fn+Print` and `Shift+Print` |
| Direct OCR (copy text from the screen) | `Ctrl+Shift+O` |
| Rectangular area | `Ctrl+Shift+S` |
| Circular area | `Ctrl+Shift+C` |
| Freeform lasso | `Ctrl+Shift+L` |
| Repeat last area | `Ctrl+Shift+R` |
| Window | `Alt+PrintScreen` |
| One monitor | `Ctrl+Alt+PrintScreen` |
| All monitors | `Ctrl+PrintScreen` |
| Delayed capture | `Ctrl+Shift+D` |
| Color picker | `Ctrl+Shift+P` |
| Open Atlas ScreenShot | `Ctrl+Shift+A` |

**To change one:** click its box and press the new combination. Press `Backspace` to clear it. A warning appears if two actions use the same combination.

**Quick profiles** (buttons above the list):

| Profile | What it does |
| --- | --- |
| Desktop (PrintScreen) | Puts every shortcut back to its default. For a full keyboard |
| Laptop (Fn+Print Hybrid) | Keeps `PrintScreen` as the primary shortcut and turns on the four switches below, including the `Win+Shift+S` interception. Use it when `Fn+Print` opens the Windows snipping tool or does nothing |
| Laptop (Ctrl+Shift+S / F12) | Turns on the same four switches, makes `Ctrl+Shift+S` the primary shortcut, `F12` the rectangular area, and `Ctrl+Shift+W`, `Ctrl+Shift+M`, `Ctrl+Shift+F` window, monitor and all monitors. For keyboards without a usable `PrintScreen` key |

**Switches:**

| Switch | What it does |
| --- | --- |
| Replace default Windows PrintScreen key | Atlas takes the key from Windows (default: on) |
| Force PrintScreen always active | `PrintScreen` and `Fn+Print` capture even when you set another primary shortcut |
| Extended laptop compatibility | Also accepts `Fn+Print`, `Shift+Print` and key-up events (default: on) |
| Modern laptop (intercept Win+Shift+S) | Some laptops send `Win+Shift+S` for `Fn+Print`. Atlas captures that instead (default: off) |

The **Test Key / Fn+Print** button shows exactly which keys Windows receives, which helps when a laptop key does nothing. **Restore defaults** resets the shortcuts only.

Atlas registers shortcuts with Windows (`RegisterHotKey`) and also watches the keyboard with a low-level hook. It cannot override shortcuts that Windows reserves, the secure desktop (UAC prompts, sign-in screen) or keys that only the laptop firmware handles. See [Troubleshooting](Troubleshooting-and-FAQ#fnprint-opens-the-snipping-tool-or-does-nothing).

In a capture, the annotation keys and the HUD keys are listed in [Capture modes and HUD](Capture-Modes-and-HUD#precision-tips) and [Annotations, Studio, OCR and QR](Annotations-Studio-OCR-and-QR#annotation-bar).

## Settings

The **Settings** tab has two sub-tabs.

![Settings tab](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/settings-capture.png)

### Capture & Style

| Setting | Default |
| --- | --- |
| Default capture mode for the primary shortcut | Region |
| Delay before capture | 0 s (range 0 to 30 s) |
| Include the mouse pointer | Off |
| After capture: Annotate, Copy, Save or Studio | Annotate |
| Copy every capture to the clipboard | On |
| Save every capture to the save folder | Off |
| Save folder | `%USERPROFILE%\Pictures\Atlas ScreenShot`. Environment variables such as `%OneDriveCommercial%` work |
| File name pattern | `Atlas_{date}_{time}_{seq}`. Tokens: `{company}`, `{user}`, `{machine}`, `{date}`, `{time}`, `{seq}` |
| Image format | PNG. Others: WebP, JPEG, BMP |
| WebP and JPEG quality | 94 (range 50 to 100) |
| Annotation defaults | Color, thickness, first step number, dim opacity, blur strength, Studio backdrop, presentation frame |
| Watermark | Off. Template and tokens are described in [Studio editor](Annotations-Studio-OCR-and-QR#studio-editor) |
| Language | Automatic (follows Windows). Also English, Português, Español. The **PT / ES / EN** buttons in the top bar switch it at any time |
| Theme | Follow Windows. Also Dark or Light. The sun button in the top bar toggles it |
| Accent color | `#4F6BF6`. Nine presets or any `#RRGGBB` |
| Start with Windows | On |
| Start minimized in the tray | On |
| Keep running in the tray when the window is closed | On |
| Notifications when copying or saving | On |

### Identity, Tray & HUD

| Setting | Default |
| --- | --- |
| Brand name, subtitle and logo (PNG, ICO or JPG) | Empty |
| Quick-link button (label and URL: `https:`, `http:` or `mailto:`) | Empty |
| Single click on the tray icon | Start capture. Others: open the Hub, direct OCR, repeat last area |
| Keep the tray icon always visible | On |
| Show the magnifier loupe, show the alignment guides | On |
| Play a sound after capture | Off |

Settings locked by your organization show a "Managed by your organization" banner and cannot be edited. See [Enterprise](Enterprise-Intune-and-ADMX-Policies).

## System tab

| Card | What it has |
| --- | --- |
| GitHub Automatic Updates | Current version, on/off switch, update mode, check interval and **Check for updates now**. See [Updates and silent install](Updates-and-Silent-Install) |
| Security & Persistence | Resilience profile and switches. See [Protection profiles](Enterprise-Intune-and-ADMX-Policies#protection-profiles) |
| Setup & Diagnostics | **Setup Wizard** (the small setup window) and **Copy Diagnostics** (the same JSON as `--status`) |
| Administrative Policies | The policies active on this PC, their source and value |

![System tab](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/updates-intune.png)

---

| Previous | Home | Next |
| :--- | :---: | ---: |
| [← Annotations, Studio, OCR and QR](Annotations-Studio-OCR-and-QR) | [Wiki Home](Home) | [Updates and silent install →](Updates-and-Silent-Install) |
