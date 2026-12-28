use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use ade_core::{EventBus, WindowId};
use ade_forge::{Door, Doors, Kind, Lack};
use ade_host::wire::{ToHost, When};
use ade_host::{Mac, Place, run_feeling};
use tokio::net::UnixStream;
use tokio::task::JoinHandle;

use crate::window::{PATIENCE, Window};

struct NoDoors;

impl Doors for NoDoors {
    fn door(&self, _: Kind) -> Result<Arc<dyn Door>, Lack> {
        Err(Lack::NoProgram)
    }

    fn is_in_the_history(&self, _: &Path, _: &str) -> bool {
        false
    }
}

pub struct House {
    pub folder: tempfile::TempDir,
    pub place: Place,
    pub bus: EventBus,
    pub room: Arc<AtomicU64>,
    host: JoinHandle<std::io::Result<()>>,
}

impl Drop for House {
    fn drop(&mut self) {
        self.host.abort();
    }
}

impl House {
    pub async fn stands() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let place = Place::of(folder.path());
        Self::at(folder, place, Arc::new(NoDoors)).await
    }

    pub async fn keeping(folder: tempfile::TempDir) -> Self {
        Self::keeping_with(folder, Arc::new(NoDoors)).await
    }

    pub async fn keeping_with(folder: tempfile::TempDir, doors: Arc<dyn Doors>) -> Self {
        let store = folder.path().join("usta.db");
        let place = Place::of(folder.path()).keeping(&store);
        Self::at(folder, place, doors).await
    }

    async fn at(folder: tempfile::TempDir, place: Place, doors: Arc<dyn Doors>) -> Self {
        std::fs::create_dir_all(&place.folder).unwrap();
        let bus = EventBus::new(64);
        let (own, heard) = (place.clone(), bus.clone());
        let lost = folder.path().join("no-network");
        let room = Arc::new(AtomicU64::new(u64::MAX));
        let free = Arc::clone(&room);
        let mac = Mac {
            feels: Arc::new(move || !lost.exists()),
            doors,
            room: Arc::new(move |_| Some(free.load(Ordering::SeqCst))),
        };
        let host =
            tokio::spawn(async move { run_feeling(&own, None, heard, PATIENCE, || {}, mac).await });
        while UnixStream::connect(&place.socket).await.is_err() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        Self {
            folder,
            place,
            bus,
            room,
            host,
        }
    }

    pub async fn lets_in(&self, window: WindowId) -> Window {
        let stream = UnixStream::connect(&self.place.socket).await.unwrap();
        Window::greets_as(window, stream).await
    }

    pub async fn stops(mut self) -> tempfile::TempDir {
        let mut window = self.lets_in(WindowId::new()).await;
        window.says(ToHost::Stop(When::Now)).await;
        (&mut self.host).await.unwrap().unwrap();
        std::mem::replace(&mut self.folder, tempfile::tempdir().unwrap())
    }
}
