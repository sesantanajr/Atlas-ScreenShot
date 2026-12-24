<p align="center">
  <a href="Updates-and-Silent-Install">🇺🇸 English</a> · <a href="Atualizacoes-e-Instalacao-Silenciosa">🇧🇷 Português (Brasil)</a> · <strong>🇪🇸 Español</strong>
</p>

> [Manual](Inicio-ES) › **Actualizaciones e instalación silenciosa**

# Actualizaciones e instalación silenciosa

Atlas se actualiza solo, sin ventanas ni preguntas. No tienes que hacer nada.

## Cómo funciona

1. Una vez al día, Atlas pregunta a GitHub si hay una versión nueva. No se envía nada sobre ti.
2. Si la hay, espera a que no haya abiertos una captura, un editor ni una imagen fijada.
3. El paquete se descarga por HTTPS y se comprueba. Si no es idéntico al publicado, se descarta.
4. Atlas se cierra, se actualiza y vuelve a la bandeja en pocos segundos. Las capturas recientes se conservan. Solo al salir de la 2.0.0, y solo esa vez, puede tardar unos dos minutos en equipos con muchos programas abiertos.

Si la instalación falla, la versión anterior sigue funcionando, y Atlas lo intenta de nuevo más tarde. Para saber el motivo, haz clic en **Actualizar ahora** en la página **Actualizaciones**.

![Página de actualizaciones](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/es-ES/updates.png)

### Elegir el comportamiento

En **Actualizaciones › Cuando haya una versión nueva**:

| Opción | Qué hace |
| --- | --- |
| **Instalar en silencio** | Busca e instala (predeterminado) |
| **Solo avisar** | Busca y muestra un aviso. Tú decides cuándo instalar |
| **Solo cuando yo verifique** | Solo busca cuando haces clic en **Verificar ahora** |
| **Nunca buscar** | No busca. Úsalo cuando otra herramienta actualiza el equipo |

## De la versión 1.x a la 2

