mod carried;
mod earlier;
mod foot;
mod group;
mod keys;
mod lines;
mod menu;
mod moves;
mod nav;
mod room;
mod row;
mod stay;

use std::cell::Cell;
use std::collections::HashSet;
use std::rc::Rc;

use ade_core::{ProjectId, SessionId, time};
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Entity, FocusHandle, KeystrokeEvent, Pixels, ScrollHandle,
    Subscription, TestSupportExt, WeakFocusHandle, Window, canvas, div,
};

use crate::cockpit::{Cockpit, GroupKey};
use crate::commits::cut_below;
use crate::focus::Walk;
use crate::motion::Plate;
use crate::names::Names;
use crate::page::scrolled;
use crate::theme::layout;
use crate::tokens::space;
use crate::{ids, release};
pub(crate) use carried::CarriedSession;
pub(crate) use group::quiet_logo;
use keys::Spot;
use lines::Line;
pub(crate) use lines::Row;
use moves::Plated;
pub(crate) use room::{Block, Placed, Rooms};
pub(crate) use row::{Look, name_script, room_for_a_name, words};
pub(crate) use stay::{Growth, Stay};

const QUIET_UNFOLDED: &str = "quiet-projects-unfolded";

pub struct Sidebar {
    cockpit: Entity<Cockpit>,
    collapsed: HashSet<GroupKey>,
    quiet_unfolded: bool,
    rooms: Rooms<Line>,
    names: Names,
    plate: Plate<lines::Place>,
    walk: Walk<Spot>,
    came_from: Option<WeakFocusHandle>,
    around: FocusHandle,
    scroll: ScrollHandle,
    overflows: Rc<Cell<bool>>,
    pointed: Option<SessionId>,
    pointed_project: Option<ProjectId>,
    over_project: Option<ProjectId>,
    over: Option<SessionId>,
    _subscriptions: [Subscription; 3],
}

impl Sidebar {
    pub fn new(cockpit: Entity<Cockpit>, cx: &mut Context<Self>) -> Self {
        let updating = release::update(cx);
        let list = cx.weak_entity();
        let subscriptions = [
            cx.intercept_keystrokes(move |event, window, cx| {
                let kept = list.update(cx, |list, cx| list.keeps_a_tab(event, window, cx));
                if kept.unwrap_or_default() {
                    cx.stop_propagation();
                }
            }),
            cx.observe(&cockpit, |_, _, cx| cx.notify()),
            cx.observe(&updating, |_, _, cx| cx.notify()),
        ];
        Self {
            cockpit,
            collapsed: HashSet::new(),
            quiet_unfolded: false,
            rooms: Rooms::default(),
            names: Names::default(),
            plate: Plate::default(),
            walk: Walk::new(cx),
            came_from: None,
            around: cx.focus_handle(),
            scroll: ScrollHandle::new(),
            overflows: Rc::default(),
            pointed: None,
            pointed_project: None,
            over_project: None,
            over: None,
            _subscriptions: subscriptions,
        }
    }

    fn overflow_watch(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let (scroll, overflows) = (self.scroll.clone(), Rc::clone(&self.overflows));
        let view = cx.entity();
        canvas(
            move |_, window, cx| {
                let found = scroll.max_offset().y > Pixels::ZERO;
                if overflows.replace(found) != found {
                    window.defer(cx, move |_, cx| view.update(cx, |_, cx| cx.notify()));
                }
            },
            |_, (), _, _| {},
        )
        .absolute()
        .size_0()
    }

    pub fn tall(&self, cx: &App) -> Pixels {
        let lines = self.lines(cx);
        let list = lines.iter().map(Line::height);
        let lines = layout::HAIRLINE * 3.;
        list.fold(foot::tall() + space::S2 + lines, |all, line| all + line)
    }

