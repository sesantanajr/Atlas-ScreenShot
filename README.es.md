![Atlas ScreenShot — Suite moderna de captura de pantalla, anotación Studio, OCR y códigos QR para Windows](docs/assets/atlas-screenshot-cover.svg)

<p align="center">
  <a href="README.md">🇺🇸 English</a> · <a href="README.pt-BR.md">🇧🇷 Português (Brasil)</a> · <strong>🇪🇸 Español</strong>
</p>

<p align="center">
  <b>Velocidad minimalista. Acabado de estudio. Pensado para Escritorio, Portátil y Empresas.</b><br>
  Suite 100% autosuficiente (<code>.NET 8 + SkiaSharp + ZXing + WinRT OCR</code>) y open-source de captura de pantalla, anotación y personalización corporativa para Windows 10 y Windows 11.
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.2/Atlas-ScreenShot-1.2.2-x64.msi"><img src="docs/assets/download-msi-es.svg" alt="Descargar Atlas ScreenShot 1.2.2 — MSI Windows x64" width="360"></a>
  &nbsp;
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Inicio-ES"><img src="docs/assets/open-wiki-es.svg" alt="Abrir Wiki y Manual de Uso de Atlas ScreenShot" width="340"></a>
</p>

<p align="center">
  <a href="#explora-la-experiencia">Explorar Recursos</a> ·
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Inicio-ES"><b>Wiki y Manual de Uso</b></a> ·
  <a href="#como-usar-y-atajos">Atajos</a> ·
  <a href="#instalacion-y-actualizaciones">Instalación Silenciosa y Updates</a> ·
  <a href="#despliegue-intune-admx">Microsoft Intune y 36 ADMX</a> ·
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/tag/v1.2.2">Notas de la Versión (v1.2.2)</a>
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/actions/workflows/build.yml"><img src="https://img.shields.io/github/actions/workflow/status/sesantanajr/Atlas-ScreenShot/build.yml?branch=main&style=flat-square&label=Windows%20CI" alt="Windows CI"></a>
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest"><img src="https://img.shields.io/github/v/release/sesantanajr/Atlas-ScreenShot?style=flat-square&color=4F6BF6&label=Versi%C3%B3n" alt="Última versión"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/Licencia-MIT-10B981?style=flat-square" alt="Licencia MIT"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-0EA5E9?style=flat-square" alt="Windows 10 y 11">
  <img src="https://img.shields.io/badge/.NET%208-Autosuficiente-6366F1?style=flat-square" alt=".NET 8 Autosuficiente">
  <img src="https://img.shields.io/badge/Intune-MSI%20%2B%2036%20ADMX-D99B26?style=flat-square" alt="Microsoft Intune MSI + 36 ADMX">
</p>

<p align="center">
  <img src="docs/assets/metrics-es.svg" alt="Capacidades Clave de Atlas ScreenShot v1.2.2" width="100%">
</p>

---

## Diseñado para velocidad diaria, portátiles y personalización corporativa

**Atlas ScreenShot v1.2.2** estrena un **Hub de Comandos Minimalista (`960×620`)** junto a un **Motor Híbrido `Win32 RegisterHotKey` + `WH_KEYBOARD_LL`**. Presiona `PrintScreen` (o `Fn+Print` / `Ctrl+Fn+Print` en portátiles, incluso sobre ventanas de Administrador como `gpedit.msc` o `regedit`), extrae texto directo de la pantalla (`Ctrl+Shift+O`), arrastra miniaturas a Teams, Slack o correo, pule capturas en **Atlas Studio sin bordes** o personaliza la marca, logotipo y enlace **Soporte TI** de tu empresa mediante **36 directivas ADMX/ADML con recarga en vivo**.

