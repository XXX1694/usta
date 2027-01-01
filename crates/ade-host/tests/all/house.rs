use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ade_core::{EventBus, MacNow, WindowId};
use ade_forge::{Door, Doors, Kind, Lack};
use ade_host::wire::{ToHost, When};
use ade_host::{Lamp, Lid, Mac, Place, run_feeling};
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

#[derive(Clone)]
pub struct PretendedLid {
    pub heard: Arc<Mutex<Vec<bool>>>,
    pub is_plugged: Arc<Mutex<bool>>,
    pub has_another_display: Arc<Mutex<Option<bool>>>,
}

impl Default for PretendedLid {
    fn default() -> Self {
        Self {
            heard: Arc::default(),
            is_plugged: Arc::new(Mutex::new(true)),
            has_another_display: Arc::new(Mutex::new(Some(false))),
        }
    }
}

impl Lid for PretendedLid {
    fn has_a_lid(&self) -> bool {
        true
    }

    fn mac(&self) -> MacNow {
        MacNow {
            has_another_display: *self.has_another_display.lock().unwrap(),
            is_plugged: Some(*self.is_plugged.lock().unwrap()),
            is_hot: Some(false),
        }
    }

    fn is_told(&mut self, brings_sleep: bool) -> bool {
        self.heard.lock().unwrap().push(brings_sleep);
        true
    }
}

pub struct House {
    pub lid: PretendedLid,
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
        Self::at(folder, place, Arc::new(NoDoors), None).await
    }

    pub async fn keeping(folder: tempfile::TempDir) -> Self {
        Self::keeping_with(folder, Arc::new(NoDoors)).await
    }

    pub async fn keeping_with(folder: tempfile::TempDir, doors: Arc<dyn Doors>) -> Self {
        let store = folder.path().join("usta.db");
        let place = Place::of(folder.path()).keeping(&store);
        Self::at(folder, place, doors, None).await
    }

    pub async fn keeping_with_a_lamp(folder: tempfile::TempDir, lamp: Lamp) -> Self {
        let store = folder.path().join("usta.db");
        let place = Place::of(folder.path()).keeping(&store);
        Self::at(folder, place, Arc::new(NoDoors), Some(lamp)).await
    }

    async fn at(
        folder: tempfile::TempDir,
        place: Place,
        doors: Arc<dyn Doors>,
        lamp: Option<Lamp>,
    ) -> Self {
        std::fs::create_dir_all(&place.folder).unwrap();
        let bus = EventBus::new(64);
        let (own, heard) = (place.clone(), bus.clone());
        let lost = folder.path().join("no-network");
        let room = Arc::new(AtomicU64::new(u64::MAX));
        let free = Arc::clone(&room);
        let lid = PretendedLid::default();
        let mac = Mac {
            feels: Arc::new(move || !lost.exists()),
            doors,
            room: Arc::new(move |_| Some(free.load(Ordering::SeqCst))),
            lid: Box::new(lid.clone()),
            lamp,
        };
        let host =
            tokio::spawn(async move { run_feeling(&own, None, heard, PATIENCE, || {}, mac).await });
        while UnixStream::connect(&place.socket).await.is_err() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        Self {
            lid,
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
