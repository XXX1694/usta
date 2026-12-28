use ade_core::{BusSubscription, EventBus};
use gpui_kit::component::{
    ActiveTheme, ResizableState, WindowExt as _, h_resizable, resizable_panel, v_flex,
};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyWindowHandle, Context, Entity, FocusHandle, Pixels, Subscription, Task, Window, div, px,
};

use crate::ages;
use crate::bar::{self, Around, Bar};
use crate::board::{self, BoardPage};
use crate::carried;
use crate::cockpit::{CenterView, Change, Cockpit, PanelWanted, Trouble};
use crate::column_head::{self, Rule};
use crate::commits::{Chronicle, Reader};
use crate::demo;
use crate::desk;
use crate::editor::page::CodePage;
use crate::editor::tabs;
use crate::fault;
use crate::field;
use crate::hints;
use crate::home::{self, Home};
use crate::ids;
use crate::kept::{kept, side_panel};
use crate::layout_memory;
use crate::look::Material;
use crate::notify::Notifier;
use crate::panel::Panel;
use crate::project::ProjectView;
use crate::release;
use crate::session::SessionView;
use crate::settings;
use crate::sidebar::Sidebar;
use crate::theme::layout;
use crate::toasts::{self, Side, Toast};
use crate::tokens::space;
use crate::triage::Triage;
use crate::variants::{self, VariantsPage};

mod apart;
mod beside;
mod columns;
mod drops;
mod holds;
mod islands;
mod notes;
mod parts;
mod passes;
mod remembers;
mod slide;
mod way_back;

use apart::Stand;
use slide::{Halves, Slides};

pub struct Shell {
    cockpit: Entity<Cockpit>,
    home: Entity<Home>,
    sidebar: Entity<Sidebar>,
    bar: Entity<Bar>,
    session: Entity<SessionView>,
    beside: Entity<SessionView>,
    beside_focus: FocusHandle,
    halves: Halves,
    panel: Entity<Panel>,
    triage: Entity<Triage>,
    apart: Option<Stand>,
    window: AnyWindowHandle,
    _opening: Task<()>,
    project: Entity<ProjectView>,
    board: Entity<BoardPage>,
    variants: Entity<VariantsPage>,
    code: Entity<CodePage>,
    chronicle: Entity<Chronicle>,
    reader: Entity<Reader>,
    columns: Entity<ResizableState>,
    panel_sized_for: Option<Pixels>,
    sidebar_was_seen: bool,
    slides: Slides,
    kept_widths: (Pixels, Pixels),
    notifier: Notifier,
    _ages: Task<()>,
    _desk: desk::Kept,
    _subscriptions: [Subscription; 12],
}

