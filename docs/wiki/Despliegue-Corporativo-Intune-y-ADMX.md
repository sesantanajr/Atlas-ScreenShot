<p align="center">
  <a href="Enterprise-Intune-and-ADMX-Policies">🇺🇸 English</a> · <a href="Implantacao-Corporativa-Intune-e-ADMX">🇧🇷 Português (Brasil)</a> · <strong>🇪🇸 Español</strong>
</p>

> [Inicio de la wiki](Inicio-ES) › **Empresas: Intune y directivas ADMX**

# Empresas: Intune y directivas ADMX

Despliega Atlas ScreenShot en muchos equipos, configúralo y bloquea lo que necesites. Todo lo de aquí funciona con Intune, con directivas de grupo o con cualquier herramienta capaz de instalar un MSI y escribir valores del registro.

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.7/Atlas-ScreenShot-1.2.7-x64.msi">
    <img src="https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/assets/download-msi-es.svg" alt="Descargar MSI 1.2.7" height="54">
  </a>
  &nbsp;&nbsp;
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.7/Atlas-ScreenShot-1.2.7-admx-policies.zip">
    <img src="https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/assets/download-admx-es.svg" alt="Descargar ADMX 1.2.7 (ZIP con 49 directivas)" height="54">
  </a>
</p>

![Personalización corporativa y directivas activas](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/corporate-branding.png)

## Qué incluye

