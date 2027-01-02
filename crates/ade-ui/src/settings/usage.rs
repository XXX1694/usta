use std::collections::BTreeSet;
use std::ops::RangeInclusive;
use std::sync::Arc;

use ade_core::spending::{Share, shares, whole};
use ade_core::{Ability, AgentKind, Spending, TaskSession};
use ade_words::{self as say, figures};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Entity, Hsla, SharedString, Task, TestSupportExt, Window, div,
    relative,
};

use super::chapters::Chapter;
use super::isle::Isle;
use super::line::named_in_words;
use crate::cockpit::Cockpit;
use crate::fill;
use crate::ids;
use crate::page;
use crate::segmented::{Segment, segmented};
use crate::status::name_of;
use crate::tokens::usage::{BAR, MOST_ROWS};
use crate::tokens::{Type, size, space, width};
use crate::widgets::section_label;

const WEEK: u32 = 7;
const MONTH: u32 = 30;
const CENTS: f64 = 100.;
const HALF: RangeInclusive<f32> = 0.45..=0.55;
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
    say::usage::dollars(figures::money(cents as f64 / CENTS)).into()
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

fn row(
    (list, has_bars): (&'static str, bool),
    at: usize,
    line: Line,
    sum: u64,
    cx: &App,
) -> AnyElement {
    let theme = cx.theme();
    let share = line.cents as f32 / sum.max(1) as f32;
    let ink = match at {
        0 => theme.foreground,
        _ => theme.muted_foreground,
    };
    let told = SharedString::from(say::usage::share_of_all(percent(share)));
    v_flex()
        .id(ids::usage_row(list, line.key))
        .w_full()
        .min_h(size::ROW)
        .justify_center()
        .when(has_bars, |row| row.min_h(size::ROW_XL).gap(space::S1))
        .tooltip(move |window, cx| Tooltip::new(told.clone()).build(window, cx))
        .child(
            h_flex()
                .w_full()
                .gap(space::S3)
                .type_body()
                .child(div().flex_1().min_w_0().truncate().child(line.name))
                .child(
                    div()
                        .flex_none()
                        .min_w(width::TAG)
                        .tabular()
                        .text_right()
                        .when(!has_bars, |sum| sum.text_color(theme.muted_foreground))
                        .child(price(line.cents)),
                ),
        )
        .when(has_bars, |row| row.child(bar(share, ink, cx)))
        .test_support()
        .into_any_element()
}

fn list(
    id: &'static str,
    title: &'static str,
    (lines, has_bars): (Vec<Line>, bool),
    sum: u64,
    cx: &App,
) -> Div {
    let rows = lines.into_iter().enumerate();
    let rows = rows.map(|(at, line)| row((id, has_bars), at, line, sum, cx));
    v_flex()
        .w_full()
        .gap(space::S1)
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

fn headline(sum: u64, days: u32, first: Option<(&str, u64)>, cx: &App) -> Div {
    let whole = match days {
        WEEK => say::usage::of_the_week(price(sum)),
        _ => say::usage::of_the_month(price(sum)),
    };
    let went = first
        .filter(|(_, cents)| *cents < sum)
        .map(|(name, cents)| {
            let share = cents as f32 / sum.max(1) as f32;
            match share {
                share if HALF.contains(&share) => say::usage::half_went_to(name),
                share if share > *HALF.end() => say::usage::more_than_half_went_to(name),
                _ => say::usage::most_went_to(name),
            }
        });
    let quiet = cx.theme().muted_foreground;
    h_flex()
        .w_full()
        .flex_wrap()
        .gap_x(space::S2)
        .type_display()
        .child(SharedString::from(whole))
        .children(went.map(|went| {
            div()
                .min_w_0()
                .text_color(quiet)
                .child(SharedString::from(went))
        }))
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
    let first = shares(all, known, 1).into_iter().next();
    let first = first.and_then(|share| Some((state.project(share.of?)?, share.cents)));
    let first = first.map(|(project, cents)| (project.name.as_str(), cents));
    let projects = (projects(all, cockpit), true);
    body.child(headline(sum, days, first, cx))
        .child(page::hint(say::usage::estimate(), cx))
        .child(list(PROJECTS, say::usage::projects(), projects, sum, cx))
        .child(list(
            MODELS,
            say::usage::models(),
            (models(all), false),
            sum,
            cx,
        ))
        .child(list(
            SESSIONS,
            say::usage::sessions(),
            (sessions(all, cockpit), false),
            sum,
            cx,
        ))
        .children(silent)
}

fn kept(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) -> Entity<Usage> {
    window.use_keyed_state(ids::SETTINGS_USAGE, cx, |_, cx| {
        Usage::of(cockpit, WEEK, cx)
    })
}

pub(super) fn is_counted(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) -> bool {
    !matches!(kept(cockpit, window, cx).read(cx).read, Read::Counting)
}

pub(super) fn usage(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) -> Isle {
    let state = kept(cockpit, window, cx);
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
        .pt(space::S2)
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
    let said = named_in_words(&[
        say::usage::usage,
        say::usage::projects,
        say::usage::models,
        say::usage::sessions,
        say::usage::estimate,
    ]);
    Isle::whole(Chapter::Usage, said, body)
}
