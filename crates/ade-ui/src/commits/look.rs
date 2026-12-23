use std::ops::Range;
use std::sync::Arc;

use ade_git::{History, Line, MOST_LANES, Part, Standing, TINTS};
use gpui_kit::component::ActiveTheme;
use gpui_kit::{App, Hsla, Pixels, rgb};

use super::makers::Makers;
use super::shape::Shape;
use crate::fill;
use crate::theme::drawn;
use crate::tokens::{commits as token, mix};

const HUES: [usize; TINTS as usize] = [1, 3, 2];
const LIVE: usize = HUES.len();

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Lanes {
    pub(super) pitch: Pixels,
    pub(super) most: u16,
}

impl Lanes {
    pub(super) fn fit(wanted: u16, room: Pixels) -> Self {
        let wanted = wanted.max(1);
        let gaps = f32::from(wanted.saturating_sub(1).max(1));
        let pitch = room * token::SHARE / gaps;
        let pitch = pitch.clamp(token::PITCH.start, token::PITCH.end).floor();
        let holds = (room * token::REACH / pitch).floor().max(1.);
        let most = (0..wanted)
            .rev()
            .find(|lane| f32::from(*lane) <= holds)
            .unwrap_or_default();
        Self { pitch, most }
    }

    pub(super) fn x(&self, lane: u16) -> Pixels {
        token::LEAD + self.pitch * f32::from(lane.min(self.most))
    }

    fn text_after(&self, lane: u16) -> Pixels {
        self.x(lane) + token::APART + token::DOT / 2.
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Live {
    pub(super) lane: u16,
    pub(super) rows: Range<usize>,
}

pub(super) struct Look {
    pub(super) history: Arc<History>,
    pub(super) shape: Arc<Shape>,
    pub(super) lanes: Lanes,
    pub(super) live: Arc<Vec<Live>>,
    pub(super) here: Option<usize>,
    pub(super) room: Pixels,
    pub(super) makers: Arc<Makers>,
    pub(super) chosen: Option<usize>,
}

pub(super) struct Inks {
    lines: [Hsla; LIVE + 1],
    spine: Hsla,
    crowd: Hsla,
    pub(super) ground: Hsla,
    chosen: Hsla,
    pub(super) here: Hsla,
}

impl Inks {
    pub(super) fn of(cx: &App) -> Self {
        let theme = cx.theme();
        let quiet = |hue: usize| {
            let hue: Hsla = rgb(drawn::SERIES[hue]).into();
            mix(theme.background, hue, token::QUIET)
        };
        Self {
            lines: [
                quiet(HUES[0]),
                quiet(HUES[1]),
                quiet(HUES[2]),
                theme.primary,
            ],
            spine: fill::control(),
            crowd: rgb(drawn::EDGE).into(),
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
    pub(super) fn is_live(&self, at: usize, lane: u16) -> bool {
        self.live
            .iter()
            .any(|live| live.lane == lane && live.rows.contains(&at))
    }

    fn is_live_line(&self, at: usize, line: &Line) -> bool {
        let own = self.history.lane(at);
        match line.part {
            Part::Through => self.is_live(at, line.lane),
            Part::Above => at > 0 && self.is_live(at, line.lane) && self.is_live(at - 1, line.lane),
            Part::Below if line.lane < own => self.is_live(at, own),
            Part::Below => self.is_live(at + 1, line.lane),
        }
    }

    pub(super) fn dot_ink(&self, at: usize, inks: &Inks) -> Hsla {
        let lane = self.history.lane(at);
        if self.is_live(at, lane) {
            return inks.lines[LIVE];
        }
        let far = self.history.standing(at) == Standing::OnlyThere;
        inks.lane(lane, self.history.tint(at), far)
    }

    pub(super) fn line_ink(&self, at: usize, line: &Line, inks: &Inks) -> Hsla {
        if self.is_live_line(at, line) {
            return inks.lines[LIVE];
        }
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
        self.lanes.text_after(self.widest(at))
    }

    pub(super) fn is_by_agent(&self, at: usize) -> bool {
        let commit = self.history.commit(at);
        commit.is_some_and(|commit| self.makers.contains_key(&commit.id))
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

pub(super) fn live_lines(history: &History, tips: &[usize]) -> Vec<Live> {
    tips.iter()
        .map(|tip| {
            let lane = history.lane(*tip);
            let mut last = *tip;
            for at in *tip..history.len() {
                let goes_on = |part: Part| {
                    let mut lines = history.lines(at).iter();
                    lines.any(|line| line.lane == lane && line.part == part)
                };
                last = at;
                let passes = goes_on(Part::Through);
                let own = history.lane(at) == lane;
                if !(passes || own && goes_on(Part::Below)) {
                    break;
                }
            }
            Live {
                lane,
                rows: *tip..last + 1,
            }
        })
        .filter(|live| live.lane != 0)
        .collect()
}

#[cfg(test)]
mod tests {
    use gpui_kit::px;

    use super::*;
    use crate::commits::sample::Sample;

    #[test]
    fn many_lanes_stand_closer_and_the_rest_share_the_last() {
        let few = Lanes::fit(2, px(264.));
        assert_eq!(few.pitch, token::PITCH.end);
        assert_eq!(few.most, 1);
        let many = Lanes::fit(9, px(264.));
        assert!(many.pitch >= token::PITCH.start && many.pitch < few.pitch);
        let crowd = Lanes::fit(40, px(216.));
        assert_eq!(crowd.pitch, token::PITCH.start);
        assert!(crowd.most < 12, "{}", crowd.most);
        assert_eq!(crowd.x(39), crowd.x(crowd.most));
        assert!(crowd.text_after(39) < px(216.) * 0.55);
        assert_eq!(Lanes::fit(0, px(264.)).most, 0);
    }

    #[test]
    fn the_line_of_an_agent_is_lit_from_its_tip_to_where_it_left() {
        let mut sample = Sample::by("Usta");
        let root = sample.commit("root", 1, &[]);
        let base = sample.commit("base", 2, &[root]);
        let first = sample.commit("first", 3, &[base]);
        let main = sample.commit("main", 4, &[base]);
        let tip = sample.commit("tip", 5, &[first]);
        sample.here("main", main, None);
        sample.worktree("usta/login", tip, "/work/slot-1");
        let history = sample.told(None);
        let live = live_lines(&history, &[0]);
        assert_eq!(live.len(), 1);
        assert_eq!(live[0].lane, 1);
        assert_eq!(
            live[0].rows,
            0..3,
            "it joins the line of main at its first commit"
        );
    }
}
