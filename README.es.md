![Atlas ScreenShot: captura, marca y comparte](docs/assets/cover-es-ES.png)

<p align="center">
  <a href="README.md">🇺🇸 English</a> · <a href="README.pt-BR.md">🇧🇷 Português (Brasil)</a> · <strong>🇪🇸 Español</strong>
</p>

<p align="center">
  <b>Captura y anotación de pantalla gratuita y de código abierto para Windows 10 y 11.</b><br>
  Un programa de 2 MB que abre al instante, no envía nada a internet y se actualiza solo, en silencio.
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest"><img src="docs/assets/download-msi-es.svg" alt="Descargar para Windows 10 y 11" width="260"></a>
  &nbsp;
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Despliegue-Corporativo-Intune-y-ADMX"><img src="docs/assets/download-admx-es.svg" alt="Para empresas: MSI, Intune y 49 directivas ADMX" width="260"></a>
  &nbsp;
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Inicio-ES"><img src="docs/assets/open-wiki-es.svg" alt="Abrir el manual en la wiki" width="260"></a>
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/actions/workflows/build.yml"><img src="https://img.shields.io/github/actions/workflow/status/sesantanajr/Atlas-ScreenShot/build.yml?branch=main&style=flat-square&label=pruebas" alt="Pruebas automáticas"></a>
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest"><img src="https://img.shields.io/github/v/release/sesantanajr/Atlas-ScreenShot?style=flat-square&color=4F6BF6&label=versi%C3%B3n" alt="Última versión"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/licencia-MIT-10B981?style=flat-square" alt="Licencia MIT"></a>
</p>

## Qué hace

- **Captura como lo necesitas.** Pulsa `Impr Pant` y haz clic en una ventana o arrastra un área. También captura una pantalla, todas las pantallas, un círculo o un contorno libre, con lupa y medidas en píxeles.
- **Anota al momento.** Flechas, formas, texto, pasos numerados, resaltador, foco, regla, desenfoque y una **franja** que borra de verdad lo que hay debajo.
- **Lee textos y códigos.** Copia el texto de cualquier cosa en la pantalla y lee códigos QR y de barras, sin internet.
- **Queda presentable.** El editor recorta la captura y la coloca sobre un fondo, con margen, esquinas redondeadas y sombra.
- **Va a donde quieras.** Portapapeles, archivo, arrastrar a Teams o al correo, o fijarla sobre las demás ventanas.
- **No estorba.** En reposo en la bandeja ocupa menos de 3 MB de memoria privada. Sin cuenta, sin telemetría, sin nube.
- **Habla tu idioma.** Español, inglés y portugués, a elegir en la instalación o en la ventana. Tema claro y oscuro, contraste alto y lector de pantalla.

<p align="center">
  <img src="docs/screenshots/es-ES/capture.png" alt="Una captura anotada con flecha, pasos numerados, texto y franja" width="94%">
</p>

<details>
<summary><b>Más imágenes</b></summary>
<br>

| | |
| --- | --- |
| **Ventana principal**<br><img src="docs/screenshots/es-ES/home-dark.png" alt="Ventana principal, tema oscuro"> | **Tema claro**<br><img src="docs/screenshots/es-ES/home-light.png" alt="Ventana principal, tema claro"> |
| **Editor con marco**<br><img src="docs/screenshots/es-ES/editor.png" alt="Editor con fondo y sombra"> | **Atajos**<br><img src="docs/screenshots/es-ES/shortcuts.png" alt="Página de atajos"> |
| **Actualizaciones**<br><img src="docs/screenshots/es-ES/updates.png" alt="Página de actualizaciones"> | **Directivas de la empresa**<br><img src="docs/screenshots/es-ES/organization.png" alt="Página con las directivas en vigor"> |

</details>

## Instalación

Windows 10 (versión 1809 o posterior) o Windows 11, de 64 bits. No hace falta instalar nada más.

| Opción | Administrador | Para quién |
| --- | --- | --- |
| **Instalador** `Atlas-ScreenShot-<versión>-x64.msi` | Una vez, para instalar | La mayoría de las personas y las empresas |
| **Portátil** `Atlas-ScreenShot-<versión>-portable-x64.zip` | No | Quien no puede instalar programas. Extrae el archivo y abre `AtlasScreenShot.exe` |

