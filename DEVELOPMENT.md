# Development

Guide for developers who build, test and package ARGVUS Viewer (part of the [ARGVUS](https://github.com/argvus) organization).

## Layout

```text
crates/
  core/     argvus-viewer-core: which files open (kind.rs), the folder list
            and its order (playlist.rs), the view geometry (viewport.rs),
            preferences (settings.rs) and translated texts (texts.rs)
  gtk/      argvus-viewer-gtk: the GTK 4 window
            lib.rs (entry point, Options), window.rs (widgets and actions),
            actions.rs (the shortcut table), input.rs (keys, pointer, wheel,
            touch, drop), viewing.rs (opening, pages, search, folder watch),
            canvas.rs (drawing the view), picture.rs (images and animation),
            pdf.rs (Poppler, in its own thread), document.rs (the open file of
            any kind), strip.rs (thumbnails), prompt.rs (questions and
            confirmations), print.rs (print dialog), information.rs (panel),
            help.rs (shortcuts page), style.rs and widgets.rs
  main/     argvus-viewer: the command (main.rs, clap arguments and completions)
packaging/
  archlinux/
    pkgbuilds/
      local/   PKGBUILD for local builds (from the working tree)
      remote/  PKGBUILD for release builds (from a version tag)
    src/       package-owned files: desktop entry, AppStream metadata, icons
               and the i18n catalogs (usr/share/argvus/i18n/<locale>/viewer.json)
docs/         user guide, one folder per locale (index.md)
tools/sh/     source archive and makepkg driver (pkgbuild_local.sh) and the
              skeleton sync check (sync-skeleton.sh)
hooks/        optional git hooks (see hooks/README.md)
```

The only binary is `/usr/bin/argvus-viewer`. The window runs in the process of the command; there is no daemon and no background service.

## Process model

- `argvus-viewer` starts one GTK application with the flag `NON_UNIQUE`, so each start opens its own window.
- The window never decodes a file in its own thread. Images and drawings are read with `gio::spawn_blocking`, and an animation is played by a thread that sends each frame to the window.
- Each open PDF document lives in a thread of its own (`pdf.rs`), because Poppler objects belong to one thread. The window sends it jobs (render, text, find, thumbnails) and waits for the answers.
- A file that is opened again while another one is still loading is dropped when its answer arrives: the window counts the requests (`opening`, `showing`, `animation`).
- The folder is watched with `gio::FileMonitor`. Changes are read once after 400 ms, and the open file is reloaded when it is the one that changed.
- The window keeps the screen awake while a slideshow runs, through an idle inhibitor of the application.
- Files are moved to the trash with `gio` (`trash_future`), so they are not deleted.
- The viewer never writes to a file it shows. Rotation and mirroring are only part of the view.

## Shortcuts

`crates/gtk/src/actions.rs` is the only table of the shortcuts. The keyboard, the toolbar tooltips, the footer hints and the shortcuts page all read it, so a key and its text cannot differ.

- Each `Shortcut` has an `Action`, an i18n key of its name and the keys in GTK accelerator syntax. The first key is the one shown.
- Adding an action needs: a variant of `Action`, a row in `SHORTCUTS`, a branch in `Ui::run` (`window.rs`), and the name in every catalog. The test `every_shortcut_is_listed_once` rejects a key listed twice.
- The numeric keypad works as the main keys (`main_keyboard` in `actions.rs`).
- The user guide lists the shortcuts in every language under `docs/`. Update each language in the same change.

## Settings

`crates/core/src/settings.rs` owns the model, the file and the defaults.

- File: `$XDG_CONFIG_HOME/argvus/viewer/config.toml`, or `~/.config` when `XDG_CONFIG_HOME` is not an absolute path.
- Keys: `thumbnails` (bool, default `true`), `sort` (`name` or `newest`, default `name`) and `slideshow_seconds` (default 5, kept between 1 and 60 on load and on change).
- A file that does not parse is logged and the defaults are used. A missing key takes its default (`#[serde(default)]`).
- The window saves the file with a temporary file and a rename, so a reader never sees half a file. Changes come from the keys `t`, `o`, `[` and `]`.

To add a setting: add it to `Settings` with its default, change the window where it is used, and update the user guide in every language.

## Translations

The interface strings are in `packaging/archlinux/src/usr/share/argvus/i18n/<locale>/viewer.json`, one catalog per locale: `ar`, `bn-BD`, `de-DE`, `en-US` (canonical fallback), `es-ES`, `fr-FR`, `hi-IN`, `id-ID`, `it-IT`, `ja-JP`, `ko-KR`, `pt-BR`, `pt-PT`, `ru-RU`, `tr-TR`, `ur-PK`, `vi-VN` and `zh-CN`.

- The language comes from the ARGVUS language file (`locale.conf`) when it exists, otherwise from `LC_ALL`, `LC_MESSAGES` or `LANG`. The default is `en_US.UTF-8` (`crates/core/src/texts.rs`).
- Right-to-left layout is used for Arabic and Urdu, from the catalog metadata or from the language subtag.
- `.cargo/config.toml` sets `ARGVUS_I18N_DIR` to the catalogs of this tree, so `cargo run` and `cargo test` use them before the package is installed. A value already set in the environment wins.
- Add or change a key in every catalog in the same change, with the same key names. `en-US` is the reference.

## Dependency strategy

- The shared ARGVUS crates are path dependencies on `../argvus/crates/...`: `argvus-i18n-core` (imported as `argvus-i18n`), `argvus-theme` and `argvus-theme-selector`. A checkout of the `argvus` repository must sit next to this one.
- `Cargo.lock` is committed. Builds and tests use `--locked`.
- Versions of the external crates follow the `argvus` workspace, so the ecosystem builds one copy of each (see the comment in the root `Cargo.toml`).
- The toolchain is pinned in `rust-toolchain.toml`.
- The remote PKGBUILD takes the shared crates from a pinned `argvus` commit (`_argvus_commit`). The local PKGBUILD reads them from the working tree.

## Build and check

```sh
cargo build --workspace --locked   # make rust-build
make check                         # lint-shell, fmt-check, clippy (-D warnings), test
make release                       # check, then the release build
make build                         # the local package in build/dist/
```

Makefile targets:

| Target | Purpose |
|---|---|
| `make rust-build` | Debug build of the workspace |
| `make release` | Runs `make check`, then the release build |
| `make check` | `lint-shell`, `fmt-check`, `clippy` and `test` |
| `make fmt`, `make fmt-check` | Format the code, or check the formatting |
| `make clippy`, `make test` | Clippy with all targets and features, or the workspace tests |
| `make audit`, `make deny`, `make machete` | Security advisories, licenses and sources, unused dependencies |
| `make package` (`make build`) | The local package in `build/dist/`. Checks run first unless nothing changed since the last build |
| `make build FORCE=1` | Runs the checks and builds again |
| `make install` | Installs the local package with `sudo pacman -U` |
| `make validate` | Checks the shared packaging files against their template (`tools/sh/sync-skeleton.sh --check`), shellcheck, `cargo metadata --locked` and `makepkg --printsrcinfo` for both PKGBUILDs |
| `make changelog` | Regenerates `CHANGELOG.md` with git-cliff |
| `make clean` | Removes `build/` and the Cargo outputs |

## Tests

Unit tests live next to the code:

- `crates/core`: the file kinds (`kind.rs`), the folder list and its order (`playlist.rs`), the view geometry (`viewport.rs`), the preferences (`settings.rs`) and the locale rules (`texts.rs`).
- `crates/gtk`: the shortcut table (`actions.rs`), the PDF loader and renderer on a sample document (`pdf.rs`) and the entry point (`lib.rs`).
- `crates/main`: the command line (`main.rs`).

Run them with `make test`, or one crate with `cargo test -p argvus-viewer-core`.

## Packaging

- Both PKGBUILDs install the binary with `install -Dm755` and the files with `install -Dm644`. `package()` never calls `make install` and never writes to `$HOME`.
- The package has `depends` on the GTK and Poppler libraries, and `optdepends` on `argvus`, `cups` and `libheif`. It does not depend on `argvus`.
- The package README is installed under `/usr/share/doc/argvus-viewer/`, and the license under `/usr/share/licenses/argvus-viewer/`.
- The CI workflow (`.github/workflows/ci.yml`) validates the sources, builds the local package, and lints the PKGBUILDs and the built package with `namcap`. A second job runs `cspell` with `cspell.json`.

## Documentation

- The user guide is `docs/<locale>/index.md`, one page per language. The English page is the reference; the other pages keep the same headings and tables.
- The product name stays "ARGVUS Viewer" in every language.
- Update every language folder that exists in the same change, whenever a shortcut, a setting, a command, a path or a behaviour changes.

## Changelog and release

`CHANGELOG.md` is generated from Conventional Commits with git-cliff (`cliff.toml`, `make changelog`). Run it before tagging a release, commit the result, then tag.

The version is `0.1.0` in the workspace `Cargo.toml` and in both PKGBUILDs (`pkgver`). Keep them in step before tagging.

Pushing a tag `v*` is the trigger of the release workflow (`.github/workflows/release.yml`).

## GitLab CI

`.gitlab-ci.yml` includes `ci/gitlab/arch-package.yml` from the GitLab project `orbitbits/packaging` (branch `main`). It sets only the inputs that differ from the defaults, such as `pkgbuild_dir` and `validate_command`.

- Merge request: `validate` runs `validate_command` as an unprivileged user, and `spellcheck` runs cspell on the changed files.
- Push to the default branch: the same two jobs are manual, to save GitLab compute minutes.
- Tag `v*`: `package` runs `make validate`, builds the Arch package, writes `SHA256SUMS` and keeps the artifact for one day. `release` creates the GitLab release. `publish` asks `orbitbits/packaging` to publish the package.

If the PKGBUILD names ARGVUS sources as GitHub archives, `package` creates them from the GitLab clones with `git archive`, so the PKGBUILD does not change. No secret is needed: `publish` uses `CI_JOB_TOKEN`.

GitLab and GitHub are independent. Push a tag to each platform to release there. Each platform builds its own copy, so the files of one version can differ. Configure only one of the two repositories as a package source.

## Troubleshooting

- **The window shows a file name and "could not be opened"**: the reason after the name comes from the loader. For AVIF, HEIC and HEIF, install `libheif`.
- **Printing fails**: install `cups`. The error of the print system is shown in the status line.
- **Logs**: the command logs warnings by default. Set `RUST_LOG` (for example `RUST_LOG=debug`) to change the level.
