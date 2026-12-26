use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{SessionId, Surface, TaskSession, TraceEvent, TracePayload};
use ade_services::Act;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, FontWeight, TestSupportExt, Window, div, px};

use super::run_control::{RunControl, strip_control};
use super::{Panel, live, pointing, runtime, verification};
use crate::agent_look::{Sign, sign_of};
use crate::cockpit::{TAKES_LONG, surface_of};
use crate::fault::{Fault, Notice};
use crate::format::is_web_address;
use crate::ids;
use crate::kept::kept;
use crate::segmented::{Segment, segmented};
use crate::shortcuts::ShowBoard;
use crate::team::measure::width_of;
use crate::theme::layout;
use crate::tips::{self, Tip};
use crate::tokens::{Type, face, press, size, space, width};
use crate::widgets::{Idle as _, empty_state, inline_icon};
use crate::words::Words as _;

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
        .label(say::panel::project_settings())
        .offered(cx.theme().foreground, cx)
        .on_click(move |_, _, cx| {
            cockpit.update(cx, |cockpit, cx| cockpit.open_session_project(session, cx));
        })
        .into_any_element()
}

fn starting(since: Duration) -> String {
    let starts = say::fault::app_starts();
    match since < TAKES_LONG {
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
        None => (
            say::panel::no_preview_address().to_owned(),
            open_settings(panel, session, cx),
        ),
        Some(address) if !is_web_address(&address) => (
            say::panel::preview_address_has_to().to_owned(),
            open_settings(panel, session, cx),
        ),
        Some(address) => {
            let opened = address.clone();
            let open = Button::new(ids::PREVIEW_OPEN)
                .label(say::panel::open_in_browser())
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
                .child(Notice::new(place, fault, &panel.cockpit).yields_when(panel.chat_leads)),
        )
        .into_any_element()
}

pub(super) fn offer_to_run(
    run: &RunControl,
    panel: &Panel,
    session: SessionId,
    cx: &App,
) -> Option<Stage> {
    let view = panel.cockpit.read(cx);
    let offer = || view.fault_of_the_app_in(session, cx);
    let fault = run.has_no_command().then(offer).flatten()?;
    Some(Stage {
        body: in_the_middle(ids::SERVER, fault, panel),
        runs_here: true,
    })
}

pub(super) fn below_it(place: &'static str, fault: Fault, panel: &Panel, cx: &App) -> AnyElement {
    div()
        .flex_none()
        .w_full()
        .px(space::S5)
        .py(space::S3)
        .border_t_1()
        .border_color(cx.theme().border)
        .child(Notice::new(place, fault, &panel.cockpit).yields_when(panel.chat_leads))
        .into_any_element()
}

pub(super) fn preview(
    panel: &Panel,
    session: &TaskSession,
    steps: &[Arc<TraceEvent>],
    checks: &[Arc<TraceEvent>],
    (window, cx): (&Window, &Context<Panel>),
) -> AnyElement {
    let view = panel.cockpit.read(cx);
    if view.state().project_of(session).is_none() {
        return empty_state(say::panel::this_session_has_no(), None, cx).into_any_element();
    }
    if view.services_shown().is_some() {
        return services(panel, session, cx);
    }
    let Some(active) = view.active_surface() else {
        let action = open_settings(panel, session.id, cx);
        return empty_state(say::panel::no_app_page_or(), Some(action), cx).into_any_element();
    };
    let run = RunControl::of(panel, session.id, cx);
    let stage = match active {
        Surface::Runtime => runtime::runtime(panel, session, checks, &run, cx),
        device => match live::screen(panel, session.id, device, (window, cx)) {
            Some(screen) => Stage::filled(screen),
            None if device == Surface::Web => web(panel, session.id, cx),
            None => live::waiting((session.id, device), &run, cx, panel),
        },
    };
    let steps = steps_on(active, &view.surfaces_of(session), steps);
    let surfaces = surfaces(panel, session, Some(active), cx);
    let control = strip_control(&run, stage.runs_here, cx);
    let point = pointing::button(panel, session.id, active, cx);
    let is_named = has_room_for_the_board(panel, session, point.is_some(), window, cx);
    let board = (active != Surface::Runtime).then(|| several_devices(panel, is_named, cx));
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
                    .children(point)
                    .children(board)
                    .children(control),
            )
    });
    v_flex()
        .size_full()
        .children(strip)
        .children(left_a_port(panel, session.id, cx))
        .child(div().flex_1().min_h_0().child(stage.body))
        .children(
            tips::line(Tip::TouchTheScreen, &panel.cockpit, cx)
                .map(|tip| div().flex_none().px(space::S5).child(tip)),
        )
        .when(!steps.is_empty(), |body| {
            let is_whole = panel.shows_more_steps;
            body.child(verification::verification(&steps, is_whole, window, cx))
        })
        .into_any_element()
}

