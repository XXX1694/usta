use std::collections::BTreeSet;
use std::sync::Arc;

use ade_core::spending::{Share, shares, whole};
use ade_core::{Ability, AgentKind, Spending, TaskSession};
use ade_words as say;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Entity, Hsla, SharedString, Task, TestSupportExt, Window, div,
    relative,
};

use crate::cockpit::Cockpit;
use crate::fill;
use crate::folio::measure;
use crate::ids;
use crate::page::{self, Leaf};
use crate::segmented::{Segment, segmented};
use crate::status::name_of;
use crate::tokens::usage::{BAR, MOST_ROWS};
use crate::tokens::{Type, size, space, width};
use crate::widgets::section_label;

const WEEK: u32 = 7;
const MONTH: u32 = 30;
const CENTS: u64 = 100;
const REST: &str = "the-rest";
const PROJECTS: &str = "usage-project";
const MODELS: &str = "usage-model";
const SESSIONS: &str = "usage-session";

#[derive(Clone)]
enum Read {
    Counting,
    Known(Arc<Vec<Spending>>),
    Failed,
}

struct Usage {
    days: u32,
    read: Read,
    _asked: Task<()>,
}

struct Line {
    key: String,
    name: SharedString,
    cents: u64,
}

impl Usage {
    fn of(cockpit: &Entity<Cockpit>, days: u32, cx: &mut Context<Self>) -> Self {
        let store = cockpit.read(cx).store();
        let read = cx.background_spawn(async move {
            let Some(store) = store else {
                return Read::Known(Arc::default());
            };
            match store.spending_of(days) {
                Ok(all) => Read::Known(Arc::new(all)),
                Err(error) => {
                    tracing::warn!(%error, "what was spent is not known");
                    Read::Failed
                }
            }
        });
        Self {
            days,
            read: Read::Counting,
            _asked: cx.spawn(async move |this, cx| {
                let read = read.await;
                this.update(cx, |this, cx| {
                    this.read = read;
                    cx.notify();
                })
                .ok();
            }),
        }
    }
}

fn price(cents: u64) -> SharedString {
    say::usage::dollars(format!("{}.{:02}", cents / CENTS, cents % CENTS)).into()
}

fn named<K: ToString>(shares: Vec<Share<K>>, name: impl Fn(&K) -> SharedString) -> Vec<Line> {
    let lines = shares.into_iter().map(|share| Line {
        key: share
            .of
            .as_ref()
            .map_or_else(|| REST.to_owned(), ToString::to_string),
        name: share
            .of
            .as_ref()
            .map_or_else(|| say::usage::other().into(), &name),
        cents: share.cents,
    });
    lines.collect()
}

fn projects(all: &[Spending], cockpit: &Cockpit) -> Vec<Line> {
    let state = cockpit.state();
    let known = |one: &Spending| one.project.filter(|id| state.project(*id).is_some());
    named(shares(all, known, MOST_ROWS), |id| {
        let project = state.project(*id);
        project.map_or_else(SharedString::default, |project| project.name.clone().into())
    })
}

fn sessions(all: &[Spending], cockpit: &Cockpit) -> Vec<Line> {
    let state = cockpit.state();
    let known = |one: &Spending| Some(one.session).filter(|id| state.session(*id).is_some());
    named(shares(all, known, MOST_ROWS), |id| {
        let session = state.session(*id);
        session.map_or_else(SharedString::default, |session| {
            session.shown_title().to_owned().into()
        })
    })
}

fn models(all: &[Spending]) -> Vec<Line> {
    let key = |one: &Spending| Some(one.model.clone().unwrap_or_default());
    named(shares(all, key, MOST_ROWS), |name| match name.is_empty() {
        true => say::usage::unknown_model().into(),
        false => name.clone().into(),
    })
}

fn bar(share: f32, ink: Hsla, cx: &App) -> Div {
    div()
        .w_full()
        .h(BAR)
        .rounded_full()
        .bg(fill::hover(cx))
        .child(
            div()
                .h_full()
                .rounded_full()
                .bg(ink)
                .w(relative(share.clamp(0.0, 1.0))),
        )
}

fn percent(share: f32) -> SharedString {
    match (share * 100.0).round() as u32 {
        0 => "<1%".into(),
        percent => format!("{percent}%").into(),
    }
}

fn row(list: &'static str, at: usize, line: Line, sum: u64, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let share = line.cents as f32 / sum.max(1) as f32;
    let ink = match at {
        0 => theme.foreground,
        _ => theme.muted_foreground,
    };
    v_flex()
        .id(ids::usage_row(list, line.key))
        .w_full()
        .gap(space::S1)
        .child(
            h_flex()
                .w_full()
                .gap(space::S3)
                .type_body()
                .child(div().flex_1().min_w_0().truncate().child(line.name))
                .child(
                    div()
                        .flex_none()
                        .tabular()
                        .text_color(theme.muted_foreground)
                        .child(percent(share)),
                )
                .child(
                    div()
                        .flex_none()
                        .min_w(width::TAG)
                        .tabular()
                        .text_right()
                        .child(price(line.cents)),
                ),
        )
        .child(bar(share, ink, cx))
        .test_support()
        .into_any_element()
}

