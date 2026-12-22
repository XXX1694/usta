use ade_core::{AgentStatus, BusSubscription, EventBus, SessionId};
use gpui_kit::assets::IconName;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::notification::{Notification, NotificationDelivery};
use gpui_kit::component::{
    ActiveTheme, ResizableState, TitleBar, h_flex, h_resizable, resizable_panel, v_flex,
};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Context, Entity, Pixels, SharedString, Subscription, TestSupportExt, Window, div,
};

use crate::cockpit::{CenterView, Change, Cockpit, Trouble};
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
    columns: Entity<ResizableState>,
    panel_sized: bool,
    notifier: Notifier,
    _subscriptions: [Subscription; 5],
}

const SIDEBAR_COLUMN: usize = 0;
const PANEL_COLUMN: usize = 2;

struct SessionNote;

fn waits(status: AgentStatus) -> bool {
    matches!(
        status,
        AgentStatus::NeedsYou | AgentStatus::GateFailed | AgentStatus::Failed
    )
}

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
        let columns = cx.new(|_| ResizableState::default());
        let width = window.viewport_size().width;
        cockpit.update(cx, |cockpit, cx| cockpit.set_window_width(width, cx));
        let subscriptions = [
            cx.observe(&cockpit, |this, _, cx| {
                this.drop_toasts_of_the_open_session(cx);
                cx.notify();
            }),
            cx.subscribe_in(&cockpit, window, |this, _, change: &Change, window, cx| {
                this.announce(*change, window, cx);
            }),
            cx.subscribe_in(&cockpit, window, |_, _, trouble: &Trouble, window, cx| {
                let toast = Toast::error(trouble.message.clone())
                    .title(trouble.title.clone())
                    .key(trouble.key.clone());
                toasts::push(toast, window, cx);
            }),
            cx.observe_window_bounds(window, |this, window, cx| {
                let width = window.viewport_size().width;
                this.cockpit
                    .update(cx, |cockpit, cx| cockpit.set_window_width(width, cx));
            }),
            cx.observe(&columns, |this, _, cx| this.columns_changed(cx)),
        ];
        Self {
            cockpit,
            sidebar,
            session,
            panel,
            project,
            columns,
            panel_sized: false,
            notifier: Notifier::default(),
            _subscriptions: subscriptions,
        }
    }

    fn columns_changed(&mut self, cx: &mut Context<Self>) {
        let sizes = self.columns.read(cx).sizes().clone();
        let measured =
            |ix: usize, least: Pixels| sizes.get(ix).copied().filter(|size| *size >= least);
        let widths = self.cockpit.read(cx).fit_widths();
        let sidebar =
            measured(SIDEBAR_COLUMN, layout::SIDEBAR_RANGE.start).unwrap_or(widths.sidebar);
        let panel = measured(PANEL_COLUMN, layout::PANEL_RANGE.start).unwrap_or(widths.panel);
        self.cockpit.update(cx, |cockpit, cx| {
            cockpit.set_column_widths(sidebar, panel, cx)
        });
    }

    fn size_revealed_panel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.panel_sized {
            return;
        }
        self.panel_sized = true;
        let columns = self.columns.clone();
        window.defer(cx, move |window, cx| {
            columns.update(cx, |columns, cx| {
                columns.resize_panel(PANEL_COLUMN, layout::PANEL_WIDTH, window, cx);
            });
        });
    }

    fn announce(&mut self, change: Change, window: &mut Window, cx: &mut Context<Self>) {
        let id = match change {
            Change::Session(id) => id,
            Change::SessionRemoved(id) => {
                toasts::dismiss_key(&toasts::of_session(id), cx);
                return self.notifier.forget(id);
            }
            _ => return,
        };
        let view = self.cockpit.read(cx);
        let Some(session) = view.state().session(id).cloned() else {
            return;
        };
        let open = view.shown_session() == Some(id);
        let watching = open && window.is_window_active();
        let listed = view.view() == CenterView::Home;
        if !waits(session.agent_status) {
            toasts::dismiss_sticky(&toasts::of_session(id), cx);
        }
        let Some(note) = self.notifier.session(&session) else {
            return;
        };
        if watching {
            return;
        }
        let cockpit = self.cockpit.clone();
        if !listed && !open {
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

    fn drop_toasts_of_the_open_session(&self, cx: &mut Context<Self>) {
        if let Some(open) = self.cockpit.read(cx).shown_session() {
            toasts::dismiss_key(&toasts::of_session(open), cx);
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
                .key(toasts::of_session(id))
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
        let shown = self.cockpit.read(cx).sidebar_shown();
        let cockpit = self.cockpit.clone();
        TitleBar::new().child(
            h_flex()
                .w_full()
                .pr(space::S3)
                .gap(space::S4)
                .child(
                    Button::new(ids::SIDEBAR_TOGGLE)
                        .ghost()
                        .icon(if shown {
                            IconName::PanelLeftClose
                        } else {
                            IconName::PanelLeftOpen
                        })
                        .tooltip(if shown {
                            "Hide sidebar"
                        } else {
                            "Show sidebar"
                        })
                        .on_click(move |_, _, cx| {
                            cockpit.update(cx, |cockpit, cx| cockpit.toggle_sidebar(cx));
                        }),
                )
                .child(div().flex_1())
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
        let fit = view.fit();
        if fit.panel {
            self.size_revealed_panel(window, cx);
        }
        let view = self.cockpit.read(cx);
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
                            .with_state(&self.columns)
                            .child(
                                resizable_panel()
                                    .size(layout::SIDEBAR_WIDTH)
                                    .size_range(layout::SIDEBAR_RANGE)
                                    .fixed()
                                    .visible(fit.sidebar)
                                    .child(self.sidebar.clone()),
                            )
                            .child(resizable_panel().child(center))
                            .child(
                                resizable_panel()
                                    .size(layout::PANEL_WIDTH)
                                    .size_range(layout::PANEL_RANGE)
                                    .fixed()
                                    .visible(fit.panel)
                                    .child(self.panel.clone()),
                            ),
                    )
                    .children(toasts::layer(in_session, cx)),
            )
    }
}
