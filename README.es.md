![Atlas ScreenShot — Suite moderna de captura de pantalla, anotación Studio, OCR y códigos QR para Windows](docs/assets/atlas-screenshot-cover.svg)

<p align="center">
  <a href="README.md">🇺🇸 English</a> · <a href="README.pt-BR.md">🇧🇷 Português (Brasil)</a> · <strong>🇪🇸 Español</strong>
</p>

<p align="center">
  <b>Captura de precisión. Acabado de estudio. Cero dependencias externas.</b><br>
  Suite 100% autosuficiente (<code>.NET 8 + SkiaSharp + ZXing + WinRT OCR</code>) y open-source de captura de pantalla, anotación y gobernanza empresarial para Windows 10 y Windows 11.
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.1/Atlas-ScreenShot-1.2.1-x64.msi"><img src="docs/assets/download-msi-es.svg" alt="Descargar Atlas ScreenShot 1.2.1 — MSI Windows x64" width="360"></a>
  &nbsp;
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Inicio-ES"><img src="docs/assets/open-wiki-es.svg" alt="Abrir Wiki y Manual de Uso de Atlas ScreenShot" width="340"></a>
</p>

<p align="center">
  <a href="#explora-la-experiencia">Explorar Recursos</a> ·
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Inicio-ES"><b>Wiki y Manual de Uso</b></a> ·
  <a href="#como-usar-y-atajos">Atajos</a> ·
  <a href="#instalacion-y-actualizaciones">Instalación Silenciosa y Updates</a> ·
  <a href="#despliegue-intune-admx">Microsoft Intune y 28 ADMX</a> ·
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/tag/v1.2.1">Notas de la Versión (v1.2.1)</a>
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/actions/workflows/build.yml"><img src="https://img.shields.io/github/actions/workflow/status/sesantanajr/Atlas-ScreenShot/build.yml?branch=main&style=flat-square&label=Windows%20CI" alt="Windows CI"></a>
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest"><img src="https://img.shields.io/github/v/release/sesantanajr/Atlas-ScreenShot?style=flat-square&color=4F6BF6&label=Versi%C3%B3n" alt="Última versión"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/Licencia-MIT-10B981?style=flat-square" alt="Licencia MIT"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-0EA5E9?style=flat-square" alt="Windows 10 y 11">
  <img src="https://img.shields.io/badge/.NET%208-Autosuficiente-6366F1?style=flat-square" alt=".NET 8 Autosuficiente">
  <img src="https://img.shields.io/badge/Intune-MSI%20%2B%2028%20ADMX-D99B26?style=flat-square" alt="Microsoft Intune MSI + 28 ADMX">
</p>

<p align="center">
  <img src="docs/assets/metrics-es.svg" alt="Capacidades Clave de Atlas ScreenShot v1.2.1" width="100%">
</p>

---

## Diseñado para velocidad diaria y control empresarial

**Atlas ScreenShot** reemplaza el flujo predeterminado de `PrintScreen` en Windows por un entorno visual moderno e instantáneo. Presiona una tecla para congelar una o varias pantallas (incluso con DPI mixto) en resolución física 1:1, añade anotaciones vectoriales nítidas, difumina datos sensibles con **SkiaSharp** nativo, extrae texto o códigos QR 100% offline y enmarca capturas listas para documentación en segundos.

| Motor Nativo Independiente | Captura y Edición Studio | Gobernanza Corporativa (Intune &amp; GPO) |
| --- | --- | --- |
| Incluye **`.NET 8.0 x64`**, **`SkiaSharp`** y **`ZXing.Net`** dentro de un MSI de ~62 MB. Sin descargas extra, sin `powershell.exe`, sin telemetría. | **HUD Mica-Glass** con **41 iconos SVG**, **Lupa Óptica Circular (`132×132`)**, temporizador en vivo `0s/3s/5s`, guías de alineación, arrastre con Espacio, **6 fondos Studio**, Regla (`px`), pasos `1·2·3`, Pegar y Editar (`Ctrl+V`) y exportación `WebP/PNG/JPEG/BMP`. | MSI interactivo y silencioso (`/qn`) compatible con WDAC/AppLocker, **28 directivas ADMX/ADML** (`en-US`, `pt-BR`, `es-ES`), protección anti-cierre + Watchdog Guardian, actualizaciones GitHub SHA-256 y Proactive Remediations. |

---

<a id="explora-la-experiencia"></a>
## Explora la experiencia

Todas las capturas siguientes se generan automáticamente desde el ejecutable compilado `v1.2.1` en CI. Haz clic en cualquier imagen para verla a tamaño completo.

### 01 · Captura de precisión y HUD Mica-Glass en múltiples monitores

