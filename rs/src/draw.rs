
use std::cell::RefCell;
use std::collections::HashMap;
use std::f64::consts::PI;

use gtk::cairo::{self, Context};
use gtk::pango;

use crate::model::{Entry, Kind};
use crate::theme::*;

pub const G_HOME: &str = "\u{F06A1}";
pub const G_RECENT: &str = "\u{F0150}";
pub const G_DESKTOP: &str = "\u{F0379}";
pub const G_DOWNLOAD: &str = "\u{F0120}";
pub const G_DOCS: &str = "\u{F09EE}";
pub const G_PICS: &str = "\u{F0976}";
pub const G_MUSIC: &str = "\u{F0F74}";
pub const G_VIDS: &str = "\u{F0BDC}";
pub const G_TRASH: &str = "\u{F0A7A}";
pub const G_PC: &str = "\u{F0322}";
pub const G_DISK: &str = "\u{F02CA}";
pub const G_USB: &str = "\u{F129F}";
pub const G_NET: &str = "\u{F0317}";
pub const G_WEB: &str = "\u{F059F}";
pub const G_CLOUD: &str = "\u{F0163}";
pub const G_PIN: &str = "\u{F0931}";
pub const G_FOLDER: &str = "\u{F024B}";
pub const G_PLUS: &str = "\u{F0415}";
pub const G_CUT: &str = "\u{F0190}";
pub const G_COPY: &str = "\u{F018F}";
pub const G_PASTE: &str = "\u{F0192}";
pub const G_RENAME: &str = "\u{F060E}";
pub const G_DELETE: &str = "\u{F09E7}";
pub const G_SORT: &str = "\u{F04BA}";
pub const G_LIST: &str = "\u{F148B}";
pub const G_GRID: &str = "\u{F11D9}";
pub const G_FILM: &str = "\u{F0230}";
pub const G_MORE: &str = "\u{F01D8}";
pub const G_DOCK: &str = "\u{F10AB}";
pub const G_TERM: &str = "\u{F018D}";
pub const G_EJECT: &str = "\u{F01EA}";
pub const G_CLOSE: &str = "\u{F0156}";
pub const G_CHEV_D: &str = "\u{F0140}";
pub const G_CHEV_R: &str = "\u{F0142}";
pub const G_CHEV_U: &str = "\u{F0143}";
pub const G_BACK: &str = "\u{F004D}";
pub const G_FWD: &str = "\u{F0054}";
pub const G_UP: &str = "\u{F005D}";
pub const G_REFRESH: &str = "\u{F0450}";
pub const G_SEARCH: &str = "\u{F0349}";
pub const G_PLAY: &str = "\u{F040A}";
pub const G_INFO: &str = "\u{F02FD}";
pub const G_BRANCH: &str = "\u{F062C}";
pub const G_LINK: &str = "\u{F0339}";
pub const G_FILTER: &str = "\u{F0233}";
pub const G_SWAP: &str = "\u{F04E1}";
pub const G_CODE: &str = "\u{F0174}";
pub const G_TEXT: &str = "\u{F09ED}";
pub const G_TABLE: &str = "\u{F04EB}";
pub const G_SLIDES: &str = "\u{F0428}";
pub const G_ZIP: &str = "\u{F0FFA}";
pub const G_COG: &str = "\u{F08BB}";
pub const G_SPLIT: &str = "\u{F0BCC}";

fn ext_icon(ext: &str) -> Option<&'static str> {
    Some(match ext {
        "py" | "pyw" => "\u{e73c}",
        "js" | "mjs" | "cjs" => "\u{e74e}",
        "jsx" | "tsx" => "\u{e7ba}",
        "rs" => "\u{e7a8}",
        "html" | "htm" => "\u{e736}",
        "css" | "scss" => "\u{e749}",
        "md" | "markdown" => "\u{e73e}",
        "json" | "jsonc" => "\u{e60b}",
        "sh" | "bash" | "zsh" | "fish" => "\u{f489}",
        "lock" => "\u{f023}",
        _ => return None,
    })
}

