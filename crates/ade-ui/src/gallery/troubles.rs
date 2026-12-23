use ade_core::{Cause, Limit, Trouble, time};
use chrono::TimeDelta;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, ElementId, SharedString, div};

use crate::session::notice::{Face, face, sign};
use crate::session::sheet::Sheet;
use crate::tokens::{Type, space, width};
use crate::trouble::{Act, Case, acts, told};
use crate::words::Words as _;

const DETAILS: &str = "Details";
const HIDE: &str = "Hide details";
const COPY: &str = "Copy details";

fn samples() -> Vec<(&'static str, Trouble, bool)> {
    let now = time::now();
    let cut = |cause| Trouble::new(cause).cutting_short(true);
    let mut back = cut(Cause::Offline);
    back.is_over = true;
    vec![
        (
            "A limit: the sign is quiet and Continue rests until the time has come",
            cut(Cause::Limit(Limit::FiveHour)).resetting(Some(now + TimeDelta::minutes(97))),
            false,
        ),
        (
            "It waits for the person: an amber sign, one solid button, what it runs above it",
            cut(Cause::SignInExpired),
            false,
        ),
        ("A second way out is a word", cut(Cause::Overloaded), false),
        (
            "The reason is not known, and it says so · details unfolded",
            cut(Cause::Unknown)
                .with_words("API Error: something new")
                .with_code("unknown"),
            true,
        ),
        (
            "The agent's program ended",
            cut(Cause::Crashed { code: 1 }),
            false,
        ),
        ("It passed by itself", back, false),
    ]
}

fn word(id: &'static str, label: &'static str, cx: &App) -> AnyElement {
    Button::new(id)
        .label(label)
        .word(cx.theme().muted_foreground, cx)
        .into_any_element()
}

fn sample(at: usize, trouble: &Trouble, is_open: bool, cx: &App) -> AnyElement {
    let now = time::now();
    let case = Case {
        runs: true,
        returns: true,
        has_a_terminal: true,
        pays_by_key: false,
    };
    let acts = acts(trouble, now, case);
    let id = |part: &'static str| ElementId::from((part, at));
    let main = acts.main.map(|act| {
        let button = Button::new(id("trouble-main")).label(act.label());
        match acts.rests {
            true => button.at_rest(cx).into_any_element(),
            false => button.commit(false, cx).into_any_element(),
        }
    });
    let also = acts.also.map(|act| {
        Button::new(id("trouble-also"))
            .label(act.label())
            .word(cx.theme().foreground, cx)
            .into_any_element()
    });
    let details = trouble.said.as_ref().map(|_| match is_open {
        true => word("trouble-hide", HIDE, cx),
        false => word("trouble-details", DETAILS, cx),
    });
    let copy = is_open.then(|| word("trouble-copy", COPY, cx));
    let shown = Face {
        told: told(trouble, now),
        sign: sign(trouble, now),
        waits: !acts.rests,
        starts_with_a_word: acts.rests,
        answers: [main, also, details, copy].into_iter().flatten().collect(),
        raw: trouble.said.clone().filter(|_| is_open),
        command: (acts.main == Some(Act::SignIn)).then(|| "claude auth login".into()),
    };
    face(shown, Sheet::Plain, cx)
}

pub(super) fn troubles(cx: &App) -> AnyElement {
    let rows = samples()
        .into_iter()
        .enumerate()
        .map(|(at, (label, trouble, is_open))| {
            v_flex()
                .w_full()
                .max_w(width::CARD_SAMPLE)
                .gap(space::S2)
                .child(
                    div()
                        .type_caption()
                        .text_color(cx.theme().muted_foreground)
                        .child(SharedString::from(label)),
                )
                .child(sample(at, &trouble, is_open, cx))
        });
    v_flex()
        .w_full()
        .gap(space::S6)
        .children(rows)
        .into_any_element()
}
