use std::path::{Path, PathBuf};

use ade_core::{ProjectId, SessionId, WayBack};
use gpui_kit::component::WindowExt as _;
use gpui_kit::{App, Entity, Window};

use super::devices::page_label;
use super::errand::{self, Errand};
use super::way_back;
use crate::cockpit::{Cockpit, FETCH_LINE, GitAction, PUSH_LINE};
use crate::storage::Opening;
use crate::{prefs, projects, publish};

const APPLICATIONS: &str = "/Applications";
const FOLDERS: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_FilesAndFolders";
const NOTIFICATIONS: &str =
    "x-apple.systempreferences:com.apple.Notifications-Settings.extension?id=dev.usta.app";
const STORAGE: &str = "x-apple.systempreferences:com.apple.settings.Storage";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pane {
    Folders,
    Storage,
    Notifications,
}

impl Pane {
    pub(crate) fn address(self) -> &'static str {
        match self {
            Pane::Folders => FOLDERS,
            Pane::Storage => STORAGE,
            Pane::Notifications => NOTIFICATIONS,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Pane::Folders | Pane::Notifications => "Open System Settings",
            Pane::Storage => "Open Storage settings",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Mend {
    FindFolder(ProjectId),
    RemoveProject(ProjectId),
    OpenProjectAt(PathBuf),
    OpenFile(PathBuf),
    Reveal(PathBuf),
    OpenPane(Pane),
    OpenPage(String),
    Again(SessionId, GitAction),
    GetThem(SessionId, Box<GitAction>),
    JoinThem(SessionId, Box<GitAction>),
    PushInTerminal(SessionId),
    FetchInTerminal(SessionId),
    Introduce(SessionId, Option<Box<GitAction>>),
    AddServer(SessionId, Option<String>),
    Ask(SessionId, String),
    OpenSession(SessionId),
    OpenHistory(Opening),
    GoBack(WayBack),
    ResetSettings,
    KeepAndRun(SessionId, String),
    RunApp(SessionId),
    InstallPackages(SessionId, String),
    OpenApp(PathBuf, &'static str),
    ShowTheApp(PathBuf),
    Run(Errand),
}

impl Mend {
    pub(crate) fn label(&self) -> &'static str {
        match self {
            Mend::FindFolder(_) => "Find the folder…",
            Mend::RemoveProject(_) => "Remove project…",
            Mend::OpenProjectAt(_) => "Open the project",
            Mend::OpenFile(_) => "Open the file",
            Mend::Reveal(_) => "Show in Finder",
            Mend::OpenPane(pane) => pane.label(),
            Mend::OpenPage(page) => page_label(page).unwrap_or("Open its page"),
            Mend::Again(_, _) => "Try again",
            Mend::GetThem(_, _) => "Get them and push",
            Mend::JoinThem(_, _) => "Join them and push",
            Mend::PushInTerminal(_) => "Push in the terminal",
            Mend::FetchInTerminal(_) => "Get them in the terminal",
            Mend::Introduce(_, _) => "Say who you are…",
            Mend::AddServer(_, None) => "Add the address…",
            Mend::AddServer(_, Some(_)) => "Change the address…",
            Mend::Ask(_, _) => "Ask the agent",
            Mend::OpenSession(_) => "Open the other session",
            Mend::ResetSettings => "Reset settings",
            Mend::KeepAndRun(_, _) | Mend::RunApp(_) => "Run",
            Mend::InstallPackages(_, _) => "Install them",
            Mend::OpenApp(_, label) => label,
            Mend::ShowTheApp(_) => "Show in Finder",
            Mend::OpenHistory(Opening::Again) => "Try again",
            Mend::OpenHistory(Opening::Anew) => "Start a new history",
            Mend::OpenHistory(Opening::Back(_)) => way_back::GO_BACK,
            Mend::GoBack(_) => "Use the copy…",
            Mend::Run(errand) => errand.label(),
        }
    }

    pub(crate) fn line(&self) -> Option<String> {
        match self {
            Mend::Run(errand) => Some(errand.line()),
            Mend::PushInTerminal(_) => Some(PUSH_LINE.to_owned()),
            Mend::FetchInTerminal(_) => Some(FETCH_LINE.to_owned()),
            _ => None,
        }
    }

    pub(crate) fn run(&self, cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) {
        match self {
            Mend::FindFolder(project) => projects::find_again(cockpit, *project, window, cx),
            Mend::RemoveProject(project) => {
                projects::confirm_removal(cockpit, *project, window, cx);
            }
            Mend::OpenProjectAt(root) => {
                window.close_all_dialogs(cx);
                cockpit.update(cx, |cockpit, cx| {
                    let known = cockpit.state().project_at(root).map(|known| known.id);
                    if let Some(project) = known {
                        cockpit.open_project(project, cx);
                    }
                });
            }
            Mend::OpenFile(file) | Mend::OpenApp(file, _) => cx.open_with_system(file),
            Mend::Reveal(path) => cx.reveal_path(path),
            Mend::ShowTheApp(app) => {
                cx.open_with_system(Path::new(APPLICATIONS));
                cx.reveal_path(app);
            }
            Mend::OpenPane(pane) => cx.open_url(pane.address()),
            Mend::OpenPage(page) => cx.open_url(page),
            Mend::Again(session, action) => {
                let (session, action) = (*session, action.clone());
                cockpit.update(cx, |cockpit, cx| cockpit.git_act(session, action, cx));
            }
            Mend::GetThem(session, then) => {
                let (session, brings) = (*session, GitAction::BringIn(then.clone()));
                cockpit.update(cx, |cockpit, cx| cockpit.git_act(session, brings, cx));
            }
            Mend::JoinThem(session, then) => {
                let (session, joins) = (*session, GitAction::JoinIn(then.clone()));
                cockpit.update(cx, |cockpit, cx| cockpit.git_act(session, joins, cx));
            }
            Mend::PushInTerminal(session) | Mend::FetchInTerminal(session) => {
                let (session, line) = match self {
                    Mend::FetchInTerminal(_) => (*session, FETCH_LINE),
                    _ => (*session, PUSH_LINE),
                };
                cockpit.update(cx, |cockpit, cx| {
                    cockpit.git_in_terminal(session, line, window, cx)
                });
            }
            Mend::Introduce(session, then) => {
                publish::introduce(cockpit, *session, then.clone(), window, cx);
            }
            Mend::AddServer(session, address) => {
                publish::add_server(cockpit, *session, address.clone(), window, cx);
            }
            Mend::Ask(session, words) => {
                let (session, words) = (*session, words.clone());
                cockpit.update(cx, |cockpit, cx| {
                    cockpit.dismiss_git_note(session, cx);
                    cockpit.open_session(session, cx);
                    cockpit.offer_draft(session, words, cx);
                });
            }
            Mend::OpenSession(session) => {
                let session = *session;
                cockpit.update(cx, |cockpit, cx| cockpit.open_session(session, cx));
            }
            Mend::ResetSettings => prefs::begin_anew(window, cx),
            Mend::KeepAndRun(session, seen) => {
                let (session, seen) = (*session, seen.clone());
                cockpit.update(cx, |cockpit, cx| {
                    cockpit.keep_and_run(session, seen, window, cx)
                });
            }
            Mend::RunApp(session) => {
                let session = *session;
                cockpit.update(cx, |cockpit, cx| cockpit.run_dev(session, window, cx));
            }
            Mend::InstallPackages(session, seen) => {
                let (session, seen) = (*session, seen.clone());
                cockpit.update(cx, |cockpit, cx| {
                    cockpit.install_packages(session, seen, window, cx)
                });
            }
            Mend::OpenHistory(opening) => {
                let opening = opening.clone();
                cockpit.update(cx, |cockpit, cx| cockpit.open_history(opening, cx));
            }
            Mend::GoBack(way) => way_back::ask(cockpit, way, window, cx),
            Mend::Run(errand) => errand::open(cockpit, errand.clone(), window, cx),
        }
    }
}
