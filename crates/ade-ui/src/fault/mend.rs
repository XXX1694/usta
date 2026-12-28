use std::path::{Path, PathBuf};
use std::rc::Rc;

use ade_core::{ProjectId, SessionId, WayBack};
use ade_git::FolderCommand;
use ade_words as say;
use gpui_kit::component::WindowExt as _;
use gpui_kit::{App, Entity, Window};

use super::devices::page_label;
use super::errand::{self, Errand};
use super::trusting::{self, Stranger};
use super::way_back;
use crate::cockpit::{Cockpit, FETCH_LINE, GitAction, PUSH_LINE};
use crate::storage::Opening;
use crate::{prefs, projects, publish};

const APPLICATIONS: &str = "/Applications";
const FOLDERS: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_FilesAndFolders";
const NOTIFICATIONS: &str =
    "x-apple.systempreferences:com.apple.Notifications-Settings.extension?id=dev.usta.app";
const APPS: &str = "x-apple.systempreferences:com.apple.preference.security?Privacy_AppBundles";
const STORAGE: &str = "x-apple.systempreferences:com.apple.settings.Storage";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pane {
    Folders,
    Storage,
    Notifications,
    Apps,
}

impl Pane {
    pub(crate) fn address(self) -> &'static str {
        match self {
            Pane::Folders => FOLDERS,
            Pane::Storage => STORAGE,
            Pane::Notifications => NOTIFICATIONS,
            Pane::Apps => APPS,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Pane::Folders | Pane::Notifications | Pane::Apps => say::fault::open_system_settings(),
            Pane::Storage => say::fault::open_storage_settings(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Program {
    Xcode,
    AndroidStudio,
}

impl Program {
    fn label(self) -> &'static str {
        match self {
            Program::Xcode => say::fault::open_xcode(),
            Program::AndroidStudio => say::fault::open_android_studio(),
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
    SettleHere(SessionId, String),
    PushInTerminal(SessionId),
    FetchInTerminal(SessionId),
    Introduce(SessionId, Option<Box<GitAction>>),
    AddServer(SessionId, Option<String>),
    Ask(SessionId, String),
    OpenSession(SessionId),
    OpenBeside(SessionId),
    OpenHistory(Opening),
    GoBack(WayBack),
    ResetSettings,
    KeepAndRun(SessionId, String),
    RunApp(SessionId),
    InstallPackages(SessionId, String),
    OpenApp(PathBuf, Program),
    ShowTheApp(PathBuf),
    Run(Errand),
    Trust(PathBuf, Vec<FolderCommand>),
    FreeWorktrees(Vec<SessionId>),
}

impl Mend {
    pub(crate) fn label(&self) -> &'static str {
        match self {
            Mend::FindFolder(_) => say::fault::find_folder_dots(),
            Mend::RemoveProject(_) => say::fault::remove_project_dots(),
            Mend::OpenProjectAt(_) => say::fault::open_project(),
            Mend::OpenFile(_) => say::fault::open_file(),
            Mend::Reveal(_) => say::common::show_in_finder(),
            Mend::OpenPane(pane) => pane.label(),
            Mend::OpenPage(page) => page_label(page).unwrap_or(say::fault::open_its_page()),
            Mend::Again(_, _) => say::common::try_again(),
            Mend::GetThem(_, _) => say::fault::get_them_and_push(),
            Mend::JoinThem(_, _) => say::fault::join_them_and_push(),
            Mend::SettleHere(_, _) => say::fault::settle_it_here(),
            Mend::PushInTerminal(_) => say::fault::push_in_terminal(),
            Mend::FetchInTerminal(_) => say::fault::get_them_in_terminal(),
            Mend::Introduce(_, _) => say::fault::say_who_you_are_dots(),
            Mend::AddServer(_, None) => say::fault::add_address_dots(),
            Mend::AddServer(_, Some(_)) => say::fault::change_address_dots(),
            Mend::Ask(_, _) => say::fault::ask_agent(),
            Mend::OpenSession(_) => say::fault::open_other_session(),
            Mend::OpenBeside(_) => say::collide::open_both(),
            Mend::ResetSettings => say::fault::reset_settings(),
            Mend::KeepAndRun(_, _) | Mend::RunApp(_) => say::fault::run_it(),
            Mend::InstallPackages(_, _) => say::fault::install_them(),
            Mend::OpenApp(_, program) => program.label(),
            Mend::ShowTheApp(_) => say::common::show_in_finder(),
            Mend::OpenHistory(Opening::Again) => say::common::try_again(),
            Mend::OpenHistory(Opening::WithANewHost) => say::fault::restart_the_host(),
            Mend::OpenHistory(Opening::Anew) => say::fault::start_new_history(),
            Mend::OpenHistory(Opening::Back(_)) => say::fault::go_back(),
            Mend::GoBack(_) => say::fault::use_copy_dots(),
            Mend::Run(errand) => errand.label(),
            Mend::Trust(_, _) => say::fault::trust_folder_dots(),
            Mend::FreeWorktrees(_) => say::fault::free_worktrees(),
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
            Mend::SettleHere(session, other) => {
                let (session, merges) = (*session, GitAction::MergeHere(other.clone()));
                cockpit.update(cx, |cockpit, cx| {
                    cockpit.dismiss_git_note(session, cx);
                    cockpit.open_session(session, cx);
                    cockpit.git_act(session, merges, cx);
                });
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
            Mend::OpenBeside(session) => {
                let session = *session;
                cockpit.update(cx, |cockpit, cx| cockpit.open_beside(session, cx));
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
            Mend::Trust(root, brings) => {
                let stranger = Stranger {
                    root: root.clone(),
                    brings: brings.clone(),
                    without_git: None,
                };
                trusting::ask(cockpit, stranger, window, cx, Rc::new(|_, _| {}));
            }
            Mend::FreeWorktrees(sessions) => {
                let sessions = sessions.clone();
                cockpit.update(cx, |cockpit, cx| {
                    cockpit.frees_the_worktrees_of(&sessions, cx)
                });
            }
        }
    }
}
