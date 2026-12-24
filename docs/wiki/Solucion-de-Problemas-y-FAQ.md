<p align="center">
  <a href="Troubleshooting-and-FAQ">🇺🇸 English</a> · <a href="Solucao-de-Problemas-e-FAQ">🇧🇷 Português (Brasil)</a> · <strong>🇪🇸 Español</strong>
</p>

> [Manual](Inicio-ES) › **Problemas y preguntas frecuentes**

# Problemas y preguntas frecuentes

## Problemas

### Impr Pant no abre Atlas

1. Comprueba que el icono de Atlas está junto al reloj. Si no está, abre Atlas desde el menú Inicio.
2. En **Atajos**, activa **Capturar con la tecla Imprimir pantalla**. Si ya está activada y se abre Recortes, desactívala y actívala otra vez: Atlas recupera la tecla.
3. Haz clic en **Probar** y pulsa la tecla.
   - Si aparece `Win+Mayús+S`, activa **Capturar también con Win + Mayús + S**.
   - Si aparece otra tecla, úsala como atajo principal.
   - Si no aparece nada, la tecla la gestiona el propio portátil. Usa `Ctrl+Mayús+S` o elige **Portátil sin Impr** en **Perfil del teclado**.

OneDrive y otros programas de captura también se disputan esta tecla. Desactiva en ellos la opción de guardar capturas.

### El atajo no funciona en una ventana concreta

Windows no entrega teclas a los programas comunes cuando la ventana activa se ejecuta como administrador, ni en la pantalla de permiso (UAC) o de bloqueo. Haz clic en otra ventana o en el icono de Atlas e inténtalo de nuevo.

### No se encuentra ningún texto

- Selecciona solo el texto, con un pequeño margen, y amplía la página si las letras son muy pequeñas.
- El reconocimiento usa los idiomas de Windows. En **Configuración › Hora e idioma › Idioma y región**, agrega el idioma del texto.

### No encuentro las imágenes

De forma predeterminada, las capturas se copian, no se guardan. Usa `Ctrl+S` en la captura, o activa **Preferencias › Archivos › Guardar automáticamente**. **Recientes › Abrir carpeta** muestra dónde están.

### Una opción está bloqueada o no puedo salir

Tu empresa definió esa regla. La página **Organización** muestra cuáles son. Habla con el soporte de TI.

### La actualización no funciona

Abre **Actualizaciones** y haz clic en **Verificar ahora** o **Actualizar ahora**: el motivo aparece allí.

