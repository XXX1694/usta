use std::collections::BTreeMap;
use std::sync::Arc;

use ade_board::{LaneIs, RunIs, RunState};
use ade_words as say;
use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Context, Entity, KeyDownEvent, Pixels, Role, ScrollHandle, Subscription, TestSupportExt,
    Window, div, point,
};

use super::desk::{Desk, Place};
use super::film::{Evidence, Film, Played};
use super::form::StartForm;
use super::heard::Heard;
use super::measure::Grid;
use super::words::{Cell, cell};
use super::{evidence, lanes, opening, past, table};
use crate::cockpit::{CenterView, Cockpit};
use crate::focus::Walk;
use crate::glass::{Glass, Hides, Screen, Shown};
use crate::pinned::{Passed, pinned};
use crate::tokens::{board, leaf, size, space};
use crate::widgets::quiet;
use crate::{ids, page};

const PAGE: &str = "web";

#[derive(Default)]
pub struct LaneView {
    pub screen: Option<Entity<Screen>>,
    pub last: Option<Arc<Shown>>,
}

pub struct BoardPage {
    pub(super) cockpit: Entity<Cockpit>,
    pub(super) desk: Entity<Desk>,
    pub(super) lanes: Vec<LaneView>,
    pub(super) films: BTreeMap<usize, Entity<Film>>,
    pub(super) chosen: Option<usize>,
    pub(super) walk: Walk<usize>,
    pub(super) scroll: ScrollHandle,
    pub(super) aside: ScrollHandle,
    pub(super) names: Passed,
    pub(super) table_end: Passed,
    pub(super) all_earlier: bool,
    form: Entity<StartForm>,
    run: Option<String>,
    heard: Heard,
    _subscriptions: [Subscription; 2],
}

impl BoardPage {
    pub fn new(cockpit: Entity<Cockpit>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let desk = cockpit.read(cx).desk().clone();
        let form = cx.new(|cx| StartForm::new(cockpit.clone(), cx));
        let subscriptions = [
            cx.observe_in(&cockpit, window, |this, _, window, cx| {
                this.follow(window, cx);
                cx.notify();
            }),
            cx.observe_in(&desk, window, |this, _, window, cx| {
                this.follow(window, cx);
                cx.notify();
            }),
        ];
        Self {
            cockpit,
            desk,
            lanes: Vec::new(),
            films: BTreeMap::new(),
            chosen: None,
            walk: Walk::new(cx),
            scroll: ScrollHandle::new(),
            aside: ScrollHandle::new(),
            names: Passed::default(),
            table_end: Passed::default(),
            all_earlier: false,
            form,
            run: None,
            heard: Heard::default(),
            _subscriptions: subscriptions,
        }
    }

    pub fn form(&self) -> &Entity<StartForm> {
        &self.form
    }

    pub fn chosen(&self) -> Option<usize> {
        self.chosen
    }

    pub fn screens(&self) -> impl Iterator<Item = &Entity<Screen>> {
        self.lanes.iter().filter_map(|lane| lane.screen.as_ref())
    }

    pub fn last_picture(&self, lane: usize) -> Option<&Arc<Shown>> {
        self.lanes.get(lane)?.last.as_ref()
    }

    pub fn films(&self) -> impl Iterator<Item = &Entity<Film>> {
        self.films.values()
    }

    pub(super) fn size_like(&self, run: &RunState, platform: &str, cx: &App) -> Option<(u32, u32)> {
        let lanes = run.lanes.iter().zip(&self.lanes);
        let mut alike = lanes.filter(|(lane, _)| lane.platform == platform);
        alike.find_map(|(_, view)| {
            let shown = view.screen.as_ref().and_then(|it| it.read(cx).shown());
            shown.or(view.last.as_ref()).map(|shown| shown.size())
        })
    }

    pub fn choose(&mut self, step: usize, cx: &mut Context<Self>) {
        self.chosen = (self.chosen != Some(step)).then_some(step);
        self.walk.stand(step);
        if self.chosen.is_some() {
            self.show_where_lanes_part(step, cx);
        }
        cx.notify();
    }

    fn grid(&self, run: &RunState, cx: &App) -> Grid {
        let has_a_phone = run.lanes.iter().any(|lane| lane.platform != PAGE);
        let center = page::within_the_island(&self.cockpit, cx);
        Grid::of(center, run.lanes.len(), has_a_phone)
    }

    fn show_where_lanes_part(&self, step: usize, cx: &App) {
        let Some(run) = self.desk.read(cx).shown() else {
            return;
        };
        let parts = |lane: &usize| matches!(cell(&run, *lane, step), Cell::Failed | Cell::Differs);
        let Some(lane) = (0..run.lanes.len()).find(parts) else {
            return;
        };
        let (width, at) = (self.grid(&run, cx).lane, self.aside.offset());
        let from = (width + board::GAP) * lane as f32;
        let room = self.aside.bounds().size.width;
        let least = (room - from - width).min(Pixels::ZERO);
        let to = at.x.clamp(least.min(-from), (-from).max(least));
        self.aside.set_offset(point(to, at.y));
    }

