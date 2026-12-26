use std::cell::Cell;
use std::sync::OnceLock;

use gpui_kit::{Action, KeyBinding, Menu, MenuItem};

use crate::shortcuts::{self, Command};
use crate::{gallery, ids};

const HOST: &str = "USTA_HOST";
const GUESTS: &str = "USTA_GUESTS";
const OFF: &str = "0";

thread_local! {
    static IS_RELEASED: Cell<bool> = const { Cell::new(!cfg!(debug_assertions)) };
    static IS_LENT: Cell<bool> = const { Cell::new(false) };
    static ALSO_SHUT: Cell<&'static [&'static str]> = const { Cell::new(&[]) };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Broke,
    Code,
    Links,
    Variants,
    Phone,
    Schedule,
    Triage,
    Fork,
    SideTalk,
    Collisions,
    Rules,
    Point,
    Before,
    Why,
    OwnBase,
    Acp,
    Line,
}

pub const FOR_EVERYBODY: Option<Part> = None;

pub struct Behind {
    pub actions: &'static [&'static str],
    pub marks: &'static [&'static str],
    pub samples: &'static [&'static str],
    pub scenes: &'static [&'static str],
}

const NOTHING: Behind = Behind {
    actions: &[],
    marks: &[],
    samples: &[],
    scenes: &[],
};

const PHONE: Behind = Behind {
    actions: &["usta::SendToPhone", "usta::DisconnectPhone"],
    marks: &[
        ids::SESSION_PHONE,
        ids::PHONE_CARD,
        ids::PHONE_NIGHT,
        ids::SETTINGS_PHONE_ASKS,
        ids::SETTINGS_QUEUE_PHONE,
    ],
    samples: &[gallery::PHONE],
    scenes: &[],
};

const OF_THE_LINKS: &[&str] = &[
    ids::SERVICES,
    ids::SERVICES_ALL,
    ids::CONNECTIONS_HEAD,
    ids::ADD_A_LOG,
    ids::TASK_LINK,
];
const OF_WHEN_IT_BROKE: &[&str] = &[ids::BROKE];
const SCENES_OF_WHEN_IT_BROKE: &[&str] = &["broke", "broke-seeks", "broke-found", "broke-unsteady"];
const OF_THE_SCHEDULE: &[&str] = &[ids::NEW_TASK_DAYS];
const OF_WHY: &[&str] = &[ids::WHY, ids::WHY_SWITCH];
const OF_THE_BASES: &[&str] = &[ids::BASES_SWITCH];
const OF_THE_PRS: &[&str] = &[
    "pr-failed",
    "pr-green",
    "pr-talk",
    "pr-merged",
    "pr-form",
    "road",
];

const OF_THE_GUESTS: &[&str] = &[ids::NEW_SESSION_AGENTS, ids::NEW_SESSION_OWN];

impl Part {
    pub const ALL: [Part; 17] = [
        Part::Broke,
        Part::Code,
        Part::Links,
        Part::Variants,
        Part::Phone,
        Part::Schedule,
        Part::Triage,
        Part::Fork,
        Part::SideTalk,
        Part::Collisions,
        Part::Rules,
        Part::Point,
        Part::Before,
        Part::Why,
        Part::OwnBase,
        Part::Acp,
        Part::Line,
    ];

    pub fn is_open(self) -> bool {
        match self {
            Part::Line | Part::OwnBase | Part::Phone | Part::Schedule | Part::Variants => {
                !IS_RELEASED.get()
            }
            Part::Before
            | Part::Broke
            | Part::Code
            | Part::Collisions
            | Part::Fork
            | Part::Links
            | Part::Point
            | Part::Rules
            | Part::SideTalk
            | Part::Triage
            | Part::Why => true,
            Part::Acp => {
                let is_lent = cfg!(test) || IS_LENT.get() || guests_are_asked_for();
                is_lent && !IS_RELEASED.get() && agents_outlive_the_window()
            }
        }
    }

