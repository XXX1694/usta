use ade_core::time;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, Entity, HighlightStyle, SharedString, StyledText, div};

use super::leaf::{Leaf, note};
use crate::cockpit::{Cockpit, HomeKey};
use crate::fill;
use crate::format::counted;
use crate::segmented::{Segment, segmented};
use crate::tokens::{Type, face, size, space};
use crate::words::Words as _;
use crate::{ids, new_session};

const ALL: &str = "All";
const WAITING: &str = "Waiting";
const WAITING_AT: usize = 1;
const TODAY: &str = "%A, %-d %B";
const NUMBERS: [&str; 11] = [
    "No", "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine", "Ten",
];

fn spelled(count: usize) -> String {
    NUMBERS
        .get(count)
        .map_or_else(|| count.to_string(), |word| (*word).to_owned())
}

fn sessions(count: usize) -> String {
    let noun = if count == 1 { "session" } else { "sessions" };
    format!("{} {noun}", spelled(count))
}

fn be(count: usize) -> &'static str {
    if count == 1 { "is" } else { "are" }
}

fn first_sentence(needing: usize, ready: usize) -> String {
    match (needing, ready) {
        (0, 0) => "Nothing needs you.".to_owned(),
        (0, ready) => format!("{} {} ready for review.", sessions(ready), be(ready)),
        (1, _) => "One session needs you.".to_owned(),
        (many, _) => format!("{} need you.", sessions(many)),
    }
}

fn second_sentence(needing: usize, working: usize, ready: usize) -> String {
    let mut parts = Vec::new();
    if working > 0 {
        parts.push(format!("{} {} at work", spelled(working), be(working)));
    }
    if needing > 0 && ready > 0 {
        parts.push(format!("{} {} ready for review", spelled(ready), be(ready)));
    }
    match parts.as_slice() {
        [] => "No agent is at work.".to_owned(),
        [only] => format!("{only}."),
        [first, rest @ ..] => {
            let rest: Vec<String> = rest.iter().map(|part| part.to_lowercase()).collect();
            format!("{first}, {}.", rest.join(", "))
        }
    }
}

pub(super) fn opening(cockpit: &Entity<Cockpit>, pending_only: bool, leaf: Leaf, cx: &App) -> Div {
    let theme = cx.theme();
    let state = cockpit.read(cx).state();
    let within = |key: HomeKey| {
        state
            .active_sessions()
            .filter(|session| HomeKey::of(session) == key)
            .count()
    };
    let (needing, ready) = (state.needs_you_count(), within(HomeKey::Review));
    let first = first_sentence(needing, ready);
    let second = second_sentence(needing, within(HomeKey::Working), ready);
    let from = first.len();
    let whole = SharedString::from(format!("{first} {second}"));
    let quiet = HighlightStyle {
        color: Some(theme.muted_foreground),
        ..HighlightStyle::default()
    };
    let end = whole.len();
    let sentence = StyledText::new(whole).with_highlights([(from..end, quiet)]);
    let today = time::now()
        .with_timezone(&chrono::Local)
        .format(TODAY)
        .to_string();
    let projects = counted(state.projects().len(), "project");
    let notes = v_flex()
        .items_end()
        .gap(space::S5)
        .child(note(
            today.clone(),
            face::DISPLAY,
            size::DISPLAY_LINE,
            theme.muted_foreground,
        ))
        .child(note(
            projects.clone(),
            face::META,
            size::CONTROL,
            theme.muted_foreground,
        ));
    let pending = state.pending().len();
    let filter = cockpit.clone();
    let launcher = cockpit.clone();
    let choose = segmented(
        ids::HOME_PENDING,
        [
            Segment::new(ALL),
            Segment::new(WAITING).counted(pending, fill::waiting(cx)),
        ],
        if pending_only { WAITING_AT } else { 0 },
        move |at: &usize, _, cx| {
            let only = *at == WAITING_AT;
            filter.update(cx, |cockpit, cx| cockpit.set_pending_only(only, cx));
        },
        cx,
    );
    let begin = Button::new(ids::HOME_NEW_SESSION)
        .label("New session")
        .commit(false, cx)
        .on_click(move |_, window, cx| {
            new_session::open(&launcher, None, window, cx);
        });
    let body = v_flex()
        .w_full()
        .gap(space::S5)
        .when(!leaf.annotated(), |body| {
            body.gap(space::S4).child(
                div()
                    .type_note()
                    .text_color(theme.muted_foreground)
                    .child(SharedString::from(format!("{today} · {projects}"))),
            )
        })
        .child(div().w_full().type_display().child(sentence))
        .child(
            h_flex()
                .w_full()
                .justify_between()
                .child(begin)
                .child(choose),
        );
    leaf.row(Some(notes), body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_sentence_answers_whether_anything_needs_the_person() {
        assert_eq!(first_sentence(0, 0), "Nothing needs you.");
        assert_eq!(first_sentence(0, 1), "One session is ready for review.");
        assert_eq!(first_sentence(0, 2), "Two sessions are ready for review.");
        assert_eq!(first_sentence(1, 2), "One session needs you.");
        assert_eq!(first_sentence(12, 0), "12 sessions need you.");
    }

    #[test]
    fn the_second_sentence_never_repeats_the_first() {
        assert_eq!(
            second_sentence(2, 3, 1),
            "Three are at work, one is ready for review."
        );
        assert_eq!(second_sentence(0, 3, 1), "Three are at work.");
        assert_eq!(second_sentence(0, 0, 0), "No agent is at work.");
    }
}
