// SPDX-License-Identifier: GPL-3.0-or-later
//! Palette + appearance. Colours are palette *slots*: a `Col` whose top byte
//! is 0xff resolves through the active dark/light palette at paint time, so
//! every existing `T1`/`BASE`/… call site follows the system theme without
//! being rewritten. Literal `Col(0xrrggbb)` values stay literal (icon colours).

use std::cell::Cell;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Col(pub u32);

const SLOT: u32 = 0xff00_0000;
const fn slot(i: u32) -> Col {
    Col(SLOT | i)
}

/// Readable acrylic range: below the minimum the window surface and menus
/// lose contrast in both the light and the dark palette.
pub const GLASS_ALPHA_MIN: f64 = 0.60;
pub const GLASS_ALPHA_MAX: f64 = 0.95;
pub const GLASS_ALPHA_DEFAULT: f64 = 0.82;
pub const MENU_ALPHA_MIN: f64 = 0.92;

thread_local! {
    static DARK: Cell<bool> = const { Cell::new(true) };
    static GLASS_MODE: Cell<bool> = const { Cell::new(false) };
    static GLASS_ALPHA: Cell<f64> = const { Cell::new(GLASS_ALPHA_DEFAULT) };
}

pub fn set_dark(d: bool) {
    DARK.with(|c| c.set(d));
}
pub fn dark() -> bool {
    DARK.with(|c| c.get())
}
/// Transparent-glass is the optional secondary appearance; opaque is default.
pub fn set_glass_mode(g: bool) {
    GLASS_MODE.with(|c| c.set(g));
}
pub fn glass_mode() -> bool {
    GLASS_MODE.with(|c| c.get())
}
/// Store the acrylic opacity, clamped to the readable range.
pub fn set_glass_alpha(a: f64) {
    GLASS_ALPHA.with(|c| c.set(if a.is_finite() { a.clamp(GLASS_ALPHA_MIN, GLASS_ALPHA_MAX) } else { GLASS_ALPHA_DEFAULT }));
}
pub fn glass_alpha() -> f64 {
    GLASS_ALPHA.with(|c| c.get())
}
/// Alpha for a full-window/band surface: opaque unless glass was chosen.
pub fn surface_alpha(a: f64) -> f64 {
    if glass_mode() { a.clamp(GLASS_ALPHA_MIN, GLASS_ALPHA_MAX) } else { 1.0 }
}
/// Alpha for window tints: glass is subtle, opaque is full.
pub fn tint_alpha() -> f64 {
    if glass_mode() { 0.12 } else { 1.0 }
}

// Slot order: CRUST MANTLE BASE SURFACE0 SURFACE1 SURFACE2 MAUVE LAVENDER
// PINK BLUE SKY TEAL GREEN YELLOW PEACH RED MENU T1 T2 T3 SX_COM SX_TXT
// TERM_FG BAND
const DARK_PAL: [u32; 24] = [
    0x11111b, 0x181825, 0x1e1e2e, 0x313244, 0x45475a, 0x585b70, 0xcba6f7, 0xb4befe,
    0xf5c2e7, 0x89b4fa, 0x89dceb, 0x94e2d5, 0xa6e3a1, 0xf9e2af, 0xfab387, 0xf38ba8,
    0x3f3d56, 0xeff1f5, 0xbac2de, 0x9399b2, 0x7f849c, 0xcdd6f4, 0xcdd6f4, 0x313244,
];
// Catppuccin Latte values, Win11-light surfaces (white menus, pale band).
const LIGHT_PAL: [u32; 24] = [
    0xdce0e8, 0xe6e9ef, 0xeff1f5, 0xccd0da, 0xbcc0cc, 0xacb0be, 0x8839ef, 0x7287fd,
    0xea76cb, 0x1e66f5, 0x04a5e5, 0x179299, 0x40a02b, 0xdf8e1d, 0xfe640b, 0xd20f39,
    0xffffff, 0x4c4f69, 0x5c5f77, 0x6c6f85, 0x8c8fa1, 0x4c4f69, 0x4c4f69, 0xe9ebf2,
];

