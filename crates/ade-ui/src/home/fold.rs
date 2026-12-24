use std::time::Instant;

use ade_core::TaskSession;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Entity, Role, SharedString, TestSupportExt, Window, div};

use super::turn::goes_on;
use crate::focus::Keyboard as _;
use crate::ids;
use crate::motion::{self, Reveal};
use crate::steps::list;
use crate::tokens::{Type, radius, space};

const SHOW: &str = "Show tasks";
const HIDE: &str = "Hide tasks";

#[derive(Clone, Copy, Default)]
pub(super) struct Fold {
    open: bool,
    since: Option<Instant>,
}

pub(super) struct Steps {
    state: Entity<Fold>,
    fold: Fold,
}

impl Steps {
    pub(super) fn of(session: &TaskSession, window: &mut Window, cx: &mut App) -> Self {
        let state = window.use_keyed_state(ids::home_steps(session.id), cx, |_, _| Fold::default());
        let fold = *state.read(cx);
        Self { state, fold }
    }

    pub(super) fn unfolded(&self, session: &TaskSession, window: &Window, cx: &App) -> bool {
        self.reveal(session, window, cx).shown()
    }

    pub(super) fn is_open(&self) -> bool {
        self.fold.open
    }

    fn reveal(&self, session: &TaskSession, window: &Window, cx: &App) -> Reveal {
        let id = ids::home_steps(session.id);
        goes_on(self.fold.since, window, cx);
        Reveal::new(&id, self.fold.open, self.fold.since, window, cx)
    }

    pub(super) fn toggle(&self, session: &TaskSession, stop: bool, cx: &App) -> AnyElement {
        let progress = session.task_progress();
        let (state, told) = (self.state.clone(), self.state.clone());
        let open = self.fold.open;
        let (quiet, bright) = (cx.theme().muted_foreground, cx.theme().foreground);
        h_flex()
            .id(ids::home_steps(session.id))
            .flex_none()
            .gap(space::S1)
            .px(space::S1)
            .mx(-space::S1)
            .rounded(radius::MD)
            .cursor_pointer()
            .role(Role::Button)
            .aria_label(if open { HIDE } else { SHOW })
            .aria_expanded(open)
            .when(stop, |toggle| toggle.keyboard_stop(cx))
            .type_meta()
            .tabular()
            .text_color(quiet)
            .hover(move |toggle| toggle.text_color(bright))
            .tooltip(move |window, cx| {
                let open = told.read(cx).open;
                Tooltip::new(if open { HIDE } else { SHOW }).build(window, cx)
            })
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                let at = motion::now(cx);
                state.update(cx, |fold, cx| {
                    let open = !fold.open;
                    *fold = Fold {
                        open,
                        since: Some(motion::turned_at(open, fold.since, at)),
                    };
                    cx.notify();
                });
            })
            .child(SharedString::from(format!(
                "{}/{}",
                progress.done, progress.total
            )))
            .test_support()
            .into_any_element()
    }

    pub(super) fn body(
        &self,
        session: &TaskSession,
        window: &Window,
        cx: &App,
    ) -> Option<AnyElement> {
        let reveal = self.reveal(session, window, cx);
        reveal.shown().then(|| {
            reveal.wrap(
                div()
                    .id(ids::home_steps_list(session.id))
                    .w_full()
                    .pb(space::S3)
                    .child(list(&session.tasks, cx))
                    .test_support(),
            )
        })
    }
}
