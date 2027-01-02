use ade_core::SessionId;
use ade_core::forge::{Check, JobId, Outcome, Pr, PrId};
use ade_words::{self as say, figures};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, KeyDownEvent, Pixels, Role, SharedString, TestSupportExt, div,
};

use super::super::footer::quiet;
use super::head;
use super::log::lines_of;
use super::strip::strip;
use crate::cockpit::{Cockpit, Heard, order_of};
use crate::dialogs::{Question, Weight, ask};
use crate::focus::Keyboard as _;
use crate::forge::name_of;
use crate::panel::Panel;
use crate::tokens::{Type, press, radius, size, space};
use crate::widgets::{Idle as _, dot, inline_icon, plain};
use crate::words::Words as _;
use crate::{fill, ids};

pub(super) fn key_of(check: &Check) -> String {
    format!("{}/{}", check.group, check.name)
}

fn inset() -> Pixels {
    size::ICON_SM + space::S2
}

fn sign(outcome: &Outcome, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let quiet = theme.muted_foreground;
    let (icon, ink) = match outcome {
        Outcome::Failed => (IconName::X, theme.danger),
        Outcome::Passed => (IconName::Check, theme.foreground),
        Outcome::Waits | Outcome::Runs | Outcome::NeedsAPerson | Outcome::Unknown(_) => {
            let place = h_flex().w(size::ICON_SM).justify_center().flex_none();
            return place.child(dot(quiet)).into_any_element();
        }
        Outcome::Cancelled | Outcome::Skipped | Outcome::NotRun => (IconName::Minus, quiet),
    };
    let icon = inline_icon(icon).flex_none().text_color(ink);
    icon.into_any_element()
}

fn state(check: &Check, server: &str) -> String {
    let took = || {
        let seconds = check
            .took()
            .and_then(|took| took.num_seconds().try_into().ok());
        seconds.map(figures::length).unwrap_or_default()
    };
    match &check.outcome {
        Outcome::Passed | Outcome::Failed => took(),
        Outcome::Waits => say::pr::waits().to_owned(),
        Outcome::Runs => say::pr::runs().to_owned(),
        Outcome::Cancelled => say::pr::cancelled().to_owned(),
        Outcome::Skipped => say::pr::skipped().to_owned(),
        Outcome::NotRun => say::pr::did_not_run().to_owned(),
        Outcome::NeedsAPerson => say::pr::needs_a_person(server),
        Outcome::Unknown(word) => word.clone(),
    }
}

fn aloud(check: &Check, state: &str) -> String {
    let ended = match check.outcome {
        Outcome::Failed => say::pr::failed_state(),
        Outcome::Passed => say::pr::passed_state(),
        _ => return say::pr::check_told(&check.name, state),
    };
    match state.is_empty() {
        true => say::pr::check_told(&check.name, ended),
        false => say::pr::check_told(&check.name, format!("{ended}, {state}")),
    }
}

fn is_quiet(outcome: &Outcome) -> bool {
    matches!(outcome, Outcome::Cancelled | Outcome::Skipped)
}

fn log(panel: &Panel, check: &Check, server: &str, cx: &Context<Panel>) -> Option<AnyElement> {
    let heard = panel.cockpit.read(cx).log_of(check.job?)?;
    let missing = |words: String| quiet(words, cx).pb(space::S2).into_any_element();
    Some(match heard {
        Heard::Reading => missing(say::pr::reading_the_log().to_owned()),
        Heard::Missing(_) => missing(say::pr::log_not_read().to_owned()),
        Heard::Here(log) => match log.as_ref() {
            None => missing(say::pr::no_log(server)),
            Some(log) => v_flex()
                .id(ids::PR_LOG)
                .w_full()
                .p(space::S3)
                .rounded(radius::LG)
                .bg(fill::inset(cx))
                .children(lines_of(&log.near, cx))
                .test_support()
                .into_any_element(),
        },
    })
}

#[derive(Clone)]
struct Turned {
    key: String,
    id: PrId,
    job: Option<JobId>,
}

