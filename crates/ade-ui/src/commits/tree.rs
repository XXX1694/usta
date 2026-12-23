use std::ops::Range;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use ade_core::ProjectId;
use ade_git::{CommitId, History, Name};
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Entity, FocusHandle, KeyDownEvent, Pixels, Role, ScrollHandle,
    Subscription, TestSupportExt, Window, div, point,
};

use super::acts;
use super::around::{fade_above, fade_below, more_branches, where_i_am};
use super::chronicle::{Chronicle, Page};
use super::grove::grove;
use super::live::{Agent, Places, places};
use super::look::{Lanes, Look};
use super::paint::Arriving;
use super::row::{Row, row};
use super::shape::Shape;
use super::state;
use crate::cockpit::Cockpit;
use crate::ids;
use crate::motion;
use crate::page::rolled;
use crate::shortcuts::FocusComposer;
use crate::tokens::{commits as token, motion as time, space};

const COMMITS: &str = "Commits";
const PAGE: f32 = 0.85;

struct Laid {
    turn: (Option<ProjectId>, u64),
    history: Arc<History>,
    shape: Arc<Shape>,
    places: Arc<Places>,
    agents: Vec<Agent>,
    kept: u16,
}

pub struct Tree {
    chronicle: Entity<Chronicle>,
    focus: FocusHandle,
    at: Option<CommitId>,
    scroll: ScrollHandle,
    laid: Option<Laid>,
    pointed: Option<PathBuf>,
    _chronicle: Subscription,
}

impl Tree {
    pub fn new(chronicle: Entity<Chronicle>, cx: &mut Context<Self>) -> Self {
        let follows = cx.observe(&chronicle, |_, _, cx| cx.notify());
        Self {
            chronicle,
            focus: cx.focus_handle().tab_stop(true),
            at: None,
            scroll: ScrollHandle::new(),
            laid: None,
            pointed: None,
            _chronicle: follows,
        }
    }

    fn cockpit(&self, cx: &App) -> Entity<Cockpit> {
        self.chronicle.read(cx).cockpit().clone()
    }

    fn is_open(&self, id: CommitId, cx: &App) -> bool {
        let opened = self.chronicle.read(cx).opened();
        opened.is_some_and(|opened| opened.read.id == id)
    }

    fn row(
        &self,
        look: &Look,
        at: usize,
        ink: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(commit) = look.history.commit(at) else {
            return div().into_any_element();
        };
        let id = commit.id;
        let maker = self.chronicle.read(cx).maker_of(id);
        let told = Row {
            commit,
            at,
            chosen: self.is_open(id, cx),
            lit: self.at == Some(id) && self.focus.is_focused(window),
            ink,
        };
        let menu = acts::menu(&self.chronicle, id, maker);
        row(look, &told, window, cx)
            .on_click(cx.listener(move |this, _, _, cx| this.press(id, cx)))
            .test_support()
            .context_menu(menu)
            .into_any_element()
    }

    fn press(&mut self, id: CommitId, cx: &mut Context<Self>) {
        self.at = Some(id);
        let Some(project) = self.chronicle.read(cx).project() else {
            return;
        };
        self.cockpit(cx)
            .update(cx, |cockpit, cx| cockpit.read_commit(project, id, cx));
        cx.notify();
    }

    pub(crate) fn point_at(&mut self, folder: Option<PathBuf>, cx: &mut Context<Self>) {
        if self.pointed != folder {
            self.pointed = folder;
            cx.notify();
        }
    }

    fn agents(&self, cx: &App) -> Vec<Agent> {
        let chronicle = self.chronicle.read(cx);
        let project = chronicle.project();
        project.map_or_else(Vec::new, |project| chronicle.agents(project, cx))
    }