Presiona **`PrintScreen`** para congelar todo el escritorio virtual en resolución física 1:1 (`EnumDisplayMonitors` + `SetWindowPos`, sin distorsión incluso combinando portátil al 150% con monitor externo al 100%). Cambia entre **Área**, **Círculo**, **Lazo**, **Ventana**, **Pantalla** y **Todas**, ajusta el retraso (`0s / 3s / 5s`) desde el propio HUD, mantén **`Espacio`** para mover el recuadro mientras arrastras o presiona **`C`** para copiar el `#HEX` ampliado en la **Lupa Óptica Circular (`132×132`)**.

<a href="docs/screenshots/capture-hud.png"><img src="docs/screenshots/capture-hud.png" alt="HUD Mica-Glass, guías de alineación y Lupa Óptica Circular 132x132" width="100%"></a>

---

### 02 · Anota, difumina datos sensibles, mide en píxeles y lee OCR / QR

Al soltar el ratón aparece la **Barra Flotante Studio** anclada dentro del monitor activo. Resalta zonas clave con **Atenuar / Foco**, oculta contraseñas o claves API con **Desenfoque Gaussiano real (SkiaSharp)** o **Mosaico**, mide distancias exactas con la **Regla Arquitectónica (`px`)**, añade **pasos secuenciales `1 · 2 · 3`** iniciando desde cualquier número (`3 · 4 · 5...`), extrae texto en **`< 60 ms`** con OCR WinRT offline o decodifica códigos QR con **`ZXing.Net`**.

<a href="docs/screenshots/capture-editor.png"><img src="docs/screenshots/capture-editor.png" alt="Barra Flotante Studio con Desenfoque SkiaSharp, Regla 426px, Atenuar, Flechas y Pasos 3-4-5" width="100%"></a>

---

### 03 · Diseñado para temas Oscuro Obsidian-Graphite y Claro Alabaster

Panel Fluent sin bordes con **41 iconos vectoriales SVG**, píldoras rápidas de retraso (`0s / 3s / 5s / 10s`), selector de número inicial (`- [ 1 ] +`), **Pegar y Editar (`Ctrl+V`)** para abrir imágenes del portapapeles directamente en el Editor Studio, **Cuentagotas circular `140×140`** y cambio instantáneo entre **English**, **Português** y **Español**.

<table>
  <tr>
    <td width="50%"><b>Tema Oscuro Obsidian-Graphite</b><br><a href="docs/screenshots/dashboard-dark.png"><img src="docs/screenshots/dashboard-dark.png" alt="Panel principal en tema oscuro" width="100%"></a></td>
    <td width="50%"><b>Tema Claro Alabaster</b><br><a href="docs/screenshots/dashboard-light.png"><img src="docs/screenshots/dashboard-light.png" alt="Panel principal en tema claro" width="100%"></a></td>
  </tr>
</table>

---

### 04 · Atajos globales, reemplazo de PrintScreen y reglas de guardado

Intercepta **`PrintScreen`** a bajo nivel (`WH_KEYBOARD_LL`) antes que Recortes de Windows, personaliza los **9 atajos globales**, ajusta temporizadores de `0` a `30s`, activa copiado/guardado automático con variables (`%OneDriveCommercial%`, `%USERPROFILE%`) y exporta en **`PNG`**, **`WebP`**, **`JPEG`** o **`BMP`**.

<table>
  <tr>
    <td width="50%"><b>Atajos Globales y PrintScreen</b><br><a href="docs/screenshots/settings-hotkeys.png"><img src="docs/screenshots/settings-hotkeys.png" alt="Configuración de atajos globales" width="100%"></a></td>
    <td width="50%"><b>Modo Predeterminado, Retraso y Formato</b><br><a href="docs/screenshots/settings-capture.png"><img src="docs/screenshots/settings-capture.png" alt="Configuración de captura y guardado" width="100%"></a></td>
  </tr>
</table>

---

### 05 · Asistente guiado y actualizaciones criptográficas SHA-256

Instala con el asistente visual MSI (barra de progreso, *Iniciar con Windows*, *Acceso directo* y *Abrir ahora*) o silenciosamente con `/qn`. Las actualizaciones desde GitHub validan **`SHA256SUMS.txt`**, gestionan el UAC de Windows sin bucles de reinicio y coordinan la ventana de mantenimiento con el Watchdog.

<table>
  <tr>
    <td width="50%"><b>Asistente de Instalación (Progreso y Finalizar)</b><br><a href="docs/screenshots/installer-wizard.png"><img src="docs/screenshots/installer-wizard.png" alt="Pantalla final del asistente de instalación" width="100%"></a></td>
    <td width="50%"><b>Actualizaciones Automáticas desde GitHub</b><br><a href="docs/screenshots/updates-intune.png"><img src="docs/screenshots/updates-intune.png" alt="Actualizaciones automáticas desde GitHub" width="100%"></a></td>
  </tr>
</table>

---

