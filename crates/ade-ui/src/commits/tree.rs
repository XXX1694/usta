use std::ops::Range;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use ade_core::ProjectId;
use ade_git::{CommitId, History, Name};
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Entity, FocusHandle, Pixels, ScrollHandle, Subscription,
    TestSupportExt, Window, div, point,
};

use super::acts;
use super::around::{cut_above, cut_below, more_branches, the_end, where_i_am};
use super::arriving::Arriving;
use super::chronicle::{Arrived, Chronicle, Page};
use super::grove::grove;
use super::live::{Agent, Places, places};
use super::look::{Lanes, Look};
use super::makers::Makers;
use super::row::{Row, row};
use super::shape::{Shape, uncut};
use super::{state, words};
use crate::cockpit::Cockpit;
use crate::ids;
use crate::motion::{Edge, now};
use crate::page::rolled;
use crate::tokens::{commits as token, space};

pub(super) struct Laid {
    turn: (Option<ProjectId>, u64),
    pub(super) history: Arc<History>,
    pub(super) shape: Arc<Shape>,
    stood: Option<Arc<Shape>>,
    places: Arc<Places>,
    agents: Vec<Agent>,
    makers: Arc<Makers>,
    arrived: Option<Arrived>,
    kept: u16,
}

pub struct Tree {
    pub(super) chronicle: Entity<Chronicle>,
    pub(super) focus: FocusHandle,
    pub(super) at: Option<CommitId>,
    pub(super) scroll: ScrollHandle,
    pub(super) laid: Option<Laid>,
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

    pub(super) fn cockpit(&self, cx: &App) -> Entity<Cockpit> {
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
        let top = look.shape.top(at);
        let told = Row {
            commit,
            at,
            chosen: self.is_open(id, cx),
            lit: self.at == Some(id) && self.focus.is_focused(window),
            ink: ink * self.uncut(top, top + token::ROW),
            names_ink: ink * self.uncut(top, look.shape.top(at + 1)),
        };
        let menu = acts::menu(&self.chronicle, id, maker);
        let is_here = told.lit;
        row(look, &told, window, cx)
            .aria_selected(told.chosen || is_here)
            .when(is_here, |row| row.aria_active_descendant())
            .on_click(cx.listener(move |this, _, _, cx| this.press(id, cx)))
            .test_support()
            .context_menu(menu)
            .into_any_element()
    }

    fn uncut(&self, from: Pixels, to: Pixels) -> f32 {
        let (hidden, room) = (-self.scroll.offset().y, self.scroll.bounds().size.height);
        if room > Pixels::ZERO {
            uncut(from - hidden, to - hidden, room)
        } else {
            1.0
        }
    }

