use std::path::Path;
use std::sync::Arc;

use futures::StreamExt;
use futures::channel::mpsc;
use gpui::AppContext as _;
use gpui::{Context, EventEmitter, Task};
use yp_core::CancelToken;
use yp_host::upscalers::{
    self, UpscalerError, UpscalerKind, UpscalerProgress,
};

use crate::{AppEnv, BusyScope, PlayState, StateExt};

pub type UpscalerDownloader = dyn Fn(
        UpscalerKind,
        &Path,
        &CancelToken,
        Box<dyn FnMut(UpscalerProgress) + Send>,
    ) -> Result<(), UpscalerError>
    + Send
    + Sync;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpscalerActivity {
    Idle,
    Downloading(UpscalerProgress),
    Removing,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpscalerState {
    pub kind: UpscalerKind,
    pub installed: bool,
    pub activity: UpscalerActivity,
    pub error: Option<UpscalerError>,
    pub restart_required: bool,
}

impl UpscalerState {
    fn new(kind: UpscalerKind, installed: bool) -> Self {
        Self {
            kind,
            installed,
            activity: UpscalerActivity::Idle,
            error: None,
            restart_required: false,
        }
    }

    pub fn is_busy(&self) -> bool {
        !matches!(self.activity, UpscalerActivity::Idle)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpscalerEvent {
    Changed(UpscalerKind),
}

struct Slot {
    state: UpscalerState,
    cancel: Option<CancelToken>,
    task: Option<Task<()>>,
}

impl Slot {
    fn new(kind: UpscalerKind, installed: bool) -> Self {
        Self {
            state: UpscalerState::new(kind, installed),
            cancel: None,
            task: None,
        }
    }
}

fn slot_index(kind: UpscalerKind) -> usize {
    match kind {
        UpscalerKind::Dlss => 0,
        UpscalerKind::Fsr => 1,
    }
}

fn default_downloader(
    kind: UpscalerKind,
    target_dir: &Path,
    cancel: &CancelToken,
    mut on_progress: Box<dyn FnMut(UpscalerProgress) + Send>,
) -> Result<(), UpscalerError> {
    upscalers::download(kind, target_dir, cancel, move |p| on_progress(p))
}

fn initial_progress(kind: UpscalerKind) -> UpscalerProgress {
    let files = kind.files();
    let first = &files[0];
    let total_bytes: u64 = files.iter().map(|f| f.approx_bytes).sum();
    UpscalerProgress {
        file_name: first.file_name,
        file_index: 0,
        file_count: files.len(),
        file_downloaded: 0,
        file_total: Some(first.approx_bytes),
        total_downloaded: 0,
        total_bytes: Some(total_bytes),
    }
}

pub struct UpscalerStore {
    env: AppEnv,
    slots: [Slot; 2],
    downloader: Arc<UpscalerDownloader>,
}

impl EventEmitter<UpscalerEvent> for UpscalerStore {}

impl UpscalerStore {
    pub fn new(env: AppEnv, _cx: &mut Context<Self>) -> Self {
        let dir = upscalers::target_dir(&env.paths);
        let slots = [
            Slot::new(UpscalerKind::Dlss, upscalers::is_installed(UpscalerKind::Dlss, dir)),
            Slot::new(UpscalerKind::Fsr, upscalers::is_installed(UpscalerKind::Fsr, dir)),
        ];
        Self {
            env,
            slots,
            downloader: Arc::new(default_downloader),
        }
    }

    pub fn set_downloader(&mut self, downloader: Arc<UpscalerDownloader>) {
        self.downloader = downloader;
    }

    pub fn target_dir(&self) -> &Path {
        upscalers::target_dir(&self.env.paths)
    }

    pub fn state(&self, kind: UpscalerKind) -> &UpscalerState {
        &self.slots[slot_index(kind)].state
    }

    pub fn is_installed(&self, kind: UpscalerKind) -> bool {
        self.state(kind).installed
    }

    pub fn is_busy(&self, kind: UpscalerKind) -> bool {
        self.state(kind).is_busy()
    }

    pub fn any_restart_required(&self) -> bool {
        self.slots.iter().any(|slot| slot.state.restart_required)
    }

    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        let dir = upscalers::target_dir(&self.env.paths).to_path_buf();
        let mut changed = Vec::new();
        for kind in UpscalerKind::ALL {
            let installed = upscalers::is_installed(kind, &dir);
            let slot = &mut self.slots[slot_index(kind)];
            if slot.state.installed != installed {
                slot.state.installed = installed;
                changed.push(kind);
            }
        }
        if !changed.is_empty() {
            for kind in changed {
                cx.emit(UpscalerEvent::Changed(kind));
            }
            cx.notify();
        }
    }

    pub fn clear_restart_required(&mut self, cx: &mut Context<Self>) {
        let mut changed = Vec::new();
        for kind in UpscalerKind::ALL {
            let slot = &mut self.slots[slot_index(kind)];
            if slot.state.restart_required {
                slot.state.restart_required = false;
                changed.push(kind);
            }
        }
        if !changed.is_empty() {
            for kind in changed {
                cx.emit(UpscalerEvent::Changed(kind));
            }
            cx.notify();
        }
    }

    pub fn install(&mut self, kind: UpscalerKind, cx: &mut Context<Self>) {
        let idx = slot_index(kind);
        if self.slots[idx].state.is_busy() {
            return;
        }
        let dir = upscalers::target_dir(&self.env.paths).to_path_buf();
        let cancel = CancelToken::new();
        let cancel_bg = cancel.clone();
        let downloader = self.downloader.clone();
        let (tx, mut rx) = mpsc::unbounded::<UpscalerProgress>();
        let busy = cx.stores().busy.clone();
        let busy_handle = busy.update(cx, |busy, cx| busy.enter(BusyScope::General, cx));

        let slot = &mut self.slots[idx];
        slot.cancel = Some(cancel);
        slot.state.activity = UpscalerActivity::Downloading(initial_progress(kind));
        slot.state.error = None;
        cx.emit(UpscalerEvent::Changed(kind));
        cx.notify();

        let dir_bg = dir.clone();
        let download_task = cx.background_spawn(async move {
            let result = downloader(
                kind,
                &dir_bg,
                &cancel_bg,
                Box::new(move |progress| {
                    let _ = tx.unbounded_send(progress);
                }),
            );
            let installed = upscalers::is_installed(kind, &dir_bg);
            (result, installed)
        });

        self.slots[idx].task = Some(cx.spawn(async move |this, cx| {
            let _busy = busy_handle;
            while let Some(mut latest) = rx.next().await {
                while let Ok(next) = rx.try_recv() {
                    latest = next;
                }
                let updated = this.update(cx, |store, cx| {
                    let slot = &mut store.slots[slot_index(kind)];
                    if matches!(slot.state.activity, UpscalerActivity::Downloading(_)) {
                        slot.state.activity = UpscalerActivity::Downloading(latest);
                        cx.emit(UpscalerEvent::Changed(kind));
                        cx.notify();
                    }
                });
                if updated.is_err() {
                    break;
                }
            }

            let (result, installed) = download_task.await;
            let _ = this.update(cx, |store, cx| {
                let running = cx.stores().session.read(cx).play_state() != PlayState::Idle;
                let slot = &mut store.slots[slot_index(kind)];
                slot.cancel = None;
                slot.task = None;
                slot.state.installed = installed;
                slot.state.activity = UpscalerActivity::Idle;
                match result {
                    Ok(()) => {
                        slot.state.error = None;
                        if running {
                            slot.state.restart_required = true;
                        }
                    }
                    Err(UpscalerError::Cancelled) => {
                        slot.state.error = None;
                    }
                    Err(err) => {
                        slot.state.error = Some(err);
                    }
                }
                cx.emit(UpscalerEvent::Changed(kind));
                cx.notify();
            });
        }));
    }

    pub fn cancel(&mut self, kind: UpscalerKind, _cx: &mut Context<Self>) {
        if let Some(cancel) = &self.slots[slot_index(kind)].cancel {
            cancel.cancel();
        }
    }

    pub fn remove(&mut self, kind: UpscalerKind, cx: &mut Context<Self>) {
        let idx = slot_index(kind);
        if self.slots[idx].state.is_busy() {
            return;
        }
        let dir = upscalers::target_dir(&self.env.paths).to_path_buf();
        let slot = &mut self.slots[idx];
        slot.state.activity = UpscalerActivity::Removing;
        slot.state.error = None;
        cx.emit(UpscalerEvent::Changed(kind));
        cx.notify();

        let remove_task = cx.background_spawn(async move {
            let result = upscalers::remove(kind, &dir);
            let installed = upscalers::is_installed(kind, &dir);
            (result, installed)
        });

        self.slots[idx].task = Some(cx.spawn(async move |this, cx| {
            let (result, installed) = remove_task.await;
            let _ = this.update(cx, |store, cx| {
                let running = cx.stores().session.read(cx).play_state() != PlayState::Idle;
                let slot = &mut store.slots[slot_index(kind)];
                slot.task = None;
                slot.state.installed = installed;
                slot.state.activity = UpscalerActivity::Idle;
                match result {
                    Ok(removed) => {
                        slot.state.error = None;
                        if removed > 0 && running {
                            slot.state.restart_required = true;
                        }
                    }
                    Err(err) => {
                        slot.state.error = Some(err);
                    }
                }
                cx.emit(UpscalerEvent::Changed(kind));
                cx.notify();
            });
        }));
    }
}
