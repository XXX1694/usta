use std::path::PathBuf;
use std::thread;
use std::time::Duration;

use tokio::runtime::Builder;
use tokio::sync::oneshot;
use tokio::time::sleep;

use super::controller::Controller;
use super::door::Door;
use super::grpc::{Channel, Fault};

const THREAD: &str = "usta-android-heart";
const BEAT: Duration = Duration::from_secs(15);
const LOOK_AGAIN: Duration = Duration::from_millis(500);

pub(super) struct Heart {
    _beating: oneshot::Sender<()>,
}

impl Heart {
    pub(super) fn beating_for(described_in: PathBuf, port: u16) -> Self {
        let (beating, stopped) = oneshot::channel();
        let started = thread::Builder::new()
            .name(THREAD.to_owned())
            .spawn(move || beat_until(stopped, described_in, port));
        if let Err(error) = started {
            tracing::error!(%error, "the emulator will end by itself, its heart has no thread");
        }
        Self { _beating: beating }
    }
}

fn beat_until(stopped: oneshot::Receiver<()>, described_in: PathBuf, port: u16) {
    let runtime = match Builder::new_current_thread().enable_all().build() {
        Ok(runtime) => runtime,
        Err(error) => {
            tracing::error!(%error, "the emulator will end by itself, its heart has no runtime");
            return;
        }
    };
    runtime.block_on(async {
        tokio::select! {
            _ = stopped => {}
            () = beat(described_in, port) => {}
        }
    });
}

async fn beat(described_in: PathBuf, port: u16) {
    let mut controller: Option<Controller> = None;
    loop {
        let beaten = match &controller {
            Some(controller) => controller.health().await.map(drop),
            None => connected(&described_in, port).await.map(|open| {
                controller = Some(open);
            }),
        };
        let pause = match beaten {
            Ok(()) => BEAT,
            Err(fault) => {
                tracing::trace!(%fault, "a heartbeat did not reach the emulator");
                controller = None;
                LOOK_AGAIN
            }
        };
        sleep(pause).await;
    }
}

async fn connected(described_in: &std::path::Path, port: u16) -> Result<Controller, Fault> {
    let door = Door::described_in(described_in).map_err(|shut| Fault::Silent(shut.to_string()))?;
    if door.port != port {
        tracing::warn!(
            wanted = port,
            given = door.port,
            "the emulator listens elsewhere"
        );
    }
    let controller = Controller(Channel::open(&door).await?);
    controller.health().await?;
    Ok(controller)
}
