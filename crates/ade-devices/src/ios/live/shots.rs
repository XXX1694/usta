use std::sync::Arc;
use std::sync::mpsc::{RecvTimeoutError, Sender, channel};
use std::thread;
use std::time::Duration;

use super::axe::AxeHand;
use super::source::NO_PICTURE;
use super::way::{End, Power, Running, Stage};
use crate::device::Device;
use crate::error::DeviceError;
use crate::frame::Frame;
use crate::ios::IosDevice;
use crate::live::{Act, Pace, Picture};

const THREAD: &str = "usta-simulator-shots";
const FULL: Duration = Duration::from_millis(120);
const LOW: Duration = Duration::from_secs(1);

pub(super) struct Shots {
    hand: Option<AxeHand>,
    pace: Sender<Pace>,
}

impl Shots {
    pub(super) fn start(
        device: IosDevice,
        hand: Option<AxeHand>,
        pace: Pace,
        stage: Stage,
    ) -> Self {
        let (tell, paces) = channel();
        let _ = tell.send(pace);
        let taking = thread::Builder::new()
            .name(THREAD.to_owned())
            .spawn(move || {
                stage.power(Power::On);
                let mut camera = Camera {
                    device,
                    stage,
                    last: None,
                };
                let mut pace = Pace::Paused;
                loop {
                    let heard = match pace {
                        Pace::Full => paces.recv_timeout(FULL),
                        Pace::Low => paces.recv_timeout(LOW),
                        Pace::Paused => paces.recv().map_err(|_| RecvTimeoutError::Disconnected),
                    };
                    match heard {
                        Ok(wanted) => pace = wanted,
                        Err(RecvTimeoutError::Timeout) => {}
                        Err(RecvTimeoutError::Disconnected) => return,
                    }
                    if pace != Pace::Paused
                        && let Err(error) = camera.shoot()
                    {
                        tracing::warn!(%error, "the simulator gave no screenshot");
                        camera.stage.ended(End::Broke(NO_PICTURE.to_owned()));
                        return;
                    }
                }
            });
        if let Err(error) = taking {
            tracing::error!(%error, "the screenshots have no thread");
        }
        Self { hand, pace: tell }
    }
}

impl Running for Shots {
    fn pace(&mut self, pace: Pace) -> Result<(), DeviceError> {
        let _ = self.pace.send(pace);
        Ok(())
    }

    fn carry(&mut self, act: Act) -> Result<(), DeviceError> {
        match self.hand.as_mut() {
            Some(hand) => hand.carry(act),
            None => Err(DeviceError::missing("axe", crate::ios::AXE_HINT)),
        }
    }

    fn stop(self: Box<Self>) {}
}

struct Camera {
    device: IosDevice,
    stage: Stage,
    last: Option<Arc<Frame>>,
}

impl Camera {
    fn shoot(&mut self) -> Result<(), DeviceError> {
        let frame = Arc::new(self.device.screenshot()?);
        if self.last.as_ref() == Some(&frame) {
            return Ok(());
        }
        self.stage.feed.show(Picture::encoded(Arc::clone(&frame))?);
        if self.last.replace(frame).is_none() {
            self.stage.shown();
        }
        Ok(())
    }
}
