# ARGVUS Viewer

A viewer for images and PDF documents for the Linux desktop, written in Rust with GTK 4. It opens a file together with the other images and documents of its folder, and it runs on your computer only.

[![License](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)

ARGVUS Viewer is an independent project. It works without the ARGVUS desktop. With the `argvus` package, it uses the ARGVUS theme and language, and `argvus viewer` runs the same command with the same arguments.

## Features

- Images (PNG, JPEG, WebP, GIF, SVG, BMP, TIFF, ICO, JPEG XL, AVIF, HEIC, HEIF) and PDF documents.
- The other files of the folder, followed as they change.
- Zoom, rotation and mirroring on screen, with SVG and PDF pages drawn sharp at each zoom.
- Thumbnails of the folder or of the pages, information about the file, and a slideshow.
- Search in PDF documents, copy, print through the system dialog, and move to the trash.
- Keyboard, mouse, touchpad and drag and drop. The shortcuts are listed in the window.
- Preferences in `config.toml`: thumbnails, sort order and slideshow time.

## Architecture

The Rust workspace has three crates:

| Crate | Package | Role |
|---|---|---|
| `crates/core` | `argvus-viewer-core` | Which files open, their order, the view geometry, the preferences and the translated texts. No GTK |
| `crates/gtk` | `argvus-viewer-gtk` | The GTK 4 window: canvas, toolbar, thumbnails, prompts, PDF through Poppler, printing |
| `crates/main` | `argvus-viewer` | The `argvus-viewer` command: command line and start of the window |

## Dependencies

Runtime (from the Arch Linux package): `cairo`, `gcc-libs`, `gdk-pixbuf2`, `glib2`, `glibc`, `gtk4`, `hicolor-icon-theme` and `poppler-glib`. Optional: `argvus` (ARGVUS theme, language and the `argvus viewer` command), `cups` (printing) and `libheif` (AVIF, HEIC and HEIF images).

Build time: `cargo`, `gtk4-layer-shell` and `pkgconf`.

## Build

ARGVUS Viewer uses shared ARGVUS crates through relative paths (`../argvus/crates/...`). Check out the `argvus` repository next to this one:

```sh
cargo build --workspace --locked
```

See [DEVELOPMENT.md](DEVELOPMENT.md) for the checks, the local package and the release process.

## Installation

Install the package on Arch Linux:

```sh
make install     # builds the local package and installs it with pacman
```

The package installs `/usr/bin/argvus-viewer`, the desktop entry `org.argvus.Viewer.desktop`, the AppStream metadata, the icons and the interface catalogs under `/usr/share/argvus/i18n/`. In the ARGVUS desktop it is the default image and PDF viewer; defaults saved before are kept. Outside ARGVUS, installing it does not change the default applications, and installing it never writes to your home directory.

## Usage

```sh
argvus-viewer                     # start page with the open buttons
argvus-viewer photo.jpg           # one image, with the other images of its folder
argvus-viewer report.pdf --page 3 # a PDF document, opened at page 3
argvus-viewer --slideshow ~/Pictures
```

The full user guide, with the keys, the mouse, the settings, the command line and the troubleshooting, is in [`docs/en/index.md`](docs/en/index.md). Other languages are in the folders under [`docs/`](docs/).

## Data location

```text
$XDG_CONFIG_HOME/argvus/viewer/config.toml   (default: ~/.config/argvus/viewer/config.toml)
```

The viewer reads this file when it starts and writes it when you change the thumbnails, the sort order or the slideshow time.

## Development

See [DEVELOPMENT.md](DEVELOPMENT.md) for the layout, the process model, the translations, the tests and the release process. Contributions are described in [CONTRIBUTING.md](CONTRIBUTING.md).

## License

SPDX: `GPL-3.0-only`. See [LICENSE](LICENSE).
