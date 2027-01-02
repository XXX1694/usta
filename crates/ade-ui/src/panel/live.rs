use ade_core::{SessionId, Surface};
use ade_mcp::Viewport;
use ade_words as say;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Entity, Subscription, Task, TestSupportExt, Window, div,
};

use super::Panel;
use super::pointing::listened_to;
use super::preview::{Stage, in_the_middle, offer_to_run};
use super::run_control::RunControl;
use super::verification::has_little_height;
use super::wired::with_phones;
use crate::cockpit::{PanelTab, surface_of};
use crate::fill;
use crate::glass::{Glass, Screen};
use crate::ids;
use crate::tokens::{Type, phone, space, width};
use crate::widgets::empty_state;

const SIDE_BY_SIDE: usize = 2;

pub(super) struct Live {
    session: SessionId,
    viewport: Viewport,
    screens: Vec<LiveScreen>,
    _lineup: Task<()>,
}

struct LiveScreen {
    id: String,
    platform: &'static str,
    label: String,
    view: Entity<Screen>,
    _pointed: Subscription,
}

fn shown_on(platform: &str, surface: Option<Surface>) -> bool {
    match (surface_of(platform), surface) {
        (Some(own), Some(shown)) => own == shown,
        _ => false,
    }
}

fn platform_name(platform: &str) -> &str {
    match platform {
        "ios" => "iOS",
        "android" => "Android",
        "web" => say::panel::web(),
        other => other,
    }
}

impl Live {
    fn goes_over_to(&self, surface: Option<Surface>, cx: &mut App) {
        let was = self.screens.iter();
        let was = was.filter(|screen| screen.view.read(cx).is_watched());
        let was: Vec<&LiveScreen> = was.collect();
        let will = self.screens.iter();
        let will = will.filter(|screen| shown_on(screen.platform, surface));
        let will: Vec<&LiveScreen> = will.collect();
        let ([was], [will]) = (was.as_slice(), will.as_slice()) else {
            return;
        };
        if was.id == will.id {
            return;
        }
        if let Some(before) = was.view.read(cx).leaves_its_place() {
            will.view
                .update(cx, |view, cx| view.comes_instead(before, cx));
        }
    }
}

impl Panel {
    pub(super) fn follow_device(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let view = self.cockpit.read(cx);
        let shown = view.panel_tab() == PanelTab::Preview && view.panel_shown();
        let wanted = view
            .session_of_the_panel()
            .map(|session| session.id)
            .filter(|_| shown);
        let surface = view.active_surface();
        let outlived = self
            .live
            .as_ref()
            .is_some_and(|live| live.viewport.closed());
        if outlived || self.live.as_ref().map(|live| live.session) != wanted {
            self.live = wanted.and_then(|session| self.face_device(session, window, cx));
            if let Some(session) = wanted {
                self.regroup(session, window, cx);
            }
        }
        let view = self.cockpit.read(cx);
        let there = view.session_of_the_panel().zip(surface);
        let helpers = there.map(|(session, surface)| view.helpers_on(session, surface));
        let helpers = helpers.unwrap_or_default();
        if let Some(live) = &self.live {
            let shown = |screen: &&LiveScreen| shown_on(screen.platform, surface);
            live.goes_over_to(surface, cx);
            let narrow = live.screens.iter().filter(shown).count() > SIDE_BY_SIDE;
            let is_low = has_little_height(window);
            let mut place = 0;
            for screen in &live.screens {
                let watched = shown_on(screen.platform, surface);
                screen.view.update(cx, |view, cx| {
                    view.stand_at(place, narrow, cx);
                    view.stands_low(is_low, cx);
                    view.is_shared_by(helpers.clone(), cx);
                    view.watch(watched, window, cx);
                });
                place += usize::from(watched);
            }
        }
    }