impl Panel {
    fn turn_a_check(&mut self, session: SessionId, check: &Turned, cx: &mut Context<Self>) {
        let turned = &mut self.review.sheet.turned;
        let place = (session, check.key.clone());
        if !turned.remove(&place) {
            turned.insert(place);
        }
        if let Some(job) = check.job {
            let reads = |cockpit: &mut Cockpit, cx: &mut Context<Cockpit>| {
                cockpit.read_the_log(session, &check.id, job, true, cx);
            };
            self.cockpit.update(cx, reads);
        }
        cx.notify();
    }
}

fn runs_again(panel: &Panel, session: SessionId, cx: &Context<Panel>) -> Button {
    let rests = panel.cockpit.read(cx).pr_deed(session).is_some();
    let ink = match rests {
        true => fill::off(cx),
        false => cx.theme().foreground,
    };
    Button::new(ids::PR_RUN_AGAIN)
        .label(say::pr::run_again())
        .word(ink, cx)
        .idle(cx, rests)
        .on_click(cx.listener(move |this, _, _, cx| {
            let runs = |cockpit: &mut Cockpit, cx: &mut Context<Cockpit>| {
                cockpit.run_the_checks_again(session, cx);
            };
            this.cockpit.update(cx, runs);
        }))
}

fn lets_claude_fix(
    panel: &Panel,
    session: SessionId,
    pr: &Pr,
    cx: &Context<Panel>,
) -> Option<Button> {
    let cockpit = panel.cockpit.read(cx);
    let (id, name) = (pr.id.clone(), name_of(&pr.id));
    let button = || {
        Button::new(ids::PR_LET_CLAUDE_FIX)
            .label(say::pr::let_claude_fix())
            .word(cx.theme().foreground, cx)
            .on_click(cx.listener(move |this, _, window, cx| {
                let question = Question {
                    title: say::pr::claude_fixes_asks(&name).into(),
                    note: say::pr::claude_fixes_how().into(),
                    answer: say::pr::claude_fixes_yes(),
                    weight: Weight::Usual,
                };
                let (cockpit, id) = (this.cockpit.clone(), id.clone());
                ask(question, window, cx, move |_, cx| {
                    let id = id.clone();
                    cockpit.update(cx, |cockpit, _| cockpit.lets_claude_mend(session, id));
                });
            }))
    };
    cockpit.may_let_claude_mend(session, pr).then(button)
}

pub(in crate::panel::changes) fn offers_to_run_again(
    panel: &Panel,
    session: SessionId,
    pr: &Pr,
    cx: &App,
) -> bool {
    let first = pr.failed().next();
    first.is_some_and(|check| {
        let turned = &panel.review.sheet.turned;
        let is_folded = turned.contains(&(session, key_of(check)));
        let cockpit = panel.cockpit.read(cx);
        !is_folded && check.job.is_some_and(|job| cockpit.log_of(job).is_some())
    })
}

