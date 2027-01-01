
use std::cell::RefCell;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::SystemTime;

use gtk::gio;
use gtk::glib;
use gtk::prelude::*;

use crate::model::{self, file_name, parent};

#[derive(Clone, Debug)]
pub struct Cfg {
    /// "opaque" (default, Windows 11-style) or "glass" (transparent secondary).
    pub appearance: String,
    /// "system" (default), "dark" or "light".
    pub theme: String,
    pub glass: f64,
    pub hidden: bool,
    pub link: bool,
    pub details: bool,
    pub terminal: bool,
    pub views: Vec<(String, String)>,
    pub collapsed: Vec<String>,
}

impl Default for Cfg {
    fn default() -> Self {
        Cfg {
            appearance: "opaque".into(),
            theme: "system".into(),
            glass: crate::theme::GLASS_ALPHA_DEFAULT,
            hidden: false,
            link: true,
            details: true,
            terminal: false,
            views: vec![],
            collapsed: vec![],
        }
    }
}

thread_local! {
    static CFG: RefCell<Cfg> = RefCell::new(load_cfg());
}

fn cfg_path() -> PathBuf {
    glib::user_config_dir().join("infinity-file-manager.json")
}

fn load_cfg() -> Cfg {
    let mut c = Cfg::default();
    let Ok(s) = fs::read_to_string(cfg_path()) else { return c };
    let Ok(serde_json::Value::Object(d)) = serde_json::from_str::<serde_json::Value>(&s) else { return c };
    if let Some(v) = d.get("glass").and_then(|v| v.as_f64()) {
        // Configs written before the acrylic rework stored very low alpha
        // (0.24) that was unreadable; migrate those to the new default.
        c.glass = if !v.is_finite() || v < 0.50 {
            crate::theme::GLASS_ALPHA_DEFAULT
        } else {
            v.clamp(crate::theme::GLASS_ALPHA_MIN, crate::theme::GLASS_ALPHA_MAX)
        };
    }
    // Existing configs have no appearance key: they migrate to opaque.
    if let Some(v) = d.get("appearance").and_then(|v| v.as_str()) {
        if v == "glass" || v == "opaque" {
            c.appearance = v.to_string();
        }
    }
    if let Some(v) = d.get("theme").and_then(|v| v.as_str()) {
        if ["system", "dark", "light"].contains(&v) {
            c.theme = v.to_string();
        }
    }
    for (k, slot) in [("hidden", &mut c.hidden), ("link", &mut c.link), ("details", &mut c.details), ("terminal", &mut c.terminal)] {
        if let Some(v) = d.get(k).and_then(|v| v.as_bool()) {
            *slot = v;
        }
    }
    if let Some(serde_json::Value::Object(v)) = d.get("views") {
        c.views = v.iter().filter_map(|(k, m)| m.as_str().map(|m| (k.clone(), m.to_string()))).collect();
    }
    if let Some(serde_json::Value::Array(v)) = d.get("collapsed") {
        c.collapsed = v.iter().filter_map(|x| x.as_str().map(str::to_string)).collect();
    }
    c
}

pub fn cfg() -> Cfg {
    CFG.with(|c| c.borrow().clone())
}

pub fn cfg_get<R>(f: impl FnOnce(&Cfg) -> R) -> R {
    CFG.with(|c| f(&c.borrow()))
}

pub fn cfg_set(f: impl FnOnce(&mut Cfg)) {
    CFG.with(|c| f(&mut c.borrow_mut()));
    let c = cfg();
    let mut views = serde_json::Map::new();
    for (k, v) in &c.views {
        views.insert(k.clone(), v.clone().into());
    }
    let mut d = serde_json::Map::new();
    d.insert("appearance".into(), c.appearance.clone().into());
    d.insert("theme".into(), c.theme.clone().into());
    d.insert("glass".into(), c.glass.into());
    d.insert("hidden".into(), c.hidden.into());
    d.insert("link".into(), c.link.into());
    d.insert("details".into(), c.details.into());
    d.insert("terminal".into(), c.terminal.into());
    d.insert("views".into(), views.into());
    d.insert("collapsed".into(), c.collapsed.clone().into());
    if std::env::var_os("INFINITY_SNAPSHOT").is_some_and(|v| !v.is_empty()) {
        return;
    }
    if let Ok(s) = serde_json::to_string_pretty(&serde_json::Value::Object(d)) {
        let (path, tmp) = (cfg_path(), cfg_path().with_extension("json.tmp"));
        if fs::write(&tmp, s).is_ok() && fs::rename(&tmp, &path).is_err() {
            let _ = fs::remove_file(&tmp);
        }
    }
}

pub fn quote(p: &str) -> String {
    glib::shell_quote(p).to_string_lossy().into_owned()
}

pub fn quote_path(p: &Path) -> String {
    quote(&p.to_string_lossy())
}

