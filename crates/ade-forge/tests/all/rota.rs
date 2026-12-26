use std::path::PathBuf;

use ade_core::ids::SessionId;
use ade_forge::{
    Ask, Check, Gate, Joins, Lack, Marks, News, Outcome, Place, Pr, PrId, PrState, Read, Review,
    Rota, Stands,
};
use chrono::{DateTime, TimeDelta, Utc};

use crate::said::{harbor, pr_42};

type Answered = Result<Read<Pr>, Lack>;

pub fn place(branch: &str) -> Place {
    Place {
        repo: harbor(),
        branch: branch.to_owned(),
        root: PathBuf::from("/work/harbor_app"),
        is_pushed: true,
    }
}

pub fn pr(outcomes: &[Outcome]) -> Pr {
    let id = pr_42();
    let check = |(number, outcome): (usize, &Outcome)| Check {
        name: format!("check {number}"),
        group: "ci".to_owned(),
        outcome: outcome.clone(),
        job: None,
        link: None,
        failed_step: None,
        began_at: None,
        ended_at: None,
    };
    Pr {
        url: id.page(),
        id,
        title: "Uneven splits".to_owned(),
        state: PrState::Open,
        is_draft: false,
        head: "1a2b3c4".to_owned(),
        branch: "feature/splits".to_owned(),
        base: "main".to_owned(),
        from_a_fork: false,
        joins: Joins::Yes,
        gate: Gate::Open,
        held_by: None,
        review: Review::NotNeeded,
        asked_by: Vec::new(),
        checks: outcomes.iter().enumerate().map(check).collect(),
        open_threads: 0,
        closes: Vec::new(),
        merged_as: None,
        commits: Vec::new(),
        commit_count: 1,
        files: 1,
        added: 1,
        removed: 0,
        changed_at: noon(),
    }
}

fn noon() -> DateTime<Utc> {
    DateTime::from_timestamp(1_798_000_000, 0).unwrap()
}

fn new(pr: Pr) -> Answered {
    Ok(Read::New(pr, Marks::default()))
}

struct Day {
    rota: Rota,
    now: DateTime<Utc>,
    session: SessionId,
}

impl Day {
    fn begins() -> Self {
        let mut rota = Rota::default();
        let session = SessionId::new();
        rota.window(true);
        rota.looks_at(session, Some(place("feature/splits")));
        Self {
            rota,
            now: noon(),
            session,
        }
    }

    fn with_a_pr() -> Self {
        let mut day = Self::begins();
        day.rota.numbered(day.session, pr_42());
        day
    }

    fn shown(mut self) -> Self {
        self.rota.shows(Some(self.session), self.now);
        self
    }

    fn passes(&mut self, seconds: i64) -> Vec<Ask> {
        let mut asked = Vec::new();
        for _ in 0..seconds {
            asked.extend(self.rota.due(self.now));
            self.now += TimeDelta::seconds(1);
        }
        asked
    }

    fn times(&mut self, seconds: i64, answer: impl Fn(usize) -> Answered) -> Vec<i64> {
        let began = self.now;
        let mut times = Vec::new();
        for _ in 0..=seconds {
            for _ in self.rota.due(self.now) {
                let answered = answer(times.len());
                times.push((self.now - began).num_seconds());
                self.rota.read(&pr_42(), answered, self.now);
            }
            self.now += TimeDelta::seconds(1);
        }
        times
    }
}

#[test]
fn without_a_pr_and_out_of_sight_nobody_is_asked_anything() {
    let mut day = Day::begins();
    assert_eq!(day.passes(600), []);
    let mut not_sent = Day::begins();
    let place = Place {
        is_pushed: false,
        ..place("feature/new")
    };
    not_sent.rota.looks_at(not_sent.session, Some(place));
    assert_eq!(not_sent.shown().passes(600), []);
}

#[test]
fn a_branch_that_was_sent_is_looked_up_once_when_it_is_shown() {
    let mut day = Day::begins().shown();
    let asked = day.passes(600);
    assert_eq!(asked.len(), 1);
    assert!(matches!(&asked[0], Ask::Find { session, .. } if *session == day.session));
    let none = day.rota.found(
        day.session,
        &place("feature/splits"),
        Ok(Vec::new()),
        day.now,
    );
    assert_eq!(none, []);
    assert_eq!(day.passes(600), []);
}

