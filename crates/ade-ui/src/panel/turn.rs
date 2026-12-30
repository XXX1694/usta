use std::time::Instant;

use gpui_kit::Styled;

use crate::cockpit::PanelTab;
use crate::tokens::motion::WORDS_COME;
use crate::tokens::{ease_out, space};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Side {
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Coming {
    pub(super) shown: f32,
    pub(super) from: Side,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Change {
    pub(super) by_keys: bool,
    pub(super) still: bool,
}

#[derive(Default)]
pub(super) struct Turned {
    stands: Option<(PanelTab, usize)>,
    since: Option<Instant>,
    began_at: f32,
    from: Option<Side>,
}

impl Turned {
    pub(in crate::panel) fn forgets(&mut self) {
        *self = Self::default();
    }

    fn shown(&self, now: Instant) -> f32 {
        let Some(since) = self.since else {
            return 1.0;
        };
        let passed = now.saturating_duration_since(since);
        if passed >= WORDS_COME {
            return 1.0;
        }
        let share = ease_out(passed.as_secs_f32() / WORDS_COME.as_secs_f32());
        self.began_at + (1.0 - self.began_at) * share
    }

    pub(super) fn follows(
        &mut self,
        tab: PanelTab,
        place: usize,
        change: Change,
        now: Instant,
    ) -> Option<Coming> {
        let before = self.stands.replace((tab, place));
        if change.still {
            self.since = None;
        }
        if let Some((_, was_at)) = before.filter(|(stood, _)| *stood != tab) {
            let reached = self.shown(now);
            self.began_at = if reached < 1.0 { reached } else { 0.0 };
            let moves = !change.still && !change.by_keys;
            self.since = moves.then_some(now);
            self.from = Some(match place < was_at {
                true => Side::Left,
                false => Side::Right,
            });
        }
        let shown = self.shown(now);
        let from = self.from.filter(|_| shown < 1.0)?;
        Some(Coming { shown, from })
    }
}

pub(super) fn coming<E: Styled>(page: E, coming: Option<Coming>) -> E {
    let Some(Coming { shown, from }) = coming else {
        return page;
    };
    let way = space::S2 * (1.0 - shown);
    let page = page.relative().opacity(shown);
    match from {
        Side::Left => page.left(-way),
        Side::Right => page.left(way),
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    const BY_HAND: Change = Change {
        by_keys: false,
        still: false,
    };

    fn opened(start: Instant) -> Turned {
        let mut turned = Turned::default();
        assert_eq!(turned.follows(PanelTab::Changes, 0, BY_HAND, start), None);
        turned
    }

    #[test]
    fn a_tab_comes_from_the_side_its_word_stands_on() {
        let start = Instant::now();
        let mut turned = opened(start);
        let first = turned.follows(PanelTab::Preview, 1, BY_HAND, start);
        assert_eq!(
            first,
            Some(Coming {
                shown: 0.0,
                from: Side::Right
            })
        );
        let half = start + WORDS_COME / 2;
        let on_its_way = turned.follows(PanelTab::Preview, 1, BY_HAND, half).unwrap();
        assert!(on_its_way.shown > 0.8, "quick at first: {on_its_way:?}");
        let rests = start + WORDS_COME;
        assert_eq!(turned.follows(PanelTab::Preview, 1, BY_HAND, rests), None);
        let back = turned
            .follows(PanelTab::Changes, 0, BY_HAND, rests)
            .unwrap();
        assert_eq!(back.from, Side::Left);
    }

    #[test]
    fn a_second_click_half_way_goes_on_from_where_it_is() {
        let start = Instant::now();
        let mut turned = opened(start);
        turned.follows(PanelTab::Preview, 1, BY_HAND, start);
        let soon = start + Duration::from_millis(40);
        let before = turned.follows(PanelTab::Preview, 1, BY_HAND, soon).unwrap();
        let again = turned.follows(PanelTab::Team, 2, BY_HAND, soon).unwrap();
        assert_eq!(again.shown, before.shown, "nothing goes dark again");
        let later = soon + Duration::from_millis(40);
        let goes_on = turned.follows(PanelTab::Team, 2, BY_HAND, later).unwrap();
        assert!(goes_on.shown > again.shown);
        let rests = soon + WORDS_COME;
        assert_eq!(turned.follows(PanelTab::Team, 2, BY_HAND, rests), None);
    }

    #[test]
    fn from_the_keyboard_and_with_reduced_motion_a_tab_is_simply_there() {
        let start = Instant::now();
        for change in [
            Change {
                by_keys: true,
                still: false,
            },
            Change {
                by_keys: false,
                still: true,
            },
        ] {
            let mut turned = opened(start);
            assert_eq!(turned.follows(PanelTab::Preview, 1, change, start), None);
        }
        let mut turned = opened(start);
        turned.follows(PanelTab::Preview, 1, BY_HAND, start);
        let still = Change {
            by_keys: false,
            still: true,
        };
        assert_eq!(turned.follows(PanelTab::Preview, 1, still, start), None);
    }
}
