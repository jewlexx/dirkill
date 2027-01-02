use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::Duration,
};

use flume::{unbounded, Receiver, RecvTimeoutError, SendError, Sender};

use crate::files::DirEntry;

pub type UpdateChannel = Option<DirEntry>;

#[derive(Debug, Clone)]
pub struct Comms {
    entries_tx: Arc<Sender<UpdateChannel>>,
    entries_rx: Arc<Receiver<UpdateChannel>>,

    changed: Arc<AtomicBool>,
    loading: Arc<AtomicBool>,
}

impl Default for Comms {
    fn default() -> Self {
        let (entries_tx, entries_rx) = unbounded::<UpdateChannel>();

        Self {
            entries_tx: Arc::new(entries_tx),
            entries_rx: Arc::new(entries_rx),

            changed: Arc::new(AtomicBool::new(true)),
            loading: Arc::new(AtomicBool::new(false)),
        }
    }
}

impl Comms {
    pub fn set_loading(&self, loading: bool) {
        self.loading.store(loading, Ordering::Relaxed);
    }
    #[must_use]
    pub fn loading(&self) -> bool {
        self.loading.load(Ordering::Relaxed)
    }

    #[track_caller]
    #[tracing::instrument(skip(self))]
    pub fn set_changed(&self, changed: bool) {
        self.changed.store(changed, Ordering::Relaxed);
    }

    #[must_use]
    pub fn changed(&self) -> bool {
        self.changed.load(Ordering::Relaxed)
    }

    pub async fn handle_changed<R>(&self, cb: impl AsyncFnOnce() -> R) -> Option<R> {
        if self.changed() {
            let r = cb().await;
            self.set_changed(false);
            Some(r)
        } else {
            None
        }
    }

    pub async fn push_entry(&self, entry: DirEntry) -> Result<(), SendError<()>> {
        self.entries_tx
            .send_async(Some(entry))
            .await
            .map_err(|_| SendError(()))
    }

    pub async fn push_sort_tick(&self) -> Result<(), SendError<()>> {
        self.entries_tx
            .send_async(None)
            .await
            .map_err(|_| SendError(()))
    }

    pub fn pop_entry(&self) -> Result<Option<DirEntry>, RecvTimeoutError> {
        self.entries_rx.recv_timeout(Duration::from_millis(100))
    }
}