fn inner_glyph(k: Kind) -> Option<&'static str> {
    Some(match k {
        Kind::Img => G_PICS,
        Kind::Video => G_PLAY,
        Kind::Audio => G_MUSIC,
        Kind::Code | Kind::Web => G_CODE,
        Kind::Data => G_COG,
        Kind::Doc => G_TEXT,
        Kind::Office => G_DOCS,
        Kind::Arch => G_ZIP,
        Kind::Exec => G_TERM,
        _ => return None,
    })
}

pub fn kind_col(k: Kind) -> Col {
    match k {
        Kind::Dir => FOLDER_BOT,
        Kind::Code => IC_MAUVE,
        Kind::Web => IC_SKY,
        Kind::Data => IC_YELLOW,
        Kind::Doc | Kind::Office => IC_BLUE,
        Kind::Pdf => IC_RED,
        Kind::Img => IC_PINK,
        Kind::Audio => IC_ROSE,
        Kind::Video => IC_PEACH,
        Kind::Arch => IC_TAN,
        Kind::Exec => IC_TEAL,
        Kind::Font | Kind::Other => IC_GRAY,
    }
}

pub fn icon_col(e: &Entry) -> Col {
    if SHEET_EXT.contains(&e.ext.as_str()) {
        IC_GREEN
    } else if SLIDES_EXT.contains(&e.ext.as_str()) {
        IC_PEACH
    } else {
        kind_col(e.kind)
    }
}

pub fn setc(cr: &Context, c: Col, a: f64) {
    let (r, g, b) = c.rgb();
    cr.set_source_rgba(r, g, b, a);
}
pub fn fill(cr: &Context) {
    let _ = cr.fill();
}
pub fn fill_p(cr: &Context) {
    let _ = cr.fill_preserve();
}
pub fn stroke(cr: &Context) {
    let _ = cr.stroke();
}
pub fn paint_a(cr: &Context, a: f64) {
    let _ = cr.paint_with_alpha(a);
}

pub fn rrect(cr: &Context, x: f64, y: f64, w: f64, h: f64, r: f64) {
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    cr.new_sub_path();
    cr.arc(x + w - r, y + r, r, -PI / 2.0, 0.0);
    cr.arc(x + w - r, y + h - r, r, 0.0, PI / 2.0);
    cr.arc(x + r, y + h - r, r, PI / 2.0, PI);
    cr.arc(x + r, y + r, r, PI, 1.5 * PI);
    cr.close_path();
}

pub fn hline(cr: &Context, x1: f64, x2: f64, y: f64, a: f64, col: Col) {
    setc(cr, col, a);
    cr.rectangle(x1, y.floor(), x2 - x1, 1.0);
    fill(cr);
}

pub fn bar(cr: &Context, x: f64, y: f64, w: f64, ratio: f64, col: Col, h: f64) {
    rrect(cr, x, y, w, h, h / 2.0);
    setc(cr, T1, 0.10);
    fill(cr);
    rrect(cr, x, y, (w * ratio.clamp(0.0, 1.0)).max(h), h, h / 2.0);
    setc(cr, col, 0.95);
    fill(cr);
}

pub fn tab_shape(cr: &Context, x: f64, y: f64, w: f64, h: f64, r: f64, foot: f64) {
    let b = y + h;
    cr.new_path();
    cr.move_to(x - foot, b);
    cr.arc_negative(x - foot, b - foot, foot, PI / 2.0, 0.0);
    cr.line_to(x, y + r);
    cr.arc(x + r, y + r, r, PI, 1.5 * PI);
    cr.line_to(x + w - r, y);
    cr.arc(x + w - r, y + r, r, 1.5 * PI, 2.0 * PI);
    cr.line_to(x + w, b - foot);
    cr.arc_negative(x + w + foot, b - foot, foot, PI, PI / 2.0);
    cr.close_path();
}

thread_local! {
    static FONTS: RefCell<HashMap<(&'static str, i64, i32), pango::FontDescription>> = RefCell::new(HashMap::new());
}

fn fdesc(family: &'static str, px: f64, weight: i32) -> pango::FontDescription {
    FONTS.with(|f| {
        f.borrow_mut()
            .entry((family, (px * 100.0) as i64, weight))
            .or_insert_with(|| {
                let mut d = pango::FontDescription::new();
                d.set_family(family);
                d.set_absolute_size(px * pango::SCALE as f64);
                d.set_weight(match weight {
                    500 => pango::Weight::Medium,
                    600 => pango::Weight::Semibold,
                    700 => pango::Weight::Bold,
                    _ => pango::Weight::Normal,
                });
                d
            })
            .clone()
    })
}

pub struct Pt<'a> {
    pub cr: &'a Context,
    pc: pango::Context,
}

