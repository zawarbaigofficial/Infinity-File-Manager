#!/usr/bin/env bash
set -euo pipefail

HERE="$(dirname "$(readlink -f "$0")")"
APP_ID="org.infinityos.FileManager"
DESKTOP="$APP_ID.desktop"
SERVICE="org.freedesktop.FileManager1"
SYSTEM=0
UNINSTALL=0

for arg in "$@"; do
    case "$arg" in
        --system) SYSTEM=1 ;;
        --uninstall) UNINSTALL=1 ;;
        *)
            echo "usage: $0 [--system] [--uninstall]" >&2
            exit 2
            ;;
    esac
done

exec_quote() {
    local s="$1"
    s="${s//\\/\\\\}"
    s="${s//\"/\\\"}"
    s="${s//\`/\\\`}"
    s="${s//\$/\\\$}"
    printf '"%s"' "$s"
}

folder_default() {
    if command -v xdg-mime >/dev/null 2>&1; then
        xdg-mime query default inode/directory 2>/dev/null || true
    elif command -v gio >/dev/null 2>&1; then
        LC_ALL=C gio mime inode/directory 2>/dev/null | sed -n 's/^Default application for .*: //p' | head -n 1 || true
    elif [[ -f "$MIMEAPPS" ]]; then
        awk -F= '
            /^\[/ { sec = $1 }
            sec == "[Default Applications]" && $1 == "inode/directory" { print $2; exit }
        ' "$MIMEAPPS" 2>/dev/null || true
    fi
}

edit_default_key() {
    local desk="$1" tmp
    mkdir -p "$(dirname "$MIMEAPPS")"
    [[ -f "$MIMEAPPS" ]] || : > "$MIMEAPPS"
    tmp="$MIMEAPPS.tmp.$$"
    awk -v desk="$desk" '
        BEGIN { done = 0; seen = 0; insec = 0 }
        /^\[/ {
            if (insec && !done && desk != "") { print "inode/directory=" desk; done = 1 }
            insec = ($0 == "[Default Applications]")
            if (insec) seen = 1
            print
            next
        }
        insec && /^inode\/directory=/ {
            if (!done) {
                if (desk != "") print "inode/directory=" desk
                done = 1
            }
            next
        }
        { print }
        END {
            if (!done && desk != "") {
                if (!seen) print "[Default Applications]"
                print "inode/directory=" desk
            }
        }
    ' "$MIMEAPPS" > "$tmp"
    mv "$tmp" "$MIMEAPPS"
}

# ---------------------------------------------------------------------------
# Mode setup: system-wide (ISO image) or per-user
# ---------------------------------------------------------------------------
if (( SYSTEM )); then
    PREFIX="/usr"
    DESTDIR="${DESTDIR:-}"
    BIN="$DESTDIR$PREFIX/bin"
    APPS="$DESTDIR$PREFIX/share/applications"
    ICON_DIR="$DESTDIR$PREFIX/share/icons/hicolor/scalable/apps"
    FONT_DIR="$DESTDIR$PREFIX/share/fonts/truetype/infinity-file-manager"
    DBUS="$DESTDIR$PREFIX/share/dbus-1/services"
    MIMEAPPS="$DESTDIR/etc/xdg/mimeapps.list"
    EXE_PATH="$PREFIX/bin/infinity-file-manager"
    ICON="infinity-file-manager"
    EXE="$(exec_quote "$EXE_PATH")"
    STATE_DIR=""
    STATE=""
    MASKED=""
else
    DATA="${XDG_DATA_HOME:-$HOME/.local/share}"
    CONF="${XDG_CONFIG_HOME:-$HOME/.config}"
    APPS="$DATA/applications"
    DBUS="$DATA/dbus-1/services"
    BIN="$HOME/.local/bin"
    MIMEAPPS="$CONF/mimeapps.list"
    STATE_DIR="$CONF/infinity-file-manager"
    STATE="$STATE_DIR/previous-file-manager"
    MASKED="$STATE_DIR/masked-dbus-services"
    EXE_PATH="$HERE/infinity-file-manager"
    ICON="$HERE/infinity-file-manager.svg"
    EXE="$(exec_quote "$EXE_PATH")"
fi

desktop() {
cat <<EOF
[Desktop Entry]
Type=Application
Version=1.0
Name=Infinity File Manager
GenericName=File Manager
Comment=File manager for Infinity OS with a native terminal
Exec=$EXE %U
Icon=$ICON
Terminal=false
Categories=Utility;FileTools;FileManager;GTK;
MimeType=inode/directory;
Keywords=files;filemanager;folder;infinity;terminal;
StartupNotify=true
StartupWMClass=infinity-file-manager
Actions=new-window;

[Desktop Action new-window]
Name=New Window
Exec=$EXE
EOF
}

# ---------------------------------------------------------------------------
# System-wide install (Infinity OS ISO build)
# ---------------------------------------------------------------------------
system_install() {
    local src="$HERE/rs/target/release/infinity-file-manager"
    local dir sdir f removed=0
    local shown="${DESTDIR:-}"

    if [[ -z "$DESTDIR" && ${EUID:-$(id -u)} -ne 0 ]]; then
        echo "install.sh --system needs root. Run it with sudo, or set DESTDIR to stage into an image root." >&2
        exit 1
    fi
    if [[ ! -x "$src" ]]; then
        echo "The release binary is missing. Build it first:" >&2
        echo "  cd '$HERE/rs' && cargo build --release" >&2
        exit 1
    fi

    install -d "$BIN" "$APPS" "$ICON_DIR" "$DBUS" "$FONT_DIR" "$(dirname "$MIMEAPPS")"
    install -m 755 "$src" "$BIN/infinity-file-manager"
    install -m 644 "$HERE/infinity-file-manager.svg" "$ICON_DIR/infinity-file-manager.svg"
    # Bundled icon font (also embedded in the binary; installed system-wide
    # so fontconfig and other apps can resolve "Infinity File Icons").
    if command -v base64 >/dev/null 2>&1; then
        base64 -d "$HERE/rs/assets/fonts/InfinityFileIcons.ttf.b64" > "$FONT_DIR/InfinityFileIcons.ttf"
        chmod 644 "$FONT_DIR/InfinityFileIcons.ttf"
    else
        echo "  note: base64 not found; icon font stays embedded in the binary only"
    fi
    install -m 644 "$HERE/rs/assets/fonts/LICENSE" "$FONT_DIR/LICENSE"
    if [[ -z "$DESTDIR" ]] && command -v fc-cache >/dev/null 2>&1; then
        fc-cache -f "$FONT_DIR" >/dev/null 2>&1 || true
    fi
    desktop > "$APPS/$DESKTOP"
    printf '[D-BUS Service]\nName=%s\nExec=%s --service\n' "$SERVICE" "$EXE" \
        > "$DBUS/$SERVICE.service"

    # Remove every other service that claims org.freedesktop.FileManager1.
    for dir in "$DESTDIR/usr/share" "$DESTDIR/usr/local/share" "$DESTDIR/usr/lib" "$DESTDIR/lib"; do
        sdir="$dir/dbus-1/services"
        [[ -d "$sdir" ]] || continue
        for f in "$sdir"/*.service; do
            [[ -f "$f" ]] || continue
            [[ "$f" == "$DBUS/$SERVICE.service" ]] && continue
            if grep -q "^Name=$SERVICE\$" "$f" 2>/dev/null; then
                rm -f "$f"
                removed=$((removed + 1))
                echo "  removed other service: ${f#"$shown"}"
            fi
        done
    done

    edit_default_key "$DESKTOP"

    if command -v update-desktop-database >/dev/null 2>&1; then
        update-desktop-database "$APPS" 2>/dev/null || true
    fi

    echo "Infinity File Manager is now the default and only file manager of Infinity OS (system-wide)."
    echo "  binary  : ${BIN#"$shown"}/infinity-file-manager"
    echo "  desktop : ${APPS#"$shown"}/$DESKTOP"
    echo "  icon    : ${ICON_DIR#"$shown"}/infinity-file-manager.svg"
    echo "  font    : ${FONT_DIR#"$shown"}/InfinityFileIcons.ttf"
    echo "  D-Bus   : ${DBUS#"$shown"}/$SERVICE.service"
    echo "  default : inode/directory in ${MIMEAPPS#"$shown"}"
    if (( removed > 0 )); then
        echo "  removed $removed other $SERVICE service file(s)."
    fi
}

system_uninstall() {
    local shown="${DESTDIR:-}"
    if [[ -z "$DESTDIR" && ${EUID:-$(id -u)} -ne 0 ]]; then
        echo "install.sh --system needs root. Run it with sudo, or set DESTDIR to stage into an image root." >&2
        exit 1
    fi
    rm -f "$BIN/infinity-file-manager" \
        "$APPS/$DESKTOP" \
        "$ICON_DIR/infinity-file-manager.svg" \
        "$FONT_DIR/InfinityFileIcons.ttf" \
        "$FONT_DIR/LICENSE" \
        "$DBUS/$SERVICE.service"
    rmdir "$FONT_DIR" 2>/dev/null || true
    edit_default_key ""
    if command -v update-desktop-database >/dev/null 2>&1; then
        update-desktop-database "$APPS" 2>/dev/null || true
    fi
    echo "Removed the system-wide Infinity File Manager files and folder default from ${shown:-/}."
}

if (( SYSTEM )); then
    if (( UNINSTALL )); then
        system_uninstall
    else
        system_install
    fi
    exit 0
fi

# ---------------------------------------------------------------------------
# Per-user install
# ---------------------------------------------------------------------------
set_folder_default() {
    local desktop="$1"
    if command -v xdg-mime >/dev/null 2>&1 && xdg-mime default "$desktop" inode/directory 2>/dev/null; then
        return 0
    fi
    if command -v gio >/dev/null 2>&1 && gio mime inode/directory "$desktop" >/dev/null 2>&1; then
        return 0
    fi
    edit_default_key "$desktop"
}

mask_dbus_services() {
    local dir sdir f base
    local -a dirs
    local -A known=()
    local tmp="$MASKED.new"
    if [[ -f "$MASKED" ]]; then
        while IFS= read -r base; do
            [[ -n "$base" ]] && known["$base"]=1
        done < "$MASKED"
    fi
    : > "$tmp"
    IFS=':' read -r -a dirs <<< "${XDG_DATA_DIRS:-/usr/local/share:/usr/share}"
    dirs+=("/usr/local/share" "/usr/share" "/usr/lib")
    for dir in "${dirs[@]}"; do
        [[ -n "$dir" ]] || continue
        sdir="$dir/dbus-1/services"
        [[ -d "$sdir" ]] || continue
        for f in "$sdir"/*.service; do
            [[ -f "$f" ]] || continue
            base="$(basename "$f")"
            [[ "$base" == "$SERVICE.service" ]] && continue
            if grep -q "^Name=$SERVICE\$" "$f" 2>/dev/null; then
                if [[ -L "$DBUS/$base" && "$(readlink "$DBUS/$base")" == /dev/null ]]; then
                    [[ -n "${known[$base]:-}" ]] && printf '%s\n' "$base" >> "$tmp"
                    continue
                fi
                if [[ -e "$DBUS/$base" || -L "$DBUS/$base" ]]; then
                    continue
                fi
                ln -s /dev/null "$DBUS/$base"
                printf '%s\n' "$base" >> "$tmp"
            fi
        done
    done
    mv "$tmp" "$MASKED"
}

if (( UNINSTALL )); then
    prev="$(cat "$STATE" 2>/dev/null || true)"
    if [[ -n "$prev" && "$prev" != "$DESKTOP" ]]; then
        set_folder_default "$prev" || true
    else
        edit_default_key "" || true
    fi
    if [[ -f "$MASKED" ]]; then
        while IFS= read -r base; do
            [[ -n "$base" ]] || continue
            if [[ -L "$DBUS/$base" && "$(readlink "$DBUS/$base")" == /dev/null ]]; then
                rm -f "$DBUS/$base"
            fi
        done < "$MASKED"
    fi
    rm -f "$DBUS/org.freedesktop.FileManager1.service" "$APPS/$DESKTOP" "$HERE/$DESKTOP" "$BIN/infinity-file-manager" "$STATE" "$MASKED" \
        "$DATA/fonts/infinity-file-manager/InfinityFileIcons.ttf" "$DATA/fonts/infinity-file-manager/LICENSE"
    rmdir "$DATA/fonts/infinity-file-manager" 2>/dev/null || true
    if command -v fc-cache >/dev/null 2>&1; then
        fc-cache -f "$DATA/fonts" >/dev/null 2>&1 || true
    fi
    rmdir "$STATE_DIR" 2>/dev/null || true
    if command -v update-desktop-database >/dev/null 2>&1; then
        update-desktop-database "$APPS" 2>/dev/null || true
    fi
    echo "Infinity File Manager is no longer the file manager — folders open with ${prev:-the system default} again."
    echo "(Quit Infinity File Manager's background service if it is running: it exits when its last window closes.)"
    exit 0
fi

mkdir -p "$APPS" "$DBUS" "$BIN" "$STATE_DIR" "$DATA/fonts/infinity-file-manager"
chmod +x "$HERE/infinity-file-manager"
if command -v base64 >/dev/null 2>&1; then
    base64 -d "$HERE/rs/assets/fonts/InfinityFileIcons.ttf.b64" > "$DATA/fonts/infinity-file-manager/InfinityFileIcons.ttf"
    chmod 644 "$DATA/fonts/infinity-file-manager/InfinityFileIcons.ttf"
fi
install -m 644 "$HERE/rs/assets/fonts/LICENSE" "$DATA/fonts/infinity-file-manager/LICENSE"
if command -v fc-cache >/dev/null 2>&1; then
    fc-cache -f "$DATA/fonts/infinity-file-manager" >/dev/null 2>&1 || true
fi

if [[ ! -s "$STATE" ]]; then
    prev="$(folder_default)"
    [[ "$prev" == "$DESKTOP" ]] && prev=""
    printf '%s\n' "$prev" > "$STATE"
fi

desktop > "$APPS/$DESKTOP"
desktop > "$HERE/$DESKTOP"

printf '[D-BUS Service]\nName=%s\nExec=%s --service\n' "$SERVICE" "$EXE" \
    > "$DBUS/org.freedesktop.FileManager1.service"
mask_dbus_services

ln -sf "$HERE/infinity-file-manager" "$BIN/infinity-file-manager"
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$APPS" 2>/dev/null || true
fi
set_folder_default "$DESKTOP"

echo "Infinity File Manager is now the default file manager for Infinity OS."
echo "  folders open with : $(folder_default)"
echo "  'Show in folder'  : org.freedesktop.FileManager1 → $DBUS/org.freedesktop.FileManager1.service"
owner=""
if command -v busctl >/dev/null 2>&1; then
    owner="$(busctl --user status org.freedesktop.FileManager1 2>/dev/null | sed -n 's/^Comm=//p' | head -n 1 || true)"
fi
if [[ -n "$owner" && "$owner" != infinity-file-* && "$owner" != "Infinity File Manager" ]]; then
    echo
    echo "  note: '$owner' is running and still holds org.freedesktop.FileManager1."
    echo "        'Show in folder' switches to Infinity File Manager once it exits (e.g. '$owner -q') or at next login."
fi
