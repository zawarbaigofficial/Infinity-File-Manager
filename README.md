<p align="center">
  <img src="infinity-file-manager.svg" width="112" alt="Infinity File Manager logo">
</p>

<h1 align="center">Infinity File Manager</h1>

<p align="center">
  The default and only file manager of Infinity OS, written in Rust.<br>
  Tabs · split view · scrubbable video previews · an embedded terminal · language logos for your code.
</p>

![Infinity File Manager in Details view, a Rust file selected and previewed in the details pane](docs/screenshots/details.png)

The default and only file manager for Infinity OS, laid out like Windows 11's Explorer: tabs, an address bar with
breadcrumbs and search, a command bar, a sidebar, the file view, a slim details pane and a status bar.
The look is its own: native GTK3 + cairo with an **opaque Windows 11-style surface by default**,
following the system dark/light mode (Catppuccin Mocha in dark, Latte in light, mauve accent),
and icons drawn in colour. The old transparent glass look is still there as a secondary theme.

## Screenshots

| | |
|---|---|
| ![Icons view of a Pictures folder with thumbnails and a large preview](docs/screenshots/icons.png) | ![Videos view with resolution tags, durations and a scrub bar](docs/screenshots/videos.png) |
| **Icons**: thumbnails, with a large preview and image details on the right | **Videos**: 16:9 frames tagged 4K / 1440p / 1080p; hover and move across a frame to scrub |
| ![Split view: Projects in Details on the left, Pictures in Icons on the right](docs/screenshots/split.png) | ![The embedded terminal open under the file view](docs/screenshots/terminal.png) |
| **Split view** (`Ctrl+\`): two folders side by side; drag across to copy | **Terminal** (`F12`): a zsh pane that can follow the folder you're in |

<p align="center">
  <img src="docs/screenshots/bulk-rename.png" width="420" alt="Bulk Rename dialog previewing night-sky-01.jpg → moon-01.jpg">
  <br><em>Bulk Rename (<code>F2</code> with several files selected): find/replace, numbering and case, with a live preview</em>
</p>

The screenshots are rendered by Infinity File Manager itself (`INFINITY_SNAPSHOT`, see [Run](#run)) from a demo home folder.

## Files

Infinity File Manager is written in Rust. The launcher (`infinity-file-manager`) runs the release build, `rs/target/release/infinity-file-manager`.

| | |
|---|---|
| `rs/` | the app (GTK3, gtk-rs): `cargo build --release` → `rs/target/release/infinity-file-manager`; `cargo test` runs the tests. Cargo lives in `~/.cargo/bin` |
| `rs/assets/fonts/` | the bundled *Infinity File Icons* subset font (MIT, licence beside it), embedded in the binary so toolbar/sidebar icons never render as hex boxes |
| `rs/icon_section/icons/` | language and tool logos from [devicon](https://github.com/devicons/devicon) (MIT, licence beside them), compiled into the binary. `rs/src/iconic.rs` says which file or folder gets which logo; to add one, map it there and rerun `python3 -I rs/tools/devicon-sync.py <devicon checkout>` (its header has the clone command) |
| `infinity-file-manager` | the launcher: runs the release build, and says how to build it if it's missing |
| `install.sh` | make Infinity File Manager the default and only file manager of Infinity OS per user (`--uninstall` hands it back), or system-wide inside the Infinity OS image (`--system`) |

## Appearance and Settings

The default appearance is an **opaque Windows 11-style UI** matching the active dark/light theme.
Open **⋯ → Settings** to switch:

- **Appearance**: *Opaque (Windows 11-style)* (default) or *Transparent glass* (the old look;
  `Ctrl+=` / `Ctrl+-` / `Ctrl+0` adjust its tint, 0–100%).
- **Theme**: *System* (default — follows Infinity Settings' `theme_mode`, then the GNOME
  `color-scheme`, then `GTK_THEME`), *Dark*, or *Light*.

Both persist in `~/.config/infinity-file-manager.json` (`appearance`, `theme`); existing configs
without an `appearance` key migrate to opaque. The dark palette is Catppuccin Mocha (window
`#1e1e2e`, accent mauve `#cba6f7`), the light palette Catppuccin Latte (window `#eff1f5`, white
menus, accent `#8839ef`). Toolbar/sidebar icons come from the bundled *Infinity File Icons* font
embedded in the binary — no system Nerd Font is needed.