impl<'a> Pt<'a> {
    pub fn new(cr: &'a Context) -> Self {
        Pt { cr, pc: pangocairo::functions::create_context(cr) }
    }

    pub fn text<'b>(&'b self, x: f64, y: f64, s: &'b str) -> Tx<'b> {
        Tx {
            pt: self,
            x,
            y,
            s,
            col: T1,
            px: 12.0,
            fam: UI,
            wt: 400,
            a: 1.0,
            align: 'l',
            maxw: None,
            vbox: None,
            markup: false,
            shadow: true,
            lines: 1,
        }
    }

    pub fn glyph<'b>(&'b self, x: f64, y: f64, g: &'b str, col: Col, px: f64) -> Tx<'b> {
        self.text(x, y, g).col(col).px(px).font(NERD).center()
    }

    pub fn width(&self, s: &str, px: f64, fam: &'static str, wt: i32) -> f64 {
        let lo = pango::Layout::new(&self.pc);
        lo.set_font_description(Some(&fdesc(fam, px, wt)));
        lo.set_text(s);
        lo.pixel_size().0 as f64
    }

    pub fn w(&self, s: &str, px: f64) -> f64 {
        self.width(s, px, UI, 400)
    }
}

pub struct Tx<'b> {
    pt: &'b Pt<'b>,
    x: f64,
    y: f64,
    s: &'b str,
    col: Col,
    px: f64,
    fam: &'static str,
    wt: i32,
    a: f64,
    align: char,
    maxw: Option<f64>,
    vbox: Option<f64>,
    markup: bool,
    shadow: bool,
    lines: i32,
}

impl<'b> Tx<'b> {
    pub fn col(mut self, c: Col) -> Self {
        self.col = c;
        self
    }
    pub fn px(mut self, p: f64) -> Self {
        self.px = p;
        self
    }
    pub fn font(mut self, f: &'static str) -> Self {
        self.fam = f;
        self
    }
    pub fn wt(mut self, w: i32) -> Self {
        self.wt = w;
        self
    }
    pub fn a(mut self, a: f64) -> Self {
        self.a = a;
        self
    }
    pub fn right(mut self) -> Self {
        self.align = 'r';
        self
    }
    pub fn center(mut self) -> Self {
        self.align = 'c';
        self
    }
    pub fn maxw(mut self, w: f64) -> Self {
        self.maxw = Some(w);
        self
    }
    pub fn vbox(mut self, h: f64) -> Self {
        self.vbox = Some(h);
        self
    }
    pub fn markup(mut self) -> Self {
        self.markup = true;
        self
    }
    pub fn flat(mut self) -> Self {
        self.shadow = false;
        self
    }
    pub fn lines(mut self, n: i32) -> Self {
        self.lines = n;
        self
    }

    pub fn go(self) -> (f64, f64) {
        let cr = self.pt.cr;
        let center = self.lines > 1 && self.align == 'c' && self.maxw.is_some();
        let lo = pango::Layout::new(&self.pt.pc);
        lo.set_font_description(Some(&fdesc(self.fam, self.px, self.wt)));
        if self.markup {
            lo.set_markup(self.s);
        } else {
            lo.set_text(self.s);
        }
        if let Some(mw) = self.maxw {
            lo.set_width((mw.max(1.0) * pango::SCALE as f64) as i32);
            lo.set_ellipsize(pango::EllipsizeMode::End);
            if self.lines > 1 {
                lo.set_wrap(pango::WrapMode::WordChar);
                lo.set_height(-self.lines);
            }
        }
        if center {
            lo.set_alignment(pango::Alignment::Center);
        }
        let (w, h) = lo.pixel_size();
        let (w, h) = (w as f64, h as f64);
        let mut x = self.x;
        let mut y = self.y;
        if center {
            x -= self.maxw.unwrap_or(0.0) / 2.0;
        } else if self.align == 'r' {
            x -= w;
        } else if self.align == 'c' {
            x -= w / 2.0;
        }
        if let Some(vb) = self.vbox {
            y += (vb - h) / 2.0;
        }
        if self.shadow && !self.markup && (dark() || glass_mode()) {
            let (r, g, b, a) = if dark() { (0.0, 0.0, 0.0, 0.30) } else { (1.0, 1.0, 1.0, 0.45) };
            cr.set_source_rgba(r, g, b, a * self.a);
            cr.move_to(x, y + 1.0);
            pangocairo::functions::show_layout(cr, &lo);
        }
        setc(cr, self.col, self.a);
        cr.move_to(x, y);
        pangocairo::functions::show_layout(cr, &lo);
        (w, h)
    }
}

