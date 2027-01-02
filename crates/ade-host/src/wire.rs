mod said;

use ade_bridge::Falls;
use ade_core::{DraftRefused, QueueAsk, StoreAsk, TerminalId};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use uuid::Uuid;

use crate::frame::Frame;
use crate::lamp::Roll;

pub use said::{
    Challenge, End, Hello, Leaves, LedgerIs, NamesAsked, NotWritten, Outfit, Protocol, Refusal,
    Seen, Shades, Shown, Size, Spawn, ToolAsk, ToolAsked, Welcome, When,
};

pub const PROTOCOL: Protocol = Protocol { major: 1, minor: 0 };
const NAME: usize = 16;

#[derive(Debug, thiserror::Error)]
pub enum WireError {
    #[error("a frame of kind {0} is too short")]
    Short(u8),
    #[error("a frame cannot be read: {0}")]
    Broken(#[from] serde_json::Error),
}

#[derive(Clone, Debug, PartialEq)]
pub enum ToHost {
    Hello(Hello),
    Spawn(Spawn),
    Attach(TerminalId),
    Detach(TerminalId),
    Input(TerminalId, Vec<u8>),
    Resize(TerminalId, Size),
    Palette(Shades),
    Publish(u64, Vec<u8>),
    Stop(When),
    End(TerminalId),
    Write(u64, StoreAsk),
    Reopen,
    LendTools,
    TellTheLiving,
    ToolAnswer(u64, Value),
    Queue(QueueAsk),
    Outfit(Outfit),
}

#[derive(Clone, Debug, PartialEq)]
pub enum ToWindow {
    Challenge(Challenge),
    Welcome(Welcome),
    Snapshot(Shown, Vec<u8>),
    Output(TerminalId, u64, Vec<u8>),
    Exited(TerminalId, End),
    Event(Vec<u8>),
    Lagged(u64),
    Heard(u64),
    Leaving(Leaves, usize),
    Refused(Refusal),
    NotTyped(TerminalId, u64),
    Written(u64, Option<NotWritten>),
    Ledger(LedgerIs),
    ToolAsk(ToolAsk),
    Queued(Uuid, Option<DraftRefused>),
    Falls(Falls),
    Guests(usize),
    Roll(Roll),
}

mod kind {
    pub(super) const HELLO: u8 = 1;
    pub(super) const SPAWN: u8 = 2;
    pub(super) const ATTACH: u8 = 3;
    pub(super) const DETACH: u8 = 4;
    pub(super) const INPUT: u8 = 5;
    pub(super) const RESIZE: u8 = 6;
    pub(super) const PALETTE: u8 = 7;
    pub(super) const PUBLISH: u8 = 8;
    pub(super) const WRITE: u8 = 9;
    pub(super) const STOP: u8 = 10;
    pub(super) const END: u8 = 12;
    pub(super) const TOOL_ANSWER: u8 = 11;
    pub(super) const REOPEN: u8 = 13;
    pub(super) const LEND_TOOLS: u8 = 14;
    pub(super) const TELL_THE_LIVING: u8 = 15;
    pub(super) const QUEUE: u8 = 16;
    pub(super) const OUTFIT: u8 = 17;
    pub(super) const CHALLENGE: u8 = 64;
    pub(super) const WELCOME: u8 = 65;
    pub(super) const SNAPSHOT: u8 = 66;
    pub(super) const OUTPUT: u8 = 67;
    pub(super) const EXITED: u8 = 68;
    pub(super) const EVENT: u8 = 69;
    pub(super) const TOOL_ASK: u8 = 70;
    pub(super) const LEAVING: u8 = 71;
    pub(super) const REFUSED: u8 = 72;
    pub(super) const LAGGED: u8 = 73;
    pub(super) const HEARD: u8 = 74;
    pub(super) const NOT_TYPED: u8 = 75;
    pub(super) const WRITTEN: u8 = 76;
    pub(super) const LEDGER: u8 = 77;
    pub(super) const QUEUED: u8 = 79;
    pub(super) const FALLS: u8 = 78;
    pub(super) const GUESTS: u8 = 80;
    pub(super) const ROLL: u8 = 81;
}

fn json(kind: u8, said: &impl Serialize) -> Result<Frame, WireError> {
    Ok(Frame {
        kind,
        body: serde_json::to_vec(said)?,
    })
}

fn json_numbered(kind: u8, number: u64, said: &impl Serialize) -> Result<Frame, WireError> {
    let said = serde_json::to_vec(said)?;
    Ok(Frame::new(kind, &[&number.to_be_bytes(), &said]))
}

fn told<T: DeserializeOwned>(body: &[u8]) -> Result<T, WireError> {
    Ok(serde_json::from_slice(body)?)
}

fn name(terminal: TerminalId) -> [u8; NAME] {
    terminal.as_u128().to_be_bytes()
}

fn named(frame: &Frame) -> Result<(TerminalId, &[u8]), WireError> {
    let (name, rest) = frame
        .body
        .split_first_chunk::<NAME>()
        .ok_or(WireError::Short(frame.kind))?;
    Ok((TerminalId::from_u128(u128::from_be_bytes(*name)), rest))
}

fn numbered(frame: &Frame) -> Result<(u64, &[u8]), WireError> {
    let (number, rest) = frame
        .body
        .split_first_chunk()
        .ok_or(WireError::Short(frame.kind))?;
    Ok((u64::from_be_bytes(*number), rest))
}

impl ToHost {
    pub(crate) fn is_understood_for_ever(&self) -> bool {
        matches!(
            self,
            ToHost::Attach(_)
                | ToHost::Detach(_)
                | ToHost::Input(..)
                | ToHost::Resize(..)
                | ToHost::Stop(_)
        )
    }

