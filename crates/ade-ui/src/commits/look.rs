use std::path::PathBuf;
use std::sync::Arc;

use ade_git::{History, Line, MOST_LANES, Part, Standing, TINTS};
use gpui_kit::component::ActiveTheme;
use gpui_kit::{App, Hsla, Pixels, rgb};

use super::live::{Live, Places};
use super::shape::Shape;
use crate::fill;
use crate::theme::drawn;
use crate::tokens::{commits as token, mix};

const HUES: [usize; TINTS as usize] = [1, 3, 2];

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Lanes {
    pub(super) pitch: Pixels,
    pub(super) most: u16,
    pub(super) edge: Option<u16>,
}

impl Lanes {
    pub(super) fn few(kept: u16) -> Self {
        let most = kept.clamp(1, token::FEW) - 1;
        Self {
            pitch: token::APART_LANES,
            most,
            edge: Some(most),
        }
    }

    pub(super) fn fit(wanted: u16, room: Pixels) -> Self {
        if wanted <= token::FEW {
            return Self::few(wanted);
        }
        let wanted = wanted.max(1);
        let gaps = f32::from(wanted.saturating_sub(1).max(1));
        let pitch = room * token::SHARE / gaps;
        let pitch = pitch.clamp(token::PITCH.start, token::PITCH.end).floor();
        let holds = (room * token::REACH / pitch).floor().max(1.);
        let most = (0..wanted)
            .rev()
            .find(|lane| f32::from(*lane) <= holds)
            .unwrap_or_default();
        Self {
            pitch,
            most,
            edge: None,
        }
    }

    pub(super) fn x(&self, lane: u16) -> Pixels {
        token::LEAD + self.pitch * f32::from(self.drawn(lane))
    }

    pub(super) fn drawn(&self, lane: u16) -> u16 {
        lane.min(self.most)
    }

    fn text_after(&self, lane: u16) -> Pixels {
        let after = self.x(lane) + token::APART + token::DOT / 2.;
        after.max(token::LABEL)
    }
}

pub(super) struct Look {
    pub(super) history: Arc<History>,
    pub(super) shape: Arc<Shape>,
    pub(super) lanes: Lanes,
    pub(super) places: Arc<Places>,
    pub(super) here: Option<usize>,
    pub(super) open: Option<PathBuf>,
    pub(super) pointed: Option<PathBuf>,
    pub(super) room: Pixels,
    pub(super) chosen: Option<usize>,
}

pub(super) struct Inks {
    lines: [Hsla; HUES.len()],
    live: Hsla,
    live_aside: Hsla,
    spine: Hsla,
    crowd: Hsla,
    pub(super) band: Hsla,
    pub(super) ground: Hsla,
    chosen: Hsla,
    pub(super) here: Hsla,
}

impl Inks {
    pub(super) fn of(look: &Look, cx: &App) -> Self {
        let theme = cx.theme();
        let quiet = |hue: usize| {
            let hue: Hsla = rgb(drawn::SERIES[hue]).into();
            mix(theme.background, hue, token::QUIET)
        };
        Self {
            lines: HUES.map(quiet),
            live: theme.primary,
            live_aside: mix(theme.background, theme.primary, token::HALF),
            spine: match look.rests() {
                true => mix(theme.background, fill::control(), token::HALF),
                false => fill::control(),
            },
            crowd: rgb(drawn::EDGE).into(),
            band: mix(theme.background, rgb(drawn::EDGE).into(), token::BAND_INK),
            ground: theme.background,
            chosen: fill::hover(cx),
            here: theme.foreground,
        }
    }

    fn lane(&self, lane: u16, tint: u8, far: bool) -> Hsla {
        let ink = match lane {
            0 => self.spine,
            MOST_LANES.. => self.crowd,
            _ => self.lines[usize::from(tint) % HUES.len()],
        };
        if far {
            mix(self.ground, ink, token::FAR)
        } else {
            ink
        }
    }
}

impl Look {
    pub(super) fn rests(&self) -> bool {
        self.open.is_none()
    }

    fn is_strong(&self, live: &Live) -> bool {
        let folder = Some(&live.folder);
        self.open.as_ref() == folder || self.pointed.as_ref() == folder
    }

    fn live_ink(&self, live: &Live, inks: &Inks) -> Option<Hsla> {
        match (live.by_agent, self.is_strong(live)) {
            (true, true) => Some(inks.live),
            (true, false) => Some(inks.live_aside),
            (false, _) if self.pointed.as_ref() == Some(&live.folder) => Some(inks.here),
            (false, _) => None,
        }
    }

    fn lit(&self, inks: &Inks, meets: impl Fn(&Live) -> bool) -> Option<Hsla> {
        let met = self.places.lines.iter().filter(|live| meets(live));
        let strongest = met.max_by_key(|live| (live.by_agent, self.is_strong(live)))?;
        self.live_ink(strongest, inks)
    }

    fn live_dot(&self, at: usize, inks: &Inks) -> Option<Hsla> {
        let lane = self.history.lane(at);
        self.lit(inks, |live| live.lane == lane && live.dots.contains(&at))
    }