pub fn spawn(argv: &[String], cwd: Option<&Path>) -> std::io::Result<()> {
    let (exe, rest) = argv.split_first().ok_or_else(|| std::io::Error::other("nothing to run"))?;
    let mut c = Command::new(exe);
    c.args(rest).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    if let Some(d) = cwd {
        c.current_dir(d);
    }
    use std::os::unix::process::CommandExt;
    unsafe {
        c.pre_exec(|| {
            libc::setsid();
            Ok(())
        });
    }
    let mut ch = c.spawn()?;
    std::thread::spawn(move || {
        let _ = ch.wait();
    });
    Ok(())
}

const WEB_TYPES: &[&str] = &["text/html", "application/xhtml+xml", "application/x-mswinurl", "text/x-uri"];
const OFFICE_HINTS: &[&str] = &["officedocument", "opendocument", "msword", "ms-excel", "ms-powerpoint", "rtf", "text/csv", "spreadsheet"];

thread_local! {
    static EXPLICIT: RefCell<(Vec<Option<SystemTime>>, HashMap<String, Vec<String>>)> = RefCell::new((vec![], HashMap::new()));
}

fn explicit_defaults(mime: &str) -> Vec<String> {
    let cfgd = glib::user_config_dir();
    let desk = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default().split(':').next().unwrap_or("").to_lowercase();
    let mut files = vec![];
    if !desk.is_empty() {
        files.push(cfgd.join(format!("{desk}-mimeapps.list")));
    }
    files.push(cfgd.join("mimeapps.list"));
    files.push(glib::user_data_dir().join("applications").join("mimeapps.list"));
    let stamp: Vec<Option<SystemTime>> = files.iter().map(|f| fs::metadata(f).and_then(|m| m.modified()).ok()).collect();
    EXPLICIT.with(|e| {
        let mut e = e.borrow_mut();
        if e.0 != stamp {
            let mut out: HashMap<String, Vec<String>> = HashMap::new();
            for f in files.iter().rev() {
                let Ok(s) = fs::read_to_string(f) else { continue };
                let mut section = "";
                for ln in s.lines() {
                    let ln = ln.trim();
                    if ln.starts_with('[') {
                        section = ln;
                    } else if section == "[Default Applications]" {
                        if let Some((k, v)) = ln.split_once('=') {
                            out.insert(k.trim().to_string(), v.split(';').filter(|a| !a.is_empty()).map(str::to_string).collect());
                        }
                    }
                }
            }
            *e = (stamp, out);
        }
        e.1.get(mime).cloned().unwrap_or_default()
    })
}

pub fn app_meta(app: &gio::AppInfo) -> (String, bool) {
    match app.downcast_ref::<gio::DesktopAppInfo>() {
        Some(d) => (d.categories().map(|s| s.to_string()).unwrap_or_default(), d.boolean("Terminal")),
        None => (String::new(), false),
    }
}

pub fn ranked_apps(mime: &str) -> Vec<gio::AppInfo> {
    let mut seen = std::collections::HashSet::new();
    let mut apps: Vec<gio::AppInfo> = vec![];
    let all = gio::AppInfo::default_for_type(mime, false)
        .into_iter()
        .chain(gio::AppInfo::recommended_for_type(mime))
        .chain(gio::AppInfo::all_for_type(mime));
    for a in all {
        let id = a.id().map(|s| s.to_string()).unwrap_or_default();
        if seen.insert(id) {
            apps.push(a);
        }
    }
    let explicit = explicit_defaults(mime);
    let textish = gio::content_type_is_a(mime, "text/plain");
    let office = OFFICE_HINTS.iter().any(|h| mime.contains(h));
    let mut scored: Vec<(f64, gio::AppInfo)> = apps
        .into_iter()
        .enumerate()
        .map(|(i, a)| {
            let (cats, term) = app_meta(&a);
            let aid = a.id().map(|s| s.to_string()).unwrap_or_default();
            let mut s = -(i as f64) * 0.01;
            if cats.contains("WebBrowser") && !WEB_TYPES.contains(&mime) {
                s -= 100.0;
            }
            if explicit.contains(&aid) {
                s += 50.0;
            }
            if textish && cats.contains("TextEditor") {
                s += 6.0;
            }
            if aid.starts_with("libreoffice") {
                s += if office { 4.0 } else { -8.0 };
            }
            if cats.contains("Viewer") {
                s += 3.0;
            }
            if term {
                s -= 3.0;
            }
            (s, a)
        })
        .collect();
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    scored.into_iter().map(|(_, a)| a).collect()
}

pub fn best_app_id(mime: &str) -> Option<String> {
    ranked_apps(mime).first().and_then(|a| a.id()).map(|s| s.to_string())
}

#[derive(Clone, Debug)]
pub struct Action {
    pub name: String,
    pub icon: String,
    pub command: String,
    pub patterns: Vec<String>,
    pub types: Vec<&'static str>,
    pub case: bool,
    pub range: (usize, usize),
    pub submenu: String,
}

const UCA_TYPES: &[&str] = &["directories", "audio-files", "image-files", "text-files", "video-files", "other-files"];

