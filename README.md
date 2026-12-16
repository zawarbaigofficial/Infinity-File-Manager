# Infinity File Manager

<div align="center"><img src="Icon/icon.png" alt="Infinity File Manager icon" width="160" /></div>

A fast, modern file manager for Linux, built with Rust and Slint.

The design was heavily inspired by [Nemo](https://github.com/linuxmint/nemo), which covered almost all my needs perfectly. The main pain points that led me to write my own: occasional crashes, icon flickering on mixed-DPI setups with multiple monitors, and very slow thumbnail rendering when browsing directories with thousands of images.

> **Linux only.** The app uses zbus (UDisks2), MTP and inotify - no Windows/macOS support is planned.

<div align="center"><img src="https://github.com/user-attachments/assets/36fe3429-0eb1-4375-a55c-f47ae69343eb" alt="screenshoot" width="800" /></div>

## Features

- Two-pane split view - independent tabs, history and listing per pane, resizable divider
- Tabs with per-tab history (back/forward/up)
- Grid and list views with resizable/toggleable columns, independent icon/row size scrubber
- Places sidebar - Computer/Places/Devices/Bookmarks, with per-device disk-usage bar
- Device support - UDisks2 mounting via zbus, MTP device detection
- File operations - copy, move, delete/trash, rename, bulk rename with template patterns
- Archives - compress and extract common formats
- Search, properties (with deep directory size counting), bulk-open confirmation
- Bookmarks, monochrome/colored icon sets, dark and light themes (dark by default)
- Custom app icon (`Icon/icon.png`) used for the window and taskbar
- Default file manager integration - desktop entry, hicolor icons, folder and `file://` URI handling, and the `org.freedesktop.FileManager1` D-Bus service (`ShowFolders`, `ShowItems`, `ShowItemProperties`)
- **No automatic folder watching by default** - this is intentional: it keeps the app lean and fast even in directories with thousands of files. An opt-in filesystem watcher exists as an experimental setting.

## Install as the default file manager

```bash
just install
```

This command does four things:

1. Builds the release binary and installs it to `~/.local/bin` (set `PREFIX=/usr/local` for a system-wide install).
2. Installs the desktop entry `infinity-file-manager.desktop`.
3. Installs the app icons for the standard icon sizes.
4. Registers Infinity File Manager as the default handler for folders (`inode/directory`) and `file://` URIs (`x-scheme-handler/file`) with `xdg-mime`.

To register the default handler again without reinstalling, run:

```bash
just set-default
```

After that, clicking a folder in your desktop, opening a folder from another app, or using "Open containing folder" in a browser uses Infinity File Manager. Other apps can also call the standard `org.freedesktop.FileManager1` D-Bus service (`ShowFolders`, `ShowItems`, `ShowItemProperties`).

## Build & run

```bash
cargo build --release
# binary: target/release/infinity-file-manager
```

Or with `just`:

```bash
just run     # debug
just runr    # release
```

### Command line

```bash
infinity-file-manager [PATH|URI]...
infinity-file-manager ~/Downloads          # open a folder
infinity-file-manager ~/Downloads/a.txt    # open the folder and select the file
infinity-file-manager --help
```

Local paths and `file://` URIs are supported. If you pass several files from the same folder, all of them are selected.

### Prebuilt Linux binary (GitHub Actions)

Every push builds the app on GitHub Actions and uploads the binary as the artifact `infinity-file-manager-linux-x64`:

1. Open the [Actions](https://github.com/zawarbaigofficial/Infinity-File-Manager/actions) tab.
2. Select the latest successful **Build** run.
3. Download `infinity-file-manager-linux-x64` from **Artifacts**.
4. Make it executable: `chmod +x infinity-file-manager`.

### Release binaries (Linux, portable)

Requires [cargo-zigbuild](https://github.com/rust-cross/cargo-zigbuild) and a Rust target:

```bash
cargo install cargo-zigbuild
rustup target add x86_64-unknown-linux-gnu
just binaries   # output: binaries/linux_infinity-file-manager
```

## License

GPL-3.0-only - see [LICENSE](LICENSE)

---

> **Note:** this project was developed with AI assistance (Claude Code).
