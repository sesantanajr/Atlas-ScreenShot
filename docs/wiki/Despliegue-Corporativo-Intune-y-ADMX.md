<p align="center">
  <a href="Enterprise-Intune-and-ADMX-Policies">🇺🇸 English</a> · <a href="Implantacao-Corporativa-Intune-e-ADMX">🇧🇷 Português (Brasil)</a> · <strong>🇪🇸 Español</strong>
</p>

> [Manual](Inicio-ES) › **Corporativo: Intune y ADMX**

# Corporativo: Intune y ADMX

Instale Atlas en muchos equipos, decida cómo funciona y manténgalo actualizado, con Intune, Directiva de grupo o cualquier herramienta que instale un MSI.

| Quiero | Vaya a |
| --- | --- |
| Instalarlo en todos los equipos | [Instalar con Intune](#instalar-con-intune) |
| Crear las directivas, con cada paso e imágenes | [Directivas: paso a paso](Directivas-Paso-a-Paso) |
| Copiar una configuración lista | [Recetas](Directivas-Paso-a-Paso#recetas) |
| Saber qué hace cada directiva | [Referencia de directivas](Referencia-de-Directivas) |
| Decidir quién actualiza Atlas | [Actualizaciones bajo control](#actualizaciones-bajo-control) |

## El camino más corto

1. En la [página de la última versión](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest), descargue el MSI y el `-admx-policies.zip`, que trae las plantillas y los scripts.
2. [Publique Atlas en Intune](#instalar-con-intune) para un grupo piloto.
3. [Importe la plantilla y cree el perfil](Directivas-Paso-a-Paso#parte-a-intune). Empiece por una [receta](Directivas-Paso-a-Paso#recetas).
4. En un equipo del piloto, [compruebe que llegó](Directivas-Paso-a-Paso#compruebe-que-llegó).
5. Amplíelo a los demás grupos.

## Versiones de Windows

Atlas funciona en Windows 10 1809 o posterior, de 64 bits, y no necesita .NET ni ningún otro componente.

| Windows | Qué esperar |
| --- | --- |
| Windows 11 24H2 o posterior | Recomendado. En 24H2, Microsoft ya terminó el soporte de las ediciones Home y Pro. El de Enterprise y Education llega hasta el 12/10/2027 |
| Windows 11 en Arm | Funciona, mediante la emulación de Windows |
| Windows 10 22H2 | Funciona. Microsoft terminó el soporte el 14/10/2025, y solo recibe correcciones quien tiene el [ESU](https://learn.microsoft.com/es-es/windows/whats-new/extended-security-updates) |

Antes de publicarse, cada versión de Atlas se instala, se actualiza, se controla con directivas y se quita en máquinas virtuales limpias de GitHub, con Windows 11 25H2 en Arm, Windows Server 2025, que tiene la misma base que Windows 11 24H2, y Windows Server 2022. Windows 10 no forma parte de esas pruebas automáticas: si su empresa todavía lo usa, incluya uno en el piloto.

## Instalar con Intune

### Aplicación Win32

Es el tipo recomendado: tiene reglas de detección, dependencias y notificaciones, y acompaña a Autopilot.

1. Cree dos carpetas, `atlas` y `listo`. En `atlas`, ponga solo el MSI y, de la carpeta `intune` del paquete, `Install-AtlasScreenShot.ps1` y `Uninstall-AtlasScreenShot.ps1`: todo lo que haya en ella va a la aplicación.
2. Genere el archivo `.intunewin` con la [herramienta de Microsoft](https://learn.microsoft.com/es-es/intune/app-management/deployment/create-win32-package):

   ```powershell
   .\IntuneWinAppUtil.exe -c .\atlas -s Install-AtlasScreenShot.ps1 -o .\listo -q
   ```

3. En el [centro de administración](https://intune.microsoft.com), vaya a **Aplicaciones › Todas las aplicaciones › Crear**, elija **Aplicación de Windows (Win32)** y suba el archivo.
4. Rellene estos campos y deje los demás como están:

   | Paso | Campo | Valor |
   | --- | --- | --- |
   | Programa | Comando de instalación | `powershell.exe -NoProfile -ExecutionPolicy Bypass -File Install-AtlasScreenShot.ps1 -Language es-ES -CompanyName "Contoso"` |
   | Programa | Comando de desinstalación | `powershell.exe -NoProfile -ExecutionPolicy Bypass -File Uninstall-AtlasScreenShot.ps1` |
   | Programa | Comportamiento de instalación | **Sistema** |
   | Programa | Comportamiento de reinicio del dispositivo | **Ninguna acción específica** |
   | Requisitos | Arquitectura del sistema operativo | 64 bits y, si la empresa tiene equipos Arm con Windows 11, ARM64 |
   | Requisitos | Sistema operativo mínimo | Windows 10 1809, o la versión mínima de su empresa |
   | Reglas de detección | Script de detección personalizado | `Detect-AtlasScreenShot.ps1` |
   | Asignaciones | Requerida | El grupo piloto |

El script de instalación solo pasa al MSI lo que usted escribe en el comando. Lo que ya estaba configurado sigue igual. El de detección acepta la versión escrita en él o una posterior, así que Atlas puede actualizarse sin que Intune lo instale otra vez. El código `3010` dice que la versión nueva está instalada y empieza a usarse [cuando Windows se reinicie](Actualizaciones-e-Instalacion-Silenciosa#instalación-silenciosa); para los scripts, ese equipo ya está al día.

> **¿Ya publicó la 2.0.0 o la 2.0.1 con estos scripts?** En ellos, la desinstalación pedida por Intune respondía que había funcionado y no quitaba nada. Genere el paquete de nuevo con los scripts de la 2.0.2.

### Aplicación de línea de negocio

Más sencillo: suba el propio MSI. Úselo cuando no necesite ninguna [opción del instalador](Actualizaciones-e-Instalacion-Silenciosa#opciones-del-instalador), porque este tipo solo acepta un argumento. El idioma, el nombre de la empresa y lo demás pueden venir de las [directivas](Directivas-Paso-a-Paso).

1. En **Aplicaciones › Todas las aplicaciones › Crear**, elija **Aplicación de línea de negocio** y suba el MSI.
2. En **Argumentos de la línea de comandos**, escriba `/qn`, para instalar sin ventanas. Atlas nunca reinicia el equipo, así que no hace falta nada más.
3. En **Omitir versión de la aplicación**, elija **Sí**, porque Atlas se actualiza solo.

**Prefiera Win32 si algún día puede querer quitar Atlas con Intune.** Con este tipo, Windows solo encuentra la versión exacta que instaló: después de que Atlas se actualiza solo, la asignación **Desinstalar** no quita nada. Si ya lo publicó así, retire las asignaciones de la aplicación y envíe `Uninstall-AtlasScreenShot.ps1` en **Dispositivos › Administrar dispositivos › Scripts y correcciones › Scripts de plataforma**, con **No** en las credenciales conectadas y en la [comprobación de firmas](https://learn.microsoft.com/es-es/intune/device-management/tools/run-powershell-scripts-windows). Después, elimine el script de Intune.

No mezcle los dos tipos en equipos que pasan por Autopilot: Microsoft [avisa](https://learn.microsoft.com/es-es/intune/device-enrollment/windows/setup-status-page) de que las instalaciones pueden fallar.

### Correcciones

Opcional. Intune comprueba cada cierto tiempo que Atlas está instalado, responde y tiene la versión mínima, y actualiza el que esté antiguo. Quien instala un Atlas que falta es la asignación **Requerida** de la aplicación, no la corrección. Y no actualiza donde **Permitir actualizaciones por Atlas** está deshabilitada. [Exige](https://learn.microsoft.com/es-es/intune/device-management/tools/deploy-remediations) una licencia de Windows Enterprise E3 o E5, Education A3 o A5, o VDA.

En **Dispositivos › Administrar dispositivos › Scripts y correcciones › Crear paquete de script**, suba `Detect-AtlasScreenShotHealth.ps1` como detección y `Remediate-AtlasScreenShot.ps1` como corrección. No use las credenciales de la persona conectada: los dos se ejecutan como sistema.

## Quién decide cada opción

De arriba abajo, vale el primero que esté definido:

1. Directiva obligatoria del equipo
2. Directiva obligatoria del usuario
3. Elección de la persona
4. Valor predeterminado del equipo
5. Valor predeterminado del usuario
6. [Opciones del instalador](Actualizaciones-e-Instalacion-Silenciosa#opciones-del-instalador)
7. Como viene Atlas

Una **directiva obligatoria** bloquea la opción, que aparece con un candado. Un **valor predeterminado** solo dice cómo viene la opción: vale para quien nunca la tocó, y la persona puede cambiarla. Las dos valen al momento, sin reiniciar Atlas. Al retirar la directiva, vuelve la elección de la persona.

![Página Atajos con la tecla Imprimir pantalla decidida por la empresa](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/es-ES/shortcuts-managed.png)

Quien no es administrador no puede cambiar las claves de directiva de Windows. Un administrador del equipo sí puede, hasta que su herramienta aplique las directivas de nuevo.

## Mantener Atlas siempre activo

La directiva **Perfil de protección** (`ProtectionProfile`) activa un conjunto de protecciones:

| Perfil | Qué ocurre |
| --- | --- |
| `0` | La persona puede salir de Atlas |
| `1` | Sin opción de salir, y Atlas se abre con Windows. Si se cierra, vuelve en un minuto como máximo |
| `2` | Lo mismo, y más: un segundo proceso reabre Atlas en un segundo, más o menos, y quien no es administrador no puede finalizar la tarea |

`PreventUserExit`, `EnableWatchdogGuardian` y `ProtectProcessDacl` ajustan cada elemento. Definir solo `PreventUserExit` equivale al perfil 2.

Esto evita el cierre habitual, no el de un administrador. Apagar Windows, cerrar la sesión y actualizar Atlas siguen funcionando. Los detalles están en [protección](https://github.com/sesantanajr/Atlas-ScreenShot/blob/main/docs/ENTERPRISE-HARDENING.md) (en inglés).

## Actualizaciones bajo control

| Quiero | Directiva del equipo |
| --- | --- |
| Que todo se actualice solo | Ninguna: es lo predeterminado |
| Probar antes de liberar | **Permitir actualizaciones por Atlas** deshabilitada en todos los grupos, menos en el piloto. Cuando lo apruebe, publique el MSI para los demás |
| Usar un servidor propio | **Otra dirección de actualización**, con `https://…` |
| Ocultar la página de actualizaciones | **Ocultar la página Actualizaciones** |

Quien instala es una tarea del sistema, que solo obedece a las directivas del equipo. El último resultado queda en `HKLM\Software\AtlasScreenShot\Updater`.

**Servidor propio.** Tiene que redirigir `/releases/latest` a `/releases/tag/vX.Y.Z` y servir, en `/releases/download/vX.Y.Z/`, el MSI, el ZIP portátil y el `SHA256SUMS.txt`. Copie también el `SHA256SUMS.txt.sig`, si existe. También vale `dueño/repositorio`, para una copia en GitHub.

## Si viene de una versión anterior

- **De la 2.0.0:** la primera actualización puede tardar unos dos minutos en equipos con muchos programas abiertos. Es solo esa vez.
- **De la 1.2.7:** la actualización es silenciosa.
- **De la 1.2.6 o anterior:** la versión antigua pide el permiso de un administrador. Envíe el MSI con Intune para que nadie vea la petición.
- `AtlasGuardian.exe` ya no existe desde la 2.0. Actualice las reglas de AppLocker, WDAC y antivirus que citen ese archivo o el hash de `AtlasScreenShot.exe`.
- Las directivas de la 1.x siguen valiendo, sin importar la plantilla de nuevo.

---

| Anterior | Inicio | Siguiente |
| :--- | :---: | ---: |
| [← Actualizaciones e instalación silenciosa](Actualizaciones-e-Instalacion-Silenciosa) | [Manual](Inicio-ES) | [Directivas: paso a paso →](Directivas-Paso-a-Paso) |
