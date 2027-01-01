use ade_core::{Checkpoint, EventId, ToolRow, TraceKind, TracePayload};
use ade_words as say;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Role, SharedString, TestSupportExt, Window, div};

use crate::cockpit::BackStands;
use crate::emblem::emblem;
use crate::marks::tool_icon;
use crate::session::SessionView;
use crate::session::sheet::Sheet;
use crate::tokens::{Type, inner_ring, radius, sheet, space};
use crate::widgets::ROW_GROUP;
use crate::{fill, ids};

impl SessionView {
    pub(in crate::session) fn leads_back_to(&self, key: EventId, cx: &App) -> Option<Checkpoint> {
        let cockpit = self.cockpit.read(cx);
        let event = cockpit.state().timeline(self.shown?)?.event(key)?;
        match &event.payload {
            TracePayload::WentBack { before, .. } => {
                cockpit.point_kept(event.session_id, &before.id).cloned()
            }
            _ if event.kind == TraceKind::Prompt => cockpit.point_before(event).ok().cloned(),
            _ => None,
        }
    }

    fn undoes_below(&self, point: &Checkpoint, cx: &App) -> bool {
        let cockpit = self.cockpit.read(cx);
        let stands = self
            .shown
            .and_then(|session| cockpit.how_the_return_stands(session));
        matches!(stands, Some(BackStands::Went { went, .. }) if went.saved.id == point.id)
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
    let leads = view.leads_back_to(key, cx);
    let is_kept = leads.is_some();
    let stays_out = view.shown.is_some_and(|session| {
        let cockpit = view.cockpit.read(cx);
        cockpit.keeps_no_points_for(session)
    });
    let why_not = match stays_out {
        true => say::back::taken_out(),
        false => say::back::not_kept_any_more(),
    };
    let is_undone_below = leads.is_some_and(|point| view.undoes_below(&point, cx));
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
            .when(!is_undone_below, |row| {
                row.child(
                    div()
                        .flex_none()
                        .text_color(fill::idle(cx))
                        .group_hover(ROW_GROUP, move |word| word.text_color(bright))
                        .child(say::back::undo()),
                )
            }),
        false => body.tooltip(move |window, cx| Tooltip::new(why_not).build(window, cx)),
    };
    div()
        .relative()
        .w_full()
        .child(page.row(beside, body.test_support()).group(ROW_GROUP))
        .children(view.sighted(key))
        .into_any_element()
}