fn row(
    panel: &Panel,
    session: SessionId,
    pr: &Pr,
    check: &Check,
    is_first: bool,
    cx: &Context<Panel>,
) -> AnyElement {
    let theme = cx.theme();
    let server = pr.id.repo.kind.name();
    let key = key_of(check);
    let is_turned = panel.review.sheet.turned.contains(&(session, key.clone()));
    let unfolds = check.outcome == Outcome::Failed && check.job.is_some();
    let is_open = unfolds && (is_first != is_turned);
    let state = state(check, server);
    let ink = match is_quiet(&check.outcome) {
        true => theme.muted_foreground,
        false => theme.foreground,
    };
    let by_key = Turned {
        key,
        id: pr.id.clone(),
        job: check.job,
    };
    let by_click = by_key.clone();
    let line = h_flex()
        .id(ids::pr_check(&check.group, &check.name))
        .w_full()
        .min_h(size::CHECK)
        .gap(space::S2)
        .type_body()
        .role(Role::Button)
        .aria_label(SharedString::from(aloud(check, &state)))
        .when(unfolds, |row| {
            row.aria_expanded(is_open)
                .cursor_pointer()
                .keyboard_stop(cx)
                .on_key_down(cx.listener(move |this, event: &KeyDownEvent, _, cx| {
                    let wanted = match event.keystroke.key.as_str() {
                        "right" => true,
                        "left" => false,
                        _ => return,
                    };
                    if wanted != is_open {
                        this.turn_a_check(session, &by_key, cx);
                    }
                    cx.stop_propagation();
                }))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.turn_a_check(session, &by_click, cx);
                }))
        })
        .child(sign(&check.outcome, cx))
        .child(
            div()
                .min_w_0()
                .truncate()
                .text_color(ink)
                .child(plain(check.name.clone().into())),
        )
        .child(
            quiet(check.failed_step.clone().unwrap_or_default(), cx)
                .flex_1()
                .min_w_0()
                .truncate(),
        )
        .child(quiet(state, cx).flex_none())
        .test_support();
    let log = is_open.then(|| log(panel, check, server, cx)).flatten();
    let again = is_open && is_first;
    let again = again.then(|| {
        h_flex()
            .flex_wrap()
            .pt(space::S1)
            .gap_x(space::S3)
            .ml(-press::PAD)
            .child(runs_again(panel, session, cx))
            .children(lets_claude_fix(panel, session, pr, cx))
    });
    v_flex()
        .w_full()
        .child(line)
        .children(log.map(|log| {
            div()
                .w_full()
                .pl(inset())
                .pb(space::S2)
                .child(log)
                .children(again)
        }))
        .into_any_element()
}

fn passed(
    panel: &Panel,
    session: SessionId,
    count: usize,
    cx: &Context<Panel>,
) -> impl IntoElement + use<> {
    let is_open = panel.review.sheet.shows_the_passed.contains(&session);
    let chevron = match is_open {
        true => IconName::ChevronDown,
        false => IconName::ChevronRight,
    };
    let told = say::pr::passed(count);
    h_flex()
        .id(ids::PR_PASSED)
        .w_full()
        .min_h(size::CHECK)
        .gap(space::S2)
        .type_body()
        .cursor_pointer()
        .role(Role::Button)
        .aria_label(SharedString::from(told.clone()))
        .aria_expanded(is_open)
        .keyboard_stop(cx)
        .on_click(cx.listener(move |this, _, _, cx| {
            let shown = &mut this.review.sheet.shows_the_passed;
            if !shown.remove(&session) {
                shown.insert(session);
            }
            cx.notify();
        }))
        .child(sign(&Outcome::Passed, cx))
        .child(plain(told.into()))
        .child(inline_icon(chevron).text_color(cx.theme().muted_foreground))
        .test_support()
}

pub(super) fn checks(
    panel: &Panel,
    session: SessionId,
    pr: &Pr,
    cx: &Context<Panel>,
) -> Option<AnyElement> {
    if pr.checks.is_empty() {
        return None;
    }
    let mut all: Vec<&Check> = pr.checks.iter().collect();
    all.sort_by_key(|check| order_of(&check.outcome));
    let is_passed = |check: &&&Check| check.outcome == Outcome::Passed;
    let count = all.iter().filter(is_passed).count();
    let shows_the_passed = panel.review.sheet.shows_the_passed.contains(&session);
    let first = all.iter().find(|check| check.outcome == Outcome::Failed);
    let first = first.map(|check| key_of(check));
    let draw = |check: &&Check| {
        let is_first = first.as_ref() == Some(&key_of(check));
        row(panel, session, pr, check, is_first, cx)
    };
    let passed_at = order_of(&Outcome::Passed);
    let before = all
        .iter()
        .filter(|check| order_of(&check.outcome) < passed_at);
    let after = all
        .iter()
        .filter(|check| order_of(&check.outcome) > passed_at);
    let these = all.iter().filter(is_passed).filter(|_| shows_the_passed);
    let list = v_flex()
        .w_full()
        .child(head(say::pr::checks(), None, cx))
        .children(strip(panel, session, pr, cx))
        .children(before.map(draw).collect::<Vec<_>>())
        .children((count > 0).then(|| passed(panel, session, count, cx)))
        .children(these.map(|check| div().w_full().pl(inset()).child(draw(check))))
        .children(after.map(draw).collect::<Vec<_>>());
    Some(list.into_any_element())
}
