use std::ops::Range;
use std::sync::Arc;

use ade_git::{History, Line, MOST_LANES, Part, Standing};
use gpui_kit::component::ActiveTheme;
use gpui_kit::{App, Hsla, Pixels, px, rgb};

use super::shape::Shape;
use crate::fill;
use crate::theme::drawn;
use crate::tokens::{commits as token, mix, size};

const HUES: [usize; 3] = [1, 3, 2];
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
        let room = room * token::SHARE;
        let pitch = (room / gaps).clamp(token::PITCH.start, token::PITCH.end);
        let holds = (room / pitch).floor().max(1.);
        let most = (0..wanted)
            .rev()
            .find(|lane| f32::from(*lane) <= holds)
            .unwrap_or_default();
        Self {
            pitch: px(f32::from(pitch).floor()),
            most,
        }
    }

    pub(super) fn x(&self, lane: u16) -> Pixels {
        token::LEAD + self.pitch * f32::from(lane.min(self.most))
    }

    pub(super) fn text(&self) -> Pixels {
        self.x(self.most) + token::APART + token::DOT / 2.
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
}

pub(super) struct Inks {
    lines: [Hsla; LIVE + 1],
    spine: Hsla,
    crowd: Hsla,
    pub(super) ground: Hsla,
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
            here: theme.foreground,
        }
    }

    fn lane(&self, lane: u16) -> Hsla {
        match lane {
            0 => self.spine,
            MOST_LANES.. => self.crowd,
            lane => self.lines[usize::from(lane - 1) % HUES.len()],
        }
    }
}

impl Look {
    pub(super) fn is_live(&self, at: usize, lane: u16) -> bool {
        self.live
            .iter()
            .any(|live| live.lane == lane && live.rows.contains(&at))
    }

    pub(super) fn ink(&self, at: usize, lane: u16, inks: &Inks) -> Hsla {
        if self.is_live(at, lane) {
            return inks.lines[LIVE];
        }
        let ink = inks.lane(lane);
        match self.history.standing(at) {
            Standing::OnlyThere if lane == self.history.lane(at) => {
                mix(inks.ground, ink, token::FAR)
            }
            _ => ink,
        }
    }

    pub(super) fn bend_ink(&self, at: usize, line: &Line, inks: &Inks) -> Hsla {
        let own = self.history.lane(at);
        let lane = match line.part {
            Part::Below => own.max(line.lane),
            Part::Above | Part::Through => line.lane,
        };
        if line.part == Part::Below && self.is_live(at + 1, line.lane) {
            return inks.lines[LIVE];
        }
        self.ink(at, lane, inks)
    }
}

pub(super) fn thickness(lane: u16) -> Pixels {
    if lane == 0 { token::SPINE } else { token::LINE }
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

pub(super) fn names_room() -> Pixels {
    size::CAPTION_LINE
}

#[cfg(test)]
mod tests {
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
        assert!(crowd.text() < px(216.) * 0.55);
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
        assert_eq!(live[0].rows, 0..3, "it joins the line of main at its first commit");
    }
}
