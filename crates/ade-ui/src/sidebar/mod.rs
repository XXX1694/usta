mod commits;
mod earlier;
mod foot;
mod group;
mod keys;
mod lines;
mod menu;
mod nav;
mod room;
mod row;

use std::cell::Cell;
use std::collections::HashSet;
use std::rc::Rc;

use ade_core::{SessionId, time};
use gpui_kit::assets::IconName;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Entity, Focusable as _, Pixels, ScrollHandle, Subscription,
    TestSupportExt, Window, canvas, div,
};

use crate::cockpit::{CenterView, Cockpit, GroupKey};
use crate::column_head::{self, Rule};
use crate::commits::{Chronicle, fade_below};
use crate::focus::Walk;
use crate::motion::{self, Reveal};
use crate::page::scrolled;
use crate::shortcuts::NewSession;
use crate::tokens::{Type, space};
use crate::{ids, new_session};
pub(crate) use group::quiet_logo;
use keys::Spot;
use lines::Line;
use nav::{hint, nav_row};
pub(crate) use room::{Block, Placed, Rooms, Stay};

const NOTHING_FOUND: &str = "No matches";

pub struct Sidebar {
    cockpit: Entity<Cockpit>,
    search: Entity<InputState>,
    collapsed: HashSet<GroupKey>,
    rooms: Rooms<Line>,
    sought: String,
    walk: Walk<Spot>,
    scroll: ScrollHandle,
    overflows: Rc<Cell<bool>>,
    pointed: Option<SessionId>,
    over: Option<SessionId>,
    commits: commits::Commits,
    _subscriptions: [Subscription; 3],
}

