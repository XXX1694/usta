mod carried;
mod commits;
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
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Context, Entity, FocusHandle, Pixels, ScrollHandle, Subscription, TestSupportExt,
    Window, canvas, div,
};

use crate::cockpit::{CenterView, Cockpit, GroupKey};
use crate::column_head::{self, Rule};
use crate::commits::{Chronicle, fade_below};
use crate::focus::Walk;
use crate::names::Names;
use crate::page::scrolled;
use crate::shortcuts::{NewSession, OpenPalette};
use crate::tips::{self, Tip};
use crate::tokens::space;
use crate::{command_palette, ids, new_session, release};
pub(crate) use carried::CarriedSession;
pub(crate) use group::quiet_logo;
use keys::Spot;
use lines::Line;
pub(crate) use lines::Row;
use moves::{Plate, Plated};
use nav::{hint, keys as keys_of, nav_row};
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
    plate: Plate,
    walk: Walk<Spot>,
    finder: FocusHandle,
    scroll: ScrollHandle,
    overflows: Rc<Cell<bool>>,
    pointed: Option<SessionId>,
    pointed_project: Option<ProjectId>,
    over: Option<SessionId>,
    commits: commits::Commits,
    _subscriptions: [Subscription; 2],
}

impl Sidebar {
    pub fn new(chronicle: Entity<Chronicle>, cx: &mut Context<Self>) -> Self {
        let cockpit = chronicle.read(cx).cockpit().clone();
        let updating = release::update(cx);
        let subscriptions = [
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
            finder: cx.focus_handle().tab_stop(true),
            scroll: ScrollHandle::new(),
            overflows: Rc::default(),
            pointed: None,
            pointed_project: None,
            over: None,
            commits: commits::Commits::new(chronicle, cx),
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
            Line::Queue(count) => self.queue_line(*count, window, cx),
            Line::Air(_) => div()
                .flex_none()
                .w_full()
                .h(line.height())
                .into_any_element(),
        }
    }

    fn navigation(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let at_home = self.cockpit.read(cx).view() == CenterView::Home;
        let home = nav_row(
            ids::SIDEBAR_HOME,
            IconName::House,
            say::commands::home(),
            at_home,
            window,
            cx,
        );
        let search = nav_row(
            ids::SIDEBAR_SEARCH,
            IconName::Search,
            say::sidebar::search(),
            false,
            window,
            cx,
        );
        let opens = keys_of(&OpenPalette, window, cx);
        let begin = nav_row(
            ids::SIDEBAR_NEW_SESSION,
            IconName::SquarePen,
            say::commands::new_session(),
            false,
            window,
            cx,
        );
        let keys = hint(&NewSession, window, cx);
        let [homeward, finder, launcher] = [(); 3].map(|()| self.cockpit.clone());
        v_flex()
            .flex_none()
            .px(space::S2)
            .child(
                home.on_click(move |_, _, cx| {
                    homeward.update(cx, |cockpit, cx| cockpit.show_home(cx));
                })
                .test_support(),
            )
            .child(
                search
                    .children(opens)
                    .on_click(move |_, window, cx| command_palette::open(&finder, window, cx))
                    .test_support()
                    .track_focus(&self.finder),
            )
            .child(
                begin
                    .children(keys)
                    .on_click(move |_, window, cx| {
                        new_session::open(&launcher, None, window, cx);
                    })
                    .test_support(),
            )
    }
}

impl Render for Sidebar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let blocks = self.list(window, cx);
        let navigation = self.navigation(window, cx);
        let foot = self.foot(window, cx);
        let tip = tips::line(Tip::NextNeedsYou, &self.cockpit, cx);
        let theme = cx.theme();
        let head = column_head::column_head(
            ids::SIDEBAR_HEAD,
            Rule::Open,
            column_head::sidebar_row(&self.cockpit, window, cx),
            cx,
        );
        let (over, under) = (self.cockpit.clone(), self.cockpit.clone());
        let list = div()
            .id(ids::SIDEBAR_LIST)
            .relative()
            .size_full()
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
                    .pb(space::S3)
                    .children(blocks),
                cx,
            ))
            .child(self.overflow_watch(cx))
            .when(self.overflows.get(), |list| {
                let below = self.scroll.max_offset().y + self.scroll.offset().y;
                list.when(below > Pixels::ZERO, |list| {
                    list.child(fade_below(cx).id(ids::SIDEBAR_EDGE).test_support())
                })
            })
            .into_any_element();
        let ink = theme.sidebar_foreground;
        let middle = self.with_commits(list, window, cx);
        v_flex()
            .relative()
            .size_full()
            .text_color(ink)
            .child(head)
            .child(navigation)
            .children(tip.map(|tip| div().flex_none().px(space::S5).child(tip)))
            .child(middle)
            .child(foot)
            .children(release::flying(cx))
    }
}