    fn follow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let is_seen = self.cockpit.read(cx).view() == CenterView::Board;
        let shown = self.desk.read(cx).shown();
        let id = shown.as_ref().map(|run| run.id.clone());
        if self.run != id {
            self.run = id;
            self.lanes.clear();
            self.put_films_away(cx);
            self.chosen = None;
            self.scroll.set_offset(point(Pixels::ZERO, Pixels::ZERO));
            self.aside.set_offset(point(Pixels::ZERO, Pixels::ZERO));
        }
        let Some(run) = shown else {
            return;
        };
        if run.is == RunIs::Going {
            self.follow_lanes(&run, is_seen, window, cx);
        } else {
            self.lanes.clear();
        }
        self.gather_evidence(&run, is_seen, cx);
    }

    fn follow_lanes(
        &mut self,
        run: &Arc<RunState>,
        is_seen: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.lanes.resize_with(run.lanes.len(), LaneView::default);
        for (at, lane) in run.lanes.iter().enumerate() {
            let has_a_screen = lane.screen.is_some() && lane.state != LaneIs::Tidying;
            let known = &mut self.lanes[at];
            if !has_a_screen && let Some(screen) = known.screen.take() {
                known.last = screen.read(cx).last_picture().or(known.last.take());
            }
            if has_a_screen
                && is_seen
                && known.screen.is_none()
                && let Some(view) = self.desk.read(cx).screen(run, at)
            {
                let key = format!("{}-{at}", run.id);
                let (platform, live, news) = (view.platform(), view.live().clone(), view.news());
                let id = view.id().to_owned();
                let curtain = lane.curtain.clone();
                let hides: Hides = Arc::new(move |taken| curtain.hides(taken));
                known.screen = Some(cx.new(|cx| {
                    let pane = Glass::best().face_until(&live, platform, hides);
                    let mut screen = Screen::over(pane, key, live, window, cx);
                    screen.stand_alone(cx);
                    screen.stand_at(at, true, cx);
                    screen.hear_agents(&id, news, cx);
                    screen
                }));
            }
            if let Some(screen) = &known.screen {
                screen.update(cx, |screen, cx| screen.watch(is_seen, window, cx));
            }
        }
    }

    fn put_films_away(&mut self, cx: &mut Context<Self>) {
        for film in std::mem::take(&mut self.films).into_values() {
            film.update(cx, |film, cx| film.put_away(cx));
        }
    }

    fn gather_evidence(&mut self, run: &RunState, is_seen: bool, cx: &mut Context<Self>) {
        if !is_seen {
            return self.put_films_away(cx);
        }
        for (at, lane) in run.lanes.iter().enumerate() {
            if !matches!(lane.state, LaneIs::Failed { .. }) || self.films.contains_key(&at) {
                continue;
            }
            let evidence = Evidence {
                lane: at,
                platform: lane.platform.clone(),
                name: lane.name.clone(),
                still: lane.still.clone(),
                film: lane.film.clone(),
                unseen: lane.unseen.clone(),
            };
            let film = cx.new(|cx| Film::of(evidence, cx));
            cx.subscribe(&film, move |this, _, _: &Played, cx| {
                let others = this.films.iter().filter(|(lane, _)| **lane != at);
                for (_, film) in others {
                    film.update(cx, |film, cx| film.put_away(cx));
                }
            })
            .detach();
            self.films.insert(at, film);
        }
    }

    fn walked(&mut self, event: &KeyDownEvent, lane: Pixels, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        if event.keystroke.modifiers.modified() {
            return;
        }
        let by = match key {
            "left" => lane + board::GAP,
            "right" => -(lane + board::GAP),
            _ => {
                if self.walk.step(key) {
                    cx.stop_propagation();
                    cx.notify();
                }
                return;
            }
        };
        let most = self.aside.max_offset().x;
        let at = self.aside.offset();
        let to = (at.x + by).clamp(-most, Pixels::ZERO);
        self.aside.set_offset(point(to, at.y));
        cx.stop_propagation();
        cx.notify();
    }
}

impl Render for BoardPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let desk = self.desk.read(cx);
        let run = match desk.place() {
            Place::Start => return self.form.clone().into_any_element(),
            Place::Run(id) => desk.run(id),
        };
        let run = run.map(|run| self.heard.of(&run));
        let Some(run) = run else {
            return div()
                .size_full()
                .id(ids::BOARD_GONE)
                .role(Role::Label)
                .aria_label(say::board::this_run_is_no())
                .child(quiet(say::board::this_run_is_no(), cx))
                .test_support()
                .into_any_element();
        };
        let center = page::within_the_island(&self.cockpit, cx);
        let grid = self.grid(&run, cx);
        let held = self.walk.is_focused(window);
        self.walk
            .lay((0..run.steps.len()).collect(), self.chosen, held);
        let going = run.is == RunIs::Going;
        let column = v_flex()
            .w_full()
            .px(grid.edge)
            .pt(leaf::TOP)
            .pb(space::S12)
            .child(opening::opening(
                self,
                &run,
                center - grid.edge * 2.,
                window,
                cx,
            ))
            .when(!going, |column| {
                column.children(evidence::evidence(self, &run, grid, cx))
            })
            .child(
                v_flex()
                    .relative()
                    .w_full()
                    .child(lanes::heads(self, &run, grid, cx))
                    .child(
                        v_flex()
                            .w_full()
                            .on_key_down(cx.listener(move |this, event, _, cx| {
                                this.walked(event, grid.lane, cx);
                            }))
                            .children(table::rows(self, &run, grid, window, cx)),
                    )
                    .children(
                        lanes::cuts(self, grid, Pixels::ZERO, cx)
                            .into_iter()
                            .flatten(),
                    ),
            )
            .child(div().w_full().h_0().child(self.table_end.watches(
                &self.scroll,
                size::ROW_LG.px(),
                cx,
            )))
            .when(!going, |column| {
                column.children(past::chapter(self, &run, grid, cx))
            });
        let is_among_steps = self.names.is_past() && !self.table_end.is_past();
        let names = is_among_steps.then(|| {
            let line = lanes::names(self, &run, grid, cx);
            pinned(ids::BOARD_NAMES, line, cx)
        });
        page::scrolled(ids::BOARD_SCROLL, &self.scroll, column, cx)
            .children(names)
            .into_any_element()
    }
}
