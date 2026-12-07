<p align="center">
  <a href="Home">🇺🇸 English</a> · <a href="Inicio-PT">🇧🇷 Português (Brasil)</a> · <strong>🇪🇸 Español</strong>
</p>

<p align="center">
  <img src="https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/assets/wiki-hero-es.svg" alt="Wiki Oficial de Atlas ScreenShot" width="100%">
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-x64.msi"><img src="https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/assets/download-msi-es.svg" alt="Descargar Atlas ScreenShot 1.2.3 MSI" width="320"></a>
  &nbsp;
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-admx-policies.zip"><img src="https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/assets/download-admx-es.svg" alt="Descargar 50 Directivas ADMX/ADML 1.2.3" width="312"></a>
</p>

<p align="center">
  <img src="https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/assets/metrics-es.svg" alt="Capacidades Clave de Atlas ScreenShot" width="100%">
</p>

> [!TIP]
> **¿Primera vez con Atlas ScreenShot?** Comienza por el **[Capítulo 1 — Instalación y Primeros Pasos](Instalacion-y-Primeros-Pasos)** o presiona **`PrintScreen`** nada más instalar para probar el nuevo **HUD Mica-Glass** y la **Lupa Óptica Circular (`132×132`)**.

---

## Manual Completo de Uso y Administración

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>1. <a href="Instalacion-y-Primeros-Pasos">Instalación y Primeros Pasos</a></h3>
      Asistente gráfico MSI, edición portátil autosuficiente, comandos silenciosos, inicio con Windows y manejo de la bandeja del sistema.
    </td>
    <td width="50%" valign="top">
      <h3>2. <a href="Modos-de-Captura-y-HUD">Modos de Captura y HUD Mica-Glass</a></h3>
      Reemplazo de <code>PrintScreen</code>, los 6 modos de captura, Lupa Óptica Circular, retraso en vivo <code>0s/3s/5s</code>, guías de alineación, arrastre con Espacio y precisión multimonitor.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>3. <a href="Anotaciones-Editor-Studio-OCR-y-QR">Anotaciones, Editor Studio, OCR y QR</a></h3>
      Atenuar/Foco, Desenfoque Gaussiano SkiaSharp y Mosaico, Regla (<code>px</code>), pasos <code>1·2·3</code> con inicio configurable, OCR WinRT offline, lector QR, Fijar en Pantalla, <code>Ctrl+V</code> Pegar y Editar y 6 fondos Studio.
    </td>
    <td width="50%" valign="top">
      <h3>4. <a href="Atajos-Configuracion-y-Actualizaciones">Atajos, Configuración y Actualizaciones</a></h3>
      Motor híbrido <code>Win32 RegisterHotKey + Hilo STA Hook</code> (Escritorio, Portátil <code>Fn+Print</code> / <code>Win+Shift+S</code> y ventanas Admin), 12 atajos globales, Estudio de Personalización, bandeja permanente y updates HTTPS SHA-256.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>5. <a href="Despliegue-Corporativo-Intune-y-ADMX">Despliegue Corporativo (Intune y 50 ADMX)</a></h3>
      Despliegue Intune LOB MSI y Win32, <b>50 directivas ADMX/ADML en vivo</b>, perfiles <code>Pol_ProtectionProfile</code> con <code>AtlasGuardian.exe</code> desacoplado, Modo Kiosco (<code>EnforcedLockedUi</code>) y DLP (<code>DisableSaveToDisk</code>).
    </td>
    <td width="50%" valign="top">
      <h3>6. <a href="Solucion-de-Problemas-y-FAQ">Solución de Problemas y FAQ</a></h3>
      Conflictos de <code>PrintScreen</code> (Recortes / OneDrive), UAC en actualizaciones, DPI mixto, paquetes OCR y registros de diagnóstico.
    </td>
  </tr>
</table>

---

## Flujo Completo de Captura

```mermaid
flowchart LR
  A["Presiona PrintScreen<br/>(o Bandeja / Atajo)"] --> B["HUD Mica-Glass<br/>6 Modos • Retraso • Lupa 132px"]
  B --> C["Selecciona el Área<br/>Espacio Mueve • Shift 1:1"]
  C --> D["Barra Flotante Studio<br/>Blur • Foco • Regla • 1·2·3 • OCR • QR"]
  D --> E["Entrega<br/>Enter Copia • Ctrl+S Guarda • Pin • Studio"]
```

---

## Otros Idiomas

- **🇺🇸 English:** [Wiki Home (English)](Home) — complete 6-chapter English manual.
- **🇧🇷 Português (Brasil):** [Início (Português)](Inicio-PT) — manual completo com 6 capítulos em português.
