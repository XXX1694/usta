use std::io;
use std::sync::Arc;

use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt as _, BufReader};
use tokio::net::UnixStream;
use tokio::time::timeout;

use super::{Host, LAST_WORDS};
use crate::frame::{Frame, LONGEST_FROM_A_WINDOW};
use crate::greeting::is_met;
use crate::outbox::{Next, Outbox};
use crate::wire::{Hello, Refusal, ToHost, ToWindow};

pub(super) fn refusal(why: impl ToString) -> ToWindow {
    ToWindow::Refused(Refusal {
        terminal: None,
        event: None,
        why: why.to_string(),
    })
}

async fn turns_away(mut stream: UnixStream, why: impl ToString) {
    let said = refusal(why)
        .frame()
        .ok()
        .and_then(|frame| frame.bytes().ok());
    if let Some(said) = said {
        let _ = timeout(LAST_WORDS, stream.write_all(&said)).await;
    }
}

pub(super) async fn lets_in(host: Arc<Host>, mut stream: UnixStream) {
    let hello = match is_met(&mut stream, host.seats.sessions()).await {
        Ok(hello) => hello,
        Err(refused) => {
            tracing::warn!(%refused, "who knocked at the host is not let in");
            return turns_away(stream, refused).await;
        }
    };
    host.windows.send_modify(|count| *count += 1);
    serve(&host, hello, stream).await;
    host.windows.send_modify(|count| *count -= 1);
}

async fn hears(host: &Host, who: &Hello, reads: impl AsyncRead + Unpin, outbox: &Arc<Outbox>) {
    let mut reads = BufReader::new(reads);
    loop {
        let frame = match Frame::read_up_to(&mut reads, LONGEST_FROM_A_WINDOW).await {
            Ok(Some(frame)) => frame,
            Ok(None) => return,
            Err(error) => {
                tracing::warn!(%error, "a window stopped in the middle of a word");
                return;
            }
        };
        match ToHost::read(&frame) {
            Ok(Some(said)) => host.does(said, who, outbox),
            Ok(None) => {}
            Err(error) => outbox.say(refusal(error)),
        }
    }
}

pub(super) async fn says(
    host: &Host,
    mut writes: impl AsyncWrite + Unpin,
    outbox: &Arc<Outbox>,
) -> io::Result<()> {
    loop {
        let said = match outbox.comes().await {
            Next::Say(said) => said,
            Next::ShowAnew(terminal) => {
                match host.seats.seat(terminal) {
                    Some(seat) => seat.shows(outbox),
                    None => outbox.forgets(terminal),
                }
                continue;
            }
            Next::Nothing => return writes.shutdown().await,
        };
        let frame = said.frame().map_err(io::Error::other)?;
        writes.write_all(&frame.bytes()?).await?;
    }
}

pub(super) async fn leaves(host: &Host, outbox: &Outbox) {
    let mut everyone = host.everyone.subscribe();
    let told = everyone.wait_for(Option::is_some).await;
    if let Some((why, stopped)) = told.ok().and_then(|told| *told) {
        outbox.say(ToWindow::Leaving(why, stopped));
    }
    outbox.closes();
    std::future::pending::<()>().await;
}

async fn serve(host: &Host, who: Hello, stream: UnixStream) {
    let outbox = Arc::<Outbox>::default();
    let (reads, writes) = stream.into_split();
    let falls = async {
        if let Some(fell) = &host.fell {
            fell.is_told_to(&outbox).await;
        }
        std::future::pending::<()>().await;
    };
    let mut count = host.guests.as_ref().map(|guests| guests.count());
    let guests = async {
        if let Some(count) = &mut count {
            while count.changed().await.is_ok() {
                outbox.say(ToWindow::Guests(*count.borrow_and_update()));
            }
        }
        std::future::pending::<()>().await;
    };
    let ledger = host.clerk.ledger();
    host.known
        .welcomes(who.window, &outbox, ledger, |heard, refused, ledger| {
            host.welcome(heard, refused, ledger)
        });
    tokio::select! {
        () = hears(host, &who, reads, &outbox) => {}
        _ = says(host, writes, &outbox) => {}
        () = leaves(host, &outbox) => {}
        () = falls => {}
        () = guests => {}
        () = outbox.lets_go() => {}
    }
    host.known.goes(who.window, &outbox);
    host.tools.are_taken_back_by(&outbox);
    host.seats.is_left_by(&outbox);
}
