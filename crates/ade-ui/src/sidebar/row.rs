use std::sync::Arc;

use ade_core::{GateStatus, SessionId, TaskSession, time};
use chrono::{DateTime, Utc};
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Entity, Hsla, Pixels, SharedString, TestSupportExt, Window, div,
};

use super::Sidebar;
use super::keys::Spot;
use crate::cockpit::{Cockpit, is_moving};
use crate::fill;
use crate::format::{age, tokens};
use crate::lazy::lazy;
use crate::signal::{Flag, mark};
use crate::surface::pointed_row;
use crate::tokens::{Type, mix, size, space, toc};
use crate::widgets::ROW_GROUP;
use crate::{ids, session_menu, trouble};

const PLACE: &str = "sidebar";

pub(super) fn height(session: &TaskSession) -> Pixels {
    if is_moving(session) {
        size::ROW_TWO
    } else {
        size::ROW
    }
}

fn progress(session: &TaskSession) -> String {
    let mut parts = Vec::new();
    let steps = session.task_progress();
    if steps.total > 0 {
        parts.push(format!("{}/{}", steps.done, steps.total));
    }
    let diff = session.diff;
    let lines: Vec<String> = [("+", diff.added), ("−", diff.removed)]
        .into_iter()
        .filter(|(_, count)| *count > 0)
        .map(|(sign, count)| format!("{sign}{}", tokens(u64::from(count))))
        .collect();
    if !lines.is_empty() {
        parts.push(lines.join(" "));
    }
    parts.join(" · ")
}

fn caption(session: &TaskSession, place: Option<String>, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let line = h_flex()
        .min_w_0()
        .pl(size::ICON + space::S2)
        .type_caption()
        .text_color(theme.muted_foreground);
    let id = session.id;
    let place = place.map(SharedString::from);
    let now = time::now();
    let asks = Flag::of(session) == Some(Flag::NeedsYou);
    if asks || session.waits_for_time(now) {
        let told = trouble::line(session, now)
            .or_else(|| session.attention.clone())
            .unwrap_or_else(|| Flag::NeedsYou.word().to_owned());
        return line
            .id(ids::sidebar_waiting(id))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .when(asks, |told| told.text_color(fill::waiting(cx)))
                    .child(SharedString::from(told)),
            )
            .test_support()
            .into_any_element();
    }
    if session.gate_status == GateStatus::Failed || Flag::of(session) == Some(Flag::ChecksFailed) {
        return line
            .id(ids::sidebar_checks(id))
            .child(
                div()
                    .flex_none()
                    .text_color(theme.danger)
                    .child(Flag::ChecksFailed.word()),
            )
            .children(place.map(|place| {
                div()
                    .min_w_0()
                    .truncate()
                    .child(SharedString::from(format!(" · {place}")))
            }))
            .test_support()
            .into_any_element();
    }
    let done = progress(session);
    let joined = if place.is_some() && !done.is_empty() {
        format!(" · {done}")
    } else {
        done
    };
    line.children(place.map(|place| div().min_w_0().truncate().child(place)))
        .child(div().flex_none().child(SharedString::from(joined)))
        .into_any_element()
}

impl Sidebar {
    pub(super) fn late_row(
        &self,
        session: &Arc<TaskSession>,
        selected: bool,
        now: DateTime<Utc>,
        cx: &Context<Self>,
    ) -> AnyElement {
        let here = self.walk.is_here(Spot::Session(session.id));
        let (sidebar, session) = (cx.entity(), Arc::clone(session));
        lazy(height(&session), here, move |window, cx| {
            sidebar.update(cx, |sidebar, cx| {
                sidebar.session_row(&session, selected, now, window, cx)
            })
        })
        .into_any_element()
    }

    fn moves(&self, id: SessionId, cx: &App) -> bool {
        self.cockpit.read(cx).shown_session() != Some(id)
    }

    fn point_at(&mut self, id: SessionId, on: bool, cx: &mut Context<Self>) {
        self.light_its_line(id, on, cx);
        if on && self.pointed != Some(id) {
            self.pointed = Some(id);
            cx.notify();
        }
    }