    fn face_device(
        &mut self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Live> {
        let viewport = self.cockpit.read(cx).viewport(session)?;
        let mut lineup = viewport.lineup();
        let watcher = cx.spawn_in(window, async move |this, cx| {
            while lineup.changed().await {
                let moved = this.update_in(cx, |this, window, cx| {
                    this.regroup(session, window, cx);
                    this.follow_device(window, cx);
                });
                if moved.is_err() {
                    break;
                }
            }
        });
        Some(Live {
            session,
            viewport,
            screens: Vec::new(),
            _lineup: watcher,
        })
    }

    fn regroup(&mut self, session: SessionId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(live) = self.live.as_mut().filter(|live| live.session == session) else {
            return;
        };
        let mut known = std::mem::take(&mut live.screens);
        live.screens = live
            .viewport
            .screens()
            .into_iter()
            .map(|view| {
                let at = known.iter().position(|screen| screen.id == view.id());
                if let Some(at) = at {
                    return known.swap_remove(at);
                }
                let (key, platform) = (format!("{session}-{}", view.id()), view.platform());
                let (live, news) = (view.live().clone(), view.news());
                let id = view.id().to_owned();
                let screen = cx.new(|cx| {
                    let mut screen = Screen::new(key, platform, live, &Glass::best(), window, cx);
                    screen.hear_agents(&id, news, cx);
                    screen
                });
                LiveScreen {
                    _pointed: listened_to(&screen, session, &view, window, cx),
                    id,
                    platform,
                    label: view.name(),
                    view: screen,
                }
            })
            .collect();
        cx.notify();
    }

    fn live_screens(&self, session: SessionId) -> impl Iterator<Item = &LiveScreen> {
        self.live
            .as_ref()
            .filter(|live| live.session == session)
            .into_iter()
            .flat_map(|live| &live.screens)
    }

    pub fn screens(&self, session: SessionId) -> Vec<Entity<Screen>> {
        self.live_screens(session)
            .map(|screen| screen.view.clone())
            .collect()
    }

    pub(super) fn screens_on(&self, session: SessionId, surface: Surface) -> Vec<Entity<Screen>> {
        self.live_screens(session)
            .filter(|screen| shown_on(screen.platform, Some(surface)))
            .map(|screen| screen.view.clone())
            .collect()
    }

    pub fn has_frame(&self, session: SessionId, cx: &App) -> bool {
        self.shown_screens(session, cx) > 0
    }

    pub fn shown_screens(&self, session: SessionId, cx: &App) -> usize {
        self.live_screens(session)
            .filter(|screen| screen.view.read(cx).is_filled())
            .count()
    }
}

pub(super) fn screen(
    panel: &Panel,
    session: SessionId,
    surface: Surface,
    (window, cx): (&Window, &Context<Panel>),
) -> Option<AnyElement> {
    let (over, under) = match has_little_height(window) {
        true => (space::S1, space::S2),
        false => (phone::ROOM, space::S4),
    };
    let shown: Vec<&LiveScreen> = panel
        .live_screens(session)
        .filter(|screen| shown_on(screen.platform, Some(surface)))
        .collect();
    if shown.is_empty() {
        return None;
    }
    let several = shown.len() > 1;
    let figures = shown.into_iter().map(|screen| {
        v_flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .gap(space::S2)
            .when(several, |figure| {
                figure.child(caption(&screen.label, platform_name(screen.platform), cx))
            })
            .child(div().flex_1().min_h_0().child(screen.view.clone()))
    });
    Some(
        h_flex()
            .id(ids::PREVIEW_FRAME)
            .size_full()
            .gap(space::S6)
            .px(space::S5)
            .pt(over)
            .pb(under)
            .overflow_hidden()
            .children(figures)
            .test_support()
            .into_any_element(),
    )
}

fn caption(name: &str, system: &str, cx: &Context<Panel>) -> Div {
    let part = |words: &str| div().min_w_0().truncate().child(words.to_owned());
    h_flex()
        .flex_none()
        .w_full()
        .justify_center()
        .gap(space::S2)
        .type_note()
        .text_color(cx.theme().muted_foreground)
        .child(part(name).text_color(fill::soft(cx)))
        .child(part(system).flex_none())
}

pub(super) fn waiting(
    (session, surface): (SessionId, Surface),
    run: &RunControl,
    cx: &Context<Panel>,
    panel: &Panel,
) -> Stage {
    let stage = without_a_screen((session, surface), run, cx, panel);
    Stage {
        body: with_phones(stage.body, panel, session, surface, cx),
        ..stage
    }
}

fn on_a_phone(
    (session, surface): (SessionId, Surface),
    run: &RunControl,
    cx: &Context<Panel>,
    panel: &Panel,
) -> Option<Stage> {
    let cockpit = panel.cockpit.read(cx);
    let on = cockpit.chosen_device(session, cx)?;
    let is_here = surface_of(on.device.split(':').next()?) == Some(surface);
    if !is_here || !on.is_a_phone {
        return None;
    }
    if let Some(fault) = cockpit.fault_of_the_run_on_a_device(session, cx) {
        return Some(Stage {
            body: in_the_middle(ids::SERVER, fault, panel),
            runs_here: true,
        });
    }
    if let Some(offer) = offer_to_run(run, panel, session, cx) {
        return Some(offer);
    }
    let title = match surface {
        Surface::IosSim => say::wired::no_iphone_screen(&on.name),
        _ => say::wired::nothing_on_screen().to_owned(),
    };
    let why = cockpit.why_no_picture(session).map(|why| {
        div()
            .id(ids::PREVIEW_NO_PICTURE)
            .child(say::again(why).into_owned())
            .test_support()
    });
    let help = v_flex()
        .max_w(width::NOTE)
        .items_center()
        .text_center()
        .gap(space::S1)
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .children(why)
        .child(say::wired::iphone_runs_it());
    let help = (surface == Surface::IosSim).then(|| help.into_any_element());
    Some(Stage::filled(
        empty_state(title, help, cx).into_any_element(),
    ))
}

fn without_a_screen(
    (session, surface): (SessionId, Surface),
    run: &RunControl,
    cx: &Context<Panel>,
    panel: &Panel,
) -> Stage {
    if let Some(stage) = on_a_phone((session, surface), run, cx, panel) {
        return stage;
    }
    if let Some(fault) = panel.cockpit.read(cx).fault_of_device(surface) {
        return Stage::filled(in_the_middle(ids::DEVICE, fault, panel));
    }
    let title = match surface {
        Surface::IosSim => say::panel::no_simulator_running(),
        _ => say::panel::no_emulator_running(),
    };
    let missing = panel
        .cockpit
        .read(cx)
        .missing_device(surface)
        .map(|missing| say::again(missing).into_owned());
    let runs_here = !run.is_running() && missing.is_none();
    let offer = || offer_to_run(run, panel, session, cx);
    if let Some(offer) = runs_here.then(offer).flatten() {
        return offer;
    }
    let help = match missing {
        Some(missing) => Some(
            div()
                .id(ids::PREVIEW_MISSING)
                .max_w(width::NOTE)
                .type_meta()
                .text_color(cx.theme().muted_foreground)
                .child(missing)
                .test_support()
                .into_any_element(),
        ),
        None => runs_here.then(|| run.button(cx)),
    };
    Stage {
        body: empty_state(title, help, cx).into_any_element(),
        runs_here,
    }
}
