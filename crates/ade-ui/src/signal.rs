use ade_core::{
    AgentKind, AgentStatus, Fact, GateStatus, TaskSession, TimelineItem, TracePayload, time,
};
use ade_words::{self as say, Told as Asked, Tongue};
use chrono::{DateTime, Utc};
use gpui_kit::assets::IconName;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, AnyView, App, Div, Hsla, SharedString, TestSupportExt, Window, div};

use crate::cockpit::CockpitState;
use crate::fill;
use crate::format::tokens;
use crate::ids;
use crate::marks::SHELL_ICON;
use crate::session::first_words;
use crate::status::status_label;
use crate::tokens::{Type, size, space, width};
use crate::trouble;
use crate::widgets::{dot, glyph, inline_icon};

const NEEDS_YOU: &str = "Needs you";
const CHECKS_FAILED: &str = "Checks failed";
const STOPPED: &str = "Failed";
const READY: &str = "Ready for review";
const WISHES: [(&str, &str); 6] = [
    ("Edit", "Wants to edit"),
    ("MultiEdit", "Wants to edit"),
    ("NotebookEdit", "Wants to edit"),
    ("Write", "Wants to write"),
    ("WebFetch", "Wants to open"),
    ("WebSearch", "Wants to search for"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flag {
    NeedsYou,
    ChecksFailed,
    Stopped,
    Ready,
}

impl Flag {
    pub fn of(session: &TaskSession) -> Option<Self> {
        if session.waits_for_time(time::now()) {
            return None;
        }
        match session.agent_status {
            AgentStatus::NeedsYou => Some(Flag::NeedsYou),
            AgentStatus::GateFailed => Some(Flag::ChecksFailed),
            AgentStatus::Failed => Some(Flag::Stopped),
            AgentStatus::Working => None,
            _ if session.gate_status == GateStatus::Failed => Some(Flag::ChecksFailed),
            AgentStatus::ReadyForReview => Some(Flag::Ready),
            AgentStatus::Idle | AgentStatus::Done => None,
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Flag::NeedsYou => NEEDS_YOU,
            Flag::ChecksFailed => CHECKS_FAILED,
            Flag::Stopped => STOPPED,
            Flag::Ready => READY,
        }
    }

    pub fn color(self, cx: &App) -> Hsla {
        match self {
            Flag::NeedsYou => fill::waiting(cx),
            Flag::ChecksFailed | Flag::Stopped => cx.theme().danger,
            Flag::Ready => cx.theme().foreground,
        }
    }
}

pub fn spoken(session: &TaskSession) -> SharedString {
    SharedString::from(format!("{}, {}", session.title, state_word(session)))
}

pub fn state_word(session: &TaskSession) -> &'static str {
    match Flag::of(session) {
        Some(flag) => flag.word(),
        None if session.waits_for_time(time::now()) => status_label(AgentStatus::Idle),
        None => status_label(session.agent_status),
    }
}

fn ring(color: Hsla) -> Div {
    div()
        .size(size::DOT)
        .flex_none()
        .rounded_full()
        .border_2()
        .border_color(color)
}

pub fn sign(session: &TaskSession, lit: bool, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let works = session.agent_status == AgentStatus::Working;
    match Flag::of(session) {
        Some(Flag::Ready) => inline_icon(IconName::Check)
            .text_color(theme.foreground)
            .into_any_element(),
        Some(flag) => dot(flag.color(cx)).into_any_element(),
        None if session.agent == AgentKind::Shell => {
            glyph(SHELL_ICON, size::ICON, lit || works, cx).into_any_element()
        }
        None if works => ring(theme.ring).into_any_element(),
        None if session.is_active() => dot(fill::off(cx)).into_any_element(),
        None => div().into_any_element(),
    }
}

pub fn ended(agent: AgentKind, cx: &App) -> AnyElement {
    let place = h_flex().flex_none().size(size::ICON).justify_center();
    match agent {
        AgentKind::Shell => place.child(glyph(SHELL_ICON, size::ICON, false, cx)),
        _ => place,
    }
    .into_any_element()
}

pub fn mark(session: &TaskSession, lit: bool, place: &'static str, cx: &App) -> AnyElement {
    h_flex()
        .id(ids::flag(place, session.id))
        .flex_none()
        .size(size::ICON)
        .justify_center()
        .child(sign(session, lit, cx))
        .test_support()
        .into_any_element()
}

fn wish(session: &TaskSession) -> Option<String> {
    let known = session.asking().and_then(|fact| match fact {
        Fact::Wants(wish) => Some(wish.wants()),
        Fact::Told(Asked::AllowTool { tool, what }) => {
            let (_, wish) = WISHES.iter().find(|(name, _)| *name == tool)?;
            Some(format!("{wish} {what}"))
        }
        _ => None,
    });
    known.or_else(|| session.attention_said())
}

fn came_out(session: &TaskSession, state: &CockpitState) -> Option<String> {
    let items = state.timeline(session.id)?.items().iter().rev();
    let last = items
        .take_while(|item| !matches!(item, TimelineItem::Prompt(_)))
        .find_map(|item| match item {
            TimelineItem::Text(event) => Some(event),
            _ => None,
        })?;
    let words = match &last.payload {
        TracePayload::Text { text } => first_words(text),
        _ => first_words(&last.said()),
    };
    Some(words).filter(|words| !words.is_empty())
}

fn does_now(session: &TaskSession, state: &CockpitState) -> Option<String> {
    if let Some(crew) = state.counted_crew(session) {
        return Some(crew);
    }
    let word = say::said_in(Tongue::English, || status_label(session.agent_status));
    let activity = session.activity.as_deref()?;
    let is_news = !activity.trim().is_empty() && !activity.eq_ignore_ascii_case(word);
    session.activity_said().filter(|_| is_news)
}

pub fn line(session: &TaskSession, state: &CockpitState, now: DateTime<Utc>) -> Option<String> {
    if let Some(told) = trouble::line(session, now) {
        return Some(told);
    }
    match (session.agent_status, Flag::of(session)) {
        (AgentStatus::NeedsYou, _) => Some(wish(session).unwrap_or_else(|| NEEDS_YOU.to_owned())),
        (_, Some(flag @ Flag::ChecksFailed)) => Some(flag.word().to_owned()),
        (AgentStatus::Working, _) => does_now(session, state),
        _ => came_out(session, state).or_else(|| does_now(session, state)),
    }
}

fn figures(session: &TaskSession) -> String {
    let steps = session.task_progress();
    let steps = (steps.total > 0).then(|| format!("{}/{}", steps.done, steps.total));
    let lines = [("+", session.diff.added), ("−", session.diff.removed)]
        .into_iter()
        .filter(|(_, count)| *count > 0)
        .map(|(sign, count)| format!("{sign}{}", tokens(u64::from(count))));
    steps.into_iter().chain(lines).collect::<Vec<_>>().join(" ")
}

#[derive(Clone)]
pub struct Told {
    pub title: SharedString,
    pub line: Option<SharedString>,
    pub place: Option<SharedString>,
    pub figures: Option<SharedString>,
}

impl Told {
    pub fn of(session: &TaskSession, state: &CockpitState, now: DateTime<Utc>) -> Self {
        let project = state.project_of(session);
        let figures = figures(session);
        Self {
            title: SharedString::from(session.title.clone()),
            line: line(session, state, now).map(SharedString::from),
            place: project.map(|project| SharedString::from(project.name.clone())),
            figures: (!figures.is_empty()).then(|| SharedString::from(figures)),
        }
    }

    pub fn card(self) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
        move |window, cx| {
            let told = self.clone();
            Tooltip::element(move |_, cx| told.drawn(cx)).build(window, cx)
        }
    }

    fn drawn(&self, cx: &App) -> Div {
        let beneath = h_flex()
            .gap(space::S3)
            .tabular()
            .text_color(cx.theme().muted_foreground)
            .children(self.place.clone())
            .children(self.figures.clone());
        v_flex()
            .max_w(width::POPOVER)
            .py(space::S1)
            .type_meta()
            .child(div().font_medium().child(self.title.clone()))
            .children(self.line.clone())
            .child(beneath)
    }
}

