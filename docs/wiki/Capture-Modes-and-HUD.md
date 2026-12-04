<p align="center">
  <strong>🇺🇸 English</strong> · <a href="Modos-de-Captura-e-HUD">🇧🇷 Português (Brasil)</a> · <a href="Modos-de-Captura-y-HUD">🇪🇸 Español</a>
</p>

> [Wiki Home](Home) › **Chapter 2: Capture Modes & Mica-Glass HUD**

# 2. Capture Modes & Mica-Glass HUD

Pressing **`PrintScreen`** freezes your entire desktop at native 1:1 physical pixel resolution and opens the floating **Mica-Glass Command Dock** anchored cleanly inside the monitor under your cursor.

![Mica-Glass Capture HUD and Circular Optical Loupe](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/capture-hud.png)

---

## Anatomy of the Pre-Selection Command Dock

| Control | Purpose |
| --- | --- |
| **6 Mode Pills + OCR** | Switch live between **Region**, **Circle**, **Lasso**, **Window**, **Display**, **All**, or **Direct OCR** (`Ctrl+Shift+O`) |
| **Live Delay Chip (`⏱ 0s`)** | Click directly inside the HUD to cycle **`0s` → `3s` → `5s` → `0s`** without opening Settings |
| **Eyedropper Icon** | Copies the `#HEX` color magnified inside the circular loupe (same as pressing **`C`**) |
| **Close (`×` / `Esc`)** | Cancels the capture without modifying the clipboard |
| **Detached Whisper Pill** | Displays real-time keyboard tips cleanly beneath the dock |

---

## All 6 Capture Modes + Dedicated Color Picker

| Mode | Default Shortcut | Best For |
| --- | --- | --- |
| **Rectangular Area (`Region`)** | `PrintScreen` / `Ctrl+Shift+S` | Everyday screenshots with 132×132 circular loupe, alignment hairlines, and 8 circular precision handles |
| **Circular / Elliptical (`Circular`)** | `Ctrl+Shift+C` | Round avatars, badges, and spotlight crops exported as transparent PNGs (hold **`Shift`** for a perfect circle) |
| **Freeform Lasso (`Freeform`)** | HUD Pill / Dashboard | Freehand contours around irregular shapes or UI elements |
| **Window (`Window`)** | `Alt+PrintScreen` | Auto-detects the hovered window using clean DWM extended frame bounds (zero shadow bleed) |
| **Single Monitor (`Monitor`)** | `Ctrl+Alt+PrintScreen` | Captures one complete monitor; on 2+ displays, hover over the target screen and click |
| **All Monitors (`FullScreen`)** | `Ctrl+PrintScreen` | Captures the complete multi-monitor virtual desktop |
| **Direct Screen OCR** | `Ctrl+Shift+O` / HUD `OCR` Pill | Drag over any text on screen to extract and copy it offline straight to the clipboard via native Windows OCR |
| **Color Picker** | `Ctrl+Shift+P` | Dedicated `140×140` Circular Optical Loupe: **left-click** copies `#HEX`, **right-click** copies `rgb(r, g, b)` |

---

## Precision Selection Tips

> [!TIP]
> **Hold `Space` while dragging** to slide the entire selection rectangle across the screen without releasing the mouse button — ideal when your starting corner was a few pixels off!

- **Circular Optical Loupe (`132×132`):** magnifies pixels under your cursor with dual-contrast optical crosshairs (crisp over both pure white and pure black surfaces) plus a `#HEX · X, Y` capsule readout.
- **Dashed Alignment Hairlines:** horizontal and vertical alignment guides span the active monitor so you can line up UI borders before clicking.
- **Hold `Shift` while dragging:** locks a **1:1 aspect ratio** (perfect square or perfect circle).
- **Press `C` before locking:** copies the exact `#HEX` pixel color under the reticle.
- **Hold `Ctrl` or `Alt` when releasing the mouse (`v1.2.2`):** override your default Post-Capture Workflow on the fly — hold **`Ctrl`** for instant copy to clipboard, or **`Alt`** to force the inline annotation bar.
- **Press `Ctrl+R` after locking:** immediately resets selection on the same frozen capture.

---

## Mixed-DPI Multi-Monitor Accuracy (Per-Monitor V2)

Atlas ScreenShot enumerates every attached display via `EnumDisplayMonitors`, captures each monitor at physical resolution with `CreateDC("DISPLAY")`, and pins the overlay via Win32 `SetWindowPos` while blocking `WM_DPICHANGED` jumps. Even when pairing a **150% laptop screen** with a **100% external monitor**, captures stay pixel-accurate 1:1 and floating toolbars never split across the bezel between two screens.

---

| Previous | Home | Next |
| :--- | :---: | ---: |
| [← 1. Getting Started](Getting-Started-and-Installation) | [Wiki Home](Home) | [3. Annotations, Studio, OCR & QR →](Annotations-Studio-OCR-and-QR) |
