use std::collections::BTreeMap;
use std::sync::Arc;

use ade_board::{LaneIs, RunIs, RunState};
use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, KeyDownEvent, Pixels, ScrollHandle, Subscription, Window, point};

use super::desk::{Desk, Place};
use super::film::{Evidence, Film};
use super::form::StartForm;
use super::measure::Grid;
use super::{evidence, lanes, opening, past, table};
use crate::cockpit::{CenterView, Cockpit};
use crate::focus::Walk;
use crate::glass::{Glass, Screen, Shown};
use crate::home::center_width;
use crate::tokens::{board, leaf, space};
use crate::widgets::quiet;
use crate::{ids, page};

const GONE: &str = "This run is not kept any more.";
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
    pub(super) all_earlier: bool,
    form: Entity<StartForm>,
    run: Option<String>,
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
            all_earlier: false,
            form,
            run: None,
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

    pub fn films(&self) -> impl Iterator<Item = &Entity<Film>> {
        self.films.values()
    }

    pub fn choose(&mut self, step: usize, cx: &mut Context<Self>) {
        self.chosen = (self.chosen != Some(step)).then_some(step);
        self.walk.stand(step);
        cx.notify();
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
            let has_a_screen = lane.screen.is_some();
            let known = &mut self.lanes[at];
            if !has_a_screen && let Some(screen) = known.screen.take() {
                known.last = screen.read(cx).shown().cloned().or(known.last.take());
            }
            if has_a_screen
                && is_seen
                && known.screen.is_none()
                && let Some(view) = self.desk.read(cx).screen(run, at)
            {
                let key = format!("{}-{at}", run.id);
                let (platform, live, news) = (view.platform(), view.live().clone(), view.news());
                let id = view.id().to_owned();
                known.screen = Some(cx.new(|cx| {
                    let screen = Screen::new(key, platform, live, &Glass::best(), window, cx);
                    let mut screen = screen.without_its_line();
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
            };
            let film = cx.new(|cx| Film::of(evidence, board::PICTURE, cx));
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
        let Some(run) = run else {
            return quiet(GONE, cx).into_any_element();
        };
        let center = center_width(&self.cockpit, cx);
        let has_a_phone = run.lanes.iter().any(|lane| lane.platform != PAGE);
        let grid = Grid::of(center, run.lanes.len(), has_a_phone);
        let held = self.walk.is_focused(window);
        self.walk
            .lay((0..run.steps.len()).collect(), self.chosen, held);
        let going = run.is == RunIs::Going;
        let column = v_flex()
            .w_full()
            .px(grid.edge)
            .pt(leaf::TOP)
            .pb(space::S12)
            .child(opening::opening(self, &run, cx))
            .when(!going, |column| {
                column.children(evidence::evidence(self, &run, grid, cx))
            })
            .child(lanes::heads(self, &run, grid, center, cx))
            .child(
                v_flex()
                    .w_full()
                    .on_key_down(cx.listener(move |this, event, _, cx| {
                        this.walked(event, grid.lane, cx);
                    }))
                    .children(table::rows(self, &run, grid, window, cx)),
            )
            .when(!going, |column| {
                column.children(past::chapter(self, &run, grid, cx))
            });
        page::scrolled(ids::BOARD_SCROLL, &self.scroll, column, cx).into_any_element()
    }
}
