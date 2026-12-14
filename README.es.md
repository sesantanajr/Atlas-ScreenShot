![Atlas ScreenShot: captura, anota y comparte en Windows](docs/assets/atlas-screenshot-cover.svg)

<p align="center">
  <a href="README.md">🇺🇸 English</a> · <a href="README.pt-BR.md">🇧🇷 Português (Brasil)</a> · <strong>🇪🇸 Español</strong>
</p>

<p align="center">
  <b>Captura y anotación de pantalla gratuita y de código abierto para Windows 10 y 11.</b><br>
  Captura un área, una ventana o una pantalla, anota, copia texto con OCR sin conexión y comparte. También se instala, se actualiza y se administra en silencio en una empresa, con Intune y 49 directivas ADMX.
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.7/Atlas-ScreenShot-1.2.7-x64.msi"><img src="docs/assets/download-msi-es.svg" alt="Descargar Atlas ScreenShot 1.2.7, MSI para Windows x64" width="272"></a>
  &nbsp;
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.7/Atlas-ScreenShot-1.2.7-admx-policies.zip"><img src="docs/assets/download-admx-es.svg" alt="Descargar las directivas ADMX 1.2.7, 49 directivas para Intune y GPO" width="265"></a>
  &nbsp;
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/wiki"><img src="docs/assets/open-wiki-es.svg" alt="Abrir la wiki de Atlas ScreenShot" width="258"></a>
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/actions/workflows/build.yml"><img src="https://img.shields.io/github/actions/workflow/status/sesantanajr/Atlas-ScreenShot/build.yml?branch=main&style=flat-square&label=Windows%20CI" alt="CI de Windows"></a>
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest"><img src="https://img.shields.io/github/v/release/sesantanajr/Atlas-ScreenShot?style=flat-square&color=4F6BF6&label=Versi%C3%B3n" alt="Última versión"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/Licencia-MIT-10B981?style=flat-square" alt="Licencia MIT"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-0EA5E9?style=flat-square" alt="Windows 10 y 11, x64">
  <img src="https://img.shields.io/badge/.NET%208-autocontenido-6366F1?style=flat-square" alt=".NET 8 autocontenido">
  <img src="https://img.shields.io/badge/Intune-MSI%20%2B%2049%20ADMX-D99B26?style=flat-square" alt="Intune: MSI y 49 directivas ADMX">
</p>

<p align="center">
  <a href="#instalación">Instalación</a> ·
  <a href="#actualizaciones">Actualizaciones</a> ·
  <a href="#corporativo">Corporativo</a> ·
  <a href="#atajos">Atajos</a> ·
  <a href="#línea-de-comandos">Línea de comandos</a> ·
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/wiki"><b>Wiki</b></a> ·
  <a href="CHANGELOG.md">Notas de la versión</a>
</p>

<p align="center">
  <a href="docs/screenshots/dashboard-dark.png"><img src="docs/screenshots/dashboard-dark.png" alt="Ventana principal de Atlas ScreenShot, tema oscuro" width="82%"></a>
</p>

<details>
<summary><b>Más imágenes</b></summary>
<br>

<table>
  <tr>
    <td width="50%"><b>HUD de captura con lupa</b><br><a href="docs/screenshots/capture-hud.png"><img src="docs/screenshots/capture-hud.png" alt="HUD de captura con la barra de modos y la lupa" width="100%"></a></td>
    <td width="50%"><b>Barra de anotaciones</b><br><a href="docs/screenshots/capture-editor.png"><img src="docs/screenshots/capture-editor.png" alt="Barra de anotaciones sobre un área capturada" width="100%"></a></td>
  </tr>
  <tr>
    <td width="50%"><b>Editor Studio</b><br><a href="docs/screenshots/studio-editor.png"><img src="docs/screenshots/studio-editor.png" alt="Editor Studio con fondo en degradado" width="100%"></a></td>
    <td width="50%"><b>Tema claro</b><br><a href="docs/screenshots/dashboard-light.png"><img src="docs/screenshots/dashboard-light.png" alt="Ventana principal, tema claro" width="100%"></a></td>
  </tr>
  <tr>
    <td width="50%"><b>Atajos</b><br><a href="docs/screenshots/settings-hotkeys.png"><img src="docs/screenshots/settings-hotkeys.png" alt="Pestaña Atajos" width="100%"></a></td>
    <td width="50%"><b>Ajustes</b><br><a href="docs/screenshots/settings-capture.png"><img src="docs/screenshots/settings-capture.png" alt="Ajustes de Captura y Estilo" width="100%"></a></td>
  </tr>
  <tr>
    <td width="50%"><b>Actualizaciones, directivas y diagnóstico</b><br><a href="docs/screenshots/updates-intune.png"><img src="docs/screenshots/updates-intune.png" alt="Pestaña Sistema con actualizaciones automáticas y directivas activas" width="100%"></a></td>
    <td width="50%"><b>Identidad de la empresa</b><br><a href="docs/screenshots/corporate-branding.png"><img src="docs/screenshots/corporate-branding.png" alt="Nombre de la empresa, logotipo y enlace de soporte definidos por directiva" width="100%"></a></td>
  </tr>
