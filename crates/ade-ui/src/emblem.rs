use ade_core::{RowKind, TraceEvent};
use gpui_kit::assets::IconName;
use gpui_kit::component::h_flex;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{Div, ElementId, Hsla, Pixels, Role as Aria, SharedString, Stateful};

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
    match kind {
        RowKind::Read => IconName::FileText,
        RowKind::Edit => IconName::Pencil,
        RowKind::Command => IconName::SquareTerminal,
        RowKind::Search => IconName::Search,
        RowKind::Git => IconName::GitBranch,
        RowKind::Subagent => IconName::Bot,
        RowKind::Device => IconName::Smartphone,
        RowKind::Tool => IconName::Wrench,
        RowKind::Work => {
            let done = |wanted| {
                let own = |event: &TraceEvent| RowKind::of(event) == Some(wanted);
                events.iter().any(|event| own(event.as_ref()))
            };
            [RowKind::Edit, RowKind::Command, RowKind::Git, RowKind::Read]
                .into_iter()
                .find(|kind| done(*kind))
                .map_or(IconName::Wrench, |kind| deed_icon(kind, events))
        }
    }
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
