use std::sync::Arc;
use std::time::Duration;

use ade_core::{SessionId, Surface, TaskSession, TraceEvent, TracePayload};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, TestSupportExt, div};

use super::run_control::{RunControl, strip_control};
use super::{Panel, live, runtime, verification};
use crate::agent_look::{Sign, sign_of};
use crate::cockpit::surface_of;
use crate::fault::{Fault, Notice};
use crate::format::is_web_address;
use crate::ids;
use crate::segmented::{Segment, segmented};
use crate::shortcuts::ShowBoard;
use crate::theme::layout;
use crate::tokens::{Type, size, space, width};
use crate::widgets::{empty_state, inline_icon};
use crate::words::Words as _;

const BOARD: &str = "Device board";
const NO_ADDRESS: &str = "No preview address";
const BAD_ADDRESS: &str = "The preview address has to start with http:// or https://";
const NO_PROJECT: &str = "This session has no project";
const SHOWS_TIME_AFTER: Duration = Duration::from_secs(3);
const NO_SURFACE: &str = "No app, page or server in this project";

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
        .label("Project settings")
        .offered(cx.theme().foreground, cx)
        .on_click(move |_, _, cx| {
            cockpit.update(cx, |cockpit, cx| cockpit.open_session_project(session, cx));
        })
        .into_any_element()
}

fn starting(since: Duration) -> String {
    let starts = say::fault::app_starts();
    match since < SHOWS_TIME_AFTER {
        true => starts.to_owned(),
        false => format!("{starts} {}", say::units::seconds(since.as_secs())),
    }
}

fn left_a_port(panel: &Panel, session: SessionId, cx: &App) -> Option<AnyElement> {
    let (taken, port) = panel.cockpit.read(cx).left_a_taken_port(session)?;
    let told = div()
        .id(ids::PREVIEW_PORT)
        .flex_none()
        .w_full()
        .px(space::S5)
        .pb(space::S2)
        .type_note()
        .text_color(cx.theme().muted_foreground)
        .child(say::fault::port_left_to_another(taken, port))
        .test_support();
    Some(told.into_any_element())
}

fn web(panel: &Panel, session: SessionId, cx: &Context<Panel>) -> Stage {
    let address = panel.cockpit.read(cx).preview_address(session);
    let view = panel.cockpit.read(cx);
    let is_page = address.as_deref().is_none_or(is_web_address);
    if let Some(fault) = view.fault_of_the_app_in(session, cx).filter(|_| is_page) {
        return Stage {
            body: in_the_middle(ids::SERVER, fault, panel),
            runs_here: true,
        };
    }
    if let Some(since) = view.starts_for(session, cx) {
        return Stage::filled(empty_state(starting(since), None, cx).into_any_element());
    }
    let blind = view.fault_of_device(Surface::Web);
    let (title, action) = match address {
        None => (NO_ADDRESS.to_owned(), open_settings(panel, session, cx)),
        Some(address) if !is_web_address(&address) => {
            (BAD_ADDRESS.to_owned(), open_settings(panel, session, cx))
        }
        Some(address) => {
            let opened = address.clone();
            let open = Button::new(ids::PREVIEW_OPEN)
                .label("Open in browser")
                .offered(cx.theme().foreground, cx)
                .on_click(move |_, _, cx| cx.open_url(&opened));
            (address, open.into_any_element())
        }
    };
    let page = empty_state(title, Some(action), cx);
    let below = blind.map(|fault| below_it(ids::DEVICE, fault, panel, cx));
    let body = v_flex()
        .size_full()
        .child(div().flex_1().min_h_0().child(page))
        .children(below);
    Stage::filled(body.into_any_element())
}

pub(super) fn in_the_middle(place: &'static str, fault: Fault, panel: &Panel) -> AnyElement {
    v_flex()
        .size_full()
        .items_center()
        .justify_center()
        .px(space::S8)
        .child(
            div()
                .w_full()
                .max_w(width::NOTE)
                .child(Notice::new(place, fault, &panel.cockpit)),
        )
        .into_any_element()
}