fn uca_path() -> PathBuf {
    glib::user_config_dir().join("infinity-file-manager").join("actions.xml")
}

pub fn import_legacy_actions() {
    let legacy = glib::user_config_dir().join("Thunar").join("uca.xml");
    let p = uca_path();
    if p.exists() || !legacy.exists() {
        return;
    }
    let _ = fs::create_dir_all(parent(&p));
    let _ = fs::copy(legacy, p);
}

thread_local! {
    static UCA: RefCell<(Option<SystemTime>, Vec<Action>)> = RefCell::new((None, vec![]));
}

fn unescape(s: &str) -> String {
    s.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&amp;", "&")
}

fn tag_text(block: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}");
    let mut from = 0;
    while let Some(i) = block[from..].find(&open) {
        let i = from + i;
        let after = &block[i + open.len()..];
        let c = after.chars().next()?;
        if c == '>' {
            let body = &after[1..];
            let end = body.find(&format!("</{tag}>"))?;
            return Some(unescape(body[..end].trim()));
        }
        if c == '/' || c.is_whitespace() {
            let close = after.find('>')?;
            if after[..close].trim_end().ends_with('/') {
                return Some(String::new());
            }
            let body = &after[close + 1..];
            let end = body.find(&format!("</{tag}>"))?;
            return Some(unescape(body[..end].trim()));
        }
        from = i + open.len();
    }
    None
}

pub fn uca_actions() -> Vec<Action> {
    let p = uca_path();
    let Ok(m) = fs::metadata(&p).and_then(|m| m.modified()) else { return vec![] };
    UCA.with(|u| {
        let mut u = u.borrow_mut();
        if u.0 == Some(m) {
            return u.1.clone();
        }
        let Ok(xml) = fs::read_to_string(&p) else { return vec![] };
        let mut acts = vec![];
        for block in xml.split("<action>").skip(1) {
            let block = block.split("</action>").next().unwrap_or("");
            let rng = tag_text(block, "range").unwrap_or_default();
            let (mut lo, mut hi) = (1usize, usize::MAX);
            if !rng.is_empty() {
                let parts: Vec<&str> = rng.split('-').collect();
                let num = |s: &str, d: usize| if s.is_empty() || s == "*" { Some(d) } else { s.parse().ok() };
                match (num(parts[0], 1), parts.get(1).map(|p| num(p, usize::MAX))) {
                    (Some(a), Some(Some(b))) => (lo, hi) = (a, b),
                    (Some(a), None) => (lo, hi) = (a, a),
                    _ => {}
                }
            }
            acts.push(Action {
                name: tag_text(block, "name").filter(|s| !s.is_empty()).unwrap_or_else(|| "Action".into()),
                icon: tag_text(block, "icon").unwrap_or_default(),
                command: tag_text(block, "command").unwrap_or_default(),
                patterns: tag_text(block, "patterns")
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| "*".into())
                    .split(';')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect(),
                types: UCA_TYPES.iter().copied().filter(|t| tag_text(block, t).is_some()).collect(),
                case: tag_text(block, "match-case").is_some(),
                range: (lo, hi),
                submenu: tag_text(block, "submenu").unwrap_or_default(),
            });
        }
        *u = (Some(m), acts.clone());
        acts
    })
}

fn uca_type(path: &Path, is_dir: bool) -> &'static str {
    if is_dir {
        return "directories";
    }
    let m = model::mime_of(path, false);
    if m.starts_with("audio/") {
        "audio-files"
    } else if m.starts_with("image/") {
        "image-files"
    } else if m.starts_with("video/") {
        "video-files"
    } else if gio::content_type_is_a(&m, "text/plain") {
        "text-files"
    } else {
        "other-files"
    }
}

pub fn fnmatch(name: &str, pat: &str) -> bool {
    fn go(n: &[char], p: &[char]) -> bool {
        match p.first() {
            None => n.is_empty(),
            Some('*') => (0..=n.len()).any(|i| go(&n[i..], &p[1..])),
            Some('?') => !n.is_empty() && go(&n[1..], &p[1..]),
            Some('[') => {
                let Some(end) = p.iter().skip(2).position(|&c| c == ']').map(|i| i + 2) else {
                    return n.first() == Some(&'[') && go(&n[1..], &p[1..]);
                };
                let Some(&c) = n.first() else { return false };
                let mut set = &p[1..end];
                let neg = matches!(set.first(), Some('!') | Some('^'));
                if neg {
                    set = &set[1..];
                }
                let mut hit = false;
                let mut i = 0;
                while i < set.len() {
                    if i + 2 < set.len() && set[i + 1] == '-' {
                        hit |= set[i] <= c && c <= set[i + 2];
                        i += 3;
                    } else {
                        hit |= set[i] == c;
                        i += 1;
                    }
                }
                hit != neg && go(&n[1..], &p[end + 1..])
            }
            Some(&c) => n.first() == Some(&c) && go(&n[1..], &p[1..]),
        }
    }
    go(&name.chars().collect::<Vec<_>>(), &pat.chars().collect::<Vec<_>>())
}

