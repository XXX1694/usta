use std::rc::Rc;
use std::time::Instant;

use ade_core::Picture;
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Pixels, Window, canvas, point, px};

use super::film::{Film, Line};
use super::plan::{Place, Room};
use super::view::View;
use super::words::who_asks;
use super::{Only, TeamView};
use crate::motion::now;
use crate::tokens::{motion, space, team};

const GUESSED_WIDTH: f32 = 416.;
const ABOVE_THE_LIST: f32 = 110.;

#[derive(Clone, Copy)]
pub(super) struct End {
    stands: bool,
    of: Pixels,
}

impl Default for End {
    fn default() -> Self {
        Self {
            stands: true,
            of: px(0.),
        }
    }
}

impl TeamView {
    pub(super) fn follow(&mut self, cx: &mut Context<Self>) {
        let shown = self.cockpit.read(cx).selected();
        if self.shown != shown {
            self.shown = shown;
            self.film = None;
            self.member = None;
            self.only = Only::default();
            self.stepping = None;
            self.end.set(End::default());
            self.seen.forget();
            self.lit = None;
            self.kept_open.clear();
            self.places.borrow_mut().clear();
            self.sides.forget();
            self.told.forget();
            self.result = None;
            self.before = None;
            self.line = Line::default();
            self.put_the_plate_away();
            self.tell_the_chat(cx);
        }
        let team = self.live(cx).map(|picture| picture.began);
        if self.of_team != team {
            self.of_team = team;
            self.only = Only::default();
            self.member = None;
        }
        cx.notify();
    }

    pub(super) fn live(&self, cx: &App) -> Option<Rc<Picture>> {
        self.cockpit.read(cx).picture_of_the_team()
    }

    pub fn at_a_glance(&self, cx: &App) -> (usize, bool) {
        let Some(picture) = self.live(cx) else {
            return (0, false);
        };
        let asks = who_asks(&picture);
        match asks {
            0 => (picture.busy(), false),
            _ => (asks, true),
        }
    }

    pub(super) fn lay_the_walk(&mut self, order: Vec<Place>, window: &Window, cx: &App) {
        let held = self.walk.holds(window, cx);
        self.walk.lay(order, None, held);
    }

    pub(super) fn at_the_end(&self) -> impl IntoElement + use<> {
        let (feed, end) = (self.feed.clone(), Rc::clone(&self.end));
        let room = feed.bounds().size.height;
        canvas(
            move |_, window, cx| {
                if feed.bounds().size.height != room {
                    window.defer(cx, |window, _| window.refresh());
                }
                let most = feed.max_offset().y.abs();
                let is_there = feed.offset().y.abs() + px(1.) >= most;
                let End { stands, of } = end.get();
                if of == most {
                    end.set(End {
                        stands: is_there,
                        of,
                    });
                    return;
                }
                end.set(End { stands, of: most });
                if stands && !is_there {
                    feed.set_offset(point(px(0.), -most));
                    window.defer(cx, |window, _| window.refresh());
                }
            },
            |_, (), _, _| {},
        )
        .absolute()
        .size_0()
    }

    pub(super) fn spare_room(&self, rows: usize) -> Pixels {
        let row = team::WORD + space::S1;
        let room = self.feed.bounds().size.height;
        let told = row * rows as f32 - space::S1 + space::S4;
        if room <= row || told <= room {
            return Pixels::ZERO;
        }
        px(f32::from(room + space::S1 - space::S4) % f32::from(row))
    }

    pub(super) fn room_now(&self) -> Option<Room> {
        self.room.get()
    }

    pub(super) fn roomy_guess(window: &Window) -> Room {
        let whole = window.viewport_size();
        Room {
            width: GUESSED_WIDTH,
            height: f32::from(whole.height) - ABOVE_THE_LIST,
        }
    }

