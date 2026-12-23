use ade_core::{AgentStatus, SessionId, TaskSession, time};
use chrono::{DateTime, Utc};
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, ElementId, Entity, Hsla, SharedString, TestSupportExt, Window, div,
};

use super::fold::Steps;
use super::keys::{Acts, Keys, Spot};
use super::leaf::{Leaf, note, progress_rule};
use super::{Entry, section_ink};
use crate::cockpit::{Cockpit, HomeKey};
use crate::fill;
use crate::format::age;
use crate::lazy::{Lazy, lazy};
use crate::motion::hover_fill;
use crate::signal::Flag;
use crate::status::status_label;
use crate::steps::{glide, share};
use crate::tokens::{Type, face, leaf as paper, radius, size, space, width};
use crate::widgets::{ROW_GROUP, diff_stat, still_mark};
use crate::words::Words as _;
use crate::{ids, session_menu, trouble};

const PLACE: &str = "home";
const ANSWER: &str = "Answer";
const REVIEW: &str = "Review";
const OPEN: &str = "Open";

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

pub(super) fn quiet_text(text: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .child(text.into())
}

pub(super) fn headed(title: &str) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .truncate()
        .type_title()
        .child(SharedString::from(title.to_owned()))
}

pub(super) fn beside(section: Option<(&'static str, Hsla)>, place: Option<&str>, cx: &App) -> Div {
    let head = size::HEADLINE;
    v_flex()
        .w_full()
        .items_end()
        .child(match section {
            Some((title, ink)) => note(title, face::TITLE, head, ink),
            None => div().h(head),
        })
        .children(place.map(|place| {
            note(
                place.to_owned(),
                face::LIVING,
                size::LIVING_LINE,
                cx.theme().muted_foreground,
            )
        }))
}

fn doing(session: &TaskSession) -> Option<(String, bool)> {
    let waiting = session.agent_status == AgentStatus::NeedsYou;
    if let Some(told) = trouble::line(session, time::now()) {
        return Some((told, !session.waits_for_time(time::now())));
    }
    if let Some(asked) = session.attention.as_deref().filter(|_| waiting) {
        return Some((asked.to_owned(), true));
    }
    session
        .activity
        .as_deref()
        .filter(|activity| !activity.eq_ignore_ascii_case(status_label(session.agent_status)))
        .or(Some(session.prompt.as_str()))
        .and_then(|text| text.lines().map(str::trim).find(|line| !line.is_empty()))
        .map(|text| (text.to_owned(), false))
}

fn living(session: &TaskSession, place: Option<&str>, cx: &App) -> Div {
    let theme = cx.theme();
    let quiet = theme.muted_foreground;
    let failed = Flag::of(session)
        .filter(|flag| *flag == Flag::ChecksFailed)
        .map(|flag| {
            div()
                .flex_none()
                .text_color(flag.color(cx))
                .child(flag.word())
        });
    let said = doing(session).map(|(text, asked)| {
        div()
            .min_w_0()
            .truncate()
            .when(asked, |text| text.text_color(theme.foreground))
            .child(SharedString::from(text))
    });
    h_flex()
        .w_full()
        .min_w_0()
        .gap(space::S3)
        .type_living()
        .text_color(theme.muted_foreground)
        .children(place.map(|place| {
            div()
                .flex_none()
                .text_color(fill::idle(cx))
                .group_hover(ROW_GROUP, move |place| place.text_color(quiet))
                .child(SharedString::from(place.to_owned()))
        }))
        .children(failed)
        .children(said)
}

fn action(
    cockpit: &Entity<Cockpit>,
    session: &TaskSession,
    stop: bool,
    now: DateTime<Utc>,
    cx: &App,
) -> AnyElement {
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
            .offered(fill::waiting(cx), cx)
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
        None => {
            let age = age(session.updated_at, now);
            return quiet_text(age.clone(), cx)
                .tabular()
                .test_text(age)
                .into_any_element();
        }
    };
    button
        .tab_stop(stop)
        .min_w(paper::ACTION)
        .into_any_element()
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
        .ml(-space::S3)
        .pl(space::S3)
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
    let place = entry.project.as_ref().map(|project| project.name.as_str());
    let working = entry.section == HomeKey::Working;
    let line = v_flex().id(ids::session_menu(PLACE, id));
    let line = keys.walkable(line, spot, session.title.clone().into(), press, cx);
    let diff = session.diff;
    let title = h_flex()
        .relative()
        .w_full()
        .h(size::HEADLINE)
        .gap(space::S3)
        .child(headed(&session.title))
        .children(working.then(|| still_mark(session.agent, session.agent_status, 0.0, cx)))
        .child(
            div()
                .flex_none()
                .child(action(cockpit, session, here, now, cx)),
        );
    let facts = h_flex()
        .w_full()
        .gap(space::S4)
        .child(living(session, place.filter(|_| !leaf.annotated()), cx).flex_1())
        .children(toggle)
        .child(
            h_flex()
                .flex_none()
                .w(width::LANE_DIFF)
                .justify_end()
                .children((diff.files > 0).then(|| diff_stat(diff.added, diff.removed, false, cx))),
        );
    let more = more_lane(cockpit, Some(id), PLACE, keys.acts(spot, window, cx));
    let ink = section_ink(entry.section, cx);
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
    let notes = beside(section.map(|title| (title, ink)), place, cx).pt(paper::ENTRY);
    leaf.row(
        Some(notes),
        v_flex()
            .w_full()
            .child(frame)
            .child(progress_rule(shown, working, cx)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(status: AgentStatus) -> TaskSession {
        TaskSession::new("Idempotency keys", "Add idempotency keys\nto POST", "/work")
            .with_agent_status(status)
    }

    #[test]
    fn a_waiting_row_says_what_was_asked() {
        let mut waiting = session(AgentStatus::NeedsYou);
        waiting.activity = Some("Running npm install".to_owned());
        waiting.attention = Some("Allow Bash: npm install".to_owned());
        assert_eq!(
            doing(&waiting),
            Some(("Allow Bash: npm install".to_owned(), true))
        );
    }

    #[test]
    fn a_row_never_repeats_the_title_of_its_section() {
        let mut ready = session(AgentStatus::ReadyForReview);
        ready.activity = Some("Ready for review".to_owned());
        assert_eq!(
            doing(&ready),
            Some(("Add idempotency keys".to_owned(), false))
        );
        ready.activity = Some("All 42 tests pass".to_owned());
        assert_eq!(doing(&ready), Some(("All 42 tests pass".to_owned(), false)));
    }
}
