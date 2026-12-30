use std::sync::Arc;

use ade_core::timeline::event_label;
use ade_core::{EventId, RowKind, TraceEvent, TracePayload};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, SharedString, TestSupportExt};

use super::SessionView;
use super::called;
use super::paths::lead;
use crate::code::{code_block, lang_of, output_block};
use crate::detail::event_detail;
use crate::ids;
use crate::tokens::{Type, space};
use crate::widgets::mono;

pub(super) fn detail(
    view: &SessionView,
    key: EventId,
    (kind, events): (RowKind, &[Arc<TraceEvent>]),
    merged: bool,
    cx: &Context<SessionView>,
) -> AnyElement {
    let theme = cx.theme();
    let marker = view.marker(key);
    v_flex()
        .id(ids::timeline_detail(key))
        .w_full()
        .pt(space::S1)
        .pb(space::S3)
        .gap(space::S2)
        .children(events.iter().map(|event| {
            let mut lines = event_detail(event, view.lines_of(event, marker.is_some()));
            let marker = marker.as_ref();
            let has_it = marker.is_some_and(|marker| marker.marks_lines(&mut lines));
            let label = event_label(kind, event);
            v_flex()
                .relative()
                .w_full()
                .gap(space::S1)
                .children(has_it.then(|| view.sees_the_place()).flatten())
                .when(merged, |block| {
                    block.child(
                        h_flex()
                            .gap(space::S2)
                            .type_meta()
                            .text_color(theme.muted_foreground)
                            .child(SharedString::from(label.text))
                            .children(label.code.map(|code| mono(code, cx).min_w_0().truncate()))
                            .children(called::sign(view, event, cx).map(|call| call.state)),
                    )
                })
                .when(!lines.is_empty(), |block| {
                    block.child(match &event.payload {
                        TracePayload::Command { .. } | TracePayload::Gate { .. } => {
                            output_block(&lines, |at, line| lead(event.id, at, line, cx), cx)
                        }
                        _ => code_block(&lines, lang_of(event), cx),
                    })
                })
                .children(called::whole(view, event, marker.is_some(), cx))
        }))
        .test_support()
        .into_any_element()
}