- **No fue posible verificar ahora:** no hay internet, o el acceso a GitHub está bloqueado.
- **Windows pide el permiso de un administrador:** la tarea que actualiza Atlas no está disponible, o quien lo instaló desactivó las actualizaciones. Acepta, o instala el MSI más reciente encima.
- **"La versión… está lista":** la copia portátil nueva ya está en su sitio y se abre cuando cierres las ventanas de Atlas. Haz clic en **Reiniciar Atlas** para no esperar.
- **"La versión… ya está instalada":** otro programa estaba leyendo Atlas durante la instalación. Empieza a usarse cuando **reinicies** Windows. Hasta entonces, la anterior sigue funcionando.
- **"Actualizaciones administradas por su organización":** tu empresa decide cuándo Atlas cambia de versión.
- **Parado en "Instalando la versión…" uno o dos minutos:** ocurre una sola vez, al salir de la 2.0.0, en equipos con muchos programas abiertos. Atlas vuelve solo.
- **¿Sigues en la 1.x?** Consulta [De la versión 1.x a la 2](Actualizaciones-e-Instalacion-Silenciosa#de-la-versión-1x-a-la-2).

### Mis preferencias volvieron a los valores predeterminados

Es un defecto de la versión 1. Hasta la 1.2.6, ocurría cada vez que se abría el programa, incluso durante el cambio a una versión nueva. En la 1.2.7, una vez, al reemplazar una anterior. La versión 2 conserva lo que elijas. Si la 1.2.7 guardó una copia de las preferencias anteriores, intenta recuperarlas:

1. Sal de Atlas desde su icono junto al reloj.
2. Abre la carpeta `%APPDATA%\AtlasScreenShot`.
3. Borra `settings.json` y cambia el nombre de `settings.unreadable.json` a `settings.json`.
4. Abre Atlas. Si las opciones siguen en los valores predeterminados, la copia se hizo después de que la versión antigua las borrara.

### La ventana dice que mis preferencias aún no se han podido leer

El archivo existe, pero lo tiene otro programa, como una copia de seguridad, o está en una red que aún no ha respondido. Atlas lo intenta de nuevo solo y no se pierde nada: lo que cambies mientras tanto se conserva. Si el aviso no desaparece, comprueba si la carpeta `%APPDATA%\AtlasScreenShot` se abre en el Explorador de archivos.

### La ventana aparece en blanco, parpadea o tiene colores extraños

Puede ser el controlador de vídeo. Para dibujar por software, ejecuta esto, sal de Atlas y ábrelo de nuevo:

```powershell
setx ATLAS_GRAPHICS software
```

Para volver a lo normal:

```powershell
[Environment]::SetEnvironmentVariable("ATLAS_GRAPHICS", $null, "User")
```

### Los colores salen lavados en un monitor HDR

Es un límite conocido: la captura usa colores normales. Desactiva HDR en **Configuración › Sistema › Pantalla** cuando el color sea importante.

### El antivirus bloqueó Atlas

Los programas nuevos que leen la pantalla y el teclado suelen generar esa alerta. [Comprueba que el archivo es el oficial](Instalacion-y-Primeros-Pasos#comprobar-la-descarga), márcalo como permitido y envía una muestra al fabricante del antivirus como falso positivo.

### Volver a los valores predeterminados

**Preferencias › Sistema › Restaurar todo**.

## Pedir ayuda

En **Organización**, haz clic en **Copiar informe** y pega el resultado en un [nuevo informe](https://github.com/sesantanajr/Atlas-ScreenShot/issues/new/choose). Contiene versiones, opciones y directivas; no contiene imágenes, textos capturados ni tu nombre. El archivo `%LOCALAPPDATA%\AtlasScreenShot\Logs\atlas.log` guarda los errores.

Los fallos de seguridad no deben comunicarse en público: sigue la [política de seguridad](https://github.com/sesantanajr/Atlas-ScreenShot/blob/main/SECURITY.md).

## Preguntas frecuentes

### ¿Cómo cambio el idioma?

Haz clic en el nombre del idioma, en la esquina inferior izquierda de la ventana de Atlas. Cambia al instante. Si hay un candado, tu empresa eligió el idioma.

### ¿Atlas envía mis capturas a algún sitio?

No. La captura, el texto y los códigos se procesan en tu equipo. Lo único que hace en internet es consultar si hay una versión nueva, y puedes desactivarlo.

### ¿Las capturas recientes se graban en el disco?

No. Están en la memoria y desaparecen al cerrar Atlas, a menos que las guardes. Pasan un momento por el disco en dos casos: mientras Atlas se actualiza, en un archivo que se borra enseguida, y cuando arrastras a otro programa una captura que no guardaste, como un PNG en `%TEMP%\AtlasScreenShot`, que se borra la primera vez que Atlas se abre después de un día. Donde la empresa impide guardar en disco, no pasa ninguna de las dos cosas.

### ¿Qué es ese segundo proceso de Atlas?

Es el compañero que reabre Atlas cuando la empresa pide protección, o cuando activas **Reabrir si se cierra**. Sin eso, hay un solo proceso.

### ¿Por qué la versión 2 es mucho más pequeña?

La versión 1 llevaba consigo todo .NET. La 2 se reescribió en Rust y usa lo que ya existe en Windows. El instalador pasó de 62 MB a unos 2 MB.

### ¿Puedo volver a la versión 1?

Sí. Desinstala la versión 2 e instala el MSI de la 1.2.7. Si la desinstalación termina con el código `3010`, reinicia Windows antes de instalar. Las preferencias se conservan. Desactiva las actualizaciones automáticas, o volverá a la 2.

### ¿Funciona en Windows ARM o de 32 bits?

En Windows 11 en ARM, sí: el programa es de 64 bits (x64) y funciona mediante la emulación del propio Windows. Cada versión se instala y se prueba así antes de publicarse. En 32 bits, no.

### ¿Funciona en Escritorio remoto y VDI?

Sí. Sin tarjeta de vídeo, Atlas pasa a dibujar por software por sí mismo.

---

| Anterior | Inicio | Siguiente |
| :--- | :---: | ---: |
| [← Referencia de directivas](Referencia-de-Directivas) | [Manual](Inicio-ES) | |
