use std::time::{Duration, Instant};

use super::Grip;
use super::hand::{Act, Phase, Roll, Touch, Wheel};
use super::place::Place;

const NOTCH_REST: Duration = Duration::from_millis(90);
const HELD_REST: Duration = Duration::from_secs(3);
const EDGE: f32 = 0.06;
const PAST_THE_SLOP: f32 = 0.014;
const SLOP_REST: Duration = Duration::from_millis(40);
const TICK: Duration = Duration::from_millis(16);
const EASE: f32 = 0.6;
const LAST_STEP: f32 = 0.004;
const TREMBLE: f32 = 0.0008;
const STILL_FOR: u8 = 4;

struct Drag {
    at: Place,
    owed: Option<(f32, f32)>,
    glides: bool,
    stood: u8,
    rest: Duration,
    quiet_at: Instant,
}

#[derive(Default)]
pub(super) struct Fingers {
    down: Option<Touch>,
    drag: Option<Drag>,
}

impl Fingers {
    pub(super) fn quiet_at(&self) -> Option<Instant> {
        self.drag.as_ref().map(|drag| drag.quiet_at)
    }

    pub(super) fn sorted(&mut self, act: Act, grip: &Grip) -> Vec<Act> {
        match act {
            Act::Touch(touch) => self.touched(touch, grip.fingers),
            Act::Wheel(wheel) if !grip.wheels => self.dragged(wheel),
            Act::Hover(_) if !grip.hovers || self.down.is_some() => Vec::new(),
            other => {
                let mut acts = self.rested();
                acts.push(other);
                acts
            }
        }
    }

    pub(super) fn quiet(&mut self) -> Vec<Act> {
        let Some(drag) = &mut self.drag else {
            return Vec::new();
        };
        let (step, rest) = if drag.owed.is_some() {
            let step = drag.step();
            let rest = if drag.owed.is_some() { TICK } else { drag.rest };
            (step, rest)
        } else if drag.stood < STILL_FOR {
            (Some(drag.tremble()), TICK)
        } else {
            return self.rested();
        };
        drag.quiet_at = Instant::now() + rest;
        step.into_iter().collect()
    }

    pub(super) fn rested(&mut self) -> Vec<Act> {
        let Some(mut drag) = self.drag.take() else {
            return Vec::new();
        };
        let paid = drag.pay();
        let up = Act::Touch(Touch::one(Phase::Up, drag.at));
        paid.into_iter().chain([up]).collect()
    }

    pub(super) fn lifted(&mut self) -> Vec<Act> {
        let mut acts = self.rested();
        acts.extend(self.down.take().map(|down| {
            Act::Touch(Touch {
                phase: Phase::Cancel,
                ..down
            })
        }));
        acts
    }

    fn touched(&mut self, mut touch: Touch, most: u8) -> Vec<Act> {
        if most < 2 {
            touch.second = None;
        }
        match touch.phase {
            Phase::Down => {
                let mut acts = self.lifted();
                self.down = Some(touch);
                acts.push(Act::Touch(touch));
                acts
            }
            Phase::Move | Phase::Up => {
                let Some(down) = self.down.take() else {
                    return Vec::new();
                };
                touch.second = down.second.map(|kept| touch.second.unwrap_or(kept));
                if touch.phase == Phase::Move {
                    self.down = Some(touch);
                }
                vec![Act::Touch(touch)]
            }
            Phase::Cancel => self.lifted(),
        }
    }

    fn dragged(&mut self, wheel: Wheel) -> Vec<Act> {
        let rest = match wheel.roll {
            Roll::Notch => NOTCH_REST,
            Roll::Held => HELD_REST,
            Roll::LetGo => return self.rested(),
            Roll::Coasting => return Vec::new(),
        };
        if self.down.is_some() || wheel.by == (0.0, 0.0) {
            return Vec::new();
        }
        let mut acts = Vec::new();
        let left_the_screen = self
            .drag
            .as_ref()
            .is_some_and(|drag| !has_room(drag.goes_to().moved(wheel.by)));
        if left_the_screen {
            acts.extend(self.rested());
        }
        if let Some(drag) = &mut self.drag {
            let owed = drag.owed.unwrap_or_default();
            drag.owed = Some((owed.0 + wheel.by.0, owed.1 + wheel.by.1));
            drag.stood = 0;
            drag.rest = rest;
            drag.glides = wheel.roll == Roll::Notch;
            if drag.glides {
                acts.extend(drag.step());
                drag.quiet_at = Instant::now() + TICK;
            } else {
                acts.extend(drag.pay());
                drag.quiet_at = Instant::now() + rest;
            }
            return acts;
        }
        let start = start_of(wheel);
        let past = start.moved(past_the_slop(wheel.by));
        acts.push(Act::Touch(Touch::one(Phase::Down, start)));
        acts.push(Act::Touch(Touch::one(Phase::Move, past)));
        self.drag = Some(Drag {
            at: past,
            owed: Some(wheel.by),
            glides: wheel.roll == Roll::Notch,
            stood: 0,
            rest,
            quiet_at: Instant::now() + SLOP_REST,
        });
        acts
    }
}