    pub(super) fn press(&mut self, id: CommitId, cx: &mut Context<Self>) {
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

    pub fn points_at(&self) -> Option<&Path> {
        self.pointed.as_deref()
    }

    fn agents(&self, cx: &App) -> Vec<Agent> {
        let chronicle = self.chronicle.read(cx);
        let project = chronicle.project();
        project.map_or_else(Vec::new, |project| chronicle.agents(project, cx))
    }

    fn lay(&mut self, history: Arc<History>, cx: &App) {
        let turn = self.chronicle.read(cx).turn();
        let agents = self.agents(cx);
        let makers = self.chronicle.read(cx).makers();
        let before = self.laid.take();
        let known = |laid: &Laid| laid.turn == turn;
        if let Some(laid) = before.as_ref().filter(|laid| known(laid))
            && laid.agents == agents
            && Arc::ptr_eq(&laid.makers, &makers)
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
        let kept = as_before.as_ref().map_or(0, |before| before.kept);
        let arrived = self.chronicle.read(cx).arrived();
        let stood = as_before.and_then(|before| {
            if before.arrived == arrived {
                return before.stood;
            }
            let arrived = arrived?;
            let first = history.commit(arrived.rows)?.id;
            let goes_on = before.history.commit(0).map(|commit| commit.id) == Some(first);
            goes_on.then_some(before.shape)
        });
        self.laid = Some(Laid {
            turn,
            shape,
            stood,
            places: Arc::new(places(&history, &agents, &makers)),
            kept: kept.max(kept_lanes(&history, &agents)),
            history,
            agents,
            makers,
            arrived,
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
        let home = |folder: PathBuf| history.home_of(&folder).unwrap_or(&folder).to_owned();
        let opened = chronicle.opened().map(|opened| opened.read.id);
        Some(Rc::new(Look {
            room: width,
            chosen: opened.and_then(|id| history.place_of(id)),
            lanes,
            here: history.head().and_then(|id| history.place_of(id)),
            open: project
                .and_then(|project| chronicle.open_folder(project, cx))
                .map(home),
            pointed: self.pointed.clone().map(home),
            places: Arc::clone(&laid.places),
            server: chronicle.server(),
            history: Arc::clone(history),
            shape: Arc::clone(&laid.shape),
        }))
    }

    fn arriving(&self, window: &Window, cx: &App) -> Arriving {
        let rests = self.scroll.offset().y < Pixels::ZERO;
        let arrived = self.chronicle.read(cx).arrived().filter(|_| !rests);
        let stood = self.laid.as_ref().and_then(|laid| laid.stood.clone());
        let Some((arrived, stood)) = arrived.zip(stood) else {
            return Arriving::NOTHING;
        };
        let edge = Edge::shown(true, Some(arrived.at), window, cx);
        let arriving = Arriving::new(arrived.rows, edge, stood);
        match cx.reduce_motion() {
            true => arriving,
            false => arriving.since(now(cx).saturating_duration_since(arrived.at)),
        }
    }

    fn rows(&self, look: Rc<Look>, window: &Window, cx: &Context<Self>) -> impl IntoElement {
        let arriving = self.arriving(window, cx);
        let (tree, drawn) = (cx.entity(), Rc::clone(&look));
        let inks = arriving.clone();
        let build = move |seen: Range<usize>, window: &mut Window, cx: &mut App| {
            tree.update(cx, |tree, cx| {
                seen.map(|at| tree.row(&drawn, at, inks.ink_of(at), window, cx))
                    .collect()
            })
        };
        grove(look, arriving, build)
    }

    pub(crate) fn whole(
        &mut self,
        width: Pixels,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let page = self.chronicle.read(cx).page();
        let history = match page {
            Some(Page::Written(history)) if self.has_commits(cx) => history,
            other => return state::instead(other, &self.chronicle, cx),
        };
        self.lay(Arc::clone(&history), cx);
        let Some(look) = self.look(width, cx) else {
            return state::instead(None, &self.chronicle, cx);
        };
        let hidden = -self.scroll.offset().y;
        let room = self.scroll.bounds().size.height;
        let ends = words::end(history.end());
        let foot = if ends.is_some() {
            token::ROW.px()
        } else {
            space::S3
        };
        let below = look.shape.whole() + foot - hidden - room;
        let ends = ends.map(|said| the_end(said, look.edge(), cx));
        let here = where_i_am(&look, cx).map(|row| {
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
        let body = div().px(space::S2).child(rows);
        let body = match ends {
            Some(ends) => body.child(ends),
            None => body.pb(space::S3),
        };
        let mut inside = vec![rolled(ids::COMMITS_SCROLL, &self.scroll, body)];
        if hidden > Pixels::ZERO {
            inside.push(cut_above(cx));
        }
        if below > Pixels::ZERO {
            inside.push(cut_below(cx));
        }
        v_flex()
            .size_full()
            .children(here)
            .child(self.keys(inside, cx))
            .children(more)
            .into_any_element()
    }

    fn has_commits(&self, cx: &App) -> bool {
        self.chronicle.read(cx).has_a_tree() == Some(true)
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
}

fn kept_lanes(history: &History, agents: &[Agent]) -> u16 {
    let at_work = |name: &&Name| {
        let folder = name.folder.as_deref();
        let is_here = |agent: &Agent| history.home_of(&agent.folder) == folder;
        !name.here && folder.is_some() && agents.iter().any(is_here)
    };
    let names = (0..history.len()).flat_map(|at| history.names(at));
    let beside = u16::try_from(names.filter(at_work).count()).unwrap_or(token::FEW);
    history
        .width()
        .max(beside.saturating_add(1))
        .min(token::FEW)
}
