use std::time::{Duration, Instant};

use ade_core::Surface;

pub(super) const OWN_PAUSE: Duration = Duration::from_secs(2);
pub(super) const PRESENT: Duration = Duration::from_secs(30);

#[derive(Clone, Debug, PartialEq, Eq)]
struct Seen {
    agent: Option<String>,
    surface: Surface,
    act: Option<u64>,
    at: Instant,
}

#[derive(Debug, Default)]
pub(super) struct Whereabouts {
    shown: Option<Surface>,
    chosen: Option<Surface>,
    wanted: Option<(Surface, Option<String>)>,
    seen: Vec<Seen>,
}

impl Whereabouts {
    pub(super) fn surface(&self) -> Option<Surface> {
        self.chosen.or(self.shown)
    }

    pub(super) fn choose(&mut self, surface: Surface) {
        self.chosen = Some(surface);
        self.wanted = None;
    }

    pub(super) fn a_turn_begins(&mut self) {
        if let Some(chosen) = self.chosen.take() {
            self.shown = Some(chosen);
        }
    }

    pub(super) fn opens(&mut self, surface: Surface, now: Instant) {
        self.look(now);
        let is_watched = |shown| self.seen.iter().any(|seen| seen.surface == shown);
        if !self.shown.is_some_and(is_watched) {
            self.shown = Some(surface);
        }
    }

    pub(super) fn acts(
        &mut self,
        agent: Option<String>,
        surface: Surface,
        act: Option<u64>,
        now: Instant,
    ) {
        let known = self
            .seen
            .iter_mut()
            .find(|seen| seen.agent == agent && seen.surface == surface);
        match known {
            Some(seen) => (seen.act, seen.at) = (act.or(seen.act), now),
            None => self.seen.push(Seen {
                agent: agent.clone(),
                surface,
                act,
                at: now,
            }),
        }
        if self.shown == Some(surface) {
            self.wanted = self.wanted.take().filter(|(_, by)| *by != agent);
        } else {
            self.wanted = Some((surface, agent));
        }
        self.look(now);
    }

    pub(super) fn belongs_to(&mut self, act: u64, agent: Option<String>) {
        let Some(at) = self.seen.iter().position(|seen| seen.act == Some(act)) else {
            return;
        };
        let seen = self.seen.remove(at);
        if let Some((surface, by)) = &mut self.wanted
            && *surface == seen.surface
            && *by == seen.agent
        {
            by.clone_from(&agent);
        }
        self.seen
            .retain(|known| known.agent != agent || known.surface != seen.surface);
        self.seen.push(Seen { agent, ..seen });
    }

    fn held_until(&self, by: Option<&String>) -> Option<Instant> {
        let shown = self.shown?;
        let there = self.seen.iter().filter(|seen| seen.surface == shown);
        there
            .map(|seen| {
                let pause = if seen.agent.as_ref() == by {
                    OWN_PAUSE
                } else {
                    PRESENT
                };
                seen.at + pause
            })
            .max()
    }

    pub(super) fn look(&mut self, now: Instant) {
        self.seen.retain(|seen| now < seen.at + PRESENT);
        let Some((surface, by)) = self.wanted.clone() else {
            return;
        };
        let is_there = self
            .seen
            .iter()
            .any(|seen| seen.surface == surface && seen.agent == by);
        let is_held = self
            .held_until(by.as_ref())
            .is_some_and(|until| now < until);
        if !is_there {
            self.wanted = None;
        } else if !is_held {
            self.shown = Some(surface);
            self.wanted = None;
        }
    }

    pub(super) fn next_change(&self) -> Option<Instant> {
        let leaves = self.seen.iter().map(|seen| seen.at + PRESENT).min();
        let wanted = self.wanted.as_ref();
        let moves = wanted.and_then(|(_, by)| self.held_until(by.as_ref()));
        leaves.into_iter().chain(moves).min()
    }

