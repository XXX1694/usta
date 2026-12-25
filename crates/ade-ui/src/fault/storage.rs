use ade_words as say;

use super::Phrased;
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

pub(crate) fn about_history(shut: &Shut) -> Fault {
    let show = || Mend::Reveal(shut.file.clone());
    let again = || Mend::OpenHistory(Opening::Again);
    let anew = || Mend::OpenHistory(Opening::Anew);
    let with_a_new_host = || Mend::OpenHistory(Opening::WithANewHost);
    let fault = match shut.trouble {
        StoreTrouble::Damaged => Fault::new(
            "history-damaged",
            IconName::FileExclamationPoint,
            say::fault::your_session_history_is,
            say::fault::usta_keeps_old_file,
        )
        .mended_by(anew())
        .or_by(show()),
        StoreTrouble::Newer => about_a_newer_history(shut),
        StoreTrouble::Full => Fault::new(
            "history-disk-full",
            IconName::HardDrive,
            say::fault::there_is_no_room,
            say::fault::usta_needs_little_to,
        )
        .mended_by(Mend::OpenPane(Pane::Storage))
        .or_by(again()),
        StoreTrouble::Closed => Fault::new(
            "history-closed",
            IconName::FolderLock,
            say::fault::usta_may_not_write,
            say::fault::in_finder_choose_get_info,
        )
        .mended_by(show())
        .or_by(again()),
        StoreTrouble::Busy => Fault::new(
            "history-busy",
            IconName::Hourglass,
            say::fault::another_program_holds_your,
            say::fault::close_what_has_file,
        )
        .mended_by(again())
        .or_by(show()),
        StoreTrouble::NoRoomForACopy => Fault::new(
            "history-no-room-for-a-copy",
            IconName::HardDrive,
            say::fault::there_is_no_room_to,
            {
                let needs = shut.needs;
                move || match needs {
                    Some(needs) => say::fault::copy_needs(disk(needs)),
                    None => say::fault::update_copies_it_first().to_owned(),
                }
            },
        )
        .mended_by(Mend::OpenPane(Pane::Storage))
        .or_by(again()),
        StoreTrouble::NotCopied => Fault::new(
            "history-not-copied",
            IconName::HardDrive,
            say::fault::usta_could_not_copy,
            say::fault::update_copies_it_first_so,
        )
        .mended_by(again())
        .or_by(show()),
        StoreTrouble::HostIsSilent => Fault::new(
            "history-host-silent",
            IconName::Hourglass,
            say::fault::host_is_silent,
            say::fault::restart_stops_agents,
        )
        .mended_by(with_a_new_host())
        .or_by(again()),
        StoreTrouble::HostIsEarlier => Fault::new(
            "history-host-earlier",
            IconName::CircleArrowUp,
            say::fault::host_is_earlier,
            say::fault::history_opens_after_them,
        )
        .mended_by(again())
        .or_by(with_a_new_host()),
        StoreTrouble::HostIsForeign => Fault::new(
            "history-host-foreign",
            IconName::CircleArrowUp,
            say::fault::host_is_foreign,
            say::fault::restart_stops_agents,
        )
        .mended_by(with_a_new_host())
        .or_by(again()),
        StoreTrouble::Unknown => Fault::new(
            "history-unknown",
            IconName::TriangleAlert,
            say::fault::your_session_history_does,
            say::fault::usta_does_not_know,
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
        (None, _) => say::fault::this_one_cannot_read.phrase(),
    };
    Fault::new(
        "history-newer",
        IconName::CircleArrowUp,
        say::fault::newer_usta_wrote_your,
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
            say::fault::there_is_no_room,
            say::fault::new_messages_are_not,
        )
        .mended_by(Mend::OpenPane(Pane::Storage)),
        StoreTrouble::Damaged => Fault::new(
            "outage-damaged",
            IconName::FileExclamationPoint,
            say::fault::your_session_history_was,
            say::fault::new_messages_are_not_saved,
        )
        .mended_by(Mend::OpenHistory(Opening::Anew)),
        _ => Fault::new(
            "outage",
            IconName::HardDrive,
            say::fault::your_session_history_is_not,
            say::fault::agents_go_on_usta,
        ),
    }
}

pub(crate) fn about_a_hurt_history() -> Fault {
    Fault::new(
        "history-hurt",
        IconName::FileExclamationPoint,
        say::fault::part_of_your_session,
        say::fault::new_messages_are_saved,
    )
    .mended_by(Mend::OpenHistory(Opening::Anew))
    .quiet()
}

pub(crate) fn about_deafness(said: &str) -> Fault {
    Fault::new(
        "bridge",
        IconName::EarOff,
        say::fault::usta_does_not_hear,
        say::fault::they_work_in_their,
    )
    .said(said)
}

pub(crate) fn about_a_stumble(said: &str) -> Fault {
    Fault::new(
        STUMBLE,
        IconName::EarOff,
        say::fault::usta_lost_agents_for,
        say::fault::it_hears_them_again,
    )
    .said(said)
    .quiet()
}

pub(crate) fn about_one_unheard(said: &str) -> Fault {
    Fault::new(
        ONE_UNHEARD,
        IconName::EarOff,
        say::fault::usta_does_not_hear_one,
        say::fault::it_works_on_in,
    )
    .said(said)
}

pub(crate) fn about_a_changed_address() -> Fault {
    Fault::new(
        MISLED,
        IconName::EarOff,
        say::fault::something_changed_how_agents,
        say::fault::cards_may_not_come,
    )
    .quiet()
}

pub(crate) fn about_unguarded_time(when: impl Phrased) -> Fault {
    let when = when.phrase();
    Fault::new(
        UNGUARDED,
        IconName::ShieldOff,
        say::fault::what_usta_forbids_could,
        move || say::fault::nobody_reached_usta(when.say()),
    )
    .quiet()
}

type Said = fn() -> &'static str;

pub(crate) fn about_a_stray(stray: &Stray) -> Fault {
    let (name, headline, advice): (_, Said, Said) = match stray {
        Stray::OnItsImage(_) => (
            "on-disk-image",
            say::fault::usta_runs_from_its,
            say::fault::drag_it_to_applications,
        ),
        Stray::InACopy(_) => (
            "translocated",
            say::fault::macos_runs_temporary_copy,
            say::fault::drag_usta_to_applications,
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
            say::fault::your_usta_settings_have,
            {
                let line = *line;
                move || say::fault::line_of_settings(line)
            },
        )
        .mended_by(Mend::OpenFile(file.clone()))
        .or_by(Mend::ResetSettings)
        .said(said.clone()),
        Problem::Closed { file, said } => Fault::new(
            "settings-closed",
            IconName::FolderLock,
            say::fault::usta_may_not_read,
            say::fault::it_uses_its_usual,
        )
        .mended_by(Mend::Reveal(file.clone()))
        .said(said.clone()),
        Problem::NotSaved { file, said } => Fault::new(
            "settings-not-saved",
            IconName::HardDrive,
            say::fault::your_settings_are_not,
            say::fault::they_hold_until_usta,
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

    const EVERY: [StoreTrouble; 10] = [
        StoreTrouble::Damaged,
        StoreTrouble::Newer,
        StoreTrouble::Full,
        StoreTrouble::Closed,
        StoreTrouble::Busy,
        StoreTrouble::NoRoomForACopy,
        StoreTrouble::NotCopied,
        StoreTrouble::HostIsSilent,
        StoreTrouble::HostIsEarlier,
        StoreTrouble::HostIsForeign,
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
