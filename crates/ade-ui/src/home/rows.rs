use ade_core::{SessionId, TaskSession};
use chrono::{DateTime, Utc};
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, ElementId, Entity, SharedString, TestSupportExt, Window, div, relative,
};

use super::fold::Steps;
use super::keys::{Acts, Keys, Spot};
use super::leaf::{Leaf, note};
use super::{Entry, PLACE};
use crate::cockpit::{Cockpit, HomeKey};
use crate::fill;
use crate::format::age;
use crate::lazy::{Lazy, lazy};
use crate::motion::hover_fill;
use crate::signal::{Flag, Told, mark, spoken};
use crate::steps::{glide, share};
use crate::theme::layout;
use crate::tokens::{Type, face, home, leaf as paper, radius, size, space};
use crate::widgets::{ROW_GROUP, diff_stat};
use crate::words::Words as _;
use crate::{ids, session_menu};

const ANSWER: &str = "Answer";
const REVIEW: &str = "Review";
const OPEN: &str = "Open";
const JUST_NOW: &str = "now";

pub(super) fn more_lane(
    cockpit: &Entity<Cockpit>,
    id: Option<SessionId>,
    place: &'static str,
    acts: Acts,
) -> Option<Div> {
    let near = acts == Acts::Shown;
    let id = id.filter(|_| acts != Acts::Unasked)?;
    let lane = h_flex()
        .absolute()
        .top(paper::ENTRY)
        .right(-paper::REACH + space::S0_5)
        .h(size::HEADLINE)
        .child(session_menu::more(cockpit, id, place).when(!near, |more| {
            more.invisible()
                .group_hover(ROW_GROUP, |more| more.visible())
        }));
    Some(lane)
}

pub(super) fn headed(title: &str) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .truncate()
        .type_title()
        .child(SharedString::from(title.to_owned()))
}

fn beside(section: Option<&'static str>, place: Option<&str>, cx: &App) -> Div {
    let head = size::HEADLINE;
    v_flex()
        .w_full()
        .items_end()
        .pr(space::S3)
        .child(match section {
            Some(title) => note(title, face::TITLE, head, fill::soft(cx)),
            None => div().h(head),
        })
        .children(place.map(|place| {
            note(
                place.to_owned(),
                face::LIVING,
                size::LIVING_LINE,
                fill::idle(cx),
            )
        }))
}

pub(super) fn first_of(prompt: &str) -> Option<SharedString> {
    let mut lines = prompt.lines().map(str::trim);
    let first = lines.find(|line| !line.is_empty())?;
    Some(SharedString::from(first.to_owned()))
}

fn living(session: &TaskSession, told: &Told, places: bool, cx: &App) -> Div {
    let theme = cx.theme();
    let asks = Flag::of(session) == Some(Flag::NeedsYou);
    let said = told.line.clone().or_else(|| first_of(&session.prompt));
    let place = told.place.clone().filter(|_| places);
    h_flex()
        .w_full()
        .min_w_0()
        .gap(space::S3)
        .type_living()
        .text_color(theme.muted_foreground)
        .children(place.map(|place| div().flex_none().text_color(fill::idle(cx)).child(place)))
        .children(said.map(|said| {
            div()
                .min_w_0()
                .truncate()
                .when(asks, |said| said.text_color(theme.foreground))
                .child(said)
        }))
}

pub(super) fn when(session: &TaskSession, now: DateTime<Utc>) -> Option<SharedString> {
    let works = HomeKey::of(session) == HomeKey::Working;
    let since = session.turn_started_at.filter(|_| works);
    let said = age(since.unwrap_or(session.updated_at), now);
    (!works || said != JUST_NOW).then(|| SharedString::from(said))
}

pub(super) fn clock(session: &TaskSession, now: DateTime<Utc>, cx: &App) -> Option<AnyElement> {
    let said = when(session, now)?;
    let clock = div()
        .type_meta()
        .tabular()
        .text_color(fill::idle(cx))
        .child(said.clone())
        .test_text(said);
    Some(clock.into_any_element())
}

fn action(
    cockpit: &Entity<Cockpit>,
    session: &TaskSession,
    stop: bool,
    now: DateTime<Utc>,
    cx: &App,
) -> Option<AnyElement> {
    let id = session.id;
    let target = cockpit.clone();
    let ink = cx.theme().foreground;
    let open = move |cx: &mut App| {
        target.update(cx, |cockpit, cx| cockpit.open_session(id, cx));
    };
    let reviewer = cockpit.clone();
    let button = match Flag::of(session) {
        Some(Flag::NeedsYou) => Button::new(ids::home_answer(id))
            .label(if session.trouble.is_some() {
                OPEN
            } else {
                ANSWER
            })
            .offered(ink, cx)
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                open(cx);
            }),
        Some(Flag::Ready) => Button::new(ids::home_review(id))
            .label(REVIEW)
            .offered(ink, cx)
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                reviewer.update(cx, |cockpit, cx| cockpit.review_session(id, cx));
            }),
        Some(Flag::ChecksFailed | Flag::Stopped) => Button::new(ids::home_answer(id))
            .label(OPEN)
            .offered(ink, cx)
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                open(cx);
            }),
        None => return clock(session, now, cx),
    };
    Some(
        button
            .tab_stop(stop)
            .min_w(paper::ACTION)
            .into_any_element(),
    )
}