    fn live_line(&self, at: usize, line: &Line, inks: &Inks) -> Option<Hsla> {
        let own = self.history.lane(at);
        let is_live =
            |live: &Live, lane: u16, at: usize| live.lane == lane && live.rows.contains(&at);
        self.lit(inks, |live| match line.part {
            Part::Through => is_live(live, line.lane, at),
            Part::Above => {
                at > 0 && is_live(live, line.lane, at) && is_live(live, line.lane, at - 1)
            }
            Part::Below if line.lane < own => is_live(live, own, at) && live.dots.contains(&at),
            Part::Below => is_live(live, line.lane, at + 1) && live.rows.start <= at,
        })
    }

    pub(super) fn is_at_work(&self, at: usize) -> bool {
        let lane = self.history.lane(at);
        let mut lines = self.places.lines.iter();
        self.is_perch(at)
            || lines.any(|live| live.by_agent && live.lane == lane && live.dots.contains(&at))
    }

    pub(super) fn is_perch(&self, at: usize) -> bool {
        self.places.perches.binary_search(&at).is_ok()
    }

    pub(super) fn dot_ink(&self, at: usize, inks: &Inks) -> Hsla {
        if self.is_perch(at) {
            return inks.live;
        }
        self.live_dot(at, inks).unwrap_or_else(|| {
            let far = self.history.standing(at) == Standing::OnlyThere;
            inks.lane(self.history.lane(at), self.history.tint(at), far)
        })
    }

    pub(super) fn line_ink(&self, at: usize, line: &Line, inks: &Inks) -> (Hsla, bool) {
        match self.live_line(at, line, inks) {
            Some(ink) => (ink, true),
            None => (self.resting_ink(at, line, inks), false),
        }
    }

    fn resting_ink(&self, at: usize, line: &Line, inks: &Inks) -> Hsla {
        if self.reaches_up(at, line) {
            return inks.lane(0, 0, true);
        }
        let own = self.history.lane(at);
        if line.part == Part::Below && own > line.lane {
            return inks.lane(own, self.history.tint(at), line.far);
        }
        inks.lane(line.lane, line.tint, line.far)
    }

    fn reaches_up(&self, at: usize, line: &Line) -> bool {
        let above_me = match line.part {
            Part::Above => self.here >= Some(at),
            Part::Through | Part::Below => self.here > Some(at),
        };
        line.lane == 0 && above_me
    }

    pub(super) fn thickness(&self, at: usize, line: &Line) -> Pixels {
        if line.lane == 0 && !self.reaches_up(at, line) {
            token::SPINE
        } else {
            token::LINE
        }
    }

    pub(super) fn passes_under(&self) -> bool {
        self.lanes.pitch >= token::WIDE
    }

    pub(super) fn text(&self, at: usize) -> Pixels {
        let edge = self.lanes.edge.unwrap_or_else(|| self.widest(at));
        self.lanes.text_after(edge)
    }

    pub(super) fn edge(&self) -> Pixels {
        self.lanes.text_after(self.lanes.edge.unwrap_or_default())
    }

    pub(super) fn is_packed(&self, at: usize) -> bool {
        let shared = |lane: &u16| *lane >= self.lanes.most;
        let mut lanes = self
            .history
            .lines(at)
            .iter()
            .map(|line| line.lane)
            .filter(shared);
        let first = lanes.next();
        self.lanes.most > 0 && first.is_some_and(|first| lanes.any(|lane| lane != first))
    }

    pub(super) fn ground(&self, at: usize, inks: &Inks) -> Hsla {
        match self.chosen == Some(at) {
            true => inks.chosen,
            false => inks.ground,
        }
    }

    fn widest(&self, at: usize) -> u16 {
        let lines = self.history.lines(at).iter().map(|line| line.lane);
        lines.fold(self.history.lane(at), u16::max)
    }

    pub(super) fn is_roomy(&self, at: usize) -> bool {
        self.room - self.text(at) >= token::ROOMY
    }
}

pub(super) fn middle() -> Pixels {
    token::ROW / 2.
}

pub(super) fn dot_side(history: &History, at: usize) -> Pixels {
    let merges = history.commit(at).is_some_and(|commit| commit.is_merge());
    if merges { token::MERGE } else { token::DOT }
}

#[cfg(test)]
mod tests {
    use gpui_kit::px;

    use super::*;

    #[test]
    fn many_lanes_stand_closer_and_the_rest_share_the_last() {
        let few = Lanes::fit(2, px(264.));
        assert_eq!(few.pitch, token::APART_LANES);
        assert_eq!((few.most, few.edge), (1, Some(1)), "one left edge");
        let one = Lanes::fit(1, px(264.));
        assert_eq!(
            one.text_after(0),
            token::LABEL,
            "in line with the names above"
        );
        let four = Lanes::few(9);
        assert_eq!(
            (four.most, four.edge),
            (3, Some(3)),
            "the rest share the fourth"
        );
        let many = Lanes::fit(9, px(264.));
        assert!(many.pitch >= token::PITCH.start && many.pitch < few.pitch);
        let crowd = Lanes::fit(40, px(216.));
        assert_eq!(crowd.pitch, token::PITCH.start);
        assert!(crowd.most < 12, "{}", crowd.most);
        assert_eq!(crowd.x(39), crowd.x(crowd.most));
        assert!(crowd.text_after(39) < px(216.) * 0.55);
        assert_eq!(Lanes::fit(0, px(264.)).most, 0);
    }
}
