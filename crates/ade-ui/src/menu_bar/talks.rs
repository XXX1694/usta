use std::io;
use std::sync::Arc;

use ade_core::{BusEvent, SessionId, wire};
use ade_host::wire::{ToHost, ToWindow};
use ade_host::{Frame, Roll};
use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt as _};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

use super::says::Press;

pub trait Bar {
    fn shows(&mut self, roll: Roll);
    fn opens(&mut self, session: Option<SessionId>);
}

async fn reads(mut from: impl AsyncRead + Unpin, tells: UnboundedSender<Roll>) {
    while let Ok(Some(frame)) = Frame::read(&mut from).await {
        match ToWindow::read(&frame) {
            Ok(Some(ToWindow::Roll(roll))) => {
                if tells.send(roll).is_err() {
                    return;
                }
            }
            Ok(Some(ToWindow::Leaving(..))) | Err(_) => return,
            Ok(_) => {}
        }
    }
}

async fn answers(to: &mut (impl AsyncWrite + Unpin), number: u64, press: Press) -> io::Result<()> {
    let Press::Replies(reply) = press else {
        return Ok(());
    };
    let written = wire::write(&BusEvent::Reply(Arc::new(reply))).map_err(io::Error::other)?;
    let said = ToHost::Publish(number, written);
    let frame = said.frame().map_err(io::Error::other)?;
    to.write_all(&frame.bytes()?).await?;
    to.flush().await
}

pub async fn talks(
    from: impl AsyncRead + Unpin + Send + 'static,
    mut to: impl AsyncWrite + Unpin,
    mut presses: UnboundedReceiver<Press>,
    bar: &mut impl Bar,
) -> io::Result<()> {
    let (tells, mut rolls) = unbounded_channel();
    let reading = tokio::spawn(reads(from, tells));
    let mut number = 0;
    let ended = loop {
        tokio::select! {
            roll = rolls.recv() => match roll {
                Some(roll) => bar.shows(roll),
                None => break Ok(()),
            },
            press = presses.recv() => match press {
                Some(Press::Opens(session)) => bar.opens(session),
                Some(press) => {
                    number += 1;
                    if let Err(error) = answers(&mut to, number, press).await {
                        break Err(error);
                    }
                }
                None => break Ok(()),
            },
        }
    };
    reading.abort();
    ended
}
