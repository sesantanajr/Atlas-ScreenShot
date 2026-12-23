<p align="center">
  <a href="Enterprise-Intune-and-ADMX-Policies">🇺🇸 English</a> · <a href="Implantacao-Corporativa-Intune-e-ADMX">🇧🇷 Português (Brasil)</a> · <strong>🇪🇸 Español</strong>
</p>

> [Manual](Inicio-ES) › **Corporativo: Intune y ADMX**

# Corporativo: Intune y ADMX

Instala Atlas en muchos equipos, define cómo funciona y mantenlo actualizado, con Intune, la directiva de grupo o cualquier herramienta que instale un MSI.

## El camino más corto

1. Descarga el MSI y el paquete `-admx-policies.zip` en la [página de la última versión](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest).
2. [Publica el MSI en Intune](#publicar-en-intune) para un grupo piloto.
3. [Importa las plantillas ADMX](#importar-las-plantillas-admx) y crea un perfil con las directivas que necesitas.
4. Comprueba un equipo con `AtlasScreenShot.exe --status` o en la página **Organización**.
5. Amplía a los demás grupos. Las próximas versiones llegan solas.

## Publicar en Intune

### Como aplicación de línea de negocio

En **Aplicaciones › Windows › Agregar › Aplicación de línea de negocio**, sube el MSI. En los argumentos de línea de comandos, escribe solo las opciones que quieras definir:

```text
/qn /norestart DEFAULTLANG=es-ES COMPANYNAME="Contoso"
```

Todas están en [Opciones del instalador](Actualizaciones-e-Instalacion-Silenciosa#opciones-del-instalador).

### Como aplicación Win32

Indicada para Autopilot, dependencias y reglas de detección. Empaqueta el MSI y los [scripts](https://github.com/sesantanajr/Atlas-ScreenShot/tree/main/packaging/intune) con `IntuneWinAppUtil.exe`.

| Campo | Valor |
| --- | --- |
| Instalación | `powershell.exe -ExecutionPolicy Bypass -File Install-AtlasScreenShot.ps1 -Language es-ES -CompanyName "Contoso"` |
| Desinstalación | `powershell.exe -ExecutionPolicy Bypass -File Uninstall-AtlasScreenShot.ps1` |
| Comportamiento | Sistema |
| Detección | `Detect-AtlasScreenShot.ps1`, en 64 bits |

El script de instalación solo pasa al MSI lo que escribes. Lo que ya estaba configurado se conserva.

### Correcciones (Remediations)

`Detect-AtlasScreenShotHealth.ps1` comprueba que Atlas responde y que tiene al menos la versión mínima. `Remediate-AtlasScreenShot.ps1` lo actualiza al momento. Ejecuta los dos como sistema, en 64 bits.

## Si vienes de la versión 1.x

- **En la 1.2.7**, la actualización es silenciosa.
- **En la 1.2.6 o anterior**, la versión antigua pide el permiso de un administrador. Envía el MSI con Intune para que nadie vea esa pregunta.
- `AtlasGuardian.exe` ya no existe. Actualiza las reglas de AppLocker, WDAC y antivirus que citen ese archivo o el hash de `AtlasScreenShot.exe`.
- Las directivas de la 1.x siguen valiendo, sin volver a importar la plantilla.

## Actualizaciones bajo control

| Quiero | Define |
| --- | --- |
| Que todo se actualice solo | Nada: es lo predeterminado |
| Probar antes de liberar | `AutoUpdateMode` = `Disabled` en los demás, y publica el MSI cuando lo apruebes |
| Usar un servidor propio | `CustomUpdateUrl` = `https://…` |
| Ocultar las opciones de actualización | `HideUpdateSettings` |

Son directivas **del equipo**: quien instala es una tarea del sistema, que ignora las directivas y preferencias del usuario. El último resultado queda en `HKLM\Software\AtlasScreenShot\Updater`.

**Servidor propio.** Debe redirigir `/releases/latest` a `/releases/tag/vX.Y.Z` y servir, en `/releases/download/vX.Y.Z/`, el MSI, el ZIP portátil y `SHA256SUMS.txt`. Copia también `SHA256SUMS.txt.sig`, si existe. También vale `propietario/repositorio`, para una copia en GitHub.

## Importar las plantillas ADMX

| Herramienta | Pasos |
| --- | --- |
| Intune | **Dispositivos › Configuración › Importar ADMX**. Sube `AtlasScreenShot.admx` y `en-US\AtlasScreenShot.adml`. Después crea un perfil con **Plantillas administrativas importadas** |
| Dominio | Copia el `.admx` y las carpetas de idioma en `\\dominio\SYSVOL\dominio\Policies\PolicyDefinitions` |
| Un equipo | Cópialos en `C:\Windows\PolicyDefinitions` |

Las plantillas también están en `C:\Program Files\Atlas ScreenShot\Policies`.

## Quién decide cada opción

De arriba abajo, vale el primero que esté definido:

1. Directiva del equipo: `HKLM\Software\Policies\AtlasScreenShot`
2. Directiva del usuario: `HKCU\Software\Policies\AtlasScreenShot`
3. Elección de la persona
4. Opciones del instalador
5. Valor predeterminado de Atlas

Un cambio de directiva se aplica al momento, sin reiniciar Atlas. Al quitar la directiva, vuelve la elección de la persona.

`PolicyEnforcementMode` cambia lo que significa una directiva:

| Valor | Efecto |
| --- | --- |
| `0` | Obligatoria. La opción aparece con candado (predeterminado) |
| `1` | Sugerencia: vale como valor inicial, y la persona puede cambiarla. Atajos y protección siguen siendo obligatorios |
| `2` | Obligatoria, y solo aparece la página de captura (quiosco) |

![Página Organización](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/es-ES/organization.png)

## Directivas principales

Son 49. La lista completa, con nombres y tipos del registro, está en la [referencia de directivas](https://github.com/sesantanajr/Atlas-ScreenShot/blob/main/docs/GROUP-POLICY-ADMX.md) (en inglés).

### Proteger datos

| Directiva | Efecto |
| --- | --- |
| `DisableSaveToDisk` | Solo portapapeles: sin guardar, sin abrir carpeta y sin arrastrar fuera |
| `EnforceWatermark` y `WatermarkTemplate` | Marca de agua en cada captura, por ejemplo `{user} · {machine} · {date} {time}` |
| `DisableOcr` | Sin copiar texto de la pantalla |
| `DisableQrScanner` | Sin lectura de códigos |
| `DisablePinToScreen` | Sin fijar en la pantalla |
| `MaxHistoryItems` = `0` | Sin capturas recientes |

### Estandarizar

| Directiva | Efecto |
| --- | --- |
| `PrimaryPrintHotkeyPreset` | Atajo principal. Usa `Custom` con `PrimaryPrintHotkey` para otra combinación |
| `LockHotkeys` | Nadie cambia los atajos |
| `DefaultSaveFolder` | Carpeta de las capturas. Acepta variables, como `%OneDriveCommercial%\Capturas` |
| `DefaultFileNamePattern` | Nombre de los archivos: `{company}`, `{user}`, `{machine}`, `{date}`, `{time}`, `{seq}` |
| `DefaultImageFormat` | `PNG`, `WEBP`, `JPEG` o `BMP` |
| `AppLanguage` y `AppThemeMode` | Idioma y tema |

### Poner tu marca

| Directiva | Efecto |
| --- | --- |
| `CompanyName` y `CustomAppSubtitle` | Nombre y línea de apoyo en la parte superior de la ventana |
| `CustomLogoPath` | PNG, JPEG o ICO en un disco local, de menos de 5 MB. Las direcciones de red se ignoran. Usa una carpeta que solo los administradores puedan modificar |
| `CustomSupportLabel` y `CustomSupportUrl` | Botón de soporte en la ventana y en la bandeja |
| `HideAboutSection` | Oculta la página Acerca de |

## Mantener Atlas siempre activo

`ProtectionProfile` activa un conjunto de protecciones:

| Perfil | Qué ocurre |
| --- | --- |
| `0` | Nada especial: la persona puede salir |
| `1` | Sin opción de salir, y Atlas se abre con Windows |
| `2` | Lo mismo, y además: un segundo proceso reabre Atlas si se cierra, y quien no es administrador no puede finalizar la tarea |

`PreventUserExit`, `EnableWatchdogGuardian` y `ProtectProcessDacl` ajustan cada punto. Definir solo `PreventUserExit` equivale al perfil 2.

Esto evita el cierre habitual, no el de un administrador. Apagar Windows, cerrar la sesión y actualizar Atlas siguen funcionando. Los detalles están en [protección](https://github.com/sesantanajr/Atlas-ScreenShot/blob/main/docs/ENTERPRISE-HARDENING.md) (en inglés).

---

| Anterior | Inicio | Siguiente |
| :--- | :---: | ---: |
| [← Actualizaciones e instalación silenciosa](Actualizaciones-e-Instalacion-Silenciosa) | [Manual](Inicio-ES) | [Problemas y preguntas frecuentes →](Solucion-de-Problemas-y-FAQ) |