La versión antigua encuentra e instala la nueva. Preferencias, atajos y directivas se conservan. Solo de la 1.2.3 a la 1.2.6, con instalador, [las preferencias pueden volver a los valores predeterminados](Solucion-de-Problemas-y-FAQ#mis-preferencias-volvieron-a-los-valores-predeterminados) una última vez.

| Versión instalada | Qué esperar |
| --- | --- |
| **1.2.7**, instalador | Silenciosa |
| **1.2.1 a 1.2.6**, instalador | Windows pide el permiso de un administrador una última vez |
| **1.1.0 y 1.2.0**, instalador | Haz clic en **Buscar actualizaciones ahora**, en la pestaña Sistema, o instala el MSI encima |
| **1.1.0 o posterior**, portátil | Silenciosa |
| **1.0.0** | No se actualiza sola: instala el MSI encima |

> [!IMPORTANT]
> Hasta la 1.2.6, si se rechaza el permiso o nadie responde, la versión antigua no vuelve a pedirlo. En ese caso, haz clic en **Buscar actualizaciones ahora** o instala el MSI encima.

## Instalación silenciosa

En una terminal de administrador, o como sistema:

```powershell
msiexec /i Atlas-ScreenShot-2.0.2-x64.msi /qn /norestart
```

Atlas se abre en la bandeja, para quien tenga la sesión iniciada, en cuanto termina la instalación. Si algo falla, repítelo con `/l*v instalacion.log` para obtener un registro.

En PowerShell, ese comando vuelve antes del final. Para esperar, ver el código de salida y dejar Atlas configurado:

```powershell
(Start-Process msiexec.exe -Wait -PassThru -ArgumentList '/i Atlas-ScreenShot-2.0.2-x64.msi /qn /norestart THEME=Dark DEFAULTLANG=es-ES COMPANYNAME="Contoso España"').ExitCode
```

El código `0` significa éxito. El `3010` también, y dice que falta reiniciar Windows. El instalador nunca lo reinicia por su cuenta.

La instalación cierra Atlas y lo abre de nuevo. Otro programa que esté leyendo un archivo de Atlas en ese momento, como un script o un inventario, sigue abierto. Windows solo cierra programas que saben volver solos, y los abre de nuevo.

Si ese programa no suelta el archivo, el código es `3010`: la versión nueva está instalada, y la anterior sigue en uso hasta que alguien **reinicie** Windows. Apagar y encender puede no bastar. Atlas lo dice en la página **Actualizaciones**, y no hace falta instalar otra vez. Cuando Atlas se actualiza solo, espera hasta diez minutos al otro programa antes de empezar.

**Al salir de la 1.x es distinto**, porque la versión antigua ya no se abre después del cambio: la instalación silenciosa cierra a quien esté leyendo. Windows solo permite cerrar programas de la misma sesión. Si instala Intune o la tarea de Atlas, que trabajan como sistema, un programa abierto por la persona se queda. Si no suelta el archivo, el código es `3010`, y Atlas solo se abre después de reiniciar Windows.

### Opciones del instalador

Son **valores iniciales** para quien usa Atlas por primera vez en el equipo; cada persona puede cambiarlos después. El idioma que alguien elige en las páginas de la instalación también vale para esa persona. Para imponer un valor, usa [directivas](Despliegue-Corporativo-Intune-y-ADMX).

| Opción | Predeterminado | Valores |
| --- | --- | --- |
| `AUTOSTART` | `1` | Abrir con Windows |
| `REPLACEPRINTSCREEN` | `1` | Capturar con `Impr Pant` |
| `FORCEPRINTSCREEN` | `0` | `Impr Pant` siempre captura |
| `INTERCEPTWINSHIFTS` | `0` | Capturar también con `Win+Mayús+S` |
| `CAPTUREMODE` | `Region` | `Region`, `Window`, `Monitor`, `FullScreen`, `Freeform`, `Circular` |
| `WORKFLOW` | `Annotate` | `Annotate`, `QuickCopy`, `QuickSaveAndCopy`, `OpenStudio` |
| `DELAYSECONDS` | `0` | `0` a `30` |
| `JPEGQUALITY` | `94` | `50` a `100` |
| `DEFAULTLANG` | `Auto` | `Auto`, `pt-BR`, `en-US`, `es-ES` |
| `THEME` | `System` | `System`, `Light`, `Dark` |
| `ACCENT` | `4F6BF6` | Color en hexadecimal, sin `#` |
| `TRAYCLICKACTION` | `StartCapture` | `StartCapture`, `OpenHub`, `QuickOcr`, `RepeatLastRegion` |
| `ALWAYSSHOWTRAY` | `1` | Icono siempre visible |
| `DISABLESAVETODISK` | `0` | Solo portapapeles |
| `DISABLEQR` | `0` | Sin lectura de códigos |
| `ENABLEAUTOUPDATE` | `1` | Buscar actualizaciones |
| `AUTOUPDATEMODE` | `AutoInstall` | `AutoInstall`, `NotifyOnly`, `ManualOnly`, `Disabled` |
| `PROTECTIONPROFILE` | `0` | `0`, `1` o `2`. Consulta los [perfiles de protección](Despliegue-Corporativo-Intune-y-ADMX#mantener-atlas-siempre-activo) |
| `PREVENTEXIT` | `0` | Impedir salir |
| `ENABLEWATCHDOG` | `0` | Reabrir si se cierra |
| `PROTECTDACL` | `0` | Dificultar que se finalice la tarea |
| `COMPANYNAME` | vacío | Nombre de la empresa |
| `SUPPORTLABEL` | vacío | Texto del botón de soporte |
| `SUPPORTURL` | vacío | Dirección del botón: `https:`, `http:` o `mailto:` |
| `GUARDIANTASK` | `1` | `0` no crea la tarea que abre Atlas cuando alguien inicia sesión |

Si no se indica otra cosa, `1` activa y `0` desactiva. El instalador **recuerda las opciones**: una actualización conserva lo elegido antes, y solo cambia lo que esté en la línea de comandos.

`DISABLESAVETODISK` y `DISABLEQR` son la excepción: valen para todos en el equipo, y nadie las cambia en el programa. `LOCKHOTKEYS`, de la 1.x, todavía se acepta, pero no bloquea nada: para eso, usa la directiva **Bloquear todos los atajos**.

### Desinstalar

```powershell
msiexec /x Atlas-ScreenShot-2.0.2-x64.msi /qn /norestart
```

## Sin administrador

La copia portátil también se instala por línea de comandos, solo para la persona con la sesión iniciada:

```powershell
.\AtlasScreenShot.exe --install --silent
```

```powershell
.\AtlasScreenShot.exe --uninstall
```

## Línea de comandos

| Comando | Qué hace |
| --- | --- |
| `--capture` | Captura ahora. Acepta un modo: `--capture Window` |
| `--background` | Abre solo el icono junto al reloj |
| `--update` | Busca e instala una versión nueva. Con `--silent`, sin ventanas |
| `--status` | Muestra un diagnóstico en JSON |
| `--quit` | Cierra Atlas |
| `--language pt-BR` | Cambia el idioma de Atlas para quien lo ejecuta: `es-ES`, `pt-BR`, `en-US` o `Auto` |
| `--start-with-windows on` | Activa (`on`) o desactiva (`off`) el inicio con Windows para quien lo ejecuta |
| `--version` | Muestra la versión |
| `--help` | Muestra esta lista |

---

| Anterior | Inicio | Siguiente |
| :--- | :---: | ---: |
| [← Atajos y preferencias](Atajos-Configuracion-y-Actualizaciones) | [Manual](Inicio-ES) | [Corporativo: Intune y ADMX →](Despliegue-Corporativo-Intune-y-ADMX) |