</table>

<sub>Las imágenes se tomaron con la versión 1.2.6 y la interfaz en portugués. El diseño es el mismo en la 1.2.7.</sub>

</details>

## Qué hace

- **Seis modos de captura:** rectángulo, círculo, lazo libre, ventana, un monitor o todos los monitores. Pulsa `PrintScreen` y arrastra. Los equipos con varios monitores y DPI distintos funcionan al tamaño real de los píxeles.
- **HUD de precisión:** lupa, 8 tiradores de tamaño, `Espacio` para mover la selección, `Shift` para 1:1, `C` para copiar el color `#HEX` bajo el cursor y repetir la última área con una tecla.
- **Anota al instante:** flecha, rectángulo, elipse, línea, lápiz, resaltador, texto, pasos numerados, regla, foco, desenfoque y pixelado. Herramientas de una sola tecla.
- **Editor Studio:** fondos en degradado, margen, barra de ventana, marca de agua y exportación a PNG, WebP, JPEG o BMP.
- **OCR y QR sin conexión:** copia el texto de cualquier captura o directamente de la pantalla, y lee códigos QR y de barras. Nada sale de tu PC.
- **Además:** fijar una captura sobre las demás ventanas, selector de color, captura con retraso, pegar una imagen del portapapeles para editarla, arrastrar capturas recientes al chat o al correo.
- **Privado por diseño:** sin telemetría, sin cuenta, sin nube. El único tráfico de red es la búsqueda de actualizaciones en GitHub.
- **En tu idioma y a tu manera:** español, inglés y portugués, temas oscuro y claro, color de énfasis, vive en la bandeja del sistema.

## Instalación

Windows 10 (versión 1809) o Windows 11, de 64 bits. Elige una opción:

| Opción | Permisos de administrador | Actualizaciones | Descargar |
| --- | --- | --- | --- |
| **MSI** (recomendado) | Una vez, para instalar | Silenciosas, en segundo plano, sin UAC | [`Atlas-ScreenShot-1.2.7-x64.msi`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.7/Atlas-ScreenShot-1.2.7-x64.msi) |
| **ZIP portable** | Ninguno | La aplicación cambia sus propios archivos, en silencio | [`Atlas-ScreenShot-1.2.7-portable-x64.zip`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.7/Atlas-ScreenShot-1.2.7-portable-x64.zip) |
| **Directivas ADMX y scripts de Intune** | Para administradores | | [`Atlas-ScreenShot-1.2.7-admx-policies.zip`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.7/Atlas-ScreenShot-1.2.7-admx-policies.zip) |

**MSI:** abre el archivo y sigue el asistente (el asistente del MSI está siempre en portugués; la aplicación usa el idioma que elijas). Se instala en `C:\Program Files\Atlas ScreenShot`, arranca con Windows y toma la tecla `PrintScreen`. Para actualizar, ejecuta el MSI de nuevo.

**Instalación silenciosa** (scripts, Intune, otras herramientas). Ejecútala como administrador o SYSTEM:

```text
msiexec /i Atlas-ScreenShot-1.2.7-x64.msi /qn /norestart /l*v "%TEMP%\atlas-install.log"
```

