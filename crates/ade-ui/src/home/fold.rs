use std::time::Instant;

use ade_core::TaskSession;
use gpui_kit::assets::IconName;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Entity, Role, TestSupportExt, Window, div};

use crate::fill;
use crate::focus::Keyboard as _;
use crate::ids;
use crate::motion::{self, Reveal};
use crate::steps::{figures, glide, meter, rail};
use crate::tokens::{Type, radius, space};
use crate::widgets::inline_icon;

const SHOW: &str = "Show the steps";
const HIDE: &str = "Hide the steps";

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

    pub(super) fn toggle(
        &self,
        session: &TaskSession,
        drawn: bool,
        stop: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let progress = session.task_progress();
        let shown = glide(ids::task_meter(session.id), progress, window, cx);
        let state = self.state.clone();
        let open = self.fold.open;
        h_flex()
            .id(ids::home_steps(session.id))
            .flex_none()
            .gap(space::S1)
            .px(space::S1)
            .rounded(radius::MD)
            .cursor_pointer()
            .role(Role::Button)
            .aria_label(if open { HIDE } else { SHOW })
            .aria_expanded(open)
            .when(stop, |toggle| toggle.keyboard_stop(cx))
            .type_meta()
            .text_color(cx.theme().muted_foreground)
            .hover(|toggle| toggle.bg(fill::selected(cx)))
            .tooltip(move |window, cx| {
                Tooltip::new(if open { HIDE } else { SHOW }).build(window, cx)
            })
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                let at = motion::now(cx);
                state.update(cx, |fold, cx| {
                    *fold = Fold {
                        open: !fold.open,
                        since: Some(at),
                    };
                    cx.notify();
                });
            })
            .map(|toggle| {
                if drawn {
                    toggle.child(meter(shown, progress, cx))
                } else {
                    toggle.child(figures(progress))
                }
            })
            .child(inline_icon(if open {
                IconName::ChevronDown
            } else {
                IconName::ChevronRight
            }))
            .test_support()
            .into_any_element()
    }

    pub(super) fn body(
        &self,
        session: &TaskSession,
        window: &Window,
        cx: &App,
    ) -> Option<AnyElement> {
        let reveal = Reveal::new(
            &ids::home_steps(session.id),
            self.fold.open,
            self.fold.since,
            window,
            cx,
        );
        reveal.shown().then(|| {
            reveal.wrap(
                div()
                    .id(ids::home_steps_list(session.id))
                    .w_full()
                    .px(space::CARD)
                    .pb(space::S3)
                    .child(rail(&session.tasks, session.activity.as_deref(), cx))
                    .test_support(),
            )
        })
    }
}
