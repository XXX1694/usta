use ade_core::SessionId;
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyView, AnyWindowHandle, App, Bounds, Context, DisplayId, Entity, FocusHandle, Pixels,
    Subscription, WeakEntity, Window, WindowBounds, WindowOptions, div, size,
};

use super::Shell;
use crate::cockpit::{Cockpit, PanelTab};
use crate::column_head;
use crate::layout_memory;
use crate::offscreen;
use crate::panel::{Panel, Trees};
use crate::session::SessionView;
use crate::shortcuts::{
    CloseWindow, NewTerminal, PanelApart, RunProject, ShowChanges, ShowPreview, ShowTeam,
    ToggleTerminal,
};
use crate::theme::layout;

type Place = (Option<DisplayId>, Bounds<Pixels>);

pub(super) struct PanelWindow {
    cockpit: Entity<Cockpit>,
    panel: Entity<Panel>,
    shell: WeakEntity<Shell>,
    focus: FocusHandle,
    title: String,
    _subscriptions: [Subscription; 3],
}

pub(super) type Stand = (AnyWindowHandle, Entity<Panel>);

fn hands_over((here, from): &Stand, (there, to): &Stand, cx: &mut App) {
    let left = here.update(cx, |_, window, cx| {
        from.update(cx, |panel, cx| panel.hands_over(window, cx))
    });
    let taken = left.and_then(|left| {
        there.update(cx, |_, window, cx| {
            to.update(cx, |panel, cx| panel.takes_over(left, window, cx));
        })
    });
    if let Err(error) = taken {
        tracing::warn!(%error, "the panel moved without what was written in it");
    }
}

fn remembers(window: &Window, cx: &mut App) {
    let place = layout_memory::place_of(window, cx);
    layout_memory::change(cx, |kept| kept.panel_window = place);
}

impl PanelWindow {
    fn new(
        cockpit: Entity<Cockpit>,
        (session, trees): (Entity<SessionView>, Trees),
        shell: WeakEntity<Shell>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let panel = cx.new(|cx| Panel::new(cockpit.clone(), session, trees, window, cx));
        let services = panel.read(cx).services().clone();
        services.update(cx, |services, cx| services.stands_apart(cx));
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let closing = cx.weak_entity();
        window.on_window_should_close(cx, move |_, cx| {
            closing.update(cx, |this, cx| this.goes_back(cx)).ok();
            false
        });
        let subscriptions = [
            cx.observe(&cockpit, |_, _, cx| cx.notify()),
            cx.observe_window_bounds(window, |_, window, cx| remembers(window, cx)),
            cx.on_focus_lost(window, |this, window, cx| window.focus(&this.focus, cx)),
        ];
        remembers(window, cx);
        Self {
            cockpit,
            panel,
            shell,
            focus,
            title: String::new(),
            _subscriptions: subscriptions,
        }
    }

    fn is_named(&mut self, window: &mut Window, cx: &App) {
        let view = self.cockpit.read(cx);
        let session = view.session_of_the_panel();
        let session = session.map(|session| session.shown_title());
        let parts = [Some(view.panel_tab().label()), session];
        let title = parts.into_iter().flatten().collect::<Vec<_>>().join(", ");
        if self.title != title {
            window.set_window_title(&title);
            self.title = title;
        }
    }

    fn turns_to(&self, tab: PanelTab, window: &mut Window, cx: &mut Context<Self>) {
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.pick_panel(tab, window, cx));
    }

    fn acts(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
        act: impl FnOnce(&mut Cockpit, SessionId, &mut Window, &mut Context<Cockpit>),
    ) {
        self.cockpit.update(cx, |cockpit, cx| {
            if let Some(session) = cockpit.panel_session() {
                act(cockpit, session, window, cx);
            }
        });
    }

    fn goes_back(&self, cx: &mut Context<Self>) {
        let shell = self.shell.clone();
        cx.defer(move |cx| {
            shell
                .update(cx, |shell, cx| shell.takes_the_panel_back(cx))
                .ok();
        });
    }
}

impl Render for PanelWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.is_named(window, cx);
        let theme = cx.theme();
        div()
            .size_full()
            .bg(theme.background)
            .text_color(theme.foreground)
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &CloseWindow, _, cx| this.goes_back(cx)))
            .on_action(cx.listener(|this, _: &PanelApart, _, cx| this.goes_back(cx)))
            .on_action(cx.listener(|this, _: &ShowChanges, window, cx| {
                this.turns_to(PanelTab::Changes, window, cx);
            }))
            .on_action(cx.listener(|this, _: &ShowPreview, window, cx| {
                this.turns_to(PanelTab::Preview, window, cx);
            }))
            .on_action(cx.listener(|this, _: &ShowTeam, window, cx| {
                this.turns_to(PanelTab::Team, window, cx);
            }))
            .on_action(cx.listener(|this, _: &ToggleTerminal, window, cx| {
                this.acts(window, cx, Cockpit::open_terminal_of);
            }))
            .on_action(cx.listener(|this, _: &NewTerminal, window, cx| {
                this.acts(window, cx, Cockpit::new_terminal_of);
            }))
            .on_action(cx.listener(|this, _: &RunProject, window, cx| {
                this.acts(window, cx, Cockpit::run_project_of);
            }))
            .child(self.panel.clone())
    }
}