impl Col {
    pub fn value(self) -> u32 {
        if self.0 & SLOT == SLOT {
            let pal = if dark() { &DARK_PAL } else { &LIGHT_PAL };
            pal.get((self.0 & 0xff) as usize).copied().unwrap_or(0xff00ff)
        } else {
            self.0
        }
    }
    pub fn rgb(self) -> (f64, f64, f64) {
        let v = self.value();
        (((v >> 16) & 255) as f64 / 255.0, ((v >> 8) & 255) as f64 / 255.0, (v & 255) as f64 / 255.0)
    }
    pub fn hex(self) -> String {
        format!("#{:06x}", self.value())
    }
    pub fn mix(self, o: Col, t: f64) -> Col {
        let (a, b) = (self.rgb(), o.rgb());
        let f = |x: f64, y: f64| ((x + (y - x) * t) * 255.0).round().clamp(0.0, 255.0) as u32;
        Col((f(a.0, b.0) << 16) | (f(a.1, b.1) << 8) | f(a.2, b.2))
    }
    pub fn luma(self) -> f64 {
        let (r, g, b) = self.rgb();
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }
    pub fn rgba(self, a: f64) -> gtk::gdk::RGBA {
        let (r, g, b) = self.rgb();
        gtk::gdk::RGBA::new(r, g, b, a)
    }
}

pub const CRUST: Col = slot(0);
pub const MANTLE: Col = slot(1);
pub const BASE: Col = slot(2);
pub const SURFACE0: Col = slot(3);
pub const SURFACE1: Col = slot(4);
pub const SURFACE2: Col = slot(5);
pub const MAUVE: Col = slot(6);
pub const LAVENDER: Col = slot(7);
pub const PINK: Col = slot(8);
pub const BLUE: Col = slot(9);
pub const SKY: Col = slot(10);
pub const TEAL: Col = slot(11);
pub const GREEN_: Col = slot(12);
pub const YELLOW_: Col = slot(13);
pub const PEACH: Col = slot(14);
pub const RED_: Col = slot(15);
pub const MENU: Col = slot(16);
pub const T1: Col = slot(17);
pub const T2: Col = slot(18);
pub const T3: Col = slot(19);
pub const BAND: Col = slot(23);

pub const GLASS: Col = BASE;
pub const WASH: Col = MAUVE;
pub const LINE: Col = LAVENDER;
pub const ACC: Col = MAUVE;
pub const AMBER: Col = YELLOW_;
pub const RED: Col = RED_;
pub const GREEN: Col = GREEN_;
pub const VIOLET: Col = PINK;
pub const WHITE: Col = Col(0xffffff);

/// WCAG contrast ratio (1.0..=21.0) between two palette colours.
pub fn contrast_ratio(a: Col, b: Col) -> f64 {
    let linear = |c: f64| {
        if c <= 0.03928 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    };
    let lum = |c: Col| {
        let (r, g, b) = c.rgb();
        0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
    };
    let (hi, lo) = {
        let (x, y) = (lum(a), lum(b));
        if x > y { (x, y) } else { (y, x) }
    };
    (hi + 0.05) / (lo + 0.05)
}

/// Mount button (background, text): solid ACC, BASE text; hover shifts
/// ACC toward T1 (lighter on dark, darker on light) so contrast grows.
pub fn mount_button_colors(hover: bool) -> (Col, Col) {
    (if hover { ACC.mix(T1, 0.18) } else { ACC }, BASE)
}

// Font stacks with a guaranteed fallback (DejaVu ships in the ISO) instead of
// silently falling back with different metrics when Adwaita is absent.
pub const UI: &str = "Adwaita Sans, DejaVu Sans, sans-serif";
pub const MONO: &str = "Adwaita Mono, DejaVu Sans Mono, monospace";
/// Bundled subset icon font (rs/assets/fonts/, embedded in the binary and
/// registered with fontconfig at startup) — never a system Nerd Font again.
pub const ICON_FONT: &str = "Infinity File Icons";
pub const NERD: &str = ICON_FONT;

