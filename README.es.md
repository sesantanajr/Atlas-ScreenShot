![Atlas ScreenShot — Suite moderna de captura de pantalla, anotación Studio, OCR y códigos QR para Windows](docs/assets/atlas-screenshot-cover.svg)

<p align="center">
  <a href="README.md">🇺🇸 English</a> · <a href="README.pt-BR.md">🇧🇷 Português (Brasil)</a> · <strong>🇪🇸 Español</strong>
</p>

<p align="center">
  <b>Velocidad minimalista. Acabado de estudio. Pensado para Escritorio, Portátil y Empresas.</b><br>
  Suite 100% autosuficiente (<code>.NET 8 + SkiaSharp + ZXing + WinRT OCR</code>) y open-source de captura de pantalla, anotación y personalización corporativa para Windows 10 y Windows 11.
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-x64.msi"><img src="docs/assets/download-msi-es.svg" alt="Descargar Atlas ScreenShot 1.2.3 — MSI Windows x64" width="272"></a>
  &nbsp;
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-admx-policies.zip"><img src="docs/assets/download-admx-es.svg" alt="Descargar Directivas ADMX/ADML 1.2.3 — 50 Directivas Intune y GPO" width="265"></a>
  &nbsp;
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Inicio-ES"><img src="docs/assets/open-wiki-es.svg" alt="Abrir Wiki y Manual de Uso de Atlas ScreenShot" width="258"></a>
</p>

<p align="center">
  <a href="#explora-la-experiencia">Explorar Recursos</a> ·
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Inicio-ES"><b>Wiki y Manual de Uso</b></a> ·
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-admx-policies.zip"><b>Descargar ADMX/ADML (ZIP)</b></a> ·
  <a href="#como-usar-y-atajos">Atajos</a> ·
  <a href="#despliegue-intune-admx">Microsoft Intune y 50 ADMX</a> ·
  <a href="CHANGELOG.md">Notas de la Versión (v1.2.3)</a>
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/actions/workflows/build.yml"><img src="https://img.shields.io/github/actions/workflow/status/sesantanajr/Atlas-ScreenShot/build.yml?branch=main&style=flat-square&label=Windows%20CI" alt="Windows CI"></a>
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest"><img src="https://img.shields.io/github/v/release/sesantanajr/Atlas-ScreenShot?style=flat-square&color=4F6BF6&label=Versi%C3%B3n" alt="Última versión"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/Licencia-MIT-10B981?style=flat-square" alt="Licencia MIT"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-0EA5E9?style=flat-square" alt="Windows 10 y 11">
  <img src="https://img.shields.io/badge/.NET%208-Autosuficiente-6366F1?style=flat-square" alt=".NET 8 Autosuficiente">
  <img src="https://img.shields.io/badge/Intune-MSI%20%2B%2050%20ADMX-D99B26?style=flat-square" alt="Microsoft Intune MSI + 50 ADMX">
</p>

<p align="center">
  <img src="docs/assets/metrics-es.svg" alt="Capacidades Clave de Atlas ScreenShot v1.2.3" width="100%">
</p>

---

## Diseñado para velocidad diaria, portátiles y gobernanza corporativa

**Atlas ScreenShot v1.2.3** ofrece un **Hub de Comandos Minimalista (`960×620`)** tanto para **uso personal como corporativo**, con **Motor Híbrido `Win32 RegisterHotKey` + Hilo Dedicado `WH_KEYBOARD_LL`**, **protección anti-cierre real mediante `AtlasGuardian.exe` desacoplado (~150ms)** e **icono permanente en la bandeja (sin desaparecer en iconos ocultos)**, gobernado por **50 directivas ADMX/ADML en vivo (con Modo Kiosco y DLP)**.

