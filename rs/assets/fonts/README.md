# Infinity File Icons

`InfinityFileIcons.ttf.b64` is the base64-encoded form (kept as text in the
repo; decoded at startup and by `install.sh`) of a 64-glyph subset of **Symbols Nerd Font**
(Nerd Fonts v3.4.0, `NerdFontsSymbolsOnly.zip`), renamed to the family
"Infinity File Icons" so it never collides with a system Nerd Font install.
It contains exactly the Material Design Icons / devicon codepoints the app
draws (see the `G_*` constants in `rs/src/draw.rs`) plus a space glyph.

The font is embedded in the binary (`include_str!` + decode in `rs/src/sys.rs`)
and registered with fontconfig as an application font at startup, so the
toolbar/sidebar icons render with no system font dependency. `install.sh`
also installs it to the system/user font directory
(`/usr/share/fonts/truetype/infinity-file-manager/` for `--system`,
`~/.local/share/fonts/infinity-file-manager/` per-user).

Licence: MIT, see `LICENSE` beside this file (Nerd Fonts, © Ryan L McIntyre).

To regenerate after adding a glyph: download `NerdFontsSymbolsOnly.zip`
from the Nerd Fonts releases, subset `SymbolsNerdFont-Regular.ttf` with
fontTools to the codepoints used in `rs/src/`, rename the family to
"Infinity File Icons", and replace the file here.