impl Drag {
    fn goes_to(&self) -> Place {
        self.at.moved(self.owed.unwrap_or_default())
    }

    fn step(&mut self) -> Option<Act> {
        let (across, down) = self.owed?;
        if !self.glides || across.abs().max(down.abs()) <= LAST_STEP {
            return self.pay();
        }
        let part = 1.0 - EASE;
        self.at = self.at.moved((across * part, down * part)).inside();
        self.owed = Some((across * EASE, down * EASE));
        Some(Act::Touch(Touch::one(Phase::Move, self.at)))
    }

    fn tremble(&mut self) -> Act {
        self.stood += 1;
        let by = if self.stood.is_multiple_of(2) {
            -TREMBLE
        } else {
            TREMBLE
        };
        self.at = self.at.moved((0.0, by)).inside();
        Act::Touch(Touch::one(Phase::Move, self.at))
    }

    fn pay(&mut self) -> Option<Act> {
        self.owed?;
        self.at = self.goes_to().inside();
        self.owed = None;
        Some(Act::Touch(Touch::one(Phase::Move, self.at)))
    }
}

fn past_the_slop(by: (f32, f32)) -> (f32, f32) {
    let step = |by: f32| match by {
        by if by > 0.0 => PAST_THE_SLOP,
        by if by < 0.0 => -PAST_THE_SLOP,
        _ => 0.0,
    };
    if by.0.abs() > by.1.abs() {
        (step(by.0), 0.0)
    } else {
        (0.0, step(by.1))
    }
}

fn has_room(at: Place) -> bool {
    let free = EDGE..=1.0 - EDGE;
    free.contains(&at.x) && free.contains(&at.y)
}

