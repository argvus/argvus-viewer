---
title: ARGVUS Viewer
description: Shows images and PDF documents, one folder at a time, with zoom, rotation, thumbnails, search, slideshow, printing and the keyboard.
---

# ARGVUS Viewer

ARGVUS Viewer opens images and PDF documents. It shows the other images and documents of the same folder, so you can go through them with the keyboard or the mouse. It runs on your computer only. It has no network access and sends no telemetry.

ARGVUS Viewer works without the ARGVUS desktop. With the `argvus` package, it uses the ARGVUS theme and language, and `argvus viewer` runs the same command with the same arguments.

```bash
argvus-viewer                     # start page with the open buttons
argvus-viewer photo.jpg           # one image, with the other images of its folder
argvus-viewer report.pdf          # one PDF document
argvus-viewer ~/Pictures          # a folder, from its first file
```

## Open files

Give a file, a folder or several files on the command line, drop them on the window, or use the toolbar and **Ctrl+O** (files) or **Ctrl+Shift+O** (folder).

- One file opens with the other supported files of its folder, in the order of their names. Subfolders and hidden files are not listed.
- A folder opens at its first file.
- Several files show only those files, in the order given.
- Each start opens its own window, and its title is the file name.
- The list follows the folder. New, removed and renamed files appear by themselves.
- Files in a folder are recognised by their extension. A file you name is also recognised as a PDF by its content.

Supported formats: PNG, JPEG, WebP, GIF (also animated), SVG, BMP, TIFF, ICO, JPEG XL, AVIF, HEIC and HEIF (these need `libheif`), and PDF. Other images that GdkPixbuf can decode open when you name them directly.

## Move between files and pages

- **Right** and **Left** (or **L** and **H**) move a picture or page that is larger than the window. When it fits, they go to the next or previous page, or to the next or previous file when there is one page.
- **Down** and **Up** scroll a larger picture or page.
- **N** and **P** go to the next and previous file. **Page Down** and **Page Up** go to the next and previous page.
- **Space** scrolls the rest of the page, then goes on to the next page or file. **Backspace** goes back.
- **Home** and **End** go to the first and the last page or file.
- **G** (or **Ctrl+G**) asks for a number: a page of a PDF, or a file of the folder.

## Zoom and rotate

- **+** and **-** zoom in and out, in steps. **0** fits the picture in the window, **W** fits its width, and **1** shows the real size.
- Drawings (SVG) and PDF pages are drawn again at each zoom, so they stay sharp.
- **R** rotates right, and **Shift+R** rotates left. **M** and **Shift+M** mirror left and right, or top and bottom.
- Photos are turned according to their EXIF orientation when they open.
- Rotation and mirroring only change what is on screen. The viewer never changes a file.

## Thumbnails and information

- **T** shows or hides the strip of small images. It shows the files of the folder, or the pages when a PDF with several pages is open.
- **I** shows the information panel: name, folder, type, title, author, pages or dimensions, size and modification date. Title and author appear for PDF documents only.

## Slideshow and full screen

- **S** (or **F5**) starts a slideshow in full screen. Each file or page stays for 5 seconds by default. **[** makes each slide faster and **]** slower, from 1 to 60 seconds.
- While a slideshow runs, the screen does not go to sleep. A password-protected PDF is skipped.
- **F** (or **F11**) toggles full screen. In full screen, the toolbar appears while the pointer moves.
- **A** pauses or plays an animated image.

## PDF documents