Las dos opciones están en la [página de la última versión](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest). ¿Ya usas Atlas 1.x? Se actualiza solo y conserva tus preferencias. Las [notas de la versión](CHANGELOG.md) explican qué esperar desde cada una.

**Instalación silenciosa**, como administrador:

```powershell
msiexec /i Atlas-ScreenShot-2.0.2-x64.msi /qn /norestart
```

Todas las opciones del instalador están en [Actualizaciones e instalación silenciosa](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Actualizaciones-e-Instalacion-Silenciosa).

**Comprobar la descarga:** compara el resultado siguiente con la línea del archivo en `SHA256SUMS.txt`, o usa `gh attestation verify <archivo> -R sesantanajr/Atlas-ScreenShot`.

```powershell
Get-FileHash .\Atlas-ScreenShot-2.0.2-x64.msi
```

## Actualizaciones silenciosas

Atlas busca una versión nueva una vez al día. Cuando la encuentra, espera a que termines lo que estás haciendo, la instala sin ventanas ni preguntas y vuelve a la bandeja. Cada paquete se comprueba antes de usarlo y, si la instalación falla, la versión anterior sigue funcionando.

¿Prefieres decidir? En **Actualizaciones** elige **Solo avisar**, **Solo cuando yo verifique** o **Nunca buscar**.

## Para empresas

- **MSI de 2 MB** con 26 opciones de instalación, listo para Intune, con [scripts de instalación, detección, estado y corrección](packaging/intune).
- **49 directivas** ADMX en español, inglés y portugués. Se aplican al momento, y la del equipo prevalece sobre la del usuario.
- **Protección de datos:** solo portapapeles, marca de agua obligatoria, sin OCR, sin QR, sin fijar.
- **Siempre activo:** impide salir, vuelve a abrirse si se cierra y dificulta finalizar la tarea, en tres perfiles.
- **Tu marca:** nombre, logotipo y botón de soporte.

Empieza por [Corporativo: Intune y ADMX](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Despliegue-Corporativo-Intune-y-ADMX). Referencias en inglés: [directivas](docs/GROUP-POLICY-ADMX.md), [Intune](docs/INTUNE-DEPLOYMENT.md) y [protección](docs/ENTERPRISE-HARDENING.md).

## Atajos

Todos se pueden cambiar en **Atajos**.

| Acción | Predeterminado |
| --- | --- |
| Capturar | `Impr Pant` |
| Un área | `Ctrl+Mayús+S` |
| Una ventana | `Alt+Impr Pant` |
| Una pantalla | `Ctrl+Alt+Impr Pant` |
| Todas las pantallas | `Ctrl+Impr Pant` |
| Forma libre | `Ctrl+Mayús+L` |
| Círculo | `Ctrl+Mayús+C` |
| Repetir la última área | `Ctrl+Mayús+R` |
| Capturar con retardo | `Ctrl+Mayús+D` |
| Copiar texto de la pantalla | `Ctrl+Mayús+O` |
| Cuentagotas de color | `Ctrl+Mayús+P` |
| Abrir Atlas | `Ctrl+Mayús+A` |

## Documentación

| Para | Lee |
| --- | --- |
| Usar el programa | [Manual en la wiki](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Inicio-ES) |
| Resolver un problema | [Problemas y preguntas frecuentes](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Solucion-de-Problemas-y-FAQ) |
| Implantarlo en una empresa | [Guía de Intune](docs/INTUNE-DEPLOYMENT.md) y [referencia de directivas](docs/GROUP-POLICY-ADMX.md), en inglés |
| Ver qué cambió | [Notas de las versiones](CHANGELOG.md), en inglés |
| Trabajar en el código | [Contribuir](CONTRIBUTING.md), en inglés. En portugués: [arquitectura](docs/ARQUITETURA.md), [por qué Rust](docs/adr/0001-reescrita-em-rust.md), [migración desde 1.x](docs/MIGRACAO-1X-PARA-2X.md) y [cómo publicar](docs/PUBLICACAO.md) |

## Compilar

Con [Rust](https://rustup.rs) instalado:

```powershell
cargo run --package atlas-screenshot
```

El resto (pruebas, MSI, imágenes) está en [CONTRIBUTING.md](CONTRIBUTING.md).

## Licencia

[MIT](LICENSE), de [Jornada 365](https://jornada365.cloud). Las licencias de lo que va dentro del programa están en [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md). ¿Encontraste un fallo de seguridad? Consulta la [política de seguridad](SECURITY.md).
