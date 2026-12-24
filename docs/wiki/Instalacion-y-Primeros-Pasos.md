<p align="center">
  <a href="Getting-Started-and-Installation">🇺🇸 English</a> · <a href="Instalacao-e-Primeiros-Passos">🇧🇷 Português (Brasil)</a> · <strong>🇪🇸 Español</strong>
</p>

> [Manual](Inicio-ES) › **Primeros pasos**

# Primeros pasos

Atlas funciona en Windows 11 (recomendado: 24H2 o posterior) y en Windows 10 (1809 o posterior), de 64 bits. No hace falta instalar nada más.

## Elige cómo usarlo

| Opción | Administrador | Actualizaciones | Indicada para |
| --- | --- | --- | --- |
| [Instalador](#instalar) | Solo para instalar | Silenciosas | La mayoría de las personas y las empresas |
| [Copia portátil](#copia-portátil) | No | Silenciosas | Quien no puede instalar programas |

## Instalar

1. En la [página de la última versión](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest), descarga el archivo que termina en `-x64.msi`.
2. Ábrelo y elige **tu idioma**: español, portugués o inglés. La instalación sigue en él, y Atlas también.
3. Elige si Atlas se abre con Windows y si crea un acceso directo en el escritorio. Windows pide el permiso de un administrador una sola vez.

Al terminar, Atlas queda junto al reloj, listo para usar.

> [!NOTE]
> Si Windows muestra "Windows protegió su PC", el instalador aún no tiene una firma digital reconocida. [Comprueba la descarga](#comprobar-la-descarga) y, si es correcta, elige **Más información › Ejecutar de todas formas**.

### Comprobar la descarga

Compara el resultado de este comando con la línea del archivo en `SHA256SUMS.txt`, en la página de la versión:

```powershell
Get-FileHash .\Atlas-ScreenShot-2.0.2-x64.msi
```

## Copia portátil

1. Descarga el archivo que termina en `-portable-x64.zip`.
2. Extrae el contenido en una carpeta tuya, por ejemplo en Documentos.
3. Abre `AtlasScreenShot.exe`.

Para tener un acceso en el menú Inicio y la entrada en Configuración › Aplicaciones, sin pedir administrador, usa **Organización › Instalar en este equipo**.

## ¿Ya usas Atlas 1.x?

Se actualiza a la versión 2 solo y conserva preferencias y atajos. Según la versión, Windows puede pedir el permiso de un administrador una última vez. Consulta [qué esperar de cada versión](Actualizaciones-e-Instalacion-Silenciosa#de-la-versión-1x-a-la-2).

## Primera captura

Pulsa `Impr Pant`. La pantalla se oscurece y la ventana bajo el puntero queda resaltada:

- **haz clic** para capturar la ventana resaltada;
- **arrastra** para capturar un área.

Las herramientas de anotación aparecen junto a la selección. `Entrar` copia la imagen, y basta con pegarla donde quieras.

![Captura con anotaciones](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/es-ES/capture.png)

> [!TIP]
> Si `Impr Pant` abre la Herramienta Recortes de Windows o no hace nada, consulta [Impr Pant no abre Atlas](Solucion-de-Problemas-y-FAQ#impr-pant-no-abre-atlas).

## Conoce la ventana principal

Haz clic con el botón derecho en el icono junto al reloj y elige **Abrir esta ventana**, o pulsa `Ctrl+Mayús+A`.

![Ventana principal](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/es-ES/home-dark.png)

| Página | Para qué |
| --- | --- |
| **Capturar** | Empezar una captura en cualquier modo y decidir qué ocurre después |
| **Recientes** | Editar, copiar, guardar, fijar o arrastrar las capturas de esta sesión |
| **Atajos** | Cambiar las teclas y probar el teclado |
| **Preferencias** | Archivos, anotaciones, apariencia e inicio con Windows |
| **Actualizaciones** | Versión instalada y cómo actualizar |
| **Organización** | Directivas de la empresa y diagnóstico |

El **idioma** y el tema claro u oscuro cambian al instante, en la esquina inferior izquierda de la ventana.

Cerrar la ventana no cierra Atlas: los atajos siguen funcionando. Para cerrarlo, usa **Salir de Atlas** en el menú del icono.

## Dónde están los archivos

| Qué | Dónde |
| --- | --- |
| Imágenes guardadas | `Imágenes\Atlas ScreenShot`, o la carpeta que elijas |
| Preferencias | `%APPDATA%\AtlasScreenShot\settings.json` |
| Registro de errores | `%LOCALAPPDATA%\AtlasScreenShot\Logs\atlas.log` |

Las **capturas recientes solo están en la memoria** y desaparecen al cerrar Atlas, a menos que las guardes. Solo al arrastrar una de ellas a otro programa Atlas crea un PNG, en `%TEMP%\AtlasScreenShot`, y lo borra la primera vez que se abre después de un día.

## Desinstalar

En **Configuración › Aplicaciones › Aplicaciones instaladas**, busca Atlas ScreenShot y elige **Desinstalar**. La tecla `Impr Pant` vuelve a Windows. Tus imágenes y preferencias se conservan; para borrar también las preferencias, elimina la carpeta `%APPDATA%\AtlasScreenShot`.

---

| Anterior | Inicio | Siguiente |
| :--- | :---: | ---: |
| [← Inicio](Inicio-ES) | [Manual](Inicio-ES) | [Capturar la pantalla →](Modos-de-Captura-y-HUD) |