fn list(id: &'static str, title: &'static str, lines: Vec<Line>, sum: u64, cx: &App) -> Div {
    let rows = lines.into_iter().enumerate();
    let rows = rows.map(|(at, line)| row(id, at, line, sum, cx));
    v_flex()
        .w_full()
        .gap(space::S2)
        .child(section_label(title, cx))
        .children(rows)
}

fn silent(sessions: &[Arc<TaskSession>]) -> impl Iterator<Item = String> + use<> {
    let guests = sessions.iter().filter(|session| {
        let has_worked = session.agent == AgentKind::Acp && !session.prompt.is_empty();
        has_worked && !session.can(Ability::TellsItsPrice)
    });
    let names = guests.map(|session| name_of(session).to_owned());
    names.collect::<BTreeSet<String>>().into_iter()
}

fn told(all: &[Spending], days: u32, cockpit: &Cockpit, cx: &App) -> Div {
    let sum = whole(all);
    let body = v_flex().w_full().gap(space::S5);
    let silent = silent(cockpit.state().sessions());
    let silent = silent.map(|name| {
        page::hint(say::usage::does_not_tell(&name), cx)
            .id(ids::usage_silent(&name))
            .test_support()
    });
    if sum == 0 {
        let quiet = cx.theme().muted_foreground;
        let nothing = div().type_body().text_color(quiet);
        return body
            .child(nothing.child(say::usage::nothing()))
            .children(silent);
    }
    let state = cockpit.state();
    let known = |one: &Spending| one.project.filter(|id| state.project(*id).is_some());
    let first = shares(all, known, 1).into_iter().find_map(|share| share.of);
    let first = first.and_then(|id| state.project(id));
    let most = first.map(|project| match days {
        WEEK => say::usage::most_of_the_week(&project.name),
        _ => say::usage::most_of_the_month(&project.name),
    });
    body.children(most.map(|most| div().type_body().child(SharedString::from(most))))
        .child(page::hint(say::usage::estimate(), cx))
        .child(list(
            PROJECTS,
            say::usage::projects(),
            projects(all, cockpit),
            sum,
            cx,
        ))
        .child(list(MODELS, say::usage::models(), models(all), sum, cx))
        .child(list(
            SESSIONS,
            say::usage::sessions(),
            sessions(all, cockpit),
            sum,
            cx,
        ))
        .child(
            h_flex()
                .w_full()
                .min_h(size::ROW)
                .type_body()
                .child(div().flex_1().child(say::usage::total()))
                .child(price(sum)),
        )
        .children(silent)
}

pub(super) fn usage(
    leaf: Leaf,
    cockpit: &Entity<Cockpit>,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let state = window.use_keyed_state(ids::SETTINGS_USAGE, cx, |_, cx| {
        Usage::of(cockpit, WEEK, cx)
    });
    let (days, read) = {
        let usage = state.read(cx);
        (usage.days, usage.read.clone())
    };
    let target = cockpit.clone();
    let choice = segmented(
        ids::SETTINGS_USAGE_DAYS,
        [
            Segment::new(say::usage::seven_days()),
            Segment::new(say::usage::thirty_days()),
        ],
        usize::from(days != WEEK),
        move |at, _, cx| {
            let days = if *at == 0 { WEEK } else { MONTH };
            state.update(cx, |usage, cx| {
                if usage.days != days {
                    *usage = Usage::of(&target, days, cx);
                    cx.notify();
                }
            });
        },
        cx,
    );
    let quiet = |said: &'static str| {
        let ink = cx.theme().muted_foreground;
        div().type_body().text_color(ink).child(said)
    };
    let body = match &read {
        Read::Known(all) => told(all, days, cockpit.read(cx), cx),
        Read::Counting => quiet(say::usage::counting()),
        Read::Failed => quiet(say::usage::could_not_be_read()),
    };
    let failed = matches!(read, Read::Failed);
    let body = v_flex()
        .w_full()
        .pt(measure::ROW)
        .gap(space::S4)
        .child(h_flex().child(choice))
        .child(
            div()
                .id(ids::SETTINGS_USAGE_TOLD)
                .w_full()
                .when(failed, |told| {
                    told.aria_label(say::usage::could_not_be_read())
                })
                .child(body)
                .test_support(),
        );
    page::chapter(leaf, say::usage::usage(), body, cx)
}
