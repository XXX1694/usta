use std::path::PathBuf;
use std::sync::Arc;

use ade_git::{History, Line, Part, Standing};
use gpui_kit::component::ActiveTheme;
use gpui_kit::{App, Hsla, Pixels};

use super::live::{Live, Places};
use super::server::Server;
use super::shape::Shape;
use crate::fill;
use crate::tokens::{commits as token, mix};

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
        after.max(token::LABEL.px())
    }
}

pub(super) struct Look {
    pub(super) history: Arc<History>,
    pub(super) shape: Arc<Shape>,
    pub(super) lanes: Lanes,
    pub(super) places: Arc<Places>,
    pub(super) server: Server,
    pub(super) here: Option<usize>,
    pub(super) open: Option<PathBuf>,
    pub(super) pointed: Option<PathBuf>,
    pub(super) room: Pixels,
    pub(super) chosen: Option<usize>,
}

pub(super) struct Inks {
    mine: Hsla,
    pub(super) branch: Hsla,
    merge: Hsla,
    live: Hsla,
    live_aside: Hsla,
    pub(super) ground: Hsla,
    chosen: Hsla,
    pub(super) here: Hsla,
}

impl Inks {
    pub(super) fn of(look: &Look, cx: &App) -> Self {
        let theme = cx.theme();
        let ground = theme.background;
        let grey = |share: f32| mix(ground, theme.muted_foreground, share);
        Self {
            mine: grey(if look.rests() { token::BRANCH } else { 1.0 }),
            branch: grey(token::BRANCH),
            merge: grey(token::LINK),
            live: theme.ring,
            live_aside: mix(ground, theme.ring, token::HALF),
            ground,
            chosen: fill::hover(cx),
            here: theme.foreground,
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

    fn holds(&self, live: &Live, at: usize) -> bool {
        live.lane == self.history.lane(at) && live.rows.contains(&at)
    }

    fn live_line(&self, at: usize, line: &Line, inks: &Inks) -> Option<Hsla> {
        self.lit(inks, |live| {
            let is_in = |at: usize| live.lane == line.lane && live.rows.contains(&at);
            let meets = match line.part {
                Part::Through => is_in(at),
                Part::Above => at > 0 && is_in(at) && is_in(at - 1),
                Part::Below => is_in(at) && is_in(at + 1),
            };
            meets && !line.merges
        })
    }

    pub(super) fn is_at_work(&self, at: usize) -> bool {
        let mut lines = self.places.lines.iter();
        lines.any(|live| live.by_agent && self.holds(live, at))
    }

    pub(super) fn is_mine(&self, at: usize) -> bool {
        let mut lines = self.places.lines.iter();
        let mine = |live: &Live| self.open.as_ref() == Some(&live.folder);
        self.here == Some(at) || lines.any(|live| mine(live) && self.holds(live, at))
    }

    pub(super) fn dot_ink(&self, at: usize, inks: &Inks) -> Hsla {
        let lit = self.lit(inks, |live| self.holds(live, at));
        lit.unwrap_or_else(|| {
            let far = self.history.standing(at) == Standing::OnlyThere;
            match self.history.lane(at) {
                _ if far => inks.branch,
                0 => inks.mine,
                _ => mix(inks.branch, inks.mine, token::HALF),
            }
        })
    }

    pub(super) fn line_ink(&self, at: usize, line: &Line, inks: &Inks) -> (Hsla, bool) {
        match self.live_line(at, line, inks) {
            Some(ink) => (ink, true),
            None => (self.resting_ink(at, line, inks), false),
        }
    }

    fn resting_ink(&self, at: usize, line: &Line, inks: &Inks) -> Hsla {
        let leaves = line.part == Part::Below && self.history.lane(at) > line.lane;
        match line.lane {
            _ if line.merges || line.far || self.reaches_up(at, line) => inks.merge,
            0 if !leaves => inks.mine,
            _ => inks.branch,
        }
    }

    fn reaches_up(&self, at: usize, line: &Line) -> bool {
        let above_me = match line.part {
            Part::Above => self.here >= Some(at),
            Part::Through | Part::Below => self.here > Some(at),
        };
        line.lane == 0 && above_me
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
    (token::ROW / 2.).px()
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
        let five = Lanes::few(9);
        assert_eq!(
            (five.most, five.edge),
            (4, Some(4)),
            "the rest share the fifth"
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