fn services(panel: &Panel, session: &TaskSession, cx: &Context<Panel>) -> AnyElement {
    let surfaces = surfaces(panel, session, None, cx);
    let for_all = for_all(panel, cx);
    let strip = (surfaces.is_some() || for_all.is_some()).then(|| {
        h_flex()
            .flex_none()
            .h(size::SUBBAR)
            .px(space::S5)
            .bg(cx.theme().background)
            .children(surfaces)
            .child(div().flex_1())
            .children(for_all)
    });
    v_flex()
        .size_full()
        .children(strip)
        .child(div().flex_1().min_h_0().child(kept(&panel.services)))
        .into_any_element()
}

fn for_all(panel: &Panel, cx: &Context<Panel>) -> Option<Button> {
    let services = panel.services.read(cx);
    let act = services.for_all()?;
    let label = match act {
        Act::StopAll => say::services::stop_all(),
        _ => say::services::start_all(),
    };
    let view = panel.services.clone();
    let button = Button::new(ids::SERVICES_ALL)
        .label(label)
        .word(cx.theme().muted_foreground, cx)
        .idle(cx, services.is_busy())
        .mr(-press::PAD)
        .on_click(move |_, window, cx| {
            let act = act.clone();
            view.update(cx, |view, cx| view.asks_or_acts(act, window, cx));
        });
    Some(button)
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

fn has_room_for_the_board(
    panel: &Panel,
    session: &TaskSession,
    can_point: bool,
    window: &Window,
    cx: &App,
) -> bool {
    let cockpit = panel.cockpit.read(cx);
    let surfaces = cockpit.surfaces_of(session);
    let services = cockpit.has_services(session);
    let services = services.then(say::services::services);
    let count = surfaces.len() + usize::from(services.is_some());
    let words = surfaces.iter().map(|surface| surface.label());
    let words = words.chain(services).chain([say::panel::device_board()]);
    let words = words.chain(can_point.then(say::point::point));
    let words = words.map(|word| {
        let size = face::META.px();
        width_of(word, size, FontWeight::MEDIUM, window, cx)
    });
    let between = space::S6 * count as f32;
    let button = size::ICON.px() + space::S2 + press::PAD.px() * 2.;
    let buttons = button * if can_point { 2. } else { 1. };
    let wide = panel.width(window, cx);
    let room = wide - space::S5 * 2. - between - buttons;
    let is_wide = wide >= layout::PANEL_WIDTH;
    is_wide && px(words.sum()) <= room
}

fn several_devices(panel: &Panel, is_named: bool, cx: &App) -> Button {
    let cockpit = panel.cockpit.clone();
    Button::new(ids::PREVIEW_BOARD)
        .icon(inline_icon(IconName::Columns3))
        .when(is_named, |button| button.label(say::panel::device_board()))
        .accessibility_label(say::panel::device_board())
        .tooltip_with_action(say::panel::device_board(), &ShowBoard, None)
        .word(cx.theme().muted_foreground, cx)
        .on_click(move |_, _, cx| {
            cockpit.update(cx, |cockpit, cx| cockpit.open_board(cx));
        })
}

fn signs(
    panel: &Panel,
    session: &TaskSession,
    tabs: &[Surface],
    active: Option<Surface>,
    cx: &App,
) -> Vec<Vec<Sign>> {
    let cockpit = panel.cockpit.read(cx);
    let agents = tabs.iter().map(|tab| cockpit.agents_on(session, *tab));
    let agents: Vec<Vec<Option<String>>> = agents.collect();
    let is_elsewhere =
        |(tab, there): (&Surface, &Vec<_>)| Some(*tab) != active && !there.is_empty();
    if !tabs.iter().zip(&agents).any(is_elsewhere) {
        return vec![Vec::new(); tabs.len()];
    }
    let everybody: BTreeSet<&Option<String>> = agents.iter().flatten().collect();
    let is_shared = everybody.len() > 1;
    let sign = |agent: &Option<String>| sign_of(agent.as_deref().filter(|_| is_shared));
    let signs = agents.iter().map(|there| there.iter().map(sign).collect());
    signs.collect()
}

fn surfaces(
    panel: &Panel,
    session: &TaskSession,
    active: Option<Surface>,
    cx: &Context<Panel>,
) -> Option<impl IntoElement> {
    let cockpit = panel.cockpit.read(cx);
    let surfaces = cockpit.surfaces_of(session);
    let services = cockpit
        .has_services(session)
        .then(|| Segment::new(say::services::services()));
    if surfaces.len() + usize::from(services.is_some()) < 2 {
        return None;
    }
    let selected = active.map_or(surfaces.len(), |active| {
        let mut known = surfaces.iter();
        known
            .position(|surface| *surface == active)
            .unwrap_or_default()
    });
    let signs = signs(panel, session, &surfaces, active, cx);
    let pick = panel.cockpit.clone();
    let choices = surfaces.clone();
    Some(segmented(
        ids::PREVIEW_SURFACES,
        surfaces
            .iter()
            .zip(signs)
            .map(|(surface, signs)| Segment::new(surface.label()).worked_on_by(signs))
            .chain(services),
        selected,
        move |index: &usize, _, cx| {
            pick.update(cx, |cockpit, cx| match choices.get(*index) {
                Some(surface) => cockpit.show_surface(*surface, cx),
                None => cockpit.show_services(cx),
            });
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