#[cfg(test)]
mod tests {
    use ade_core::{DiffStat, SessionTask, TaskState};

    use super::*;

    fn at(status: AgentStatus, checks: GateStatus) -> Option<Flag> {
        let mut session = TaskSession::new("Sticky header", "", "/work/atlas-web");
        session.agent_status = status;
        session.gate_status = checks;
        Flag::of(&session)
    }

    #[test]
    fn a_question_outranks_failed_checks_and_a_working_agent_keeps_its_mark() {
        assert_eq!(
            at(AgentStatus::NeedsYou, GateStatus::Failed),
            Some(Flag::NeedsYou)
        );
        assert_eq!(
            at(AgentStatus::GateFailed, GateStatus::Failed),
            Some(Flag::ChecksFailed)
        );
        assert_eq!(
            at(AgentStatus::Idle, GateStatus::Failed),
            Some(Flag::ChecksFailed)
        );
        assert_eq!(at(AgentStatus::Working, GateStatus::Failed), None);
        assert_eq!(
            at(AgentStatus::ReadyForReview, GateStatus::Passed),
            Some(Flag::Ready)
        );
        assert_eq!(at(AgentStatus::Idle, GateStatus::NotRun), None);
    }
    #[test]
    fn a_request_is_told_as_a_wish_in_plain_words() {
        let wish = |attention: &str| {
            let mut session = TaskSession::new("Sticky header", "", "/work/atlas");
            session.attention = Some(attention.to_owned());
            super::wish(&session).unwrap_or_default()
        };
        assert_eq!(wish("Allow Bash: npm test"), "Wants to run the tests");
        assert_eq!(
            wish("Allow Edit: lib/app.dart"),
            "Wants to edit lib/app.dart"
        );
        assert_eq!(
            wish("Allow Usta to tap Sign in"),
            "Allow Usta to tap Sign in"
        );
        assert_eq!(wish("Which port?"), "Which port?");
    }

