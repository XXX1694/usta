const REDS_AT_ONCE: usize = 2;
const LEAST: usize = 3;
const ENOUGH: usize = 4;
const REPEATS: usize = 7;
const MOST_UNKNOWN: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Passed,
    Failed,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Broke { good: usize, bad: usize },
    Always { since: usize },
    Unsteady { at: usize },
    PassesApart,
    FailsApart,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Next {
    Run(usize),
    Over(Verdict),
}

#[derive(Clone, Debug)]
pub struct Search {
    answers: Vec<Vec<Answer>>,
    told: Vec<Option<bool>>,
    passed: Option<usize>,
    failed: Option<usize>,
    last: Option<usize>,
}

impl Search {
    pub fn among(states: usize) -> Self {
        Self {
            answers: vec![Vec::new(); states.max(1)],
            told: vec![None; states.max(1)],
            passed: None,
            failed: None,
            last: None,
        }
    }

    #[must_use]
    pub fn told(mut self, told: Vec<Option<bool>>) -> Self {
        if told.len() != self.answers.len() {
            return self;
        }
        self.told = told;
        let now = self.now();
        let is = |at: &usize, wanted| self.told[*at] == Some(wanted);
        let passed = (0..now).rfind(|at| is(at, true));
        let after = passed.map_or(0, |at| at + 1);
        self.failed = (after..now).find(|at| is(at, false));
        let between = |at: usize| self.failed.unwrap_or(now) - at - 1;
        let all = depth(now, true);
        self.passed = passed.filter(|at| depth(between(*at), true) < all);
        self
    }

    pub fn now(&self) -> usize {
        self.answers.len() - 1
    }

    pub fn hears(&mut self, state: usize, answer: Answer) {
        if let Some(answers) = self.answers.get_mut(state) {
            answers.push(answer);
            self.last = Some(state);
        }
    }

    pub fn answer(&self, state: usize) -> Option<Answer> {
        self.answers.get(state)?.last().copied()
    }

    pub fn runs(&self) -> usize {
        self.answers.iter().map(Vec::len).sum()
    }

    pub fn range(&self) -> (Option<usize>, usize) {
        let good = self.good();
        (good, self.bad(good).unwrap_or(self.now()))
    }

    fn count(&self, state: usize, wanted: Answer) -> usize {
        let answers = self.answers[state].iter();
        answers.filter(|answer| **answer == wanted).count()
    }

    fn has(&self, state: usize, wanted: Answer) -> bool {
        self.count(state, wanted) > 0
    }

    fn is_untried(&self, state: usize) -> bool {
        self.answers[state].is_empty()
    }

    fn unsteady(&self) -> Option<usize> {
        let differ = |all: &Vec<Answer>| all.windows(2).any(|pair| pair[0] != pair[1]);
        self.answers.iter().position(differ)
    }

    fn good(&self) -> Option<usize> {
        let seen = (0..self.answers.len()).rfind(|at| self.has(*at, Answer::Passed));
        let told = self.passed.filter(|at| {
            let fell_before = (0..=*at).any(|state| self.has(state, Answer::Failed));
            !fell_before && !self.has(*at, Answer::Unknown)
        });
        seen.max(told)
    }

    fn bad(&self, good: Option<usize>) -> Option<usize> {
        let after = good.map_or(0, |good| good + 1);
        let seen = (after..self.answers.len()).find(|at| self.has(*at, Answer::Failed));
        let told = self
            .failed
            .filter(|at| *at >= after && self.is_untried(*at));
        let now = Some(self.now()).filter(|at| *at >= after && self.is_untried(*at));
        [seen, told, now].into_iter().flatten().min()
    }

    fn repeated(&self) -> usize {
        let decided = |state: usize| {
            let all = self.count(state, Answer::Passed) + self.count(state, Answer::Failed);
            all.saturating_sub(1)
        };
        (0..self.answers.len()).map(decided).sum()
    }

