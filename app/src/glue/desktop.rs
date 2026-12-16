//! Desktop integration: expose the standard `org.freedesktop.FileManager1`
//! D-Bus service so desktops, browsers and other apps can ask Infinity File
//! Manager to show folders, reveal items, or open item properties.
//!
//! D-Bus method calls run on the Tokio runtime. Requests are forwarded through
//! a channel to the Slint event loop and applied by a timer pump (the same
//! pattern used by the UDisks2 and MTP background workers).

use std::future::pending;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use slint::{ComponentHandle, Timer, TimerMode};
use tokio::runtime::Runtime;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tracing::{debug, info, warn};
use zbus::interface;

use crate::glue::navigation;
use crate::glue::watcher::WatcherHandle;
use crate::launch::{self, RevealMode};
use crate::state::AppStateRc;
use crate::MainWindow;

const BUS_NAME: &str = "org.freedesktop.FileManager1";
const OBJECT_PATH: &str = "/org/freedesktop/FileManager1";

struct FileManager1Service {
    tx: UnboundedSender<RevealRequest>,
}

#[derive(Debug)]
struct RevealRequest {
    uris: Vec<String>,
    mode: RevealMode,
}

#[interface(name = "org.freedesktop.FileManager1")]
impl FileManager1Service {
    async fn show_folders(&self, uris: Vec<String>, startup_id: String) {
        debug!(?uris, %startup_id, "FileManager1.ShowFolders");
        let _ = self.tx.send(RevealRequest {
            uris,
            mode: RevealMode::Open,
        });
    }

    async fn show_items(&self, uris: Vec<String>, startup_id: String) {
        debug!(?uris, %startup_id, "FileManager1.ShowItems");
        let _ = self.tx.send(RevealRequest {
            uris,
            mode: RevealMode::Select,
        });
    }

    async fn show_item_properties(&self, uris: Vec<String>, startup_id: String) {
        debug!(?uris, %startup_id, "FileManager1.ShowItemProperties");
        let _ = self.tx.send(RevealRequest {
            uris,
            mode: RevealMode::Properties,
        });
    }
}

pub fn install(app: &MainWindow, rt: &Arc<Runtime>, state: AppStateRc, watcher: WatcherHandle) {
    let (tx, rx) = unbounded_channel::<RevealRequest>();
    install_pump(app, rt.clone(), state, watcher, rx);

    rt.spawn(async move {
        if let Err(err) = serve_file_manager1(tx).await {
            warn!(?err, "FileManager1 D-Bus service unavailable");
        }
    });
}

async fn serve_file_manager1(tx: UnboundedSender<RevealRequest>) -> zbus::Result<()> {
    let service = FileManager1Service { tx };
    let _conn = zbus::connection::Builder::session()?
        .name(BUS_NAME)?
        .serve_at(OBJECT_PATH, service)?
        .build()
        .await?;
    info!(bus = BUS_NAME, path = OBJECT_PATH, "FileManager1 D-Bus service registered");
    pending::<()>().await;
    Ok(())
}

fn install_pump(
    app: &MainWindow,
    rt: Arc<Runtime>,
    state: AppStateRc,
    watcher: WatcherHandle,
    mut rx: UnboundedReceiver<RevealRequest>,
) {
    let weak = app.as_weak();
    let timer = Timer::default();
    timer.start(TimerMode::Repeated, Duration::from_millis(150), move || {
        let Some(app) = weak.upgrade() else {
            return;
        };
        while let Ok(req) = rx.try_recv() {
            let paths: Vec<PathBuf> = req
                .uris
                .iter()
                .filter_map(|uri| launch::uri_to_path(uri))
                .collect();
            if paths.is_empty() {
                continue;
            }
            let Some(plan) = launch::plan_reveal(&paths, req.mode) else {
                warn!("FileManager1 request has no reachable targets");
                continue;
            };
            navigation::apply_reveal_plan(&app, &rt, state.clone(), watcher.clone(), plan);
        }
    });
    Box::leak(Box::new(timer));
}
