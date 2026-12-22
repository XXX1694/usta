use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_devices::live::{Area, Place};
use ade_mcp::{Act, Caller, Deed, News};

use super::crew::Crew;
use super::marks::{Mark, Tone};
use super::pace::Next;
use super::track::Shown;
use crate::agent_look::time;

const MS: Duration = Duration::from_millis(1);

struct Play {
    crew: Crew,
    now: Instant,
    next: u64,
    calm: bool,
}

fn area(x: f32, y: f32) -> Area {
    Area {
        left: x - 0.2,
        top: y - 0.03,
        width: 0.4,
        height: 0.06,
    }
}

fn agent(name: Option<&str>) -> Caller {
    Caller {
        agent: name.map(str::to_owned),
        kind: name.map(|_| "qa".to_owned()),
    }
}

impl Play {
    fn new(calm: bool) -> Self {
        Self {
            crew: Crew::default(),
            now: Instant::now(),
            next: 0,
            calm,
        }
    }

    fn act(&mut self, by: Option<&str>, deed: Deed, at: Option<Area>, words: &str) -> u64 {
        self.began(by, true, deed, at, words)
    }

    fn began(
        &mut self,
        by: Option<&str>,
        proven: bool,
        deed: Deed,
        area: Option<Area>,
        words: &str,
    ) -> u64 {
        self.next += 1;
        self.hear(News::Began(Arc::new(Act {
            id: self.next,
            screen: "phone".to_owned(),
            by: agent(by),
            proven,
            deed,
            area,
            words: words.to_owned(),
            done: format!("Did {words}"),
        })));
        self.next
    }

    fn hear(&mut self, news: News) {
        self.crew.hear(news, self.now, self.calm);
    }

    fn after(&mut self, pause: Duration) -> Vec<Shown> {
        self.now += pause;
        self.crew.look(self.now, self.calm).0
    }

    fn next(&mut self) -> Next {
        self.crew.look(self.now, self.calm).1
    }

    fn until_rest(&mut self) -> usize {
        let mut frames = 0;
        while self.next() == Next::Frame {
            self.after(MS * 16);
            frames += 1;
            assert!(frames < 200, "it never comes to rest");
        }
        frames
    }
}

fn presses(shown: &Shown) -> usize {
    let press = |(mark, _): &&(Mark, f32)| matches!(mark, Mark::Press { .. });
    shown.marks.iter().filter(press).count()
}

fn near(one: Place, other: Place) -> bool {
    (one.x - other.x).abs() < 1e-3 && (one.y - other.y).abs() < 1e-3
}

#[test]
fn a_tap_travels_lights_the_element_and_presses_it() {
    let mut play = Play::new(false);
    let button = area(0.5, 0.3);
    let act = play.act(None, Deed::Tap, Some(button), "Tap Sign in");
    let first = play.after(MS * 16).remove(0);
    assert!(!near(first.tip, button.center()));
    assert_eq!(first.said, Some(("Tap Sign in".to_owned(), Tone::Plain)));
    assert!(matches!(first.marks[..], [(Mark::Frame { .. }, _)]));

    let there = play.after(time::FAR).remove(0);
    assert!(near(there.tip, button.center()));
    assert_eq!(presses(&there), 1);
    play.hear(News::Landed { act });
    let landed = play.after(Duration::ZERO).remove(0);
    assert_eq!(
        landed.said.map(|(words, _)| words).as_deref(),
        Some("Did Tap Sign in")
    );
    let frames = |(mark, _): &(Mark, f32)| matches!(mark, Mark::Frame { .. });
    assert!(
        !landed.marks.iter().any(frames),
        "nothing is framed any more"
    );
    let rested = play.after(Duration::from_secs(2)).remove(0);
    assert!(rested.said.is_none() && rested.marks.is_empty());
    assert!(near(rested.tip, button.center()), "it rests where it was");
    assert!(
        play.after(time::LEAVES).is_empty(),
        "and leaves after a while"
    );
}

#[test]
fn an_element_that_is_no_longer_there_is_not_framed() {
    let mut play = Play::new(false);
    let act = play.act(None, Deed::Tap, Some(area(0.5, 0.3)), "Tap");
    assert_eq!(play.after(time::FAR).remove(0).marks.len(), 2);
    play.crew.unframe(act);
    let shown = play.after(MS).remove(0);
    assert!(matches!(shown.marks[..], [(Mark::Press { .. }, _)]));
    assert!(shown.said.is_some(), "the words stay with the cursor");
}

#[test]
fn the_way_ends_shortly_after_a_quick_answer() {
    let mut play = Play::new(false);
    let button = area(0.5, 0.1);
    let act = play.act(None, Deed::Tap, Some(button), "Tap");
    play.after(MS * 10);
    play.hear(News::Landed { act });
    let there = play.after(time::HURRY).remove(0);
    assert!(near(there.tip, button.center()));
    assert_eq!(presses(&there), 1, "the press is still seen");
}

