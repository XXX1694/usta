use std::cell::Cell;
use std::sync::mpsc::{RecvTimeoutError, SyncSender, sync_channel};
use std::thread;
use std::time::{Duration, Instant};

use tokio::sync::mpsc::UnboundedSender;

use crate::android::controller;
use crate::android::keys::Keys;
use crate::error::DeviceError;
use crate::live::{Act, Side, Touch};

const PATIENCE: Duration = Duration::from_secs(6);
const PIECE: usize = 7;
const BETWEEN_PIECES: Duration = Duration::from_millis(4);
const TYPED_UP_TO: usize = 200;
const READ_BY_THE_APP: Duration = Duration::from_millis(120);
const EMULATOR: &str = "the emulator";
const GONE: &str = "the emulator is gone";

#[derive(Debug)]
pub(super) enum Want {
    Touch(Touch),
    Events(Vec<Vec<u8>>),
    Turn(Side),
    Borrow(String),
}

#[derive(Debug)]
pub(super) struct Ask {
    pub(super) want: Want,
    pub(super) answer: SyncSender<Result<(), DeviceError>>,
}

pub(super) struct Carrier {
    pub(super) asks: UnboundedSender<Ask>,
    pub(super) keys: Keys,
    pub(super) typed: Cell<Option<Instant>>,
}

impl Carrier {
    pub(super) fn carry(&self, act: Act) -> Result<(), DeviceError> {
        match act {
            Act::Touch(touch) => self.ask(Want::Touch(touch)),
            Act::Text(text) => self.text(&text),
            Act::Press(press) => match &self.keys {
                Keys::Wired => match controller::pressed(press) {
                    Some(events) => self.ask(Want::Events(events)),
                    None => Ok(()),
                },
                Keys::Missing(link) => link.press_key(press),
            },
            Act::Button(button) => self.ask(Want::Events(controller::button(button))),
            Act::Turn(side) => self.ask(Want::Turn(side)),
            Act::Hover(_) | Act::Wheel(_) => Ok(()),
        }
    }

    fn text(&self, text: &str) -> Result<(), DeviceError> {
        if !can_be_typed(text) {
            self.wait_for_the_keys_before();
            self.ask(Want::Borrow(text.to_owned()))?;
            match &self.keys {
                Keys::Wired => self.ask(Want::Events(controller::paste()))?,
                Keys::Missing(link) => link.paste()?,
            }
            thread::sleep(READ_BY_THE_APP);
            return Ok(());
        }
        if let Keys::Missing(link) = &self.keys {
            return link.type_in(text);
        }
        let letters: Vec<char> = text.chars().collect();
        for piece in letters.chunks(PIECE) {
            let piece: String = piece.iter().collect();
            self.ask(Want::Events(vec![controller::typed(&piece)]))?;
            thread::sleep(BETWEEN_PIECES);
        }
        self.typed.set(Some(Instant::now()));
        Ok(())
    }

    fn wait_for_the_keys_before(&self) {
        if let Some(typed) = self.typed.take() {
            thread::sleep(READ_BY_THE_APP.saturating_sub(typed.elapsed()));
        }
    }

    fn ask(&self, want: Want) -> Result<(), DeviceError> {
        let gone = || DeviceError::Refused(GONE.to_owned());
        let (answer, answered) = sync_channel(1);
        self.asks.send(Ask { want, answer }).map_err(|_| gone())?;
        match answered.recv_timeout(PATIENCE) {
            Ok(answer) => answer,
            Err(RecvTimeoutError::Disconnected) => Err(gone()),
            Err(RecvTimeoutError::Timeout) => Err(DeviceError::TimedOut(EMULATOR.to_owned())),
        }
    }
}

fn can_be_typed(text: &str) -> bool {
    let on_the_keys = |letter: char| matches!(letter, ' '..='~' | '\n' | '\t');
    text.len() <= TYPED_UP_TO && text.chars().all(on_the_keys)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_no_key_has_goes_through_the_clipboard() {
        assert!(can_be_typed("wifi 100%\n"));
        assert!(!can_be_typed("Привет"));
        assert!(!can_be_typed("naïve"));
        assert!(!can_be_typed(&"a".repeat(TYPED_UP_TO + 1)));
    }
}
