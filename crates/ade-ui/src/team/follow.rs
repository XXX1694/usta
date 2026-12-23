use std::rc::Rc;
use std::time::Instant;

use ade_core::team::Member;
use ade_core::{Picture, SessionId, Standing, time};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Pixels, Window, canvas, point, px};

use super::film::Film;
use super::lanes::Lanes;
use super::thread::open_now;
use super::tree::in_order;
use super::{Look, Only, TeamView};
use crate::cockpit::rests;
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
            self.end.set(End::default());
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
        let order = match self.look {
            Look::Thread => {
                let open = open_now(picture, &Lanes::of(picture));
                open.iter().map(|member| member.key()).collect()
            }
            Look::Tree | Look::Score => {
                let rows = in_order(picture);
                rows.iter().map(|(member, _)| member.key()).collect()
            }
        };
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
        self.end.set(End::default());
        self.start(cx);
    }

    pub fn close_film(&mut self, cx: &mut Context<Self>) {
        self.film = None;
        self.stepping = None;
        self.seen.forget();
        self.end.set(End::default());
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
            .set_offset(point(at.x, to.clamp(least, Pixels::ZERO)));
    }
}