    pub fn frame(&self) -> Result<Frame, WireError> {
        match self {
            ToHost::Hello(hello) => json(kind::HELLO, hello),
            ToHost::Spawn(spawn) => json(kind::SPAWN, spawn),
            ToHost::Attach(terminal) => Ok(Frame::new(kind::ATTACH, &[&name(*terminal)])),
            ToHost::Detach(terminal) => Ok(Frame::new(kind::DETACH, &[&name(*terminal)])),
            ToHost::Input(terminal, bytes) => {
                Ok(Frame::new(kind::INPUT, &[&name(*terminal), bytes]))
            }
            ToHost::Resize(terminal, size) => {
                let size = serde_json::to_vec(size)?;
                Ok(Frame::new(kind::RESIZE, &[&name(*terminal), &size]))
            }
            ToHost::Palette(shades) => json(kind::PALETTE, shades),
            ToHost::Publish(number, event) => {
                Ok(Frame::new(kind::PUBLISH, &[&number.to_be_bytes(), event]))
            }
            ToHost::Write(number, ask) => json_numbered(kind::WRITE, *number, ask),
            ToHost::Stop(when) => json(kind::STOP, when),
            ToHost::Reopen => Ok(Frame::new(kind::REOPEN, &[])),
            ToHost::LendTools => Ok(Frame::new(kind::LEND_TOOLS, &[])),
            ToHost::TellTheLiving => Ok(Frame::new(kind::TELL_THE_LIVING, &[])),
            ToHost::ToolAnswer(call, answer) => json_numbered(kind::TOOL_ANSWER, *call, answer),
            ToHost::End(terminal) => Ok(Frame::new(kind::END, &[&name(*terminal)])),
            ToHost::Queue(ask) => json(kind::QUEUE, ask),
            ToHost::Outfit(outfit) => json(kind::OUTFIT, outfit),
        }
    }

