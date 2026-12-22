use std::future::pending;
use std::time::{Duration, Instant};

use tokio::time::sleep_until;

use super::asks::Want;
use crate::android::controller::{self, Controller, Finger};
use crate::android::grpc::{Fault, Outgoing};
use crate::error::DeviceError;
use crate::live::{Phase, Place, Side, Touch, Turn};

const FINGERS: i64 = 2;
const KEPT_FOR: Duration = Duration::from_secs(1);
const NO_SIZE: &str = "the size of the screen is not known yet";

pub(super) struct Borrowed {
    before: String,
    now: String,
    due: Instant,
}

#[derive(Default)]
pub(super) struct Left {
    borrowed: Option<Borrowed>,
    down: bool,
}

impl Left {
    pub(super) fn is_nothing(&self) -> bool {
        self.borrowed.is_none() && !self.down
    }
}

pub(super) enum Heard {
    ClipboardIsDue,
    Ended(Fault),
}

pub(super) struct Hand {
    controller: Controller,
    stream: Outgoing,
    borrowed: Option<Borrowed>,
    pub(super) down: bool,
}

impl Hand {
    pub(super) async fn over(controller: &Controller, left: &mut Left) -> Result<Self, Fault> {
        let mut stream = controller.hand().await?;
        let left_down: Vec<Finger> = (0..FINGERS).map(|id| Finger { id, at: (0, 0) }).collect();
        stream.send(&controller::fingers_up(&left_down))?;
        Ok(Self {
            controller: controller.clone(),
            stream,
            borrowed: std::mem::take(left).borrowed,
            down: false,
        })
    }

    pub(super) fn leaves(self) -> Left {
        Left {
            borrowed: self.borrowed,
            down: self.down,
        }
    }

    pub(super) async fn heard(&mut self) -> Heard {
        let due = async {
            match &self.borrowed {
                Some(borrowed) => sleep_until(borrowed.due.into()).await,
                None => pending().await,
            }
        };
        tokio::select! {
            () = due => Heard::ClipboardIsDue,
            fault = self.stream.ended() => Heard::Ended(fault),
        }
    }

    pub(super) async fn serve(
        &mut self,
        want: Want,
        held: Turn,
        panel: Option<(i32, i32)>,
    ) -> Result<(), DeviceError> {
        match want {
            Want::Touch(touch) => {
                let panel = panel.ok_or_else(|| DeviceError::Refused(NO_SIZE.to_owned()))?;
                self.touch(touch, held, panel)?;
            }
            Want::Events(events) => self.all(&events)?,
            Want::Turn(side) => self.turn(side).await?,
            Want::Borrow(text) => self.borrow(text).await?,
        }
        Ok(())
    }

    fn all(&mut self, events: &[Vec<u8>]) -> Result<(), Fault> {
        events.iter().try_for_each(|event| self.stream.send(event))
    }

    fn touch(&mut self, touch: Touch, held: Turn, panel: (i32, i32)) -> Result<(), Fault> {
        let finger = |id: i64, shown: Place| Finger {
            id,
            at: held.native(shown.inside()).on(panel),
        };
        let mut fingers = vec![finger(0, touch.first)];
        fingers.extend(touch.second.map(|second| finger(1, second)));
        match touch.phase {
            Phase::Down | Phase::Move => {
                self.down = true;
                self.stream.send(&controller::fingers_down(&fingers))
            }
            Phase::Up => {
                self.down = false;
                self.stream.send(&controller::fingers_up(&fingers))
            }
            Phase::Cancel => {
                self.down = false;
                self.all(&controller::fingers_away(&fingers))
            }
        }
    }

    async fn turn(&self, side: Side) -> Result<(), Fault> {
        let mut angles = self.controller.tilt().await?;
        angles.resize(3, 0.0);
        angles[2] = turned(angles[2], side);
        self.controller.set_tilt(&angles).await
    }

    async fn borrow(&mut self, text: String) -> Result<(), Fault> {
        let before = match self.borrowed.take() {
            Some(borrowed) => borrowed.before,
            None => self.controller.clipboard().await?,
        };
        self.borrowed = Some(Borrowed {
            before,
            now: text.clone(),
            due: Instant::now() + KEPT_FOR,
        });
        self.controller.set_clipboard(&text).await
    }

    pub(super) async fn give_back(&mut self) {
        let Some(borrowed) = self.borrowed.take() else {
            return;
        };
        let given_back = async {
            if self.controller.clipboard().await? == borrowed.now {
                self.controller.set_clipboard(&borrowed.before).await?;
            }
            Ok::<(), Fault>(())
        };
        if let Err(fault) = given_back.await {
            tracing::warn!(%fault, "the old clipboard of an emulator was not put back");
        }
    }

    pub(super) async fn finish(mut self) {
        self.give_back().await;
        self.stream.finish().await;
    }
}

fn turned(angle: f32, side: Side) -> f32 {
    let quarter = (angle / 90.0).round() * 90.0;
    let turned = match side {
        Side::Left => quarter + 90.0,
        Side::Right => quarter - 90.0,
    };
    if turned > 180.0 {
        turned - 360.0
    } else if turned <= -180.0 {
        turned + 360.0
    } else {
        turned
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_turns_to_one_side_come_back_to_the_start() {
        let around = |side: Side| {
            let mut angle = 3.0;
            [(); 4].map(|()| {
                angle = turned(angle, side);
                angle
            })
        };
        assert_eq!(around(Side::Left), [90.0, 180.0, -90.0, 0.0]);
        assert_eq!(around(Side::Right), [-90.0, 180.0, 90.0, 0.0]);
    }
}