    pub fn behind(self) -> Behind {
        match self {
            Part::Broke => Behind {
                marks: OF_WHEN_IT_BROKE,
                scenes: SCENES_OF_WHEN_IT_BROKE,
                ..NOTHING
            },
            Part::Why => Behind {
                marks: OF_WHY,
                scenes: &["why"],
                ..NOTHING
            },
            Part::Code => Behind {
                actions: &shortcuts::BEHIND_CODE,
                marks: &[
                    ids::CODE_PAGE,
                    ids::CODE_TABS,
                    ids::CODE_LEFT,
                    ids::CODE_RIGHT,
                    ids::CODE_TO_CHAT,
                    ids::FILES,
                    ids::FLOOR_FILES,
                    ids::FILES_ADD,
                ],
                ..NOTHING
            },
            Part::Links => Behind {
                marks: OF_THE_LINKS,
                scenes: OF_THE_PRS,
                ..NOTHING
            },
            Part::Triage => Behind {
                marks: &[ids::TRIAGE],
                ..NOTHING
            },
            Part::Fork => Behind {
                actions: &["usta::ContinueApart"],
                ..NOTHING
            },
            Part::SideTalk => Behind {
                actions: &["usta::AskOnTheSide"],
                marks: &[ids::SIDE_SHEET],
                ..NOTHING
            },
            Part::Collisions => Behind {
                scenes: &["collide"],
                ..NOTHING
            },
            Part::Rules => Behind {
                scenes: &["rule"],
                ..NOTHING
            },
            Part::Schedule => Behind {
                marks: OF_THE_SCHEDULE,
                ..NOTHING
            },
            Part::Acp => Behind {
                marks: OF_THE_GUESTS,
                scenes: &["guest", "guest-poor", "guest-asks", "guest-stopped"],
                ..NOTHING
            },
            Part::Variants => Behind {
                actions: &["usta::CompareVariants"],
                scenes: &["variants", "variants-home", "variants-chosen"],
                ..NOTHING
            },
            Part::Phone => PHONE,
            Part::Point => Behind {
                actions: &["usta::PointAtElement"],
                marks: &[ids::PREVIEW_POINT],
                ..NOTHING
            },
            Part::Before => Behind {
                scenes: &["looks"],
                ..NOTHING
            },
            Part::OwnBase => Behind {
                marks: OF_THE_BASES,
                ..NOTHING
            },
            Part::Line => Behind {
                actions: &["usta::PreviousRequest", "usta::NextRequest"],
                marks: &[
                    ids::LINE,
                    ids::LINE_KEYS,
                    ids::LINE_TOLD,
                    ids::EDITS_OF_A_REQUEST,
                ],
                ..NOTHING
            },
        }
    }
}

pub(crate) fn agents_outlive_the_window() -> bool {
    static SHUT: OnceLock<bool> = OnceLock::new();
    !*SHUT.get_or_init(|| std::env::var_os(HOST).is_some_and(|value| value == OFF))
}

fn guests_are_asked_for() -> bool {
    static ASKED: OnceLock<bool> = OnceLock::new();
    *ASKED.get_or_init(|| std::env::var_os(GUESTS).is_some())
}

pub fn lends_the_guests() {
    IS_LENT.set(true);
}

pub fn as_in_a_release<R>(look: impl FnOnce() -> R) -> R {
    as_in_a_release_without(&[], look)
}

pub fn as_in_a_release_without<R>(actions: &'static [&'static str], look: impl FnOnce() -> R) -> R {
    let before = (IS_RELEASED.replace(true), ALSO_SHUT.replace(actions));
    let seen = look();
    IS_RELEASED.set(before.0);
    ALSO_SHUT.set(before.1);
    seen
}

fn is_shut(names: impl Fn(&Behind) -> &'static [&'static str], name: &str) -> bool {
    let shut = Part::ALL.into_iter().filter(|part| !part.is_open());
    is_behind(name, shut.map(|part| names(&part.behind())))
}

