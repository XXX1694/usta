use std::time::Duration;

const PAUSES: [Duration; 2] = [Duration::from_secs(1), Duration::from_secs(5)];
const FALLS_COUNT_FOR: Duration = Duration::from_mins(5);
const RESTS_AFTER: Duration = Duration::from_mins(10);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Life {
    #[default]
    Asleep,
    Seeking,
    Missing,
    Starting,
    Ready,
    Fallen {
        again_at: Option<Duration>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Happened {
    Wanted,
    Found,
    NotFound,
    Answered,
    Fell,
    AskedAgain,
    SoughtAgain,
    Unneeded,
    TimePassed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Does {
    Nothing,
    Seeks,
    Starts,
    OpensTheFiles,
    StartsAnew,
    Ends,
}

#[derive(Clone, Debug, Default)]
pub struct Keeper {
    life: Life,
    falls: Vec<Duration>,
    used_at: Duration,
}

impl Keeper {
    pub fn life(&self) -> Life {
        self.life
    }

    pub fn used_at(&self) -> Duration {
        self.used_at
    }

    pub fn due(&self) -> Option<Duration> {
        match self.life {
            Life::Ready => Some(self.used_at + RESTS_AFTER),
            Life::Fallen { again_at } => again_at,
            _ => None,
        }
    }

    pub fn is_alive(&self) -> bool {
        matches!(self.life, Life::Starting | Life::Ready)
    }

    fn falls(&mut self, now: Duration) -> Life {
        self.falls
            .retain(|at| now.saturating_sub(*at) < FALLS_COUNT_FOR);
        let pause = PAUSES.get(self.falls.len());
        self.falls.push(now);
        Life::Fallen {
            again_at: pause.map(|pause| now + *pause),
        }
    }

    pub fn takes(&mut self, happened: Happened, now: Duration) -> Does {
        if happened == Happened::Wanted {
            self.used_at = now;
        }
        let (life, does) = match (self.life, happened) {
            (Life::Asleep, Happened::Wanted) => (Life::Seeking, Does::Seeks),
            (Life::Missing | Life::Asleep, Happened::AskedAgain) => (Life::Seeking, Does::Seeks),
            (Life::Missing, Happened::SoughtAgain) => (Life::Missing, Does::Seeks),
            (Life::Seeking | Life::Missing, Happened::Found) => (Life::Starting, Does::Starts),
            (Life::Starting | Life::Ready, Happened::AskedAgain) => {
                self.falls.clear();
                (Life::Starting, Does::StartsAnew)
            }
            (Life::Seeking, Happened::NotFound) => (Life::Missing, Does::Nothing),
            (Life::Starting, Happened::Answered) => (Life::Ready, Does::OpensTheFiles),
            (Life::Starting | Life::Ready, Happened::Fell) => (self.falls(now), Does::Nothing),
            (Life::Starting | Life::Ready, Happened::Unneeded) => (Life::Asleep, Does::Ends),
            (_, Happened::Unneeded) => (Life::Asleep, Does::Nothing),
            (Life::Ready, Happened::TimePassed)
                if now.saturating_sub(self.used_at) >= RESTS_AFTER =>
            {
                (Life::Asleep, Does::Ends)
            }
            (
                Life::Fallen {
                    again_at: Some(again_at),
                },
                Happened::TimePassed,
            ) if now >= again_at => (Life::Starting, Does::Starts),
            (Life::Fallen { .. }, Happened::AskedAgain) => {
                self.falls.clear();
                (Life::Starting, Does::Starts)
            }
            (life, _) => (life, Does::Nothing),
        };
        self.life = life;
        does
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(seconds: u64) -> Duration {
        Duration::from_secs(seconds)
    }

    fn ready() -> Keeper {
        let mut keeper = Keeper::default();
        assert_eq!(keeper.takes(Happened::Wanted, at(0)), Does::Seeks);
        assert_eq!(keeper.takes(Happened::Found, at(0)), Does::Starts);
        assert_eq!(keeper.takes(Happened::Answered, at(1)), Does::OpensTheFiles);
        keeper
    }

    #[test]
    fn a_server_that_nobody_asks_rests_and_wakes_when_it_is_wanted() {
        let mut keeper = ready();
        assert_eq!(keeper.takes(Happened::TimePassed, at(599)), Does::Nothing);
        keeper.takes(Happened::Wanted, at(599));
        assert_eq!(keeper.takes(Happened::TimePassed, at(601)), Does::Nothing);
        assert_eq!(keeper.due(), Some(at(1_199)));
        assert_eq!(keeper.takes(Happened::TimePassed, at(1_199)), Does::Ends);
        assert_eq!(keeper.due(), None);
        assert_eq!(keeper.life(), Life::Asleep);
        assert_eq!(keeper.takes(Happened::Wanted, at(2_000)), Does::Seeks);
    }

    #[test]
    fn a_server_that_falls_is_started_with_growing_pauses_and_left_after_three() {
        let mut keeper = ready();
        for (falls_at, again_at) in [(10, 11), (20, 25)] {
            keeper.takes(Happened::Fell, at(falls_at));
            let life = Life::Fallen {
                again_at: Some(at(again_at)),
            };
            assert_eq!(keeper.life(), life);
            let early = at(again_at) - Duration::from_millis(1);
            assert_eq!(keeper.takes(Happened::TimePassed, early), Does::Nothing);
            assert_eq!(
                keeper.takes(Happened::TimePassed, at(again_at)),
                Does::Starts
            );
            keeper.takes(Happened::Answered, at(again_at));
        }
        keeper.takes(Happened::Fell, at(30));
        assert_eq!(keeper.life(), Life::Fallen { again_at: None });
        assert_eq!(keeper.takes(Happened::Wanted, at(31)), Does::Nothing);
        assert_eq!(keeper.takes(Happened::TimePassed, at(9_000)), Does::Nothing);
        assert_eq!(keeper.takes(Happened::AskedAgain, at(9_000)), Does::Starts);
    }

    #[test]
    fn falls_of_long_ago_are_forgotten() {
        let mut keeper = ready();
        for hour in 1..9 {
            let now = at(hour * 3_600);
            keeper.takes(Happened::Fell, now);
            let life = Life::Fallen {
                again_at: Some(now + at(1)),
            };
            assert_eq!(keeper.life(), life);
            keeper.takes(Happened::TimePassed, now + at(1));
            keeper.takes(Happened::Answered, now + at(2));
        }
    }

    #[test]
    fn a_missing_server_is_not_sought_at_every_letter() {
        let mut keeper = Keeper::default();
        keeper.takes(Happened::Wanted, at(0));
        assert_eq!(keeper.takes(Happened::NotFound, at(0)), Does::Nothing);
        assert_eq!(keeper.takes(Happened::Wanted, at(1)), Does::Nothing);
        assert_eq!(keeper.takes(Happened::AskedAgain, at(2)), Does::Seeks);
    }
}