pub(super) fn below_it(place: &'static str, fault: Fault, panel: &Panel, cx: &App) -> AnyElement {
    div()
        .flex_none()
        .w_full()
        .px(space::S5)
        .py(space::S3)
        .border_t_1()
        .border_color(cx.theme().border)
        .child(Notice::new(place, fault, &panel.cockpit))
        .into_any_element()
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
        return empty_state(NO_PROJECT, None, cx).into_any_element();
    }
    let Some(active) = view.active_surface() else {
        let action = open_settings(panel, session.id, cx);
        return empty_state(NO_SURFACE, Some(action), cx).into_any_element();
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
    let steps = steps_on(active, &view.surfaces_of(session), steps);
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
        .children(left_a_port(panel, session.id, cx))
        .child(div().flex_1().min_h_0().child(stage.body))
        .when(!steps.is_empty(), |body| {
            body.child(verification::verification(&steps, cx))
        })
        .into_any_element()
}

fn steps_on(active: Surface, tabs: &[Surface], steps: &[Arc<TraceEvent>]) -> Vec<Arc<TraceEvent>> {
    let place = |step: &TraceEvent| match &step.payload {
        TracePayload::Device { platform, .. } => surface_of(platform),
        _ => None,
    };
    let is_here = |step: &&Arc<TraceEvent>| {
        active == Surface::Runtime
            || place(step).is_none_or(|surface| surface == active || !tabs.contains(&surface))
    };
    steps.iter().filter(is_here).cloned().collect()
}

fn several_devices(panel: &Panel, cx: &App) -> Button {
    let cockpit = panel.cockpit.clone();
    let roomy = panel.cockpit.read(cx).fit_widths().panel >= layout::PANEL_WIDTH;
    Button::new(ids::PREVIEW_BOARD)
        .icon(inline_icon(IconName::Columns3))
        .when(roomy, |button| button.label(BOARD))
        .accessibility_label(BOARD)
        .tooltip_with_action(BOARD, &ShowBoard, None)
        .word(cx.theme().muted_foreground, cx)
        .on_click(move |_, _, cx| {
            cockpit.update(cx, |cockpit, cx| cockpit.open_board(cx));
        })
}

fn signs(
    panel: &Panel,
    session: &TaskSession,
    tabs: &[Surface],
    active: Surface,
    cx: &App,
) -> Vec<Vec<Sign>> {
    let cockpit = panel.cockpit.read(cx);
    let agents = tabs.iter().map(|tab| cockpit.agents_on(session, *tab));
    let agents: Vec<Vec<Option<String>>> = agents.collect();
    let is_elsewhere = |(tab, there): (&Surface, &Vec<_>)| *tab != active && !there.is_empty();
    if !tabs.iter().zip(&agents).any(is_elsewhere) {
        return vec![Vec::new(); tabs.len()];
    }
    let sign = |agent: &Option<String>| sign_of(agent.as_deref());
    let signs = agents.iter().map(|there| there.iter().map(sign).collect());
    signs.collect()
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
    let signs = signs(panel, session, &surfaces, active, cx);
    let pick = panel.cockpit.clone();
    let choices = surfaces.clone();
    Some(segmented(
        ids::PREVIEW_SURFACES,
        surfaces
            .iter()
            .zip(signs)
            .map(|(surface, signs)| Segment::new(surface.label()).worked_on_by(signs)),
        selected,
        move |index: &usize, _, cx| {
            if let Some(surface) = choices.get(*index).copied() {
                pick.update(cx, |cockpit, cx| cockpit.show_surface(surface, cx));
            }
        },
        cx,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_start_shows_its_time_when_it_takes_long() {
        assert_eq!(starting(Duration::from_millis(2_900)), "Starting…");
        assert_eq!(starting(Duration::from_secs(4)), "Starting… 4s");
    }
}