| PrintScreen Híbrido y Portátiles | Hub Minimalista y Atlas Studio | `AtlasGuardian` y Gobernanza (50 ADMX) |
| --- | --- | --- |
| **Doble capa `Win32 RegisterHotKey` + Hilo Dedicado `WH_KEYBOARD_LL`** funciona sobre ventanas elevadas (UIPI), maneja `WM_KEYUP` / `VK_PRINT` / `SysRq` y `Win+Shift+S` en portátiles (`Fn+Print`), difunde `WM_SETTINGCHANGE` y se recupera tras suspensión. | Hub minimalista `960×620` sin desplazamiento infinito, **8 controles de recorte**, **Repetir Última Área (`R`)**, **OCR Directo (`Ctrl+Shift+O`)**, **Arrastrar y Soltar**, HUD Mica-Glass, Lupa `132×132`, **6 Fondos Studio** y `WebP/PNG/JPEG/BMP`. | MSI `.NET 8 + SkiaSharp` autosuficiente (~64 MB), **50 directivas ADMX/ADML en vivo** (`en-US`, `pt-BR`, `es-ES`), **`AtlasGuardian.exe`** (`CREATE_BREAKAWAY_FROM_JOB` + DACL + Tarea OS), **Modo Kiosco (`EnforcedLockedUi`)**, **DLP (`DisableSaveToDisk`)** y updates HTTPS SHA-256. |

---

<a id="explora-la-experiencia"></a>
## Explora la experiencia

Todas las capturas siguientes se generan automáticamente desde el ejecutable compilado `v1.2.3` en CI. Haz clic en cualquier imagen para verla a tamaño completo.

### 01 · Nuevo Hub Minimalista (Oscuro y Claro)

<table>
  <tr>
    <td width="50%"><b>Hub Minimalista — Tema Oscuro Obsidian</b><br><a href="docs/screenshots/dashboard-dark.png"><img src="docs/screenshots/dashboard-dark.png" alt="Hub minimalista tema oscuro" width="100%"></a></td>
    <td width="50%"><b>Hub Minimalista — Tema Claro Alabaster</b><br><a href="docs/screenshots/dashboard-light.png"><img src="docs/screenshots/dashboard-light.png" alt="Hub minimalista tema claro" width="100%"></a></td>
  </tr>
</table>

---

### 02 · HUD Mica-Glass, OCR Directo y Lupa Óptica Circular

<a href="docs/screenshots/capture-hud.png"><img src="docs/screenshots/capture-hud.png" alt="HUD Mica-Glass con OCR Directo y Lupa Óptica Circular 132x132" width="100%"></a>

---

### 03 · Barra Flotante Compacta y Atlas Studio sin Bordes

<table>
  <tr>
    <td width="50%"><b>Barra Flotante Compacta (Portátiles)</b><br><a href="docs/screenshots/capture-editor.png"><img src="docs/screenshots/capture-editor.png" alt="Barra Flotante Studio con Desenfoque SkiaSharp, Regla 426px y Pasos 3-4-5" width="100%"></a></td>
    <td width="50%"><b>Atlas Studio sin Bordes y Panel OCR Inline</b><br><a href="docs/screenshots/studio-editor.png"><img src="docs/screenshots/studio-editor.png" alt="Atlas Studio con fondo Aurora y panel OCR inline" width="100%"></a></td>
  </tr>
</table>

---

### 04 · Motor Híbrido PrintScreen, Perfiles de Portátil y Preferencias Limpias

<table>
  <tr>
    <td width="50%"><b>Atajos Híbridos y Perfiles para Portátil</b><br><a href="docs/screenshots/settings-hotkeys.png"><img src="docs/screenshots/settings-hotkeys.png" alt="Atajos globales y perfiles para escritorio y portátil" width="100%"></a></td>
    <td width="50%"><b>Preferencias Horizontales y Flujos</b><br><a href="docs/screenshots/settings-capture.png"><img src="docs/screenshots/settings-capture.png" alt="Preferencias de captura, flujo post-captura y estilo" width="100%"></a></td>
  </tr>
</table>

---

### 05 · Personalización Corporativa ADMX/ADML y Gobernanza

<table>
  <tr>
    <td width="50%"><b>Marca Corporativa y Directivas ADMX en Vivo</b><br><a href="docs/screenshots/corporate-branding.png"><img src="docs/screenshots/corporate-branding.png" alt="Personalización Corporativa ADMX con marca de empresa y botón Soporte TI" width="100%"></a></td>
    <td width="50%"><b>Actualizaciones SHA-256 y Persistencia</b><br><a href="docs/screenshots/updates-intune.png"><img src="docs/screenshots/updates-intune.png" alt="Actualizaciones automáticas SHA-256 y diagnóstico" width="100%"></a></td>
  </tr>