impl Shell {
    pub fn panel_window(&self) -> Option<AnyWindowHandle> {
        self.apart.as_ref().map(|(window, _)| *window)
    }

    pub fn panel_in_its_window(&self) -> Option<&Entity<Panel>> {
        self.apart.as_ref().map(|(_, panel)| panel)
    }

    pub fn turn_the_panel_apart(&mut self, cx: &mut Context<Self>) {
        if self.cockpit.read(cx).panel_is_apart() {
            return self.takes_the_panel_back(cx);
        }
        let least = size(layout::PANEL_WINDOW_LEAST, layout::PANEL_WINDOW_LEAST);
        let usual = size(layout::PANEL_WINDOW_WIDTH, layout::PANEL_WINDOW_HEIGHT);
        let kept = layout_memory::current(cx).panel_window;
        let kept = layout_memory::restored_at_least(kept, least, cx);
        let place = kept.map(|(display, bounds)| (Some(display), bounds));
        let place = place.unwrap_or_else(|| (None, Bounds::centered(None, usual, cx)));
        self.puts_the_panel_apart(place, cx);
    }

    pub fn restores_the_panel(&mut self, cx: &mut Context<Self>) {
        let kept = layout_memory::current(cx);
        if kept.panel_window.is_some() {
            self.turn_the_panel_apart(cx);
            self.cockpit.update(cx, |cockpit, cx| {
                cockpit.keep_the_panel_with(kept.panel_stays_with, cx);
            });
        }
    }

    fn puts_the_panel_apart(&mut self, (display_id, bounds): Place, cx: &mut Context<Self>) {
        let options = WindowOptions {
            display_id,
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(layout::PANEL_WINDOW_LEAST, layout::PANEL_WINDOW_LEAST)),
            ..column_head::window_options()
        };
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.panel_stands_apart(true, cx));
        let cockpit = self.cockpit.clone();
        let beside = (self.session.clone(), self.trees.clone());
        let shell = cx.weak_entity();
        let opened = gpui_kit::open_window(options, cx, move |window, cx| {
            cx.new(|cx| PanelWindow::new(cockpit, beside, shell, window, cx))
        });
        self._opening = cx.spawn(async move |this, cx| {
            let opened = opened.await;
            this.update(cx, |this, cx| match opened {
                Ok((window, view)) => {
                    let here = (this.window, this.panel.clone());
                    let there = (window, view.read(cx).panel.clone());
                    this.apart = Some(there.clone());
                    cx.defer(move |cx| hands_over(&here, &there, cx));
                    cx.notify();
                }
                Err(error) => {
                    tracing::warn!(%error, "the panel has no window of its own");
                    this.cockpit
                        .update(cx, |cockpit, cx| cockpit.panel_stands_apart(false, cx));
                }
            })
            .ok();
        });
    }

    fn takes_the_panel_back(&mut self, cx: &mut Context<Self>) {
        let Some(there) = self.apart.take() else {
            return;
        };
        let here = (self.window, self.panel.clone());
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.panel_stands_apart(false, cx));
        layout_memory::change(cx, |kept| {
            kept.panel_window = None;
            kept.panel_stays_with = None;
        });
        cx.defer(move |cx| {
            hands_over(&there, &here, cx);
            there
                .0
                .update(cx, |_, window, _| window.remove_window())
                .ok();
            here.0
                .update(cx, |_, window, cx| offscreen::bring_forward(window, cx))
                .ok();
        });
    }

    pub(super) fn shows_the_panel_window(&self, types: Option<SessionId>, cx: &mut App) {
        let Some(there) = self.panel_window() else {
            return;
        };
        let terminals = self.cockpit.read(cx).terminals().clone();
        cx.defer(move |cx| {
            let shows = |_: AnyView, window: &mut Window, cx: &mut App| {
                offscreen::bring_forward(window, cx);
                if let Some(session) = types {
                    terminals.update(cx, |terminals, cx| {
                        terminals.focus_active(session, window, cx);
                    });
                }
            };
            there.update(cx, shows).ok();
        });
    }
}
