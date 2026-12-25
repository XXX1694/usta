use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyWindowHandle, App, Bounds, Context, DisplayId, Entity, FocusHandle, Pixels, Subscription,
    WeakEntity, Window, WindowBounds, WindowOptions, div, size,
};

use super::Shell;
use crate::cockpit::Cockpit;
use crate::column_head;
use crate::layout_memory;
use crate::offscreen;
use crate::panel::Panel;
use crate::session::SessionView;
use crate::shortcuts::{CloseWindow, PanelApart};
use crate::theme::layout;

type Place = (Option<DisplayId>, Bounds<Pixels>);

pub(super) struct PanelWindow {
    cockpit: Entity<Cockpit>,
    panel: Entity<Panel>,
    shell: WeakEntity<Shell>,
    focus: FocusHandle,
    title: String,
    _subscriptions: [Subscription; 2],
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
        session: Entity<SessionView>,
        shell: WeakEntity<Shell>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let panel = cx.new(|cx| Panel::new(cockpit.clone(), session, window, cx));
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
            .child(self.panel.clone())
    }
}

impl Shell {
    pub fn panel_window(&self) -> Option<AnyWindowHandle> {
        self.apart.as_ref().map(|(window, _)| *window)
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
        let (cockpit, session) = (self.cockpit.clone(), self.session.clone());
        let shell = cx.weak_entity();
        let opened = gpui_kit::open_window(options, cx, move |window, cx| {
            cx.new(|cx| PanelWindow::new(cockpit, session, shell, window, cx))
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

    pub(super) fn shows_the_panel_window(&self, cx: &mut App) {
        if let Some(window) = self.panel_window() {
            cx.defer(move |cx| {
                window
                    .update(cx, |_, window, cx| offscreen::bring_forward(window, cx))
                    .ok();
            });
        }
    }
}
