use std::rc::Rc;
use std::time::Instant;

use ade_core::team::Member;
use ade_core::{Picture, SessionId, Standing, time};
use gpui_kit::{App, Context, Window, point};

use super::film::Film;
use super::tree::in_order;
use super::{Only, TeamView};
use crate::cockpit::rests;
use crate::motion::now;
use crate::tokens::{motion, team};

pub(super) struct Kept {
    session: SessionId,
    revision: u64,
    second: i64,
    at_rest: bool,
    picture: Rc<Picture>,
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
            self.told.set(0);
            self.seen.forget();
            self.rests.clear();
            self.kept.replace(None);
        }
        cx.notify();
    }

    pub(super) fn live(&self, cx: &App) -> Option<Rc<Picture>> {
        let cockpit = self.cockpit.read(cx);
        let session = cockpit.selected_session()?;
        let team = cockpit.team()?;
        let at = time::now();
        let (second, at_rest) = (at.timestamp(), rests(session.agent_status));
        let fits = |kept: &Kept| {
            kept.session == session.id
                && kept.revision == team.revision()
                && kept.second == second
                && kept.at_rest == at_rest
        };
        if let Some(kept) = self.kept.borrow().as_ref().filter(|kept| fits(kept)) {
            return Some(Rc::clone(&kept.picture));
        }
        let picture = team.picture(at);
        let picture = Rc::new(match at_rest {
            true => picture.at_rest(),
            false => picture,
        });
        self.kept.replace(Some(Kept {
            session: session.id,
            revision: team.revision(),
            second,
            at_rest,
            picture: Rc::clone(&picture),
        }));
        Some(picture)
    }

    pub fn at_a_glance(&self, cx: &App) -> (usize, bool) {
        let Some(picture) = self.live(cx) else {
            return (0, false);
        };
        let open = picture.members.iter().filter(|member| member.is_open());
        let everyone = std::iter::once(&picture.main).chain(&picture.members);
        let mut standings = everyone.map(Member::standing);
        let somebody_asks = standings.any(|standing| standing == Standing::AsksYou);
        (open.count(), somebody_asks)
    }

    pub(super) fn lay_the_walk(&mut self, picture: &Picture, window: &Window, cx: &App) {
        let rows = in_order(picture);
        let order = rows.iter().map(|(member, _)| member.key()).collect();
        let held = self.walk.holds(window, cx);
        self.walk.lay(order, None, held);
    }

    pub(super) fn keep_the_end_in_sight(&self, rows: usize) {
        let before = self.told.replace(rows);
        let (at, most) = (self.feed.offset(), self.feed.max_offset());
        let was_at_the_end = before == 0 || at.y.abs() + team::WORD >= most.y.abs();
        if rows != before && was_at_the_end {
            self.feed.scroll_to_bottom();
        }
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

    pub fn open_film(&mut self, cx: &mut Context<Self>) {
        let Some(team) = self.cockpit.read(cx).team() else {
            return;
        };
        let film = Film::of(team);
        self.film = Some(film);
        self.told.set(0);
        self.start(cx);
    }

    pub fn close_film(&mut self, cx: &mut Context<Self>) {
        self.film = None;
        self.stepping = None;
        self.seen.forget();
        self.told.set(0);
        cx.notify();
    }

    pub fn is_a_replay(&self) -> bool {
        self.film.is_some()
    }

    pub(super) fn toggle_film(&mut self, cx: &mut Context<Self>) {
        let at = now(cx);
        match &mut self.film {
            Some(film) if film.plays() => {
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
            film.play(at);
        }
        cx.notify();
    }

    fn walk_the_stops(&mut self, cx: &Context<Self>) {
        self.stepping = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(team::STILL_STEP).await;
                let goes_on = this.update(cx, |view, cx| {
                    let at = now(cx);
                    let Some(film) = view.film.as_mut().filter(|film| !film.is_over(at)) else {
                        return false;
                    };
                    film.step(true, at);
                    cx.notify();
                    true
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
        let step = team::ROW;
        let (at, most) = (self.page.offset(), self.page.max_offset());
        let to = if down { at.y - step } else { at.y + step };
        let least = -most.y.abs();
        self.page
            .set_offset(point(at.x, to.clamp(least, gpui_kit::Pixels::ZERO)));
    }
}