### 06 · Editor Studio, Fijar en Pantalla y Marcos de Presentación

Haz clic en **Studio** desde la barra de anotaciones — o presiona **`Ctrl+V`** en el panel principal — para pulir cualquier captura:
- **6 Fondos Degradados:** `Obsidian`, `Aurora`, `Oceanic`, `Emerald`, `Sunset` y `Slate` (más `Ninguno`)
- **Márgenes y Sombras SkiaSharp:** `0`, `24`, `44` o `68 px`, sombra realista suave y barra de ventana estilo estudio opcional
- **Fijar en Pantalla (`Pin`):** mantiene la captura flotando siempre encima (la rueda del ratón ajusta la opacidad)
- **Marca de Agua Corporativa:** compatible con `{user}`, `{machine}`, `{date}` y `{time}`

---

<a id="como-usar-y-atajos"></a>
## Empieza en tres pasos y atajos clave

1. **Instala:** Haz clic en **Descargar MSI 1.2.1** arriba y completa el asistente (o extrae el ZIP portátil).
2. **Captura:** Presiona **`PrintScreen`** en cualquier momento — arrastra, mantén **`Espacio`** para mover el recuadro o presiona **`C`** para copiar el `#HEX`.
3. **Entrega:** Anota, difumina o ejecuta OCR/QR y presiona **`Enter`** para copiar o **`Ctrl+S`** para guardar (`PNG`, `WebP`, `JPEG`, `BMP`).

<details>
<summary><b>Ver tabla completa de atajos (15 atajos)</b></summary>

| Acción | Atajo Predeterminado | Contexto |
| --- | --- | --- |
| Captura principal (modo predeterminado) | `PrintScreen` | Global |
| Capturar área rectangular / circular | `Ctrl+Shift+S` · `Ctrl+Shift+C` | Global |
| Capturar ventana / un monitor / todas las pantallas | `Alt+PrintScreen` · `Ctrl+Alt+PrintScreen` · `Ctrl+PrintScreen` | Global |
| Capturar con retraso / Cuentagotas / Abrir panel | `Ctrl+Shift+D` · `Ctrl+Shift+P` · `Ctrl+Shift+A` | Global |
| Pegar imagen del portapapeles en Editor Studio | `Ctrl+V` | Panel Principal |
| Mover la selección mientras arrastras | Mantener `Espacio` | HUD de Captura |
| Bloquear proporción 1:1 / Copiar `#HEX` / Nueva área | `Shift` · `C` · `Ctrl+R` | HUD / Anotación |
| Copiar / Guardar / Deshacer / Rehacer / Cancelar | `Enter` · `Ctrl+S` · `Ctrl+Z` · `Ctrl+Y` · `Esc` | Barra Flotante |

</details>

---

<a id="instalacion-y-actualizaciones"></a>
<a id="despliegue-intune-admx"></a>
## 07 · Despliegue corporativo — Microsoft Intune y 28 directivas ADMX

```mermaid
flowchart LR
  A["Directiva HKLM<br/>(Intune Dispositivo / GPO)"] --> B["Directiva HKCU<br/>(Intune Usuario / GPO)"]
  B --> C["Valores MSI de Equipo<br/>(HKLM\Software\AtlasScreenShot\Defaults)"]
  C --> D["Configuración Local<br/>(%AppData%\AtlasScreenShot\settings.json)"]
  D --> E["Configuración Efectiva<br/>(Enforced o SeedDefaults)"]
```

```powershell
# Instalación silenciosa MSI (Intune LOB / Win32 / SCCM)
msiexec /i Atlas-ScreenShot-1.2.1-x64.msi /qn /norestart AUTOSTART=1 REPLACEPRINTSCREEN=1 DEFAULTLANG=es-ES THEME=Dark ACCENT=4F6BF6 CAPTUREMODE=Region DELAYSECONDS=0 ENABLEAUTOUPDATE=1 AUTOUPDATEMODE=AutoInstall PREVENTEXIT=1 ENABLEWATCHDOG=1

# Actualización silenciosa SHA-256 y diagnóstico JSON (Proactive Remediations)
AtlasScreenShot.exe --update --silent
AtlasScreenShot.exe --status
```

**Centro de Documentación:** [Wiki y Manual Oficial](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Inicio-ES) · [Guía Microsoft Intune](docs/INTUNE-DEPLOYMENT.md) · [Catálogo de 28 Directivas ADMX](docs/GROUP-POLICY-ADMX.md) · [Changelog](CHANGELOG.md) · [Seguridad](SECURITY.md) · [Firma de Código](CODE_SIGNING_POLICY.md)

---

## Licencia y Seguridad

Distribuido bajo licencia [MIT](LICENSE). Código fuente abierto y auditable, OCR y QR 100% offline, cero telemetría, verificación criptográfica `SHA256SUMS.txt` y atestación de procedencia GitHub.