pub fn badge(pt: &Pt, x: f64, y: f64, s: &str, anchor: &str, px: f64, bga: f64) -> f64 {
    let cr = pt.cr;
    let tw = pt.width(s, px, UI, 600);
    let (w, h) = (tw + 12.0, px + 9.0);
    let bx = if anchor.ends_with('r') { x - w } else { x };
    let by = if anchor.starts_with('b') { y - h } else { y };
    rrect(cr, bx, by, w, h, 5.0);
    setc(cr, CRUST, bga);
    fill(cr);
    pt.text(bx + w / 2.0, by, s).px(px).wt(600).center().vbox(h).flat().go();
    w
}

pub fn folder_icon(pt: &Pt, x: f64, y: f64, s: f64, emblem: Option<&str>, a: f64) {
    let cr = pt.cr;
    let _ = cr.save();
    if a < 1.0 {
        cr.push_group();
    }
    let r = (s * 0.075).max(1.2);
    let (top, bot) = (y + s * 0.12, y + s * 0.88);
    let (tab_w, tab_h) = (s * 0.40, (s * 0.085).max(1.5));
    cr.new_path();
    cr.move_to(x, top + r);
    cr.arc(x + r, top + r, r, PI, 1.5 * PI);
    cr.line_to(x + tab_w - tab_h * 0.8, top);
    cr.curve_to(x + tab_w - tab_h * 0.2, top, x + tab_w + tab_h * 0.1, top + tab_h, x + tab_w + tab_h * 0.8, top + tab_h);
    cr.line_to(x + s - r, top + tab_h);
    cr.arc(x + s - r, top + tab_h + r, r, 1.5 * PI, 2.0 * PI);
    cr.line_to(x + s, bot - r);
    cr.arc(x + s - r, bot - r, r, 0.0, 0.5 * PI);
    cr.line_to(x + r, bot);
    cr.arc(x + r, bot - r, r, 0.5 * PI, PI);
    cr.close_path();
    setc(cr, FOLDER_BACK, 1.0);
    fill(cr);
    let big = s >= 30.0;
    if big {
        rrect(cr, x + s * 0.10, top + tab_h + s * 0.05, s * 0.80, s * 0.45, r * 0.6);
        setc(cr, Col(0xf6f2ea), 0.96);
        fill(cr);
    }
    let fy = top + tab_h + if big { s * 0.17 } else { s * 0.13 };
    rrect(cr, x, fy, s, bot - fy, r);
    let g = cairo::LinearGradient::new(0.0, fy, 0.0, bot);
    let (t, b) = (FOLDER_TOP.rgb(), FOLDER_BOT.rgb());
    g.add_color_stop_rgb(0.0, t.0, t.1, t.2);
    g.add_color_stop_rgb(1.0, b.0, b.1, b.2);
    let _ = cr.set_source(&g);
    fill(cr);
    if s >= 14.0 {
        setc(cr, WHITE, 0.38);
        cr.rectangle(x + r, fy, s - 2.0 * r, (s * 0.016).max(0.8));
        fill(cr);
    }
    if let (Some(em), true) = (emblem, big) {
        pt.text(x + s / 2.0, fy, em).col(FOLDER_EMB).px(s * 0.30).font(NERD).center().vbox(bot - fy).flat().a(0.80).go();
    }
    if a < 1.0 {
        let _ = cr.pop_group_to_source();
        paint_a(cr, a);
    }
    let _ = cr.restore();
}

