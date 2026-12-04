![Atlas ScreenShot — Suite moderna de captura de pantalla, anotación Studio, OCR y códigos QR para Windows](docs/assets/atlas-screenshot-cover.svg)

<p align="center">
  <a href="README.md">🇺🇸 English</a> · <a href="README.pt-BR.md">🇧🇷 Português (Brasil)</a> · <strong>🇪🇸 Español</strong>
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest"><img src="https://img.shields.io/github/v/release/sesantanajr/Atlas-ScreenShot?style=for-the-badge&color=4F6BF6" alt="Última versión"></a>
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/actions/workflows/build.yml"><img src="https://img.shields.io/github/actions/workflow/status/sesantanajr/Atlas-ScreenShot/build.yml?branch=main&style=for-the-badge&label=Windows%20CI" alt="Build Windows"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/Licencia-MIT-10B981?style=for-the-badge" alt="Licencia MIT"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-0EA5E9?style=for-the-badge" alt="Windows 10 y 11">
  <img src="https://img.shields.io/badge/.NET%208-Self--Contained-6366F1?style=for-the-badge" alt=".NET 8 Autosuficiente">
  <img src="https://img.shields.io/badge/Intune-MSI%20%2B%2028%20ADMX-D99B26?style=for-the-badge" alt="Microsoft Intune MSI y ADMX">
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest"><b>Descargar MSI x64</b></a> ·
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Inicio-ES"><b>Wiki y Manual de Uso</b></a> ·
  <a href="#caracteristicas-destacadas">Características</a> ·
  <a href="#como-usar-y-atajos">Cómo Usar y Atajos</a> ·
  <a href="#instalacion-y-actualizaciones">Instalación y Actualizaciones</a> ·
  <a href="#despliegue-intune-admx">Intune y ADMX</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

---

# Atlas ScreenShot

**Suite moderna, 100% autosuficiente (`.NET 8 + SkiaSharp + ZXing + WinRT OCR`, MSI independiente de ~62 MB sin prerrequisitos del sistema) y open-source de captura de pantalla, anotación y acabado Studio para Windows 10 y Windows 11 — diseñada para reemplazar la tecla `PrintScreen`, capturar con precisión 1:1 en configuraciones multimonitor con DPI mixto, actualizarse desde GitHub con verificación SHA-256 y administrarse de extremo a extremo en Microsoft Intune mediante MSI y 28 directivas ADMX/ADML.**

| Independiente y Autosuficiente | Experiencia Studio Completa | Corporativo (Intune y GPO) |
| --- | --- | --- |
| Runtime **`.NET 8.0 x64` autocontenido**, motor gráfico nativo **`SkiaSharp`** y decodificador offline **`ZXing.Net`** (~62 MB MSI). Sin dependencias externas, sin `powershell.exe`, sin telemetría. | **HUD Mica-Glass** con **41 iconos vectoriales SVG**, **Lupa Óptica Circular (`132×132`)**, retraso en vivo `0s/3s/5s`, guías de alineación, arrastre con Barra Espaciadora, **Editor Studio (6 degradados)**, Desenfoque Gaussiano real, Regla `px`, OCR WinRT (`<60 ms`), lector QR offline, pasos `1·2·3`, Pegar y Editar (`Ctrl+V`) y exportación `WebP/PNG/JPEG/BMP`. | Instalador MSI interactivo y silencioso (`/qn`) compatible con WDAC/AppLocker, **28 directivas ADMX/ADML** (`en-US`, `pt-BR`, `es-ES`), protección anti-cierre + Watchdog Guardian, actualizaciones GitHub gobernadas y Proactive Remediations. |

---

## Wiki y Manual de Uso

Explora los artículos paso a paso en la **[Wiki de Atlas ScreenShot](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Inicio-ES)** (en **English**, **Português** y **Español**):

- **[Inicio en Español](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Inicio-ES)** — Visión general y navegación rápida
- **[Instalación y Primeros Pasos](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Instalacion-y-Primeros-Pasos)** — Asistente MSI, portátil, CLI silenciosa y bandeja del sistema
- **[Modos de Captura, Anotaciones y Editor Studio](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Modos-de-Captura-Anotaciones-y-Studio)** — PrintScreen, HUD Mica-Glass, Lupa Circular, Desenfoque Skia, Regla `px`, OCR, QR y Fondos Studio
- **[Atajos, Actualizaciones e Intune / ADMX](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Atajos-Actualizaciones-e-Intune-ADMX)** — 9 atajos globales, actualizaciones SHA-256 y las 28 directivas ADMX/ADML

---

<a id="caracteristicas-destacadas"></a>
## Características destacadas

