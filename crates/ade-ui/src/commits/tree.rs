use std::collections::HashSet;
use std::ops::Range;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use ade_core::ProjectId;
use ade_git::{CommitId, History};
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Entity, FocusHandle, KeyDownEvent, Pixels, Role, ScrollHandle,
    Subscription, TestSupportExt, Window, div, point,
};

use super::acts;
use super::chronicle::{Chronicle, Page};
use super::grove::grove;
use super::look::{Lanes, Live, Look, live_lines};
use super::row::{Row, row};
use super::shape::Shape;
use super::state;
use crate::cockpit::Cockpit;
use crate::ids;
use crate::motion;
use crate::page::scrolled;
use crate::shortcuts::FocusComposer;
use crate::tokens::{motion as time, space};

const COMMITS: &str = "Commits";
const PAGE: f32 = 0.85;
const INK_FOLLOWS: f32 = 0.4;

struct Laid {
    turn: (Option<ProjectId>, u64),
    history: Arc<History>,
    shape: Arc<Shape>,
    live: Arc<Vec<Live>>,
    folders: HashSet<PathBuf>,
}

pub struct Tree {
    chronicle: Entity<Chronicle>,
    focus: FocusHandle,
    at: Option<CommitId>,
    scroll: ScrollHandle,
    laid: Option<Laid>,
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

    fn folders_at_work(&self, cx: &App) -> HashSet<PathBuf> {
        let cockpit = self.chronicle.read(cx).cockpit().read(cx);
        cockpit
            .state()
            .active_sessions()
            .map(|session| session.project_root.clone())
            .collect()
    }

    fn lay(&mut self, history: Arc<History>, cx: &App) {
        let turn = self.chronicle.read(cx).turn();
        let folders = self.folders_at_work(cx);
        let known = self.laid.take().filter(|laid| laid.turn == turn);
        if let Some(laid) = known {
            self.laid = Some(if laid.folders == folders {
                laid
            } else {
                Laid {
                    live: Arc::new(living(&laid.history, &folders)),
                    folders,
                    ..laid
                }
            });
            return;
        }
        let shape = Arc::new(Shape::of(&history));
        self.keep_the_place(&shape, cx);
        if self.at.is_some_and(|at| history.place_of(at).is_none()) {
            self.at = None;
        }
        self.laid = Some(Laid {
            turn,
            shape,
            live: Arc::new(living(&history, &folders)),
            history,
            folders,
        });
    }

    fn keep_the_place(&self, shape: &Shape, cx: &App) {
        let offset = self.scroll.offset();
        let arrived = self.chronicle.read(cx).arrived();
        if let Some(arrived) = arrived.filter(|_| offset.y < Pixels::ZERO) {
            let by = shape.top(arrived.rows);
            self.scroll.set_offset(point(offset.x, offset.y - by));
        }
    }

    fn look(&self, width: Pixels, cx: &App) -> Option<Rc<Look>> {
        let laid = self.laid.as_ref()?;
        let head = laid.history.head();
        let lanes = Lanes::fit(laid.history.width(), width);
        let opened = self
            .chronicle
            .read(cx)
            .opened()
            .map(|opened| opened.read.id);
        Some(Rc::new(Look {
            room: width,
            makers: self.chronicle.read(cx).makers(),
            chosen: opened.and_then(|id| laid.history.place_of(id)),
            lanes,
            here: head.and_then(|id| laid.history.place_of(id)),
            history: Arc::clone(&laid.history),
            shape: Arc::clone(&laid.shape),
            live: Arc::clone(&laid.live),
        }))
    }

    fn arriving(&self, window: &Window, cx: &App) -> (usize, f32) {
        let arrived = self.chronicle.read(cx).arrived();
        let Some(arrived) = arrived.filter(|_| self.scroll.offset().y >= Pixels::ZERO) else {
            return (0, 1.0);
        };
        let share = motion::progress(true, Some(arrived.at), time::ROOM, window, cx);
        (arrived.rows, share)
    }

    pub(crate) fn grown(
        &mut self,
        width: Pixels,
        most: Option<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<AnyElement, AnyElement> {
        let page = self.chronicle.read(cx).page();
        let history = match page {
            Some(Page::Written(history)) if !history.is_empty() => history,
            other => return Err(state::instead(other, &self.chronicle, cx)),
        };
        self.lay(history, cx);
        let Some(look) = self.look(width, cx) else {
            return Err(state::instead(None, &self.chronicle, cx));
        };
        let (new, share) = self.arriving(window, cx);
        let by = look.shape.top(new) * (1.0 - share);
        let ink = ((share - INK_FOLLOWS) / (1.0 - INK_FOLLOWS)).clamp(0.0, 1.0);
        let (tree, drawn) = (cx.entity(), Rc::clone(&look));
        let build = move |seen: Range<usize>, window: &mut Window, cx: &mut App| {
            tree.update(cx, |tree, cx| {
                seen.map(|at| {
                    let ink = if at < new { ink } else { 1.0 };
                    tree.row(&drawn, at, ink, window, cx)
                })
                .collect()
            })
        };
        let rows = grove(Rc::clone(&look), (new, by), build);
        let height = most.map(|most| look.shape.top(most.min(look.history.len())));
        Ok(div()
            .w_full()
            .when_some(height, |frame, height| frame.h(height).overflow_hidden())
            .child(rows)
            .into_any_element())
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
        match self.grown(width, None, window, cx) {
            Ok(rows) => div()
                .relative()
                .size_full()
                .child(self.keys(cx))
                .child(scrolled(
                    ids::COMMITS_SCROLL,
                    &self.scroll,
                    div().px(space::S2).pb(space::S3).child(rows),
                    cx,
                ))
                .into_any_element(),
            Err(instead) => instead,
        }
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

fn living(history: &History, folders: &HashSet<PathBuf>) -> Vec<Live> {
    let is_live = |at: usize| {
        history.names(at).iter().any(|name| {
            let folder = name.folder.as_ref();
            !name.here && folder.is_some_and(|folder| folders.contains(folder))
        })
    };
    let tips: Vec<usize> = (0..history.len()).filter(|at| is_live(*at)).collect();
    live_lines(history, &tips)
}