pub fn page_icon(pt: &Pt, x: f64, y: f64, s: f64, col: Col, glyph: Option<&str>, label: Option<&str>, a: f64) {
    let cr = pt.cr;
    let (w, h) = (s * 0.76, s * 0.94);
    let (px, py) = (x + (s - w) / 2.0, y + (s - h) / 2.0);
    let f = w * 0.32;
    let r = (s * 0.06).max(1.0);
    let _ = cr.save();
    cr.new_path();
    cr.move_to(px + r, py);
    cr.line_to(px + w - f, py);
    cr.line_to(px + w, py + f);
    cr.line_to(px + w, py + h - r);
    cr.arc(px + w - r, py + h - r, r, 0.0, 0.5 * PI);
    cr.line_to(px + r, py + h);
    cr.arc(px + r, py + h - r, r, 0.5 * PI, PI);
    cr.line_to(px, py + r);
    cr.arc(px + r, py + r, r, PI, 1.5 * PI);
    cr.close_path();
    let g = cairo::LinearGradient::new(0.0, py, 0.0, py + h);
    let hi = col.mix(WHITE, 0.16).rgb();
    let lo = col.rgb();
    g.add_color_stop_rgba(0.0, hi.0, hi.1, hi.2, a);
    g.add_color_stop_rgba(1.0, lo.0, lo.1, lo.2, a);
    let _ = cr.set_source(&g);
    fill(cr);
    cr.move_to(px + w - f, py);
    cr.line_to(px + w - f, py + f - r * 0.4);
    cr.line_to(px + w, py + f);
    cr.close_path();
    setc(cr, WHITE, 0.45 * a);
    fill(cr);
    let ink = if col.luma() > 0.62 { CRUST } else { WHITE };
    let ia = if ink == CRUST { 0.78 } else { 0.94 };
    if let (Some(gl), true) = (glyph, s >= 28.0) {
        let gh = h * if label.is_some() { 0.62 } else { 0.80 };
        pt.text(px + w / 2.0, py + f * 0.55, gl).col(ink).px(s * 0.28).font(NERD).center().vbox(gh).flat().a(ia * a).go();
    }
    if let Some(lb) = label {
        let lpx = s * if glyph.is_some() { 0.135 } else { 0.18 };
        let ly = if glyph.is_some() { py + h - s * 0.24 } else { py + f * 0.5 };
        let mut t = pt.text(px + w / 2.0, ly, lb).col(ink).px(lpx).wt(700).center().flat().a(ia * a).maxw(w - 4.0);
        if glyph.is_none() {
            t = t.vbox(h - f * 0.5);
        }
        t.go();
    }
    let _ = cr.restore();
}

pub fn file_icon(pt: &Pt, e: &Entry, x: f64, y: f64, s: f64, a: f64, emblem: Option<&str>) {
    if e.is_dir {
        folder_icon(pt, x, y, s, emblem, a);
        crate::iconic::folder_badge(pt, &e.name, x, y, s, a);
        return;
    }
    if crate::iconic::file_icon(pt, e, x, y, s, a) {
        return;
    }
    let mut glyph = None;
    if s >= 28.0 {
        if matches!(e.kind, Kind::Code | Kind::Web | Kind::Data) {
            glyph = ext_icon(&e.ext);
        }
        if SHEET_EXT.contains(&e.ext.as_str()) {
            glyph = Some(G_TABLE);
        } else if SLIDES_EXT.contains(&e.ext.as_str()) {
            glyph = Some(G_SLIDES);
        }
        glyph = glyph.or_else(|| inner_glyph(e.kind));
    }
    let label: Option<String> =
        (!e.ext.is_empty() && s >= 56.0).then(|| e.ext.to_uppercase().chars().take(4).collect());
    page_icon(pt, x, y, s, icon_col(e), glyph, label.as_deref(), a);
}

pub struct Pic {
    pub surf: cairo::ImageSurface,
    pub tiny: Option<cairo::ImageSurface>,
    pub w: f64,
    pub h: f64,
}

impl Pic {
    pub fn bytes(&self) -> usize {
        (self.surf.stride() * self.surf.height()) as usize
            + self.tiny.as_ref().map(|t| (t.stride() * t.height()) as usize).unwrap_or(0)
    }
}

