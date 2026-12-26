---
title: ARGVUS Viewer
description: Muestra imágenes y documentos PDF, una carpeta a la vez, con zoom, rotación, miniaturas, búsqueda, presentación, impresión y teclado.
---

# ARGVUS Viewer

ARGVUS Viewer abre imágenes y documentos PDF. Muestra las demás imágenes y documentos de la misma carpeta, para recorrerlos con el teclado o con el ratón. Funciona solo en su equipo. No tiene acceso a la red y no envía telemetría.

ARGVUS Viewer funciona sin el escritorio ARGVUS. Con el paquete `argvus`, usa el tema y el idioma de ARGVUS, y `argvus viewer` ejecuta el mismo comando con los mismos argumentos.

```bash
argvus-viewer                     # página de inicio con los botones de abrir
argvus-viewer foto.jpg            # una imagen, con las demás imágenes de la carpeta
argvus-viewer informe.pdf         # un documento PDF
argvus-viewer ~/Imágenes          # una carpeta, desde su primer archivo
```

## Abrir archivos

Indique un archivo, una carpeta o varios archivos en la línea de comandos, suéltelos sobre la ventana, o use la barra de herramientas y **Ctrl+O** (archivos) o **Ctrl+Mayús+O** (carpeta).

- Un archivo se abre junto con los demás archivos compatibles de su carpeta, en el orden de los nombres. Las subcarpetas y los archivos ocultos no aparecen en la lista.
- Una carpeta se abre en su primer archivo.
- Varios archivos muestran solo esos archivos, en el orden indicado.
- Cada inicio abre su propia ventana, y el título de la ventana es el nombre del archivo.
- La lista sigue a la carpeta. Los archivos nuevos, eliminados y renombrados aparecen por sí solos.
- En una carpeta, los archivos se reconocen por su extensión. Un archivo que usted indica también se reconoce como PDF por su contenido.

Formatos admitidos: PNG, JPEG, WebP, GIF (también animado), SVG, BMP, TIFF, ICO, JPEG XL, AVIF, HEIC y HEIF (estos necesitan `libheif`), y PDF. Otras imágenes que GdkPixbuf puede decodificar se abren cuando las indica directamente.

## Moverse entre archivos y páginas

- **Derecha** e **Izquierda** (o **L** y **H**) mueven una imagen o página más grande que la ventana. Cuando cabe, pasan a la página siguiente o anterior, o al archivo siguiente o anterior cuando hay una sola página.
- **Abajo** y **Arriba** desplazan una imagen o página más grande.
- **N** y **P** van al archivo siguiente y anterior. **Av Pág** y **Re Pág** van a la página siguiente y anterior.
- **Espacio** desplaza el resto de la página y después pasa a la página o al archivo siguiente. **Retroceso** vuelve atrás.
- **Inicio** y **Fin** van a la primera y a la última página o archivo.
- **G** (o **Ctrl+G**) pide un número: una página de un PDF, o un archivo de la carpeta.

## Zoom y rotación

- **+** y **-** amplían y reducen el zoom, por pasos. **0** ajusta la imagen a la ventana, **W** ajusta el ancho, y **1** muestra el tamaño real.
- Los dibujos (SVG) y las páginas PDF se dibujan de nuevo en cada zoom, y se mantienen nítidos.
- **R** gira a la derecha, y **Mayús+R** gira a la izquierda. **M** y **Mayús+M** reflejan en horizontal o en vertical.
- Las fotos se giran según su orientación EXIF al abrirse.
- La rotación y el reflejo solo cambian lo que se ve en pantalla. El visor nunca modifica un archivo.

## Miniaturas e información

- **T** muestra u oculta la franja de imágenes pequeñas. Muestra los archivos de la carpeta, o las páginas cuando hay abierto un PDF con varias páginas.
- **I** muestra el panel de información: nombre, carpeta, tipo, título, autor, páginas o dimensiones, tamaño y fecha de modificación. El título y el autor aparecen solo en los documentos PDF.

## Presentación y pantalla completa

- **S** (o **F5**) inicia una presentación en pantalla completa. Cada archivo o página se muestra 5 segundos de forma predeterminada. **[** hace la presentación más rápida y **]** más lenta, de 1 a 60 segundos.
- Mientras la presentación se ejecuta, la pantalla no entra en suspensión. Un PDF protegido con contraseña se omite.
- **F** (o **F11**) activa o desactiva la pantalla completa. En pantalla completa, la barra de herramientas aparece mientras el puntero se mueve.
- **A** pausa o reproduce una imagen animada.

## Documentos PDF

