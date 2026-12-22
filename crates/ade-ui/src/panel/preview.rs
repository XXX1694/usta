use std::sync::Arc;

use ade_core::{SessionId, Surface, TaskSession, TraceEvent};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, div};

use super::run_control::{RunControl, strip_control};
use super::{Panel, live, runtime, verification};
use crate::format::is_web_address;
use crate::ids;
use crate::segmented::{Segment, segmented};
use crate::shortcuts::ShowBoard;
use crate::theme::layout;
use crate::tokens::{size, space};
use crate::widgets::{empty_state, inline_icon};
use crate::words::Words as _;

const SEVERAL: &str = "Several devices";
const ON_SEVERAL: &str = "Run on several devices";
const NO_ADDRESS: &str = "No preview address";
const NO_ADDRESS_NOTE: &str = "Say in the project settings where the running app answers.";
const BAD_ADDRESS: &str = "This preview address cannot be opened";
const BAD_ADDRESS_NOTE: &str = "It has to start with http:// or https://.";
const NOT_OPENED: &str = "The page shows here when the agent opens it with Usta's device tools.";
const NO_PROJECT: &str = "This session has no project to preview";
const NO_SURFACE: &str = "Nothing to preview";
const NO_SURFACE_NOTE: &str = "Usta found no app, page or server in this project.";

pub(super) struct Stage {
    pub(super) body: AnyElement,
    pub(super) runs_here: bool,
}

impl Stage {
    pub(super) fn filled(body: AnyElement) -> Self {
        Self {
            body,
            runs_here: false,
        }
    }
}

fn open_settings(panel: &Panel, session: SessionId, cx: &App) -> AnyElement {
    let cockpit = panel.cockpit.clone();
    Button::new(ids::PREVIEW_SETTINGS)
        .label("Open project settings")
        .offered(cx.theme().foreground, cx)
        .on_click(move |_, _, cx| {
            cockpit.update(cx, |cockpit, cx| cockpit.open_session_project(session, cx));
        })
        .into_any_element()
}

fn web(panel: &Panel, session: SessionId, cx: &Context<Panel>) -> Stage {
    let address = panel
        .cockpit
        .read(cx)
        .preview_address(session)
        .map(str::to_owned);
    let (title, note, action) = match address {
        None => (
            NO_ADDRESS.to_owned(),
            NO_ADDRESS_NOTE,
            open_settings(panel, session, cx),
        ),
        Some(address) if !is_web_address(&address) => (
            BAD_ADDRESS.to_owned(),
            BAD_ADDRESS_NOTE,
            open_settings(panel, session, cx),
        ),
        Some(address) => {
            let opened = address.clone();
            let open = Button::new(ids::PREVIEW_OPEN)
                .label("Open in the browser")
                .offered(cx.theme().foreground, cx)
                .on_click(move |_, _, cx| cx.open_url(&opened));
            (address, NOT_OPENED, open.into_any_element())
        }
    };
    Stage::filled(empty_state(title, Some(note.into()), Some(action), cx).into_any_element())
}

pub(super) fn preview(
    panel: &Panel,
    session: &TaskSession,
    steps: &[Arc<TraceEvent>],
    checks: &[Arc<TraceEvent>],
    cx: &Context<Panel>,
) -> AnyElement {
    let view = panel.cockpit.read(cx);
    if view.state().project_of(session).is_none() {
        return empty_state(NO_PROJECT, None, None, cx).into_any_element();
    }
    let Some(active) = view.active_surface() else {
        let action = open_settings(panel, session.id, cx);
        let note = Some(NO_SURFACE_NOTE.into());
        return empty_state(NO_SURFACE, note, Some(action), cx).into_any_element();
    };
    let run = RunControl::of(panel, session.id, cx);
    let stage = match active {
        Surface::Runtime => runtime::runtime(panel, session, checks, &run, cx),
        device => match live::screen(panel, session.id, device, cx) {
            Some(screen) => Stage::filled(screen),
            None if device == Surface::Web => web(panel, session.id, cx),
            None => live::waiting(device, &run, cx, panel),
        },
    };
    let surfaces = surfaces(panel, session, active, cx);
    let control = strip_control(&run, stage.runs_here, cx);
    let board = (active != Surface::Runtime).then(|| several_devices(panel, cx));
    let strip = (surfaces.is_some() || control.is_some() || board.is_some()).then(|| {
        h_flex()
            .flex_none()
            .h(size::SUBBAR)
            .px(space::S5)
            .gap(space::S3)
            .bg(cx.theme().background)
            .children(surfaces)
            .child(
                h_flex()
                    .flex_1()
                    .min_w_0()
                    .justify_end()
                    .gap(space::S1)
                    .children(board)
                    .children(control),
            )
    });
    v_flex()
        .size_full()
        .children(strip)
        .child(div().flex_1().min_h_0().child(stage.body))
        .when(!steps.is_empty(), |body| {
            body.child(verification::verification(steps, cx))
        })
        .into_any_element()
}

fn several_devices(panel: &Panel, cx: &App) -> Button {
    let cockpit = panel.cockpit.clone();
    let roomy = panel.cockpit.read(cx).fit_widths().panel >= layout::PANEL_WIDTH;
    Button::new(ids::PREVIEW_BOARD)
        .icon(inline_icon(IconName::Columns3))
        .when(roomy, |button| button.label(SEVERAL))
        .accessibility_label(ON_SEVERAL)
        .tooltip_with_action(ON_SEVERAL, &ShowBoard, None)
        .word(cx.theme().muted_foreground, cx)
        .on_click(move |_, _, cx| {
            cockpit.update(cx, |cockpit, cx| cockpit.open_board(cx));
        })
}

fn surfaces(
    panel: &Panel,
    session: &TaskSession,
    active: Surface,
    cx: &Context<Panel>,
) -> Option<impl IntoElement> {
    let surfaces = panel.cockpit.read(cx).surfaces_of(session);
    if surfaces.len() < 2 {
        return None;
    }
    let selected = surfaces
        .iter()
        .position(|surface| *surface == active)
        .unwrap_or_default();
    let pick = panel.cockpit.clone();
    let choices = surfaces.clone();
    Some(segmented(
        ids::PREVIEW_SURFACES,
        surfaces.iter().map(|surface| Segment::new(surface.label())),
        selected,
        move |index: &usize, _, cx| {
            if let Some(surface) = choices.get(*index).copied() {
                pick.update(cx, |cockpit, cx| cockpit.show_surface(surface, cx));
            }
        },
        cx,
    ))
}