fn is_behind<'a>(name: &str, mut shut: impl Iterator<Item = &'a [&'a str]>) -> bool {
    shut.any(|names| names.contains(&name))
}

pub fn hides(action: &dyn Action) -> bool {
    let name = action.name();
    ALSO_SHUT.get().contains(&name) || is_shut(|behind| behind.actions, name)
}

pub(crate) fn hides_sample(name: &str) -> bool {
    is_shut(|behind| behind.samples, name)
}

pub(crate) fn hides_scene(name: &str) -> bool {
    is_shut(|behind| behind.scenes, name)
}

pub(crate) fn open_commands(commands: impl IntoIterator<Item = Command>) -> Vec<Command> {
    commands
        .into_iter()
        .filter(|command| command.part.is_none_or(Part::is_open))
        .filter(|command| !hides(&*(command.action)()))
        .collect()
}

pub(crate) fn open_bindings(bindings: impl IntoIterator<Item = KeyBinding>) -> Vec<KeyBinding> {
    bindings
        .into_iter()
        .filter(|binding| !hides(binding.action()))
        .collect()
}

pub(crate) fn open_menus(menus: Vec<Menu>) -> Vec<Menu> {
    menus.into_iter().map(open_menu).collect()
}

fn open_menu(mut menu: Menu) -> Menu {
    let mut items = Vec::new();
    for item in menu.items {
        match item {
            MenuItem::Action { ref action, .. } if hides(&**action) => {}
            MenuItem::Submenu(inner) => {
                let inner = open_menu(inner);
                if !inner.items.is_empty() {
                    items.push(MenuItem::Submenu(inner));
                }
            }
            MenuItem::Separator if matches!(items.last(), None | Some(MenuItem::Separator)) => {}
            shown => items.push(shown),
        }
    }
    if matches!(items.last(), Some(MenuItem::Separator)) {
        items.pop();
    }
    menu.items = items;
    menu
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shortcuts::{GoHome, OpenPalette};

    #[test]
    fn what_is_behind_a_shut_door_is_known_by_its_name() {
        let shut: [&[&str]; 2] = [&["usta::GoHome"], &[]];
        assert!(is_behind(GoHome.name(), shut.into_iter()));
        assert!(!is_behind(OpenPalette.name(), shut.into_iter()));
        assert!(!is_behind(GoHome.name(), std::iter::empty()));
    }

    #[test]
    fn a_menu_without_its_closed_items_has_no_line_too_many() {
        let inner = Menu {
            name: "Empty".into(),
            items: Vec::new(),
            disabled: false,
        };
        let menu = Menu {
            name: "View".into(),
            items: vec![
                MenuItem::separator(),
                MenuItem::action("Home", GoHome),
                MenuItem::separator(),
                MenuItem::submenu(inner),
                MenuItem::separator(),
                MenuItem::action("Palette", OpenPalette),
                MenuItem::separator(),
            ],
            disabled: false,
        };
        let lines: Vec<bool> = open_menu(menu)
            .items
            .iter()
            .map(|item| matches!(item, MenuItem::Separator))
            .collect();
        assert_eq!(lines, [false, true, false]);
    }

    #[test]
    fn a_release_opens_no_part_that_is_not_ready() {
        assert!(Part::ALL.into_iter().all(Part::is_open));
        as_in_a_release(|| {
            let open: Vec<Part> = Part::ALL.into_iter().filter(|it| it.is_open()).collect();
            let shut = [
                Part::Acp,
                Part::Line,
                Part::OwnBase,
                Part::Phone,
                Part::Schedule,
                Part::Variants,
            ];
            assert_eq!(open.len() + shut.len(), Part::ALL.len(), "{open:?}");
            assert!(!shut.into_iter().any(Part::is_open));
        });
        assert!(Part::Schedule.is_open(), "and only while it looks");
    }
}