#[test]
fn a_search_that_failed_without_a_network_is_made_again_ever_more_rarely() {
    let mut day = Day::begins().shown();
    let mut times = Vec::new();
    for second in 0..1_000 {
        for _ in day.rota.due(day.now) {
            times.push(second);
            let answer = match times.len() {
                5 => Ok(vec![pr_42()]),
                _ => Err(Lack::Offline),
            };
            let news = day
                .rota
                .found(day.session, &place("feature/splits"), answer, day.now);
            assert_eq!(news.len(), usize::from(times.len() == 5));
        }
        if times.len() == 5 {
            break;
        }
        day.now += TimeDelta::seconds(1);
    }
    assert_eq!(times, [0, 30, 90, 210, 510]);
}

#[test]
fn a_number_from_another_repository_is_not_taken() {
    let mut day = Day::begins();
    let page = "https://github.com/other/app/pull/42";
    let foreign = PrId::at(page).unwrap();
    assert_eq!(day.rota.numbered(day.session, foreign), []);
    assert_eq!(day.passes(600), []);
}

#[test]
fn after_a_push_the_pr_is_looked_for_twice() {
    let mut day = Day::begins();
    day.rota.pushed(day.session, day.now);
    let mut times = Vec::new();
    for second in 0..600 {
        for _ in day.rota.due(day.now) {
            times.push(second);
            day.rota.found(
                day.session,
                &place("feature/splits"),
                Ok(Vec::new()),
                day.now,
            );
        }
        day.now += TimeDelta::seconds(1);
    }
    assert_eq!(times, [5, 30]);
}

#[test]
fn a_push_takes_the_old_checks_down_until_the_new_ones_are_read() {
    let mut day = Day::with_a_pr();
    let failed = || pr(&[Outcome::Failed]);
    let read = |day: &mut Day, pr: Pr| day.rota.read(&pr_42(), new(pr), day.now);
    read(&mut day, failed());
    let news = day
        .rota
        .waits_for_new_checks(day.session, "9f8e7d6", day.now);
    let stands = |news: &[News]| {
        let seen = news[0].followed.as_ref()?.seen.as_ref()?;
        Some(seen.stands())
    };
    assert_eq!(stands(&news), Some(Stands::NotSaidYet));
    day.now += TimeDelta::seconds(5);
    assert_eq!(
        read(&mut day, failed()),
        [],
        "the server has not seen it yet"
    );
    let fresh = Pr {
        head: "9f8e7d6".to_owned(),
        ..pr(&[Outcome::Runs])
    };
    let news = read(&mut day, fresh);
    assert_eq!(stands(&news), Some(Stands::Checking { done: 0, all: 1 }));

    let same = day
        .rota
        .waits_for_new_checks(day.session, "9f8e7d6", day.now);
    assert_eq!(same, [], "these are the checks of what was sent");
    day.rota
        .waits_for_new_checks(day.session, "5c4d3e2", day.now);
    day.now += TimeDelta::minutes(2);
    let old = Pr {
        head: "9f8e7d6".to_owned(),
        ..failed()
    };
    let news = read(&mut day, old);
    let failed = Stands::Failed(vec!["check 0".to_owned()]);
    assert_eq!(stands(&news), Some(failed), "nobody waits for ever");
}

#[test]
fn a_number_from_the_status_line_is_news_before_anybody_is_asked() {
    let mut day = Day::begins();
    let news = day.rota.numbered(day.session, pr_42());
    let followed = news[0].followed.as_ref().unwrap();
    assert_eq!((followed.number, &followed.seen), (Some(42), &None));
    assert_eq!(day.rota.numbered(day.session, pr_42()), []);
    assert!(matches!(&day.passes(1)[..], [Ask::Read { pr, known: None }] if *pr == pr_42()));
}

