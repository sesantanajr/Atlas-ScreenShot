<p align="center">
  <a href="Policies-Step-by-Step">🇺🇸 English</a> · <a href="Politicas-Passo-a-Passo">🇧🇷 Português (Brasil)</a> · <strong>🇪🇸 Español</strong>
</p>

> [Manual](Inicio-ES) › [Corporativo](Despliegue-Corporativo-Intune-y-ADMX) › **Directivas: paso a paso**

# Directivas: paso a paso

Desde el archivo descargado hasta la regla funcionando en el equipo de la persona. Elija el camino:

| Usted administra con | Siga |
| --- | --- |
| Microsoft Intune | [Parte A](#parte-a-intune) |
| Directiva de grupo, en un dominio o en un solo equipo | [Parte B](#parte-b-directiva-de-grupo) |
| Otro MDM, o Intune sin importar la plantilla | [Parte C](#parte-c-oma-uri) |

Después, [compruebe que llegó](#compruebe-que-llegó) y copie una de las [recetas](#recetas). Lo que hace cada directiva está en la [referencia](Referencia-de-Directivas).

## Antes de empezar

1. En la [página de la última versión](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest), descargue `Atlas-ScreenShot-<versión>-admx-policies.zip` y extráigalo. Va a usar la carpeta `admx`:

   | Archivo | Para qué |
   | --- | --- |
   | `AtlasScreenShot.admx` | Las directivas |
   | `en-US\AtlasScreenShot.adml` | Los textos en inglés, los únicos que Intune acepta |
   | `es-ES\AtlasScreenShot.adml` | Los textos en español, para la Directiva de grupo |

2. Reserve un grupo piloto, con pocos equipos.
3. Atlas se puede instalar antes o después de las directivas: valen en cuanto las dos cosas estén en el equipo. Los valores predeterminados, que la persona puede cambiar, necesitan la versión 2.0.2 o posterior. Las anteriores los ignoran.

### ¿Equipo o usuario?

Cada directiva existe en los dos sitios. En caso de duda, use **equipo**: vale para todos los que entran en él, vence a la del usuario y es la única que siguen las [actualizaciones](#actualizaciones-bajo-control). Use **usuario** cuando la regla es de un grupo de personas, en cualquier equipo que usen.

## Parte A: Intune

Necesita el rol **Administrador de perfiles y directivas**. Las pantallas de cada paso están en la [página de Microsoft](https://learn.microsoft.com/es-es/intune/device-configuration/settings-catalog/import-custom-admx-templates).

### 1. Importe la plantilla

1. Abra el [centro de administración de Intune](https://intune.microsoft.com).
2. Vaya a **Dispositivos › Administrar dispositivos › Configuración**, abra la pestaña **Importar ADMX** y elija **Importar**.
3. En **Archivo ADMX**, elija `AtlasScreenShot.admx`.
4. En **Archivo ADML para el idioma predeterminado**, elija el de la carpeta `en-US`.
5. Elija **Siguiente** y después **Crear**.
6. Elija **Actualizar** hasta que el estado muestre **Disponible**.

### 2. Cree el perfil

1. En **Dispositivos › Administrar dispositivos › Configuración**, elija **Crear › Nueva directiva**.
2. En **Plataforma**, elija **Windows 10 y posteriores**. En **Tipo de perfil**, elija **Plantillas › Plantillas administrativas importadas (versión preliminar)**. Elija **Crear**.
3. Póngale un nombre, por ejemplo `Atlas ScreenShot: estándar de la empresa`, y siga.
4. En **Opciones de configuración**, abra **Configuración del equipo › Atlas ScreenShot**. Los nombres aparecen en inglés; la referencia muestra los dos.
5. Abra una directiva, marque **Habilitada**, rellene los campos y confirme. Los que dicen «opcional» pueden quedar en blanco. Empiece por una [receta](#recetas).
6. En **Asignaciones**, elija el grupo piloto: de **dispositivos** para directivas del equipo, de **usuarios** para las del usuario.
7. Revise y elija **Crear**.

### 3. No espere la sincronización

Intune avisa a los equipos encendidos y, aparte de eso, cada uno consulta cada 8 horas, más o menos. Para probar ahora, en el equipo, abra **Configuración › Cuentas › Obtener acceso a trabajo o escuela**, elija su organización, **Información** y **Sincronizar**.

### Cuando salga una plantilla nueva

Los nombres y los valores de las directivas no cambian nunca, y la plantilla antigua sigue funcionando con el Atlas nuevo. Cámbiela solo si necesita una directiva nueva. Intune no sustituye una plantilla en uso: anote lo que define el perfil, elimine el perfil, elimine la plantilla, importe la nueva y cree el perfil otra vez. Hágalo todo de una vez: hasta que llega el perfil nuevo, los equipos que sincronizan se quedan sin las reglas.

## Parte B: Directiva de grupo

### En un dominio

1. Copie `AtlasScreenShot.admx` y las carpetas de idioma en el almacén central:

   ```text
   \\contoso.com\SYSVOL\contoso.com\Policies\PolicyDefinitions
   ```

   Si esa carpeta no existe, no la cree solo para Atlas, porque el editor dejaría de mostrar las demás plantillas. Cópielas en `C:\Windows\PolicyDefinitions` del equipo en el que edita las directivas.
2. Abra **Administración de directivas de grupo** (`gpmc.msc`), cree un objeto y vincúlelo a la unidad organizativa de los equipos.
3. Edite el objeto y abra **Configuración del equipo › Directivas › Plantillas administrativas › Atlas ScreenShot**.
4. Abra una directiva, marque **Habilitada**, rellene los campos y elija **Aceptar**.

### En un solo equipo

Sirve para probar una directiva antes de llevarla a la empresa. Necesita Windows Pro, Enterprise o Education.

1. Abra PowerShell como administrador. Las plantillas ya vienen con Atlas:

   ```powershell
   Copy-Item "$env:ProgramFiles\Atlas ScreenShot\Policies\*" "$env:WINDIR\PolicyDefinitions" -Recurse -Force
   ```

2. Abra el editor:

   ```powershell
   gpedit.msc
   ```

3. Abra **Configuración del equipo › Plantillas administrativas › Atlas ScreenShot**.

   ![Carpeta de Atlas ScreenShot en el Editor de directivas de grupo local](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/es-ES/gpedit-folder.png)

4. Abra una directiva, marque **Habilitada**, rellene los campos y elija **Aceptar**. El texto de la derecha dice qué cambia en cada estado.

   ![Directiva Idioma de la aplicación habilitada](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/es-ES/gpedit-language.png)

De las 53 directivas, 36 también existen como valor predeterminado. Están en la carpeta **Valores predeterminados (la persona puede cambiarlos)**:

![Carpeta Valores predeterminados en el Editor de directivas de grupo local](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/es-ES/gpedit-defaults.png)

El Atlas abierto obedece al momento. Para no esperar en otro equipo del dominio, ejecute en él `gpupdate /force`.

## Parte C: OMA-URI

Úselo cuando la herramienta no importa plantillas. Son un elemento para la plantilla y uno para cada directiva.

1. En Intune, en **Dispositivos › Administrar dispositivos › Configuración**, cree una directiva para **Windows 10 y posteriores** con **Plantillas › Personalizado**.
2. Añada la plantilla:

   | Campo | Valor |
   | --- | --- |
   | Nombre | `Atlas: plantilla` |
   | OMA-URI | `./Device/Vendor/MSFT/Policy/ConfigOperations/ADMXInstall/AtlasScreenShot/Policy/AtlasScreenShotAdmx` |
   | Tipo de datos | Cadena |
   | Valor | Todo el contenido del archivo `AtlasScreenShot.admx` |

3. Añada cada directiva. En la [referencia](Referencia-de-Directivas), abra **Registro y OMA-URI** y copie la dirección y el valor. El tipo también es Cadena.
4. Asígnela al grupo piloto.

Escriba siempre todos los campos de la directiva. Si falta uno, Windows rechaza la directiva entera. Un campo opcional en blanco va con `value=""`. Para una directiva del usuario, cambie `./Device` por `./User` en su dirección; la de la plantilla no cambia.

Antes de publicarse cada versión, los ejemplos de la referencia se aplican y se quitan, uno por uno, en el componente de Windows que recibe las órdenes de Intune. El portal de Intune en sí no forma parte de esa prueba: para eso está el grupo piloto.

## Compruebe que llegó

En el equipo de la persona, la página **Organización** de Atlas muestra las directivas en vigor, de dónde vino cada una y cuáles puede cambiar la persona. En el modo quiosco esa página no existe: use el diagnóstico.

![Página Organización con las directivas en vigor](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/es-ES/organization.png)

El diagnóstico dice lo mismo en texto. Ejecútelo como la persona que usa el equipo: si lo ejecuta el sistema, solo muestra las directivas del equipo.

```powershell
& "$env:ProgramFiles\Atlas ScreenShot\AtlasScreenShot.exe" --status | Out-String
```

| Campo | Qué dice |
| --- | --- |
| `activePolicyCount` | Valores que Atlas está siguiendo. Una directiva con tres campos cuenta tres |
| `recommendedPolicyCount` | Cuántos de ellos son predeterminados, que la persona puede cambiar |
| `unknownPolicies` | Nombres que no existen, casi siempre por un error al escribir |
| `windowsOpensSnippingWithPrintScreen` | `true` si la tecla todavía abre Recortes; `null` si nadie cambió nunca esa opción de Windows |
| `protectionTaskEveryMinute` | `true` si Windows comprueba cada minuto que Atlas está abierto |

Lo que Windows escribió:

```powershell
Get-ItemProperty "HKLM:\Software\Policies\AtlasScreenShot", "HKLM:\Software\Policies\AtlasScreenShot\Recommended" -ErrorAction SilentlyContinue
```

## Recetas

Los nombres son los de la carpeta **Atlas ScreenShot**, con el nombre del registro al lado. Donde no se diga otra cosa, el estado es **Habilitada**.

### Idioma

| Quiero | Directiva | Valor |
| --- | --- | --- |
| Un idioma fijo, que nadie cambie | Apariencia e idioma › **Idioma de la aplicación** (`AppLanguage`) | El idioma |
| El idioma de Windows, sin que nadie lo cambie | La misma | **Igual que Windows** |
| Un idioma para empezar, que la persona puede cambiar | Valores predeterminados (la persona puede cambiarlos) › Apariencia e idioma › **Idioma de la aplicación** | El idioma |
| Que cada persona elija | Ninguna | |

Con el idioma fijo, la opción aparece con un candado, y `--language` se rechaza. Al retirar la directiva, vuelve lo que la persona había elegido.

### Atlas como programa de la tecla Imprimir pantalla

| Directiva | Valor | Para qué |
| --- | --- | --- |
| Captura y atajos › **Imprimir pantalla siempre abre Atlas** (`ForcePrintScreenKey`) | | La tecla es de Atlas. Si alguien activa Recortes en **Configuración › Accesibilidad › Teclado**, Atlas lo desactiva otra vez |
| Captura y atajos › **Capturar también con Win + Mayús + S** (`InterceptWinShiftS`) | | La otra combinación de Recortes también abre Atlas |
| Captura y atajos › **Bloquear todos los atajos** (`LockHotkeys`) | | Nadie cambia los atajos en la aplicación |
| Inicio y archivos › **Abrir con Windows** (`StartWithWindows`) | | La tecla solo funciona con Atlas abierto |
| Mantener Atlas siempre activo › **Perfil de protección** (`ProtectionProfile`) | **2** | Atlas no se cierra |

![Directiva Imprimir pantalla siempre abre Atlas habilitada](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/es-ES/gpedit-enabled.png)

En el Atlas de la persona, las opciones aparecen con un candado:

![Página Atajos con la tecla Imprimir pantalla decidida por la empresa](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/es-ES/shortcuts-managed.png)

No hace falta cambiar ninguna directiva del propio Windows, ni siquiera la que decide si las aplicaciones pueden usar la tecla (`MakePrintScreenKeyYieldable`): en las pruebas con Windows 11 25H2, Atlas se abrió con ella en cualquier estado.

Recortes sigue instalado y se abre desde el menú Inicio. Si su empresa no lo quiere, quite la aplicación **Recortes** con su herramienta de administración.

### Nadie cierra Atlas

En **Mantener Atlas siempre activo**, habilite **Perfil de protección** (`ProtectionProfile`) con el valor **2**.

- **Salir de Atlas** desaparece del menú de la bandeja, y el icono está siempre visible.
- Quien no es administrador recibe **Acceso denegado** en el Administrador de tareas.
- Si Atlas se cierra de todos modos, vuelve en un segundo, más o menos; si se cierra todo de una vez, en un minuto como máximo.
- Apagar Windows, cerrar la sesión y actualizar siguen siendo normales.

Un administrador siempre puede detener Atlas: puede quitar la directiva o desinstalarlo. Por eso la regla funciona cuando las personas usan cuentas estándar.

### Proteger datos

Todas en **Anotaciones y protección de datos**:

| Directiva | Valor | Para qué |
| --- | --- | --- |
| **Impedir guardar en disco** (`DisableSaveToDisk`) | | Solo copiar |
| **Marca de agua en cada captura** (`EnforceWatermark`) | | Muestra de quién es la imagen |
| **Texto de la marca de agua** (`WatermarkTemplate`) | `{user} · {machine} · {date} {time}` | |
| **Cantidad de capturas recientes** (`MaxHistoryItems`) | `0` | Nada queda en la memoria |
| **Desactivar la lectura de texto (OCR)** (`DisableOcr`) | | Opcional |

### La marca de la empresa

En **Marca e interfaz**, habilite **Nombre y logotipo de la empresa** y **Botón de soporte**. El logotipo tiene que estar en un disco del equipo, en una carpeta que solo puedan cambiar los administradores.

### Actualizaciones bajo control

En **Actualizaciones**, siempre en la configuración del **equipo**:

| Quiero | Directiva | Valor |
| --- | --- | --- |
| Que Atlas se actualice solo | Ninguna | |
| Publicar cada versión con Intune | **Permitir actualizaciones por Atlas** (`EnableAutoUpdate`) | **Deshabilitada** |
| Descargar de un servidor de la empresa | **Otra dirección de actualización** (`CustomUpdateUrl`) | `https://…` |

## Si algo no funciona

| Lo que ve | Qué hacer |
| --- | --- |
| Intune rechaza la plantilla con un error de namespace | La plantilla ya se importó. Vea [cuando salga una plantilla nueva](#cuando-salga-una-plantilla-nueva) |
| La plantilla de Atlas no aparece en el editor | El `.admx` tiene que estar en `PolicyDefinitions`, y el `.adml`, en la carpeta del idioma. Cierre y abra el editor |
| El perfil muestra un error en una directiva OMA-URI | Falta un campo en el valor, o el número está fuera del límite. Copie el ejemplo de la referencia |
| El registro tiene el valor, y Atlas no obedece | Vea `unknownPolicies` en `--status` y la versión de Atlas |
| La persona puede cambiar lo que debería estar bloqueado | La directiva está en la carpeta **Valores predeterminados**, o **Qué significan las directivas** está como valor predeterminado |
| Atlas todavía se puede cerrar | La persona es administradora del equipo, o el perfil no es `2`. Con `1`, la tarea se puede finalizar, y Atlas vuelve en un minuto como máximo |
| El equipo no recibió nada de Intune | Sincronice y vea el informe del perfil. En el equipo, abra el Visor de eventos en **Registros de aplicaciones y servicios › Microsoft › Windows › DeviceManagement-Enterprise-Diagnostics-Provider › Admin** |

---

| Anterior | Inicio | Siguiente |
| :--- | :---: | ---: |
| [← Corporativo: Intune y ADMX](Despliegue-Corporativo-Intune-y-ADMX) | [Manual](Inicio-ES) | [Referencia de directivas →](Referencia-de-Directivas) |
