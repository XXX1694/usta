use std::fmt;

use ade_core::{EventId, SessionId};
use ade_words as say;
use gpui_kit::{App, Application, ClipboardItem, Entity, Global, Window};
use tokio::sync::mpsc::{self, Receiver};

use crate::cockpit::Cockpit;
use crate::toasts::{self, Toast};
use crate::{offscreen, quit};

const SCHEME: &str = "usta://session/";
const QUESTION: &str = "question";
const PR: &str = "pr";
const LONGEST: usize = 128;
const WAITING_AT_ONCE: usize = 4;
const KEY: &str = "address";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Session,
    Question(EventId),
    Pr(u64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Address {
    pub session: SessionId,
    pub place: Place,
}

impl fmt::Display for Address {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{SCHEME}{}", self.session)?;
        match self.place {
            Place::Session => Ok(()),
            Place::Question(card) => write!(formatter, "/{QUESTION}/{card}"),
            Place::Pr(number) => write!(formatter, "/{PR}/{number}"),
        }
    }
}

impl Address {
    pub fn read(link: &str) -> Option<Self> {
        if link.len() > LONGEST {
            return None;
        }
        let parts: Vec<&str> = link.strip_prefix(SCHEME)?.split('/').collect();
        let (session, place) = match parts[..] {
            [session] => (session, Place::Session),
            [session, QUESTION, card] => (session, Place::Question(card.parse().ok()?)),
            [session, PR, number] => (session, Place::Pr(number.parse().ok()?)),
            _ => return None,
        };
        let read = Self {
            session: session.parse().ok()?,
            place,
        };
        (read.to_string() == link).then_some(read)
    }

    pub(crate) fn copy(self, window: &mut Window, cx: &mut App) {
        cx.write_to_clipboard(ClipboardItem::new_string(self.to_string()));
        tells(say::links::copied(), window, cx);
    }
}

pub(crate) fn tells(words: &'static str, window: &mut Window, cx: &mut App) {
    toasts::push(Toast::info(words).key(KEY), window, cx);
}

pub(crate) struct Called(Receiver<String>);

impl Global for Called {}

pub(crate) fn listens(application: &Application) -> Called {
    let (calls, called) = mpsc::channel(WAITING_AT_ONCE);
    application.on_open_urls(move |links| {
        if let Some(link) = links.into_iter().next() {
            let _ = calls.try_send(link);
        }
    });
    Called(called)
}

pub(crate) fn follows(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) {
    if !cx.has_global::<Called>() {
        return;
    }
    let Called(mut called) = cx.remove_global::<Called>();
    let cockpit = cockpit.downgrade();
    window
        .spawn(cx, async move |cx| {
            while let Some(link) = called.recv().await {
                let followed = cockpit.update_in(cx, |cockpit, window, cx| {
                    quit::unfolds(window);
                    offscreen::bring_forward(window, cx);
                    cockpit.follow_an_address(&link, window, cx);
                });
                if followed.is_err() {
                    return;
                }
            }
        })
        .detach();
}

#[cfg(test)]
mod tests {
    use super::*;

    const SESSION: &str = "01890a5d-ac96-774b-bcce-b302099a8057";
    const CARD: &str = "0e0a5d1b-3c55-8f2a-9d7e-5b1f0c2d3e4f";

    #[test]
    fn a_copied_address_leads_back_to_its_place() {
        let session = SessionId::new();
        let places = [
            Place::Session,
            Place::Question(EventId::new()),
            Place::Question(EventId::derived(session, "permission-1")),
            Place::Pr(1),
            Place::Pr(u64::MAX),
        ];
        for place in places {
            let address = Address { session, place };
            let link = address.to_string();
            assert!(link.len() <= LONGEST, "{link}");
            assert_eq!(Address::read(&link), Some(address), "{link}");
        }
    }

    #[test]
    fn the_shape_of_an_address_stays_what_was_given_away() {
        let whole = format!("usta://session/{SESSION}");
        let question = format!("{whole}/question/{CARD}");
        let pr = format!("{whole}/pr/42");
        for link in [whole, question, pr] {
            let read = Address::read(&link).map(|address| address.to_string());
            assert_eq!(read, Some(link));
        }
    }

    #[test]
    fn whatever_is_not_an_address_letter_by_letter_is_none() {
        let whole = format!("usta://session/{SESSION}");
        let strange = [
            String::new(),
            "usta://".to_owned(),
            "usta://session/".to_owned(),
            "usta://session/..".to_owned(),
            format!("USTA://session/{SESSION}"),
            format!("https://session/{SESSION}"),
            format!("file:///session/{SESSION}"),
            format!("usta://home/{SESSION}"),
            format!("usta://a@session/{SESSION}"),
            format!("usta://session/{}", SESSION.to_uppercase()),
            format!("usta://session/{{{SESSION}}}"),
            format!("usta://session/{}", SESSION.replace('-', "")),
            format!(" {whole}"),
            format!("{whole}\n"),
            format!("{whole}/"),
            format!("{whole}?allow=1"),
            format!("{whole}#allow"),
            format!("{whole}%2Fpr/42"),
            format!("{whole}/allow"),
            format!("{whole}/send/rm"),
            format!("{whole}/question"),
            format!("{whole}/question/1"),
            format!("{whole}/question/{CARD}/allow"),
            format!("{whole}/pr/"),
            format!("{whole}/pr/+42"),
            format!("{whole}/pr/042"),
            format!("{whole}/pr/-1"),
            format!("{whole}/pr/99999999999999999999"),
            format!("{whole}/pr/{}", "9".repeat(10_000)),
        ];
        for link in strange {
            assert_eq!(Address::read(&link), None, "{link:.80}");
        }
    }
}