#[test]
fn checks_that_run_are_asked_about_often_only_in_sight() {
    let going = |_| new(pr(&[Outcome::Runs]));
    let seen = Day::with_a_pr().shown().times(100, going);
    assert_eq!(seen, [0, 20, 40, 60, 80, 100]);
    let unseen = Day::with_a_pr().times(130, going);
    assert_eq!(unseen, [0, 60, 120]);
}

#[test]
fn a_pr_at_rest_is_asked_about_seldom_and_an_ended_one_never() {
    let rests = |_| new(pr(&[Outcome::Passed]));
    assert_eq!(Day::with_a_pr().shown().times(700, rests), [0, 300, 600]);
    let mut day = Day::with_a_pr();
    day.rota.window(false);
    assert_eq!(day.times(1_000, rests), [0, 900]);
    let merged = |_| {
        new(Pr {
            state: PrState::Merged,
            ..pr(&[Outcome::Runs])
        })
    };
    let mut day = Day::with_a_pr();
    assert_eq!(day.times(4_000, merged), [0]);
    day.rota.shows(Some(day.session), day.now);
    assert_eq!(day.times(4_000, merged), [0], "once more when it is opened");
}

#[test]
fn github_that_thinks_is_asked_again_soon() {
    let thinks = |times: usize| {
        let joins = match times {
            0..3 => Joins::Unknown,
            _ => Joins::Yes,
        };
        new(Pr {
            joins,
            ..pr(&[Outcome::Passed])
        })
    };
    assert_eq!(Day::with_a_pr().times(200, thinks), [0, 3, 9, 21]);
    let always = |_| {
        new(Pr {
            joins: Joins::Unknown,
            ..pr(&[Outcome::Passed])
        })
    };
    let rare = Day::with_a_pr().times(330, always);
    assert_eq!(rare, [0, 3, 9, 21, 321]);
}

#[test]
fn without_a_network_the_last_sight_stays_and_the_tries_grow_rare() {
    let mut day = Day::with_a_pr().shown();
    day.times(0, |_| new(pr(&[Outcome::Passed])));
    let read_at = day.now - TimeDelta::seconds(1);
    day.rota.again(day.session, day.now);
    day.rota.due(day.now);
    let news = day.rota.read(&pr_42(), Err(Lack::Offline), day.now);
    let followed = news[0].followed.clone().unwrap();
    assert_eq!(followed.lack, Some(Lack::Offline));
    assert_eq!(
        (followed.read_at, followed.seen.is_some()),
        (Some(read_at), true)
    );
    let again = day.rota.read(&pr_42(), Err(Lack::Offline), day.now);
    assert_eq!(again, [], "the same is told once");
    let back = day.rota.read(&pr_42(), Ok(Read::Same), day.now);
    assert_eq!(back[0].followed.as_ref().unwrap().lack, None);
    let away = Day::with_a_pr().times(900, |_| Err(Lack::Offline));
    assert_eq!(away, [0, 30, 90, 210, 510, 810]);
}

#[test]
fn a_limit_is_waited_for_and_a_missing_sign_in_waits_for_a_person() {
    let until = noon() + TimeDelta::seconds(600);
    let limited = |until| move |_| Err(Lack::Limited { until });
    let named = Day::with_a_pr().shown().times(700, limited(Some(until)));
    assert_eq!(named[..2], [0, 600]);
    let unnamed = Day::with_a_pr().shown().times(1_000, limited(None));
    assert_eq!(unnamed, [0, 900]);
    let nobody = |_| Err(Lack::NoSignIn);
    assert_eq!(Day::with_a_pr().times(4_000, nobody), [0]);
    assert_eq!(Day::with_a_pr().shown().times(130, nobody), [0, 60, 120]);
}

#[test]
fn a_whole_reading_comes_every_ten_minutes_whatever_the_marks_say() {
    let mut day = Day::with_a_pr().shown();
    let mut whole = Vec::new();
    for second in 0..1_300 {
        for ask in day.rota.due(day.now) {
            let Ask::Read { known, .. } = ask else {
                continue;
            };
            let answer = match known {
                Some(_) => Ok(Read::Same),
                None => {
                    whole.push(second);
                    new(pr(&[Outcome::Runs]))
                }
            };
            day.rota.read(&pr_42(), answer, day.now);
        }
        day.now += TimeDelta::seconds(1);
    }
    assert_eq!(whole, [0, 600, 1_200]);
}