    pub fn take_the_keyboard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let held = window.focused(cx);
        self.came_from = held.map(|held| held.downgrade());
        self.walk.focus().focus(window, cx);
        cx.notify();
    }

    pub(crate) fn around(&self) -> &FocusHandle {
        &self.around
    }

    fn keeps_a_tab(
        &mut self,
        event: &KeystrokeEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let pressed = &event.keystroke;
        let held = pressed.modifiers;
        let is_a_tab = pressed.key == "tab" && !(held.platform || held.control || held.alt);
        let is_inside =
            self.cockpit.read(cx).projects_open() && self.around.contains_focused(window, cx);
        if !is_a_tab || !is_inside {
            return false;
        }
        match held.shift {
            true => window.focus_prev(cx),
            false => window.focus_next(cx),
        }
        if !self.around.contains_focused(window, cx) {
            self.walk.focus().focus(window, cx);
        }
        cx.notify();
        true
    }

    pub(super) fn is_walked_by_keys(&self, window: &Window, cx: &App) -> bool {
        self.walk.holds(window, cx) && window.last_input_was_keyboard()
    }

    pub fn gives_the_keyboard_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let came_from = self.came_from.take();
        if let Some(back) = came_from.and_then(|back| back.upgrade()) {
            back.focus(window, cx);
        }
    }

    pub(super) fn leaves(&mut self, cx: &mut Context<Self>) {
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.close_projects(cx));
    }

    pub fn is_collapsed(&self, key: GroupKey) -> bool {
        self.collapsed.contains(&key)
    }

    pub fn folded(&self) -> Vec<String> {
        let mut folded: Vec<String> = self.collapsed.iter().map(|key| key.name()).collect();
        folded.extend(self.quiet_unfolded.then(|| QUIET_UNFOLDED.to_owned()));
        folded.sort_unstable();
        folded
    }

    pub fn restore_folded(&mut self, names: &[String], cx: &mut Context<Self>) {
        self.collapsed = names
            .iter()
            .filter_map(|name| GroupKey::named(name))
            .collect();
        self.quiet_unfolded = names.iter().any(|name| name == QUIET_UNFOLDED);
        cx.notify();
    }

    fn toggle(&mut self, key: GroupKey, cx: &mut Context<Self>) {
        if !self.collapsed.remove(&key) {
            self.collapsed.insert(key);
        }
        cx.notify();
    }

    fn line(
        &self,
        line: &Line,
        plate: Plated,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        match line {
            Line::Label { key, title } => self.label_row(*key, title, window, cx),
            Line::Projects => self.projects_label(cx),
            Line::Project { project, holds } => {
                self.project_line(project, *holds, plate, window, cx)
            }
            Line::Session(row) => self.late_row(row, plate, time::now(), cx),
            Line::Earlier {
                project,
                archived,
                count,
            } => self.earlier_line((*project, *archived, *count), window, cx),
            Line::More { project, archived } => self.more_line(*project, *archived, window, cx),
            Line::Quiet(quiet) => self.quiet_projects(*quiet, window, cx),
            Line::Air(_) => div()
                .flex_none()
                .w_full()
                .h(line.height())
                .into_any_element(),
        }
    }
}

impl Render for Sidebar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let blocks = self.list(window, cx);
        let foot = self.foot(window, cx);
        let ink = cx.theme().sidebar_foreground;
        let (over, under) = (self.cockpit.clone(), self.cockpit.clone());
        let list = div()
            .id(ids::SIDEBAR_LIST)
            .relative()
            .flex_1()
            .min_h_0()
            .w_full()
            .on_mouse_move(move |_, _, cx| over.update(cx, |over, cx| over.point_at_the_list(cx)))
            .on_hover(move |is_over, _, cx| {
                if !is_over {
                    under.update(cx, |under, cx| under.point_away_from_the_list(cx));
                }
            })
            .on_key_down(cx.listener(|this, event, window, cx| {
                this.walked(event, window, cx);
            }))
            .child(scrolled(
                ids::SIDEBAR_GROUPS,
                &self.scroll,
                v_flex()
                    .relative()
                    .px(space::S2)
                    .pb(space::S2)
                    .children(blocks),
                cx,
            ))
            .child(self.overflow_watch(cx))
            .when(self.overflows.get(), |list| {
                let below = self.scroll.max_offset().y + self.scroll.offset().y;
                list.when(below > Pixels::ZERO, |list| {
                    list.child(cut_below(cx).id(ids::SIDEBAR_EDGE).test_support())
                })
            });
        v_flex()
            .relative()
            .size_full()
            .text_color(ink)
            .child(list)
            .child(foot)
    }
}
