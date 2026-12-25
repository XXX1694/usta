use ade_core::{Checkpoint, EventId, ToolRow, TraceKind, TracePayload};
use ade_words as say;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Role, SharedString, TestSupportExt, Window, div};

use crate::emblem::emblem;
use crate::marks::tool_icon;
use crate::session::items::body_of;
use crate::session::prompt::folds;
use crate::session::sheet::Sheet;
use crate::session::{SessionView, walk};
use crate::tokens::{Type, inner_ring, radius, sheet, space};
use crate::widgets::ROW_GROUP;
use crate::{fill, ids};

impl SessionView {
    fn leads_back_to(&self, key: EventId, cx: &App) -> Option<Checkpoint> {
        let cockpit = self.cockpit.read(cx);
        let event = cockpit.state().timeline(self.shown?)?.event(key)?;
        match &event.payload {
            TracePayload::WentBack { before, .. } => {
                cockpit.point_kept(event.session_id, &before.id).cloned()
            }
            _ if event.kind == TraceKind::Prompt && !folds(body_of(event)) => {
                cockpit.point_before(event).ok().cloned()
            }
            _ => None,
        }
    }

    pub(in crate::session) fn opens_the_return(
        &mut self,
        key: EventId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some((session, point)) = self.shown.zip(self.leads_back_to(key, cx)) else {
            return false;
        };
        super::open(&self.cockpit, session, &point, window, cx);
        true
    }

    pub(super) fn leads_by_key(&self, key: EventId, window: &Window) -> bool {
        let stands = self.walk.is_here(walk::Spot::One(key));
        stands && (self.walk.is_focused(window) || self.way_back.is_focused(window))
    }
}

pub(in crate::session) fn row(
    view: &SessionView,
    row: &ToolRow,
    page: Sheet,
    window: &Window,
    cx: &Context<SessionView>,
) -> AnyElement {
    let theme = cx.theme();
    let (quiet, bright, ring) = (theme.muted_foreground, theme.foreground, theme.ring);
    let hover = fill::hover(cx);
    let key = row.key();
    let title = SharedString::from(row.label().text);
    let is_kept = view.leads_back_to(key, cx).is_some();
    let sign = emblem(
        ids::emblem(key),
        tool_icon(row.kind()),
        say::back::returned(),
        sheet::ENTRY.px(),
        quiet,
    );
    let (beside, inline) = page.placed(sign.into_any_element());
    let body = h_flex()
        .id(ids::timeline_row(key))
        .h(sheet::ENTRY)
        .mx(-space::S2)
        .px(space::S2)
        .gap(space::S2)
        .rounded(radius::MD)
        .type_meta()
        .text_color(quiet)
        .aria_label(title.clone())
        .when(view.rings(key, window), |row| row.shadow(inner_ring(ring)))
        .children(inline)
        .child(div().flex_1().min_w_0().truncate().child(title));
    let body = match is_kept {
        true => body
            .role(Role::Button)
            .cursor_pointer()
            .hover(move |row| row.bg(hover))
            .on_click(cx.listener(move |view, _, window, cx| {
                view.opens_the_return(key, window, cx);
            }))
            .child(
                div()
                    .flex_none()
                    .text_color(fill::idle(cx))
                    .group_hover(ROW_GROUP, move |word| word.text_color(bright))
                    .child(say::back::undo()),
            ),
        false => body.tooltip(move |window, cx| {
            Tooltip::new(say::back::not_kept_any_more()).build(window, cx)
        }),
    };
    div()
        .relative()
        .w_full()
        .child(page.row(beside, body.test_support()).group(ROW_GROUP))
        .children(view.sighted(key))
        .into_any_element()
}
