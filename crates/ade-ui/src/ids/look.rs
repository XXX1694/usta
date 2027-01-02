use ade_core::{ProjectId, SessionId};
use gpui_kit::ElementId;

use super::scoped;

pub const SESSION_HEAD: &str = "session-head";
pub const CHAT_COLUMNS: &str = "chat-columns";
pub const CHAT_FRONT: &str = "chat-front";
pub const CHAT_BESIDE: &str = "chat-beside";
pub const CHAT_COVER: &str = "chat-cover";
pub const CHAT_BORDER: &str = "chat-border";
pub const CHAT_CLOSE: &str = "chat-close";
pub const CHAT_LANDING: &str = "chat-landing";
pub const SESSION_NAME: &str = "session-name";
pub const SESSION_PLACE: &str = "session-place";
pub const SESSION_REQUESTS: &str = "session-requests";
pub const SESSION_STATUS: &str = "session-status";
pub const PANEL_HEAD: &str = "panel-head";
pub const PANEL_PROJECT: &str = "panel-project";
pub const PANEL_APART: &str = "panel-apart";
pub const PANEL_STAYS: &str = "panel-stays";
pub const PANEL_OF: &str = "panel-of";
pub const PAGE_HEAD: &str = "page-head";
pub const SIDEBAR_FOOT: &str = "sidebar-foot";
pub const SIDEBAR_PROJECTS: &str = "sidebar-projects";
pub const HOME_WELCOME: &str = "home-welcome";

pub const WAITING_CARD: &str = "waiting-card";
pub const SESSION_PILL: &str = "session-pill";
pub const SESSION_SIGN: &str = "session-sign";

pub fn own_sign(place: &'static str, id: SessionId) -> ElementId {
    ElementId::from((scoped("own-sign", id.to_string()), place))
}

pub fn waits_on_home(id: SessionId) -> ElementId {
    scoped("home-waits", id.to_string())
}

pub const HOME_OVERVIEW: &str = "home-overview";
pub const HOME_BRANCHES: &str = "home-branches";
pub const HOME_BRANCHES_LEFT: &str = "home-branches-left";
pub const HOME_BRANCHES_LEAVE: &str = "home-branches-leave";
pub const HOME_CHECKS: &str = "home-checks";
pub const HOME_SPEND: &str = "home-spend";
pub const HOME_TOP: &str = "home-top";
pub const HOME_COMMAND: &str = "home-command";
pub const HOME_COMMAND_SEND: &str = "home-command-send";
pub const PALETTE_SCRIM: &str = "palette-scrim";
pub const PALETTE_TELL: &str = "palette-tell";
pub const PALETTE_VOICE: &str = "palette-voice";

pub fn home_lane(name: &'static str) -> ElementId {
    scoped("home-lane", name.to_owned())
}

pub fn branch_on_home(id: SessionId) -> ElementId {
    scoped("home-branch", id.to_string())
}

pub fn branch_state(id: SessionId) -> ElementId {
    scoped("home-branch-state", id.to_string())
}

pub fn state_on_home(id: SessionId) -> ElementId {
    scoped("home-state", id.to_string())
}

pub fn lit_on_home(id: SessionId) -> ElementId {
    scoped("home-lit", id.to_string())
}

pub fn flag(place: &'static str, id: SessionId) -> ElementId {
    ElementId::from((scoped("flag", id.to_string()), place))
}

pub fn sidebar_project(id: ProjectId) -> ElementId {
    scoped("sidebar-project", id.to_string())
}

pub fn sidebar_folded(id: ProjectId) -> ElementId {
    scoped("sidebar-folded", id.to_string())
}

pub fn session_words(place: &'static str, id: SessionId) -> ElementId {
    ElementId::from((scoped("session-words", id.to_string()), place))
}

pub fn home_answer(id: SessionId) -> ElementId {
    scoped("home-answer", id.to_string())
}

pub fn home_begin(id: ProjectId) -> ElementId {
    scoped("home-begin", id.to_string())
}

pub const HOME_HEADLINE: &str = "home-headline";
pub const HOME_NIGHT_ROOMS: &str = "home-night-rooms";
pub const HOME_AWAY_ROOMS: &str = "home-away-rooms";
pub const HOME_NIGHT_OPENED: &str = "home-night-opened";

pub const HOME_NIGHT_GLANCE: &str = "home-night-glance";

pub const HOME_NIGHT_HOURS: &str = "home-night-hours";

pub const HOME_NIGHT_MOMENT: &str = "home-night-moment";

pub const HOME_NIGHT: &str = "home-night";
pub const HOME_SENTENCE: &str = "home-sentence";
pub const HOME_ROOMS: &str = "home-rooms";
pub const HOME_STOOD: &str = "home-stood";
pub const HOME_ROWS: &str = "home-rows";
pub const HOME_GONE: &str = "home-gone";
pub const HOME_UNFOLDED: &str = "home-unfolded";
pub const HOME_NAMES: &str = "home-names";
pub const HOME_SHELF: &str = "home-shelf";
pub const HOME_QUIET: &str = "home-quiet";
pub const HOME_QUIET_LINE: &str = "home-quiet-line";
pub const HOME_ASK: &str = "home-ask";
pub const HOME_ASK_CHAT: &str = "home-ask-chat";
pub const HOME_ROOT: &str = "home-root";
pub const HOME_AWAY: &str = "home-away";
pub const HOME_AWAY_MORE: &str = "home-away-more";

pub const HOME_OPTIONS: &str = "home-options";

pub fn home_grant(id: SessionId, answer: &str) -> ElementId {
    scoped("home-grant", format!("{id}-{answer}"))
}

pub const SIGN_COMES: &str = "sign-comes";
pub const SIGN_SEEN: &str = "sign-seen";

pub fn said_now(place: &'static str, id: SessionId) -> ElementId {
    scoped("said-now", format!("{place}-{id}"))
}

pub fn steps_of(place: &'static str, id: SessionId) -> ElementId {
    scoped("steps-of", format!("{place}-{id}"))
}

pub fn lines_of(place: &'static str, id: SessionId) -> ElementId {
    scoped("lines-of", format!("{place}-{id}"))
}

pub fn road_of_steps(place: &'static str, id: SessionId) -> ElementId {
    scoped("road-of-steps", format!("{place}-{id}"))
}

pub fn home_seen(id: SessionId) -> ElementId {
    scoped("home-seen", id.to_string())
}

pub fn home_option(id: SessionId, index: usize) -> ElementId {
    ElementId::from((scoped("home-option", id.to_string()), index.to_string()))
}

pub fn session_figures(id: SessionId) -> ElementId {
    scoped("session-figures", id.to_string())
}
