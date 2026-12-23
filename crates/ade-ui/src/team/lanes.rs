use ade_core::{EventId, Party, Picture, Word, WordKind};

type Key = Option<EventId>;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Run {
    pub(super) who: Key,
    pub(super) lane: usize,
    pub(super) from: usize,
    pub(super) until: Option<usize>,
}

#[derive(Debug, Default, PartialEq)]
pub(super) struct Lanes {
    runs: Vec<Run>,
    free: Vec<bool>,
}

impl Lanes {
    pub(super) fn of(picture: &Picture) -> Self {
        let mut lanes = Self {
            runs: vec![Run {
                who: None,
                lane: 0,
                from: 0,
                until: None,
            }],
            free: vec![false],
        };
        for (row, word) in picture.words.iter().enumerate() {
            lanes.take(row, word);
        }
        lanes
    }

    fn take(&mut self, row: usize, word: &Word) {
        match (word.kind, &word.from, &word.to) {
            (WordKind::Task | WordKind::Message, _, Party::Member(key)) => {
                self.open(Some(*key), row);
            }
            (WordKind::Report | WordKind::Fault, Party::Member(key), _) => {
                self.close(Some(*key), row);
            }
            _ => {}
        }
    }

    fn open(&mut self, who: Key, row: usize) {
        if self.lane_at(who, row).is_some() {
            return;
        }
        let lane = match self.free.iter().position(|free| *free) {
            Some(lane) => lane,
            None => {
                self.free.push(true);
                self.free.len() - 1
            }
        };
        self.free[lane] = false;
        self.runs.push(Run {
            who,
            lane,
            from: row,
            until: None,
        });
    }

    fn close(&mut self, who: Key, row: usize) {
        let open = |run: &&mut Run| run.who == who && run.until.is_none();
        if let Some(run) = self.runs.iter_mut().find(open) {
            run.until = Some(row);
            self.free[run.lane] = true;
        }
    }

    pub(super) fn runs(&self) -> &[Run] {
        &self.runs
    }

    pub(super) fn count(&self) -> usize {
        self.free.len()
    }

    pub(super) fn starts_at(&self, party: &Party, row: usize) -> bool {
        let Party::Member(key) = party else {
            return false;
        };
        let mut runs = self.runs.iter();
        runs.any(|run| run.who == Some(*key) && run.from == row)
    }

    pub(super) fn lane_at(&self, who: Key, row: usize) -> Option<usize> {
        let mut runs = self.runs.iter().rev().filter(|run| run.who == who);
        let run = runs.find(|run| run.from <= row && run.until.is_none_or(|until| row <= until))?;
        Some(run.lane)
    }
}

#[cfg(test)]
mod tests {
    use ade_core::{BusEvent, Scene, Teams};

    use super::*;

    fn picture(scene: Scene) -> Picture {
        let staged = scene.set();
        let own = staged.events.iter().filter_map(|event| match event {
            BusEvent::Trace(trace) if Some(trace.session_id) == staged.shown => {
                Some(trace.as_ref())
            }
            _ => None,
        });
        let teams = Teams::from_events(own);
        teams.latest().unwrap().picture(Scene::held_at())
    }

    #[test]
    fn a_lane_that_came_back_is_given_to_the_next_agent() {
        let picture = picture(Scene::Team);
        let lanes = Lanes::of(&picture);
        let key = |at: usize| picture.members[at].key();
        let last = picture.words.len();
        assert_eq!(lanes.lane_at(key(0), 0), Some(1));
        assert_eq!(lanes.lane_at(key(0), last), None, "it has reported");
        assert_eq!(lanes.lane_at(key(3), last), Some(1));
        assert_eq!(lanes.free.len(), 4);
    }

    #[test]
    fn nobody_shares_a_lane_with_another_at_the_same_time() {
        let picture = picture(Scene::TeamCrowd);
        let lanes = Lanes::of(&picture);
        for row in 0..picture.words.len() {
            let within = |run: &&Run| run.from < row && run.until.is_none_or(|until| row < until);
            let mut taken: Vec<usize> =
                lanes.runs.iter().filter(within).map(|it| it.lane).collect();
            let all = taken.len();
            taken.sort_unstable();
            taken.dedup();
            assert_eq!(taken.len(), all, "row {row}");
        }
    }
}