    fn session_row(
        &mut self,
        session: &Arc<TaskSession>,
        selected: bool,
        now: DateTime<Utc>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = session.id;
        let moving = is_moving(session);
        let spot = Spot::Session(id);
        let near = self.walk.is_here(spot) && self.walk.holds(window, cx);
        let sidebar = cx.entity();
        let pointed = move |on: bool, cx: &mut App| {
            sidebar.update(cx, |view, cx| view.point_at(id, on, cx));
        };
        let row = pointed_row(ids::sidebar_session(id), selected, pointed, window, cx);
        if near {
            self.pointed = Some(id);
        }
        let acts = self.pointed == Some(id);
        let under = match selected {
            true => fill::hover(cx),
            false => mix(cx.theme().background, fill::hover(cx), toc::HOVERED),
        };
        let actions = trailing(&self.cockpit, session, moving, (near, acts), under, now, cx);
        let theme = cx.theme();
        let place = self
            .cockpit
            .read(cx)
            .state()
            .project_of(session)
            .map(|project| project.name.clone());
        let asks = Flag::of(session) == Some(Flag::NeedsYou);
        let lit = selected || moving || Flag::of(session) == Some(Flag::Ready);
        let title = h_flex()
            .w_full()
            .min_w_0()
            .gap(space::S2)
            .type_meta()
            .text_color(if lit {
                theme.foreground
            } else {
                theme.muted_foreground
            })
            .map(|title| match (selected, asks) {
                (true, _) => title.font_semibold(),
                (false, true) => title.font_medium(),
                (false, false) => title,
            })
            .child(mark(session, selected, self.moves(id, cx), PLACE, cx))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(SharedString::from(session.title.clone())),
            )
            .child(actions);
        let menu = session_menu::menu(&self.cockpit, id);
        let title_said = SharedString::from(session.title.clone());
        self.walkable(row, spot, title_said, cx)
            .group(ROW_GROUP)
            .h(height(session))
            .pr(space::S2)
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .child(title)
                    .when(moving, |body| body.child(caption(session, place, cx))),
            )
            .test_support()
            .map(|row| self.walk.stop(spot, row))
            .context_menu(menu)
            .occlude(true)
            .into_any_element()
    }
}

fn trailing(
    cockpit: &Entity<Cockpit>,
    session: &TaskSession,
    moving: bool,
    (near, acts): (bool, bool),
    under: Hsla,
    now: DateTime<Utc>,
    cx: &App,
) -> Div {
    let more = acts.then(|| {
        session_menu::more(cockpit, session.id, PLACE)
            .absolute()
            .top_0()
            .right_0()
            .bottom_0()
            .items_center()
            .pl(space::S1)
            .bg(under)
            .when(!near, |more| {
                more.invisible()
                    .group_hover(ROW_GROUP, |more| more.visible())
            })
    });
    h_flex()
        .relative()
        .flex_none()
        .justify_end()
        .h(size::KEY)
        .map(|slot| {
            if moving {
                return slot.w(Pixels::ZERO);
            }
            let said = SharedString::from(age(session.updated_at, now));
            slot.min_w(size::KEY).child(
                div()
                    .type_caption()
                    .text_color(cx.theme().muted_foreground)
                    .when(near, |age| age.invisible())
                    .group_hover(ROW_GROUP, |age| age.invisible())
                    .child(said.clone())
                    .test_text(said),
            )
        })
        .children(more)
}

#[cfg(test)]
mod tests {
    use ade_core::{DiffStat, SessionTask, TaskState};

    use super::*;

    #[test]
    fn the_second_line_counts_steps_and_changed_lines() {
        let mut session = TaskSession::new("Biometric unlock", "", "/work/harbor_app");
        assert_eq!(progress(&session), "");
        let mut done = SessionTask::new("Add a port");
        done.state = TaskState::Done;
        session.tasks = vec![done, SessionTask::new("Cover it with tests")];
        assert_eq!(progress(&session), "1/2");
        session.diff = DiffStat {
            added: 1_240,
            removed: 4,
            files: 3,
        };
        assert_eq!(progress(&session), "1/2 · +1.2k −4");
        session.diff.removed = 0;
        assert_eq!(progress(&session), "1/2 · +1.2k");
    }
}