// Terminal ANSI colours stay literal/saturated in both modes; only the
// foreground follows the palette (the terminal sits on the window surface).
pub const TERM_PALETTE: [Col; 16] = [
    Col(0x45475a), Col(0xf38ba8), Col(0xa6e3a1), Col(0xf9e2af), Col(0x89b4fa), Col(0xf5c2e7), Col(0x94e2d5), Col(0xbac2de),
    Col(0x585b70), Col(0xf38ba8), Col(0xa6e3a1), Col(0xf9e2af), Col(0x89b4fa), Col(0xf5c2e7), Col(0x94e2d5), Col(0xa6adc8),
];
pub const TERM_FG: Col = slot(22);

pub const IC_BLUE: Col = Col(0x72a7fb);
pub const IC_GREEN: Col = Col(0x5ccf8a);
pub const IC_PEACH: Col = Col(0xf7a25f);
pub const IC_RED: Col = Col(0xf2728f);
pub const IC_MAUVE: Col = Col(0xb68cf8);
pub const IC_SKY: Col = Col(0x4fc4e8);
pub const IC_YELLOW: Col = Col(0xf0c35e);
pub const IC_PINK: Col = Col(0xf08bd0);
pub const IC_TEAL: Col = Col(0x4ccfb6);
pub const IC_GRAY: Col = Col(0x949cbb);
pub const IC_ROSE: Col = Col(0xef8098);
pub const IC_TAN: Col = Col(0xd6a46e);
pub const FOLDER_TOP: Col = Col(0xfcda92);
pub const FOLDER_BOT: Col = Col(0xf3b953);
pub const FOLDER_BACK: Col = Col(0xd89a42);
pub const FOLDER_EMB: Col = Col(0xa5701f);
pub const PAPER: Col = Col(0xf5f4f9);

pub const SHEET_EXT: &[&str] = &["xls", "xlsx", "ods", "csv", "tsv", "numbers"];
pub const SLIDES_EXT: &[&str] = &["ppt", "pptx", "odp", "key"];

pub fn place_col(label: &str) -> Col {
    match label {
        "Home" | "Documents" => IC_BLUE,
        "Recent" => IC_MAUVE,
        "Desktop" | "This PC" => IC_SKY,
        "Downloads" => IC_GREEN,
        "Music" => IC_ROSE,
        "Pictures" => IC_PINK,
        "Videos" => IC_PEACH,
        "Trash" => IC_GRAY,
        "Network" => IC_TEAL,
        _ => T2,
    }
}

pub const SX_KW: Col = MAUVE;
pub const SX_STR: Col = GREEN_;
pub const SX_NUM: Col = PEACH;
pub const SX_COM: Col = slot(20);
pub const SX_CALL: Col = BLUE;
pub const SX_TYPE: Col = YELLOW_;
pub const SX_OP: Col = SKY;
pub const SX_TXT: Col = slot(21);

const CSS_TPL: &str = r#"
window.infinity-file-manager { background: {WINBG}; }
window.infinity-file-manager > * { background: transparent; }
.infinity-paned > separator { background: {T1@0.07}; background-image: none; border: none;
                           box-shadow: none; min-height: 1px; margin: 0; }
.infinity-paned > separator:hover { background-color: {MAUVE@0.45}; }
.infinity-split > separator { min-width: 1px; min-height: 0; margin: 0 -8px 0 0; padding: 0 8px 0 0;
                           background-color: transparent; background-image: image({T1@0.08});
                           background-size: 1px 1px; background-repeat: repeat-y; background-position: left; }
.infinity-split > separator:hover { background-color: transparent; background-image: image({MAUVE@0.55}); }

entry.infinity-search, entry.infinity-loc {
    background: {ENTRYBG}; background-image: none; color: {T1}; border: 1px solid {T1@0.09};
    border-radius: 7px; box-shadow: none; font-family: {UICSS}; font-size: 13px;
    padding: 0 10px; min-height: 32px; caret-color: {MAUVE}; }
entry.infinity-search:hover { border-color: {T1@0.15}; }
entry.infinity-search:focus, entry.infinity-loc:focus {
    border-color: {MAUVE@0.55}; background: {ENTRYFOCUSBG}; box-shadow: inset 0 -2px {MAUVE}; }
entry.infinity-search image { color: {T2@0.6}; }
entry.infinity-search selection, entry.infinity-loc selection { background-color: {MAUVE@0.40}; color: {T1}; }

