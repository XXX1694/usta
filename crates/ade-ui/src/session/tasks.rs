use ade_core::TaskSession;
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Role, TestSupportExt, Window, div};

use super::SessionView;
use crate::fill;
use crate::focus::Keyboard as _;
use crate::ids;
use crate::steps::{glide, meter, rail};
use crate::theme::layout;
use crate::tokens::{radius, size, space};
use crate::widgets::{inline_icon, row_icon};

const TITLE: &str = "Tasks";

pub(super) fn checklist(
    session: &TaskSession,
    open: bool,
    window: &mut Window,
    cx: &mut Context<SessionView>,
) -> Option<AnyElement> {
    if session.tasks.is_empty() {
        return None;
    }
    let progress = session.task_progress();
    let shown = glide(ids::task_meter(session.id), progress, window, cx);
    let theme = cx.theme();
    let doing = session
        .activity
        .as_deref()
        .filter(|_| !session.waits_for_subagents);
    let list = v_flex()
        .w_full()
        .mt(space::S3)
        .rounded(radius::LG)
        .border_1()
        .border_color(theme.border)
        .bg(fill::card(cx))
        .child(
            h_flex()
                .id(ids::TASKS_TOGGLE)
                .role(Role::Button)
                .aria_label(TITLE)
                .aria_expanded(open)
                .keyboard_stop(cx)
                .rounded(radius::LG - layout::HAIRLINE)
                .h(size::ROW_XL)
                .px(space::CARD)
                .gap(space::S2)
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| this.toggle_tasks(cx)))
                .child(row_icon(IconName::ListChecks).text_color(theme.muted_foreground))
                .child(div().font_medium().child(TITLE))
                .child(div().flex_1())
                .child(meter(shown, progress, cx))
                .child(
                    inline_icon(if open {
                        IconName::ChevronDown
                    } else {
                        IconName::ChevronRight
                    })
                    .text_color(theme.muted_foreground),
                )
                .test_support(),
        )
        .when(open, |list| {
            list.child(
                v_flex()
                    .id(ids::TASKS_LIST)
                    .px(space::CARD)
                    .pb(space::S2)
                    .child(rail(&session.tasks, doing, cx))
                    .test_support(),
            )
        });
    Some(list.into_any_element())
}