    pub(super) fn agents_on(&self, surface: Surface) -> Vec<Option<String>> {
        let has_moved_on = |here: &Seen| {
            let mut elsewhere = self.seen.iter().filter(|seen| seen.agent == here.agent);
            elsewhere.any(|seen| seen.at > here.at + OWN_PAUSE)
        };
        let there = self.seen.iter().filter(|seen| seen.surface == surface);
        let mut there: Vec<&Seen> = there.filter(|seen| !has_moved_on(seen)).collect();
        there.sort_by(|one, other| one.agent.cmp(&other.agent));
        there.into_iter().map(|seen| seen.agent.clone()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const IOS: Surface = Surface::IosSim;
    const ANDROID: Surface = Surface::Android;

    fn after(start: Instant, seconds: u64) -> Instant {
        start + Duration::from_secs(seconds)
    }

    fn qa() -> Option<String> {
        Some("qa".to_owned())
    }

    #[test]
    fn the_preview_goes_where_the_agent_goes() {
        let (mut place, start) = (Whereabouts::default(), Instant::now());
        assert_eq!(place.surface(), None);
        place.acts(None, IOS, None, start);
        assert_eq!(place.surface(), Some(IOS));
        place.acts(None, ANDROID, None, after(start, 5));
        assert_eq!(place.surface(), Some(ANDROID));
        assert_eq!(place.agents_on(ANDROID), [None]);
        assert!(place.agents_on(IOS).is_empty(), "one agent is in one place");
    }

    #[test]
    fn a_device_that_starts_is_shown_unless_someone_works_elsewhere() {
        let (mut place, start) = (Whereabouts::default(), Instant::now());
        place.opens(IOS, start);
        place.opens(ANDROID, after(start, 1));
        assert_eq!(place.surface(), Some(ANDROID));
        assert!(place.agents_on(ANDROID).is_empty());
        place.acts(None, IOS, None, after(start, 2));
        place.opens(ANDROID, after(start, 3));
        assert_eq!(place.surface(), Some(IOS));
    }

    #[test]
    fn calls_side_by_side_do_not_make_it_jump() {
        let (mut place, start) = (Whereabouts::default(), Instant::now());
        for second in 0..6 {
            let surface = if second % 2 == 0 { IOS } else { ANDROID };
            place.acts(None, surface, None, after(start, second));
            assert_eq!(place.surface(), Some(IOS), "{second} s");
        }
        let moves = place.next_change().unwrap();
        assert_eq!(moves, after(start, 4) + OWN_PAUSE);
        place.look(moves);
        assert_eq!(place.surface(), Some(ANDROID), "the last place is reached");
    }

    #[test]
    fn a_choice_of_the_person_stays_until_the_next_turn() {
        let (mut place, start) = (Whereabouts::default(), Instant::now());
        place.acts(None, IOS, None, start);
        place.choose(IOS);
        place.acts(None, ANDROID, None, after(start, 10));
        assert_eq!(place.surface(), Some(IOS));
        assert_eq!(place.agents_on(ANDROID), [None]);
        place.a_turn_begins();
        assert_eq!(place.surface(), Some(IOS), "a new turn alone moves nothing");
        place.acts(None, ANDROID, None, after(start, 40));
        assert_eq!(place.surface(), Some(ANDROID));
    }

    #[test]
    fn two_agents_at_once_leave_the_picture_and_are_both_seen() {
        let (mut place, start) = (Whereabouts::default(), Instant::now());
        for second in (0..60).step_by(6) {
            place.acts(None, IOS, None, after(start, second));
            place.acts(qa(), ANDROID, None, after(start, second + 3));
            assert_eq!(place.surface(), Some(IOS));
        }
        assert_eq!(place.agents_on(IOS), [None]);
        assert_eq!(place.agents_on(ANDROID), [qa()]);
        place.acts(qa(), ANDROID, None, after(start, 80));
        place.look(after(start, 85));
        assert_eq!(place.surface(), Some(ANDROID), "the first one has left");
    }

    #[test]
    fn who_acted_may_be_known_a_moment_later() {
        let (mut place, start) = (Whereabouts::default(), Instant::now());
        place.acts(None, IOS, Some(1), start);
        place.acts(None, ANDROID, Some(2), after(start, 1));
        place.belongs_to(2, qa());
        assert_eq!(place.agents_on(ANDROID), [qa()]);
        place.look(after(start, 4));
        assert_eq!(place.surface(), Some(IOS), "another agent is at work here");
    }

    #[test]
    fn an_agent_that_has_left_is_not_shown() {
        let (mut place, start) = (Whereabouts::default(), Instant::now());
        place.acts(None, IOS, None, start);
        assert_eq!(place.next_change(), Some(start + PRESENT));
        place.look(start + PRESENT);
        assert!(place.agents_on(IOS).is_empty());
        assert_eq!(place.next_change(), None, "nobody is woken for nothing");
        assert_eq!(place.surface(), Some(IOS));
    }
}
