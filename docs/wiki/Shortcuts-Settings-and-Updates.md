<p align="center">
  <strong>🇺🇸 English</strong> · <a href="Atalhos-Configuracoes-e-Atualizacoes">🇧🇷 Português (Brasil)</a> · <a href="Atajos-Configuracion-y-Actualizaciones">🇪🇸 Español</a>
</p>

> [Wiki Home](Home) › **Chapter 4: Shortcuts, Settings & Automatic Updates**

# 4. Shortcuts, Settings & Automatic Updates

Every setting in Atlas ScreenShot takes effect live in real time — no restart required.

---

## Global Hotkeys, Hybrid PrintScreen Engine & Laptop Profiles

Open **Shortcuts** in the top navigation bar to remap all **12 global shortcuts**, diagnose laptop keys in the **Live Key Tester**, or apply one of **3 1-click keyboard presets** (**Desktop `PrintScreen`**, **Modern Laptop `Fn + PrintScreen`** with `Win+Shift+S` firmware interception, or **Compact Keyboard `Ctrl+Shift+S / F12`**). Click any keycap box and press your shortcut, or press **`Backspace`** to clear it.

![Global Hotkeys Settings](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/settings-hotkeys.png)

| Action | Default Shortcut |
| --- | --- |
| Primary capture (default mode) | `PrintScreen` (`Fn+Print` / `Shift+Print`) |
| Direct Screen OCR (copy text offline) | `Ctrl+Shift+O` |
| Capture rectangular area | `Ctrl+Shift+S` |
| Capture circular area | `Ctrl+Shift+C` |
| Capture freeform lasso area | `Ctrl+Shift+L` |
| Repeat last captured region | `Ctrl+Shift+R` |
| Capture window | `Alt+PrintScreen` |
| Capture single monitor | `Ctrl+Alt+PrintScreen` |
| Capture all screens | `Ctrl+PrintScreen` |
| Capture with delay timer | `Ctrl+Shift+D` |
| Open Color Picker (`#HEX` / `RGB`) | `Ctrl+Shift+P` |
| Open Atlas ScreenShot Hub | `Ctrl+Shift+A` |

> [!NOTE]
> **Dedicated Hybrid Engine (`Win32 RegisterHotKey` + Dedicated STA `WH_KEYBOARD_LL`):** In `v1.2.3`, the low-level keyboard hook runs on its own **dedicated background STA message pump** (immune to UI thread pauses and Windows `LowLevelHooksTimeout` eviction), captures `PrintScreen` across UIPI over elevated Admin windows, intercepts modern laptop firmware where `Fn+Print` emits `Win+Shift+S` (`VK_LWIN + VK_SHIFT + 0x53`), broadcasts `WM_SETTINGCHANGE` to release Windows 11 Snipping Tool immediately, and live-reloads ADMX policies every 5 seconds.

---

## Capture Modes, Delay Timer & Auto-Save

![Capture & Output Settings](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/settings-capture.png)

- **Default Capture Mode & Delay (`0s–30s`):** use 2s–10s delays to expand menus or tooltips before freezing the screen.
- **Auto-Copy & Auto-Save:** automatically copy every completed capture to the clipboard and/or write it straight to disk.
- **Smart Save Path:** expands Windows environment variables such as `%USERPROFILE%\Pictures\Atlas ScreenShot` or `%OneDriveCommercial%\Pictures\Screenshots`.
- **Post-Capture Workflow (`v1.2.3`):** choose whether releasing the mouse opens annotations (*Annotate*), copies immediately (*Quick Copy*), saves & copies (*Quick Save*), or opens *Studio* (hold `Ctrl` on release for instant copy or `Alt` to force annotations).
- **Filename Tokens:** `{company}`, `{user}`, `{machine}`, `{date}`, `{time}`, `{seq}` (default: `Atlas_{date}_{time}_{seq}`).
- **Default Format & WebP/JPEG Quality (`50%–100%`):** export as `PNG`, `WebP`, `JPEG`, or `BMP` with a live `WebP/JPEG` compression slider (default `92%`, also enforceable via ADMX).
- **Personalization Studio & Always-Visible System Tray:** organized into two clean sub-views (**Capture & Style** | **Identity, Tray & HUD**) to customize default stroke color, `S/M/L` thickness, Beauty Frame by default, blur/dim strength, HUD density, tray left-click behavior, and **Permanent System Tray Visibility (`AlwaysShowTrayIcon` / Windows 11 `IsPromoted = 1`)** so the tray icon never disappears into the overflow flyout (even if `explorer.exe` restarts).

---

## Appearance, Themes & Instant Languages

- **3 Live Languages:** switch anytime between **English (`EN`)**, **Português (`PT`)**, and **Español (`ES`)** from the top bar.
- **Themes:** **Dark (Obsidian-Graphite)**, **Light (Alabaster)**, or **Follow Windows theme** (quick Sun/Moon button in the top bar).
- **Accent Color:** 6 harmonious studio presets (default `#4F6BF6`) or any custom `#RRGGBB` hex code.

---

## Cryptographic GitHub Automatic Updates (SHA-256)

Open **System** in the top navigation bar to inspect your current version, run on-demand checks, or adjust automatic update policies:

![Automatic Updates Screen](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/updates-intune.png)

```mermaid
flowchart TD
  A["Check GitHub Releases<br/>(Redirect + API Fallback)"] --> B["Download Package &amp;<br/>Verify SHA256SUMS.txt"]
  B --> C{"MSI Install &amp;<br/>Standard User?"}
  C -- "Yes" --> D["Notify User • Click Update Now<br/>UAC Prompt (/passive) • Safe if Cancelled"]
  C -- "No (Elevated / SYSTEM / Portable)" --> E["Pause Watchdog Maintenance Window<br/>Silent Install (/qn or Atomic Swap)"]
  D --> F["Relaunch Quietly in System Tray"]
  E --> F
```

> [!TIP]
> **Strict HTTPS, Zero `%TEMP%` Scripts & Dual Atomic Swap (`v1.2.3`):** The updater enforces **strict HTTPS**, verifies **`SHA256SUMS.txt`** cryptographically, atomically swaps both `AtlasScreenShot.exe` and `AtlasGuardian.exe` without `%TEMP%` PowerShell scripts, and on standard user sessions with a `Program Files` MSI install never closes the running app without UAC confirmation.

---

| Previous | Home | Next |
| :--- | :---: | ---: |
| [← 3. Annotations, Studio, OCR & QR](Annotations-Studio-OCR-and-QR) | [Wiki Home](Home) | [5. Enterprise Intune & ADMX →](Enterprise-Intune-and-ADMX-Policies) |
