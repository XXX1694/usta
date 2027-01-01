use std::time::Duration;

use ade_core::{EventBus, SessionId};
use tokio::sync::watch;
use tokio::time::{MissedTickBehavior, interval};

use super::roll::{Known, Roll};

const LOOKS_AT_AGENTS_EVERY: Duration = Duration::from_secs(2);

pub(crate) fn calls_the_roll(
    bus: &EventBus,
    has_lost_its_agent: impl Fn(SessionId) -> bool + Send + 'static,
) -> watch::Receiver<Roll> {
    let (tell, rolls) = watch::channel(Roll::default());
    let mut heard = bus.queue(Known::is_about);
    tokio::spawn(async move {
        let mut known = Known::default();
        let mut looks = interval(LOOKS_AT_AGENTS_EVERY);
        looks.set_missed_tick_behavior(MissedTickBehavior::Delay);
        loop {
            tokio::select! {
                event = heard.recv() => match event {
                    Some(event) => known.learns(&event),
                    None => break,
                },
                _ = looks.tick(), if !known.has_nobody() => {}
                () = tell.closed() => break,
            }
            let now = known.roll(&has_lost_its_agent);
            tell.send_if_modified(|before| {
                let is_news = *before != now;
                if is_news {
                    *before = now;
                }
                is_news
            });
        }
    });
    rolls
}