    pub(super) fn watch_the_room(&self) -> impl IntoElement + use<> {
        let room = Rc::clone(&self.room);
        canvas(
            move |bounds, window, cx| {
                let now = Some(Room {
                    width: f32::from(bounds.size.width),
                    height: f32::from(bounds.size.height),
                });
                if room.replace(now) != now {
                    window.defer(cx, |window, _| window.refresh());
                }
            },
            |_, (), _, _| {},
        )
        .absolute()
        .inset_0()
    }

    pub(super) fn keep_the_clock(&mut self, cx: &Context<Self>) {
        if self.ticking.is_some() {
            return;
        }
        self.ticking = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(motion::SECOND).await;
            let _ = this.update(cx, |view, cx| {
                view.ticking = None;
                cx.notify();
            });
        }));
    }

    pub fn open_film(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(team) = self.cockpit.read(cx).team() else {
            return;
        };
        let film = Film::of(team, self.view());
        let at = now(cx);
        self.film = Some(film);
        self.line = Line::leaves(1.0, at + team::REWIND_WAITS);
        self.before = None;
        self.turn_to(View::Time, cx);
        self.member = None;
        self.end.set(End::default());
        self.tell_the_chat(cx);
        self.start(cx);
        self.take_the_keyboard(window, cx);
    }

    pub fn close_film(&mut self, cx: &mut Context<Self>) {
        if let Some(film) = self.film.take() {
            let at = now(cx);
            let stood = film.share_of_the_whole(at);
            self.before = film.reel.picture(film.at(at)).map(Rc::new);
            self.line = Line::leaves(self.line.towards(stood, at), at);
            self.turn_to(film.comes_back_to, cx);
        }
        self.stepping = None;
        self.seen.forget();
        self.end.set(End::default());
        self.tell_the_chat(cx);
        cx.notify();
    }

    fn tell_the_chat(&self, cx: &mut Context<Self>) {
        let replays = self.film.is_some();
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.steps_back(replays, cx));
    }

    pub fn is_a_replay(&self) -> bool {
        self.film.is_some()
    }

    pub(super) fn film_goes_on(&self) -> bool {
        self.stepping.is_some() || self.film.as_ref().is_some_and(Film::plays)
    }

    pub(super) fn toggle_film(&mut self, cx: &mut Context<Self>) {
        let at = now(cx);
        let goes_on = self.film_goes_on();
        match &mut self.film {
            Some(film) if goes_on => {
                film.stand(at);
                self.stepping = None;
                cx.notify();
            }
            Some(_) => self.start(cx),
            None => {}
        }
    }

    fn start(&mut self, cx: &mut Context<Self>) {
        let at = now(cx);
        let Some(film) = &mut self.film else {
            return;
        };
        if cx.reduce_motion() {
            if film.is_over(at) {
                film.seek(std::time::Duration::ZERO);
            }
            self.walk_the_stops(cx);
        } else {
            film.play(self.line.rests().map_or(at, |rests| rests.max(at)));
        }
        cx.notify();
    }

    fn walk_the_stops(&mut self, cx: &Context<Self>) {
        self.stepping = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(team::STILL_STEP).await;
                let goes_on = this.update(cx, |view, cx| {
                    let at = now(cx);
                    let goes_on = view.film.as_mut().is_some_and(|film| {
                        film.step(true, at);
                        !film.is_over(at)
                    });
                    if !goes_on {
                        view.stepping = None;
                    }
                    cx.notify();
                    goes_on
                });
                if !goes_on.unwrap_or(false) {
                    return;
                }
            }
        }));
    }

    pub(super) fn end_the_film_at_its_end(&mut self, at: Instant) {
        if let Some(film) = &mut self.film
            && film.plays()
            && film.is_over(at)
        {
            film.stand(at);
        }
    }

    pub(super) fn scroll_page(&self, down: bool) {
        let step = team::WORD;
        let (at, most) = (self.page.offset(), self.page.max_offset());
        let to = if down { at.y - step } else { at.y + step };
        let least = -most.y.abs();
        self.page
            .set_offset(point(at.x, to.clamp(least, Pixels::ZERO)));
    }
}
