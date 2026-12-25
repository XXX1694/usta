use ade_board::RunIs;
use ade_core::{EventId, ToolRow};
use ade_words as say;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Hsla, Role, SharedString, TestSupportExt, Window, div};

use super::SessionView;
use super::sheet::Sheet;
use crate::board::{Place, result};
use crate::emblem::emblem;
use crate::marks::tool_icon;
use crate::tokens::{Type, inner_ring, radius, sheet, space};
use crate::widgets::ROW_GROUP;
use crate::{fill, ids};

struct Standing {
    scenario: String,
    words: String,
    ink: Hsla,
    works: bool,
}

pub(super) fn run_in(row: &ToolRow) -> Option<&str> {
    row.events().first()?.board_run()
}

impl SessionView {
    fn standing(&self, run: &str, cx: &Context<Self>) -> Option<Standing> {
        let theme = cx.theme();
        let run = self.cockpit.read(cx).desk().read(cx).run(run)?;
        let ink = match run.is {
            RunIs::Failed => theme.danger,
            _ => theme.muted_foreground,
        };
        Some(Standing {
            scenario: run.scenario.clone(),
            words: result(&run),
            ink,
            works: run.is == RunIs::Going,
        })
    }

    pub(super) fn open_the_board(&mut self, key: EventId, cx: &mut Context<Self>) -> bool {
        let state = self.cockpit.read(cx).state();
        let timeline = self.shown.and_then(|session| state.timeline(session));
        let run = timeline
            .and_then(|timeline| timeline.event(key))
            .and_then(|event| event.board_run())
            .map(str::to_owned);
        let Some(run) = run else {
            return false;
        };
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.open_board_at(Place::Run(run), cx));
        true
    }
}

pub(super) fn board(
    view: &SessionView,
    row: &ToolRow,
    sheet: Sheet,
    window: &Window,
    cx: &Context<SessionView>,
) -> AnyElement {
    let theme = cx.theme();
    let (quiet, bright, ring) = (theme.muted_foreground, theme.foreground, theme.ring);
    let hover = fill::hover(cx);
    let key = row.key();
    let standing = run_in(row).and_then(|run| view.standing(run, cx));
    let words = match &standing {
        Some(standing) => standing.scenario.clone(),
        None => row.label().text,
    };
    let ink = match &standing {
        Some(standing) if standing.works => theme.ring,
        _ => quiet,
    };
    let said = standing.as_ref().map(|it| it.words.clone());
    let name = [
        Some(say::session::device_board().to_owned()),
        Some(words.clone()),
        said,
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(", ");
    let sign = emblem(
        ids::emblem(key),
        tool_icon(row.kind()),
        say::session::device_board(),
        sheet::ENTRY.px(),
        ink,
    );
    let (beside, inline) = sheet.placed(sign.into_any_element());
    let body = h_flex()
        .id(ids::timeline_row(key))
        .h(sheet::ENTRY)
        .mx(-space::S2)
        .px(space::S2)
        .gap(space::S2)
        .rounded(radius::MD)
        .type_meta()
        .text_color(quiet)
        .cursor_pointer()
        .role(Role::Button)
        .aria_label(name)
        .hover(move |row| row.bg(hover))
        .when(view.rings(key, window), |row| row.shadow(inner_ring(ring)))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.open_the_board(key, cx);
        }))
        .children(inline)
        .child(
            div()
                .min_w_0()
                .truncate()
                .text_color(bright)
                .child(SharedString::from(words)),
        )
        .children(standing.map(|standing| {
            div()
                .flex_none()
                .text_color(standing.ink)
                .child(SharedString::from(standing.words))
        }))
        .child(div().flex_1())
        .child(
            div()
                .flex_none()
                .text_color(fill::idle(cx))
                .group_hover(ROW_GROUP, move |open| open.text_color(bright))
                .child(say::session::open()),
        )
        .test_support();
    div()
        .relative()
        .w_full()
        .child(sheet.row(beside, body).group(ROW_GROUP))
        .children(view.sighted(key))
        .into_any_element()
}