.infinity-pick { background: {MAUVE@0.14}; border: 1px solid {MAUVE@0.35}; border-radius: 10px; padding: 7px 10px; }
.infinity-pick label { color: {T1}; font-family: {UICSS}; font-size: 12px; }
.infinity-pick label.dim { color: {T2@0.7}; }
.infinity-pick button { background: {S0}; background-image: none; color: {T1}; border: none; border-radius: 7px;
                     box-shadow: none; padding: 4px 14px; font-family: {UICSS}; font-size: 12px; }
.infinity-pick button:hover { background: {S1}; }
.infinity-pick button.suggested-action { background: {MAUVE}; color: {BASE}; font-weight: 600; }
.infinity-pick button.suggested-action:hover { background: {LAV}; }

menu, .context-menu { background-color: {MENU@0.94}; border: 1px solid {T1@0.10}; border-radius: 10px;
                      padding: 5px; box-shadow: 0 4px 16px {CRUST@0.40}; }
menu menuitem, .context-menu menuitem { color: {T1}; min-height: 30px; padding: 5px 10px; border-radius: 6px; margin: 1px 0;
                font-family: {UICSS}; font-size: 12px; }
menu menuitem label, menu menuitem image, .context-menu menuitem label, .context-menu menuitem image {
    color: {T1}; }
menu menuitem:hover { background-color: {T1@0.08}; background-image: none; }
menu menuitem:hover label, menu menuitem:hover image, .context-menu menuitem:hover label,
.context-menu menuitem:hover image { color: {T1}; }
menu menuitem:active { background-color: {T1@0.12}; }
menu menuitem:active label, menu menuitem:active image, .context-menu menuitem:active label,
.context-menu menuitem:active image { color: {T1}; }
menu menuitem:disabled, menu menuitem:disabled label, menu menuitem:disabled image,
menu menuitem:disabled .accel, .context-menu menuitem:disabled, .context-menu menuitem:disabled label,
.context-menu menuitem:disabled image, .context-menu menuitem:disabled .accel { color: {T1@0.35}; }
menu menuitem .accel, .context-menu menuitem .accel { color: {T1}; font-family: {MONOCSS}; font-size: 10px; }
menu separator, .context-menu separator { background-color: {T1@0.09}; margin: 5px 10px; min-height: 1px; }
menu arrow, .context-menu arrow { color: {T1}; }
menu menuitem.infinity-checked label, .infinity-checked label { font-weight: 600; }
menu menuitem image.infinity-check, .infinity-check { color: {MAUVE}; }
menu menuitem label.infinity-section, label.infinity-section { color: {T2}; font-size: 11px; font-weight: 600; }

.infinity-dialog { background-color: {BASE}; color: {T1};
                   border: 1px solid {T1@0.10}; border-radius: 10px; }
.infinity-dialog headerbar, .infinity-dialog .titlebar { background: {MANTLE}; background-image: none;
                                                    border: none; box-shadow: none; color: {T1}; }
.infinity-dialog headerbar .title { color: {T1}; font-weight: 600; }
.infinity-dialog label { color: {T1}; font-family: {UICSS}; }
.infinity-dialog label.dim { color: {T2@0.65}; }
.infinity-dialog label.heading { color: {T2@0.65}; font-family: {MONOCSS}; font-size: 10px;
                              letter-spacing: 1.5px; }
.infinity-dialog label.err { color: {RED}; }
.infinity-dialog button label { color: inherit; }
.infinity-dialog label.big { font-size: 15px; font-weight: 600; }
.infinity-dialog entry, .infinity-dialog spinbutton {
    background: {MANTLE}; background-image: none; color: {T1}; border: 1px solid {T1@0.10};
    border-radius: 6px; box-shadow: none; min-height: 32px; padding: 6px 10px; caret-color: {MAUVE}; }
.infinity-dialog entry:focus, .infinity-dialog spinbutton:focus {
    border-color: {MAUVE}; box-shadow: inset 0 -2px {MAUVE}; }
.infinity-dialog entry selection, .infinity-dialog spinbutton selection {
    background-color: {MAUVE@0.45}; color: {T1}; }
