use ade_core::{AgentStatus, BusSubscription, EventBus, SessionId};
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::notification::{Notification, NotificationDelivery};
use gpui_kit::component::{ActiveTheme, ResizableState, h_resizable, resizable_panel, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, Pixels, Subscription, Task, Window, div};

use crate::ages;
use crate::board::{self, BoardPage};
use crate::cockpit::{CenterView, Change, Cockpit, Trouble};
use crate::column_head::{self, Rule};
use crate::field;
use crate::home;
use crate::ids;
use crate::kept::{kept, side_panel};
use crate::layout_memory;
use crate::notify::{Note, Notifier};
use crate::panel::Panel;
use crate::prefs;
use crate::project::ProjectView;
use crate::session::SessionView;
use crate::settings;
use crate::sidebar::Sidebar;
use crate::theme::layout;
use crate::toasts::{self, Toast};
use crate::tokens::space;

pub struct Shell {
    cockpit: Entity<Cockpit>,
    sidebar: Entity<Sidebar>,
    session: Entity<SessionView>,
    panel: Entity<Panel>,
    project: Entity<ProjectView>,
    board: Entity<BoardPage>,
    columns: Entity<ResizableState>,
    panel_sized_for: Option<Pixels>,
    kept_widths: (Pixels, Pixels),
    notifier: Notifier,
    _ages: Task<()>,
    _subscriptions: [Subscription; 8],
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
        let board = cx.new(|cx| BoardPage::new(cockpit.clone(), window, cx));
        let columns = cx.new(|_| ResizableState::default());
        let width = window.viewport_size().width;
        cockpit.update(cx, |cockpit, cx| cockpit.set_window_width(width, cx));
        let kept = layout_memory::current(cx);
        let kept_widths = (
            layout_memory::sidebar_width(&kept),
            layout_memory::panel_width(&kept),
        );
        cockpit.update(cx, |cockpit, cx| {
            cockpit.restore_frame(
                kept_widths.0,
                kept_widths.1,
                kept.sidebar_hidden,
                kept.panel_hidden,
                cx,
            );
            cockpit.restore_pins(kept.pinned.clone(), cx);
        });
        sidebar.update(cx, |sidebar, cx| sidebar.restore_folded(&kept.folded, cx));
        let subscriptions = [
            cx.observe(&cockpit, |this, _, cx| {
                this.drop_toasts_of_the_open_session(cx);
                this.remember(cx);
                cx.notify();
            }),
            cx.observe(&sidebar, |this, _, cx| this.remember(cx)),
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
                if let Some(place) = layout_memory::place_of(window, cx) {
                    layout_memory::change(cx, |kept| kept.window = Some(place));
                }
            }),
            cx.observe(&columns, |this, _, cx| this.columns_changed(cx)),
            cx.observe_window_activation(window, |this, window, cx| {
                if window.is_window_active() {
                    this.cockpit
                        .update(cx, |cockpit, cx| cockpit.window_came_back(cx));
                }
            }),
            cx.observe_window_visibility(window, |this, shows, _, cx| {
                this.cockpit.update(cx, |cockpit, cx| {
                    cockpit.window_shows(shows.is_visible(), cx);
                });
            }),
        ];
        let ages = ages::kept_fresh(&cockpit, &sidebar, cx);
        Self {
            cockpit,
            sidebar,
            session,
            panel,
            project,
            board,
            columns,
            panel_sized_for: None,
            kept_widths,
            notifier: Notifier::default(),
            _ages: ages,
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
        let widest = self.widest_panel(cx);
        let panel = measured(PANEL_COLUMN, layout::PANEL_RANGE.start)
            .filter(|panel| *panel < widest || widths.panel < widest)
            .unwrap_or(widths.panel);
        self.cockpit.update(cx, |cockpit, cx| {
            cockpit.set_column_widths(sidebar, panel, cx)
        });
        self.remember(cx);
    }

    fn remember(&self, cx: &mut Context<Self>) {
        let view = self.cockpit.read(cx);
        let widths = view.fit_widths();
        let (sidebar_hidden, panel_hidden) = (view.sidebar_hidden(), view.panel_collapsed());
        let pinned = view.pinned().to_vec();
        let folded = self.sidebar.read(cx).folded();
        layout_memory::change(cx, |kept| {
            kept.sidebar_width = Some(widths.sidebar.into());
            kept.panel_width = Some(widths.panel.into());
            kept.sidebar_hidden = sidebar_hidden;
            kept.panel_hidden = panel_hidden;
            kept.pinned = pinned;
            kept.folded = folded;
        });
    }

    fn widest_panel(&self, cx: &App) -> Pixels {
        let view = self.cockpit.read(cx);
        if view.sidebar_shown() {
            layout::PANEL_RANGE.end
        } else {
            view.widest_panel()
        }
    }

    fn size_revealed_panel(&mut self, widest: Pixels, window: &mut Window, cx: &mut Context<Self>) {
        let wanted = match self.panel_sized_for {
            None => self.kept_widths.1,
            Some(_) => self.cockpit.read(cx).fit_widths().panel,
        };
        let width = wanted.min(widest);
        if self.panel_sized_for == Some(width) || self.columns.read(cx).is_resizing() {
            return;
        }
        self.panel_sized_for = Some(width);
        let columns = self.columns.clone();
        window.defer(cx, move |window, cx| {
            columns.update(cx, |columns, cx| {
                columns.resize_panel(PANEL_COLUMN, width, window, cx);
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
        let listed = view.view() == CenterView::Home || view.sidebar_shown();
        if !waits(session.agent_status) {
            toasts::dismiss_question(id, cx);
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
            Toast::warning(note.message.clone())
        } else {
            Toast::info(note.message.clone())
        };
        toasts::push(
            toast
                .about_session(id, note.urgent)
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

    pub fn board(&self) -> &Entity<BoardPage> {
        &self.board
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = self.cockpit.read(cx);
        let shown = view.view();
        let in_session = shown == CenterView::Session && view.selected_session().is_some();
        let maximized = in_session && view.terminal_maximized();
        let fit = view.fit();
        let widest = self.widest_panel(cx);
        if fit.panel {
            self.size_revealed_panel(widest, window, cx);
        }
        let view = self.cockpit.read(cx);
        let live = view.state().anyone_working();
        let widths = view.fit_widths();
        let left = if fit.sidebar {
            widths.sidebar
        } else {
            Pixels::ZERO
        };
        let panel = fit.panel.then_some(widths.panel.min(widest));
        let columns = field::Columns {
            left,
            center: widths.window - left - panel.unwrap_or(Pixels::ZERO),
            panel,
        };
        let blank = self.panel.read(cx).is_blank(cx);
        let zones = if maximized
            || matches!(
                shown,
                CenterView::Project(_) | CenterView::Board | CenterView::Settings
            ) {
            Vec::new()
        } else if in_session {
            match self.session.read(cx).row_count() {
                0 => field::beside_nothing(columns, blank),
                _ => field::beside_text(columns, blank),
            }
        } else {
            field::beside_page(columns, home::PAGE)
        };
        let center = if maximized {
            self.panel.clone().into_any_element()
        } else if in_session {
            kept(&self.session)
        } else if matches!(shown, CenterView::Project(_)) {
            self.project.clone().into_any_element()
        } else if shown == CenterView::Board {
            kept(&self.board)
        } else if shown == CenterView::Settings {
            settings::settings(&self.cockpit, window, cx)
        } else {
            home::home(&self.cockpit, window, cx)
        };
        let backdrop = (!zones.is_empty()).then(|| field::field(zones, live, window, cx));
        let theme = cx.theme();
        let head = (!in_session).then(|| {
            column_head::column_head(
                ids::PAGE_HEAD,
                Rule::Open,
                column_head::row(&self.cockpit, space::S3, true, window, cx)
                    .when(shown == CenterView::Board, |row| {
                        row.child(board::way_back(&self.cockpit, cx))
                    }),
                cx,
            )
        });
        let center = v_flex()
            .relative()
            .size_full()
            .children(head)
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(div().size_full().child(center)),
            )
            .children(toasts::layer(cx));
        div()
            .relative()
            .size_full()
            .bg(theme.background)
            .text_color(theme.foreground)
            .children(backdrop)
            .child(
                h_resizable(ids::SHELL_COLUMNS)
                    .with_state(&self.columns)
                    .child(
                        resizable_panel()
                            .size(self.kept_widths.0)
                            .size_range(layout::SIDEBAR_RANGE)
                            .fixed()
                            .visible(fit.sidebar)
                            .child(kept(&self.sidebar)),
                    )
                    .child(resizable_panel().child(center))
                    .child(
                        resizable_panel()
                            .size(self.kept_widths.1)
                            .size_range(layout::PANEL_RANGE.start..widest)
                            .fixed()
                            .visible(fit.panel)
                            .child(side_panel(&self.panel, &self.cockpit, cx)),
                    ),
            )
    }
}
