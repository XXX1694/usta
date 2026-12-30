mod around;
mod checked;
mod closing;
mod known;
mod line;
mod question;
mod told;
mod turn;

use std::rc::Rc;
use std::sync::Arc;

use ade_core::{AgentKind, SessionId, TaskSession};
use ade_words as say;
use chrono::{DateTime, Utc};
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, Hsla, SharedString, TestSupportExt, div};

pub use around::Around;
pub(crate) use checked::{came_of_the_turn, judged};
pub(crate) use known::Lines;
pub use line::{Line, Sign, line};
pub use told::{Told, changed};
pub use turn::{Files, Turn};
pub(crate) use turn::{Turns, asked_at_the_end, has_passed_since};

use closing::Flag;

use crate::berkut::small_sign;
use crate::cockpit::Cockpit;
use crate::fill;
use crate::ids;
use crate::marks::SHELL_ICON;
use crate::pulse::in_time;
use crate::session_sign::sign_of;
use crate::tokens::{motion, size};
use crate::variants::words::told_in_a_list;
use crate::widgets::{dot, glyph, inline_icon};

pub fn of(session: &TaskSession, cockpit: &Cockpit, now: DateTime<Utc>) -> Line {
    told_in_a_list(session, cockpit, now)
        .unwrap_or_else(|| line(session, &Around::of(session, cockpit), now))
}

pub fn known(session: &Arc<TaskSession>, cockpit: &Cockpit, now: DateTime<Utc>) -> Rc<Line> {
    cockpit
        .lines()
        .of(session, now, || of(session, cockpit, now))
}

fn in_the_middle(text: &str) -> String {
    let mut letters = text.chars();
    let first = letters.next().map(char::to_lowercase);
    first.into_iter().flatten().chain(letters).collect()
}

pub fn spoken(session: &TaskSession, line: &Line) -> SharedString {
    let state = match line.sign {
        sign if sign.needs_me() => Some(say::signal::spoken_needs_you()),
        sign if sign.works() => Some(say::signal::spoken_working()),
        Sign::Ended => Some(say::signal::spoken_ended()),
        _ => None,
    };
    let text = line.said().map(|text| match line.sign.works() {
        true => in_the_middle(&text),
        false => text,
    });
    let steps = line.steps;
    let steps = steps.map(|steps| say::signal::spoken_steps(steps.done, steps.total));
    let parts = [
        Some(session.shown_title().to_owned()),
        state.map(str::to_owned),
        text,
        steps,
    ];
    let parts: Vec<String> = parts.into_iter().flatten().collect();
    SharedString::from(parts.join(", "))
}

fn ring(color: Hsla) -> Div {
    div()
        .size(size::DOT)
        .flex_none()
        .rounded_full()
        .border_2()
        .border_color(color)
}

fn shell(lit: bool, cx: &App) -> AnyElement {
    glyph(SHELL_ICON, size::ICON.px(), lit, cx).into_any_element()
}

pub fn sign(agent: AgentKind, sign: Sign, lit: bool, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let icon = |name: IconName, ink: Hsla| inline_icon(name).text_color(ink).into_any_element();
    match sign {
        Sign::NeedsYou => dot(fill::waiting(cx)).into_any_element(),
        Sign::Failed => icon(IconName::X, theme.danger),
        _ if agent == AgentKind::Shell => shell(lit || sign.works(), cx),
        Sign::Works(toil) => small_sign(toil, theme.ring).into_any_element(),
        Sign::WaitsForAgents => ring(theme.ring).into_any_element(),
        Sign::Starts | Sign::Silent => ring(fill::idle(cx)).into_any_element(),
        Sign::GoesThere => dot(theme.muted_foreground).into_any_element(),
        Sign::Paused => icon(IconName::Pause, fill::idle(cx)),
        Sign::Ready => icon(IconName::Check, theme.foreground),
        Sign::Answered => icon(IconName::Check, fill::idle(cx)),
        Sign::NotStarted => dot(fill::off(cx)).into_any_element(),
        Sign::Stopped => icon(IconName::Minus, fill::idle(cx)),
        Sign::Ended => div().into_any_element(),
    }
}

pub fn ended(agent: AgentKind, cx: &App) -> AnyElement {
    h_flex()
        .flex_none()
        .size(size::ICON)
        .justify_center()
        .child(sign(agent, Sign::Ended, false, cx))
        .into_any_element()
}

pub fn own(session: SessionId, place: &'static str) -> AnyElement {
    own_with(session, place, sign_of(session, None).into_any_element())
}

pub fn own_running(session: SessionId, place: &'static str, cx: &App) -> AnyElement {
    let child = match cx.reduce_motion() {
        true => sign_of(session, None).into_any_element(),
        false => in_time(motion::SIGN_RUNS, move |at| {
            sign_of(session, Some(at)).into_any_element()
        })
        .into_any_element(),
    };
    own_with(session, place, child)
}

fn own_with(session: SessionId, place: &'static str, child: AnyElement) -> AnyElement {
    h_flex()
        .id(ids::own_sign(place, session))
        .flex_none()
        .size(size::ICON)
        .justify_center()
        .child(child)
        .test_support()
        .into_any_element()
}

pub fn mark(session: &TaskSession, drawn: Sign, lit: bool, place: &'static str) -> AnyElement {
    flag((session.id, session.agent), drawn, lit, place)
}

pub fn flag(
    (session, agent): (SessionId, AgentKind),
    drawn: Sign,
    lit: bool,
    place: &'static str,
) -> AnyElement {
    h_flex()
        .id(ids::flag(place, session))
        .flex_none()
        .when(drawn != Sign::Ended, |flag| flag.size(size::ICON))
        .justify_center()
        .child(Flag {
            session,
            agent,
            sign: drawn,
            lit,
        })
        .test_support()
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use ade_core::{TaskProgress, Toil};

    use super::*;

    #[test]
    fn a_row_is_spoken_whole() {
        let session = TaskSession::new("Uneven splits", "", "/work/harbor_app");
        let told = |sign, text: Option<&str>, steps: Option<(usize, usize)>| {
            let line = Line {
                sign,
                text: text.map(str::to_owned),
                lasts: None,
                shorter: None,
                proof: None,
                steps: steps.map(|(done, total)| TaskProgress { done, total }),
            };
            spoken(&session, &line).to_string()
        };
        assert_eq!(
            told(
                Sign::Works(Toil::Reads),
                Some("Reading split_sheet.dart"),
                Some((3, 5))
            ),
            "Uneven splits, working, reading split_sheet.dart, 3 of 5 steps done"
        );
        assert_eq!(
            told(Sign::NeedsYou, Some("Wants to install a package"), None),
            "Uneven splits, needs you, Wants to install a package"
        );
        assert_eq!(
            told(Sign::Ready, Some("Ready, tests passed"), None),
            "Uneven splits, Ready, tests passed"
        );
        assert_eq!(told(Sign::Ended, None, None), "Uneven splits, ended");
        let shell = told(Sign::NotStarted, None, None);
        assert_eq!(shell, "Uneven splits");
    }
}