</table>

<details>
<summary><b>Ver Asistente de Instalación Interactivo (v1.2.3)</b></summary>
<br>
<a href="docs/screenshots/installer-wizard.png"><img src="docs/screenshots/installer-wizard.png" alt="Pantalla final del asistente de instalación" width="620"></a>
</details>

---

<a id="como-usar-y-atajos"></a>
## Empieza en tres pasos y atajos clave

1. **Instala:** Haz clic en **Descargar MSI 1.2.3** arriba y completa el asistente (o extrae el ZIP portátil).
2. **Captura o Extrae Texto:** Presiona **`PrintScreen`** (`Fn+Print` en portátiles) o **`Ctrl+Shift+O`** para copiar cualquier texto en pantalla mediante OCR WinRT offline.
3. **Entrega:** Anota (`A`, `R`, `B`, `S`), mantén **`Ctrl`** al soltar para copiar en 1 paso, presiona **`Enter`** para copiar o arrastra miniaturas directamente a Teams, Slack o correo.

---

<a id="instalacion-y-actualizaciones"></a>
<a id="despliegue-intune-admx"></a>
## 06 · Despliegue corporativo — Microsoft Intune y 50 directivas ADMX

```powershell
# Instalación silenciosa MSI con AtlasGuardian y Marca Corporativa (Intune LOB / Win32 / SCCM)
msiexec /i Atlas-ScreenShot-1.2.3-x64.msi /qn /norestart AUTOSTART=1 REPLACEPRINTSCREEN=1 FORCEPRINTSCREEN=1 INTERCEPTWINSHIFTS=1 ALWAYSSHOWTRAY=1 PROTECTIONPROFILE=2 DEFAULTLANG=es-ES THEME=Dark ACCENT=4F6BF6 WORKFLOW=Annotate COMPANYNAME="Contoso Enterprise" SUPPORTLABEL="Soporte TI" SUPPORTURL="https://soporte.contoso.com" ENABLEAUTOUPDATE=1 AUTOUPDATEMODE=AutoInstall PREVENTEXIT=1 ENABLEWATCHDOG=1 PROTECTDACL=1

# Actualización silenciosa SHA-256 y diagnóstico JSON (Proactive Remediations)
AtlasScreenShot.exe --update --silent
AtlasScreenShot.exe --status
```

| Artefacto (Descarga Directa) | Propósito |
| --- | --- |
| **[`Atlas-ScreenShot-1.2.3-x64.msi`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-x64.msi)** (~64 MB) | Instalador x64 autosuficiente completo (`.NET 8 + AtlasGuardian.exe + SkiaSharp + ZXing + 50 ADMX/ADML`), compatible con WDAC/AppLocker |
| **[`Atlas-ScreenShot-1.2.3-admx-policies.zip`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-admx-policies.zip)** | Paquete con las **50 directivas ADMX/ADML (`v1.2.3`)** (`en-US`, `pt-BR`, `es-ES`) + scripts Intune y guías de despliegue |
| **[`Atlas-ScreenShot-1.2.3-portable-x64.zip`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-portable-x64.zip)** (~76 MB) | Paquete portátil self-contained (`AtlasScreenShot.exe` + `AtlasGuardian.exe`) con autoinstalador (`--install`) |
| **[`SHA256SUMS.txt`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/SHA256SUMS.txt)** | Manifiesto criptográfico SHA-256 + atestación de procedencia GitHub (`gh attestation verify`) |

**Centro de Documentación:** [Wiki y Manual Oficial](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Inicio-ES) · [Descargar Paquete ADMX (ZIP)](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-admx-policies.zip) · [Guía Microsoft Intune](docs/INTUNE-DEPLOYMENT.md) · [Catálogo de 50 Directivas ADMX](docs/GROUP-POLICY-ADMX.md) · [Changelog](CHANGELOG.md) · [Seguridad](SECURITY.md) · [Firma de Código](CODE_SIGNING_POLICY.md)

---

## Licencia y Seguridad

Distribuido bajo licencia [MIT](LICENSE). Código fuente abierto y auditable, OCR y QR 100% offline, cero telemetría, verificación criptográfica `SHA256SUMS.txt` y atestación de procedencia GitHub.
