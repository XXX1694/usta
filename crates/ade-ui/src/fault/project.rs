use std::path::Path;

use ade_core::ProjectId;
use ade_project::{Concern, Ground, settings_file};
use ade_words as say;
use gpui_kit::assets::IconName;

use super::{Fault, Mend, Pane};

pub(crate) fn about_ground(ground: &Ground, project: ProjectId, root: &Path) -> Fault {
    let fault = about_place(ground, root);
    match ground {
        Ground::Gone | Ground::DiskAway(_) | Ground::ReadOnlyDisk => fault
            .mended_by(Mend::FindFolder(project))
            .or_by(Mend::RemoveProject(project)),
        _ => fault,
    }
}

pub(crate) fn about_place(ground: &Ground, root: &Path) -> Fault {
    let in_finder = || Mend::Reveal(root.to_owned());
    match ground {
        Ground::Gone => Fault::new(
            "folder-gone",
            IconName::FolderX,
            say::fault::project_folder_is_not,
            say::fault::it_was_moved_renamed,
        ),
        Ground::DiskAway(disk) => Fault::new(
            "disk-away",
            IconName::Unplug,
            {
                let disk = short(disk);
                move || say::fault::disk_not_connected(&disk)
            },
            say::fault::project_is_on_it,
        ),
        Ground::NotAllowed => Fault::new(
            "folder-not-allowed",
            IconName::ShieldAlert,
            say::fault::macos_does_not_let,
            say::fault::turn_it_on_for,
        )
        .mended_by(Mend::OpenPane(Pane::Folders)),
        Ground::Closed => Fault::new(
            "folder-closed",
            IconName::FolderLock,
            say::fault::this_folder_does_not,
            say::fault::in_finder_choose_get,
        )
        .mended_by(in_finder()),
        Ground::Silent(said) => Fault::new(
            "folder-silent",
            IconName::HardDrive,
            say::fault::this_folder_does_not_answer,
            say::fault::disk_or_network_behind,
        )
        .mended_by(in_finder())
        .said(said.clone()),
        Ground::ReadOnly => Fault::new(
            "folder-read-only",
            IconName::FolderLock,
            say::fault::usta_cannot_write_in,
            say::fault::without_it_chat_stays,
        )
        .mended_by(in_finder()),
        Ground::ReadOnlyDisk => Fault::new(
            "disk-read-only",
            IconName::HardDrive,
            say::fault::disk_with_this_project,
            say::fault::copy_folder_to_this,
        ),
        Ground::LinkedAway => Fault::new(
            "settings-linked-away",
            IconName::Link,
            say::fault::claude_folder_is_link,
            say::fault::usta_writes_only_inside,
        )
        .mended_by(in_finder()),
        Ground::LinkedSettings => Fault::new(
            "settings-linked",
            IconName::Link,
            say::fault::claude_settings_are_a_link,
            say::fault::usta_writes_through_no_link,
        )
        .mended_by(Mend::Reveal(settings_file(root)))
        .quiet(),
        Ground::LockedSettings => Fault::new(
            "settings-locked",
            IconName::FileLock,
            say::fault::claude_settings_are_read_only,
            say::fault::usta_writes_through_no_link,
        )
        .mended_by(Mend::Reveal(settings_file(root)))
        .quiet(),
        Ground::BrokenSettings { line, said } => {
            let file = settings_file(root);
            Fault::new(
                "settings-broken",
                IconName::FileExclamationPoint,
                say::fault::this_projects_claude_settings,
                {
                    let line = *line;
                    move || say::fault::line_of_claude_settings(line)
                },
            )
            .mended_by(Mend::OpenFile(file.clone()))
            .or_by(Mend::Reveal(file))
            .said(said.clone())
        }
        Ground::InTheCloud => Fault::new(
            "folder-in-icloud",
            IconName::CloudDownload,
            say::fault::some_files_of_this,
            say::fault::agents_wait_while_they,
        )
        .mended_by(in_finder())
        .quiet(),
    }
}

