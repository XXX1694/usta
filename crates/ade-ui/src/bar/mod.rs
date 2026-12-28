mod acts;
pub mod cell;
mod face;
pub mod facts;
pub mod fit;
mod keys;
mod pop;
mod proven;
mod reading;
mod rooms;
pub mod told;

use std::time::Instant;

use ade_words as say;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Entity, EntityId, FocusHandle, Role, Size, Subscription, Task,
    TestSupportExt, WeakFocusHandle, Window, div, point,
};

use self::cell::{Row, What};
use self::facts::{Facts, Reading};
use self::fit::Side;
use self::rooms::{Drawn, Ground, Rooms};
use crate::cockpit::Cockpit;
use crate::editor::page::CodePage;
use crate::focus::Walk;
use crate::kept::still;
use crate::look::ActiveLook as _;
use crate::motion::now;
use crate::panel::ServicesView;
use crate::prefs::AppPrefs;
use crate::session::SessionView;
use crate::sidebar::Sidebar;
use crate::tokens::bar::{EDGE, HEIGHT, MIDDLE, PAD};
use crate::tokens::motion::{AGES, SECOND};
use crate::tokens::{Type, face as letters, size};
use crate::{ids, prefs, release};

pub struct Around {
    pub sidebar: Entity<Sidebar>,
    pub session: Entity<SessionView>,
    pub services: Entity<ServicesView>,
    pub code: Entity<CodePage>,
}

pub struct Bar {
    cockpit: Entity<Cockpit>,
    sidebar: Entity<Sidebar>,
    session: Entity<SessionView>,
    services: Entity<ServicesView>,
    code: Entity<CodePage>,
    hears: Option<(EntityId, Subscription)>,
    reading: Option<Reading>,
    open: Option<What>,
    opened_from: Option<WeakFocusHandle>,
    pop_focus: FocusHandle,
    facts: Facts,
    row: Row,
    rooms: Rooms,
    walk: Walk<What>,
    came_from: Option<WeakFocusHandle>,
    counted: Option<Instant>,
    was_flying: bool,
    _counts_later: Option<Task<()>>,
    _fades: Option<Task<()>>,
    _minutes: Task<()>,
    _subscriptions: [Subscription; 5],
}

pub(crate) fn is_shown(cockpit: &Cockpit, cx: &App) -> bool {
    prefs::read(cx).status_bar && !cockpit.stands_alone()
}

pub fn shows(is_shown: bool, cx: &mut App) {
    prefs::change(cx, |prefs| prefs.status_bar = is_shown);
}

pub(crate) fn placed(bar: &Entity<Bar>, window: &Window, cx: &App) -> Option<AnyElement> {
    let is_here = is_shown(bar.read(cx).cockpit.read(cx), cx);
    let has_a_fault = bar.read(cx).facts.has_a_fault_of_the_app();
    (is_here || has_a_fault).then(|| {
        let bar = still(bar.clone(), HEIGHT.px(), true, window);
        div().flex_none().w_full().child(bar).into_any_element()
    })
}

impl Bar {
    pub fn new(cockpit: Entity<Cockpit>, around: Around, cx: &mut Context<Self>) -> Self {
        let Around {
            sidebar,
            session,
            services,
            code,
        } = around;
        let updating = release::update(cx);
        let subscriptions = [
            cx.observe(&cockpit, |bar, _, cx| bar.looks(cx)),
            cx.observe(&updating, |bar, _, cx| bar.looks(cx)),
            cx.observe(&services, |bar, _, cx| bar.looks(cx)),
            cx.observe(&code, |bar, _, cx| bar.hears_the_code(cx)),
            cx.observe_global::<AppPrefs>(Self::looks),
        ];
        let minutes = cx.spawn(async move |bar, cx| {
            loop {
                cx.background_executor().timer(AGES).await;
                if bar.update(cx, |bar, cx| bar.looks(cx)).is_err() {
                    return;
                }
            }
        });
        let facts = Facts::of(&cockpit, &services, cx);
        Self {
            row: told::row(&facts, prefs::read(cx).status_bar),
            facts,
            cockpit,
            sidebar,
            session,
            services,
            code,
            hears: None,
            reading: None,
            open: None,
            opened_from: None,
            pop_focus: cx.focus_handle(),
            rooms: Rooms::default(),
            walk: Walk::new(cx),
            came_from: None,
            counted: None,
            was_flying: false,
            _counts_later: None,
            _fades: None,
            _minutes: minutes,
            _subscriptions: subscriptions,
        }
    }

    pub fn row(&self) -> &Row {
        &self.row
    }

    pub fn reads(&mut self, reading: Option<Reading>, cx: &mut Context<Self>) {
        self.reading = reading;
        self.looks(cx);
    }

