<p align="center">
  <a href="Updates-and-Silent-Install">🇺🇸 English</a> · <a href="Atualizacoes-e-Instalacao-Silenciosa">🇧🇷 Português (Brasil)</a> · <strong>🇪🇸 Español</strong>
</p>

> [Inicio de la wiki](Inicio-ES) › **Actualizaciones e instalación silenciosa**

# Actualizaciones e instalación silenciosa

Cómo se actualiza Atlas ScreenShot por sí solo y cómo instalarlo sin asistente.

## Resumen

| Tu instalación | Cómo se actualiza | Aviso de UAC |
| --- | --- | --- |
| MSI (Program Files) | En silencio, mediante una tarea programada que se ejecuta como SYSTEM (novedad de 1.2.7) | Ninguno |
| ZIP portable o instalación por usuario | La aplicación reemplaza sus propios archivos en el mismo lugar, en silencio | Ninguno |
| De 1.2.6 o anterior a 1.2.7 | La versión anterior hace esta única actualización | Posiblemente una vez. Consulta [el primer salto](#el-primer-salto-a-127) |

- Solo se instalan versiones **estables**. Se ignoran los borradores, las versiones preliminares y las etiquetas `-beta` o `-rc`. No existe un canal de actualización.
- Cada paquete se comprueba con el SHA-256 de `SHA256SUMS.txt` de la misma versión antes de instalarlo. Las descargas usan solo HTTPS.
- No se envía nada a GitHub salvo la petición de los archivos de la versión.

## Cómo funcionan las actualizaciones

### Instalaciones con MSI (1.2.7 y posteriores)

```mermaid
flowchart LR
  A["La aplicación encuentra una versión<br/>estable nueva y no hay ventanas abiertas"] --> B["Inicia la tarea<br/>AtlasScreenShot-Updater<br/>(se ejecuta como SYSTEM)"]
  B --> C["Descarga el MSI<br/>y comprueba el SHA-256"]
  C --> D["La instalación cierra la aplicación<br/>msiexec /qn"]
  D --> E["La aplicación vuelve a la bandeja<br/>en aproximadamente un minuto"]
```

1. La aplicación busca una versión nueva unos segundos después de iniciarse y, después, cada 24 horas de forma predeterminada.
2. Cuando encuentra una versión estable más reciente y **no hay nada abierto** (ninguna captura, ningún editor, ninguna ventana principal), inicia la tarea programada a demanda `\AtlasScreenShot\AtlasScreenShot-Updater`. No hay aviso de UAC, ni ventana del instalador, ni notificación. Si hay algo abierto, la aplicación espera y vuelve a comprobarlo cada 30 segundos.
3. La tarea se ejecuta como SYSTEM: `AtlasScreenShot.exe --update --silent`. Descarga el MSI y verifica su SHA-256 con `SHA256SUMS.txt`.
4. La instalación cierra la aplicación e instala la versión nueva con `msiexec /qn`.
5. La aplicación vuelve sola a la bandeja en aproximadamente un minuto.

| Detalle de la tarea | Valor |
| --- | --- |
| Nombre | `\AtlasScreenShot\AtlasScreenShot-Updater` |
| Se ejecuta como | SYSTEM |
| Comando | `"C:\Program Files\Atlas ScreenShot\AtlasScreenShot.exe" --update --silent` |
| Inicio | Solo a demanda. No tiene horario |
| Quién puede iniciarla | Cualquier usuario con sesión iniciada. Los administradores y SYSTEM tienen control total |

**Por qué es seguro dejarla abierta a todos los usuarios.** La tarea solo instala la última versión estable de la fuente de actualización configurada, después de comprobar el SHA-256. Lee su configuración únicamente de HKLM (directivas y valores predeterminados del MSI), nunca del usuario que la inició. Un usuario no puede lograr que instale otro archivo ni que use otra fuente.

Una versión que no supera la verificación no se vuelve a descargar durante 24 horas (los errores de red y de tiempo de espera no cuentan). La aplicación lo intenta una vez por versión y de nuevo pasadas 12 horas si sigue en la versión anterior.

Si la tarea se eliminó o no puede iniciarse, la pestaña **Sistema** muestra **Actualizar ahora**, que pide UAC (como funcionaba en 1.2.6).

**Resultado y registros.** El último resultado se escribe en `HKLM\Software\AtlasScreenShot\Updater` y se muestra en la pestaña **Sistema**, en Actualización Automática desde GitHub.

| Valor | Contenido |
| --- | --- |
| `State` | `up-to-date`, `disabled`, `skipped`, `installing`, `installed` o `failed`. `installing` se graba cuando empieza msiexec; como el instalador cierra el actualizador, suele ser el último estado de una actualización correcta (comprueba la versión instalada) |
| `Version`, `Message` | La versión afectada y un texto breve |
| `LogPath` | El registro de msiexec de esa ejecución |
| `LastRunUtc` | Cuándo se ejecutó |

Los registros de la ejecución como SYSTEM están en `C:\Windows\System32\config\systemprofile\AppData\Local\AtlasScreenShot\Logs`.

Para ejecutar una actualización ahora en un equipo (como administrador): `schtasks /run /tn "\AtlasScreenShot\AtlasScreenShot-Updater"`.

### Instalaciones portables y por usuario

Estas copias se actualizan solas en el mismo lugar, en silencio, como antes. Igual que con el MSI, la actualización empieza solo cuando no hay ninguna ventana de Atlas abierta (la aplicación lo comprueba cada 30 segundos), porque la actualización cierra la aplicación. La aplicación descarga el ZIP, comprueba el SHA-256 y reemplaza `AtlasScreenShot.exe` y `AtlasGuardian.exe` en su propia carpeta. Si un paso falla, se restauran los dos archivos. Los archivos antiguos (`*.old`) se eliminan cuando la versión nueva lleva dos minutos en marcha. El usuario debe tener permiso de escritura en la carpeta.

### El primer salto a 1.2.7

Al pasar de **1.2.6 o anterior** a 1.2.7, la actualización la hace la versión **anterior**, porque la tarea silenciosa solo existe una vez instalada la 1.2.7. El actualizador anterior todavía puede mostrar el aviso de UAC y la ventana de progreso del instalador. Ocurre una sola vez. Todas las actualizaciones posteriores a 1.2.7 son silenciosas.

También puedes evitar la espera: instala el MSI 1.2.7 a mano o distribúyelo con Intune.

## Ajustes de actualización

| Ajuste | En la aplicación (pestaña Sistema) | Directiva | Propiedad del MSI |
| --- | --- | --- | --- |
| Actualizaciones automáticas activadas o desactivadas | Habilitar búsqueda y actualización automática desde GitHub | `EnableAutoUpdate` | `ENABLEAUTOUPDATE` |
| Modo de actualización | Modo de actualización | `AutoUpdateMode` | `AUTOUPDATEMODE` |
| Horas entre comprobaciones | Intervalo (horas) | `UpdateCheckIntervalHours` (de 1 a 720, 24 de forma predeterminada) | Ninguna |
| Fuente de actualización | Ninguno | `CustomUpdateUrl` | Ninguna |
| Ocultar los controles de actualización | Ninguno | `HideUpdateSettings` | Ninguna |

Modos de actualización:

| `AutoUpdateMode` | En la aplicación | Significado |
| --- | --- | --- |
| `AutoInstall` (predeterminado) | Instalar silenciosamente (recomendado) | Comprueba e instala en silencio en segundo plano |
| `NotifyOnly` | Solo notificar cuando haya una nueva versión | Comprueba y muestra una notificación. No se instala nada |
| `ManualOnly` | Solo manual | Sin comprobaciones automáticas. Usa **Buscar actualizaciones ahora** |
| `Disabled` | Deshabilitado (administrado por la organización) | Sin ninguna comprobación de actualizaciones. Para equipos que se actualizan con Intune |

**Fuente de actualización.** De forma predeterminada la aplicación usa `sesantanajr/Atlas-ScreenShot` en GitHub. `CustomUpdateUrl` acepta `owner/repo` o una URL `https://`: un repositorio de GitHub o un espejo interno. No se puede definir desde el archivo de ajustes del propio usuario, solo por directiva. Un espejo debe responder a `/releases/latest` con una redirección a `/releases/tag/v<versión>` y servir `/releases/download/v<versión>/` con `Atlas-ScreenShot-<versión>-x64.msi`, `Atlas-ScreenShot-<versión>-portable-x64.zip` y `SHA256SUMS.txt`.

## Comprobar o actualizar a mano

| Comando | Qué hace |
| --- | --- |
| `AtlasScreenShot.exe --update` | Busca una versión estable más reciente y la instala |
| `AtlasScreenShot.exe --update --silent` | Lo mismo, sin ventanas. Ejecútalo como SYSTEM o con permisos elevados para una actualización MSI totalmente silenciosa. La tarea de SYSTEM ejecuta exactamente esto |
| `AtlasScreenShot.exe --status` | Imprime el informe de estado en JSON (versión, tipo de instalación, modo de actualización, directivas) |

Intune puede ejecutar la actualización como una remediación: consulta [Empresas](Despliegue-Corporativo-Intune-y-ADMX#remediaciones-de-intune).

## Instalación silenciosa

```text
msiexec /i Atlas-ScreenShot-1.2.7-x64.msi /qn /norestart /l*v "%TEMP%\atlas-install.log"
```

Ejecútalo desde un símbolo del sistema con permisos elevados o como SYSTEM. Agrega las propiedades públicas (más abajo) después de los parámetros. Pon entre comillas los valores con espacios:

```text
msiexec /i Atlas-ScreenShot-1.2.7-x64.msi /qn /norestart /l*v "%TEMP%\atlas-install.log" COMPANYNAME="Contoso" THEME=Dark PREVENTEXIT=1
```

El código de salida `0` significa éxito y `3010` significa éxito con un reinicio pendiente.

### Propiedades públicas

Son las opciones del MSI. Definen **valores predeterminados del equipo** en `HKLM\Software\AtlasScreenShot\Defaults`: los valores iniciales de cada usuario que todavía no tiene ajustes guardados. Una directiva sigue prevaleciendo sobre ellos. Para imponer un valor, usa las [directivas ADMX](Despliegue-Corporativo-Intune-y-ADMX#cómo-se-resuelven-los-ajustes).

| Propiedad | Predeterminado | Valores aceptados | Se guarda como |
| --- | --- | --- | --- |
| `AUTOSTART` | `1` | `1` o `0`. Iniciar con Windows: agrega la entrada `Run` del equipo (`AtlasScreenShot.exe --background`) | `AutoStart` |
| `REPLACEPRINTSCREEN` | `1` | `1` o `0`. Atlas se queda con la tecla `PrintScreen` | `ReplacePrintScreen` |
| `DEFAULTLANG` | `Auto` | `Auto`, `en-US`, `pt-BR`, `es-ES` | `DefaultLanguage` |
| `THEME` | `System` | `System`, `Dark`, `Light` | `ThemeMode` |
| `ACCENT` | `4F6BF6` | Seis dígitos hexadecimales, por ejemplo `3B82F6` | `AccentColor` |
| `CAPTUREMODE` | `Region` | `Region`, `Circular`, `Window`, `Monitor`, `FullScreen`, `Freeform` | `DefaultCaptureMode` |
| `DELAYSECONDS` | `0` | de `0` a `30` | `DefaultDelaySeconds` |
| `WORKFLOW` | `Annotate` | `Annotate`, `QuickCopy`, `QuickSaveAndCopy`, `OpenStudio` | `PostCaptureWorkflow` |
| `JPEGQUALITY` | `94` | de `50` a `100` (WebP y JPEG) | `JpegQuality` |
| `TRAYCLICKACTION` | `StartCapture` | `StartCapture`, `OpenHub`, `QuickOcr`, `RepeatLastRegion` | `TrayClickAction` |
| `ALWAYSSHOWTRAY` | `1` | `1` o `0`. Mantiene el icono de la bandeja fuera del menú de iconos ocultos | `AlwaysShowTrayIcon` |
| `FORCEPRINTSCREEN` | `0` | `1` o `0`. `PrintScreen` siempre captura | `ForcePrintScreenKey` |
| `INTERCEPTWINSHIFTS` | `0` | `1` o `0`. Para portátiles cuyo `Fn+Print` envía `Win+Shift+S` | `InterceptWinShiftS` |
| `LOCKHOTKEYS` | `0` | `1` o `0`. Los usuarios no pueden cambiar los atajos | `LockHotkeys` |
| `DISABLESAVETODISK` | `0` | `1` o `0`. Modo solo portapapeles (DLP) | `DisableSaveToDisk` |
| `DISABLEQR` | `0` | `1` o `0`. Desactiva el escáner de QR | `DisableQrScanner` |
| `ENABLEAUTOUPDATE` | `1` | `1` o `0` | `EnableAutoUpdate` |
| `AUTOUPDATEMODE` | `AutoInstall` | `AutoInstall`, `NotifyOnly`, `ManualOnly`, `Disabled` | `AutoUpdateMode` |
| `PROTECTIONPROFILE` | `0` | `0` Standard, `1` Managed Tray, `2` Maximum Resilience. Un perfil más alto también eleva `PREVENTEXIT`, `ENABLEWATCHDOG`, `PROTECTDACL` y `AUTOSTART` | `ProtectionProfile` |
| `PREVENTEXIT` | `0` | `1` o `0`. Los usuarios no pueden salir desde la bandeja | `PreventUserExit` |
| `ENABLEWATCHDOG` | `0` | `1` o `0`. El Guardian reinicia la aplicación si se finaliza | `EnableWatchdogGuardian` |
| `PROTECTDACL` | `0` | `1` o `0`. Los usuarios estándar no pueden terminar el proceso | `ProtectProcessDacl` |
| `COMPANYNAME` | vacío | Texto que se muestra como marca y en el token `{company}` | `CompanyName` |
| `SUPPORTLABEL` | vacío | Texto del botón de acceso rápido | `CustomSupportLabel` |
| `SUPPORTURL` | vacío | Enlace `https:`, `http:` o `mailto:` de ese botón | `CustomSupportUrl` |

El paquete también declara `GUARDIANTASK`, pero nada lo lee: la tarea programada del Guardian siempre se registra. Los detalles de las opciones de protección están en [Empresas](Despliegue-Corporativo-Intune-y-ADMX#perfiles-de-protección).

### Tus opciones se recuerdan al actualizar

Desde 1.2.7, el MSI conserva las opciones que elegiste al instalar.

- Cada propiedad se guarda en `HKLM\Software\AtlasScreenShot\Defaults`.
- Una actualización o reinstalación que no indica una propiedad **conserva** el valor guardado. Esto incluye las actualizaciones silenciosas, que ejecutan `msiexec` sin propiedades.
- Un valor indicado en la línea de comandos **prevalece** y se guarda.
- El valor predeterminado de la tabla se aplica solo cuando no existe ninguno de los dos.
- Antes de 1.2.7, cada actualización devolvía todas las opciones a sus valores predeterminados.

El instalador 1.2.7 lee los mismos valores del registro, así que también recoge las opciones de una instalación 1.2.6 existente.

Para cambiar una opción más adelante, ejecuta de nuevo el MSI con el valor nuevo, por ejemplo `msiexec /i Atlas-ScreenShot-1.2.7-x64.msi /qn /norestart THEME=Light`. Un valor vacío en la línea de comandos no borra uno guardado: borra las opciones de texto (`COMPANYNAME`, `SUPPORTLABEL`, `SUPPORTURL`) en el registro, o desinstala primero.

> [!NOTE]
> El script envoltorio de Intune `Install-AtlasScreenShot.ps1` pasa 17 propiedades en cada ejecución (idioma, tema, acento, modo de captura, retraso, flujo, calidad JPEG, inicio con Windows, opciones de PrintScreen, perfil de protección, bandeja, y los interruptores de guardado y QR), con sus propios valores predeterminados cuando no indicas un parámetro. Esos valores siempre prevalecen sobre los guardados. Para conservar las opciones guardadas al actualizar, llama a `msiexec` sin ellas. Lo mismo vale para los argumentos de línea de comandos de una aplicación de línea de negocio de Intune. Las propiedades de texto (`COMPANYNAME`, `SUPPORTLABEL`, `SUPPORTURL`) solo se pasan cuando les das un valor.

### Después de una instalación silenciosa

Si `AUTOSTART=1` (el valor predeterminado), la aplicación se inicia **oculta en la bandeja** para cada usuario con sesión iniciada en aproximadamente un minuto.

Cómo funciona: la instalación registra la hora de la instalación en `HKLM\Software\AtlasScreenShot\LastSetupUtcTicks`. La tarea programada del Guardian (`\AtlasScreenShot\AtlasScreenShot-Guardian`, registrada por el MSI) se ejecuta al iniciar sesión y cada minuto para cada usuario. Cuando detecta una instalación más reciente que la última que gestionó para ese usuario, y con menos de 12 horas, inicia `AtlasScreenShot.exe --background` una vez, salvo que la aplicación ya esté en marcha. Un usuario que inicia sesión pasadas 12 horas desde la instalación obtiene la aplicación con el inicio normal con Windows.

Con `AUTOSTART=0` la aplicación no se inicia sola. Los usuarios la abren desde el menú Inicio.

La instalación silenciosa también agrega el acceso directo del escritorio. En el asistente puedes desmarcar esa opción.

### Desinstalación silenciosa

```text
msiexec /x Atlas-ScreenShot-1.2.7-x64.msi /qn /norestart
```

También puedes usar el código de producto en lugar del archivo MSI. El código puede cambiar de una versión a otra, así que búscalo:

```powershell
$app = Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*','HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*' -ErrorAction SilentlyContinue |
  Where-Object DisplayName -eq 'Atlas ScreenShot' | Select-Object -First 1
msiexec /x $app.PSChildName /qn /norestart
```

La desinstalación cierra la aplicación y elimina las tareas programadas del Guardian y del Updater. Tu `settings.json` no se toca.

### Scripts de Intune

La carpeta [`packaging/intune`](https://github.com/sesantanajr/Atlas-ScreenShot/tree/main/packaging/intune) contiene scripts listos para usar: `Install-AtlasScreenShot.ps1` y `Uninstall-AtlasScreenShot.ps1` envuelven `msiexec /qn` y `msiexec /x`, y los demás se encargan de la detección, las comprobaciones de estado, la remediación y la tarea del Guardian. Se describen en [Empresas](Despliegue-Corporativo-Intune-y-ADMX#opciones-de-despliegue-con-intune). El script de desinstalación también borra `HKLM\Software\AtlasScreenShot`, así que una instalación posterior vuelve a empezar desde los valores predeterminados.

### Instalación y desinstalación por usuario

Para la copia portable (sin MSI, sin permisos de administrador):

| Comando | Qué hace |
| --- | --- |
| `AtlasScreenShot.exe --install --silent` | Copia `AtlasScreenShot.exe` y `AtlasGuardian.exe` a `%LOCALAPPDATA%\Programs\Atlas ScreenShot`, agrega un acceso directo en el menú Inicio y una entrada en Configuración › Aplicaciones, y activa el inicio con Windows, el reemplazo de PrintScreen y las actualizaciones automáticas (salvo que una directiva los bloquee). No muestra ventana, no abre la aplicación y no agrega acceso directo en el escritorio. Código de salida `1` si falla |
| `AtlasScreenShot.exe --uninstall` | Cierra la aplicación y elimina la entrada de inicio, la entrada de Configuración › Aplicaciones y los accesos directos. La carpeta se borra unos dos segundos después. Tu `settings.json` se queda. Código de salida `1` cuando está bloqueado: con `PreventUserExit` activo, solo un administrador puede ejecutarlo |

La entrada de Configuración › Aplicaciones usa `AtlasScreenShot.exe --uninstall --silent` como comando de desinstalación silenciosa. Si la copia se ejecuta desde `Program Files` (una instalación MSI), `--install` no copia nada. Usa `msiexec /x` para quitar una instalación MSI.

---

| Anterior | Inicio | Siguiente |
| :--- | :---: | ---: |
| [← Atajos y configuración](Atajos-Configuracion-y-Actualizaciones) | [Inicio de la wiki](Inicio-ES) | [Empresas: Intune y ADMX →](Despliegue-Corporativo-Intune-y-ADMX) |
