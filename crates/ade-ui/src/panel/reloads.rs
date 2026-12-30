use ade_core::SessionId;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, SharedString, div};

use super::Panel;
use crate::cockpit::Reload;
use crate::ids;
use crate::tokens::{Type, press, size, space};
use crate::widgets::inline_icon;
use crate::words::Words as _;

struct Way {
    id: &'static str,
    icon: IconName,
    label: &'static str,
    how: Reload,
}

fn button(panel: &Panel, session: SessionId, way: Way, cx: &App) -> Button {
    let cockpit = panel.cockpit.clone();
    Button::new(way.id)
        .flex_none()
        .icon(inline_icon(way.icon))
        .label(way.label)
        .word(cx.theme().muted_foreground, cx)
        .on_click(move |_, _, cx| {
            cockpit.update(cx, |cockpit, cx| cockpit.reload(session, way.how, cx));
        })
}

pub(super) fn reloads(panel: &Panel, session: SessionId, cx: &App) -> Option<AnyElement> {
    let cockpit = panel.cockpit.read(cx);
    if !cockpit.runs_flutter(session, cx) {
        return None;
    }
    let on = cockpit.chosen_device(session, cx);
    let on = SharedString::from(on.map(|on| on.name.clone()).unwrap_or_default());
    let hot = Way {
        id: ids::PREVIEW_RELOAD,
        icon: IconName::Zap,
        label: say::wired::hot_reload(),
        how: Reload::Hot,
    };
    let whole = Way {
        id: ids::PREVIEW_RESTART,
        icon: IconName::RotateCw,
        label: say::wired::hot_restart(),
        how: Reload::Restart,
    };
    let row = h_flex()
        .flex_none()
        .w_full()
        .h(size::ROW_LG)
        .px(space::S5)
        .gap(space::S1)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .type_meta()
                .text_color(cx.theme().muted_foreground)
                .child(on),
        )
        .child(button(panel, session, hot, cx))
        .child(button(panel, session, whole, cx).mr(-press::PAD));
    Some(row.into_any_element())
}