## Default file manager

`./install.sh` (already run) makes Infinity File Manager the default and only file manager of Infinity OS.
It needs no root, and works on Ubuntu-based Infinity OS with the stock `xdg-utils`, `desktop-file-utils` and
`systemd` tools (it has a direct fallback if some of them are missing). On Ubuntu it also masks other
`org.freedesktop.FileManager1` service files for this user, so only Infinity File Manager answers "Show in folder".

- **folders** → `org.infinityos.FileManager.desktop` (`xdg-open`, "Open folder", Open With…)
- **`org.freedesktop.FileManager1`** → "Show in folder" in browsers and other apps opens Infinity File Manager.
  A running Nautilus/Thunar keeps that name until it exits (`nautilus -q`, or next login).
- an `infinity-file-manager` command in `~/.local/bin`, and a launcher entry with a *New Window* action.
- Hyprland: `$fileManager` in `~/.config/hypr/conf/programs.conf` (Super+E).

### System-wide install for the Infinity OS ISO build (`--system`)

When the repo sits in the Infinity OS tree, run the release build and then the system-wide install as root:

```sh
cd rs && cargo build --release
cd .. && sudo ./install.sh --system
```

`--system` does not touch any user's home directory. It installs instead:

| What | Where |
|---|---|
| binary (release build) | `/usr/bin/infinity-file-manager` |
| desktop entry | `/usr/share/applications/org.infinityos.FileManager.desktop` |
| icon | `/usr/share/icons/hicolor/scalable/apps/infinity-file-manager.svg` |
| icon font | `/usr/share/fonts/truetype/infinity-file-manager/InfinityFileIcons.ttf` (+ `LICENSE`; decoded from the repo's `.ttf.b64`) |
| D-Bus service | `/usr/share/dbus-1/services/org.freedesktop.FileManager1.service` |
| default folder handler | `inode/directory=org.infinityos.FileManager.desktop` in `/etc/xdg/mimeapps.list` |

It also removes every other `org.freedesktop.FileManager1` service file it finds under `/usr/share`, `/usr/local/share`, `/usr/lib` and `/lib`, so only Infinity File Manager answers "Show in folder" and opens folders in the image.

- Set `DESTDIR=/path/to/rootfs` to stage the files into an image root instead of `/` (the paths written inside the files stay `/usr/bin/...`).
- `sudo ./install.sh --system --uninstall` removes the four files and the folder default again. Removed other services are not restored.
- The image needs `libgtk-3-dev` at build time, and `libvte-2.91-0` at run time for the terminal. Optional tools: `fd` (search), `ffmpeg` and `ffmpegthumbnailer` (video previews), `git` (details).

Infinity File Manager is one process with any number of windows: launching it again — or `Ctrl+N` — opens another
window in the running instance. `infinity-file-manager --service` runs it windowless for D-Bus activation.
`infinity-file-manager --pick-folder OUT [--pick-start DIR]` opens a window with a *Choose* bar and writes the chosen folder
(or nothing, if closed) to the file `OUT` — cide's Ctrl+K Ctrl+O uses it as its folder chooser.

## Layout

- **Tabs**: `Ctrl+T` opens one, `Ctrl+W` closes it (closing the last tab closes the window), and
  `Ctrl+Shift+T` brings back the last tab you closed. Middle-click a folder to open it in a background tab.
- **Address bar**: back, forward, up, refresh. The breadcrumbs start at Home (or System, outside home).
  Each `›` opens a menu of that folder's subfolders, and the first one lists your places and drives. The
  `⌄` at the end lists recent folders. Click the empty part of the bar, `Ctrl+L` or `Alt+D` to type a path.
- **Search** (`Ctrl+F` / `Ctrl+E`) runs a recursive name search under the current folder (`fd`).
  Results show where each file lives, and `Esc` returns to the folder.
- **Command bar**: New, then cut, copy, paste, rename and trash, then Sort, View and `⋯` (more). On the
  right are the Split, Terminal and Details toggles.
- **Split view** (`Ctrl+\`, or Split in the command bar): two folders side by side. Each pane has a title
  with its path, an item count and a `×`; the active one is highlighted and the other's selection goes
  grey. The address bar, sidebar, details pane and status bar follow the active pane. `Tab` or a click
  switches pane. Drag between panes to copy (Shift: move), or press `Shift+F5` / `Shift+F6` to copy /
  move the selection into the other pane's folder (also in the right-click menu). Each pane shows one of
  your tabs, so clicking a tab puts it in the active pane. Closing the split keeps the pane you're in.
- **Details pane** (`Alt+P`) is 284 px wide (256 px on narrower windows). It shows a large preview of the
  selection (image, video still, code or folder) with its details: type, size, dimensions, duration,
  codecs, times, permissions. With nothing selected it summarises the folder. Below 1100 px wide it
  folds away.
- **Status bar**: item count, selection and its size, job progress, and the view switcher.
- **Terminal** (`F12`) is hidden until you ask for it, and it remembers whether it was open.

## Views

| | | |
|---|---|---|
| **Details** | `Ctrl+1` | columns: name, date modified, type, size |
| **Icons** | `Ctrl+2` | thumbnails for pictures, colour icons for the rest |
| **Videos** | `Ctrl+3` | 16:9 frames with duration and resolution tags (4K / 1440p / 1080p …) and a line of size, fps and date. Hover a frame and move across it to scrub through the video |

Infinity File Manager picks the view for each folder. Your Videos folder, or a folder that is mostly videos, opens as
Videos. A folder that is mostly pictures opens as Icons. Everything else opens as Details. If you pick
a view yourself (View menu, `Ctrl+1/2/3`, `Ctrl`+wheel, or the switcher in the status bar), Infinity File Manager
remembers it for that folder.

## Sidebar

- **Home** and **Recent** (GTK's recently-used files, with today's count).
- **Your folders**: Desktop, Documents, Downloads (with a count of new downloads), Pictures, Music and
  Videos, plus any pinned folders (GTK bookmarks, shared with other GTK file managers). `Ctrl+D` pins
  the current folder, and right-click unpins it.
- **This PC** shows internal disks, USB/removable drives and unmounted volumes (via udisks2/GIO)
  with Windows-style usage bars and "free of total" space. Unmounted drives get a **Mount** button,
  removable drives an eject/unmount button, and the list refreshes on hotplug. Clicking **This PC**
  opens the disks view in the main pane (double-click a drive to open it); its chevron collapses
  the section.
- **Network** shows GVfs network mounts, plus Google Drive, WhatsApp and any other cloud or messaging app
  in your launcher. Clicking one opens it in a window of its own beside Infinity File Manager (see *Run*).
- **Trash** shows its item count.

Click **Network** to collapse that section. Middle-click any entry to open it in a new tab.

## File operations

- **Copy / move / link / trash / delete** run on a worker thread. Progress, speed and `✕ CANCEL` sit in
  the status line; the pasted files end up selected.
- **Name clashes** ask once — *Replace* (*Merge* for folders), *Keep Both* (`name (copy 2).ext`), *Skip*
  — with "apply to all". Copying into the same folder keeps both automatically.
- Folders merge, symlinks stay symlinks, a folder can't be put inside itself, read-only folders delete.
- **Trash** uses the freedesktop trash; where a drive has none, Infinity File Manager offers to delete instead.
- **Rename** (F2) selects the stem, not the extension. With several files selected it opens
  **Bulk Rename**: find/replace (regex optional), prefix/suffix, numbering, case, with a live preview
  and clash detection; swaps like `a↔b` work.
- **Properties** (Alt+Enter): type, size (folders counted in the background), times, link target,
  owner, editable permissions, and the default app for the file type.
- **Right-click**: Open With (+ *Other Application…*), your custom actions, Send To, Cut / Copy /
  Copy Path / Paste, Trash, Delete, Rename, Open in New Tab / Window, Pin to Sidebar, Properties.
  Right-clicking empty space adds View, Sort By and Create Folder / Document (from `~/Templates` too).
- **Clipboard** uses `x-special/gnome-copied-files`, so copy/paste works with Nautilus, Nemo, Thunar.
- **Opening files** never picks a web browser for a non-web file; Infinity File Manager prefers real viewers/editors,
  and terminal editors (nvim) open inside its terminal.
- Thumbnails come from the shared freedesktop cache (tumbler, if you have it). Video stills and scrub
  frames come from `ffmpegthumbnailer` / `ffmpeg`, and are cached in `~/.cache/infinity-file-manager/`.

### Custom actions and Send To

- Custom actions live in `~/.config/infinity-file-manager/actions.xml` (name, command with `%f %F %u %U %d %D %n %N`,
  file-type tags, patterns, range, submenu). On first run Infinity File Manager copied your old `~/.config/Thunar/uca.xml`
  there once; it never reads Thunar's file again.
- **Send To**: Mail Recipient (`xdg-email`), Bluetooth (`blueman-sendto`), Desktop (link), mounted
  removable drives (copy), plus any `.desktop` file you drop in `~/.local/share/infinity-file-manager/sendto/`.

## Keys

| Files | | Tabs, views, panes | |
|---|---|---|---|
| arrows (+Shift) · `Ctrl+A` | move / extend · select all | `Ctrl+T` · `Ctrl+W` | new tab · close tab |
| `Enter` · double-click | open | `Ctrl+Tab` · `Ctrl+PgUp / PgDn` | next / previous tab |
| `Ctrl+C / X / V` | copy / cut / paste | `Ctrl+Shift+T` | reopen closed tab |
| `Delete` · `Shift+Delete` | trash · delete | `Ctrl+1 / 2 / 3` · `Ctrl`+wheel | Details · Icons · Videos |
| `F2` | rename (bulk if several) | `Alt+P` | details pane |
| `Ctrl+Shift+N` · `Alt+Enter` | new folder · properties | `Ctrl+L` · `Alt+D` | type a location |
| `Ctrl+N` | new window | `Ctrl+F` · `Ctrl+E` | search |
| `Backspace` · `Alt+← → ↑` | parent · history | `F5` · `Ctrl+R` | refresh |
| type · `Esc` | filter · clear | **Terminal** | |
| `Ctrl+H` | hidden files | `F12` · `F4` | show / hide · `cd` here |
| `Ctrl+D` | pin folder to the sidebar | `Ctrl+`` · `Tab` | files ⇄ terminal (`Tab` switches pane in split view) |
| `Ctrl+= / - / 0` | glass tint (switches to glass) | `Ctrl+Shift+C / V` | copy / paste (files paste as quoted paths) |
| | | `Ctrl+Shift+L` | link: files follow terminal `cd` |
| **Split view** | | | |
| `Ctrl+\` | split / unsplit | `Tab` · click | other pane |
| `Shift+F5` · `Shift+F6` | copy · move into the other pane's folder | `×` · middle-click a pane's title | close that pane |
| **Sidebar** | | | |
| `Ctrl+B` | files ⇄ sidebar | `↑ ↓` · `PgUp / PgDn` · `Home / End` | move |
| `Enter` | open, back to the files | `→` · `Space` | open, stay in the sidebar |
| `Ctrl+Enter` | open in a new tab | `←` · `→` on This PC / Network | collapse · expand (`←` on a drive jumps to its section) |
| `Delete` | unpin a pinned folder | `Esc` · `Tab` | back to the files |

Drag rows out to a browser or the terminal; drop files in to copy (Shift: move, Ctrl+Shift: link).
Settings persist in `~/.config/infinity-file-manager.json`.

## Run

Needs GTK 3 and VTE. On Ubuntu: `sudo apt install libgtk-3-dev libvte-2.91-0` (GTK 3 headers for the build,
VTE for the terminal). Build with `cd rs && cargo build --release`. Then `infinity-file-manager [folder|file]`,
the launcher, or Super+E.
Infinity File Manager tiles like any other app (no float/size rule in `~/.config/hypr/conf/windowrule.conf`; its dialogs
float on their own). Below 1100px wide (for example, tiled next to Drive) the details pane folds away and
the sidebar slims down.

**Cloud** entries open *here*: click Google Drive / WhatsApp and Infinity File Manager launches it in a window of its own
(`--new-window` for browser launchers, so it doesn't just add a tab to Opera on another workspace), moves
it to Infinity File Manager's workspace and focuses it — the tiler puts it beside Infinity File Manager, so files can be dragged across.
Clicking again brings the same window back.

**Terminal**: Infinity File Manager sets `INFINITY=1`; `~/.zshrc` reads it and shows a quiet prompt (no pokemon-colorscripts,
no oh-my-posh). Other terminals are unaffected.

`INFINITY_SNAPSHOT=/tmp/x.png [INFINITY_SNAPSHOT_BG=wall.png] [INFINITY_SIZE=1848x1066] ./infinity-file-manager` renders the window
to a PNG and exits (`INFINITY_SNAPSHOT_KEEP=1` keeps it running afterwards).