pub fn uca_match(files: &[(PathBuf, bool)]) -> Vec<Action> {
    let n = files.len();
    uca_actions()
        .into_iter()
        .filter(|a| {
            !files.is_empty()
                && a.range.0 <= n
                && n <= a.range.1
                && files.iter().all(|(p, d)| {
                    a.types.contains(&uca_type(p, *d)) && {
                        let name = file_name(p);
                        if a.case {
                            a.patterns.iter().any(|pt| fnmatch(&name, pt))
                        } else {
                            let ln = name.to_lowercase();
                            a.patterns.iter().any(|pt| fnmatch(&ln, &pt.to_lowercase()))
                        }
                    }
                })
        })
        .collect()
}

pub fn uca_expand(cmd: &str, paths: &[PathBuf]) -> String {
    let q = |p: &Path| quote_path(p);
    let all = |f: &dyn Fn(&Path) -> String| paths.iter().map(|p| f(p)).collect::<Vec<_>>().join(" ");
    let mut out = String::new();
    let mut it = cmd.chars().peekable();
    while let Some(c) = it.next() {
        if c == '%' {
            if let Some(&n) = it.peek() {
                it.next();
                let first = paths.first();
                out.push_str(&match n {
                    'f' => first.map(|p| q(p)).unwrap_or_default(),
                    'F' => all(&|p| q(p)),
                    'u' => first.map(|p| quote(&model::uri(p))).unwrap_or_default(),
                    'U' => all(&|p| quote(&model::uri(p))),
                    'd' => first.map(|p| q(&parent(p))).unwrap_or_default(),
                    'D' => all(&|p| q(&parent(p))),
                    'n' => first.map(|p| quote(&file_name(p))).unwrap_or_default(),
                    'N' => all(&|p| quote(&file_name(p))),
                    '%' => "%".into(),
                    _ => String::new(),
                });
                continue;
            }
        }
        out.push(c);
    }
    out
}

pub fn sendto_apps() -> Vec<gio::DesktopAppInfo> {
    let dir = glib::user_data_dir().join("infinity-file-manager").join("sendto");
    let Ok(rd) = fs::read_dir(&dir) else { return vec![] };
    let mut names: Vec<PathBuf> = rd.flatten().map(|d| d.path()).filter(|p| p.extension().is_some_and(|e| e == "desktop")).collect();
    names.sort();
    names.into_iter().filter_map(|p| gio::DesktopAppInfo::from_filename(p)).filter(|a| !a.is_hidden()).collect()
}

#[derive(Clone)]
pub struct Cloud {
    pub name: String,
    pub app: gio::AppInfo,
    pub wmclass: Option<String>,
}

pub fn cloud_apps() -> Vec<Cloud> {
    let rx = regex::Regex::new(r"(?i)google drive|whatsapp|nextcloud|dropbox|onedrive|\bmega\b|proton drive|icloud").unwrap();
    let mut seen = std::collections::HashSet::new();
    let mut out: Vec<Cloud> = gio::AppInfo::all()
        .into_iter()
        .filter_map(|a| {
            let n = a.display_name().to_string();
            if !rx.is_match(&n) || !a.should_show() || !seen.insert(n.clone()) {
                return None;
            }
            let wmclass = a.downcast_ref::<gio::DesktopAppInfo>().and_then(|d| d.startup_wm_class()).map(|s| s.to_string());
            Some(Cloud { name: n, app: a, wmclass })
        })
        .collect();
    out.sort_by_key(|c| c.name.to_lowercase());
    out
}

#[derive(Clone, PartialEq)]
pub struct NetMount {
    pub name: String,
    pub path: PathBuf,
}

pub fn network_mounts() -> Vec<NetMount> {
    gio::VolumeMonitor::get()
        .mounts()
        .into_iter()
        .filter_map(|m| {
            let root = m.root();
            let scheme = root.uri_scheme().map(|s| s.to_string()).unwrap_or_default();
            if scheme.is_empty() || scheme == "file" {
                return None;
            }
            Some(NetMount { name: m.name().to_string(), path: root.path()? })
        })
        .collect()
}

