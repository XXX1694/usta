use std::path::Path;

use ade_core::ProjectId;
use ade_project::{Concern, Ground, settings_file};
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
            "The project folder is not there",
            "It was moved, renamed or deleted. Show Usta where it is now.",
        ),
        Ground::DiskAway(disk) => Fault::new(
            "disk-away",
            IconName::Unplug,
            named("The disk", disk, "is not connected"),
            "The project is on it. Connect it, and Usta goes on by itself.",
        ),
        Ground::NotAllowed => Fault::new(
            "folder-not-allowed",
            IconName::ShieldAlert,
            "macOS does not let Usta into this folder",
            "Turn it on for Usta in Privacy & Security, Files and Folders.",
        )
        .mended_by(Mend::OpenPane(Pane::Folders)),
        Ground::Closed => Fault::new(
            "folder-closed",
            IconName::FolderLock,
            "This folder does not let you in",
            "In Finder choose Get Info and allow yourself Read & Write.",
        )
        .mended_by(in_finder()),
        Ground::Silent(said) => Fault::new(
            "folder-silent",
            IconName::HardDrive,
            "This folder does not answer",
            "The disk or the network behind it may have a problem. Usta looks again by itself.",
        )
        .mended_by(in_finder())
        .said(said.clone()),
        Ground::ReadOnly => Fault::new(
            "folder-read-only",
            IconName::FolderLock,
            "Usta cannot write in this folder",
            "Without it the chat stays empty. In Finder choose Get Info, Read & Write.",
        )
        .mended_by(in_finder()),
        Ground::ReadOnlyDisk => Fault::new(
            "disk-read-only",
            IconName::HardDrive,
            "The disk with this project is read-only",
            "Copy the folder to this Mac, then show Usta the copy.",
        ),
        Ground::LinkedAway => Fault::new(
            "settings-linked-away",
            IconName::Link,
            "The .claude folder is a link to another place",
            "Usta writes only inside the project. Put a folder there instead of the link.",
        )
        .mended_by(in_finder()),
        Ground::BrokenSettings { line, said } => {
            let file = settings_file(root);
            Fault::new(
                "settings-broken",
                IconName::FileExclamationPoint,
                "This project's Claude settings have a mistake",
                format!("Line {line} of .claude/settings.local.json. Correct it, Usta notices."),
            )
            .mended_by(Mend::OpenFile(file.clone()))
            .or_by(Mend::Reveal(file))
            .said(said.clone())
        }
        Ground::InTheCloud => Fault::new(
            "folder-in-icloud",
            IconName::CloudDownload,
            "Some files of this project are only in iCloud",
            "Agents wait while they download. In Finder choose Keep Downloaded.",
        )
        .mended_by(in_finder())
        .quiet(),
    }
}

pub(crate) fn about_usta_file(file: &Path, said: &str) -> Fault {
    Fault::new(
        "project-config",
        IconName::FileExclamationPoint,
        "Usta's file in this project has a mistake",
        "Run and Checks wait until .ade/config.toml is correct. Details say where.",
    )
    .mended_by(Mend::OpenFile(file.to_owned()))
    .said(said)
    .shows_the_work()
}

fn named(before: &str, name: &str, after: &str) -> String {
    const ROOM: usize = 20;
    if name.chars().count() <= ROOM {
        return format!("{before} {name} {after}");
    }
    let kept: String = name.chars().take(ROOM - 1).collect();
    format!("{before} {}… {after}", kept.trim_end())
}

pub(crate) fn about_concern(concern: &Concern, outer: &str) -> Fault {
    match concern {
        Concern::WholeMac => Fault::new(
            "folder-whole-mac",
            IconName::HardDrive,
            "This is the whole Mac, not a project",
            "Agents read and change what is in a project. Choose the folder of one.",
        ),
        Concern::Home => Fault::new(
            "folder-home",
            IconName::House,
            "This is your home folder",
            "Agents would read and change everything in it. Choose the folder of one project.",
        ),
        Concern::Shelf => Fault::new(
            "folder-shelf",
            IconName::Folders,
            "This folder holds more than one project",
            "Agents would read and change everything in it. Choose the folder of one project.",
        ),
        Concern::Inside(_) => Fault::new(
            "folder-inside",
            IconName::FolderTree,
            named("This folder is a part of", outer, "").trim_end(),
            "Agents there see it already. As a project of its own it keeps its own sessions.",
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
