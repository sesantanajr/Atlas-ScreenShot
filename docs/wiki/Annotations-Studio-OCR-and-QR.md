<p align="center">
  <strong>🇺🇸 English</strong> · <a href="Anotacoes-Editor-Studio-OCR-e-QR">🇧🇷 Português (Brasil)</a> · <a href="Anotaciones-Editor-Studio-OCR-y-QR">🇪🇸 Español</a>
</p>

> [Wiki Home](Home) › **Chapter 3: Annotations, Studio Editor, OCR & QR**

# 3. Annotations, Studio Editor, OCR & QR Scanner

Release your mouse after selecting an area to launch the **Floating Studio Annotation Dock** — engineered with crisp custom SVG icons, native **SkiaSharp** image processing, offline **WinRT OCR**, and offline **`ZXing.Net`** QR decoding.

![Floating Studio Annotation Dock](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/capture-editor.png)

---

## Row 1 — Annotation Tools & Smart Actions

### Focus, Privacy & 1:1 High-DPI Precision (`v1.2.3`)
- **True 1:1 Physical Pixel Scaling (`100%–250%` DPI):** in `v1.2.3`, logical WPF canvas coordinates map seamlessly to physical bitmap pixels — ensuring razor-sharp blurs, spotlights, arrows, and callouts on 4K monitors and 125%/150%/200% DPI Windows laptops.
- **Select / Move / Delete:** select, drag, or reposition any placed arrow, shape, step badge, or text label (`Delete` or `Backspace` removes the selected item; hold `Alt + Drag` to pan a locked crop rectangle).
- **Spotlight / Dim (`Esmaecer`):** draw one or more bright focus windows while smoothly dimming everything outside them (default dim opacity configurable by user or ADMX policy).
- **Gaussian Blur (`SkiaSharp`):** real hardware-quality `SKImageFilter.CreateBlur` to redact API tokens, passwords, Tenant IDs, and PII (strength configurable and enforceable via ADMX).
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
- **OCR (`O`):** extracts all readable text directly to the clipboard.
- **QR Scan (`Q`):** decodes QR codes, URLs, and barcodes offline and copies results to the clipboard (can be disabled via ADMX policy `DisableQrScanner`).
- **Pin to Screen:** floats the capture as an always-on-top card — in `v1.2.3`, use **`Ctrl + MouseWheel`** for smooth scale zoom (`50%–250%`), **mouse wheel** for opacity (`25%–100%`), **`O`** (or right-click context menu) for instant Quick OCR straight from any pinned card, and `PNG`/`WebP`/`JPEG` export (automatically hidden under DLP `DisableSaveToDisk`).
- **Studio Editor:** opens the full standalone Studio Editor window.
- **Save (`Ctrl+S`)** (`PNG`, `WebP`, `JPEG`, `BMP`) · **Copy (`Enter`)** · **Cancel (`Esc`)**

---

## Frameless Atlas Studio, Direct Screen OCR (`Ctrl+Shift+O`) & Paste (`Ctrl+V`)

<p align="center">
  <img src="https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/studio-editor.png" alt="Frameless Atlas Studio with Aurora Backdrop and Inline OCR Drawer" width="100%">
</p>

> [!TIP]
> Need to extract text from a locked dialog, PDF, or video? Press **`Ctrl+Shift+O`** (or click **Screen OCR** in the Hub / **OCR** in the Capture HUD) and drag over any text to copy it offline in `< 60 ms`! Already copied an image? Press **`Ctrl+V`** in the Hub to polish it straight inside **Atlas Studio**!

Inside the frameless Atlas Studio (`v1.2.3`), toggle **`S` / `M` / `L`** stroke weights right in the top toolbar, combine smooth **`Ctrl + MouseWheel`** canvas zoom (`- / 100% / +`), **Studio Gradient Backdrops**, and single-key **`O`** (OCR) / **`Q`** (QR) shortcuts for the non-blocking **inline OCR / QR Inspector Drawer**:

| Option | Choices |
| --- | --- |
| **Backdrop Presets** | `None`, `Obsidian`, `Aurora`, `Oceanic`, `Emerald`, `Sunset`, `Slate` (default configurable via ADMX) |
| **Canvas Padding** | `0 px`, `24 px`, `44 px`, `68 px` |
| **Studio Window Header** | Toggle optional studio titlebar dots & realistic Skia drop shadow |
| **Compliance Watermark** | Optional or ADMX-enforced `{company} · {user} · {machine} · {date} {time}` stamp |
| **Export Formats** | `PNG`, **`WebP`** (crisp modern web compression), `JPEG`, `BMP` |

---

| Previous | Home | Next |
| :--- | :---: | ---: |
| [← 2. Capture Modes & HUD](Capture-Modes-and-HUD) | [Wiki Home](Home) | [4. Shortcuts, Settings & Updates →](Shortcuts-Settings-and-Updates) |