| Pieza | Qué es |
| --- | --- |
| MSI | Instalación para todo el equipo en `C:\Program Files\Atlas ScreenShot`. Autocontenido: no hay que desplegar .NET. Funciona con instalación silenciosa y con las opciones de [Actualizaciones e instalación silenciosa](Actualizaciones-e-Instalacion-Silenciosa#instalación-silenciosa) |
| Plantillas ADMX | 49 directivas en 7 categorías, en inglés, portugués y español. Revisión 1.26 |
| Tarea del actualizador | Actualizaciones silenciosas sin UAC, como SYSTEM, para instalaciones MSI. Consulta [Actualizaciones e instalación silenciosa](Actualizaciones-e-Instalacion-Silenciosa) |
| Guardian | `AtlasGuardian.exe`, un pequeño acompañante que vuelve a abrir la aplicación si alguien la finaliza, más una tarea programada que inicia la aplicación al iniciar sesión |
| Scripts de Intune | Scripts de instalación, desinstalación, detección, comprobación de estado, remediación y tarea del Guardian en [`packaging/intune`](https://github.com/sesantanajr/Atlas-ScreenShot/tree/main/packaging/intune) |

La página de la versión también incluye `SHA256SUMS.txt` y una atestación de compilación. Consulta [Primeros pasos](Instalacion-y-Primeros-Pasos#comprobar-la-descarga-opcional).

## Cómo se resuelven los ajustes

Atlas lee los ajustes de varios sitios. Cuando dos no coinciden, gana el de más arriba:

| Orden | Fuente | Dónde | Notas |
| --- | --- | --- | --- |
| 1 | Directiva del equipo | `HKLM\Software\Policies\AtlasScreenShot` | Prevalece sobre todo |
| 2 | Directiva del usuario | `HKCU\Software\Policies\AtlasScreenShot` | Se usa solo para los ajustes que la directiva del equipo no define |
| 3 | Los ajustes del propio usuario | `%APPDATA%\AtlasScreenShot\settings.json` | Lo que los usuarios cambian en la aplicación |
| 4 | Valores predeterminados del MSI | `HKLM\Software\AtlasScreenShot\Defaults` | El punto de partida de un usuario que todavía no tiene `settings.json`. Los escriben las propiedades del MSI |
| 5 | Valores predeterminados integrados | En la aplicación | Se usan cuando nada de lo anterior define un valor |

Las directivas se leen cada 5 segundos mientras la aplicación está en marcha. Un cambio desde Intune o con `gpupdate /force` se aplica sin reiniciar.

Dos cosas que conviene saber:

- Los valores predeterminados del MSI **no** son una directiva. Se copian a los primeros ajustes de un usuario nuevo. Después mandan las elecciones del propio usuario. Para imponer un valor, usa una directiva.
- El atajo de captura principal son dos valores de directiva (el preajuste y el texto personalizado). Un valor del equipo para cualquiera de los dos reemplaza los dos valores del usuario.

### Modo de aplicación

Define `PolicyEnforcementMode` (en la raíz del árbol ADMX) para decidir qué significa una directiva para el usuario:

| Valor | Nombre | Qué ocurre |
| --- | --- | --- |
| `0` | Obligatorio (predeterminado) | Todas las directivas configuradas quedan bloqueadas. El ajuste muestra el aviso "Administrado por tu organización" y no se puede cambiar |
| `1` | Valores iniciales | Las directivas son solo valores de partida. Los usuarios pueden cambiarlos después |
| `2` | Obligatorio con interfaz bloqueada (quiosco) | Igual que `0`, y se oculta la barra de navegación: los usuarios solo ven la página de inicio. El menú de la bandeja pierde Configuración y Buscar Actualizaciones. Solo se aplica mientras haya al menos una directiva activa |

Incluso en el modo de valores iniciales, lo siguiente siempre se impone, porque protege la propia aplicación: el atajo principal (y su preajuste), Reemplazar PrintScreen, la compatibilidad extendida de PrintScreen, Forzar PrintScreen, Interceptar Win+Shift+S, Bloquear atajos, los 11 atajos secundarios, el perfil de protección, Impedir la salida, el watchdog y la DACL del proceso.

## Opciones de despliegue con Intune

### Opción 1: MSI de línea de negocio

La forma más rápida.

1. Descarga `Atlas-ScreenShot-1.2.7-x64.msi` desde la [página de la versión](https://github.com/sesantanajr/Atlas-ScreenShot/releases/tag/v1.2.7).
2. En el centro de administración de Intune: **Aplicaciones › Windows › Agregar › Aplicación de línea de negocio**. Sube el MSI.
3. Define los **argumentos de línea de comandos**. Ejemplo:
   ```text
   /qn /norestart PROTECTIONPROFILE=2 FORCEPRINTSCREEN=1 INTERCEPTWINSHIFTS=1 DEFAULTLANG=es-ES THEME=Dark COMPANYNAME="Contoso" SUPPORTLABEL="Soporte TI" SUPPORTURL="https://soporte.contoso.com"
   ```
4. Asígnala a los equipos como **Obligatoria**.

Las propiedades están en [Actualizaciones e instalación silenciosa](Actualizaciones-e-Instalacion-Silenciosa#propiedades-públicas). Las actualizaciones de Intune ejecutan la misma línea de comandos. Deja solo las opciones que realmente quieras imponer, porque lo que está en la línea de comandos prevalece sobre las opciones recordadas de la primera instalación.

### Opción 2: aplicación Win32 con el script envoltorio

Úsala cuando quieras Autopilot, dependencias o reglas de detección. Pon el MSI, `Install-AtlasScreenShot.ps1` y `Uninstall-AtlasScreenShot.ps1` en una misma carpeta y empaquétala con `IntuneWinAppUtil.exe`.

| Campo | Valor |
| --- | --- |
| Comando de instalación | `powershell.exe -ExecutionPolicy Bypass -File Install-AtlasScreenShot.ps1 -Language es-ES -Theme Dark -CompanyName "Contoso"` |
| Comando de desinstalación | `powershell.exe -ExecutionPolicy Bypass -File Uninstall-AtlasScreenShot.ps1` |
| Comportamiento de instalación | Sistema |
| Regla de detección | `Detect-AtlasScreenShot.ps1`, o el código de producto del MSI, o el archivo `C:\Program Files\Atlas ScreenShot\AtlasScreenShot.exe` |

Qué hacen los scripts:

| Script | Función |
| --- | --- |
| `Install-AtlasScreenShot.ps1` | Ejecuta `msiexec /i /qn /norestart` con 17 propiedades (parámetros como `-Language`, `-Theme`, `-Accent`, `-ProtectionProfile`, `-CompanyName`). Después inicia la tarea del Guardian para que la aplicación aparezca sin reiniciar. Registro: `%ProgramData%\Microsoft\IntuneManagementExtension\Logs\AtlasScreenShot-Install.log` |
| `Uninstall-AtlasScreenShot.ps1` | Activa el modo de mantenimiento para que el Guardian no reinicie la aplicación, elimina las tareas del Guardian, cierra la aplicación, busca el código de producto en las claves de desinstalación del registro y ejecuta `msiexec /x /qn /norestart`. Después borra `HKLM\Software\AtlasScreenShot` |
| `Detect-AtlasScreenShot.ps1` | Regla de detección. Comprueba que la aplicación esté instalada y, como mínimo, en `-MinVersion` (1.2.7 de forma predeterminada. Intune ejecuta los scripts de detección sin parámetros: para aceptar instalaciones anteriores, cambia el valor predeterminado en el propio script) |

> [!NOTE]
> El script envoltorio pasa sus propios valores predeterminados en cada ejecución, de modo que anula las opciones recordadas por el MSI. Úsalo para la primera instalación o dale los mismos parámetros cada vez. Para actualizar, el actualizador silencioso (más abajo) o un simple `msiexec /i` conserva las opciones guardadas.

### Remediaciones de Intune

Usa una remediación para comprobar el estado del parque de equipos y para actualizar los equipos que no llegan a GitHub con frecuencia, o para forzar una actualización ahora.

1. **Dispositivos › Scripts y remediaciones › Remediaciones › Crear**.
2. Script de detección: `Detect-AtlasScreenShotHealth.ps1`. Ejecuta `AtlasScreenShot.exe --status`, lee el JSON y comprueba la versión (`-MinVersion`, 1.2.7 de forma predeterminada).
3. Script de remediación: `Remediate-AtlasScreenShot.ps1`. Ejecuta `AtlasScreenShot.exe --update --silent`, compara la versión antes y después, e inicia la tarea del Guardian.
4. Ejecútalos con el host de PowerShell de **64 bits**, en el contexto **Sistema**.

Las actualizaciones por remediación se registran en `C:\Windows\System32\config\systemprofile\AppData\Local\AtlasScreenShot\Logs`, y el resultado está en `HKLM\Software\AtlasScreenShot\Updater`.

### Script de plataforma para la tarea del Guardian

El MSI ya registra `\AtlasScreenShot\AtlasScreenShot-Guardian`. Usa `Register-AtlasGuardianScheduledTask.ps1` (**Dispositivos › Scripts y remediaciones › Scripts de plataforma**, 64 bits, Sistema) solo para repararla o para prepararla en un despliegue portable. También define el reinicio ante fallos (`RestartCount` 999, cada minuto). Ejecútalo con `-Unregister` para quitar la tarea.

## Importar las plantillas ADMX

Descarga `Atlas-ScreenShot-1.2.7-admx-policies.zip`. Contiene la carpeta `admx` (`AtlasScreenShot.admx` y el `AtlasScreenShot.adml` de los tres idiomas), los scripts de Intune y las dos guías. El MSI también copia las plantillas a `C:\Program Files\Atlas ScreenShot\Policies`.

| Herramienta | Pasos |
| --- | --- |
| Intune | **Dispositivos › Administrar dispositivos › Configuración › Importar ADMX › Importar**. Sube `AtlasScreenShot.admx` y `en-US\AtlasScreenShot.adml`. Después crea un perfil: **Windows 10 y posterior › Plantillas › Plantillas administrativas importadas** y abre **Atlas ScreenShot (Jornada 365)** |
| Directiva de grupo (dominio) | Copia `AtlasScreenShot.admx` a `\\<dominio>\SYSVOL\<dominio>\Policies\PolicyDefinitions` y los archivos `.adml` a las carpetas de idioma correspondientes (`en-US`, `pt-BR`, `es-ES`) |
| Directiva de grupo (un equipo) | Copia a `C:\Windows\PolicyDefinitions` y a sus carpetas de idioma |

Las directivas están disponibles para el equipo y para el usuario, y se guardan en `Software\Policies\AtlasScreenShot`. Una directiva booleana escribe `1` cuando está habilitada y `0` cuando está deshabilitada. No configurada elimina el valor y vuelve a aplicarse la elección del usuario.

> [!IMPORTANT]
> El actualizador silencioso se ejecuta como SYSTEM y lee solo la parte del **equipo** (HKLM). Define las directivas de actualización (`EnableAutoUpdate`, `AutoUpdateMode`, `UpdateCheckIntervalHours`, `CustomUpdateUrl`) como directivas de equipo.

## Catálogo de directivas

La referencia completa del registro, con cada nombre de valor y su tipo, está en la [guía de directivas de grupo](https://github.com/sesantanajr/Atlas-ScreenShot/blob/main/docs/GROUP-POLICY-ADMX.md). Esto es el resumen. Los nombres en `código` son nombres de valores del registro.

### Captura y Atajos

| Directiva | Valores y notas |
| --- | --- |
| Reemplazar la tecla PrintScreen predeterminada de Windows | `ReplacePrintScreen` |
| Atajo de captura principal | `PrimaryPrintHotkeyPreset`: `PrintScreen`, `Fn+PrintScreen`, `Ctrl+Shift+S`, `Ctrl+Shift+P`, `F12`, `F10`, `Alt+PrintScreen`, `Ctrl+PrintScreen`, `Shift+PrintScreen` o `Custom`. Con `Custom`, `PrimaryPrintHotkey` contiene el texto, por ejemplo `Ctrl+Alt+K` |
| Atajos secundarios por modo de captura | `RegionHotkey`, `CircularHotkey`, `FreeformHotkey`, `RepeatLastRegionHotkey`, `WindowHotkey`, `MonitorHotkey`, `FullScreenHotkey`, `DelayedCaptureHotkey`, `QuickOcrHotkey`, `ColorPickerHotkey`, `OpenAppHotkey` |
| Modo de captura predeterminado | `DefaultCaptureMode`: `Region`, `Circular`, `Window`, `Monitor`, `FullScreen`, `Freeform` |
| Retraso de captura predeterminado | `DefaultDelaySeconds`: de 0 a 30 |
| Flujo posterior a la captura predeterminado | `PostCaptureWorkflow`: `Annotate`, `QuickCopy`, `QuickSaveAndCopy`, `OpenStudio` |
| Compatibilidad extendida de PrintScreen en portátiles | `AllowPrintScreenFallbacks` (`Fn+Print`, `Shift+Print`) |
| Forzar PrintScreen | `ForcePrintScreenKey` |
| Interceptar Win+Shift+S | `InterceptWinShiftS`, para portátiles cuyo `Fn+Print` envía `Win+Shift+S` |
| Bloquear todos los atajos | `LockHotkeys`. Los usuarios no pueden editar ningún atajo |

### Apariencia e Idioma

| Directiva | Valores y notas |
| --- | --- |
| Tema | `AppThemeMode`: `System`, `Dark`, `Light` |
| Color de acento | `ThemeAccentPreset`: uno de diez colores (`#3B82F6`, `#06B6D4`, `#D99B26`, `#10B981`, `#8B5CF6`, `#EF4444`, `#F43F5E`, `#6366F1`, `#F97316`, `#64748B`). `ThemeAccentColor` acepta cualquier `#RRGGBB` |
| Idioma de la interfaz | `AppLanguage`: `Auto`, `pt-BR`, `es-ES`, `en-US` |
| Fondo Studio predeterminado | `DefaultStudioBackdrop`: `None`, `Obsidian`, `Aurora`, `Oceanic`, `Emerald`, `Sunset`, `Slate` |
| Lupa, guías de alineación, sonido de captura | `ShowMagnifierLoupe`, `ShowCrosshairGuides`, `PlayCaptureSound` |

### Inicio y Almacenamiento

| Directiva | Valores y notas |
| --- | --- |
| Iniciar con Windows | `StartWithWindows` |
| Copiar las capturas al portapapeles | `AutoCopyToClipboard` |
| Guardar las capturas en disco | `AutoSaveCaptures` |
| Carpeta de guardado | `DefaultSaveFolder`. Funcionan variables de entorno como `%OneDriveCommercial%` |
| Formato de imagen | `DefaultImageFormat`: `PNG`, `WEBP`, `JPEG`, `BMP` |
| Patrón de nombre de archivo | `DefaultFileNamePattern`. Tokens `{company}`, `{user}`, `{machine}`, `{date}`, `{time}`, `{seq}` |
| Calidad de WebP y JPEG | `JpegQuality`: de 50 a 100 (94 de forma predeterminada) |

### Anotaciones y Gobernanza

| Directiva | Valores y notas |
| --- | --- |
| Desactivar el OCR | `DisableOcr`. Quita los botones de OCR, el atajo y la entrada de la bandeja |
| Desactivar el escáner de QR y códigos de barras | `DisableQrScanner` |
| Desactivar fijar en pantalla | `DisablePinToScreen` |
| Desactivar el guardado en disco (DLP) | `DisableSaveToDisk`. Consulta [Prevención de pérdida de datos y marca de agua](#prevención-de-pérdida-de-datos-y-marca-de-agua) |
| Imponer marca de agua | `EnforceWatermark`, con `WatermarkTemplate` (predeterminada `{user} · {machine} · {date} {time}`) |
| Tamaño del historial de capturas | `MaxHistoryItems`: de 0 a 100 (24 de forma predeterminada) |
| Primer número de paso | `DefaultStepStartNumber`: de 1 a 999 |
| Estilo de anotación | `DefaultStrokeColor` (`#RRGGBB`), `DefaultStrokeThickness` (de 1 a 12), `BeautyFrameByDefault` |
| Valores de ocultación | `BlurStrength` (de 4 a 28), `DimOpacityPercent` (de 20 a 85) |

### Actualizaciones Automáticas (GitHub)

| Directiva | Valores y notas |
| --- | --- |
| Habilitar actualizaciones automáticas | `EnableAutoUpdate`. Si está desactivada, también fuerza el modo `Disabled` |
| Comportamiento de actualización | `AutoUpdateMode`: `AutoInstall`, `NotifyOnly`, `ManualOnly`, `Disabled` |
| Intervalo de comprobación | `UpdateCheckIntervalHours`: de 1 a 720 (24 de forma predeterminada) |
| Fuente de actualización | `CustomUpdateUrl`: `owner/repo` o una URL HTTPS. Consulta [Actualizaciones e instalación silenciosa](Actualizaciones-e-Instalacion-Silenciosa#ajustes-de-actualización) |

### Seguridad y Persistencia (Anti-Cierre)

| Directiva | Valores y notas |
| --- | --- |
| Perfil de protección | `ProtectionProfile`: 0, 1 o 2. Consulta [Perfiles de protección](#perfiles-de-protección) |
| Impedir que los usuarios salgan | `PreventUserExit` |
| Watchdog Guardian | `EnableWatchdogGuardian` |
| DACL del proceso | `ProtectProcessDacl` |
| Icono de la bandeja siempre visible | `AlwaysShowTrayIcon`. Mantiene el icono fuera del menú de iconos ocultos |

### Personalización Corporativa y Marca

| Directiva | Valores y notas |
| --- | --- |
| Marca de la empresa | `CompanyName`, `CustomAppSubtitle`, `CustomLogoPath`. Consulta [Personalización de marca](#personalización-de-marca) |
| Enlace de soporte TI | `CustomSupportLabel`, `CustomSupportUrl` (`https:`, `http:` o `mailto:`) |
| Acción del clic en la bandeja | `TrayClickAction`: `StartCapture`, `OpenHub`, `QuickOcr`, `RepeatLastRegion` |
| Ocultar los ajustes de actualización | `HideUpdateSettings`. La pestaña Sistema muestra "Actualizaciones gestionadas por tu organización" |
| Ocultar la pestaña Acerca de | `HideAboutSection` |

## Perfiles de protección

Un único ajuste, `ProtectionProfile`, activa un conjunto de protecciones. Los perfiles más altos incluyen los más bajos.

| Perfil | Nombre en la directiva | Qué hace |
| --- | --- | --- |
| `0` | Standard | Nada adicional. Los usuarios pueden salir de la aplicación |
| `1` | Managed Tray | Los usuarios no pueden salir: el menú de la bandeja muestra "Protegido por directiva corporativa" en lugar de Salir, y cerrar la ventana la envía a la bandeja. La aplicación se inicia con Windows y el icono de la bandeja permanece visible. `AtlasScreenShot.exe --quit` y `--uninstall` se rechazan salvo que se ejecuten con permisos elevados |
| `2` | Maximum Resilience | El perfil 1, más el **watchdog** (`AtlasGuardian.exe` reinicia la aplicación en menos de un segundo si se finaliza) y la **DACL del proceso** (los usuarios estándar pierden el derecho a terminar o suspender el proceso) |

Detalles:

- **Guardian.** Se ejecuta separado de la aplicación (fuera de su objeto de trabajo), así que finalizar el árbol de procesos de la aplicación no finaliza al Guardian. Si la aplicación sigue cayendo, el Guardian frena en lugar de entrar en bucle: como máximo 8 reinicios en 5 minutos y después una pausa creciente de hasta 5 minutos. Los eventos van a `%LOCALAPPDATA%\AtlasScreenShot\Logs\resilience.log`.
- **DACL.** Solo se restringe a los usuarios estándar. SYSTEM y los administradores conservan el acceso total, así que herramientas como el agente de Intune y los administradores aún pueden detener el proceso.
- **Paradas autorizadas.** El apagado de Windows, el cierre de sesión y la instalación del MSI no se tratan como ataques. El Guardian se pausa mientras se ejecuta una instalación.
- **Ajustes individuales.** `PreventUserExit`, `EnableWatchdogGuardian` y `ProtectProcessDacl` se pueden definir uno por uno, y una directiva individual prevalece sobre el perfil. Habilitar `PreventUserExit`, sin perfil o con el perfil 2, también activa el watchdog y la DACL. Elige el perfil 1 para mantenerlo sin el Guardian.
- **Las propiedades del MSI** `PROTECTIONPROFILE`, `PREVENTEXIT`, `ENABLEWATCHDOG` y `PROTECTDACL` solo definen los valores iniciales, y un perfil puede subirlos pero nunca bajarlos. Usa las directivas para imponerlos.
- **Tarea programada.** El MSI siempre registra `\AtlasScreenShot\AtlasScreenShot-Guardian` (ejecuta `AtlasGuardian.exe --ensure-running` al iniciar sesión y cada minuto, para el grupo Usuarios). Con el watchdog desactivado, el Guardian termina de inmediato. La tarea también vuelve a abrir la aplicación después de una instalación.
- **Equipos compartidos.** Cada usuario con sesión iniciada tiene su propia copia de la aplicación y su propio Guardian. Solo actúan sobre su propia sesión.

## Prevención de pérdida de datos y marca de agua

`DisableSaveToDisk` convierte Atlas en una herramienta solo de portapapeles:

- El botón Guardar desaparece (barra de captura, editor, menú de fijar), y **Abrir carpeta** se oculta.
- El arrastre de miniaturas hacia otras aplicaciones queda bloqueado y **Guardar automáticamente cada captura** se fuerza a desactivado.
- Un flujo que guarda (`QuickSaveAndCopy`) pasa a solo copiar.

`EnforceWatermark` estampa cada captura con `WatermarkTemplate` (`{user}`, `{machine}`, `{date}`, `{time}`, `{company}`). Combínalo con `DisableOcr`, `DisableQrScanner` y `DisablePinToScreen` para cerrar las demás vías por las que una captura puede salir de la aplicación.

## Personalización de marca

| Valor | Regla |
| --- | --- |
| `CompanyName` | Se muestra en la cabecera y en la bandeja, y lo usa el token `{company}` de nombres de archivo y marca de agua |
| `CustomAppSubtitle` | Reemplaza la línea bajo el nombre de la aplicación |
| `CustomLogoPath` | PNG, ICO o JPG en una unidad local. Se expanden las variables de entorno. Se ignoran las rutas UNC y las direcciones `http:` y `file:`. El archivo debe existir, pesar menos de 5 MB y no estar vacío |
| `CustomSupportLabel`, `CustomSupportUrl` | Un botón de enlace en la cabecera y en la bandeja. La dirección debe empezar por `https:`, `http:` o `mailto:` |

Coloca el logotipo en una carpeta que los usuarios estándar solo puedan leer, por ejemplo `C:\ProgramData\Contoso\logo.png` con derechos de solo lectura, o `C:\Program Files\Contoso\`. Las propiedades del MSI `COMPANYNAME`, `SUPPORTLABEL` y `SUPPORTURL` definen como valores predeterminados el nombre de la empresa y el enlace de soporte. El MSI no tiene propiedad para el logotipo ni para el subtítulo: usa la directiva, o escribe tú mismo `CustomLogoPath` y `CustomAppSubtitle` en `HKLM\Software\AtlasScreenShot\Defaults`. Los usuarios también pueden definir un logotipo y un subtítulo en **Ajustes › Identidad, Bandeja y HUD**, salvo que una directiva los bloquee.

## Línea de comandos para automatizar

| Comando | Qué hace |
| --- | --- |
| `AtlasScreenShot.exe --version` | Imprime la versión |
| `AtlasScreenShot.exe --status` | Informe de estado en JSON: versión, tipo de instalación, modo de actualización, perfil de protección, número de directivas activas, estado del motor de atajos |
| `AtlasScreenShot.exe --background` | Se inicia oculta en la bandeja |
| `AtlasScreenShot.exe --capture [Region\|Circular\|Window\|Monitor\|FullScreen\|Freeform]` | Inicia una captura en la aplicación en marcha (modo predeterminado si lo omites) |
| `AtlasScreenShot.exe --update [--silent]` | Busca e instala una actualización. Consulta [Actualizaciones e instalación silenciosa](Actualizaciones-e-Instalacion-Silenciosa#comprobar-o-actualizar-a-mano) |
| `AtlasScreenShot.exe --quit` | Cierra la aplicación en marcha. Se rechaza mientras `PreventUserExit` esté activo, salvo con permisos elevados |
| `AtlasScreenShot.exe --install [--silent]` y `--uninstall` | Instalación y desinstalación por usuario. Consulta [Actualizaciones e instalación silenciosa](Actualizaciones-e-Instalacion-Silenciosa#instalación-y-desinstalación-por-usuario) |

## Límites que conviene conocer

- **No es a prueba de manipulación.** `PreventUserExit` y los perfiles detienen las salidas normales y a los usuarios normales. Los administradores, SYSTEM, el apagado y el cierre de sesión de Windows y la instalación del MSI siguen funcionando a propósito.
- **Conflictos de atajos.** Si un atajo de directiva y uno local usan las mismas teclas, gana el de la directiva. Dos atajos de directiva con las mismas teclas son un error de configuración, y gana el primero. El recuento aparece como `Conflicts` en el estado del motor de atajos de `--status` y de **Copiar Diagnóstico**.
- **Teclas que Atlas no puede prometer.** Los atajos reservados de Windows, el escritorio seguro (UAC, inicio de sesión) y las teclas que gestiona solo el firmware del portátil pueden no llegar a ninguna aplicación. Prueba cada modelo.
- **Los valores gestionados no sobrescriben los del usuario.** Una directiva bloquea un ajuste mientras se aplica. Cuando la quitas, vuelve el valor propio del usuario.

## Empieza con un piloto

Prueba primero con un grupo pequeño antes de un despliegue amplio. Las [notas de refuerzo empresarial](https://github.com/sesantanajr/Atlas-ScreenShot/blob/main/docs/ENTERPRISE-HARDENING.md) enumeran lo que se prueba antes de cada versión: atajos como usuario estándar, salida y recuperación del Guardian, actualización, espejo de actualizaciones, logotipo, idiomas, retirada de directivas. Reutiliza esa lista como lista de comprobación de tu piloto. La [guía de despliegue con Intune](https://github.com/sesantanajr/Atlas-ScreenShot/blob/main/docs/INTUNE-DEPLOYMENT.md) repite las opciones de despliegue de forma más breve.

---

| Anterior | Inicio | Siguiente |
| :--- | :---: | ---: |
| [← Actualizaciones e instalación silenciosa](Actualizaciones-e-Instalacion-Silenciosa) | [Inicio de la wiki](Inicio-ES) | [Problemas y preguntas frecuentes →](Solucion-de-Problemas-y-FAQ) |
