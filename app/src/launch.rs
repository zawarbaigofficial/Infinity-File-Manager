//! Command-line and URI handling for desktop integration.
//!
//! Used by the CLI (`infinity-file-manager PATH|URI...`) and by the
//! `org.freedesktop.FileManager1` D-Bus service. Both paths resolve to a
//! [`RevealPlan`]: one folder to show, plus optional items to select once its
//! listing is ready.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use tracing::{debug, warn};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RevealMode {
    /// Open folders directly. File arguments are revealed in their parent.
    Open,
    /// Reveal items inside their parent folder and select them.
    Select,
    /// Like `Select`, and open the Properties dialog afterwards.
    Properties,
}

#[derive(Debug, Clone)]
pub struct RevealPlan {
    /// Absolute path of the folder to show.
    pub directory: PathBuf,
    /// Absolute item paths inside `directory` to select after listing.
    pub select: Vec<PathBuf>,
    pub show_properties: bool,
}

pub enum CliAction {
    Run(Option<RevealPlan>),
    Help,
    Version,
}

pub fn home_plan() -> RevealPlan {
    let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("/"));
    RevealPlan {
        directory: home,
        select: Vec::new(),
        show_properties: false,
    }
}

pub fn help_text() -> String {
    format!(
        "Infinity File Manager {}\n\n\
         Usage: infinity-file-manager [OPTIONS] [PATH|URI]...\n\n\
         Arguments:\n  \
           PATH|URI   Folder to open, or file to show selected in its folder.\n\
                      Local paths and file:// URIs are supported.\n\n\
         Options:\n  \
           -h, --help       Show this help and exit\n  \
           -V, --version    Show the version and exit\n",
        env!("CARGO_PKG_VERSION")
    )
}

/// Parse process arguments (without argv[0]) into a CLI action.
pub fn parse_args<I>(args: I) -> CliAction
where
    I: IntoIterator<Item = OsString>,
{
    let mut paths = Vec::new();
    let mut options_done = false;
    for arg in args {
        if !options_done {
            if let Some(s) = arg.to_str() {
                if s == "--" {
                    options_done = true;
                    continue;
                }
                match s {
                    "-h" | "--help" => return CliAction::Help,
                    "-V" | "--version" => return CliAction::Version,
                    _ => {}
                }
                if s.starts_with('-') && s.len() > 1 {
                    debug!(option = s, "ignoring unknown option");
                    continue;
                }
            }
        }
        if let Some(path) = arg_to_path(&arg) {
            paths.push(path);
        }
    }
    CliAction::Run(plan_reveal(&paths, RevealMode::Open))
}

fn arg_to_path(arg: &OsString) -> Option<PathBuf> {
    if let Some(s) = arg.to_str() {
        let s = s.trim();
        if s.is_empty() {
            return None;
        }
        if s.starts_with("file:") || s.contains("://") {
            return uri_to_path(s);
        }
    }
    Some(PathBuf::from(arg))
}

/// Convert a `file://` (or remote) URI into a local path. Unsupported URI
/// schemes return `None` after logging a warning.
pub fn uri_to_path(uri: &str) -> Option<PathBuf> {
    let uri = uri.trim();
    if let Some(rest) = uri.strip_prefix("file://") {
        let path_part = if let Some(after) = rest.strip_prefix("localhost/") {
            format!("/{after}")
        } else if rest.starts_with('/') {
            rest.to_string()
        } else if rest.is_empty() {
            "/".to_string()
        } else {
            warn!(%uri, "unsupported host in file URI");
            return None;
        };
        return percent_decode(&path_part).map(PathBuf::from);
    }
    if let Some(rest) = uri.strip_prefix("file:") {
        if rest.starts_with('/') {
            return percent_decode(rest).map(PathBuf::from);
        }
        warn!(%uri, "unsupported file URI");
        return None;
    }
    warn!(%uri, "unsupported URI scheme");
    None
}

fn percent_decode(input: &str) -> Option<String> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len() {
                return None;
            }
            let hi = hex_val(bytes[i + 1])?;
            let lo = hex_val(bytes[i + 2])?;
            out.push((hi << 4) | lo);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

/// Build a [`RevealPlan`] from paths/URIs.
///
/// * `Open`: the first folder argument is opened; file arguments are selected
///   in their parent folder (or in that opened folder).
/// * `Select` / `Properties`: every argument is revealed in its parent folder,
///   and all items in the same folder are selected together.
pub fn plan_reveal(paths: &[PathBuf], mode: RevealMode) -> Option<RevealPlan> {
    let mut open_dirs: Vec<PathBuf> = Vec::new();
    let mut items: Vec<PathBuf> = Vec::new();

    for raw in paths {
        let abs = absolutize(raw);
        let meta = match std::fs::metadata(&abs) {
            Ok(m) => m,
            Err(err) => {
                warn!(path = %abs.display(), ?err, "skipping launch target");
                continue;
            }
        };
        if mode == RevealMode::Open && meta.is_dir() {
            let dir = std::fs::canonicalize(&abs).unwrap_or(abs);
            open_dirs.push(dir);
            continue;
        }
        // File argument, or an item to reveal inside its parent folder.
        let Some(name) = abs.file_name() else {
            // Root directory ("/") has no parent; just open it.
            open_dirs.push(std::fs::canonicalize(&abs).unwrap_or(abs));
            continue;
        };
        let Some(parent) = abs.parent() else {
            continue;
        };
        let parent = std::fs::canonicalize(parent).unwrap_or_else(|_| parent.to_path_buf());
        items.push(parent.join(name));
    }

    let (directory, select) = if !open_dirs.is_empty() {
        if open_dirs.len() > 1 {
            debug!(
                count = open_dirs.len(),
                "multiple folders requested; opening the first"
            );
        }
        let directory = open_dirs.remove(0);
        let select = items
            .into_iter()
            .filter(|p| p.parent() == Some(directory.as_path()))
            .collect();
        (directory, select)
    } else {
        let first = items.first()?.clone();
        let directory = first.parent()?.to_path_buf();
        let select = items
            .into_iter()
            .filter(|p| p.parent() == Some(directory.as_path()))
            .collect();
        (directory, select)
    };

    Some(RevealPlan {
        directory,
        select,
        show_properties: mode == RevealMode::Properties,
    })
}

fn absolutize(path: &Path) -> PathBuf {
    std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf())
}