    fn lay(&mut self, history: Arc<History>, cx: &App) {
        let turn = self.chronicle.read(cx).turn();
        let agents = self.agents(cx);
        let before = self.laid.take();
        let known = |laid: &Laid| laid.turn == turn;
        if let Some(laid) = before.as_ref().filter(|laid| known(laid))
            && laid.agents == agents
        {
            self.laid = before;
            return;
        }
        let shape = match &before {
            Some(laid) if known(laid) => Arc::clone(&laid.shape),
            _ => Arc::new(Shape::of(&history)),
        };
        let before = before.filter(|before| before.turn.0 == turn.0);
        match &before {
            Some(before) => self.keep_the_place(before, &history, &shape),
            None => self.scroll.set_offset(point(Pixels::ZERO, Pixels::ZERO)),
        }
        if self.at.is_some_and(|at| history.place_of(at).is_none()) {
            self.at = None;
        }
        let as_before = before
            .filter(|before| before.history.shows_every_branch() == history.shows_every_branch());
        let kept = as_before.map_or(0, |before| before.kept);
        self.laid = Some(Laid {
            turn,
            shape,
            places: Arc::new(places(&history, &agents)),
            kept: kept.max(kept_lanes(&history, &agents)),
            history,
            agents,
        });
    }

    fn keep_the_place(&self, before: &Laid, history: &History, shape: &Shape) {
        let offset = self.scroll.offset();
        let hidden = -offset.y;
        if hidden <= Pixels::ZERO {
            return;
        }
        let at = before.shape.row_at(hidden);
        let row = before.history.commit(at);
        if let Some(now) = row.and_then(|commit| history.place_of(commit.id)) {
            let into = hidden - before.shape.top(at);
            let y = -(shape.top(now) + into);
            self.scroll.set_offset(point(offset.x, y));
        }
    }

    fn look(&self, width: Pixels, cx: &App) -> Option<Rc<Look>> {
        let laid = self.laid.as_ref()?;
        let history = &laid.history;
        let chronicle = self.chronicle.read(cx);
        let lanes = match history.shows_every_branch() {
            true => Lanes::fit(history.width().max(laid.kept), width),
            false => Lanes::few(laid.kept),
        };
        let project = chronicle.project();
        let opened = chronicle.opened().map(|opened| opened.read.id);
        Some(Rc::new(Look {
            room: width,
            chosen: opened.and_then(|id| history.place_of(id)),
            lanes,
            here: history.head().and_then(|id| history.place_of(id)),
            open: project.and_then(|project| chronicle.open_folder(project, cx)),
            pointed: self.pointed.clone(),
            places: Arc::clone(&laid.places),
            history: Arc::clone(history),
            shape: Arc::clone(&laid.shape),
        }))
    }

    fn arriving(&self, shape: &Shape, window: &Window, cx: &App) -> Arriving {
        let arrived = self.chronicle.read(cx).arrived();
        let Some(arrived) = arrived.filter(|_| self.scroll.offset().y >= Pixels::ZERO) else {
            return Arriving::NOTHING;
        };
        let share = motion::progress(true, Some(arrived.at), time::ROOM, window, cx);
        Arriving {
            rows: arrived.rows,
            by: shape.top(arrived.rows) * (1.0 - share),
            ink: share,
        }
    }

    fn rows(&self, look: Rc<Look>, window: &Window, cx: &Context<Self>) -> impl IntoElement {
        let arriving = self.arriving(&look.shape, window, cx);
        let (tree, drawn) = (cx.entity(), Rc::clone(&look));
        let build = move |seen: Range<usize>, window: &mut Window, cx: &mut App| {
            tree.update(cx, |tree, cx| {
                seen.map(|at| tree.row(&drawn, at, arriving.ink_of(at), window, cx))
                    .collect()
            })
        };
        grove(look, arriving, build)
    }

