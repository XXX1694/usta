use ade_core::{RowKind, ServerCall, TraceEvent};
use gpui_kit::assets::IconName;
use gpui_kit::component::h_flex;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{Div, ElementId, Hsla, Pixels, Role as Aria, SharedString, Stateful};

use crate::marks::tool_icon;
use crate::widgets::row_icon;

pub fn emblem(
    id: ElementId,
    icon: IconName,
    name: impl Into<SharedString>,
    line: Pixels,
    ink: Hsla,
) -> Stateful<Div> {
    let name = name.into();
    h_flex()
        .id(id)
        .flex_none()
        .h(line)
        .text_color(ink)
        .role(Aria::Image)
        .aria_label(name.clone())
        .child(row_icon(icon))
        .tooltip(move |window, cx| Tooltip::new(name.clone()).build(window, cx))
}

pub fn deed_icon(kind: RowKind, events: &[impl AsRef<TraceEvent>]) -> IconName {
    let is_a_call = |event: &TraceEvent| ServerCall::of(event).is_some_and(|call| !call.is_ours());
    if kind == RowKind::Tool && events.iter().all(|event| is_a_call(event.as_ref())) {
        return IconName::Plug;
    }
    if kind != RowKind::Work {
        return tool_icon(kind);
    }
    let done = |wanted: &RowKind| {
        let own = |event: &TraceEvent| RowKind::of(event) == Some(*wanted);
        events.iter().any(|event| own(event.as_ref()))
    };
    [RowKind::Edit, RowKind::Command, RowKind::Git, RowKind::Read]
        .into_iter()
        .find(done)
        .map_or(tool_icon(kind), tool_icon)
}

pub fn device_icon(action: &str) -> IconName {
    match action {
        "check_passed" => IconName::Check,
        "check_failed" => IconName::X,
        "verify_begin" | "verify_check" | "verify_finish" => IconName::Flag,
        "device_start" | "device_stop" => IconName::Power,
        "open_app" => IconName::AppWindow,
        "read_screen" | "get_accessibility_tree" | "assert_visible" => IconName::ScanText,
        "tap" | "device_tap" => IconName::Pointer,
        "type" | "key" | "device_type" | "device_key" => IconName::Keyboard,
        "swipe" | "drag" | "device_swipe" => IconName::MoveVertical,
        "screenshot" | "device_screenshot" => IconName::Camera,
        _ => IconName::Smartphone,
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use ade_core::{SessionId, Stage, TraceKind};

    use super::*;

    #[test]
    fn mixed_work_wears_the_sign_of_its_weightiest_part() {
        let session = SessionId::new();
        let row = |kind| Arc::new(TraceEvent::new(session, Stage::Direct, "claude", kind, ""));
        let mixed = [row(TraceKind::Command), row(TraceKind::FileEdit)];
        assert_eq!(deed_icon(RowKind::Work, &mixed), IconName::Pencil);
        assert_eq!(
            deed_icon(RowKind::Work, &mixed[..1]),
            IconName::SquareTerminal
        );
    }
}