| PrintScreen Híbrido y Portátiles | Hub Minimalista y Atlas Studio | Personalización Corporativa (36 ADMX) |
| --- | --- | --- |
| **Doble capa `Win32 RegisterHotKey` + `WH_KEYBOARD_LL`** funciona sobre ventanas elevadas (UIPI), maneja `WM_KEYUP` / `VK_PRINT` / `SysRq` en portátiles (`Fn+Print`), difunde `WM_SETTINGCHANGE` y se recupera tras suspensión. | Hub compacto `960×620`, **Flujos Post-Captura en 1 clic** (*Anotar / Copiar / Guardar / Studio*), **OCR Directo (`Ctrl+Shift+O`)**, **Arrastrar y Soltar**, HUD Mica-Glass, Lupa `132×132`, **6 Fondos Studio** y `WebP/PNG/JPEG/BMP`. | MSI `.NET 8 + SkiaSharp` autosuficiente (~62 MB), **36 directivas ADMX/ADML en vivo** (`en-US`, `pt-BR`, `es-ES`), **Marca Corporativa** (`CompanyName`, logo, botón Soporte TI, token `{company}`), Watchdog y updates SHA-256. |

---

<a id="explora-la-experiencia"></a>
## Explora la experiencia

Todas las capturas siguientes se generan automáticamente desde el ejecutable compilado `v1.2.2` en CI. Haz clic en cualquier imagen para verla a tamaño completo.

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
<summary><b>Ver Asistente de Instalación Interactivo (v1.2.2)</b></summary>
<br>
<a href="docs/screenshots/installer-wizard.png"><img src="docs/screenshots/installer-wizard.png" alt="Pantalla final del asistente de instalación" width="620"></a>
</details>

---

<a id="como-usar-y-atajos"></a>
## Empieza en tres pasos y atajos clave

1. **Instala:** Haz clic en **Descargar MSI 1.2.2** arriba y completa el asistente (o extrae el ZIP portátil).
2. **Captura o Extrae Texto:** Presiona **`PrintScreen`** (`Fn+Print` en portátiles) o **`Ctrl+Shift+O`** para copiar cualquier texto en pantalla mediante OCR WinRT offline.
3. **Entrega:** Anota (`A`, `R`, `B`, `S`), mantén **`Ctrl`** al soltar para copiar en 1 paso, presiona **`Enter`** para copiar o arrastra miniaturas directamente a Teams, Slack o correo.

---

<a id="instalacion-y-actualizaciones"></a>
<a id="despliegue-intune-admx"></a>
## 06 · Despliegue corporativo — Microsoft Intune y 36 directivas ADMX

```powershell
# Instalación silenciosa MSI con Marca Corporativa opcional (Intune LOB / Win32 / SCCM)
msiexec /i Atlas-ScreenShot-1.2.2-x64.msi /qn /norestart AUTOSTART=1 REPLACEPRINTSCREEN=1 DEFAULTLANG=es-ES THEME=Dark ACCENT=4F6BF6 WORKFLOW=Annotate COMPANYNAME="Contoso Enterprise" SUPPORTLABEL="Soporte TI" SUPPORTURL="https://soporte.contoso.com" ENABLEAUTOUPDATE=1 AUTOUPDATEMODE=AutoInstall PREVENTEXIT=1 ENABLEWATCHDOG=1

# Actualización silenciosa SHA-256 y diagnóstico JSON (Proactive Remediations)
AtlasScreenShot.exe --update --silent
AtlasScreenShot.exe --status
```

**Centro de Documentación:** [Wiki y Manual Oficial](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Inicio-ES) · [Guía Microsoft Intune](docs/INTUNE-DEPLOYMENT.md) · [Catálogo de 36 Directivas ADMX](docs/GROUP-POLICY-ADMX.md) · [Changelog](CHANGELOG.md) · [Seguridad](SECURITY.md) · [Firma de Código](CODE_SIGNING_POLICY.md)

---

## Licencia y Seguridad

Distribuido bajo licencia [MIT](LICENSE). Código fuente abierto y auditable, OCR y QR 100% offline, cero telemetría, verificación criptográfica `SHA256SUMS.txt` y atestación de procedencia GitHub.