Agrega opciones después, por ejemplo `THEME=Dark DEFAULTLANG=es-ES COMPANYNAME="Contoso" PROTECTIONPROFILE=2`. Después, la aplicación se inicia oculta en la bandeja para los usuarios con sesión iniciada en aproximadamente un minuto. Desinstalación silenciosa: `msiexec /x Atlas-ScreenShot-1.2.7-x64.msi /qn /norestart`. Todas las opciones: [Actualizaciones e instalación silenciosa](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Actualizaciones-e-Instalacion-Silenciosa#propiedades-públicas).

**Portable:** descomprime en cualquier carpeta y ejecuta `AtlasScreenShot.exe`. La configuración se guarda en `%APPDATA%\AtlasScreenShot`. Para crear un acceso directo en el menú Inicio y una entrada en Configuración › Aplicaciones solo para el usuario actual, ejecuta `AtlasScreenShot.exe --install`.

**Comprueba la descarga.** Compara el hash del archivo con la línea correspondiente de [`SHA256SUMS.txt`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.7/SHA256SUMS.txt):

```powershell
Get-FileHash .\Atlas-ScreenShot-1.2.7-x64.msi -Algorithm SHA256
```

La procedencia de la compilación se puede verificar con `gh attestation verify <archivo> -R sesantanajr/Atlas-ScreenShot`.

## Actualizaciones

Atlas consulta las versiones de GitHub e instala solo versiones **estables**. Cada archivo se comprueba con `SHA256SUMS.txt` antes de ejecutarse. No hay canal de actualización ni telemetría.

- **Las instalaciones MSI se actualizan en silencio (novedad de la 1.2.7).** Cuando encuentra una versión nueva y no hay ninguna ventana de Atlas abierta, la aplicación inicia una tarea programada que se ejecuta como SYSTEM (`AtlasScreenShot-Updater`). Sin UAC, sin ventana del instalador, sin notificación. El instalador cierra la aplicación, instala con `msiexec /qn` y la aplicación vuelve a la bandeja en aproximadamente un minuto. Se conservan las opciones de tu instalación.
- **Las copias portables** cambian sus propios archivos en el lugar, también en silencio.
- **El primer salto a la 1.2.7** lo hace la versión anterior. Desde la 1.2.6 o anteriores puede que veas el UAC y la ventana del instalador una vez. Toda actualización posterior a la 1.2.7 es silenciosa.
- **Contrólalo** en la aplicación (pestaña Sistema) o con directivas: `EnableAutoUpdate`, `AutoUpdateMode` (`AutoInstall`, `NotifyOnly`, `ManualOnly`, `Disabled`), `UpdateCheckIntervalHours` y `CustomUpdateUrl` para un espejo interno.

Detalles y solución de problemas: [Actualizaciones e instalación silenciosa](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Actualizaciones-e-Instalacion-Silenciosa).

## Corporativo

- **MSI para Intune o cualquier herramienta de despliegue.** Autocontenido, sin runtime de .NET que instalar, con 25 opciones de valores predeterminados (idioma, tema, perfil de protección, identidad visual y más). Los scripts de instalación, desinstalación, detección, comprobación de estado y corrección están en [`packaging/intune`](packaging/intune).
- **49 directivas ADMX** en español, inglés y portugués, para Intune (Importar ADMX) y la Directiva de grupo. La directiva del dispositivo gana a la del usuario, y los cambios se aplican en 5 segundos, sin reiniciar.
- **Modos de aplicación:** ajustes bloqueados, valores sugeridos o un modo quiosco que oculta los ajustes.
- **Perfiles de protección:** impiden que el usuario cierre la aplicación y, si quieres, la devuelven en menos de un segundo si alguien la finaliza (el Guardian) y bloquean que los usuarios estándar terminen el proceso.
- **Prevención de pérdida de datos:** modo solo portapapeles (sin guardar en disco), marca de agua obligatoria e interruptores para desactivar OCR, lectura de QR y fijar en pantalla.
- **Identidad visual:** nombre de la empresa, logotipo, subtítulo y un enlace de soporte de TI.

Guías: [Corporativo: Intune y ADMX](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Despliegue-Corporativo-Intune-y-ADMX), [referencia de Directiva de grupo](docs/GROUP-POLICY-ADMX.md), [guía de despliegue en Intune](docs/INTUNE-DEPLOYMENT.md), [notas de refuerzo corporativo](docs/ENTERPRISE-HARDENING.md). Estos tres documentos están en inglés.

## Atajos

Todos los atajos son globales y se pueden cambiar en la pestaña **Atajos** (o bloquear por directiva).

| Acción | Predeterminado |
| --- | --- |
| Capturar con el modo predeterminado | `PrintScreen` (portátiles: también `Fn+Print`, `Shift+Print`) |
| Área rectangular | `Ctrl+Shift+S` |
| Área circular | `Ctrl+Shift+C` |
| Lazo libre | `Ctrl+Shift+L` |
| Repetir la última área | `Ctrl+Shift+R` |
| Ventana | `Alt+PrintScreen` |
| Un monitor | `Ctrl+Alt+PrintScreen` |
| Todos los monitores | `Ctrl+PrintScreen` |
| Captura con retraso | `Ctrl+Shift+D` |
| OCR: copiar texto de la pantalla | `Ctrl+Shift+O` |
| Selector de color | `Ctrl+Shift+P` |
| Abrir Atlas ScreenShot | `Ctrl+Shift+A` |

Si `Fn+Print` abre la herramienta de Recortes de Windows, consulta [Problemas y preguntas frecuentes](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Solucion-de-Problemas-y-FAQ#fnprint-abre-la-herramienta-de-recortes-o-no-hace-nada).

## Línea de comandos

| Comando | Qué hace |
| --- | --- |
| `AtlasScreenShot.exe --background` | Se inicia oculto en la bandeja |
| `AtlasScreenShot.exe --capture [Region\|Circular\|Window\|Monitor\|FullScreen\|Freeform]` | Inicia una captura en la aplicación en ejecución |
| `AtlasScreenShot.exe --update [--silent]` | Busca e instala una actualización |
| `AtlasScreenShot.exe --status` | Muestra un informe de estado en JSON |
| `AtlasScreenShot.exe --version` | Muestra la versión |
| `AtlasScreenShot.exe --quit` | Cierra la aplicación en ejecución |
| `AtlasScreenShot.exe --install [--silent]` / `--uninstall` | Instalación y desinstalación por usuario de la copia portable |

## Documentación

La [wiki](https://github.com/sesantanajr/Atlas-ScreenShot/wiki) es el manual de usuario, en español, inglés y portugués.

| Página | Qué contiene |
| --- | --- |
| [Primeros pasos](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Instalacion-y-Primeros-Pasos) | Requisitos, tipos de instalación, primer uso, dónde se guardan los archivos |
| [Modos de captura y HUD](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Modos-de-Captura-y-HUD) | Los seis modos, el HUD y consejos de precisión |
| [Anotaciones, Studio, OCR y QR](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Anotaciones-Editor-Studio-OCR-y-QR) | Herramientas, editor, reconocimiento de texto y QR, fijar en pantalla |
| [Atajos y configuración](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Atajos-Configuracion-y-Actualizaciones) | Todos los atajos y ajustes |
| [Actualizaciones e instalación silenciosa](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Actualizaciones-e-Instalacion-Silenciosa) | Cómo funcionan las actualizaciones, opciones del MSI, instalación y desinstalación silenciosas |
| [Corporativo: Intune y ADMX](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Despliegue-Corporativo-Intune-y-ADMX) | Despliegue, directivas, perfiles de protección |
| [Problemas y preguntas frecuentes](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Solucion-de-Problemas-y-FAQ) | Soluciones a los problemas comunes |

## Compilar desde el código

Necesitas Windows, el SDK de .NET 8 y, para el MSI, WiX 5.

```powershell
dotnet test tests/AtlasScreenShot.Tests -c Release

dotnet publish src/AtlasScreenShot/AtlasScreenShot.csproj -c Release -r win-x64 --self-contained true -o publish/msi
dotnet publish src/AtlasGuardian/AtlasGuardian.csproj -c Release -r win-x64 --self-contained true -o publish/msi

dotnet tool install --global wix --version 5.0.2
wix extension add -g WixToolset.UI.wixext/5.0.2
New-Item -ItemType Directory -Force dist | Out-Null
wix build packaging/msi/AtlasScreenShot.wxs -ext WixToolset.UI.wixext -culture pt-BR -arch x64 -pdbtype none -b "PublishDir=$PWD\publish\msi" -d Version=1.2.7 -o dist\Atlas-ScreenShot-1.2.7-x64.msi
```

`python3 tools/validate_repo.py` comprueba que los tres idiomas siguen sincronizados y que los archivos ADMX, ADML y XAML son válidos. El flujo de publicación en [`.github/workflows/build.yml`](.github/workflows/build.yml) genera el MSI, el ZIP portable, el ZIP de directivas y `SHA256SUMS.txt`.

## Contribuir, seguridad y licencia

- [Cómo contribuir](CONTRIBUTING.md). Todo texto de la interfaz va en los tres archivos de idioma.
- [Política de seguridad](SECURITY.md): informa de las vulnerabilidades en privado.
- [Política de firma de código](CODE_SIGNING_POLICY.md).
- [Licencia MIT](LICENSE), de [Jornada 365](https://jornada365.cloud).
