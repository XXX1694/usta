use std::sync::Arc;
use std::time::Duration;

use ade_core::{EventBus, WindowId};
use ade_host::wire::{ToHost, When};
use ade_host::{Place, run_feeling};
use tokio::net::UnixStream;
use tokio::task::JoinHandle;

use crate::window::{PATIENCE, Window};

pub struct House {
    pub folder: tempfile::TempDir,
    pub place: Place,
    pub bus: EventBus,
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
        Self::at(folder, place).await
    }

    pub async fn keeping(folder: tempfile::TempDir) -> Self {
        let store = folder.path().join("usta.db");
        let place = Place::of(folder.path()).keeping(&store);
        Self::at(folder, place).await
    }

    async fn at(folder: tempfile::TempDir, place: Place) -> Self {
        std::fs::create_dir_all(&place.folder).unwrap();
        let bus = EventBus::new(64);
        let (own, heard) = (place.clone(), bus.clone());
        let lost = folder.path().join("no-network");
        let feels = Arc::new(move || !lost.exists());
        let host =
            tokio::spawn(
                async move { run_feeling(&own, None, heard, PATIENCE, || {}, feels).await },
            );
        while UnixStream::connect(&place.socket).await.is_err() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        Self {
            folder,
            place,
            bus,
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