- Un PDF muestra una página a la vez. **Av Pág** y **Re Pág** cambian de página, y la rueda del ratón desplaza la página.
- **Ctrl+F** (o **/**) busca texto en el documento. **Intro** va a la siguiente coincidencia y **Mayús+Intro** a la anterior. Las coincidencias se resaltan.
- Un PDF protegido con contraseña pide la contraseña. La contraseña se guarda solo en memoria mientras el documento está abierto.
- **Ctrl+C** copia el texto de la página.

## Copiar, imprimir y papelera

- **Ctrl+C** copia la imagen, o el texto de la página de un PDF.
- **Ctrl+Mayús+C** copia la ruta del archivo.
- **Ctrl+P** abre el diálogo de impresión del sistema. Las imágenes se ajustan a la hoja, giradas como se ven en pantalla. En un PDF, el diálogo empieza en la página que está en pantalla. La impresión necesita CUPS.
- **E** abre el archivo en otra aplicación, que usted elige.
- **Supr** mueve el archivo a la papelera del escritorio. El visor pregunta antes, y **Cancelar** queda seleccionado.

## Teclado

La primera tecla de cada fila aparece en la página de atajos. Las demás teclas también funcionan. Ctrl+Q y Q cierran la ventana.

| Tecla | También | Acción |
|---|---|---|
| → | L | Siguiente, o mover a la derecha |
| ← | H | Anterior, o mover a la izquierda |
| ↓ | J | Mover hacia abajo |
| ↑ | K | Mover hacia arriba |
| N | | Archivo siguiente |
| P | | Archivo anterior |
| Page Down | | Página siguiente |
| Page Up | | Página anterior |
| Space | | Continuar |
| Backspace | Shift+Space | Retroceder |
| Home | | Primera página o archivo |
| End | | Última página o archivo |
| G | Ctrl+G | Ir a página o archivo |
| Ctrl+F | / | Buscar en el documento |
| + | =, Ctrl++, Ctrl+= | Acercar |
| - | Ctrl+- | Alejar |
| 0 | Ctrl+0 | Ajustar a la ventana |
| 1 | | Tamaño real |
| W | | Ajustar al ancho |
| R | | Girar a la derecha |
| Shift+R | | Girar a la izquierda |
| M | | Reflejar en horizontal |
| Shift+M | | Reflejar en vertical |
| F | F11 | Pantalla completa |
| S | F5 | Presentación |
| [ | | Presentación más rápida |
| ] | | Presentación más lenta |
| A | | Pausar o reproducir la animación |
| T | | Miniaturas |
| I | | Información |
| O | | Ordenar por nombre o más recientes |
| Ctrl+O | | Abrir archivos |
| Ctrl+Shift+O | | Abrir una carpeta |
| E | | Abrir con otra aplicación |
| Ctrl+R | | Volver a leer |
| Ctrl+C | | Copiar imagen o texto de la página |
| Ctrl+Shift+C | | Copiar la ruta |
| Ctrl+P | | Imprimir |
| Delete | | Mover a la papelera |
| ? | F1 | Atajos |
| Q | Ctrl+Q | Cerrar |

**Escape** sale de lo que esté abierto por último: la página de atajos, una pregunta, la presentación o la pantalla completa. No cierra la ventana.

## Ratón

| Acción | Efecto |
|---|---|
| Rueda | Amplía una imagen. Desplaza un PDF. |
| Ctrl+rueda | Amplía |
| Desplazamiento en el panel táctil | Mueve una imagen o página |
| Pellizcar (panel táctil) | Amplía |
| Arrastrar | Mueve una imagen o página |
| Doble clic | Pantalla completa |
| Botones laterales | Archivo anterior y siguiente |
| Clic en una miniatura | Abre ese archivo o página |
| Soltar archivos o una carpeta | Los abre |

## Configuración

La ventana guarda las preferencias en `$XDG_CONFIG_HOME/argvus/viewer/config.toml` (predeterminado `~/.config/argvus/viewer/config.toml`) cuando usted las cambia.

| Ajuste | Clave | Valores | Predeterminado | Cambiado con |
|---|---|---|---|---|
| Miniaturas | `thumbnails` | `true`, `false` | `true` | T |
| Orden | `sort` | `"name"`, `"newest"` | `"name"` | O |
| Tiempo de presentación | `slideshow_seconds` | 1 a 60 | `5` | [ y ] |

Un archivo que no es válido se ignora, y se usan los valores predeterminados.

## Línea de comandos

```text
argvus-viewer [RUTA]... [-f|--fullscreen] [-s|--slideshow] [-p|--page NÚMERO]
              [--completions SHELL] [-h|--help] [-V|--version]
```

- `RUTA` es un archivo o una carpeta. Se aceptan direcciones `file://` de un gestor de archivos.
- `-f` abre en pantalla completa. `-s` inicia una presentación en pantalla completa.
- `-p NÚMERO` abre un documento en esa página. Las páginas se cuentan desde 1.
- `--completions SHELL` imprime el script de autocompletado de `bash`, `elvish`, `fish`, `powershell` o `zsh`.

## Aplicación predeterminada

En el escritorio de ARGVUS, ARGVUS Viewer es el visor de imágenes y de PDF predeterminado. Los predeterminados guardados antes se mantienen. Para seleccionarlo, abra ARGVUS Control Center, vaya a **Preferencias > Aplicaciones predeterminadas** y elija **ARGVUS Viewer** en **Visor de imágenes** y en **Visor de PDF**. Fuera de ARGVUS, instalar el paquete no cambia las aplicaciones predeterminadas.

## Solución de problemas

- **Los archivos AVIF, HEIC o HEIF no se abren.** Instale `libheif`. Sin él, la ventana indica que el archivo no se pudo abrir y muestra el motivo que da el cargador.
- **La impresión no funciona.** Instale `cups`. Las impresoras se añaden en ARGVUS Control Center, en **Hardware y conectividad > Impresoras**.
- **Una imagen aparece girada al revés.** El visor sigue la orientación guardada en la foto. Use **R** o **Mayús+R** para girarla en pantalla; el archivo no cambia.
