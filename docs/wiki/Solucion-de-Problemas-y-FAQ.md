<p align="center">
  <a href="Troubleshooting-and-FAQ">🇺🇸 English</a> · <a href="Solucao-de-Problemas-e-FAQ">🇧🇷 Português (Brasil)</a> · <strong>🇪🇸 Español</strong>
</p>

> [Inicio de la wiki](Inicio-ES) › **Problemas y preguntas frecuentes**

# Problemas y preguntas frecuentes

Busca tu síntoma y sigue la solución.

| Síntoma | Ir a |
| --- | --- |
| `Fn+Print` abre la herramienta de Recortes o no hace nada | [Fn+Print](#fnprint-abre-la-herramienta-de-recortes-o-no-hace-nada) |
| `PrintScreen` sigue haciendo otra cosa | [PrintScreen](#printscreen-sigue-haciendo-otra-cosa) |
| Un atajo no hace nada en algunas ventanas | [Atajos en algunas ventanas](#un-atajo-no-hace-nada-en-algunas-ventanas) |
| El OCR muestra "No se detectó texto legible" | [OCR](#el-ocr-no-encuentra-texto) |
| Falta el icono de la bandeja | [Icono de la bandeja](#falta-el-icono-de-la-bandeja) |
| No se guarda nada en el disco | [Guardado](#las-capturas-no-se-guardan) |
| Los ajustes están bloqueados o no se puede cerrar la aplicación | [Equipos administrados](#los-ajustes-están-bloqueados-o-no-se-puede-cerrar-la-aplicación) |
| Una actualización no se instala | [Actualizaciones](#una-actualización-no-se-instala) |
| Windows avisa antes de ejecutar el instalador | [SmartScreen](#windows-avisa-antes-de-ejecutar-el-instalador) |
| Quiero empezar de nuevo desde los valores predeterminados | [Restablecer](#restablecer-los-valores-predeterminados) |

## Soluciones

### Fn+Print abre la herramienta de Recortes o no hace nada

Muchos portátiles envían `Win+Shift+S` cuando pulsas `Fn+Print`, así que Windows lo recibe antes que Atlas.

1. Abre **Atajos** y haz clic en el perfil **Portátil (Fn+Print Híbrido)**. Esto activa **Portátil moderno (interceptar Win+Shift+S)**.
2. ¿Sigue sin funcionar? Haz clic en **Probar Tecla / Fn+Print** y pulsa las teclas. Muestra exactamente lo que recibe Windows. Si no muestra nada, el firmware del teclado gestiona esa tecla y ninguna aplicación puede verla. Usa el perfil **Portátil (Ctrl+Shift+S / F12)**.
3. Para muchos equipos, define la directiva `InterceptWinShiftS` o la propiedad del MSI `INTERCEPTWINSHIFTS=1`. Consulta [Empresas](Despliegue-Corporativo-Intune-y-ADMX#catálogo-de-directivas).

### PrintScreen sigue haciendo otra cosa

- Revisa **Reemplazar PrintScreen de Windows** en Atajos. Cuando está activado, Atlas desactiva el ajuste de Windows que abre la herramienta de Recortes con `PrintScreen`, y lo restaura si desactivas el reemplazo.
- Si **OneDrive** tiene activada su opción de guardar en OneDrive las capturas de pantalla que haces, puede quedarse con la tecla. Desactiva esa opción en los ajustes de OneDrive.
- Otro programa puede tener el mismo atajo (grabadores de pantalla, herramientas del portapapeles). Ciérralo o elige otro atajo en Atlas.
- Activa **Forzar PrintScreen siempre activo** si defines otro atajo principal y aun así quieres que `PrintScreen` capture.

### Un atajo no hace nada en algunas ventanas

Windows no entrega algunas teclas a ninguna aplicación en el escritorio seguro (avisos de UAC, pantallas de inicio de sesión y de bloqueo). Los atajos reservados de Windows y las teclas que gestiona el firmware del portátil están en el mismo grupo. Atlas registra sus atajos en Windows (`RegisterHotKey`) y además vigila el teclado con un hook, así que funcionan sobre casi cualquier aplicación. Si uno falla solo en un programa concreto, puede que ese programa esté capturando las teclas: prueba otra combinación.

### El OCR no encuentra texto

El OCR usa el reconocimiento de texto de Windows. El mensaje es "No se detectó texto legible en la imagen capturada."

1. Captura un área más grande, con texto más nítido y de mayor contraste.
2. Comprueba que Windows tiene un idioma OCR para tu texto. Atlas usa primero los idiomas de Windows y, después, cualquier reconocedor instalado. Enumera los instalados en PowerShell:
   ```powershell
   Get-WindowsCapability -Online | Where-Object { $_.Name -like 'Language.OCR*' }
   ```
3. Agrega el idioma que falta en **Configuración › Hora e idioma › Idioma y región**. Elige el idioma y sus características opcionales (reconocimiento de texto), o ejecuta `Add-WindowsCapability -Online -Name <nombre>` como administrador con un nombre de la lista anterior.

### Falta el icono de la bandeja

Windows puede mover los iconos nuevos al menú de iconos ocultos. Arrastra el icono hasta la barra de tareas. Atlas pide a Windows que lo mantenga visible, y `AlwaysShowTrayIcon` (activado de forma predeterminada) y la directiva del mismo nombre hacen lo mismo en equipos administrados. Si cerraste la aplicación en la bandeja por error, ábrela desde el menú Inicio.

### Las capturas no se guardan

De forma predeterminada Atlas **copia** al portapapeles y **no guarda** en el disco. Elige **Guardar** en la barra de captura o en el editor, o activa **Guardar automáticamente cada captura** en Ajustes. Si falta el botón Guardar, tu organización puede haber activado el modo solo portapapeles (`DisableSaveToDisk`).

### Los ajustes están bloqueados o no se puede cerrar la aplicación

Un aviso "Administrado por tu organización" significa que una directiva controla ese ajuste. Consulta con tu equipo de TI. Para ver qué directivas están activas, abre **Sistema › Directivas Administrativas (ADMX / GPO)**. Si **Salir** aparece reemplazado por "Protegido por directiva corporativa", un administrador activó la protección contra el cierre (consulta [Perfiles de protección](Despliegue-Corporativo-Intune-y-ADMX#perfiles-de-protección)).

### Una actualización no se instala

1. Abre **Sistema** y lee la línea de estado de **Actualización Automática desde GitHub**. En una instalación MSI también muestra el resultado de la última actualización en segundo plano: cuándo funcionó o el motivo del fallo.
2. Comprueba el modo de actualización. `NotifyOnly` y `ManualOnly` nunca instalan por sí solos, y `Disabled` (o `EnableAutoUpdate` desactivado) apaga las actualizaciones. Las directivas pueden definirlo. Consulta [Actualizaciones e instalación silenciosa](Actualizaciones-e-Instalacion-Silenciosa#ajustes-de-actualización).
3. El equipo necesita acceso HTTPS a `github.com` (o a tu `CustomUpdateUrl`). Revisa el proxy y el firewall.
4. Una actualización MSI en segundo plano empieza solo cuando no hay ninguna ventana de Atlas abierta. Cierra la ventana principal, el editor y cualquier captura, y espera un minuto. O haz clic en **Actualizar ahora**.
5. Desde 1.2.7 la aplicación vuelve a la bandeja en aproximadamente un minuto. Si no lo hace, iníciala desde el menú Inicio y después lee el resultado en `HKLM\Software\AtlasScreenShot\Updater` y los registros en `C:\Windows\System32\config\systemprofile\AppData\Local\AtlasScreenShot\Logs`.
6. Si la descarga no superó la comprobación del SHA-256, Atlas no vuelve a intentar esa versión durante 24 horas. Descarga el MSI a mano y compara su SHA-256 con `SHA256SUMS.txt`.
7. Al actualizar desde 1.2.6 o anterior puede aparecer el aviso de UAC una vez. Consulta [el primer salto a 1.2.7](Actualizaciones-e-Instalacion-Silenciosa#el-primer-salto-a-127).

### Windows avisa antes de ejecutar el instalador

SmartScreen puede avisar sobre un archivo descargado de internet, sobre todo cuando la versión no está firmada con un certificado de firma de código. Consulta la [política de firma de código](https://github.com/sesantanajr/Atlas-ScreenShot/blob/main/CODE_SIGNING_POLICY.md). Descarga solo desde la [página de versiones](https://github.com/sesantanajr/Atlas-ScreenShot/releases), compara el SHA-256 con `SHA256SUMS.txt` y elige **Más información › Ejecutar de todas formas**. Las instalaciones que Intune distribuye con `msiexec /qn` no muestran ningún aviso.

### Restablecer los valores predeterminados

Cierra Atlas (menú de la bandeja › Salir), borra `%APPDATA%\AtlasScreenShot\settings.json` y vuelve a abrir la aplicación. El botón **Restaurar predeterminados** de Atajos restablece solo los atajos. Las directivas no se ven afectadas.

## Registros y diagnóstico

| Qué | Dónde |
| --- | --- |
| Ajustes | `%APPDATA%\AtlasScreenShot\settings.json` |
| Registro de errores | `%APPDATA%\AtlasScreenShot\error.log` |
| Registro del Guardian | `%LOCALAPPDATA%\AtlasScreenShot\Logs\resilience.log` |
| Actualización MSI silenciosa (SYSTEM) | `C:\Windows\System32\config\systemprofile\AppData\Local\AtlasScreenShot\Logs` y `HKLM\Software\AtlasScreenShot\Updater` |
| Informe de estado (JSON) | `AtlasScreenShot.exe --status`, o **Sistema › Copiar Diagnóstico** |
| Registro del instalador | La ruta que indiques en `msiexec /l*v` |

Cuando informes de un problema, incluye la versión, la compilación de Windows y el resultado de **Copiar Diagnóstico**.

## Preguntas frecuentes

### ¿Atlas sube capturas o envía telemetría?

No. Atlas no tiene telemetría, ni analítica, ni subida a la nube. El OCR y el escaneo de QR se ejecutan en tu equipo. El único tráfico de red es la comprobación y la descarga de actualizaciones desde GitHub, o desde la dirección de `CustomUpdateUrl`, mediante HTTPS.

### ¿Qué versiones de Windows son compatibles?

Windows 10 versión 1809 o posterior y Windows 11, de 64 bits.

### ¿Por qué el MSI pesa unos 65 MB?

Lleva todo incluido: el entorno de ejecución de .NET (no hay que instalar nada más), el motor de imágenes para el desenfoque, WebP y la exportación 1:1, el decodificador de QR, el Guardian y las plantillas ADMX.

### ¿Necesita permisos de administrador?

El MSI sí, una vez, porque se instala en Program Files y registra las tareas programadas. El ZIP portable y la instalación por usuario no necesitan ninguno.

### ¿Puedo usar Atlas sin instalarlo?

Sí. Descomprime el ZIP portable y ejecuta `AtlasScreenShot.exe`. Guarda sus ajustes en `%APPDATA%\AtlasScreenShot` y se actualiza solo dentro de su propia carpeta.

### ¿Cómo obtengo una versión preliminar o una anterior?

La aplicación instala solo la última versión estable y no existe un canal de actualización. Descarga cualquier versión desde la [página de versiones](https://github.com/sesantanajr/Atlas-ScreenShot/releases) e instálala a mano.

### ¿Dónde informo de un error o de un problema de seguridad?

Errores e ideas: [incidencias de GitHub](https://github.com/sesantanajr/Atlas-ScreenShot/issues). Problemas de seguridad: sigue [SECURITY.md](https://github.com/sesantanajr/Atlas-ScreenShot/blob/main/SECURITY.md) y no abras una incidencia pública.

---

| Anterior | Inicio | Siguiente |
| :--- | :---: | ---: |
| [← Empresas: Intune y ADMX](Despliegue-Corporativo-Intune-y-ADMX) | [Inicio de la wiki](Inicio-ES) | — |