    #[test]
    fn a_line_says_what_is_asked_or_done_and_never_repeats_the_state() {
        let state = CockpitState::default();
        let now = time::now();
        let told = |status, activity: Option<&str>, attention: Option<&str>| {
            let mut session = TaskSession::new("Sticky header", "Make it stick", "/work/atlas");
            session.agent_status = status;
            session.activity = activity.map(str::to_owned);
            session.attention = attention.map(str::to_owned);
            line(&session, &state, now)
        };
        let asked = told(
            AgentStatus::NeedsYou,
            Some("Waiting for an answer"),
            Some("Allow Bash: npm install"),
        );
        assert_eq!(
            asked.as_deref(),
            Some("Wants to install the project's packages")
        );
        assert_eq!(
            told(AgentStatus::NeedsYou, None, None).as_deref(),
            Some("Needs you")
        );
        assert_eq!(
            told(AgentStatus::Working, Some("Reading a.dart"), None).as_deref(),
            Some("Reading a.dart")
        );
        assert_eq!(told(AgentStatus::Working, Some("Working"), None), None);
        let ready = AgentStatus::ReadyForReview;
        assert_eq!(told(ready, Some("Ready for review"), None), None);
    }
    #[test]
    fn the_state_is_not_repeated_in_any_tongue() {
        let state = CockpitState::default();
        let mut session = TaskSession::new("Sticky header", "Make it stick", "/work/atlas");
        session.agent_status = AgentStatus::Working;
        session.does(Asked::Working);
        for tongue in Tongue::ALL {
            let _here = say::here(tongue);
            assert_eq!(line(&session, &state, time::now()), None);
        }
    }
    #[test]
    fn the_figures_count_steps_and_changed_lines() {
        let mut session = TaskSession::new("Biometric unlock", "", "/work/harbor_app");
        assert_eq!(figures(&session), "");
        let mut done = SessionTask::new("Add a port");
        done.state = TaskState::Done;
        session.tasks = vec![done, SessionTask::new("Cover it with tests")];
        assert_eq!(figures(&session), "1/2");
        session.diff = DiffStat {
            added: 1_240,
            removed: 4,
            files: 3,
        };
        assert_eq!(figures(&session), "1/2 +1.2k −4");
        session.diff.removed = 0;
        assert_eq!(figures(&session), "1/2 +1.2k");
    }
}