.infinity-dialog .dialog-action-area { background: {MANTLE}; border-top: 1px solid {T1@0.08};
                                      padding: 14px 18px; }
.infinity-dialog button { background: {S0}; background-image: none; color: {T1};
                       border: 1px solid {T1@0.10}; border-radius: 6px; box-shadow: none;
                       padding: 6px 14px; text-shadow: none; }
.infinity-dialog .dialog-action-area button { min-width: 88px; min-height: 32px; }
.infinity-dialog button:hover { background: {S1}; }
.infinity-dialog button:active { background: {S2}; }
.infinity-dialog button:disabled { color: {T1@0.35}; background: {S0@0.55}; }
.infinity-dialog button.suggested-action { background: {MAUVE}; color: {BASE}; }
.infinity-dialog button.suggested-action:hover { background: {LAV}; }
.infinity-dialog button.suggested-action:disabled { background: {MAUVE@0.35}; color: {BASE@0.6}; }
.infinity-dialog button.destructive-action { background: {RED}; color: {BASE}; }
.infinity-dialog button.titlebutton { background: transparent; padding: 4px; border-radius: 99px; }
.infinity-dialog check, .infinity-dialog radio { background: {S0}; background-image: none;
                                           border: 1px solid {S2}; color: {BASE}; box-shadow: none;
                                           min-width: 18px; min-height: 18px; }
.infinity-dialog check { border-radius: 4px; }
.infinity-dialog radio { border-radius: 99px; }
.infinity-dialog check:checked, .infinity-dialog radio:checked { background: {MAUVE}; background-image: none;
                                                           border-color: {MAUVE}; color: {BASE}; }
.infinity-dialog check:checked { -gtk-icon-source: -gtk-icontheme("object-select-symbolic"); }
.infinity-dialog radio:checked { -gtk-icon-source: -gtk-icontheme("radio-checked-symbolic"); }
.infinity-dialog check:disabled, .infinity-dialog radio:disabled { opacity: 0.45; }
.infinity-dialog switch { min-width: 40px; min-height: 20px; border-radius: 99px; padding: 0; }
.infinity-dialog switch:checked { background: {MAUVE}; }
.infinity-dialog switch slider { background: #ffffff; border: 1px solid {T1@0.15}; border-radius: 99px;
                                  min-width: 16px; min-height: 16px; }
.infinity-dialog combobox button, .infinity-dialog combobox { color: {T1}; }
.infinity-dialog scrolledwindow { border: 1px solid {T1@0.08}; border-radius: 8px; }
.infinity-dialog treeview.view { background: {MANTLE}; color: {T1}; font-family: {UICSS}; }
.infinity-dialog treeview.view:selected { background: {MAUVE@0.28}; color: {T1}; }
.infinity-dialog treeview.view header button { background: {BASE}; border-radius: 0; color: {T2}; }
.infinity-dialog separator { background: {T1@0.08}; min-height: 1px; }
.infinity-dialog progressbar trough { background: {S0}; min-height: 6px; border-radius: 99px; }
.infinity-dialog progressbar progress { background: {MAUVE}; min-height: 6px; border-radius: 99px; }
.infinity-dialog notebook > header { background: {MANTLE}; }
.infinity-dialog frame > border { border-color: {T1@0.08}; }
"#;

