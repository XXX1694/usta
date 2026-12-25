use ade_core::StoreTrouble;
use gpui_kit::assets::IconName;

use super::{Fault, Mend, Pane, way_back};
use crate::format::disk;
use crate::place::Stray;
use crate::prefs::Problem;
use crate::storage::{Opening, Shut};

pub(crate) const MISLED: &str = "address-changed";
pub(crate) const UNGUARDED: &str = "unguarded";
pub(crate) const ONE_UNHEARD: &str = "one-unheard";
pub(crate) const STUMBLE: &str = "stumble";
pub(crate) const NEWEST: &str = "https://github.com/XXX1694/usta/releases/latest";

const ONLY_THE_NEWEST: &str =
    "This one cannot read it. Get the newest Usta, and everything is there again.";
const NO_ROOM: &str = "An update copies it first. Free some space, and Usta goes on by itself.";

pub(crate) fn about_history(shut: &Shut) -> Fault {
    let show = || Mend::Reveal(shut.file.clone());
    let again = || Mend::OpenHistory(Opening::Again);
    let anew = || Mend::OpenHistory(Opening::Anew);
    let fault = match shut.trouble {
        StoreTrouble::Damaged => Fault::new(
            "history-damaged",
            IconName::FileExclamationPoint,
            "Your session history is damaged",
            "Usta keeps the old file and starts a new one. Your code is not touched.",
        )
        .mended_by(anew())
        .or_by(show()),
        StoreTrouble::Newer => about_a_newer_history(shut),
        StoreTrouble::Full => Fault::new(
            "history-disk-full",
            IconName::HardDrive,
            "There is no room left on the disk",
            "Usta needs a little to open. Free some space, and it goes on by itself.",
        )
        .mended_by(Mend::OpenPane(Pane::Storage))
        .or_by(again()),
        StoreTrouble::Closed => Fault::new(
            "history-closed",
            IconName::FolderLock,
            "Usta may not write in its own folder",
            "In Finder choose Get Info, Read & Write. Usta goes on by itself.",
        )
        .mended_by(show())
        .or_by(again()),
        StoreTrouble::Busy => Fault::new(
            "history-busy",
            IconName::Hourglass,
            "Another program holds your session history",
            "Close what has the file open, and Usta goes on by itself.",
        )
        .mended_by(again())
        .or_by(show()),
        StoreTrouble::NoRoomForACopy => Fault::new(
            "history-no-room-for-a-copy",
            IconName::HardDrive,
            "There is no room to copy your session history",
            match shut.needs {
                Some(needs) => format!(
                    "An update copies it first and needs {} for that. Then Usta goes on by itself.",
                    disk(needs)
                ),
                None => NO_ROOM.to_owned(),
            },
        )
        .mended_by(Mend::OpenPane(Pane::Storage))
        .or_by(again()),
        StoreTrouble::NotCopied => Fault::new(
            "history-not-copied",
            IconName::HardDrive,
            "Usta could not copy your session history",
            "An update copies it first, so nothing was changed. Details say why.",
        )
        .mended_by(again())
        .or_by(show()),
        StoreTrouble::Unknown => Fault::new(
            "history-unknown",
            IconName::TriangleAlert,
            "Your session history does not open",
            "Usta does not know why, Details have the exact words. The file is kept.",
        )
        .mended_by(again())
        .or_by(anew()),
    };
    fault.said(shut.said.clone())
}

fn about_a_newer_history(shut: &Shut) -> Fault {
    let way = shut.way_back.as_deref();
    let advice = match (way, shut.needs) {
        (Some(_), Some(needs)) => way_back::no_room(needs),
        (Some(way), None) => way_back::advice(way),
        (None, _) => ONLY_THE_NEWEST.to_owned(),
    };
    Fault::new(
        "history-newer",
        IconName::CircleArrowUp,
        "A newer Usta wrote your session history",
        advice,
    )
    .mended_by(Mend::OpenPage(NEWEST.to_owned()))
    .or_by(match way {
        Some(way) => Mend::GoBack(way.clone()),
        None => Mend::OpenHistory(Opening::Anew),
    })
}

pub(crate) fn about_outage(trouble: StoreTrouble) -> Fault {
    match trouble {
        StoreTrouble::Full => Fault::new(
            "outage-disk-full",
            IconName::HardDrive,
            "There is no room left on the disk",
            "New messages are not saved. They will be, once some space is free.",
        )
        .mended_by(Mend::OpenPane(Pane::Storage)),
        StoreTrouble::Damaged => Fault::new(
            "outage-damaged",
            IconName::FileExclamationPoint,
            "Your session history was damaged",
            "New messages are not saved. A new one takes over what is open, the old file stays.",
        )
        .mended_by(Mend::OpenHistory(Opening::Anew)),
        _ => Fault::new(
            "outage",
            IconName::HardDrive,
            "Your session history is not being saved",
            "The agents go on. Usta keeps trying and says when it works again.",
        ),
    }
}

pub(crate) fn about_a_hurt_history() -> Fault {
    Fault::new(
        "history-hurt",
        IconName::FileExclamationPoint,
        "A part of your session history is damaged",
        "New messages are saved. A new one takes over what is open, the old file stays.",
    )
    .mended_by(Mend::OpenHistory(Opening::Anew))
    .quiet()
}

pub(crate) fn about_deafness(said: &str) -> Fault {
    Fault::new(
        "bridge",
        IconName::EarOff,
        "Usta does not hear the agents yet",
        "They work in their terminals, the chats stay empty. Usta keeps trying.",
    )
    .said(said)
}

