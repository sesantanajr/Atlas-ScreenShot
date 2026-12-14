<p align="center">
  <a href="Getting-Started-and-Installation">🇺🇸 English</a> · <a href="Instalacao-e-Primeiros-Passos">🇧🇷 Português (Brasil)</a> · <strong>🇪🇸 Español</strong>
</p>

> [Inicio de la wiki](Inicio-ES) › **Primeros pasos e instalación**

# Primeros pasos e instalación

Instala Atlas ScreenShot, haz tu primera captura y descubre dónde guarda sus archivos.

## Requisitos

| | |
| --- | --- |
| Windows | Windows 10 versión 1809 o posterior, o Windows 11. Solo de 64 bits (x64) |
| Entorno de ejecución | No hay nada que instalar. .NET 8 viene incluido |
| Internet | Opcional. Solo se usa para buscar actualizaciones en GitHub |
| OCR | Usa el motor OCR de Windows. Debe haber instalado al menos un idioma OCR de Windows ([cómo comprobarlo](Solucion-de-Problemas-y-FAQ#el-ocr-no-encuentra-texto)) |
| Permisos | Portable: basta un usuario estándar. MSI: administrador (aviso de UAC) |

## Elige un tipo de instalación

| | MSI (recomendado) | ZIP portable | Instalación por usuario |
| --- | --- | --- | --- |
| Dónde | `C:\Program Files\Atlas ScreenShot`, para todos los usuarios | La carpeta que elijas | `%LOCALAPPDATA%\Programs\Atlas ScreenShot`, solo para ti |
| Permisos de administrador | Sí | No | No |
| Archivo | `Atlas-ScreenShot-1.2.7-x64.msi` | `Atlas-ScreenShot-1.2.7-portable-x64.zip` | Se crea desde el ZIP portable con `--install` |
| Actualizaciones | Silenciosas, sin aviso de UAC (desde 1.2.7) | En el mismo lugar, en silencio | En el mismo lugar, en silencio |
| Plantillas ADMX | Se instalan en `Policies\` | [ZIP de ADMX](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.7/Atlas-ScreenShot-1.2.7-admx-policies.zip) aparte | ZIP de ADMX aparte |
| Se quita con | Configuración › Aplicaciones, o `msiexec /x` | Borrando la carpeta | Configuración › Aplicaciones, o `--uninstall` |

¿No sabes cuál elegir? Usa el MSI en tu propio equipo. Usa el ZIP portable cuando no puedas instalar software.

## Instalar con el MSI

<p>
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.7/Atlas-ScreenShot-1.2.7-x64.msi"><img src="https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/assets/download-msi-es.svg" alt="Descargar Atlas ScreenShot 1.2.7 MSI" width="290"></a>
</p>

1. Descarga `Atlas-ScreenShot-1.2.7-x64.msi` (unos 65 MB) desde la [página de versiones](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest).
2. Haz doble clic y acepta el aviso de UAC.
3. En el asistente, acepta la licencia y elige las funciones. **El asistente del MSI está en portugués**, sea cual sea el idioma de tu Windows. La aplicación no.

   | Función (como aparece) | Significado | Predeterminado |
   | --- | --- | --- |
   | Atlas ScreenShot | La aplicación y las plantillas ADMX. Obligatoria | Activada |
   | Iniciar automaticamente com o Windows | Inicia la aplicación oculta en la bandeja cuando inicias sesión | Activada |
   | Atalho na Área de Trabalho | Acceso directo en el escritorio | Activada |

4. Termina el asistente. Deja marcada la casilla **Abrir e executar o Atlas ScreenShot agora** para abrir la aplicación.

Para instalar sin ningún asistente, consulta [Actualizaciones e instalación silenciosa](Actualizaciones-e-Instalacion-Silenciosa#instalación-silenciosa).

> [!TIP]
> **¿Actualizas, por ejemplo de `1.2.6` a `1.2.7`?** Ejecuta el MSI nuevo sobre el anterior, o usa `msiexec /i Atlas-ScreenShot-1.2.7-x64.msi /passive`. Tus ajustes se conservan. Si la versión anterior se actualiza sola a 1.2.7, ese último paso puede mostrar todavía el aviso de UAC y una ventana del instalador. Consulta [Actualizaciones e instalación silenciosa](Actualizaciones-e-Instalacion-Silenciosa#el-primer-salto-a-127).

### Comprobar la descarga (opcional)

Cada versión incluye un `SHA256SUMS.txt`. Compara el hash de tu archivo con la línea que le corresponde:

```powershell
Get-FileHash .\Atlas-ScreenShot-1.2.7-x64.msi -Algorithm SHA256
```

También puedes comprobar el origen de la compilación en GitHub con `gh attestation verify <archivo> -R sesantanajr/Atlas-ScreenShot`.

## ZIP portable

1. Descarga `Atlas-ScreenShot-1.2.7-portable-x64.zip` y extráelo donde quieras.
2. Ejecuta `AtlasScreenShot.exe`. No hacen falta permisos de administrador. Deja `AtlasGuardian.exe` a su lado: solo lo usan los [perfiles de protección](Despliegue-Corporativo-Intune-y-ADMX#perfiles-de-protección).
3. Opcional: instálalo solo para tu usuario.

   ```powershell
   AtlasScreenShot.exe --install            # ventana de instalación pequeña
   AtlasScreenShot.exe --install --silent   # sin ventana
   ```

   Esto copia los dos programas a `%LOCALAPPDATA%\Programs\Atlas ScreenShot`, agrega un acceso directo en el menú Inicio y una entrada en Configuración › Aplicaciones, y activa el inicio con Windows, el reemplazo de PrintScreen y las actualizaciones automáticas (salvo que una directiva los bloquee). La ventana de instalación también ofrece un acceso directo en el escritorio. La forma silenciosa no muestra ventana ni agrega acceso directo en el escritorio. Para deshacerlo, consulta [Actualizaciones e instalación silenciosa](Actualizaciones-e-Instalacion-Silenciosa#instalación-y-desinstalación-por-usuario).

## Primer inicio

Atlas ScreenShot vive en la **bandeja del sistema**. Cerrar la ventana no lo cierra.

| Acción en la bandeja | Resultado |
| --- | --- |
| Un clic en el icono | Inicia una captura. En Ajustes › Identidad, Bandeja y HUD puedes cambiarlo para abrir el panel principal, usar OCR o repetir la última área |
| Doble clic | Abre la ventana principal (el panel principal) |
| Clic derecho | Menú: todos los modos de captura, repetir la última área, captura con retraso (2, 3, 5 o 10 s), OCR de pantalla, cuentagotas de color, abrir, configuración, buscar actualizaciones, salir |
| `PrintScreen` | Congela la pantalla e inicia el [HUD de captura](Modos-de-Captura-y-HUD) |

La ventana principal tiene cinco pestañas: **Capturar**, **Ajustes**, **Atajos**, **Sistema** y **Acerca de**.

De forma predeterminada, el icono de la bandeja se mantiene fuera del menú de iconos ocultos de Windows. Puedes desactivarlo en Ajustes › Identidad, Bandeja y HUD.

> [!NOTE]
> Para quedarse con la tecla `PrintScreen`, Atlas desactiva el ajuste de Windows que abre con esa tecla la herramienta de Recortes. Restaura tu valor anterior cuando desactivas "Reemplazar PrintScreen de Windows".

## Dónde guarda Atlas sus archivos

| Qué | Dónde |
| --- | --- |
| Tus ajustes | `%APPDATA%\AtlasScreenShot\settings.json`. Define la variable de entorno `ATLAS_SCREENSHOT_DATA` para usar otra carpeta |
| Registro de errores | `%APPDATA%\AtlasScreenShot\error.log` |
| Capturas guardadas | `%USERPROFILE%\Pictures\Atlas ScreenShot` de forma predeterminada, cuando el guardado está activado |
| Registro del Guardian | `%LOCALAPPDATA%\AtlasScreenShot\Logs\resilience.log` |
| Descargas de actualizaciones (portable y por usuario) | `%LOCALAPPDATA%\AtlasScreenShot\Updates` |
| Valores predeterminados del equipo (MSI) | `HKLM\Software\AtlasScreenShot\Defaults` |
| Directivas | `HKLM` o `HKCU`, en `Software\Policies\AtlasScreenShot` |

## Desinstalar

- **MSI:** Configuración › Aplicaciones › Atlas ScreenShot › Desinstalar, o `msiexec /x`. Tu `settings.json` se queda en el disco.
- **Portable:** elige **Salir** en el menú de la bandeja y borra la carpeta.
- **Instalación por usuario:** Configuración › Aplicaciones, o `AtlasScreenShot.exe --uninstall`.

---

| Anterior | Inicio | Siguiente |
| :--- | :---: | ---: |
| — | [Inicio de la wiki](Inicio-ES) | [Modos de captura y HUD →](Modos-de-Captura-y-HUD) |