#[test]
fn two_sessions_with_one_pr_are_told_of_one_question() {
    let mut day = Day::with_a_pr();
    let other = SessionId::new();
    day.rota.looks_at(other, Some(place("feature/splits")));
    day.rota.numbered(other, pr_42());
    assert_eq!(day.passes(5).len(), 1);
    let news = day.rota.read(&pr_42(), new(pr(&[])), day.now);
    let mut told: Vec<SessionId> = news.iter().map(|news| news.session).collect();
    told.sort_unstable();
    let mut both = vec![day.session, other];
    both.sort_unstable();
    assert_eq!(told, both);
}

#[test]
fn never_more_than_two_questions_and_twenty_prs() {
    let mut rota = Rota::default();
    let sessions: Vec<SessionId> = (0..25).map(|_| SessionId::new()).collect();
    for (number, session) in (1..).zip(&sessions) {
        rota.looks_at(*session, Some(place(&format!("feature/{number}"))));
        rota.numbered(*session, harbor().pr(number));
    }
    let mut asked = std::collections::BTreeSet::new();
    let mut now = noon();
    for _ in 0..200 {
        let due = rota.due(now);
        assert!(due.len() <= 2, "{}", due.len());
        assert_eq!(rota.due(now), []);
        for ask in due {
            if let Ask::Read { pr: id, .. } = ask {
                asked.insert(id.number);
                rota.read(
                    &id,
                    new(Pr {
                        id: id.clone(),
                        branch: format!("feature/{}", id.number),
                        ..pr(&[Outcome::Runs])
                    }),
                    now,
                );
            }
        }
        now += TimeDelta::seconds(1);
    }
    assert_eq!(asked.len(), 20);
}

#[test]
fn another_branch_lets_the_pr_go_and_a_late_answer_changes_nothing() {
    let mut day = Day::with_a_pr();
    day.passes(1);
    let session = day.session;
    let news = day.rota.looks_at(session, Some(place("feature/next")));
    let gone = News {
        session,
        followed: None,
    };
    assert_eq!(news, [gone]);
    assert_eq!(day.rota.read(&pr_42(), new(pr(&[])), day.now), []);
    let late = day
        .rota
        .found(session, &place("feature/splits"), Ok(vec![pr_42()]), noon());
    assert_eq!(late, []);
    let ours = day
        .rota
        .found(session, &place("feature/next"), Ok(vec![pr_42()]), noon());
    assert_eq!(ours.len(), 1);
}

#[test]
fn what_was_known_before_a_restart_is_asked_about_only_while_it_is_open() {
    for (state, asked) in [(PrState::Open, 1), (PrState::Merged, 0)] {
        let mut day = Day::begins();
        let seen = Pr {
            state,
            ..pr(&[Outcome::Passed])
        };
        let mut followed = ade_forge::Followed::found(&pr_42(), "feature/splits");
        followed.seen = Some(seen);
        followed.read_at = Some(noon() - TimeDelta::hours(8));
        day.rota.remembers(day.session, followed.clone());
        assert_eq!(day.passes(10).len(), asked, "{state:?}");
        followed.branch = "feature/other".to_owned();
        let mut elsewhere = Day::begins();
        elsewhere.rota.remembers(elsewhere.session, followed);
        assert_eq!(elsewhere.passes(10), []);
    }
}

#[test]
fn a_pr_of_another_branch_is_let_go_once_it_is_read() {
    let mut day = Day::begins();
    day.rota.looks_at(day.session, Some(place("feature/next")));
    day.rota.numbered(day.session, pr_42());
    day.passes(1);
    let news = day.rota.read(&pr_42(), new(pr(&[])), day.now);
    let gone = News {
        session: day.session,
        followed: None,
    };
    assert_eq!(news, [gone]);
    assert_eq!(day.passes(600), []);
}