#[test]
fn five_acts_in_a_second_leave_five_presses_and_no_line_of_waiting() {
    let mut play = Play::new(false);
    let mut seen = std::collections::HashSet::new();
    for at in 0..5_u8 {
        let y = 0.1 + f32::from(at) * 0.18;
        let act = play.act(None, Deed::Tap, Some(area(0.5, y)), "Tap");
        play.after(MS * 8);
        play.hear(News::Landed { act });
        for _ in 0..12 {
            for shown in play.after(MS * 16) {
                for (mark, _) in shown.marks {
                    if let Mark::Press { at } = mark {
                        seen.insert((at.y * 100.).round() as i32);
                    }
                }
            }
        }
    }
    assert_eq!(seen.len(), 5, "{seen:?}");
    let last = play.after(MS).remove(0);
    assert!(near(last.tip, area(0.5, 0.82).center()));
}

#[test]
fn nothing_is_asked_for_while_nothing_moves() {
    let mut play = Play::new(false);
    assert_eq!(play.next(), Next::Never);
    let act = play.act(None, Deed::Tap, Some(area(0.5, 0.5)), "Tap");
    play.after(MS);
    let frames = play.until_rest();
    assert!(frames > 8);
    assert_eq!(
        play.next(),
        Next::Never,
        "a long call is waited for in peace"
    );
    play.hear(News::Landed { act });
    let mut asked = 0;
    let mut waits = 0;
    loop {
        match play.next() {
            Next::Never => break,
            Next::Frame => {
                asked += 1;
                play.after(MS * 16);
            }
            Next::At(at) => {
                waits += 1;
                play.now = at.max(play.now + MS);
            }
        }
        assert!(asked < 60, "{asked} frames after the end");
    }
    assert!((2..8).contains(&waits), "{waits}");
}

#[test]
fn a_failed_act_says_why_and_turns_its_frame_red() {
    let mut play = Play::new(false);
    let act = play.act(None, Deed::Tap, Some(area(0.5, 0.5)), "Tap Sign in");
    play.after(MS * 300);
    let why = "there is no element e99 in the last snapshot, take a new one".to_owned();
    play.hear(News::Failed { act, why });
    let shown = play.after(MS).remove(0);
    let (words, tone) = shown.said.unwrap();
    assert_eq!(tone, Tone::Bad);
    assert!(words.starts_with("There is no element") && words.chars().count() <= 35);
    assert!(
        shown
            .marks
            .iter()
            .any(|(mark, _)| matches!(mark, Mark::Frame { failed: true, .. }))
    );
}

#[test]
fn typing_appears_letter_by_letter_at_the_field() {
    let mut play = Play::new(false);
    let field = area(0.5, 0.5);
    play.act(None, Deed::Type, Some(field), "Type anya@harbor.example");
    let words = |shown: Vec<Shown>| shown[0].said.clone().unwrap().0;
    assert_eq!(words(play.after(MS)), "Type ");
    play.after(time::FAR);
    let half = words(play.after(MS * 60));
    assert!(half.len() > 5 && half.len() < 24, "{half}");
    assert_eq!(words(play.after(MS * 600)), "Type anya@harbor.example");
}

#[test]
fn a_swipe_draws_its_way_from_start_to_end() {
    let mut play = Play::new(false);
    let (from, to) = (Place::new(0.5, 0.8), Place::new(0.5, 0.3));
    let ends = Some((from, to));
    let act = play.act(None, Deed::Swipe { ends }, None, "Swipe up");
    let mut longest = 0.;
    for _ in 0..50 {
        for shown in play.after(MS * 16) {
            for (mark, _) in shown.marks {
                if let Mark::Trail { from, to } = mark {
                    assert!(from.y - to.y >= longest - 1e-3, "it only grows");
                    longest = from.y - to.y;
                }
            }
        }
    }
    assert!((longest - 0.5).abs() < 1e-3);
    play.hear(News::Landed { act });
    assert!(play.after(Duration::from_secs(2))[0].marks.is_empty());
}

