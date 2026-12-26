use std::sync::Arc;

use ade_core::why::text_of;
use ade_core::{EventId, SessionId, TraceEvent};
use ade_git::why::Source;
use ade_words as say;
use chrono::{DateTime, Local, Utc};
use gpui_kit::assets::IconName;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Div, Role, SharedString, Stateful, TestSupportExt, div};

use crate::closed::Part;
use crate::cockpit::{SpokenPlace, Why};
use crate::evidence::sign;
use crate::fill;
use crate::focus::Keyboard as _;
use crate::ids;
use crate::panel::Panel;
use crate::tokens::{Type, radius, size, space};
use crate::widgets::inline_icon;

const FACTS: f32 = 3.;

fn row(id: &'static str, sign: impl IntoElement, words: String, cx: &App) -> Stateful<Div> {
    let words = SharedString::from(words);
    h_flex()
        .id(id)
        .w_full()
        .min_h(size::ROW_SM)
        .mx(-space::S2)
        .px(space::S2)
        .gap(space::S2)
        .rounded(radius::MD)
        .type_meta()
        .child(
            h_flex()
                .flex_none()
                .size(size::ICON)
                .justify_center()
                .text_color(cx.theme().muted_foreground)
                .child(sign),
        )
        .child(div().flex_1().min_w_0().truncate().child(words))
}

fn first_line(text: &str) -> String {
    let lines = text.lines().map(str::trim);
    let mut lines = lines.filter(|line| !line.is_empty());
    lines.next().unwrap_or_default().to_owned()
}

fn leads(
    row: Stateful<Div>,
    (session, event, at): (SessionId, EventId, DateTime<Utc>),
    cx: &Context<Panel>,
) -> AnyElement {
    let hover = fill::hover(cx);
    row.cursor_pointer()
        .role(Role::Button)
        .hover(move |row| row.bg(hover))
        .keyboard_stop(cx)
        .tooltip(|window, cx| Tooltip::new(say::why::open_in_the_chat()).build(window, cx))
        .on_click(cx.listener(move |this, _, _, cx| {
            let place = SpokenPlace { session, event, at };
            this.cockpit.update(cx, |cockpit, cx| {
                cockpit.reach_place(place, String::new(), cx)
            });
        }))
        .test_support()
        .into_any_element()
}

fn told(
    id: &'static str,
    icon: IconName,
    event: &Arc<TraceEvent>,
    cx: &Context<Panel>,
) -> AnyElement {
    let hour = event.started_at.with_timezone(&Local).format("%H:%M");
    let row = row(id, inline_icon(icon), first_line(text_of(event)), cx).child(
        div()
            .flex_none()
            .type_note()
            .text_color(fill::idle(cx))
            .child(SharedString::from(hour.to_string())),
    );
    leads(row, (event.session_id, event.id, event.started_at), cx)
}

fn quiet(id: &'static str, icon: IconName, words: String, cx: &App) -> AnyElement {
    let ink = cx.theme().muted_foreground;
    let row = row(id, inline_icon(icon), String::new(), cx).text_color(ink);
    let whole = div().w_full().child(SharedString::from(words));
    row.child(whole).test_support().into_any_element()
}

fn note(source: Source, why: &Why) -> Option<String> {
    let message = why.message.as_ref().map(|message| message.note.clone());
    Some(match source {
        Source::Edit { .. } => return None,
        Source::Meanwhile { by_hand: true, .. } => say::why::you_saved_it_then().to_owned(),
        Source::Meanwhile { .. } => say::why::not_by_an_edit().to_owned(),
        Source::Person { .. } => match message {
            Some(message) => say::why::by_you_after(message),
            None => say::why::by_you().to_owned(),
        },
        Source::Before => say::why::was_here().to_owned(),
        Source::NotKnown => say::why::not_known().to_owned(),
    })
}

fn all(why: &Why, cx: &Context<Panel>) -> Vec<AnyElement> {
    let facts = &why.facts;
    let asked = facts.asked.as_ref();
    let asked = asked.map(|event| told(ids::WHY_ASKED, IconName::User, event, cx));
    let note = note(why.source, why);
    let is_an_edit = note.is_none();
    let note = note.map(|note| quiet(ids::WHY_NOTE, IconName::Info, note, cx));
    let said = match &facts.said {
        Some(event) => Some(told(ids::WHY_SAID, IconName::MessageSquare, event, cx)),
        None if is_an_edit => {
            let nothing = say::why::said_nothing().to_owned();
            Some(quiet(ids::WHY_SAID, IconName::MessageSquare, nothing, cx))
        }
        None => None,
    };
    let session = facts
        .asked
        .as_ref()
        .map(|event| (event.session_id, event.started_at));
    let checked = match (&facts.evidence, facts.checked.zip(session)) {
        (Some(evidence), Some((event, (session, at)))) => {
            let line = match facts.is_later {
                true => say::why::checked_later(&evidence.line),
                false => evidence.line.clone(),
            };
            let row = row(ids::WHY_CHECKED, sign(evidence.tone, cx), line, cx);
            Some(leads(row, (session, event, at), cx))
        }
        _ if asked.is_some() => {
            let nothing = say::why::nothing_checked().to_owned();
            Some(quiet(ids::WHY_CHECKED, IconName::Square, nothing, cx))
        }
        _ => None,
    };
    [asked, note, said, checked].into_iter().flatten().collect()
}

pub(in crate::panel::changes) fn facts(panel: &Panel, cx: &Context<Panel>) -> Option<AnyElement> {
    let (target, why, is_read) = panel.review.reasons.asked.as_ref()?;
    if !Part::Why.is_open() || panel.review.target.as_ref() != Some(target) {
        return None;
    }
    let rows = match (why, is_read) {
        (None, false) => {
            let room = size::ROW_SM.px() * FACTS;
            return Some(div().w_full().h(room).into_any_element());
        }
        (None, true) => {
            let words = say::why::not_known().to_owned();
            vec![quiet(ids::WHY_NOTE, IconName::Info, words, cx)]
        }
        (Some(why), _) => all(why, cx),
    };
    let facts = v_flex().id(ids::WHY).w_full().children(rows);
    Some(facts.test_support().into_any_element())
}

#[cfg(test)]
mod tests {
    use super::first_line;

    #[test]
    fn a_fact_is_the_first_line_that_says_something() {
        assert_eq!(first_line("\n  Add coupons \nand more"), "Add coupons");
        assert_eq!(first_line(""), "");
    }
}