pub fn hypr_clients() -> Vec<serde_json::Value> {
    Command::new("hyprctl")
        .args(["clients", "-j"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()
        .and_then(|o| serde_json::from_slice::<serde_json::Value>(&o.stdout).ok())
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
}

pub fn window_classes() -> std::collections::HashSet<String> {
    let mut s = std::collections::HashSet::new();
    for c in hypr_clients() {
        for k in ["class", "initialClass"] {
            if let Some(v) = c.get(k).and_then(|v| v.as_str()) {
                s.insert(v.to_string());
            }
        }
    }
    s
}

pub fn hypr(args: &[&str]) {
    let _ = Command::new("hyprctl").arg("dispatch").args(args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
}

pub fn own_workspace() -> Option<i64> {
    let mut mine: Vec<serde_json::Value> = hypr_clients()
        .into_iter()
        .filter(|c| c.get("class").and_then(|v| v.as_str()) == Some("infinity-file-manager") && c.get("title").and_then(|v| v.as_str()) == Some("Infinity File Manager"))
        .collect();
    mine.sort_by_key(|c| c.get("focusHistoryID").and_then(|v| v.as_i64()).unwrap_or(99));
    mine.first().and_then(|c| c.get("workspace")?.get("id")?.as_i64())
}

pub const BROWSERS: &[&str] = &[
    "opera-gx", "opera", "brave", "brave-browser", "google-chrome-stable", "google-chrome", "chromium",
    "microsoft-edge-stable", "vivaldi", "firefox", "zen", "zen-browser",
];

pub fn cloud_command(app: &gio::AppInfo) -> Option<Vec<String>> {
    let cmd = app.commandline()?;
    let argv = glib::shell_parse_argv(cmd.as_os_str()).ok()?;
    let mut argv: Vec<String> = argv
        .into_iter()
        .map(|a| a.to_string_lossy().into_owned())
        .filter(|a| !(a.len() == 2 && a.starts_with('%') && a.chars().nth(1).is_some_and(|c| c.is_ascii_alphabetic())))
        .collect();
    if argv.is_empty() {
        return None;
    }
    let exe = file_name(Path::new(&argv[0]));
    if BROWSERS.contains(&exe.as_str()) && !argv.iter().any(|a| a.starts_with("--app") || a.starts_with("--new-window") || a.starts_with("--new-tab")) {
        argv.insert(1, "--new-window".into());
    }
    Some(argv)
}

pub fn bookmarks_file() -> PathBuf {
    glib::user_config_dir().join("gtk-3.0").join("bookmarks")
}

pub fn read_bookmarks() -> Vec<(String, PathBuf)> {
    let Ok(s) = fs::read_to_string(bookmarks_file()) else { return vec![] };
    s.lines()
        .filter(|l| l.starts_with("file://"))
        .filter_map(|l| {
            let (u, name) = l.split_once(' ').unwrap_or((l, ""));
            let p = gio::File::for_uri(u).path()?;
            p.is_dir().then(|| (if name.is_empty() { file_name(&p) } else { name.to_string() }, p))
        })
        .collect()
}

pub fn start_for(arg: &str) -> (PathBuf, Option<String>) {
    if arg.is_empty() {
        return (model::home(), None);
    }
    let p = if arg.starts_with("file://") {
        match gio::File::for_uri(arg).path() {
            Some(p) => p,
            None => return (model::home(), None),
        }
    } else if let Some(rest) = arg.strip_prefix('~') {
        PathBuf::from(format!("{}{}", model::home().display(), rest))
    } else {
        PathBuf::from(arg)
    };
    let p = if p.is_absolute() { p } else { std::env::current_dir().unwrap_or_default().join(p) };
    if p.is_dir() {
        (p, None)
    } else if p.exists() || fs::symlink_metadata(&p).is_ok() {
        (parent(&p), Some(file_name(&p)))
    } else {
        (model::home(), None)
    }
}


/// Embedded subset icon font: every toolbar/sidebar glyph the app draws.
/// Registered as an application font so no system Nerd Font is needed and
/// hex boxes cannot return on a bare ISO or standalone install.
// Stored base64-encoded so the asset stays a text file in the repo;
// decoded once at startup (16 KB of text, 12 KB of font).
const ICON_FONT_B64: &str = include_str!("../assets/fonts/InfinityFileIcons.ttf.b64");

fn icon_font_bytes() -> Vec<u8> {
    let val = |c: u8| -> Option<u32> {
        match c {
            b'A'..=b'Z' => Some((c - b'A') as u32),
            b'a'..=b'z' => Some((c - b'a' + 26) as u32),
            b'0'..=b'9' => Some((c - b'0' + 52) as u32),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    };
    let mut out = Vec::with_capacity(ICON_FONT_B64.len() * 3 / 4);
    let mut acc = 0u32;
    let mut n = 0;
    for c in ICON_FONT_B64.bytes() {
        if c == b'=' {
            break;
        }
        let Some(v) = val(c) else { continue };
        acc = (acc << 6) | v;
        n += 1;
        if n == 4 {
            out.extend_from_slice(&[(acc >> 16) as u8, (acc >> 8) as u8, acc as u8]);
            acc = 0;
            n = 0;
        }
    }
    if n == 3 {
        out.extend_from_slice(&[(acc >> 10) as u8, (acc >> 2) as u8]);
    } else if n == 2 {
        out.push((acc >> 4) as u8);
    }
    out
}

pub fn register_icon_font() {
    let dir = glib::user_cache_dir().join("infinity-file-manager");
    let path = dir.join("InfinityFileIcons.ttf");
    let bytes = icon_font_bytes();
    let fresh = fs::metadata(&path).map(|m| m.len() as usize == bytes.len()).unwrap_or(false);
    if !fresh {
        if fs::create_dir_all(&dir).is_err() || fs::write(&path, &bytes).is_err() {
            eprintln!("infinity-file-manager: could not stage bundled icon font in {}", dir.display());
            return;
        }
    }
    // FcConfigAppFontAddFile(NULL, file) via dlopen: fontconfig is present
    // wherever GTK/Pango runs, but there is no fontconfig crate dependency.
    unsafe {
        let lib = ["libfontconfig.so.1", "libfontconfig.so"].iter().find_map(|n| libloading::Library::new(n).ok());
        let Some(lib) = lib else {
            eprintln!("infinity-file-manager: libfontconfig not found; icon glyphs may not render");
            return;
        };
        let add: Result<libloading::Symbol<unsafe extern "C" fn(*mut std::ffi::c_void, *const u8) -> i32>, _> =
            lib.get(b"FcConfigAppFontAddFile\0");
        match add {
            Ok(add) => {
                let cpath = std::ffi::CString::new(path.as_os_str().as_encoded_bytes()).unwrap_or_default();
                if add(std::ptr::null_mut(), cpath.as_ptr() as *const u8) == 0 {
                    eprintln!("infinity-file-manager: fontconfig rejected bundled icon font {}", path.display());
                }
            }
            Err(e) => eprintln!("infinity-file-manager: FcConfigAppFontAddFile unavailable: {e}"),
        }
        // Keep the library loaded for the process lifetime.
        std::mem::forget(lib);
    }
}

/// Infinity Settings' per-component theme file. The Settings app writes
/// `theme_filemanager=system|dark|light` there for this app only.
fn settings_conf_path() -> PathBuf {
    glib::user_config_dir().join("infinity-desktop").join("settings.conf")
}

pub fn settings_conf_contents() -> Option<String> {
    fs::read_to_string(settings_conf_path()).ok()
}

/// Parse `theme_filemanager` from a settings.conf body.
/// `Some(true)` = dark, `Some(false)` = light; `None` = system, absent, or
/// invalid. Whitespace, quotes, case, `#`/`;` comments and other keys are
/// tolerated. The last matching key wins.
pub fn parse_component_theme(s: &str) -> Option<bool> {
    let mut out = None;
    for raw in s.lines() {
        let line = raw.split(['#', ';']).next().unwrap_or("").trim();
        let Some((k, v)) = line.split_once('=') else { continue };
        if !k.trim().eq_ignore_ascii_case("theme_filemanager") {
            continue;
        }
        let v = v.trim().trim_matches(|c| c == '"' || c == '\'').trim();
        out = match v.to_ascii_lowercase().as_str() {
            "dark" => Some(true),
            "light" => Some(false),
            _ => None,
        };
    }
    out
}

/// Component override from Settings, when one is present.
pub fn component_theme_dark() -> Option<bool> {
    settings_conf_contents().as_deref().and_then(parse_component_theme)
}

/// Whether the system is in dark mode, honouring (in order) Infinity
/// Settings' per-component override, the app's own theme setting, Infinity
/// Settings' settings.conf, the GNOME color-scheme, GTK_THEME, and GTK's
/// prefer-dark flag. Defaults to dark (Infinity's own default) when nothing
/// says otherwise.
pub fn system_dark() -> bool {
    // The Settings app's per-component override wins over the in-app setting.
    if let Some(d) = component_theme_dark() {
        return d;
    }
    match cfg_get(|c| c.theme.clone()).as_str() {
        "dark" => return true,
        "light" => return false,
        _ => {}
    }
    if let Some(s) = settings_conf_contents() {
        for ln in s.lines() {
            if let Some((k, v)) = ln.split_once('=') {
                if matches!(k.trim(), "theme_mode" | "theme") {
                    match v.trim().trim_matches('"').to_lowercase().as_str() {
                        "dark" => return true,
                        "light" => return false,
                        _ => {}
                    }
                }
            }
        }
    }
    if let Some(src) = gio::SettingsSchemaSource::default() {
        if src.lookup("org.gnome.desktop.interface", true).is_some() {
            let st = gio::Settings::new("org.gnome.desktop.interface");
            match st.string("color-scheme").as_str() {
                "prefer-dark" => return true,
                "prefer-light" => return false,
                _ => {}
            }
            let gtk_theme = st.string("gtk-theme").to_lowercase();
            if gtk_theme.contains("dark") {
                return true;
            }
            if gtk_theme.contains("light") {
                return false;
            }
        }
    }
    if let Ok(t) = std::env::var("GTK_THEME") {
        let t = t.to_lowercase();
        if t.contains("dark") {
            return true;
        }
        if t.contains("light") {
            return false;
        }
    }
    if let Some(s) = gtk::Settings::default() {
        if s.is_gtk_application_prefer_dark_theme() {
            return true;
        }
        if let Some(name) = s.gtk_theme_name() {
            let n = name.to_lowercase();
            if n.contains("dark") {
                return true;
            }
            if n.contains("light") {
                return false;
            }
        }
    }
    true
}

/// Apply cfg appearance/theme to the palette. Call before building CSS and
/// whenever the user changes either setting.
pub fn apply_appearance() {
    crate::theme::set_glass_mode(effective_appearance() == "glass");
    crate::theme::set_glass_alpha(effective_glass_alpha());
    crate::theme::set_dark(system_dark());
}

pub fn parse_filemanager_glass(s: &str) -> (Option<String>, Option<f64>) {
    let mut app = None;
    let mut alpha = None;
    for raw in s.lines() {
        let line = raw.split(['#', ';']).next().unwrap_or("").trim();
        let Some((k, v)) = line.split_once('=') else { continue };
        let k = k.trim();
        let v = v.trim().trim_matches(|c| c == '"' || c == '\'').trim();
        if k.eq_ignore_ascii_case("filemanager_appearance") {
            let val = v.to_ascii_lowercase();
            if val == "glass" || val == "opaque" {
                app = Some(val);
            }
        } else if k.eq_ignore_ascii_case("filemanager_glass_alpha") {
            let cleaned = v.strip_suffix('%').unwrap_or(v).trim();
            if let Ok(parsed) = cleaned.parse::<f64>() {
                if parsed.is_finite() {
                    let a = if parsed >= 10.0 {
                        parsed / 100.0
                    } else {
                        parsed
                    };
                    alpha = Some(a.clamp(crate::theme::GLASS_ALPHA_MIN, crate::theme::GLASS_ALPHA_MAX));
                }
            }
        }
    }
    (app, alpha)
}

pub fn effective_appearance() -> String {
    if let Some(contents) = settings_conf_contents() {
        let (app, _) = parse_filemanager_glass(&contents);
        if let Some(app) = app {
            return app;
        }
    }
    cfg_get(|c| c.appearance.clone())
}

pub fn effective_glass_alpha() -> f64 {
    if let Some(contents) = settings_conf_contents() {
        let (_, alpha) = parse_filemanager_glass(&contents);
        if let Some(alpha) = alpha {
            return alpha;
        }
    }
    cfg_get(|c| c.glass)
}

pub fn write_settings_glass(appearance: &str, alpha: f64) {
    if let Ok(val) = std::env::var("INFINITY_SNAPSHOT") {
        if !val.is_empty() {
            return;
        }
    }
    let app = if appearance.trim().eq_ignore_ascii_case("glass") {
        "glass"
    } else {
        "opaque"
    };
    let al = if !alpha.is_finite() {
        crate::theme::GLASS_ALPHA_DEFAULT
    } else {
        alpha.clamp(crate::theme::GLASS_ALPHA_MIN, crate::theme::GLASS_ALPHA_MAX)
    };

    let path = settings_conf_path();
    let existing = fs::read_to_string(&path).unwrap_or_default();
    let mut new_lines = Vec::new();
    for raw in existing.lines() {
        let trimmed = raw.trim();
        let is_comment = trimmed.starts_with('#') || trimmed.starts_with(';');
        if !is_comment {
            if let Some((k, _)) = trimmed.split_once('=') {
                let k = k.trim();
                if k.eq_ignore_ascii_case("filemanager_appearance") || k.eq_ignore_ascii_case("filemanager_glass_alpha") {
                    continue;
                }
            }
        }
        new_lines.push(raw.to_string());
    }

    new_lines.push(format!("filemanager_appearance={}", app));
    new_lines.push(format!("filemanager_glass_alpha={:.2}", al));

    let mut body = new_lines.join("\n");
    body.push('\n');

    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let tmp_path = path.with_extension(format!("tmp.{}", std::process::id()));
    if fs::write(&tmp_path, body).is_ok() {
        let _ = fs::rename(&tmp_path, &path);
    }
}

/// All disks for the sidebar / This PC: mounted filesystems from
/// /proc/mounts merged with GIO volumes (the udisks2 backend), so unmounted
/// internal partitions and USB sticks are listed too and can be mounted.
pub fn devices() -> Vec<model::Device> {
    let mut out = model::read_devices();
    let mon = gio::VolumeMonitor::get();
    for vol in mon.volumes() {
        let mount = vol.get_mount();
        let root = mount.as_ref().and_then(|m| m.root().path());
        if root.is_none() && !vol.can_mount() {
            continue;
        }
        let drive = vol.drive();
        let removable = drive.as_ref().map(|d| d.is_removable() || d.can_eject()).unwrap_or(false)
            || root.as_ref().map(|p| p.starts_with("/run/media") || p.starts_with("/media")).unwrap_or(false);
        let id = vol
            .uuid()
            .map(|u| u.to_string())
            .or_else(|| vol.identifier("unix-device").map(|d| d.to_string()))
            .unwrap_or_default();
        if let Some(p) = &root {
            if let Some(d) = out.iter_mut().find(|d| &d.path == p) {
                // Enrich the /proc/mounts entry with the volume's real label.
                let name = vol.name().to_string();
                if d.path != Path::new("/") && !name.is_empty() {
                    d.label = name;
                }
                d.removable = d.removable || removable;
                d.id = id;
                continue;
            }
        }
        let total = vol
            .identifier("unix-device")
            .and_then(|dev| model::block_size(Path::new(dev.as_str())))
            .unwrap_or(0);
        let (free, used, pct) = match &root {
            Some(p) => model::disk_usage(p).map(|u| (u.free, u.used, if u.total > 0 { u.used as f64 / u.total as f64 } else { 0.0 })).unwrap_or((0, 0, 0.0)),
            None => (0, 0, 0.0),
        };
        let total = if total > 0 { total } else { free + used };
        out.push(model::Device {
            label: vol.name().to_string(),
            path: root.clone().unwrap_or_default(),
            free,
            total,
            used,
            pct,
            removable,
            mounted: root.is_some(),
            id,
            live: false,
        });
    }
    out.sort_by(|a, b| {
        let rank = |d: &model::Device| (d.path != Path::new("/"), !d.mounted, d.removable);
        rank(a).cmp(&rank(b)).then_with(|| a.label.to_lowercase().cmp(&b.label.to_lowercase()))
    });
    out
}

/// Find a GIO volume by the id stored on a Device (uuid or unix-device).
pub fn volume_by_id(id: &str) -> Option<gio::Volume> {
    gio::VolumeMonitor::get().volumes().into_iter().find(|v| {
        v.uuid().map(|u| u.to_string()).as_deref() == Some(id)
            || v.identifier("unix-device").map(|d| d.to_string()).as_deref() == Some(id)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filemanager_glass_parsing() {
        // basic
        let res = parse_filemanager_glass("filemanager_appearance=glass\nfilemanager_glass_alpha=0.85");
        assert_eq!(res, (Some("glass".to_string()), Some(0.85)));

        // plain percent 85 and 85%
        let res1 = parse_filemanager_glass("filemanager_appearance=glass\nfilemanager_glass_alpha=85");
        assert_eq!(res1, (Some("glass".to_string()), Some(0.85)));
        let res2 = parse_filemanager_glass("filemanager_appearance=glass\nfilemanager_glass_alpha=85%");
        assert_eq!(res2, (Some("glass".to_string()), Some(0.85)));

        // clamp low / high
        let res_low = parse_filemanager_glass("filemanager_appearance=glass\nfilemanager_glass_alpha=0.10");
        assert_eq!(res_low.1, Some(crate::theme::GLASS_ALPHA_MIN));
        let res_high = parse_filemanager_glass("filemanager_appearance=glass\nfilemanager_glass_alpha=1.50");
        assert_eq!(res_high.1, Some(crate::theme::GLASS_ALPHA_MAX));

        // invalid ignored
        let res_inv = parse_filemanager_glass("filemanager_appearance=bogus\nfilemanager_glass_alpha=notanumber");
        assert_eq!(res_inv, (None, None));

        // appearance-only and alpha-only asserts
        let res_app_only = parse_filemanager_glass("filemanager_appearance=opaque");
        assert_eq!(res_app_only, (Some("opaque".to_string()), None));

        let res_alpha_only = parse_filemanager_glass("filemanager_glass_alpha=0.80");
        assert_eq!(res_alpha_only, (None, Some(0.80)));

        // formatting / comments / quotes
        let formatted = "  # comment \n   filemanager_appearance = \"glass\" ; comment \n   filemanager_glass_alpha = '0.80%' # 80 percent ";
        assert_eq!(parse_filemanager_glass(formatted), (Some("glass".to_string()), Some(0.80)));

        // last wins
        let multi = "filemanager_appearance=opaque\nfilemanager_glass_alpha=0.70\nfilemanager_appearance=glass\nfilemanager_glass_alpha=0.90";
        assert_eq!(parse_filemanager_glass(multi), (Some("glass".to_string()), Some(0.90)));
    }

    #[test]
    fn component_theme_dark_light_system() {
        assert_eq!(parse_component_theme("theme_filemanager=dark"), Some(true));
        assert_eq!(parse_component_theme("theme_filemanager=light"), Some(false));
        assert_eq!(parse_component_theme("theme_filemanager=system"), None);
        assert_eq!(parse_component_theme(""), None);
        assert_eq!(parse_component_theme("theme_filemanager=bogus"), None);
    }

    #[test]
    fn component_theme_tolerates_formatting() {
        assert_eq!(parse_component_theme("  Theme_FileManager = \"Dark\"  "), Some(true));
        assert_eq!(parse_component_theme("theme_filemanager='light'"), Some(false));
        assert_eq!(parse_component_theme("other=dark\n# theme_filemanager=dark\n"), None);
        assert_eq!(parse_component_theme("theme_filemanager=dark ; comment"), Some(true));
        assert_eq!(parse_component_theme("theme_filemanager=light # note"), Some(false));
    }

    #[test]
    fn component_theme_last_key_wins() {
        let s = "theme_filemanager=dark\ntheme_filemanager=light\n";
        assert_eq!(parse_component_theme(s), Some(false));
        let s = "theme_filemanager=dark\ntheme_filemanager=system\n";
        assert_eq!(parse_component_theme(s), None);
    }
}