pub fn css() -> String {
    let lookup = |name: &str| -> Option<String> {
        Some(match name {
            "CRUST" => CRUST.hex(),
            "MANTLE" => MANTLE.hex(),
            "BASE" => BASE.hex(),
            "S0" => SURFACE0.hex(),
            "S1" => SURFACE1.hex(),
            "S2" => SURFACE2.hex(),
            "MAUVE" => MAUVE.hex(),
            "LAV" => LAVENDER.hex(),
            "RED" => RED_.hex(),
            "T1" => T1.hex(),
            "T2" => T2.hex(),
            "MENU" => MENU.hex(),
            "UICSS" => "'Adwaita Sans','DejaVu Sans',sans-serif".to_string(),
            "MONOCSS" => "'Adwaita Mono','DejaVu Sans Mono',monospace".to_string(),
            "WINBG" => if glass_mode() {
                "transparent".to_string()
            } else {
                BASE.hex()
            },
            "ENTRYBG" => {
                let (r, g, b) = if glass_mode() { T1.rgb() } else { BASE.rgb() };
                let a = if glass_mode() { 0.08 } else { 0.55 };
                format!("rgba({},{},{},{})", (r * 255.0).round(), (g * 255.0).round(), (b * 255.0).round(), a)
            },
            "ENTRYFOCUSBG" => {
                let (r, g, b) = if glass_mode() { MAUVE.rgb() } else { MANTLE.rgb() };
                let a = if glass_mode() { 0.12 } else { 0.88 };
                format!("rgba({},{},{},{})", (r * 255.0).round(), (g * 255.0).round(), (b * 255.0).round(), a)
            },
            _ => return None,
        })
    };
    let col = |name: &str| -> Option<Col> {
        Some(match name {
            "CRUST" => CRUST,
            "MANTLE" => MANTLE,
            "BASE" => BASE,
            "S0" => SURFACE0,
            "S1" => SURFACE1,
            "S2" => SURFACE2,
            "MAUVE" => MAUVE,
            "LAV" => LAVENDER,
            "RED" => RED_,
            "T1" => T1,
            "T2" => T2,
            "MENU" => MENU,
            _ => return None,
        })
    };
    let mut out = String::with_capacity(CSS_TPL.len() + 2048);
    let mut rest = CSS_TPL;
    while let Some(i) = rest.find('{') {
        let tail = &rest[i + 1..];
        let end = tail.find('}');
        let slot = end.map(|e| &tail[..e]).filter(|s| {
            !s.is_empty() && s.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '@' || c == '.')
        });
        match slot {
            Some(s) => {
                out.push_str(&rest[..i]);
                let (name, alpha) = match s.split_once('@') {
                    Some((n, a)) => (n, Some(a)),
                    None => (s, None),
                };
                match (alpha, col(name)) {
                    (Some(a), Some(c)) => {
                        let a = if !glass_mode() && matches!(name, "BASE" | "MANTLE" | "MENU" | "CRUST") {
                            "1".to_string()
                        } else if glass_mode() && name == "MENU" {
                            let v: f64 = a.parse().unwrap_or(1.0);
                            format!("{}", v.max(MENU_ALPHA_MIN))
                        } else {
                            a.to_string()
                        };
                        let (r, g, b) = c.rgb();
                        out.push_str(&format!(
                            "rgba({},{},{},{})",
                            (r * 255.0).round(),
                            (g * 255.0).round(),
                            (b * 255.0).round(),
                            a
                        ));
                    }
                    _ => out.push_str(&lookup(name).unwrap_or_default()),
                }
                rest = &tail[s.len() + 1..];
            }
            None => {
                out.push_str(&rest[..=i]);
                rest = tail;
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_slots_follow_dark_light() {
        set_dark(true);
        assert_eq!(BASE.hex(), "#1e1e2e");
        assert_eq!(T1.hex(), "#eff1f5");
        set_dark(false);
        assert_eq!(BASE.hex(), "#eff1f5");
        assert_eq!(T1.hex(), "#4c4f69");
        assert_eq!(MENU.hex(), "#ffffff");
        set_dark(true);
        // Literal colours never change with the palette.
        assert_eq!(WHITE.hex(), "#ffffff");
        assert_eq!(IC_BLUE.hex(), "#72a7fb");
    }

    #[test]
    fn mount_button_contrast_is_readable() {
        for dark_mode in [true, false] {
            set_dark(dark_mode);
            for hover in [false, true] {
                let (bg, fg) = mount_button_colors(hover);
                assert!(
                    contrast_ratio(bg, fg) >= 4.5,
                    "Mount button contrast {} (dark={dark_mode} hover={hover})",
                    contrast_ratio(bg, fg)
                );
            }
        }
        set_dark(true);
    }

    #[test]
    fn opaque_is_default_surface() {
        set_glass_mode(false);
        assert_eq!(surface_alpha(0.24), 1.0);
        assert_eq!(surface_alpha(0.92), 1.0);
        set_glass_mode(false);
    }

    #[test]
    fn glass_surface_alpha_is_clamped_readable() {
        set_glass_mode(true);
        assert_eq!(surface_alpha(0.24), GLASS_ALPHA_MIN);
        assert_eq!(surface_alpha(0.92), 0.92);
        assert_eq!(surface_alpha(1.0), GLASS_ALPHA_MAX);
        set_glass_mode(false);
    }

    fn window_bg() -> String {
        let css = css();
        let line = css.lines().find(|l| l.contains("window.infinity-file-manager")).unwrap();
        line.to_string()
    }

    fn alpha_after(selector: &str) -> f64 {
        let css = css();
        let idx = css.find(selector).unwrap();
        let rest = &css[idx..];
        let start = rest.find("rgba(").unwrap() + 5;
        let rest = &rest[start..];
        let close = rest.find(')').unwrap();
        let alpha = rest[..close].rsplit(',').next().unwrap().trim();
        alpha.parse().unwrap()
    }

    #[test]
    fn css_glass_window_is_transparent_single_layer() {
        set_dark(true);
        set_glass_mode(true);
        let bg = window_bg();
        assert!(bg.contains("transparent"), "glass window background should contain transparent: {bg}");
        assert!(alpha_after("entry.infinity-search") <= 0.15);
        set_glass_mode(false);
        assert!(alpha_after("entry.infinity-search") >= 0.5);
        set_glass_mode(true);
        assert!(alpha_after("menu") >= 0.92);
        set_dark(false);
        assert!(alpha_after("menu") >= 0.92);
        assert_eq!(tint_alpha(), 0.12);
        set_glass_mode(false);
        assert_eq!(tint_alpha(), 1.0);
        set_glass_mode(true);
        assert_eq!(surface_alpha(0.24), GLASS_ALPHA_MIN);
        set_dark(true);
        set_glass_mode(false);
        set_glass_alpha(GLASS_ALPHA_DEFAULT);
    }

    fn rule_color(selector: &str) -> String {
        let css = css();
        let idx = css.find(selector).unwrap_or_else(|| panic!("missing selector {selector}"));
        let rest = &css[idx..];
        let cidx = rest.find("color:").unwrap_or_else(|| panic!("missing color for {selector}"));
        let rest = &rest[cidx + "color:".len()..];
        let end = rest.find(';').unwrap();
        rest[..end].trim().to_string()
    }

    fn parse_rgb(s: &str) -> (u8, u8, u8) {
        let s = s.trim();
        if let Some(hex) = s.strip_prefix('#') {
            let v = u32::from_str_radix(hex, 16).unwrap();
            return (((v >> 16) & 255) as u8, ((v >> 8) & 255) as u8, (v & 255) as u8);
        }
        let inner = s.strip_prefix("rgba(").or_else(|| s.strip_prefix("rgb("))
            .unwrap_or_else(|| panic!("not a colour: {s}"));
        let inner = inner.trim_end_matches(')');
        let mut parts = inner.split(',').map(|x| x.trim().parse::<f64>().unwrap());
        (
            parts.next().unwrap().round() as u8,
            parts.next().unwrap().round() as u8,
            parts.next().unwrap().round() as u8,
        )
    }

    #[test]
    fn css_menu_colours_are_readable_in_light_and_dark() {
        set_glass_mode(false);
        set_dark(false);
        let css = css();
        let idx = css.find("menu, .context-menu { background-color:").unwrap();
        let rest = &css[idx + "menu, .context-menu { background-color:".len()..];
        let bg = rest[..rest.find(';').unwrap()].trim();
        let (r, g, b) = parse_rgb(bg);
        assert!(r >= 200 && g >= 200 && b >= 200, "light menu background should be light: {bg}");
        assert_eq!(rule_color("menu menuitem label"), "#4c4f69");
        set_dark(true);
        assert_eq!(rule_color("menu menuitem label"), "#eff1f5");
        set_dark(true);
    }

    #[test]
    fn css_opaque_window_is_base_hex() {
        set_dark(true);
        set_glass_mode(false);
        let bg = window_bg();
        assert!(bg.contains(&BASE.hex()), "opaque window should use BASE: {bg}");
        assert!(!bg.contains("rgba("), "opaque window should be solid: {bg}");
    }
}
