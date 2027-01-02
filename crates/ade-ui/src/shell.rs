use ade_core::{BusSubscription, EventBus};
use gpui_kit::component::{ActiveTheme, ResizableState, WindowExt as _, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyWindowHandle, Context, Entity, FocusHandle, Pixels, Subscription, Task, Window, div,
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
use crate::kept::kept;
use crate::layout_memory;
use crate::notify::Notifier;
use crate::panel::{Panel, Trees};
use crate::project::ProjectView;
use crate::release;
use crate::session::SessionView;
use crate::settings;
use crate::sidebar::Sidebar;
use crate::strip::{self, Strip};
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
mod projects;
mod remembers;
mod slide;
mod way_back;

use apart::Stand;
use slide::{Halves, Slides};

pub struct Shell {
    cockpit: Entity<Cockpit>,
    home: Entity<Home>,
    sidebar: Entity<Sidebar>,
    strip: Entity<Strip>,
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
    trees: Trees,
    columns: Entity<ResizableState>,
    panel_sized_for: Option<Pixels>,
    slides: Slides,
    listed_on: Option<slide::Page>,
    lists: bool,
    kept_width: Pixels,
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
        let trees = Trees::new(chronicle.clone(), cx);
        let sidebar = cx.new(|cx| Sidebar::new(cockpit.clone(), cx));
        let session = cx.new(|cx| SessionView::new(cockpit.clone(), window, cx));
        let beside = SessionView::behind(&session, &cockpit, window, cx);
        let beside_focus = cx.focus_handle();
        let panel = {
            let (session, trees) = (session.clone(), trees.clone());
            cx.new(|cx| Panel::new(cockpit.clone(), session, trees, window, cx))
        };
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
        let kept_width = layout_memory::panel_width(&kept);
        cockpit.update(cx, |cockpit, cx| {
            cockpit.restore_frame(kept_width, kept.panel_hidden, cx);
            cockpit.let_the_panel_wait_for_work(kept.panel_waits);
            if let Some(tab) = kept
                .panel_tab
                .as_deref()
                .and_then(crate::cockpit::PanelTab::from_kept)
            {
                cockpit.turn_the_panel_to(tab);
            }
            cockpit.restore_pins(kept.pinned.clone(), cx);
            cockpit.restore_left_open(kept.left_open.clone(), cx);
            cockpit.was_closed_at(kept.left_at);
            cockpit.restore_pair(kept.beside.clone());
        });
        layout_memory::change(cx, |kept| kept.left_at = None);
        sidebar.update(cx, |sidebar, cx| sidebar.restore_folded(&kept.folded, cx));
        let updating = release::update(cx);
        let subscriptions = [
            cx.observe(&cockpit, |this, _, cx| {
                this.puts_the_projects_away_when_the_page_turns(cx);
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
                let is_open = this.cockpit.read(cx).view() == CenterView::Settings;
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
            trees: trees.clone(),
            session: session.clone(),
            services: panel.read(cx).services().clone(),
            code: code.clone(),
        };
        let bar = cx.new(|cx| Bar::new(cockpit.clone(), around, cx));
        let strip = {
            let trees = trees.clone();
            cx.new(|cx| Strip::new(cockpit.clone(), trees, cx))
        };
        Self {
            home: cx.new(|_| Home::new(cockpit.clone())),
            cockpit,
            sidebar,
            strip,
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
            trees,
            columns,
            panel_sized_for: None,
            slides: Slides::default(),
            listed_on: None,
            lists: false,
            kept_width,
            notifier: Notifier::default(),
            _ages: ages,
            _desk: desk::keep(window, cx),
            _subscriptions: subscriptions,
        }
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.hands_the_keyboard_to_the_projects(window, cx);
        let takes_files = self.takes_files(cx) && !window.has_active_dialog(cx);
        carried::takes(takes_files);
        let view = self.cockpit.read(cx);
        let shown = view.view();
        let in_session = shown == CenterView::Session && view.selected_session().is_some();
        let reads = view.commit_read().is_some();
        let fit = view.fit();
        let maximized = in_session && !reads && view.panel_is_whole();
        let widest = self.widest_panel(cx);
        if fit.panel {
            self.size_revealed_panel(widest, window, cx);
        }
        let view = self.cockpit.read(cx);
        let live = view.state().anyone_working();
        let widths = view.fit_widths();
        let panel_width = widths.panel.min(widest);
        let panel = fit.panel.then_some(panel_width);
        let is_alone = view.stands_alone() || view.team_is_whole();
        let page = (shown, view.shown_session(), is_alone);
        let wide = (panel_width, islands::Lies::spare(widths.window));
        let moving = self.slides.follow(page, fit, wide, window, cx);
        let strip = demo::strip(cx);
        let bar = bar::placed(&self.bar, window, cx);
        let lies = islands::Lies::of(fit, widths.window, strip.is_some() || bar.is_some());
        let slot = widths.window - panel.unwrap_or(Pixels::ZERO);
        let columns = field::Columns {
            left: Pixels::ZERO,
            center: slot - lies.middle.across(),
            panel,
        };
        let arriving = view.stands_alone();
        let mut zones = if maximized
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
            Vec::new()
        };
        if !in_session || maximized {
            self.halves.are_away();
        }
        let landing = in_session.then(|| self.landing(cx)).flatten();
        let shut = self.cockpit.read(cx).fault_of_history();
        let is_shut = shut.is_some();
        let is_at_home = shown == CenterView::Home && !reads && !is_shut;
        let center = if let Some(shut) = shut {
            fault::alone(shut, &self.cockpit, cx).into_any_element()
        } else if reads {
            kept(&self.reader)
        } else if maximized {
            self.panel.clone().into_any_element()
        } else if in_session {
            let zones = std::mem::take(&mut zones);
            let stretch = self.tells_the_chat(zones, live, (&moving, lies), columns.center, cx);
            self.chats(columns.center, stretch, window, cx)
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
        let code_tabs = (shown == CenterView::Code).then(|| tabs::tabs(&self.code, window, cx));
        let running = match shown {
            _ if in_session || reads => None,
            CenterView::Project(_) => self.project.read(cx).running_head(cx),
            _ => None,
        };
        let has_a_head = matches!(
            shown,
            CenterView::Board | CenterView::Variants(_) | CenterView::Code
        );
        let (running, over_the_page) = match has_a_head {
            true => (running, None),
            false => (None, running),
        };
        let head = (!in_session && !reads && has_a_head).then(|| {
            column_head::column_head(
                ids::PAGE_HEAD,
                Rule::Open,
                column_head::row(space::S3)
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
        let chats = in_session && !maximized && !reads && !is_shut;
        let is_islands = shown == CenterView::Settings && !reads && !is_shut;
        let is_bare =
            chats || is_islands || is_at_home && home::lies_on_the_window(self.cockpit.read(cx));
        let side = match shown == CenterView::Home {
            true => (!(is_at_home && is_bare)).then_some(Side::Bottom),
            false => Some(Side::Top),
        };
        let backdrop =
            (!zones.is_empty()).then(|| field::field(zones, Pixels::ZERO, live, window, cx));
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
                    .children(over_the_page)
                    .children(landing),
            )
            .children(Slides::leaves(&moving, lies.right.across(), cx))
            .children(side.and_then(|side| toasts::layer(side, cx)));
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
            .child(strip::placed(&self.strip, window))
            .child(self.islands(lies, &moving, (fit, widest), (center, is_bare), cx))
            .children(self.projects(window, cx))
            .children(strip)
            .children(bar)
            .children(release::frame(window, cx))
    }
}