    pub fn read(frame: &Frame) -> Result<Option<Self>, WireError> {
        Ok(Some(match frame.kind {
            kind::HELLO => ToHost::Hello(told(&frame.body)?),
            kind::SPAWN => ToHost::Spawn(told(&frame.body)?),
            kind::ATTACH => ToHost::Attach(named(frame)?.0),
            kind::DETACH => ToHost::Detach(named(frame)?.0),
            kind::INPUT => {
                let (terminal, bytes) = named(frame)?;
                ToHost::Input(terminal, bytes.to_vec())
            }
            kind::RESIZE => {
                let (terminal, size) = named(frame)?;
                ToHost::Resize(terminal, told(size)?)
            }
            kind::PALETTE => ToHost::Palette(told(&frame.body)?),
            kind::PUBLISH => {
                let (number, event) = numbered(frame)?;
                ToHost::Publish(number, event.to_vec())
            }
            kind::WRITE => {
                let (number, ask) = numbered(frame)?;
                ToHost::Write(number, told(ask)?)
            }
            kind::STOP => ToHost::Stop(told(&frame.body)?),
            kind::REOPEN => ToHost::Reopen,
            kind::LEND_TOOLS => ToHost::LendTools,
            kind::TELL_THE_LIVING => ToHost::TellTheLiving,
            kind::TOOL_ANSWER => {
                let (call, answer) = numbered(frame)?;
                ToHost::ToolAnswer(call, told(answer)?)
            }
            kind::END => ToHost::End(named(frame)?.0),
            kind::QUEUE => ToHost::Queue(told(&frame.body)?),
            kind::OUTFIT => ToHost::Outfit(told(&frame.body)?),
            _ => return Ok(None),
        }))
    }
}

impl ToWindow {
    pub fn frame(&self) -> Result<Frame, WireError> {
        match self {
            ToWindow::Challenge(challenge) => json(kind::CHALLENGE, challenge),
            ToWindow::Welcome(welcome) => json(kind::WELCOME, welcome),
            ToWindow::Snapshot(shown, ansi) => {
                let mut head = serde_json::to_vec(shown)?;
                head.push(b'\n');
                Ok(Frame::new(kind::SNAPSHOT, &[&head, ansi]))
            }
            ToWindow::Output(terminal, seq, bytes) => {
                let head = [&name(*terminal)[..], &seq.to_be_bytes()].concat();
                Ok(Frame::new(kind::OUTPUT, &[&head, bytes]))
            }
            ToWindow::Exited(terminal, end) => {
                let end = serde_json::to_vec(end)?;
                Ok(Frame::new(kind::EXITED, &[&name(*terminal), &end]))
            }
            ToWindow::Event(event) => Ok(Frame::new(kind::EVENT, &[event])),
            ToWindow::Lagged(count) => Ok(Frame::new(kind::LAGGED, &[&count.to_be_bytes()])),
            ToWindow::Heard(number) => Ok(Frame::new(kind::HEARD, &[&number.to_be_bytes()])),
            ToWindow::Leaving(why, stopped) => json(kind::LEAVING, &(why, stopped)),
            ToWindow::Refused(refusal) => json(kind::REFUSED, refusal),
            ToWindow::NotTyped(terminal, count) => {
                let count = count.to_be_bytes();
                Ok(Frame::new(kind::NOT_TYPED, &[&name(*terminal), &count]))
            }
            ToWindow::Written(number, error) => json_numbered(kind::WRITTEN, *number, error),
            ToWindow::Ledger(ledger) => json(kind::LEDGER, ledger),
            ToWindow::ToolAsk(ask) => json(kind::TOOL_ASK, ask),
            ToWindow::Queued(request, refused) => json(kind::QUEUED, &(request, refused)),
            ToWindow::Falls(falls) => json(kind::FALLS, falls),
            ToWindow::Guests(count) => json(kind::GUESTS, count),
            ToWindow::Roll(roll) => json(kind::ROLL, roll),
        }
    }

    pub fn read(frame: &Frame) -> Result<Option<Self>, WireError> {
        let short = || WireError::Short(frame.kind);
        Ok(Some(match frame.kind {
            kind::CHALLENGE => ToWindow::Challenge(told(&frame.body)?),
            kind::WELCOME => ToWindow::Welcome(told(&frame.body)?),
            kind::SNAPSHOT => {
                let end = frame.body.iter().position(|byte| *byte == b'\n');
                let (head, ansi) = frame.body.split_at(end.ok_or_else(short)?);
                ToWindow::Snapshot(told(head)?, ansi[1..].to_vec())
            }
            kind::OUTPUT => {
                let (terminal, rest) = named(frame)?;
                let (seq, bytes) = rest.split_first_chunk().ok_or_else(short)?;
                ToWindow::Output(terminal, u64::from_be_bytes(*seq), bytes.to_vec())
            }
            kind::EXITED => {
                let (terminal, end) = named(frame)?;
                ToWindow::Exited(terminal, told(end)?)
            }
            kind::EVENT => ToWindow::Event(frame.body.clone()),
            kind::LAGGED => ToWindow::Lagged(numbered(frame)?.0),
            kind::HEARD => ToWindow::Heard(numbered(frame)?.0),
            kind::LEAVING => {
                let (why, stopped) = told(&frame.body)?;
                ToWindow::Leaving(why, stopped)
            }
            kind::REFUSED => ToWindow::Refused(told(&frame.body)?),
            kind::NOT_TYPED => {
                let (terminal, count) = named(frame)?;
                let count = count.split_first_chunk().ok_or_else(short)?.0;
                ToWindow::NotTyped(terminal, u64::from_be_bytes(*count))
            }
            kind::WRITTEN => {
                let (number, error) = numbered(frame)?;
                ToWindow::Written(number, told(error)?)
            }
            kind::LEDGER => ToWindow::Ledger(told(&frame.body)?),
            kind::TOOL_ASK => ToWindow::ToolAsk(told(&frame.body)?),
            kind::QUEUED => {
                let (request, refused) = told(&frame.body)?;
                ToWindow::Queued(request, refused)
            }
            kind::FALLS => ToWindow::Falls(told(&frame.body)?),
            kind::GUESTS => ToWindow::Guests(told(&frame.body)?),
            kind::ROLL => ToWindow::Roll(told(&frame.body)?),
            _ => return Ok(None),
        }))
    }
}
