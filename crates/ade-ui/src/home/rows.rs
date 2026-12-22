use ade_core::{AgentStatus, Project, SessionId, TaskSession};
use chrono::{DateTime, Utc};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, ElementId, Entity, Pixels, SharedString, Stateful, TestSupportExt,
    Window, div,
};

use super::Entry;
use super::fold::Steps;
use super::keys::{Keys, Spot};
use crate::brands::stack_mark;
use crate::cockpit::Cockpit;
use crate::fill;
use crate::format::age;
use crate::motion::hover_fill;
use crate::signal::{Flag, mark};
use crate::status::status_label;
use crate::tokens::{Type, size, space, width};
use crate::widgets::{ROW_GROUP, diff_stat};
use crate::{ids, session_menu};

const PLACE: &str = "home";
const ANSWER: &str = "Answer";
const REVIEW: &str = "Review";
const OPEN: &str = "Open";
const SEPARATOR: &str = " · ";

pub(super) fn lane(wide: Pixels) -> Div {
    h_flex().flex_none().w(wide).justify_end()
}

pub(super) fn more_lane(
    cockpit: &Entity<Cockpit>,
    id: Option<SessionId>,
    place: &'static str,
    near: bool,
) -> Div {
    h_flex()
        .flex_none()
        .w(size::KEY)
        .ml(-space::S2)
        .children(id.map(|id| {
            session_menu::more(cockpit, id, place).when(!near, |more| {
                more.invisible()
                    .group_hover(ROW_GROUP, |more| more.visible())
            })
        }))
}

pub(super) fn quiet_text(text: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .child(text.into())
}

pub(super) fn two_lines(title: &str, below: impl IntoElement) -> Div {
    v_flex()
        .flex_1()
        .min_w_0()
        .child(
            div()
                .w_full()
                .truncate()
                .type_body()
                .font_medium()
                .child(SharedString::from(title.to_owned())),
        )
        .child(below)
}

fn doing(session: &TaskSession) -> Option<(String, bool)> {
    let waiting = session.agent_status == AgentStatus::NeedsYou;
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

fn placed(project: &Project, cx: &App) -> AnyElement {
    h_flex()
        .flex_none()
        .gap(space::S1)
        .child(stack_mark(project.stack.as_deref(), size::ICON_SM, cx))
        .child(
            div()
                .max_w(width::FIELD)
                .truncate()
                .child(SharedString::from(project.name.clone())),
        )
        .into_any_element()
}

fn place_line(session: &TaskSession, project: Option<&Project>, cx: &App) -> Div {
    let theme = cx.theme();
    let project = project.map(|project| placed(project, cx));
    let failed = Flag::of(session)
        .filter(|flag| *flag == Flag::ChecksFailed)
        .map(|flag| {
            div()
                .flex_none()
                .text_color(flag.color(cx))
                .child(flag.word())
                .into_any_element()
        });
    let doing = doing(session).map(|(text, asked)| {
        div()
            .min_w_0()
            .truncate()
            .when(asked, |text| text.text_color(theme.foreground))
            .child(SharedString::from(text))
            .into_any_element()
    });
    h_flex()
        .w_full()
        .min_w_0()
        .type_meta()
        .text_color(theme.muted_foreground)
        .children(
            [project, failed, doing]
                .into_iter()
                .flatten()
                .enumerate()
                .flat_map(|(at, part)| {
                    let before =
                        (at > 0).then(|| div().flex_none().child(SEPARATOR).into_any_element());
                    before.into_iter().chain([part])
                }),
        )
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
    match Flag::of(session) {
        Some(Flag::NeedsYou) => Button::new(ids::home_answer(id))
            .warning()
            .label(ANSWER)
            .tab_stop(stop)
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                target.update(cx, |cockpit, cx| cockpit.open_session(id, cx));
            })
            .into_any_element(),
        Some(Flag::Ready) => Button::new(ids::home_review(id))
            .outline()
            .label(REVIEW)
            .tab_stop(stop)
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                target.update(cx, |cockpit, cx| cockpit.review_session(id, cx));
            })
            .into_any_element(),
        Some(Flag::ChecksFailed | Flag::Stopped) => Button::new(ids::home_answer(id))
            .outline()
            .label(OPEN)
            .tab_stop(stop)
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                target.update(cx, |cockpit, cx| cockpit.open_session(id, cx));
            })
            .into_any_element(),
        None => quiet_text(age(session.updated_at, now), cx).into_any_element(),
    }
}

pub(super) fn session_row(
    cockpit: &Entity<Cockpit>,
    entry: &Entry,
    keys: &Keys,
    roomy: bool,
    now: DateTime<Utc>,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let session = &entry.session;
    let id = session.id;
    let spot = Spot::Session(id);
    let (here, near) = (keys.is_here(spot, cx), keys.is_near(spot, window, cx));
    let hovered = ElementId::from((ids::home_card(id), entry.section.title()));
    let (shown, track) = hover_fill(&hovered, fill::hover(cx), window, cx);
    let steps = Steps::of(session, window, cx);
    let toggle =
        (session.task_progress().total > 0).then(|| steps.toggle(session, roomy, here, window, cx));
    let rail = steps.body(session, window, cx);
    let (open, entered) = (cockpit.clone(), cockpit.clone());
    let press = move |_: &mut Window, cx: &mut App| {
        entered.update(cx, |cockpit, cx| cockpit.open_session(id, cx));
    };
    let line = h_flex().id(ids::session_menu(PLACE, id));
    let line = keys.walkable(line, spot, session.title.clone().into(), press, cx);
    v_flex()
        .id(ids::home_card(id))
        .group(ROW_GROUP)
        .w_full()
        .cursor_pointer()
        .bg(shown)
        .on_hover(track)
        .on_click(move |_, _, cx| open.update(cx, |cockpit, cx| cockpit.open_session(id, cx)))
        .child(
            line.h(size::ROW_INBOX)
                .pl(space::CARD)
                .pr(space::S3)
                .gap(space::S4)
                .child(
                    h_flex()
                        .flex_1()
                        .min_w_0()
                        .gap(space::S2)
                        .child(mark(session, false, PLACE, cx))
                        .child(two_lines(
                            &session.title,
                            place_line(session, entry.project.as_deref(), cx),
                        )),
                )
                .child(
                    lane(if roomy {
                        width::LANE_STEPS
                    } else {
                        width::LANE_COUNT
                    })
                    .justify_start()
                    .children(toggle),
                )
                .child(lane(width::LANE_DIFF).when(session.diff.files > 0, |lane| {
                    lane.child(diff_stat(
                        session.diff.added,
                        session.diff.removed,
                        false,
                        cx,
                    ))
                }))
                .child(lane(width::LANE_ACTION).child(action(cockpit, session, here, now, cx)))
                .child(more_lane(cockpit, Some(id), "home", near))
                .test_support()
                .map(|line| keys.stop(spot, line, cx))
                .context_menu(session_menu::menu(cockpit, id))
                .occlude(true),
        )
        .children(rail)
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