- **Runtime 100% independiente (`.NET 8.0 x64` + `SkiaSharp` + `ZXing.Net`):** MSI autocontenido (~62 MB) compatible con WDAC/AppLocker, sin dependencias externas ni `powershell.exe`.
- **Nuevo HUD de captura Mica-Glass + 41 iconos SVG + Lupa Óptica Circular (`132×132`):** bordes especulares, selector rápido de retraso `0s / 3s / 5s`, guías de alineación, **mantener `Espacio` para mover la selección al arrastrar**, mira de doble contraste y lectura `#HEX · X, Y`.
- **Reemplazo nativo de `PrintScreen` (`WH_KEYBOARD_LL`) y precisión multimonitor Per-Monitor V2 DPI:** captura 1:1 en pantallas con escalas mixtas (ej. portátil 150% + monitor 100%) sin distorsión ni cortes entre pantallas.
- **6 modos de captura + Cuentagotas circular (`Ctrl+Shift+P`):** Área Rectangular, Área Circular (PNG transparente), Forma Libre, Ventana (bordes DWM limpios), Una Pantalla y Todas las Pantallas.
- **Motor SkiaSharp, Editor Studio, OCR WinRT y QR offline:** Atenuar/Foco (*Spotlight*), **Desenfoque Gaussiano real (Skia)**, Mosaico, **Regla / Medidor en píxeles (`px`)**, Flechas, Rectángulos, Círculos, Líneas, Lápiz, Resaltador, Texto, **Pasos secuenciales `1, 2, 3...` con inicio configurable**, **Pegar y Editar (`Ctrl+V`)**, **Editor Studio con 6 fondos degradados**, **OCR WinRT en memoria (`< 60 ms`)**, **Lector offline de QR/barras**, exportación **WebP/PNG/JPEG/BMP**, **Marca de agua corporativa** y **Fijar en pantalla (Pin)**.
- **3 idiomas completos en tiempo real:** English, Português (Brasil) y Español (interfaz y plantillas ADML).

---

<a id="como-usar-y-atajos"></a>
## Cómo usar y atajos de teclado

| Acción | Atajo Predeterminado | Contexto |
| --- | --- | --- |
| Captura principal (modo predeterminado) | `PrintScreen` | Global |
| Capturar área rectangular / circular | `Ctrl+Shift+S` · `Ctrl+Shift+C` | Global |
| Capturar ventana / un monitor / todas las pantallas | `Alt+PrintScreen` · `Ctrl+Alt+PrintScreen` · `Ctrl+PrintScreen` | Global |
| Capturar con retraso / Cuentagotas / Abrir panel | `Ctrl+Shift+D` · `Ctrl+Shift+P` · `Ctrl+Shift+A` | Global |
| Pegar imagen del portapapeles en el Editor Studio | `Ctrl+V` | Panel Principal |
| Mover la selección mientras arrastras | Mantener `Espacio` | HUD de Captura |
| Proporción 1:1 / Copiar `#HEX` / Nueva área | `Shift` · `C` · `Ctrl+R` | HUD / Anotación |
| Copiar / Guardar / Deshacer / Rehacer / Cancelar | `Enter` · `Ctrl+S` · `Ctrl+Z` · `Ctrl+Y` · `Esc` | Anotación |

---

## Capturas de la interfaz (`v1.2.1`)

<table>
  <tr>
    <td width="50%"><b>Panel principal (Tema Oscuro Obsidian-Graphite)</b><br><img src="docs/screenshots/dashboard-dark.png" alt="Panel principal en tema oscuro" width="100%"></td>
    <td width="50%"><b>Panel principal (Tema Claro Alabaster)</b><br><img src="docs/screenshots/dashboard-light.png" alt="Panel principal en tema claro" width="100%"></td>
  </tr>
</table>

### Nuevo HUD Mica-Glass, Guías de Alineación y Lupa Óptica Circular (`132×132`)
![Nuevo HUD de captura Mica-Glass y lupa óptica circular](docs/screenshots/capture-hud.png)

### Barra Flotante Studio con Iconos SVG (Atenuar, Skia Blur, Regla `px`, QR y Pasos `3 · 4 · 5`)
![Editor de captura y anotación en tiempo real](docs/screenshots/capture-editor.png)

<table>
  <tr>
    <td width="50%"><b>Actualizaciones Automáticas desde GitHub</b><br><img src="docs/screenshots/updates-intune.png" alt="Actualizaciones automáticas desde GitHub" width="100%"></td>
    <td width="50%"><b>Asistente de Instalación (Progreso, Auto-inicio y Finalizar)</b><br><img src="docs/screenshots/installer-wizard.png" alt="Asistente de instalación finalizado" width="100%"></td>
  </tr>
</table>

---

<a id="instalacion-y-actualizaciones"></a>
<a id="despliegue-intune-admx"></a>
## Instalación silenciosa, actualizaciones y Microsoft Intune

```powershell
# Instalación silenciosa MSI (Intune LOB / Win32 / SCCM)
msiexec /i Atlas-ScreenShot-1.2.1-x64.msi /qn /norestart AUTOSTART=1 REPLACEPRINTSCREEN=1 DEFAULTLANG=es-ES THEME=Dark ACCENT=4F6BF6 CAPTUREMODE=Region DELAYSECONDS=0 ENABLEAUTOUPDATE=1 AUTOUPDATEMODE=AutoInstall PREVENTEXIT=1 ENABLEWATCHDOG=1

# Actualización silenciosa verificada por SHA-256 desde GitHub
AtlasScreenShot.exe --update --silent

# Diagnóstico JSON para inventario y Proactive Remediations
AtlasScreenShot.exe --status
```

Guías completas:
- [Wiki de Atlas ScreenShot (Artículos de Uso)](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Inicio-ES)
- [Guía de despliegue en Microsoft Intune (LOB MSI, Win32, ADMX y Remediations)](docs/INTUNE-DEPLOYMENT.md)
- [Catálogo completo de 28 directivas ADMX / Registro](docs/GROUP-POLICY-ADMX.md)
- [Política de firma de código y SmartScreen](CODE_SIGNING_POLICY.md)

## Licencia y Seguridad
Distribuido bajo licencia [MIT](LICENSE). Sin telemetría, OCR/QR 100% offline, verificación criptográfica `SHA256SUMS.txt` y atestación de procedencia GitHub (`gh attestation verify`). Consulta [SECURITY.md](SECURITY.md).
