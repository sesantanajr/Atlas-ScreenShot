<p align="center">
  <strong>🇺🇸 English</strong> · <a href="Anotacoes-Editor-Studio-OCR-e-QR">🇧🇷 Português (Brasil)</a> · <a href="Modos-de-Captura-Anotaciones-y-Studio">🇪🇸 Español</a>
</p>

# Annotations, Studio Editor, OCR & QR Scanner

As soon as you finish selecting an area, the **Floating Studio Annotation Dock** appears cleanly below (or above) your selection with custom SVG icons and live editing controls.

![Live Studio Annotation Dock](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/capture-editor.png)

---

## Row 1 — Annotation & Smart Action Tools

### Focus & Privacy (Native SkiaSharp)
- **Select / Move:** click any existing arrow, shape, step badge, or text callout to move or edit it.
- **Spotlight / Dim (`Esmaecer`):** drag one or more bright focus windows while smoothly dimming everything outside them — ideal for tutorials and executive reports.
- **Gaussian Blur (`SkiaSharp`):** applies true hardware-quality Gaussian blur (`SKImageFilter.CreateBlur`) to redact API keys, passwords, e-mails, and Tenant IDs cleanly.
- **Mosaic Pixelate:** obscures sensitive fields with crisp pixel blocks.

### Shapes, Drawing & Pixel Measurement
- **Arrow, Rectangle, Ellipse, Line:** crisp vector objects with selectable colors and 3 quick thickness presets (**`S` / `M` / `L`**).
- **Architectural Pixel Ruler (`Measure`):** drag between any two UI edges to render an exact distance bar with end-caps and a centered **`px`** pill — perfect for UI/UX design reviews.
- **Freehand Pen & Highlighter:** smooth ink drawing and translucent marker strokes.
- **Text Callout:** crisp pill-framed labels that stay readable over busy backgrounds.

### Sequential Step Markers (`1, 2, 3...`) with Custom Start Number
Click the **`1·2`** tool to place numbered callout badges in sequence:
- Change the starting number **on the fly** using **`Start #: - [ 6 ] +`** on Row 2 (for instance, start at **`3`** to produce `3, 4, 5...` when continuing a multi-screenshot tutorial!).
- Undoing (`Ctrl+Z`) automatically rewinds the counter; click the reset arrow (`↻`) to jump back to your default start number.
- You can also pre-set the starting number directly from the Dashboard quick stepper or via ADMX policy.

### Smart Actions (Right Side of Dock)
- **Reselect Area (`Ctrl+R`):** pick a different area on the same frozen capture.
- **Undo (`Ctrl+Z`) / Redo (`Ctrl+Y`):** full non-destructive annotation history.
- **OCR (`WinRT Windows.Media.Ocr`):** extracts all readable text directly in memory (**`< 60 ms`**, 100% offline, zero `powershell.exe`) and copies it straight to your clipboard.
- **QR / Barcode Scanner (`ZXing.Net`):** decodes QR codes, URLs, Wi-Fi payloads, and barcodes completely offline and copies the decoded text to your clipboard.
- **Pin to Screen:** floats the annotated screenshot as an always-on-top reference card over other windows. Scroll your **mouse wheel** over a pinned capture to adjust opacity, drag to reposition, or double-click to close.
- **Open in Studio Editor:** opens the full standalone Studio Editor for gradient backdrops and fine polish.
- **Save (`Ctrl+S`) / Copy (`Enter`):** save as **PNG**, **WebP**, **JPEG**, or **BMP**, or copy instantly to the clipboard.

---

## Row 2 — Studio Styling & Quick Toggles

- **9 Curated Studio Swatches:** active color displays a luminous white halo ring.
- **Stroke Size (`S` · `M` · `L`):** switch line thickness in 1 click.
- **Step Counter Controls (`- [ # ] + ↻`):** control sequential numbering live.
- **Studio Frame (`Moldura Studio`):** wraps your screenshot in a rounded card with soft Skia drop shadow and gradient frame.
- **Watermark (`Marca d'água`):** stamps optional or policy-enforced compliance text (`{user} · {machine} · {date} {time}`).

---

## Atlas Studio Editor & Paste-to-Edit (`Ctrl+V`)

Need to polish a screenshot you already copied from another app?
1. Open the Atlas ScreenShot Dashboard and click **Paste & Edit** (or simply press **`Ctrl+V`** anywhere in the Dashboard).
2. The standalone **Atlas Studio Editor** opens with the live **Studio Backdrop Strip**:
   - **7 Backdrop Presets:** `None`, `Obsidian`, `Aurora`, `Oceanic`, `Emerald`, `Sunset`, and `Slate`
   - **Padding Pills:** `0`, `24`, `44`, or `68 px` breathing room around your capture
   - **Window Header Toggle:** adds clean studio window titlebar dots on top of your screenshot
   - **Modern Export:** save to **PNG**, **WebP** (smaller, crisp web-ready files), **JPEG**, or **BMP**.

### Next Step
Customize hotkeys, themes, and automatic updates in **[Shortcuts, Settings & Automatic Updates](Shortcuts-Settings-and-Updates)**.
