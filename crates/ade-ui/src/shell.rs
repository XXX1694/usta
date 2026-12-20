use ade_core::{BusSubscription, EventBus, SessionId};
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::notification::{Notification, NotificationDelivery};
use gpui_kit::component::{ActiveTheme, TitleBar, h_flex, h_resizable, resizable_panel, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, SharedString, Subscription, TestSupportExt, Window, div};

use crate::cockpit::{CenterView, Change, Cockpit};
use crate::field;
use crate::format::counted;
use crate::home;
use crate::ids;
use crate::notify::{Note, Notifier};
use crate::panel::Panel;
use crate::prefs;
use crate::project::ProjectView;
use crate::session::SessionView;
use crate::settings;
use crate::sidebar::Sidebar;
use crate::theme::layout;
use crate::toasts::{self, Toast};
use crate::tokens::{Type, space};
use crate::widgets::dot;

pub struct Shell {
    cockpit: Entity<Cockpit>,
    sidebar: Entity<Sidebar>,
    session: Entity<SessionView>,
    panel: Entity<Panel>,
    project: Entity<ProjectView>,
    notifier: Notifier,
    _subscriptions: [Subscription; 2],
}

struct SessionNote;

impl Shell {
    pub fn new(
        subscription: Option<BusSubscription>,
        replies: Option<EventBus>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let cockpit = cx.new(|cx| Cockpit::new(subscription, replies, cx));
        let sidebar = cx.new(|cx| Sidebar::new(cockpit.clone(), window, cx));
        let session = cx.new(|cx| SessionView::new(cockpit.clone(), window, cx));
        let panel = cx.new(|cx| Panel::new(cockpit.clone(), window, cx));
        let project = cx.new(|cx| ProjectView::new(cockpit.clone(), window, cx));
        let subscriptions = [
            cx.observe(&cockpit, |_, _, cx| cx.notify()),
            cx.subscribe_in(&cockpit, window, |this, _, change: &Change, window, cx| {
                this.announce(*change, window, cx);
            }),
        ];
        Self {
            cockpit,
            sidebar,
            session,
            panel,
            project,
            notifier: Notifier::default(),
            _subscriptions: subscriptions,
        }
    }

    fn announce(&mut self, change: Change, window: &mut Window, cx: &mut Context<Self>) {
        let id = match change {
            Change::Session(id) => id,
            Change::SessionRemoved(id) => return self.notifier.forget(id),
            _ => return,
        };
        let view = self.cockpit.read(cx);
        let Some(session) = view.state().session(id).cloned() else {
            return;
        };
        let active = window.is_window_active();
        let watching = active && view.view() == CenterView::Session && view.selected() == Some(id);
        let listed = view.view() == CenterView::Home;
        let Some(note) = self.notifier.session(&session) else {
            return;
        };
        if watching {
            return;
        }
        let cockpit = self.cockpit.clone();
        if !listed {
            self.toast(&note, id, window, cx);
        }
        if prefs::current(cx).system_notifications {
            let system = Notification::info(note.message)
                .id1::<SessionNote>(ids::session_note(id))
                .title(note.title)
                .delivery(NotificationDelivery::System)
                .on_click(move |_, _, cx| {
                    cockpit.update(cx, |cockpit, cx| cockpit.open_session(id, cx));
                });
            window.push_notification(system, cx);
        }
    }

    fn toast(&self, note: &Note, id: SessionId, window: &mut Window, cx: &mut Context<Self>) {
        let opener = self.cockpit.clone();
        let toast = if note.urgent {
            Toast::warning(note.message.clone()).sticky()
        } else {
            Toast::info(note.message.clone())
        };
        toasts::push(
            toast
                .key(format!("session-{id}"))
                .title(note.title.clone())
                .on_click(move |_, cx| {
                    opener.update(cx, |cockpit, cx| cockpit.open_session(id, cx));
                }),
            window,
            cx,
        );
    }

    pub fn cockpit(&self) -> &Entity<Cockpit> {
        &self.cockpit
    }

    pub fn sidebar(&self) -> &Entity<Sidebar> {
        &self.sidebar
    }

    pub fn session(&self) -> &Entity<SessionView> {
        &self.session
    }

    pub fn panel(&self) -> &Entity<Panel> {
        &self.panel
    }

    pub fn project(&self) -> &Entity<ProjectView> {
        &self.project
    }

    fn title_bar(&self, cx: &App) -> TitleBar {
        let theme = cx.theme();
        let waiting = self.cockpit.read(cx).state().needs_you_count();
        let missed = self.cockpit.read(cx).skipped_events();
        let text = if waiting == 1 {
            "1 needs you".to_owned()
        } else {
            format!("{waiting} need you")
        };
        TitleBar::new().child(
            h_flex()
                .w_full()
                .pr(space::S3)
                .justify_end()
                .gap(space::S4)
                .type_meta()
                .text_color(theme.muted_foreground)
                .when(missed > 0, |bar| {
                    bar.child(
                        div()
                            .id(ids::TITLE_MISSED)
                            .child(SharedString::from(format!(
                                "{} missed",
                                counted(usize::try_from(missed).unwrap_or(usize::MAX), "update")
                            )))
                            .test_support(),
                    )
                })
                .when(waiting > 0, |bar| {
                    bar.child(
                        h_flex()
                            .id(ids::TITLE_WAITING)
                            .gap(space::S1)
                            .child(dot(theme.warning))
                            .child(SharedString::from(text))
                            .test_support(),
                    )
                }),
        )
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = self.cockpit.read(cx);
        let shown = view.view();
        let in_session = shown == CenterView::Session && view.selected_session().is_some();
        let maximized = in_session && view.terminal_maximized();
        let panel_open = in_session && !view.panel_collapsed() && !maximized;
        let live = view.state().anyone_working();
        let column = if maximized || matches!(shown, CenterView::Project(_) | CenterView::Settings)
        {
            None
        } else if in_session {
            Some(layout::CONTENT_WIDTH)
        } else {
            Some(layout::INBOX_WIDTH)
        };
        let center = if maximized {
            self.panel.clone().into_any_element()
        } else if in_session {
            self.session.clone().into_any_element()
        } else if matches!(shown, CenterView::Project(_)) {
            self.project.clone().into_any_element()
        } else if shown == CenterView::Settings {
            settings::settings(window, cx)
        } else {
            home::home(&self.cockpit, window, cx)
        };
        let backdrop = column.map(|column| {
            let column = column.to_pixels(window.rem_size());
            field::field(column, live, window, cx)
        });
        let center = div()
            .relative()
            .size_full()
            .children(backdrop)
            .child(div().size_full().child(center));
        let theme = cx.theme();
        v_flex()
            .size_full()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(self.title_bar(cx))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(
                        h_resizable(ids::SHELL_COLUMNS)
                            .child(
                                resizable_panel()
                                    .size(layout::SIDEBAR_WIDTH)
                                    .size_range(layout::SIDEBAR_RANGE)
                                    .fixed()
                                    .child(self.sidebar.clone()),
                            )
                            .child(resizable_panel().child(center))
                            .child(
                                resizable_panel()
                                    .size(layout::PANEL_WIDTH)
                                    .size_range(layout::PANEL_RANGE)
                                    .fixed()
                                    .visible(panel_open)
                                    .child(self.panel.clone()),
                            ),
                    )
                    .children(toasts::layer(in_session, cx)),
            )
    }
}