fn start_of(wheel: Wheel) -> Place {
    let along = |at: f32, by: f32| {
        let at = at.clamp(EDGE, 1.0 - EDGE);
        if has_room(Place::new(0.5, at + by + PAST_THE_SLOP.copysign(by))) {
            at
        } else if by > 0.0 {
            2.0 * EDGE
        } else {
            1.0 - 2.0 * EDGE
        }
    };
    Place::new(along(wheel.at.x, wheel.by.0), along(wheel.at.y, wheel.by.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grip(fingers: u8, wheels: bool, hovers: bool) -> Grip {
        Grip {
            fingers,
            wheels,
            hovers,
            ..Grip::default()
        }
    }

    fn roll(by: f32, roll: Roll) -> Act {
        Act::Wheel(Wheel {
            at: Place::MIDDLE,
            by: (0.0, by),
            roll,
        })
    }

    fn phases(acts: &[Act]) -> Vec<Phase> {
        acts.iter()
            .filter_map(|act| match act {
                Act::Touch(touch) => Some(touch.phase),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn the_wheel_drags_a_finger_that_is_lifted_when_the_hand_leaves_the_trackpad() {
        let phone = grip(2, false, false);
        let mut fingers = Fingers::default();
        let first = fingers.sorted(roll(0.05, Roll::Held), &phone);
        assert_eq!(phases(&first), [Phase::Down, Phase::Move]);
        assert_eq!(
            phases(&fingers.sorted(roll(0.05, Roll::Held), &phone)),
            [Phase::Move]
        );
        assert!(fingers.quiet_at().is_some());
        assert_eq!(fingers.drag.as_ref().map(|drag| at_y(drag.at)), Some(614));
        assert_eq!(
            phases(&fingers.sorted(roll(0.0, Roll::LetGo), &phone)),
            [Phase::Up]
        );
        assert!(
            fingers
                .sorted(roll(0.05, Roll::Coasting), &phone)
                .is_empty(),
            "the device has its own inertia"
        );
        assert_eq!(fingers.quiet_at(), None);
    }

    fn at_y(at: Place) -> i32 {
        (at.y * 1000.0).round() as i32
    }

    fn ways(acts: &[Act]) -> Vec<(Phase, i32)> {
        acts.iter()
            .filter_map(|act| match act {
                Act::Touch(touch) => Some((touch.phase, at_y(touch.first))),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_lone_notch_first_passes_the_slop_and_then_goes_its_whole_way() {
        let phone = grip(2, false, false);
        let mut fingers = Fingers::default();
        let first = fingers.sorted(roll(-0.1, Roll::Notch), &phone);
        assert_eq!(ways(&first), [(Phase::Down, 500), (Phase::Move, 486)]);
        let glide: Vec<(Phase, i32)> = std::iter::repeat_with(|| ways(&fingers.quiet()))
            .take_while(|ways| !ways.is_empty())
            .flatten()
            .collect();
        let steps: Vec<i32> = glide.windows(2).map(|two| two[0].1 - two[1].1).collect();
        assert!(
            steps.is_sorted_by(|one, next| one >= next || *next <= 4),
            "{steps:?}"
        );
        assert_eq!(glide.last(), Some(&(Phase::Up, 386)));
        let still = glide.iter().filter(|(_, at)| (386..=387).contains(at));
        assert!(
            still.count() > usize::from(STILL_FOR),
            "it stands before the lift"
        );
        assert!(fingers.quiet().is_empty());

        fingers.sorted(roll(-0.1, Roll::Notch), &phone);
        assert_eq!(
            ways(&fingers.rested()),
            [(Phase::Move, 386), (Phase::Up, 386)],
            "a touch that comes in between loses nothing"
        );
        fingers.sorted(roll(-0.05, Roll::Notch), &phone);
        fingers.sorted(roll(-0.05, Roll::Notch), &phone);
        assert_eq!(ways(&fingers.rested()).last(), Some(&(Phase::Up, 386)));
        fingers.sorted(roll(-0.1, Roll::Held), &phone);
        let next = fingers.sorted(roll(-0.05, Roll::Held), &phone);
        assert_eq!(ways(&next), [(Phase::Move, 336)]);
    }

    #[test]
    fn a_drag_that_leaves_the_screen_starts_again_on_the_other_side() {
        let phone = grip(2, false, false);
        let mut fingers = Fingers::default();
        for _ in 0..4 {
            fingers.sorted(roll(0.1, Roll::Held), &phone);
        }
        let again = fingers.sorted(roll(0.1, Roll::Held), &phone);
        assert_eq!(phases(&again), [Phase::Up, Phase::Down, Phase::Move]);
        let Some(Act::Touch(down)) = again.get(1) else {
            panic!("no finger came down");
        };
        assert!(has_room(down.first));
    }

    #[test]
    fn a_page_gets_the_wheel_as_it_is() {
        let page = grip(1, true, true);
        let mut fingers = Fingers::default();
        let act = roll(0.05, Roll::Coasting);
        assert_eq!(fingers.sorted(act.clone(), &page), [act]);
    }

    #[test]
    fn fingers_are_always_lifted_once() {
        let phone = grip(2, false, false);
        let mut fingers = Fingers::default();
        let two = |phase| {
            Act::Touch(Touch::two(
                phase,
                Place::new(0.2, 0.2),
                Place::new(0.8, 0.8),
            ))
        };
        let one = |phase| Act::Touch(Touch::one(phase, Place::MIDDLE));
        assert!(fingers.sorted(one(Phase::Move), &phone).is_empty());
        assert!(fingers.sorted(one(Phase::Up), &phone).is_empty());
        fingers.sorted(two(Phase::Down), &phone);
        let up = fingers.sorted(one(Phase::Up), &phone);
        let Some(Act::Touch(up)) = up.first() else {
            panic!("the fingers stayed down");
        };
        assert_eq!(up.second, Some(Place::new(0.8, 0.8)));
        assert!(fingers.lifted().is_empty());

        fingers.sorted(one(Phase::Down), &phone);
        assert_eq!(
            phases(&fingers.sorted(one(Phase::Down), &phone)),
            [Phase::Cancel, Phase::Down]
        );
        assert_eq!(phases(&fingers.lifted()), [Phase::Cancel]);
    }

    #[test]
    fn a_device_of_one_finger_never_sees_the_second() {
        let mut fingers = Fingers::default();
        let two = Touch::two(Phase::Down, Place::MIDDLE, Place::new(0.8, 0.8));
        let sent = fingers.sorted(Act::Touch(two), &grip(1, false, false));
        assert_eq!(sent, [Act::Touch(Touch::one(Phase::Down, Place::MIDDLE))]);
    }
}
