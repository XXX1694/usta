use ade_core::{SessionId, Surface};
use ade_mcp::Viewport;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, Entity, Task, TestSupportExt, Window, div};

use super::Panel;
use super::preview::Stage;
use super::run_control::RunControl;
use crate::cockpit::{PanelTab, surface_of};
use crate::fill;
use crate::glass::{Glass, Screen};
use crate::ids;
use crate::tokens::{Type, phone, space, width};
use crate::widgets::empty_state;

const NO_SIMULATOR: &str = "No simulator is running";
const NO_EMULATOR: &str = "No emulator is running";
const SIDE_BY_SIDE: usize = 2;
const WAITING: &str =
    "Its screen shows here, live, when the agent starts it with Usta's device tools.";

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
        "web" => "Web",
        other => other,
    }
}

impl Panel {
    pub(super) fn follow_device(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let view = self.cockpit.read(cx);
        let shown = view.panel_tab() == PanelTab::Preview && view.panel_shown();
        let wanted = view
            .selected_session()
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
        if let Some(live) = &self.live {
            let shown = |screen: &&LiveScreen| shown_on(screen.platform, surface);
            let narrow = live.screens.iter().filter(shown).count() > SIDE_BY_SIDE;
            let mut place = 0;
            for screen in &live.screens {
                let watched = shown_on(screen.platform, surface);
                screen.view.update(cx, |view, cx| {
                    view.stand_at(place, narrow, cx);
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
                    id,
                    platform,
                    label: view.label().to_owned(),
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

    pub fn has_frame(&self, session: SessionId, cx: &gpui_kit::App) -> bool {
        self.shown_screens(session, cx) > 0
    }

    pub fn shown_screens(&self, session: SessionId, cx: &gpui_kit::App) -> usize {
        self.live_screens(session)
            .filter(|screen| screen.view.read(cx).is_filled())
            .count()
    }
}

pub(super) fn screen(
    panel: &Panel,
    session: SessionId,
    surface: Surface,
    window: &Window,
    cx: &Context<Panel>,
) -> Option<AnyElement> {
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
            .pt(phone::ROOM)
            .pb(space::S4)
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
    surface: Surface,
    run: &RunControl,
    cx: &Context<Panel>,
    panel: &Panel,
) -> Stage {
    let title = match surface {
        Surface::IosSim => NO_SIMULATOR,
        _ => NO_EMULATOR,
    };
    let missing = panel
        .cockpit
        .read(cx)
        .missing_device(surface)
        .map(str::to_owned);
    let runs_here = !run.is_running() && missing.is_none();
    let note = missing.is_none().then(|| WAITING.into());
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
        body: empty_state(title, note, help, cx).into_any_element(),
        runs_here,
    }
}
