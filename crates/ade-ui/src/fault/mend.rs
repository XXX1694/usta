use std::path::PathBuf;

use ade_core::ProjectId;
use gpui_kit::{App, Entity, Window};

use crate::cockpit::Cockpit;
use crate::projects;

const FOLDERS: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_FilesAndFolders";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pane {
    Folders,
}

impl Pane {
    pub(crate) fn address(self) -> &'static str {
        match self {
            Pane::Folders => FOLDERS,
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) enum Mend {
    FindFolder(ProjectId),
    RemoveProject(ProjectId),
    OpenFile(PathBuf),
    Reveal(PathBuf),
    OpenPane(Pane),
}

impl Mend {
    pub(crate) fn label(&self) -> &'static str {
        match self {
            Mend::FindFolder(_) => "Find the folder…",
            Mend::RemoveProject(_) => "Remove project…",
            Mend::OpenFile(_) => "Open the file",
            Mend::Reveal(_) => "Show in Finder",
            Mend::OpenPane(_) => "Open System Settings",
        }
    }

    pub(crate) fn run(&self, cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) {
        match self {
            Mend::FindFolder(project) => projects::find_again(cockpit, *project, window, cx),
            Mend::RemoveProject(project) => {
                projects::confirm_removal(cockpit, *project, window, cx);
            }
            Mend::OpenFile(file) => cx.open_with_system(file),
            Mend::Reveal(path) => cx.reveal_path(path),
            Mend::OpenPane(pane) => cx.open_url(pane.address()),
        }
    }
}