pub fn draw_pic(cr: &Context, surf: &cairo::ImageSurface, iw: f64, ih: f64, x: f64, y: f64, w: f64, h: f64, r: f64, cover: bool, a: f64) -> (f64, f64, f64, f64) {
    let (sx, sy) = (w / iw.max(1.0), h / ih.max(1.0));
    let sc = if cover { sx.max(sy) } else { sx.min(sy) };
    let (dw, dh) = (iw * sc, ih * sc);
    let (dx, dy) = (x + (w - dw) / 2.0, y + (h - dh) / 2.0);
    let _ = cr.save();
    if cover {
        rrect(cr, x, y, w, h, r);
    } else {
        rrect(cr, dx, dy, dw, dh, r);
    }
    cr.clip();
    cr.translate(dx, dy);
    cr.scale(sc, sc);
    let _ = cr.set_source_surface(surf, 0.0, 0.0);
    cr.source().set_filter(cairo::Filter::Good);
    paint_a(cr, a);
    let _ = cr.restore();
    (dx, dy, dw, dh)
}

pub fn draw_blur(cr: &Context, pic: &Pic, x: f64, y: f64, w: f64, h: f64, r: f64, a: f64) {
    let Some(t) = &pic.tiny else { return };
    let (tw, th) = (t.width() as f64, t.height() as f64);
    let sc = (w / tw).max(h / th);
    let _ = cr.save();
    rrect(cr, x, y, w, h, r);
    cr.clip();
    cr.translate(x + (w - tw * sc) / 2.0, y + (h - th * sc) / 2.0);
    cr.scale(sc, sc);
    let _ = cr.set_source_surface(t, 0.0, 0.0);
    let p = cr.source();
    p.set_filter(cairo::Filter::Bilinear);
    p.set_extend(cairo::Extend::Pad);
    paint_a(cr, a);
    let _ = cr.restore();
}

