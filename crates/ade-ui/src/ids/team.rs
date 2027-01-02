use ade_core::EventId;
use gpui_kit::ElementId;

use super::scoped;
use crate::team::Place;

pub const SESSION_TEAM: &str = "session-team";
pub const TEAM: &str = "team";
pub const TEAM_KEYS: &str = "team-keys";
pub const TEAM_ROWS: &str = "team-rows";
pub const TEAM_FIGURES: &str = "team-figures";
pub const TEAM_FEED: &str = "team-feed";
pub const TEAM_LAST: &str = "team-last";
pub const TEAM_FILTER: &str = "team-filter";
pub const TEAM_PLATE: &str = "team-plate";
pub const TEAM_COUNT: &str = "team-count";
pub(crate) const TEAM_HEADLINE: &str = "team-headline";
pub const TEAM_REST: &str = "team-rest";
pub const TEAM_BESIDE_THE_FIGURE: &str = "team-beside-the-figure";
pub const TEAM_FILM_TRACK: &str = "team-film-track";
pub(crate) const TEAM_SCORE: &str = "team-score";
pub const TEAM_WHOLE: &str = "team-whole";
pub const TEAM_BACK_TO_THE_CHAT: &str = "team-back-to-the-chat";
pub(crate) const TEAM_HAND: &str = "team-hand";
pub(crate) const TEAM_GLANCE: &str = "team-glance";
pub const TEAM_MOMENT: &str = "team-moment";
pub const TEAM_PAGE: &str = "team-page";
pub const TEAM_BACK: &str = "team-back";
pub const TEAM_IN_CHAT: &str = "team-in-chat";
pub const TEAM_KIND: &str = "team-kind";
pub const TEAM_CHANGES: &str = "team-changes";
pub const TEAM_WHY: &str = "team-why";
pub const TEAM_NEXT: &str = "team-next";
pub const TEAM_AGAIN: &str = "team-again";
pub const TEAM_TASK: &str = "team-task";
pub const TEAM_FOUND: &str = "team-found";

fn of(key: Option<EventId>) -> String {
    key.map_or_else(|| "main".to_owned(), |key| key.to_string())
}

pub fn team_member(key: Option<EventId>) -> ElementId {
    scoped("team-member", of(key))
}

pub fn team_role(key: Option<EventId>) -> ElementId {
    scoped("team-role", of(key))
}

pub(crate) fn team_fold(fold: Place) -> ElementId {
    scoped("team-fold", format!("{fold:?}"))
}

pub fn team_spent(key: Option<EventId>) -> ElementId {
    scoped("team-spent", of(key))
}

pub fn team_runs(key: Option<EventId>) -> ElementId {
    scoped("team-runs", of(key))
}

pub(crate) fn team_told(key: Option<EventId>, part: &str) -> ElementId {
    scoped("team-told", format!("{}-{part}", of(key)))
}

pub fn team_clock(key: Option<EventId>) -> ElementId {
    scoped("team-clock", of(key))
}

pub fn team_asks(key: Option<EventId>) -> ElementId {
    scoped("team-asks", of(key))
}

pub fn team_state(key: Option<EventId>) -> ElementId {
    scoped("team-state", of(key))
}

pub fn team_word(word: EventId, place: usize) -> ElementId {
    scoped("team-word", format!("{word}-{place}"))
}

pub fn team_file(path: &str) -> ElementId {
    scoped("team-file", path.to_owned())
}

pub fn team_ask(card: EventId, part: &str) -> ElementId {
    scoped("team-ask", format!("{card}-{part}"))
}
