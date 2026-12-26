use std::rc::Rc;
use std::time::Instant;

use ade_core::Picture;
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Pixels, Window, canvas, point, px};

use super::film::{Film, Line};
use super::plan::{Place, Room};
use super::{Only, TeamView};
use crate::motion::now;
use crate::tokens::{motion, space, team};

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
        let shown = self.cockpit.read(cx).panel_session();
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
            self.told.forget();
            self.result = None;
            self.is_held = false;
            self.line = Line::default();
            self.put_the_plate_away();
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

    pub fn at_work(&self, cx: &App) -> usize {
        self.live(cx).map_or(0, |picture| picture.at_work())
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
            width: team::GUESSED_WIDTH.points(),
            height: f32::from(whole.height) - team::ABOVE_THE_LIST.points(),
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

    fn begins_a_film(&mut self, cx: &mut Context<Self>) -> bool {
        if self.film.is_some() {
            return true;
        }
        let Some(live) = self.live(cx) else {
            return false;
        };
        let Some(team) = self.cockpit.read(cx).team_of_the_panel() else {
            return false;
        };
        self.film = Some(Film::of(team, live));
        self.line = Line::default();
        self.end.set(End::default());
        self.put_the_plate_away();
        true
    }

    pub(super) fn takes_the_line(
        &mut self,
        x: Pixels,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.begins_a_film(cx) {
            self.is_held = true;
            self.stepping = None;
            self.seek_to(x, cx);
            window.focus(self.walk.focus(), cx);
        }
    }

    pub(super) fn seek_to(&mut self, x: Pixels, cx: &mut Context<Self>) {
        let Some((film, track)) = self.film.as_mut().zip(self.track.get()) else {
            return;
        };
        let share = (x - track.left()) / track.size.width.max(px(1.));
        film.seek(share.clamp(0.0, 1.0));
        cx.notify();
    }

    pub(super) fn lets_the_line_go(&mut self, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.is_held) {
            self.close_film(cx);
        }
    }

    pub(super) fn steps_in_time(&mut self, forward: bool, cx: &mut Context<Self>) {
        let was_live = self.film.is_none();
        if (was_live && forward) || !self.begins_a_film(cx) {
            return;
        }
        let at = now(cx);
        self.stepping = None;
        let goes_on = self.film.as_mut().is_some_and(|film| {
            if was_live {
                film.seek(1.0);
            }
            film.step(forward, at)
        });
        if !goes_on {
            self.close_film(cx);
        }
        cx.notify();
    }

    pub fn close_film(&mut self, cx: &mut Context<Self>) {
        if let Some(film) = self.film.take() {
            let at = now(cx);
            self.line = Line::leaves(film.share(at), at);
        }
        self.is_held = false;
        self.stepping = None;
        self.seen.forget();
        self.end.set(End::default());
        cx.notify();
    }

    pub fn is_a_replay(&self) -> bool {
        self.film.is_some()
    }

    pub(super) fn film_goes_on(&self) -> bool {
        self.stepping.is_some() || self.film.as_ref().is_some_and(Film::plays)
    }

    pub(super) fn toggle_film(&mut self, cx: &mut Context<Self>) {
        let at = now(cx);
        let was_live = self.film.is_none();
        let goes_on = self.film_goes_on();
        if !self.begins_a_film(cx) {
            return;
        }
        let Some(film) = &mut self.film else {
            return;
        };
        if goes_on {
            film.stand(at);
            self.stepping = None;
        } else {
            if was_live || film.is_over(at) {
                film.begin();
            }
            match cx.reduce_motion() {
                true => self.walk_the_stops(cx),
                false => film.play(at),
            }
        }
        cx.notify();
    }

    fn walk_the_stops(&mut self, cx: &Context<Self>) {
        self.stepping = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(team::STILL_STEP).await;
                let goes_on = this.update(cx, |view, cx| {
                    let at = now(cx);
                    let film = view.film.as_mut();
                    let goes_on = film.is_some_and(|film| film.step(true, at));
                    if !goes_on {
                        view.close_film(cx);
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

    pub(super) fn end_the_film_at_its_end(&mut self, at: Instant, cx: &mut Context<Self>) {
        let is_over = |film: &Film| film.plays() && film.is_over(at);
        if self.film.as_ref().is_some_and(is_over) || !self.is_a_score(cx) {
            self.film.is_some().then(|| self.close_film(cx));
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
