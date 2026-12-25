use std::cell::Cell;
use std::sync::OnceLock;

use gpui_kit::{Action, KeyBinding, Menu, MenuItem};

use crate::shortcuts::Command;

const HOST: &str = "USTA_HOST";
const ON: &str = "1";

thread_local! {
    static IS_RELEASED: Cell<bool> = const { Cell::new(!cfg!(debug_assertions)) };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Code,
    Links,
    Host,
}

struct Behind {
    actions: &'static [&'static str],
    marks: &'static [&'static str],
}

const NOTHING: Behind = Behind {
    actions: &[],
    marks: &[],
};

impl Part {
    pub const ALL: [Part; 3] = [Part::Code, Part::Links, Part::Host];

    pub fn is_open(self) -> bool {
        match self {
            Part::Code | Part::Links => !IS_RELEASED.get(),
            Part::Host => is_asked_for(),
        }
    }

    fn behind(self) -> Behind {
        match self {
            Part::Code | Part::Links | Part::Host => NOTHING,
        }
    }

    pub fn marks(self) -> &'static [&'static str] {
        self.behind().marks
    }
}

fn is_asked_for() -> bool {
    static ASKED: OnceLock<bool> = OnceLock::new();
    *ASKED.get_or_init(|| std::env::var_os(HOST).is_some_and(|value| value == ON))
}

pub fn as_in_a_release<R>(look: impl FnOnce() -> R) -> R {
    let before = IS_RELEASED.replace(true);
    let seen = look();
    IS_RELEASED.set(before);
    seen
}

pub fn hides(action: &dyn Action) -> bool {
    let shut = Part::ALL.into_iter().filter(|part| !part.is_open());
    is_behind(action, shut.map(|part| part.behind().actions))
}

fn is_behind<'a>(action: &dyn Action, mut shut: impl Iterator<Item = &'a [&'a str]>) -> bool {
    shut.any(|actions| actions.contains(&action.name()))
}

pub(crate) fn open_commands(commands: impl IntoIterator<Item = Command>) -> Vec<Command> {
    commands
        .into_iter()
        .filter(|command| !hides(&*(command.action)()))
        .collect()
}

pub(crate) fn open_bindings(bindings: impl IntoIterator<Item = KeyBinding>) -> Vec<KeyBinding> {
    bindings
        .into_iter()
        .filter(|binding| !hides(binding.action()))
        .collect()
}

pub(crate) fn open_menus(mut menus: Vec<Menu>) -> Vec<Menu> {
    for menu in &mut menus {
        menu.items.retain(|item| match item {
            MenuItem::Action { action, .. } => !hides(&**action),
            _ => true,
        });
    }
    menus
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shortcuts::{GoHome, OpenPalette};

    #[test]
    fn an_action_behind_a_shut_door_is_known_by_its_name() {
        let shut: [&[&str]; 2] = [&["usta::GoHome"], &[]];
        assert!(is_behind(&GoHome, shut.into_iter()));
        assert!(!is_behind(&OpenPalette, shut.into_iter()));
        assert!(!is_behind(&GoHome, std::iter::empty()));
    }

    #[test]
    fn a_release_opens_no_part_that_is_not_ready() {
        assert!(Part::Code.is_open() && Part::Links.is_open());
        as_in_a_release(|| {
            for part in Part::ALL {
                assert!(!part.is_open(), "{part:?}");
            }
        });
        assert!(Part::Code.is_open(), "and only while it looks");
    }
}