impl Sidebar {
    pub fn new(chronicle: Entity<Chronicle>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let cockpit = chronicle.read(cx).cockpit().clone();
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Search"));
        let subscriptions = [
            cx.observe(&cockpit, |_, _, cx| cx.notify()),
            cx.observe(&search, |_, _, cx| cx.notify()),
            cx.subscribe(&search, |_, _, event: &InputEvent, cx| {
                if matches!(
                    event,
                    InputEvent::Change | InputEvent::Focus | InputEvent::Blur
                ) {
                    cx.notify();
                }
            }),
        ];
        Self {
            cockpit,
            search,
            collapsed: HashSet::new(),
            rooms: Rooms::default(),
            sought: String::new(),
            walk: Walk::new(cx),
            scroll: ScrollHandle::new(),
            overflows: Rc::default(),
            pointed: None,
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

    pub fn searching(&self, cx: &App) -> gpui_kit::FocusHandle {
        self.search.read(cx).focus_handle(cx)
    }

    pub fn focus_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.search
            .update(cx, |search, cx| search.focus(window, cx));
    }

    pub fn is_collapsed(&self, key: GroupKey) -> bool {
        self.collapsed.contains(&key)
    }

    pub fn folded(&self) -> Vec<String> {
        let mut folded: Vec<String> = self.collapsed.iter().map(|key| key.name()).collect();
        folded.sort_unstable();
        folded
    }

    pub fn restore_folded(&mut self, names: &[String], cx: &mut Context<Self>) {
        self.collapsed = names
            .iter()
            .filter_map(|name| GroupKey::named(name))
            .collect();
        cx.notify();
    }

    fn toggle(&mut self, key: GroupKey, cx: &mut Context<Self>) {
        if !self.collapsed.remove(&key) {
            self.collapsed.insert(key);
        }
        cx.notify();
    }

    fn query(&self, cx: &App) -> String {
        self.search.read(cx).value().trim().to_owned()
    }

    fn list(
        &mut self,
        query: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let lines = self.lines(query, cx);
        self.walk_along(&lines, window, cx);
        let is_reading = self.cockpit.read(cx).is_reading_the_store();
        let moves = query.is_empty() && self.sought == query && !is_reading && !cx.reduce_motion();
        query.clone_into(&mut self.sought);
        if lines.is_empty() && !query.is_empty() {
            self.rooms = Rooms::default();
            return vec![nothing_found(cx)];
        }
        self.rooms.settle(lines, moves, motion::now(cx));
        let blocks = self.rooms.blocks();
        let mut drawn = Vec::new();
        for block in blocks {
            self.draw(block, &mut drawn, window, cx);
        }
        drawn
    }

    fn draw(
        &self,
        block: Block<Line>,
        drawn: &mut Vec<AnyElement>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (open, since) = match block.stay {
            Stay::Stands => {
                drawn.extend(block.lines.iter().map(|line| self.line(line, window, cx)));
                return;
            }
            Stay::Comes(since) => (true, since),
            Stay::Leaves(since) => (false, since),
        };
        window.request_animation_frame();
        let reveal = Reveal::new(&ids::SIDEBAR_GROUPS.into(), open, Some(since), window, cx);
        let heights = block.lines.iter().map(Line::height);
        let natural = heights.fold(Pixels::ZERO, |total, height| total + height);
        let moved = |line: &Line| {
            let place = line.place();
            self.rooms.stands(|other| other.place() == place)
        };
        let body: Vec<AnyElement> = match !open && block.lines.iter().any(moved) {
            true => vec![div().flex_none().h(natural).into_any_element()],
            false => {
                let lines = block.lines.iter();
                lines.map(|line| self.line(line, window, cx)).collect()
            }
        };
        drawn.push(reveal.clip(v_flex().w_full().children(body), natural));
    }

    fn line(&self, line: &Line, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        match line {
            Line::Label { key, title } => self.label_row(*key, title, window, cx),
            Line::Projects => self.projects_label(cx),
            Line::Project { project, holds } => self.project_line(project, *holds, window, cx),
            Line::Session { session, height } => {
                let shown = self.cockpit.read(cx).shown_session() == Some(session.id);
                self.late_row(session, *height, shown, time::now(), cx)
            }
            Line::Earlier {
                project,
                archived,
                count,
            } => self.earlier_line((*project, *archived, *count), window, cx),
            Line::More { project, archived } => self.more_line(*project, *archived, window, cx),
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
            "Home",
            at_home,
            window,
            cx,
        );
        let search = self.search_row(window, cx);
        let begin = nav_row(
            ids::SIDEBAR_NEW_SESSION,
            IconName::SquarePen,
            "New session",
            false,
            window,
            cx,
        );
        let keys = hint(&NewSession, window, cx);
        let (homeward, launcher) = (self.cockpit.clone(), self.cockpit.clone());
        v_flex()
            .flex_none()
            .px(space::S2)
            .child(
                home.on_click(move |_, _, cx| {
                    homeward.update(cx, |cockpit, cx| cockpit.show_home(cx));
                })
                .test_support(),
            )
            .child(search)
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

fn nothing_found(cx: &App) -> AnyElement {
    div()
        .id(ids::SIDEBAR_NOTHING)
        .mt(space::S3)
        .px(space::S3)
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .child(NOTHING_FOUND)
        .test_support()
        .into_any_element()
}

impl Render for Sidebar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let query = self.query(cx);
        let blocks = self.list(&query, window, cx);
        let navigation = self.navigation(window, cx);
        let foot = self.foot(window, cx);
        let theme = cx.theme();
        let head = column_head::column_head(
            ids::SIDEBAR_HEAD,
            Rule::Open,
            column_head::sidebar_row(&self.cockpit, window, cx),
            cx,
        );
        let list = div()
            .relative()
            .size_full()
            .on_key_down(cx.listener(|this, event, window, cx| {
                this.walked(event, window, cx);
            }))
            .child(scrolled(
                ids::SIDEBAR_GROUPS,
                &self.scroll,
                v_flex().px(space::S2).pb(space::S3).children(blocks),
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
            .size_full()
            .text_color(ink)
            .child(head)
            .child(navigation)
            .child(middle)
            .child(foot)
    }
}