pub(crate) fn about_scenarios() -> Fault {
    Fault::new(
        "scenarios-unread",
        IconName::FileExclamationPoint,
        say::fault::scenarios_not_read,
        say::fault::check_the_scenarios_folder,
    )
}

pub(crate) fn about_usta_file(file: &Path, said: &str) -> Fault {
    Fault::new(
        "project-config",
        IconName::FileExclamationPoint,
        say::fault::ustas_file_in_this,
        say::fault::run_and_checks_wait,
    )
    .mended_by(Mend::OpenFile(file.to_owned()))
    .said(said)
    .shows_the_work()
}

fn short(name: &str) -> String {
    const ROOM: usize = 20;
    if name.chars().count() <= ROOM {
        return name.to_owned();
    }
    let kept: String = name.chars().take(ROOM - 1).collect();
    format!("{}…", kept.trim_end())
}

pub(crate) fn about_concern(concern: &Concern, outer: &str) -> Fault {
    match concern {
        Concern::WholeMac => Fault::new(
            "folder-whole-mac",
            IconName::HardDrive,
            say::fault::this_is_whole_mac,
            say::fault::agents_read_and_change,
        ),
        Concern::Home => Fault::new(
            "folder-home",
            IconName::House,
            say::fault::this_is_your_home,
            say::fault::agents_would_read_and,
        ),
        Concern::Shelf => Fault::new(
            "folder-shelf",
            IconName::Folders,
            say::fault::this_folder_holds_more,
            say::fault::agents_would_read_and,
        ),
        Concern::Inside(_) => Fault::new(
            "folder-inside",
            IconName::FolderTree,
            {
                let outer = short(outer);
                move || say::fault::folder_is_a_part_of(&outer)
            },
            say::fault::agents_there_see_it,
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::super::rules;
    use super::*;

    fn every() -> Vec<Ground> {
        vec![
            Ground::Gone,
            Ground::DiskAway("Work".to_owned()),
            Ground::NotAllowed,
            Ground::Closed,
            Ground::ReadOnly,
            Ground::ReadOnlyDisk,
            Ground::LinkedAway,
            Ground::BrokenSettings {
                line: 1204,
                said: "expected value at line 1204 column 3".to_owned(),
            },
            Ground::InTheCloud,
            Ground::Silent("Input/output error (os error 5)".to_owned()),
            Ground::LinkedSettings,
            Ground::LockedSettings,
        ]
    }

    #[test]
    fn every_ground_has_its_own_plain_words_and_a_button() {
        let project = ProjectId::new();
        let mut faults: Vec<Fault> = every()
            .iter()
            .map(|ground| about_ground(ground, project, Path::new("/work/shop")))
            .collect();
        assert!(faults.iter().all(|fault| fault.answer().is_some()));
        faults.extend(
            [
                Concern::WholeMac,
                Concern::Home,
                Concern::Shelf,
                Concern::Inside("/work/shop".into()),
            ]
            .iter()
            .map(|concern| about_concern(concern, "Очень длинное имя проекта в работе")),
        );
        faults.push(about_usta_file(
            Path::new("/work/shop/.ade/config.toml"),
            "why",
        ));
        faults.push(about_scenarios());
        rules::hold_for(&faults);
    }

    #[test]
    fn the_reason_of_broken_settings_is_in_the_details() {
        let broken = &every()[7];
        let fault = about_place(broken, Path::new("/work/shop"));
        assert_eq!(fault.answer(), Some("Open the file"));
        assert!(fault.advice().starts_with("Line 1204 of"));
        assert!(fault.details().is_some_and(|raw| raw.contains("column 3")));
    }

    #[test]
    fn a_long_name_of_a_disk_is_cut() {
        let away = Ground::DiskAway("Резервная копия рабочего стола 2026".to_owned());
        let fault = about_place(&away, Path::new("/work/shop"));
        assert_eq!(
            fault.headline(),
            "The disk Резервная копия раб… is not connected"
        );
    }
}