pub(crate) fn about_a_stumble(said: &str) -> Fault {
    Fault::new(
        STUMBLE,
        IconName::EarOff,
        "Usta lost the agents for a moment",
        "It hears them again. If a chat misses a line, the terminal has it.",
    )
    .said(said)
    .quiet()
}

pub(crate) fn about_one_unheard(said: &str) -> Fault {
    Fault::new(
        ONE_UNHEARD,
        IconName::EarOff,
        "Usta does not hear one of the agents",
        "It works on in its terminal, its chat says where it stopped. Usta keeps trying.",
    )
    .said(said)
}

pub(crate) fn about_a_changed_address() -> Fault {
    Fault::new(
        MISLED,
        IconName::EarOff,
        "Something changed how agents reach Usta",
        "Cards may not come, and what Usta forbids may pass. Restart Usta to set it right.",
    )
    .quiet()
}

pub(crate) fn about_unguarded_time(when: &str) -> Fault {
    Fault::new(
        UNGUARDED,
        IconName::ShieldOff,
        "What Usta forbids could pass for a while",
        format!("No agent reached Usta {when}. Check what they did."),
    )
    .quiet()
}

pub(crate) fn about_a_stray(stray: &Stray) -> Fault {
    let (name, headline, advice) = match stray {
        Stray::OnItsImage(_) => (
            "on-disk-image",
            "Usta runs from its disk image",
            "Drag it to Applications and open it there. Without the image its tools are gone.",
        ),
        Stray::InACopy(_) => (
            "translocated",
            "macOS runs a temporary copy of Usta",
            "Drag Usta to Applications in Finder and open it there. Then it stays.",
        ),
    };
    Fault::new(name, IconName::Package, headline, advice)
        .mended_by(Mend::ShowTheApp(stray.app().to_owned()))
        .quiet()
}

pub(crate) fn about_settings(problem: &Problem) -> Fault {
    match problem {
        Problem::Mistake { file, line, said } => Fault::new(
            "settings-mistake",
            IconName::FileExclamationPoint,
            "Your Usta settings have a mistake",
            format!("Line {line} of settings.json. Usta uses its usual ones until it is correct."),
        )
        .mended_by(Mend::OpenFile(file.clone()))
        .or_by(Mend::ResetSettings)
        .said(said.clone()),
        Problem::Closed { file, said } => Fault::new(
            "settings-closed",
            IconName::FolderLock,
            "Usta may not read its settings",
            "It uses its usual ones. In Finder choose Get Info, Read & Write.",
        )
        .mended_by(Mend::Reveal(file.clone()))
        .said(said.clone()),
        Problem::NotSaved { file, said } => Fault::new(
            "settings-not-saved",
            IconName::HardDrive,
            "Your settings are not being saved",
            "They hold until Usta closes. Details say what stands in the way.",
        )
        .mended_by(Mend::Reveal(file.clone()))
        .said(said.clone()),
    }
    .quiet()
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::super::rules;
    use super::*;

    const EVERY: [StoreTrouble; 8] = [
        StoreTrouble::Damaged,
        StoreTrouble::Newer,
        StoreTrouble::Full,
        StoreTrouble::Closed,
        StoreTrouble::Busy,
        StoreTrouble::NoRoomForACopy,
        StoreTrouble::NotCopied,
        StoreTrouble::Unknown,
    ];

    fn shut(trouble: StoreTrouble) -> Shut {
        Shut {
            trouble,
            said: "opening usta.db: sqlite: file is not a database".to_owned(),
            file: PathBuf::from("/data/usta.db"),
            needs: Some(1_234 << 20),
            way_back: None,
        }
    }

    #[test]
    fn a_history_that_does_not_open_says_what_is_kept_and_how_to_go_on() {
        let faults: Vec<Fault> = EVERY
            .into_iter()
            .map(|trouble| about_history(&shut(trouble)))
            .collect();
        rules::hold_for(&faults);
        assert!(faults.iter().all(|fault| fault.answer().is_some()));
        assert!(faults.iter().all(|fault| fault.details().is_some()));
        let (file, said) = (PathBuf::from("/data/settings.json"), "why".to_owned());
        rules::hold_for(&[
            about_settings(&Problem::Mistake {
                file: file.clone(),
                line: 1204,
                said: said.clone(),
            }),
            about_settings(&Problem::Closed {
                file: file.clone(),
                said: said.clone(),
            }),
            about_settings(&Problem::NotSaved { file, said }),
            about_deafness("why"),
            about_a_stumble("why"),
            about_a_changed_address(),
            about_one_unheard("why"),
            about_unguarded_time("from 23:58 to 00:03 and 12 times before"),
            about_a_stray(&Stray::OnItsImage("/Volumes/Usta/Usta.app".into())),
            about_a_stray(&Stray::InACopy("/Users/dev/Downloads/Usta.app".into())),
            about_outage(StoreTrouble::Full),
            about_outage(StoreTrouble::Closed),
            about_outage(StoreTrouble::Damaged),
            about_a_hurt_history(),
        ]);
    }

    #[test]
    fn a_new_history_is_never_the_first_answer_to_a_trouble_that_may_pass() {
        for trouble in EVERY.into_iter().filter(|trouble| trouble.may_pass()) {
            let main = about_history(&shut(trouble)).main;
            assert_ne!(main, Some(Mend::OpenHistory(Opening::Anew)), "{trouble:?}");
        }
    }
}