#[test]
fn the_way_of_a_swipe_stays_where_it_was_when_the_next_act_begins() {
    let mut play = Play::new(false);
    let (from, to) = (Place::new(0.5, 0.8), Place::new(0.5, 0.3));
    let ends = Some((from, to));
    let act = play.act(None, Deed::Swipe { ends }, None, "Swipe up");
    play.after(Duration::from_secs(1));
    play.hear(News::Landed { act });
    play.act(None, Deed::Tap, Some(area(0.2, 0.9)), "Tap");
    let trails = |shown: Shown| -> Vec<Mark> {
        let trail = |mark: &Mark| matches!(mark, Mark::Trail { .. });
        shown
            .marks
            .into_iter()
            .map(|(mark, _)| mark)
            .filter(trail)
            .collect()
    };
    let shown = play.after(MS * 64).remove(0);
    assert_eq!(trails(shown), [Mark::Trail { from, to }]);

    play.act(None, Deed::Swipe { ends }, None, "Swipe up");
    play.after(time::NEAR + time::SLIDE / 2);
    play.act(None, Deed::Tap, Some(area(0.2, 0.9)), "Tap");
    let left = trails(play.after(MS * 16).remove(0));
    let [Mark::Trail { to: end, .. }] = left[..] else {
        panic!("{left:?}");
    };
    assert!(end.y > to.y + 0.05 && end.y < from.y - 0.05, "{end:?}");
}

#[test]
fn a_proof_that_comes_a_moment_later_moves_no_wrong_cursor() {
    let mut play = Play::new(false);
    let act = play.began(None, false, Deed::Tap, Some(area(0.5, 0.5)), "Tap");
    assert!(play.after(MS * 20).is_empty(), "it waits for the proof");
    play.hear(News::Landed { act });
    let by = agent(Some("a1"));
    play.hear(News::By { act, by });
    let shown = play.after(MS * 16);
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].by.agent.as_deref(), Some("a1"));

    play.began(None, false, Deed::Look, None, "Read the screen");
    let shown = play.after(time::PROOF + MS);
    assert_eq!(shown.len(), 2, "without a proof it is the session's agent");
}

#[test]
fn a_very_late_proof_hands_the_cursor_over() {
    let mut play = Play::new(false);
    let act = play.began(None, false, Deed::Tap, Some(area(0.5, 0.5)), "Tap");
    let main = play.after(time::PROOF + MS * 100);
    assert_eq!(main[0].by, Caller::default());
    let by = agent(Some("a1"));
    play.hear(News::By { act, by });
    let shown = play.after(MS);
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].by.agent.as_deref(), Some("a1"));
    assert_ne!(shown[0].sign, main[0].sign);
}

#[test]
fn two_agents_have_a_cursor_each() {
    let mut play = Play::new(false);
    play.act(Some("a1"), Deed::Tap, Some(area(0.5, 0.2)), "Tap Search");
    play.act(Some("b2"), Deed::Tap, Some(area(0.5, 0.7)), "Tap Euro");
    let shown = play.after(time::FAR + MS);
    assert_eq!(shown.len(), 2);
    assert!(near(shown[0].tip, area(0.5, 0.2).center()));
    assert!(near(shown[1].tip, area(0.5, 0.7).center()));
    assert_ne!(shown[0].sign, shown[1].sign);
}

#[test]
fn under_reduced_motion_the_cursor_is_simply_there() {
    let mut play = Play::new(true);
    let button = area(0.5, 0.3);
    let act = play.act(None, Deed::Type, Some(button), "Type anya");
    let shown = play.after(Duration::ZERO).remove(0);
    assert!(near(shown.tip, button.center()));
    assert_eq!(shown.said.unwrap().0, "Type anya");
    play.hear(News::Landed { act });
    let mut looks = 0;
    loop {
        match play.next() {
            Next::Frame => panic!("a frame was asked for"),
            Next::At(at) => play.now = at.max(play.now + MS),
            Next::Never => break,
        }
        looks += 1;
        assert!(looks < 10);
    }
    assert!(play.after(Duration::ZERO).is_empty());
}

#[test]
fn at_five_acts_a_second_it_is_there_when_it_presses_and_says_whole_words() {
    let mut play = Play::new(false);
    let place = |step: usize| area([0.3, 0.7, 0.5][step % 3], 0.2 + 0.08 * step as f32);
    for step in 0..8 {
        let act = play.act(None, Deed::Type, Some(place(step)), "Type Almaty");
        let shown = play.after(MS * 5).remove(0);
        if step > 1 {
            let (tip, wanted) = (shown.tip, place(step).center());
            assert!(
                near(tip, wanted),
                "step {step}: {tip:?} is not at {wanted:?}"
            );
            assert_eq!(shown.said, Some(("Type Almaty".to_owned(), Tone::Plain)));
        }
        play.after(MS * 35);
        play.hear(News::Landed { act });
        let (screen, by) = ("phone".to_owned(), agent(None));
        let area = place(step + 1);
        play.hear(News::Heads { screen, by, area });
        let shown = play.after(MS * 20);
        assert_eq!(shown.len(), 1);
        for _ in 0..14 {
            play.after(MS * 10);
        }
    }
    play.until_rest();
    let still = play.after(Duration::from_secs(2)).remove(0);
    assert!(
        still.marks.is_empty(),
        "the trail is gone: {:?}",
        still.marks
    );
}
