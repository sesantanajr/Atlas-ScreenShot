<p align="center">
  <strong>🇺🇸 English</strong> · <a href="Anotacoes-Editor-Studio-OCR-e-QR">🇧🇷 Português (Brasil)</a> · <a href="Anotaciones-Editor-Studio-OCR-y-QR">🇪🇸 Español</a>
</p>

> [Wiki Home](Home) › **Chapter 3: Annotations, Studio Editor, OCR & QR**

# 3. Annotations, Studio Editor, OCR & QR Scanner

Release your mouse after selecting an area to launch the **Floating Studio Annotation Dock** — engineered with crisp custom SVG icons, native **SkiaSharp** image processing, offline **WinRT OCR**, and offline **`ZXing.Net`** QR decoding.

![Floating Studio Annotation Dock](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/capture-editor.png)

---

## Row 1 — Annotation Tools & Smart Actions

### Focus & Privacy (Native SkiaSharp)
- **Select / Move:** select, drag, or reposition any placed arrow, shape, step badge, or text label.
- **Spotlight / Dim (`Esmaecer`):** draw one or more bright focus windows while smoothly dimming everything outside them.
- **Gaussian Blur (`SkiaSharp`):** real hardware-quality `SKImageFilter.CreateBlur` to redact API tokens, passwords, Tenant IDs, and PII.
- **Mosaic Pixelate:** clean blocky redaction for sensitive regions.

### Vector Drawing & Pixel Ruler (`px`)
- **Arrow, Rectangle, Ellipse, Line:** crisp vector objects in 9 studio colors and 3 stroke weights (**`S` / `M` / `L`**).
- **Architectural Pixel Ruler (`Measure`):** drag between any two edges to display an exact pixel distance line with end-caps and a centered **`px`** pill — ideal for UI/UX design specs.
- **Freehand Pen, Highlighter & Text Callout:** smooth ink drawing, translucent marker strokes, and high-contrast pill text labels.

### Sequential Step Markers (`1, 2, 3...`) with Custom Start Number
Click **`1·2`** to drop auto-incrementing numbered callouts:
- Set any starting number live in Row 2 (**`Start #: - [ 6 ] +`**) — for example, start at **`3`** to annotate `3, 4, 5...` across multi-step documentation.
- Undoing (`Ctrl+Z`) automatically rolls back the counter; click **`↻`** to reset to your default starting number.

> [!IMPORTANT]
> **100% Offline Intelligence:** Both **OCR** (`Windows.Media.Ocr`, `< 60 ms`, zero `powershell.exe`) and **QR / Barcode Scanning** (`ZXing.Net`) run strictly in local memory — no image ever leaves your computer.

### Smart Actions (Right Side of Dock)
- **Reselect (`Ctrl+R`)** · **Undo (`Ctrl+Z`)** · **Redo (`Ctrl+Y`)**
- **OCR:** extracts all readable text directly to the clipboard.
- **QR Scan:** decodes QR codes, URLs, and barcodes offline and copies results to the clipboard.
- **Pin to Screen:** floats the capture as an always-on-top card (scroll **mouse wheel** to change opacity, drag to move, double-click to close).
- **Studio Editor:** opens the full standalone Studio Editor window.
- **Save (`Ctrl+S`)** (`PNG`, `WebP`, `JPEG`, `BMP`) · **Copy (`Enter`)** · **Cancel (`Esc`)**

---

## Atlas Studio Editor & Paste-to-Edit (`Ctrl+V`)

> [!TIP]
> Already copied a screenshot from another app? Open the Atlas ScreenShot Dashboard and press **`Ctrl+V`** (or click **Paste & Edit**) to open it directly inside the **Atlas Studio Editor**!

Inside the Studio Editor, use the live **Studio Backdrop Strip** to transform plain captures into presentation visuals:

| Option | Choices |
| --- | --- |
| **Backdrop Presets** | `None`, `Obsidian`, `Aurora`, `Oceanic`, `Emerald`, `Sunset`, `Slate` |
| **Canvas Padding** | `0 px`, `24 px`, `44 px`, `68 px` |
| **Studio Window Header** | Toggle optional studio titlebar dots & realistic Skia drop shadow |
| **Compliance Watermark** | Optional or ADMX-enforced `{user} · {machine} · {date} {time}` stamp |
| **Export Formats** | `PNG`, **`WebP`** (crisp modern web compression), `JPEG`, `BMP` |

---

| Previous | Home | Next |
| :--- | :---: | ---: |
| [← 2. Capture Modes & HUD](Capture-Modes-and-HUD) | [Wiki Home](Home) | [4. Shortcuts, Settings & Updates →](Shortcuts-Settings-and-Updates) |