    fn counts_once_a_second(&mut self, facts: &mut Facts, cx: &Context<Self>) {
        let (Some(new), Some(old)) = (&mut facts.chat, &self.facts.chat) else {
            return;
        };
        let is_a_count = new.id == old.id && new.changes.is_some() && old.changes.is_some();
        if new.changes == old.changes {
            return;
        }
        let at = now(cx);
        let passed = self.counted.map(|counted| at.duration_since(counted));
        let left = passed.and_then(|passed| SECOND.checked_sub(passed));
        let Some(left) = left.filter(|left| is_a_count && !left.is_zero()) else {
            self.counted = Some(at);
            return;
        };
        new.changes = old.changes;
        self._counts_later = Some(cx.spawn(async move |bar, cx| {
            cx.background_executor().timer(left).await;
            bar.update(cx, |bar, cx| bar.looks(cx)).ok();
        }));
    }

    fn looks(&mut self, cx: &mut Context<Self>) {
        let mut facts = Facts::of(&self.cockpit, &self.services, cx);
        let reading = self.reading.clone();
        facts.reading = reading.or_else(|| Reading::of_the_code(cx));
        self.counts_once_a_second(&mut facts, cx);
        let row = told::row(&facts, prefs::read(cx).status_bar);
        let chat = |facts: &Facts| facts.chat.as_ref().map(|chat| chat.id);
        let is_another_chat = chat(&facts) != chat(&self.facts);
        self.facts = facts;
        let is_gone = |what: What| !row.cells().any(|cell| cell.what == what);
        if self
            .open
            .is_some_and(|open| is_another_chat || is_gone(open))
        {
            self.open = None;
        }
        if self.row != row {
            self.row = row;
            cx.notify();
        }
    }

    fn shows_the_feather_its_place(&self, window: &Window, cx: &App) {
        let Size { width, height } = window.viewport_size();
        let facts = Facts {
            offered: release::offered(&self.cockpit, cx),
            ..self.facts.clone()
        };
        let row = told::row(&facts, true);
        let placed = fit::fit(row, width, |cell| face::wide(cell, window, cx));
        let cell = placed.iter().find(|it| it.cell.what == What::Version);
        if let Some(cell) = cell {
            let from_the_right = EDGE + cell.width - PAD - size::ICON_SM.px() / 2.;
            let place = point(width - from_the_right, height - HEIGHT.px() / 2.);
            release::lands_at(place, cx);
        }
    }

    fn lays_out(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Vec<Drawn> {
        let is_flying = release::is_on_its_way(cx);
        if std::mem::replace(&mut self.was_flying, is_flying) || is_flying {
            self.looks(cx);
        }
        if release::is_falling(cx) {
            self.shows_the_feather_its_place(window, cx);
        }
        let ground = Ground {
            room: window.viewport_size().width,
            letters: letters::META.px(),
            chat: self.facts.chat.as_ref().map(|chat| chat.id),
            is_at_home: self.facts.is_at_home,
            tongue: say::tongue(),
        };
        let row = self.row.clone();
        let placed = fit::fit(row, ground.room, |cell| face::wide(cell, window, cx));
        let at = now(cx);
        self.rooms.follow(placed, ground, at, cx.reduce_motion());
        if is_flying || self.rooms.moves(at) {
            window.request_animation_frame();
        }
        self._fades = self.rooms.fades_in(at).map(|left| {
            cx.spawn(async move |bar, cx| {
                cx.background_executor().timer(left).await;
                bar.update(cx, |_, cx| cx.notify()).ok();
            })
        });
        let drawn = self.rooms.drawn(at);
        let here = drawn.iter().filter(|cell| !cell.is_leaving);
        let order = here.map(|cell| cell.cell.what).collect();
        let is_held = self.walk.holds(window, cx);
        self.walk.lay(order, None, is_held);
        drawn
    }
}

impl Render for Bar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let drawn = self.lays_out(window, cx);
        let popover = self.popover(&drawn, window, cx);
        let (left, right): (Vec<Drawn>, Vec<Drawn>) =
            drawn.into_iter().partition(|cell| cell.side == Side::Left);
        let mut side = |cells: Vec<Drawn>, bar: &Self, cx: &mut Context<Self>| {
            let cells = cells.iter().map(|cell| bar.cell(cell, window, cx));
            h_flex()
                .flex_none()
                .h_full()
                .children(cells.collect::<Vec<_>>())
        };
        let (left, right) = (side(left, self, cx), side(right, self, cx));
        let falls = release::flying(window.viewport_size().height, cx);
        let (theme, glass) = (cx.theme(), cx.look().glass);
        h_flex()
            .id(ids::BAR)
            .relative()
            .w_full()
            .h(HEIGHT)
            .px(EDGE)
            .border_t_1()
            .border_color(glass.hair)
            .bg(glass.chrome)
            .type_meta()
            .tabular()
            .text_color(theme.muted_foreground)
            .role(Role::Group)
            .aria_label(say::bar::status())
            .on_key_down(cx.listener(Self::walked))
            .child(left)
            .child(div().flex_1().min_w(MIDDLE))
            .child(right)
            .children(falls)
            .children(popover)
            .test_support()
    }
}