    fn keys(&self, cx: &Context<Self>) -> AnyElement {
        div()
            .id(ids::COMMITS_KEYS)
            .absolute()
            .top_0()
            .left_0()
            .size_0()
            .role(Role::List)
            .aria_label(COMMITS)
            .on_key_down(cx.listener(|this, event, window, cx| {
                if this.key(event, window, cx) {
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .test_support()
            .track_focus(&self.focus)
            .into_any_element()
    }

    pub(crate) fn whole(
        &mut self,
        width: Pixels,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let page = self.chronicle.read(cx).page();
        let history = match page {
            Some(Page::Written(history)) if !history.is_empty() => history,
            other => return state::instead(other, &self.chronicle, cx),
        };
        self.lay(Arc::clone(&history), cx);
        let Some(look) = self.look(width, cx) else {
            return state::instead(None, &self.chronicle, cx);
        };
        let hidden = -self.scroll.offset().y;
        let room = self.scroll.bounds().size.height;
        let below = look.shape.whole() + space::S3 - hidden - room;
        let here = where_i_am(&history, cx).map(|row| {
            row.on_click(cx.listener(|this, _, _, cx| this.go_home(cx)))
                .test_support()
        });
        let more = more_branches(&history, cx).map(|row| {
            row.on_click(cx.listener(|this, _, _, cx| {
                this.chronicle
                    .update(cx, |chronicle, cx| chronicle.toggle_every_branch(cx));
            }))
            .test_support()
        });
        let rows = self.rows(look, window, cx);
        let body = div().px(space::S2).pb(space::S3).child(rows);
        v_flex()
            .size_full()
            .children(here)
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(self.keys(cx))
                    .child(rolled(ids::COMMITS_SCROLL, &self.scroll, body))
                    .when(hidden > Pixels::ZERO, |view| view.child(fade_above(cx)))
                    .when(below > Pixels::ZERO, |view| view.child(fade_below(cx))),
            )
            .children(more)
            .into_any_element()
    }

    fn go_home(&mut self, cx: &mut Context<Self>) {
        let Some((id, y)) = self.laid.as_ref().and_then(|laid| {
            let id = laid.history.head()?;
            Some((id, laid.shape.top(laid.history.place_of(id)?)))
        }) else {
            return;
        };
        self.at = Some(id);
        let last = self.scroll.max_offset().y;
        self.scroll.set_offset(point(Pixels::ZERO, -y.min(last)));
        cx.notify();
    }

    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if event.keystroke.modifiers.modified() {
            return false;
        }
        let Some((history, shape)) = self
            .laid
            .as_ref()
            .map(|laid| (Arc::clone(&laid.history), Arc::clone(&laid.shape)))
        else {
            return false;
        };
        let Some(last) = history.len().checked_sub(1) else {
            return false;
        };
        let here = self.at.and_then(|id| history.place_of(id));
        let page = self.scroll.bounds().size.height * PAGE;
        let next = match (event.keystroke.key.as_str(), here) {
            ("up", Some(at)) => at.saturating_sub(1),
            ("down", Some(at)) => (at + 1).min(last),
            ("down" | "home", _) => 0,
            ("up" | "end", _) => last,
            ("pagedown", at) => shape.row_at(shape.top(at.unwrap_or(0)) + page).min(last),
            ("pageup", at) => shape.row_at((shape.top(at.unwrap_or(0)) - page).max(Pixels::ZERO)),
            ("enter" | "space", Some(at)) if !event.is_held => {
                if let Some(commit) = history.commit(at) {
                    self.press(commit.id, cx);
                }
                return true;
            }
            ("escape", _) => {
                let closed = self
                    .cockpit(cx)
                    .update(cx, |cockpit, cx| cockpit.leave_commit(cx));
                if !closed {
                    window.dispatch_action(Box::new(FocusComposer), cx);
                }
                return true;
            }
            _ => return false,
        };
        self.at = history.commit(next).map(|commit| commit.id);
        self.bring_into_view(&shape, next);
        true
    }

    fn bring_into_view(&self, shape: &Shape, at: usize) {
        let offset = self.scroll.offset();
        let room = self.scroll.bounds().size.height;
        let (top, bottom) = (shape.top(at), shape.top(at + 1));
        let y = if top + offset.y < Pixels::ZERO {
            -top
        } else if bottom + offset.y > room {
            room - bottom
        } else {
            return;
        };
        self.scroll.set_offset(point(offset.x, y));
    }

    pub fn take_keyboard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
        cx.notify();
        if self.at.is_none() {
            let history = self.chronicle.read(cx).history();
            self.at = history.and_then(|history| {
                let opened = self
                    .chronicle
                    .read(cx)
                    .opened()
                    .map(|opened| opened.read.id);
                opened.or(history.head())
            });
        }
    }
}

fn kept_lanes(history: &History, agents: &[Agent]) -> u16 {
    let at_work = |name: &&Name| {
        let folder = name.folder.as_ref();
        !name.here && agents.iter().any(|agent| Some(&agent.folder) == folder)
    };
    let names = (0..history.len()).flat_map(|at| history.names(at));
    let beside = u16::try_from(names.filter(at_work).count()).unwrap_or(token::FEW);
    history
        .width()
        .max(beside.saturating_add(1))
        .min(token::FEW)
}