    pub fn step(&self) -> Next {
        if let Some(at) = self.unsteady() {
            return Next::Over(Verdict::Unsteady { at });
        }
        if let Some(last) = self.last {
            let reds = self.count(last, Answer::Failed);
            if (1..REDS_AT_ONCE).contains(&reds) {
                return Next::Run(last);
            }
        }
        if let Some(verdict) = self.contradicts_the_talk() {
            return Next::Over(verdict);
        }
        let good = self.good();
        let Some(bad) = self.bad(good) else {
            return Next::Over(match self.has(self.now(), Answer::Passed) {
                true => Verdict::PassesApart,
                false => Verdict::Unknown,
            });
        };
        let open = self.open_between(good, bad);
        if !open.is_empty() {
            return Next::Run(open[pick(open.len(), self.is_untried(bad))]);
        }
        if self.is_untried(bad) {
            return Next::Run(bad);
        }
        if let Some(at) = self.green_in_the_talk_after(good) {
            return Next::Run(at);
        }
        match good {
            None => Next::Over(Verdict::Always { since: bad }),
            Some(good) if self.is_untried(good) => Next::Run(good),
            Some(good) => self.makes_sure(good, bad),
        }
    }

    fn contradicts_the_talk(&self) -> Option<Verdict> {
        let mut told = self.told.iter().enumerate();
        told.find_map(|(at, told)| match told {
            Some(true) if self.has(at, Answer::Failed) => Some(Verdict::FailsApart),
            Some(false) if self.has(at, Answer::Passed) => Some(Verdict::PassesApart),
            _ => None,
        })
    }

    fn green_in_the_talk_after(&self, good: Option<usize>) -> Option<usize> {
        let last = self.told.iter().rposition(|told| *told == Some(true))?;
        (Some(last) > good && self.is_untried(last)).then_some(last)
    }

    fn open_between(&self, good: Option<usize>, bad: usize) -> Vec<usize> {
        let unknown = (0..self.answers.len()).filter(|at| self.has(*at, Answer::Unknown));
        if unknown.count() >= MOST_UNKNOWN {
            return Vec::new();
        }
        let from = good.map_or(0, |good| good + 1);
        (from..bad).filter(|at| self.is_untried(*at)).collect()
    }

    fn makes_sure(&self, good: usize, bad: usize) -> Next {
        let (greens, reds) = (
            self.count(good, Answer::Passed),
            self.count(bad, Answer::Failed),
        );
        let least = greens.min(reds);
        if least >= LEAST && self.repeated() >= REPEATS {
            return Next::Over(Verdict::Broke { good, bad });
        }
        let stands_on_the_bad = self.last == Some(bad);
        let (here, there) = match stands_on_the_bad {
            true => ((bad, reds), (good, greens)),
            false => ((good, greens), (bad, reds)),
        };
        Next::Run(match (here.1 < ENOUGH, there.1 < ENOUGH) {
            (false, true) => there.0,
            _ => here.0,
        })
    }

    pub fn about_runs(&self) -> usize {
        let (good, bad) = self.range();
        let runs = (good.map_or(0, |good| good + 1)..=bad).map(|first_bad| {
            let mut search = self.clone();
            while let Next::Run(at) = search.step() {
                search.hears(
                    at,
                    match at < first_bad {
                        true => Answer::Passed,
                        false => Answer::Failed,
                    },
                );
            }
            search.runs()
        });
        runs.max().unwrap_or_default()
    }
}

fn room(depth: u32, is_unsure: bool) -> usize {
    let all = 1_usize << depth.min(30);
    all - 1 - usize::from(is_unsure && depth > 0)
}

fn depth(open: usize, is_unsure: bool) -> u32 {
    let first = u32::from(is_unsure);
    let found = (first..).find(|depth| room(*depth, is_unsure) >= open);
    found.unwrap_or(first)
}

fn pick(open: usize, bad_is_unsure: bool) -> usize {
    let middle = open / 2;
    if !bad_is_unsure {
        return middle;
    }
    let left = depth(open, true) - 1;
    let least = (open - 1).saturating_sub(room(left, true));
    middle.max(least).min(room(left, false)).min(open - 1)
}