- A PDF shows one page at a time. **Page Up** and **Page Down** change the page, and the wheel scrolls the page.
- **Ctrl+F** (or **/**) finds text in the document. **Enter** goes to the next match and **Shift+Enter** to the previous one. The matches are highlighted.
- A password-protected PDF asks for its password. The password is kept only in memory while the document is open.
- **Ctrl+C** copies the text of the page.

## Copy, print and trash

- **Ctrl+C** copies the image, or the text of the page of a PDF.
- **Ctrl+Shift+C** copies the path of the file.
- **Ctrl+P** opens the system print dialog. Images are fitted on the page, turned as they are on screen. For a PDF, the print dialog starts at the page on screen. Printing needs CUPS.
- **E** opens the file in another application, which you choose.
- **Delete** moves the file to the desktop trash. The viewer asks first, and **Cancel** is focused.

## Keyboard

The first key of each row is shown in the help page. The other keys work too. Ctrl+Q and Q close the window.

| Key | Also | Action |
|---|---|---|
| → | L | Next, or move right |
| ← | H | Previous, or move left |
| ↓ | J | Move down |
| ↑ | K | Move up |
| N | | Next file |
| P | | Previous file |
| Page Down | | Next page |
| Page Up | | Previous page |
| Space | | Continue |
| Backspace | Shift+Space | Go back |
| Home | | First page or file |
| End | | Last page or file |
| G | Ctrl+G | Go to page or file |
| Ctrl+F | / | Find in the document |
| + | =, Ctrl++, Ctrl+= | Zoom in |
| - | Ctrl+- | Zoom out |
| 0 | Ctrl+0 | Fit in the window |
| 1 | | Real size |
| W | | Fit the width |
| R | | Rotate right |
| Shift+R | | Rotate left |
| M | | Mirror left and right |
| Shift+M | | Mirror top and bottom |
| F | F11 | Full screen |
| S | F5 | Slideshow |
| [ | | Faster slideshow |
| ] | | Slower slideshow |
| A | | Pause or play the animation |
| T | | Thumbnails |
| I | | Information |
| O | | Sort by name or newest |
| Ctrl+O | | Open files |
| Ctrl+Shift+O | | Open a folder |
| E | | Open with another application |
| Ctrl+R | | Read again |
| Ctrl+C | | Copy image or page text |
| Ctrl+Shift+C | | Copy the path |
| Ctrl+P | | Print |
| Delete | | Move to the trash |
| ? | F1 | Shortcuts |
| Q | Ctrl+Q | Close |

**Escape** leaves the innermost thing that is open: the shortcuts page, a question, the slideshow or full screen. It does not close the window.

## Mouse

| Action | Effect |
|---|---|
| Wheel | Zooms an image. Scrolls a PDF. |
| Ctrl+wheel | Zooms |
| Touchpad scroll | Moves a picture or page |
| Pinch (touchpad) | Zooms |
| Drag | Moves a picture or page |
| Double click | Full screen |
| Side buttons | Previous and next file |
| Click a thumbnail | Opens that file or page |
| Drop files or a folder | Opens them |

## Settings

The window saves its preferences to `$XDG_CONFIG_HOME/argvus/viewer/config.toml` (default `~/.config/argvus/viewer/config.toml`) when you change them.

| Setting | Key | Values | Default | Changed with |
|---|---|---|---|---|
| Thumbnails | `thumbnails` | `true`, `false` | `true` | T |
| Sort | `sort` | `"name"`, `"newest"` | `"name"` | O |
| Slideshow time | `slideshow_seconds` | 1 to 60 | `5` | [ and ] |

A file that is not valid is ignored, and the defaults are used.

## Command line

```text
argvus-viewer [PATH]... [-f|--fullscreen] [-s|--slideshow] [-p|--page NUMBER]
              [--completions SHELL] [-h|--help] [-V|--version]
```

- `PATH` is a file or a folder. `file://` addresses from a file manager are accepted.
- `-f` opens in full screen. `-s` starts a slideshow in full screen.
- `-p NUMBER` opens a document at that page. Pages are counted from 1.
- `--completions SHELL` prints the completion script of `bash`, `elvish`, `fish`, `powershell` or `zsh`.

## Default application

In the ARGVUS desktop, ARGVUS Viewer is the default image and PDF viewer. Defaults saved before are kept. To select it, open ARGVUS Control Center, go to **Preferences > Default Apps**, and choose **ARGVUS Viewer** for **Image Viewer** and **PDF Viewer**. Outside ARGVUS, installing the package does not change the default applications.

## Troubleshooting

- **AVIF, HEIC or HEIF files do not open.** Install `libheif`. Without it, the window says the file could not be opened and gives the reason of the loader.
- **Printing does not work.** Install `cups`. Printers are added in ARGVUS Control Center, under **Hardware & Connectivity > Printers**.
- **A picture is turned the wrong way.** The viewer follows the orientation stored in the photo. Use **R** or **Shift+R** to turn it on screen; the file is not changed.
