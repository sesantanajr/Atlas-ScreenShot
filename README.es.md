![Atlas ScreenShot — Captura de pantalla y anotación ligera en MSI para Windows y Microsoft Intune](docs/assets/atlas-screenshot-cover.svg)

<p align="center">
  <a href="README.md">🇧🇷 Português (Brasil)</a> · <a href="README.en.md">🇺🇸 English</a> · <strong>🇪🇸 Español</strong>
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest"><img src="https://img.shields.io/github/v/release/sesantanajr/Atlas-ScreenShot?style=for-the-badge&color=2563EB" alt="Última versión"></a>
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/actions/workflows/build.yml"><img src="https://img.shields.io/github/actions/workflow/status/sesantanajr/Atlas-ScreenShot/build.yml?branch=main&style=for-the-badge&label=Windows%20CI" alt="Build Windows"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/Licencia-MIT-10B981?style=for-the-badge" alt="Licencia MIT"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-0EA5E9?style=for-the-badge" alt="Windows 10 y 11">
  <img src="https://img.shields.io/badge/Intune-MSI%20%2B%2028%20ADMX-D99B26?style=for-the-badge" alt="Microsoft Intune MSI y ADMX">
</p>

---

# Atlas ScreenShot

**Suite moderna, autosuficiente (`.NET 8 + SkiaSharp + ZXing + WinRT OCR`, MSI completo de ~63 MB sin dependencias externas) y 100% open-source de captura de pantalla, anotación y acabado Studio para Windows 10 y Windows 11 — diseñada para captura multimonitor 1:1 sin distorsión en DPI mixto, reemplazo de PrintScreen, HUD premium con lupa óptica circular, actualización automática desde GitHub con verificación SHA-256 y administración completa en Microsoft Intune mediante MSI y 28 directivas ADMX/ADML.**

## Características destacadas

- **Runtime 100% independiente (`.NET 8 x64` + `SkiaSharp` + `ZXing.Net`):** MSI autocontenido (> 60 MB) compatible con WDAC/AppLocker, sin dependencias del sistema ni `powershell.exe`.
- **Nuevo HUD de captura Obsidian-Glass + Lupa Óptica Circular (`132×132`):** iconos vectoriales SVG nítidos, píldora de ayuda separada, mira de alto contraste y lectura instantánea `#HEX · X, Y`.
- **Reemplazo nativo de `PrintScreen` (`WH_KEYBOARD_LL`)** y 9 atajos globales personalizables.
- **6 modos de captura + temporizador (`0–30s`) + Cuentagotas circular (`Ctrl+Shift+P`):** Área Rectangular, Área Circular (PNG transparente), Forma Libre, Ventana (bordes DWM), Una Pantalla y Todas las Pantallas.
- **Motor gráfico SkiaSharp, Editor Studio, QR y OCR nativo:** Atenuar/Foco (*Spotlight*), **Desenfoque Gaussiano real (Skia)**, Pixelar, **Regla / Medidor en píxeles (`px`)**, Flechas, Rectángulos, Círculos, Líneas, Lápiz, Resaltador, Texto, **Pasos secuenciales `1, 2, 3...` con número inicial configurable**, **Editor Studio con 6 fondos degradados**, **Lector offline de códigos QR/barras**, **OCR WinRT en memoria (< 60 ms)**, exportación **WebP/PNG/JPEG/BMP**, **Marca de agua corporativa** y **Fijar en pantalla (Pin)**.
- **Instalador MSI interactivo y silencioso:** barra de progreso, selección de inicio automático con Windows, pantalla de finalización con opción *Abrir y ejecutar ahora* y botón *Finalizar*, además de instalación y actualización silenciosa (`/qn`, `--install --silent`, `--update --silent`).
- **Actualización automática desde GitHub y 28 políticas ADMX/ADML:** modos `AutoInstall`, `NotifyOnly`, `ManualOnly` y `Disabled`, canal `Stable`/`Preview`, verificación SHA-256 y protección anti-cierre (`PreventUserExit`, `EnableWatchdogGuardian`, `ProtectProcessDacl`).
- **3 idiomas completos en tiempo real:** Español, Português (Brasil) e English (interfaz y plantillas ADML).

## Capturas de la interfaz (v1.2.1)

<table>
  <tr>
    <td width="50%"><b>Panel principal (Tema Oscuro Obsidian-Graphite)</b><br><img src="docs/screenshots/dashboard-dark.png" alt="Panel principal en tema oscuro" width="100%"></td>
    <td width="50%"><b>Panel principal (Tema Claro Alabaster)</b><br><img src="docs/screenshots/dashboard-light.png" alt="Panel principal en tema claro" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><b>Actualizaciones automáticas y Microsoft Intune</b><br><img src="docs/screenshots/updates-intune.png" alt="Actualizaciones automáticas desde GitHub e Intune" width="100%"></td>
    <td width="50%"><b>Asistente de instalación (Progreso, Auto-inicio y Finalizar)</b><br><img src="docs/screenshots/installer-wizard.png" alt="Asistente de instalación finalizado" width="100%"></td>
  </tr>
</table>

### Nuevo HUD de Captura y Lupa Óptica Circular
![Nuevo HUD de captura Obsidian-Glass y lupa óptica circular](docs/screenshots/capture-hud.png)

### Barra Flutuante Studio con Iconos SVG (Atenuar, Skia Blur, Regla `px`, QR y Pasos `3 · 4 · 5`)
![Editor de captura y anotación en tiempo real](docs/screenshots/capture-editor.png)

## Instalación silenciosa (Microsoft Intune)

```powershell
msiexec /i Atlas-ScreenShot-1.2.1-x64.msi /qn /norestart AUTOSTART=1 REPLACEPRINTSCREEN=1 DEFAULTLANG=es-ES THEME=Dark ACCENT=4F6BF6 CAPTUREMODE=Region DELAYSECONDS=0 ENABLEAUTOUPDATE=1 AUTOUPDATEMODE=AutoInstall PREVENTEXIT=1 ENABLEWATCHDOG=1
```

Guías completas:
- [Guía de despliegue en Microsoft Intune (LOB MSI, Win32, ADMX y Remediations)](docs/INTUNE-DEPLOYMENT.md)
- [Catálogo completo de 28 directivas ADMX / Registro](docs/GROUP-POLICY-ADMX.md)
- [Política de firma de código y SmartScreen](CODE_SIGNING_POLICY.md)

## Licencia
Distribuido bajo licencia [MIT](LICENSE). Sin telemetría, código abierto y verificación `SHA256SUMS.txt`.
