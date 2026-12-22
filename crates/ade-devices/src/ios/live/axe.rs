use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::process::{Child, ChildStdin, ChildStdout, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::Value;

use super::typing::pressed;
use super::way::Turns;
use super::wire::Asked;
use crate::device::Device;
use crate::error::DeviceError;
use crate::ios::IosDevice;
use crate::ios::panel::{Panel, panel_in};
use crate::live::{Act, Button, Phase, Place, Side, Touch, Turn};
use crate::program::Program;

const STILL: f32 = 0.015;
const QUICKEST: f32 = 0.05;
const SLOWEST: f32 = 3.0;
const FIRST_MODIFIER: u32 = 224;
const PATIENCE: Duration = Duration::from_secs(10);

struct Serving {
    child: Child,
    asks: ChildStdin,
    answers: Receiver<String>,
}

pub(super) struct AxeHand {
    axe: Program,
    udid: String,
    device: IosDevice,
    turns: Turns,
    serving: Option<Serving>,
    pressed: Option<(Place, Instant)>,
    patience: Duration,
}

impl AxeHand {
    pub(super) fn over(axe: Program, udid: &str, device: IosDevice, turns: Turns) -> Self {
        Self {
            axe,
            udid: udid.to_owned(),
            device,
            turns,
            serving: None,
            pressed: None,
            patience: PATIENCE,
        }
    }

    pub(super) fn panel(&mut self) -> Result<Panel, DeviceError> {
        let mut answer = self.ask("displays")?;
        let panel = panel_in(&mut answer)?;
        self.turns.set(turn_at(panel.rotation));
        Ok(panel)
    }

    pub(super) fn carry(&mut self, act: Act) -> Result<(), DeviceError> {
        match act {
            Act::Touch(touch) => self.touch(touch),
            Act::Text(text) => self.device.type_text(&text, None),
            Act::Press(press) => match pressed(press) {
                Some(asked) => self.ask(&combined(&asked)).map(drop),
                None => Ok(()),
            },
            Act::Button(Button::Home) => self.ask("button home").map(drop),
            Act::Button(Button::Lock) => self.ask("button lock").map(drop),
            Act::Turn(side) => {
                let way = match side {
                    Side::Left => "rotate left",
                    Side::Right => "rotate right",
                };
                self.ask(way)?;
                self.panel().map(drop)
            }
            Act::Button(_) | Act::Hover(_) | Act::Wheel(_) => Ok(()),
        }
    }

    fn touch(&mut self, touch: Touch) -> Result<(), DeviceError> {
        match touch.phase {
            Phase::Down => {
                self.pressed = Some((touch.first, Instant::now()));
                Ok(())
            }
            Phase::Move => Ok(()),
            Phase::Cancel => {
                self.pressed = None;
                Ok(())
            }
            Phase::Up => {
                let Some((from, since)) = self.pressed.take() else {
                    return Ok(());
                };
                let size = self.panel()?.size;
                let line = stroke(from, touch.first, since.elapsed().as_secs_f32(), size);
                self.ask(&line).map(drop)
            }
        }
    }

    fn ask(&mut self, line: &str) -> Result<Value, DeviceError> {
        let answer = self.asked(line);
        if matches!(&answer, Err(DeviceError::Io(_))) {
            self.leave();
        }
        answer
    }

    fn asked(&mut self, line: &str) -> Result<Value, DeviceError> {
        let mut serving = match self.serving.take() {
            Some(serving) => serving,
            None => self.serve()?,
        };
        writeln!(serving.asks, "{line}")?;
        let said = serving.answer(self.patience);
        self.serving = Some(serving);
        let answer: Value = serde_json::from_str(&said?)
            .map_err(|error| DeviceError::Parse(format!("axe answered {error}")))?;
        if answer["didError"] == true {
            return Err(DeviceError::Failed {
                program: format!("axe {line}"),
                detail: answer["error"]["message"]
                    .as_str()
                    .unwrap_or("no reason given")
                    .to_owned(),
            });
        }
        Ok(answer)
    }

    fn serve(&self) -> Result<Serving, DeviceError> {
        let mut child = self
            .axe
            .command(&["serve", "--udid", &self.udid])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let (Some(asks), Some(answers)) = (child.stdin.take(), child.stdout.take()) else {
            return Err(DeviceError::Parse("axe has no pipes".to_owned()));
        };
        let mut serving = Serving {
            child,
            asks,
            answers: lines_of(answers),
        };
        serving.answer(self.patience)?;
        Ok(serving)
    }

    fn leave(&mut self) {
        if let Some(mut serving) = self.serving.take() {
            let _ = serving.child.kill();
            let _ = serving.child.wait();
        }
    }
}

impl Drop for AxeHand {
    fn drop(&mut self) {
        self.leave();
    }
}

impl Serving {
    fn answer(&mut self, patience: Duration) -> Result<String, DeviceError> {
        let silence = match self.answers.recv_timeout(patience) {
            Ok(line) => return Ok(line),
            Err(RecvTimeoutError::Timeout) => ErrorKind::TimedOut,
            Err(RecvTimeoutError::Disconnected) => ErrorKind::BrokenPipe,
        };
        let _ = self.child.kill();
        let _ = self.child.wait();
        Err(DeviceError::Io(silence.into()))
    }
}

fn lines_of(answers: ChildStdout) -> Receiver<String> {
    let (said, heard) = channel();
    thread::spawn(move || {
        for line in BufReader::new(answers).lines().map_while(Result::ok) {
            if said.send(line).is_err() {
                return;
            }
        }
    });
    heard
}

pub(super) fn turn_at(rotation: u32) -> Turn {
    match rotation {
        90 => Turn::Quarter,
        180 => Turn::Half,
        270 => Turn::ThreeQuarters,
        _ => Turn::Upright,
    }
}

fn stroke(from: Place, to: Place, seconds: f32, size: (i32, i32)) -> String {
    let (x, y) = from.on(size);
    let seconds = seconds.clamp(QUICKEST, SLOWEST);
    if (to.x - from.x).abs() < STILL && (to.y - from.y).abs() < STILL {
        return if seconds > 0.4 {
            format!("tap -x {x} -y {y} --hold {seconds:.2}")
        } else {
            format!("tap -x {x} -y {y}")
        };
    }
    let (to_x, to_y) = to.on(size);
    format!(
        "swipe --start-x {x} --start-y {y} --end-x {to_x} --end-y {to_y} --duration {seconds:.2}"
    )
}

fn combined(asked: &[Asked]) -> String {
    let down = asked.iter().filter_map(|one| match one {
        Asked::Key { usage, down: true } => Some(*usage),
        _ => None,
    });
    let (held, keys): (Vec<u32>, Vec<u32>) = down.partition(|usage| *usage >= FIRST_MODIFIER);
    let key = keys.first().copied().unwrap_or_default();
    if held.is_empty() {
        return format!("key {key}");
    }
    let held: Vec<String> = held.iter().map(u32::to_string).collect();
    format!("key-combo --modifiers {} --key {key}", held.join(","))
}

#[cfg(test)]
mod tests {
    use super::super::typing::PASTE;
    use super::*;
    use crate::ios::Simctl;
    use crate::live::{Key, Press};

    #[test]
    fn a_finished_touch_becomes_one_line_for_axe() {
        let size = (402, 874);
        let from = Place::new(0.5, 0.75);
        assert_eq!(stroke(from, from, 0.01, size), "tap -x 201 -y 656");
        assert_eq!(
            stroke(from, from, 0.8, size),
            "tap -x 201 -y 656 --hold 0.80"
        );
        assert_eq!(
            stroke(from, Place::new(0.5, 0.25), 0.3, size),
            "swipe --start-x 201 --start-y 656 --end-x 201 --end-y 219 --duration 0.30"
        );
    }

    #[test]
    fn an_axe_that_never_answers_lets_go_of_the_hand() {
        const SILENT: &str = "echo ready; read line; exec sleep 30";
        let nothing = Program::at("/usr/bin/false");
        let device = IosDevice::over(Simctl::with(nothing, None), "udid".to_owned());
        let axe = Program::at("/bin/sh").with(&["-c", SILENT]);
        let mut hand = AxeHand::over(axe, "udid", device, Turns::default());
        hand.patience = Duration::from_millis(200);
        let begun = Instant::now();

        let answer = hand.carry(Act::Button(Button::Home));

        assert!(begun.elapsed() < Duration::from_secs(5));
        assert!(
            matches!(&answer, Err(DeviceError::Io(error)) if error.kind() == ErrorKind::TimedOut)
        );
        assert!(hand.serving.is_none(), "the silent axe is kept");
    }

    #[test]
    fn a_key_press_becomes_a_key_or_a_combination() {
        let plain = pressed(Press::plain(Key::Enter)).unwrap_or_default();
        assert_eq!(combined(&plain), "key 40");
        let paste = pressed(PASTE).unwrap_or_default();
        assert_eq!(combined(&paste), "key-combo --modifiers 227 --key 25");
    }
}
