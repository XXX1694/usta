use crate::scenario::{Act, Step};
use crate::state::StepState;

pub(crate) const RESTLESS: &str = "The screen never came to rest";
pub(crate) const CAME_OR_WENT: &str = "A hidden field came or went";
pub(crate) const SECRET: &str = "A value that is never written down may be on the screen";
pub(crate) const DID_NOT_PASS: &str = "The step did not pass";
const NOT_REACHED: &str = "The run did not get there";
const NO_PICTURE: &str = "The screen gave no picture";

fn is_a_look(step: &Step) -> bool {
    matches!(step.act, Act::Check { .. } | Act::Note(_))
}

pub(crate) fn ends_a_screen(steps: &[Step], number: usize) -> bool {
    let is_followed_by_an_act = steps.get(number + 1).is_none_or(|next| !is_a_look(next));
    let is_the_last = number + 1 == steps.len();
    is_the_last || (is_a_look(&steps[number]) && is_followed_by_an_act)
}

pub(crate) fn ahead(steps: &[Step], keeps_looks: bool) -> Vec<StepState> {
    let is_a_screen = |number: usize| keeps_looks && ends_a_screen(steps, number);
    let states = (0..steps.len()).map(|number| StepState {
        no_look: is_a_screen(number).then(|| NOT_REACHED.to_owned()),
        ..StepState::default()
    });
    states.collect()
}

pub(crate) fn told(why: &str) -> &'static str {
    let mut known = [RESTLESS, CAME_OR_WENT].into_iter();
    known.find(|known| *known == why).unwrap_or(NO_PICTURE)
}