pub fn play_disc(pt: &Pt, cx: f64, cy: f64, r: f64, a: f64) {
    let cr = pt.cr;
    cr.arc(cx, cy, r, 0.0, 2.0 * PI);
    setc(cr, CRUST, 0.55 * a);
    fill(cr);
    setc(cr, WHITE, 0.22 * a);
    cr.set_line_width(1.0);
    cr.arc(cx, cy, r - 0.5, 0.0, 2.0 * PI);
    stroke(cr);
    pt.text(cx + r * 0.06, cy - r, G_PLAY).col(WHITE).px(r * 1.05).font(NERD).center().vbox(2.0 * r).flat().a(0.95 * a).go();
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hl {
    Plain,
    Md,
    Code(Option<&'static str>),
}

const KEYWORDS: &[&str] = &[
    "and", "as", "assert", "async", "await", "break", "case", "catch", "class", "const", "continue", "def",
    "default", "defer", "del", "do", "elif", "else", "enum", "except", "export", "extends", "false", "finally",
    "fn", "for", "from", "func", "function", "go", "if", "impl", "import", "in", "interface", "is", "lambda",
    "let", "local", "loop", "match", "mod", "mut", "new", "nil", "none", "not", "null", "or", "package", "pass",
    "pub", "raise", "return", "self", "static", "struct", "super", "switch", "then", "this", "throw", "true",
    "try", "type", "typeof", "use", "var", "void", "while", "with", "yield", "None", "True", "False", "fi",
    "esac", "done", "echo", "readonly",
];

fn span(out: &mut String, s: &str, c: Col, bold: bool, italic: bool) {
    if s.is_empty() {
        return;
    }
    out.push_str("<span foreground=\"");
    out.push_str(&c.hex());
    out.push('"');
    if bold {
        out.push_str(" weight=\"bold\"");
    }
    if italic {
        out.push_str(" style=\"italic\"");
    }
    out.push('>');
    out.push_str(&gtk::glib::markup_escape_text(s));
    out.push_str("</span>");
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

pub fn highlight(line: &str, mode: Hl) -> String {
    let mut clean = String::with_capacity(line.len().min(1600));
    let mut col = 0usize;
    for ch in line.chars() {
        if col >= 400 {
            break;
        }
        if ch == '\t' {
            let n = 4 - col % 4;
            clean.extend(std::iter::repeat(' ').take(n));
            col += n;
        } else if (ch as u32) < 32 || ch as u32 == 0x7f {
            clean.push('·');
            col += 1;
        } else {
            clean.push(ch);
            col += 1;
        }
    }
    let line = clean.as_str();
    let mut out = String::with_capacity(line.len() * 3);
    match mode {
        Hl::Plain => span(&mut out, line, SX_TXT, false, false),
        Hl::Md => {
            let s = line.trim_start();
            let ind = line.len() - s.len();
            if s.starts_with('#') {
                span(&mut out, line, T1, true, false);
            } else if s.starts_with("```") || s.starts_with("~~~") {
                span(&mut out, line, SX_COM, false, false);
            } else if s.starts_with("- ") || s.starts_with("* ") || s.starts_with("+ ") {
                span(&mut out, &line[..ind], SX_TXT, false, false);
                span(&mut out, &s[..1], ACC, true, false);
                span(&mut out, &s[1..], SX_TXT, false, false);
            } else if s.starts_with('>') {
                span(&mut out, line, T2, false, true);
            } else {
                let mut rest = line;
                while let Some(i) = rest.find('`') {
                    match rest[i + 1..].find('`') {
                        Some(j) if j > 0 => {
                            span(&mut out, &rest[..i], SX_TXT, false, false);
                            span(&mut out, &rest[i..i + j + 2], SX_STR, false, false);
                            rest = &rest[i + j + 2..];
                        }
                        _ => break,
                    }
                }
                span(&mut out, rest, SX_TXT, false, false);
            }
        }
        Hl::Code(comment) => {
            let b: Vec<(usize, char)> = line.char_indices().collect();
            let n = b.len();
            let at = |k: usize| if k < n { b[k].0 } else { line.len() };
            let mut k = 0;
            while k < n {
                let start = at(k);
                let c = b[k].1;
                if let Some(cm) = comment {
                    if line[start..].starts_with(cm) {
                        span(&mut out, &line[start..], SX_COM, false, true);
                        break;
                    }
                }
                if c == '"' || c == '\'' || c == '`' {
                    let mut j = k + 1;
                    while j < n && b[j].1 != c {
                        if b[j].1 == '\\' && c != '`' {
                            j += 1;
                        }
                        j += 1;
                    }
                    j = (j + 1).min(n);
                    span(&mut out, &line[start..at(j)], SX_STR, false, false);
                    k = j;
                } else if c.is_ascii_digit() && (k == 0 || !is_word(b[k - 1].1)) {
                    let mut j = k + 1;
                    while j < n && (is_word(b[j].1) || b[j].1 == '.') {
                        j += 1;
                    }
                    span(&mut out, &line[start..at(j)], SX_NUM, false, false);
                    k = j;
                } else if c.is_alphabetic() || c == '_' {
                    let mut j = k + 1;
                    while j < n && is_word(b[j].1) {
                        j += 1;
                    }
                    let w = &line[start..at(j)];
                    let mut q = j;
                    while q < n && b[q].1.is_whitespace() {
                        q += 1;
                    }
                    if KEYWORDS.contains(&w) {
                        span(&mut out, w, SX_KW, true, false);
                    } else if q < n && b[q].1 == '(' {
                        span(&mut out, w, SX_CALL, false, false);
                    } else if c.is_uppercase() {
                        span(&mut out, w, SX_TYPE, false, false);
                    } else {
                        span(&mut out, w, SX_TXT, false, false);
                    }
                    k = j;
                } else if c.is_whitespace() {
                    let mut j = k + 1;
                    while j < n && b[j].1.is_whitespace() {
                        j += 1;
                    }
                    out.push_str(&line[start..at(j)]);
                    k = j;
                } else if is_word(c) {
                    let mut j = k + 1;
                    while j < n && is_word(b[j].1) {
                        j += 1;
                    }
                    span(&mut out, &line[start..at(j)], SX_TXT, false, false);
                    k = j;
                } else {
                    let mut j = k + 1;
                    while j < n && !b[j].1.is_whitespace() && !is_word(b[j].1) {
                        if let Some(cm) = comment {
                            if line[at(j)..].starts_with(cm) {
                                break;
                            }
                        }
                        if matches!(b[j].1, '"' | '\'' | '`') {
                            break;
                        }
                        j += 1;
                    }
                    span(&mut out, &line[start..at(j)], SX_OP, false, false);
                    k = j;
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn call_before_type() {
        let m = highlight("Keys (file view)", Hl::Code(Some("#")));
        println!("{m}");
        assert!(m.starts_with(&format!("<span foreground=\"{}\"", SX_CALL.hex())), "{m}");
    }
}