impl Shell {
    pub fn new(
        subscription: Option<BusSubscription>,
        replies: Option<EventBus>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        hints::wait_for_the_pointer(cx);
        let cockpit = cx.new(|cx| Cockpit::new(subscription, replies, cx));
        let chronicle = cx.new(|cx| Chronicle::new(cockpit.clone(), cx));
        let reader = cx.new(|cx| Reader::new(chronicle.clone(), cx));
        let sidebar = cx.new(|cx| Sidebar::new(chronicle.clone(), cx));
        let session = cx.new(|cx| SessionView::new(cockpit.clone(), window, cx));
        let beside = SessionView::behind(&session, &cockpit, window, cx);
        let beside_focus = cx.focus_handle();
        let panel = cx.new(|cx| Panel::new(cockpit.clone(), session.clone(), window, cx));
        let project = cx.new(|cx| ProjectView::new(cockpit.clone(), window, cx));
        let board = cx.new(|cx| BoardPage::new(cockpit.clone(), window, cx));
        let variants = cx.new(|cx| VariantsPage::new(cockpit.clone(), window, cx));
        let code = cx.new(|cx| CodePage::new(cockpit.clone(), window, cx));
        let columns = cx.new(|_| ResizableState::default());
        let width = window.viewport_size().width;
        cockpit.update(cx, |cockpit, cx| {
            cockpit.set_window_width(width, cx);
            cockpit.follow_window(window, cx);
        });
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
            cockpit.let_the_panel_wait_for_work(kept.panel_waits);
            cockpit.restore_pins(kept.pinned.clone(), cx);
            cockpit.restore_left_open(kept.left_open.clone(), cx);
            cockpit.was_closed_at(kept.left_at);
            cockpit.restore_pair(kept.beside.clone());
        });
        layout_memory::change(cx, |kept| kept.left_at = None);
        sidebar.update(cx, |sidebar, cx| {
            sidebar.restore_folded(&kept.folded, cx);
            sidebar.restore_commits(kept.commits_hidden, kept.commits_height.map(px), cx);
        });
        let updating = release::update(cx);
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
            cx.observe(&updating, |this, _, cx| {
                let view = this.cockpit.read(cx);
                if !view.sidebar_shown() {
                    cx.refresh_windows();
                    return;
                }
                let is_open = view.view() == CenterView::Settings;
                if is_open || release::turns(cx) {
                    cx.notify();
                }
            }),
            Self::lets_go_of_command(window, cx),
            Self::leads_back_to_the_search(&cockpit, window, cx),
            Self::follows_the_keyboard_beside(&beside_focus, window, cx),
            Self::keeps_the_keyboard(window, cx),
            cx.subscribe(&cockpit, |this, _, wanted: &PanelWanted, cx| {
                this.shows_the_panel_window(wanted.types, cx);
            }),
        ];
        let triage = Self::follows_the_triage((&cockpit, &session, &panel), window, cx);
        let ages = ages::kept_fresh(&cockpit, &sidebar, cx);
        let around = Around {
            sidebar: sidebar.clone(),
            session: session.clone(),
            services: panel.read(cx).services().clone(),
            code: code.clone(),
        };
        let bar = cx.new(|cx| Bar::new(cockpit.clone(), around, cx));
        Self {
            home: cx.new(|_| Home::new(cockpit.clone())),
            cockpit,
            sidebar,
            bar,
            session,
            beside,
            beside_focus,
            halves: Halves::default(),
            triage,
            panel,
            apart: None,
            window: window.window_handle(),
            _opening: Task::ready(()),
            project,
            board,
            variants,
            code,
            chronicle,
            reader,
            columns,
            panel_sized_for: None,
            sidebar_was_seen: false,
            slides: Slides::default(),
            kept_widths,
            notifier: Notifier::default(),
            _ages: ages,
            _desk: desk::keep(window, cx),
            _subscriptions: subscriptions,
        }
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let takes_files = self.takes_files(cx) && !window.has_active_dialog(cx);
        carried::takes(takes_files);
        let view = self.cockpit.read(cx);
        let shown = view.view();
        let in_session = shown == CenterView::Session && view.selected_session().is_some();
        let reads = view.commit_read().is_some();
        let fit = view.fit();
        let reads_here = reads && !fit.panel;
        let maximized = in_session && !reads && view.panel_is_whole();
        let widest = self.widest_panel(cx);
        if fit.panel {
            self.size_revealed_panel(widest, window, cx);
        }
        if fit.sidebar {
            self.size_revealed_sidebar(window, cx);
        }
        let view = self.cockpit.read(cx);
        let live = view.state().anyone_working();
        let widths = view.fit_widths();
        let left = if fit.sidebar {
            widths.sidebar
        } else {
            Pixels::ZERO
        };
        let panel_width = widths.panel.min(widest);
        let panel = fit.panel.then_some(panel_width);
        let is_alone = view.stands_alone() || view.team_is_whole();
        let page = (shown, view.shown_session(), is_alone);
        let wide = (widths.sidebar, panel_width);
        let spare = islands::Lies::spare(widths.window);
        let moving = self.slides.follow(page, fit, wide, spare, window, cx);
        let strip = demo::strip(cx);
        let bar = bar::placed(&self.bar, window, cx);
        let lies = islands::Lies::of(fit, widths.window, strip.is_some() || bar.is_some());
        let slot = widths.window - left - panel.unwrap_or(Pixels::ZERO);
        let columns = field::Columns {
            left: Pixels::ZERO,
            center: slot - lies.middle.across(),
            panel,
        };
        let arriving = view.stands_alone();
        let zones = if maximized
            || arriving
            || reads
            || fit.beside
            || matches!(
                shown,
                CenterView::Project(_)
                    | CenterView::Board
                    | CenterView::Variants(_)
                    | CenterView::Code
                    | CenterView::Settings
            ) {
            Vec::new()
        } else if in_session {
            match self.session.read(cx).row_count() {
                0 if self.cockpit.read(cx).shows_first_tasks(cx) => Vec::new(),
                0 => field::beside_nothing(columns),
                _ => field::beside_text(columns),
            }
        } else {
            field::beside_page(columns, home::PAGE.px())
        };
        if !in_session || maximized {
            self.halves.are_away();
        }
        let landing = in_session.then(|| self.landing(cx)).flatten();
        let shut = self.cockpit.read(cx).fault_of_history();
        let is_at_home = shown == CenterView::Home && !reads_here && shut.is_none();
        let center = if let Some(shut) = shut {
            fault::alone(shut, &self.cockpit, cx).into_any_element()
        } else if reads_here {
            kept(&self.reader)
        } else if maximized {
            self.panel.clone().into_any_element()
        } else if in_session {
            self.chats(columns.center, window, cx)
        } else if matches!(shown, CenterView::Project(_)) {
            self.project.clone().into_any_element()
        } else if shown == CenterView::Board {
            kept(&self.board)
        } else if matches!(shown, CenterView::Variants(_)) {
            self.variants.clone().into_any_element()
        } else if shown == CenterView::Code {
            self.code.clone().into_any_element()
        } else if shown == CenterView::Settings {
            settings::settings(&self.cockpit, window, cx)
        } else {
            let left_the_chat = self.session.read(cx).holds_the_keyboard(window, cx);
            let by_the_mouse = !window.last_input_was_keyboard();
            let is_free = left_the_chat || by_the_mouse || window.focused(cx).is_none();
            let is_free = is_free && !window.has_active_dialog(cx);
            home::placed(&self.home, is_free, cx)
        };
        let foot = match in_session {
            true => self.session.read(cx).foot_height(),
            false => Pixels::ZERO,
        };
        let backdrop = (!zones.is_empty()).then(|| field::field(zones, foot, live, window, cx));
        let code_tabs = (shown == CenterView::Code).then(|| tabs::tabs(&self.code, window, cx));
        let running = match shown {
            _ if in_session || reads_here => None,
            CenterView::Settings => settings::running_head(&self.cockpit, window, cx),
            CenterView::Project(_) => self.project.read(cx).running_head(cx),
            _ => None,
        };
        let head = (!in_session && !reads_here).then(|| {
            column_head::column_head(
                ids::PAGE_HEAD,
                Rule::Open,
                column_head::row(&self.cockpit, space::S3, true, window, cx)
                    .when(shown == CenterView::Board, |row| {
                        row.child(board::way_back(&self.cockpit, cx))
                    })
                    .when(matches!(shown, CenterView::Variants(_)), |row| {
                        variants::head(row, &self.variants, cx)
                    })
                    .children(code_tabs)
                    .children(running),
                cx,
            )
        });
        let side = match shown == CenterView::Home {
            true => Side::Bottom,
            false => Side::Top,
        };
        let [aside, beside] = moving;
        let page = self.cockpit.read(cx).page_focus().clone();
        let center = v_flex()
            .relative()
            .size_full()
            .children(backdrop)
            .when(!is_at_home, |center| {
                center.child(div().absolute().size_0().track_focus(&page))
            })
            .children(head)
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(Slides::carry(&moving, center))
                    .children(landing),
            )
            .children([aside.leaves(cx), beside.leaves(cx)].into_iter().flatten())
            .children(toasts::layer(side, cx));
        v_flex()
            .relative()
            .size_full()
            .text_color(cx.theme().foreground)
            .on_modifiers_changed(cx.listener(Self::holds_a_key))
            .on_key_down(cx.listener(Self::leaves_the_settings))
            .capture_key_up(cx.listener(Self::lets_go_of_a_key))
            .capture_any_mouse_down(cx.listener(Self::stays_here))
            .on_drag_move(carried::wakes_the_pointer)
            .on_drag_move(cx.listener(Self::carried_over))
            .on_file_drop_exit(cx.listener(|shell, _, _, cx| shell.carried_away(cx)))
            .on_drop(cx.listener(Self::dropped))
            .child(desk::ground(window, cx))
            .child(hints::follow_the_pointer())
            .child(
                div().flex_1().min_h_0().child(
                    h_resizable(ids::SHELL_COLUMNS)
                        .with_state(&self.columns)
                        .with_handle_appearance(Slides::dividers())
                        .child(
                            resizable_panel()
                                .size(self.kept_widths.0)
                                .size_range(layout::SIDEBAR_RANGE)
                                .fixed()
                                .visible(fit.sidebar)
                                .child(aside.over(
                                    ids::ISLAND_SIDEBAR,
                                    (lies.left, Material::Chrome),
                                    kept(&self.sidebar),
                                    cx,
                                )),
                        )
                        .child(resizable_panel().child(Slides::between(
                            ids::ISLAND_CENTRE,
                            &moving,
                            (lies.middle, Material::Pane),
                            center,
                            cx,
                        )))
                        .child(
                            resizable_panel()
                                .size(self.kept_widths.1)
                                .size_range(layout::panel_range().start..widest)
                                .fixed()
                                .visible(fit.panel)
                                .child(beside.over(
                                    ids::ISLAND_PANEL,
                                    (lies.right, Material::Pane),
                                    match reads {
                                        true => kept(&self.reader),
                                        false => side_panel(&self.panel, &self.cockpit, cx),
                                    },
                                    cx,
                                )),
                        ),
                ),
            )
            .children(strip)
            .children(bar)
            .children(release::frame(window, cx))
    }
}