pub(super) fn entry_frame(
    id: ElementId,
    keys: &Keys,
    spot: Spot,
    window: &mut Window,
    cx: &mut App,
) -> gpui_kit::Stateful<Div> {
    let (shown, track) = hover_fill(&id, fill::hover(cx).opacity(paper::HOVER), window, cx);
    let keys = keys.clone();
    v_flex()
        .id(id)
        .group(ROW_GROUP)
        .ml(-(home::SIGNS + space::S2))
        .pl(home::SIGNS + space::S2)
        .mr(-paper::REACH)
        .pr(paper::REACH)
        .rounded(radius::LG)
        .bg(shown)
        .on_hover(move |on, window, cx| {
            track(on, window, cx);
            if *on {
                keys.point_at(spot, cx);
            }
        })
}

pub(super) fn session_row(
    cockpit: &Entity<Cockpit>,
    (entry, section): (&Entry, Option<&'static str>),
    keys: &Keys,
    leaf: Leaf,
    now: DateTime<Utc>,
    window: &mut Window,
    cx: &mut App,
) -> Lazy {
    let steps = Steps::of(&entry.session, window, cx);
    let height = (!steps.unfolded(&entry.session, window, cx)).then_some(paper::HEIGHT);
    let here = keys.is_here(Spot::Session(entry.session.id), cx);
    let (cockpit, entry, keys) = (cockpit.clone(), entry.clone(), keys.clone());
    lazy(height, here, move |window, cx| {
        let row = Row {
            entry: &entry,
            section,
            steps: &steps,
        };
        whole_row(&cockpit, row, &keys, leaf, now, window, cx).into_any_element()
    })
}

fn rule(done: Option<f32>, cx: &App) -> Div {
    let theme = cx.theme();
    let alive = theme.ring.opacity(home::ALIVE);
    div()
        .w_full()
        .h(layout::HAIRLINE)
        .bg(theme.border)
        .children(done.map(|done| div().h_full().w(relative(done)).bg(alive)))
}

struct Row<'a> {
    entry: &'a Entry,
    section: Option<&'static str>,
    steps: &'a Steps,
}

fn whole_row(
    cockpit: &Entity<Cockpit>,
    row: Row<'_>,
    keys: &Keys,
    leaf: Leaf,
    now: DateTime<Utc>,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let Row {
        entry,
        section,
        steps,
    } = row;
    let session = &entry.session;
    let id = session.id;
    let spot = Spot::Session(id);
    let here = keys.is_here(spot, cx);
    let progress = session.task_progress();
    let shown = (progress.total > 0)
        .then(|| glide(ids::task_meter(id), progress, window, cx))
        .map(|shown| shown.max(share(progress).min(shown)));
    let toggle = (progress.total > 0).then(|| steps.toggle(session, here, cx));
    let rail = steps.body(session, window, cx);
    let (open, entered) = (cockpit.clone(), cockpit.clone());
    let press = move |_: &mut Window, cx: &mut App| {
        entered.update(cx, |cockpit, cx| cockpit.open_session(id, cx));
    };
    let told = Told::of(session, cockpit.read(cx).state(), now);
    let place = told.place.clone();
    let working = entry.section == HomeKey::Working;
    let line = v_flex().id(ids::session_menu(PLACE, id));
    let line = keys.walkable(line, spot, spoken(session), press, cx);
    let diff = session.diff;
    let acts = keys.acts(spot, window, cx);
    let sign = h_flex()
        .absolute()
        .left(-home::SIGNS)
        .h_full()
        .child(mark(session, false, false, PLACE, cx));
    let figures = (acts != Acts::Unasked || steps.is_open()).then(|| {
        let is_seen = acts == Acts::Shown || steps.is_open();
        let lines = (diff.files > 0).then(|| diff_stat(diff.added, diff.removed, false, cx));
        h_flex()
            .flex_none()
            .gap(space::S4)
            .when(!is_seen, |figures| {
                figures
                    .invisible()
                    .group_hover(ROW_GROUP, |figures| figures.visible())
            })
            .children(toggle)
            .children(lines)
    });
    let title = h_flex()
        .relative()
        .w_full()
        .h(size::HEADLINE)
        .gap(space::S4)
        .child(sign)
        .child(headed(&session.title))
        .children(figures)
        .children(
            action(cockpit, session, here, now, cx).map(|action| div().flex_none().child(action)),
        );
    let facts = living(session, &told, !leaf.annotated(), cx);
    let more = more_lane(cockpit, Some(id), PLACE, acts);
    let frame = entry_frame(ids::home_card(id), keys, spot, window, cx)
        .cursor_pointer()
        .on_click(move |_, _, cx| open.update(cx, |cockpit, cx| cockpit.open_session(id, cx)))
        .child(
            line.w_full()
                .py(paper::ENTRY)
                .child(title)
                .child(facts)
                .children(more)
                .test_support()
                .map(|line| keys.stop(spot, line, cx))
                .context_menu(session_menu::menu(cockpit, id))
                .occlude(true),
        )
        .children(rail)
        .test_support();
    let notes = beside(section, place.as_deref(), cx).pt(paper::ENTRY);
    leaf.row(
        Some(notes),
        v_flex()
            .w_full()
            .child(frame)
            .child(rule(shown.filter(|_| working), cx)),
    )
}
