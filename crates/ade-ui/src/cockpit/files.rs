use std::path::{Component, Path, PathBuf};

use ade_core::{ProjectId, SessionId};
use ade_files::link::Place;
use ade_words as say;
use gpui_kit::{AppContext as _, Context, Entity, EventEmitter, Subscription};

use super::{CenterView, Cockpit, PanelTab, Trouble};
use crate::closed::Part;
use crate::editor::spot::{At, Spot};
use crate::syntax::Lang;
use crate::terminals::{PlaceTold, Terminals};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShowFile {
    pub session: SessionId,
    pub path: String,
}

impl EventEmitter<ShowFile> for Cockpit {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditFile {
    pub path: PathBuf,
    pub is_look: bool,
    pub spot: Option<Spot>,
}

impl EventEmitter<EditFile> for Cockpit {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToTheChat(pub Option<PathBuf>);

impl EventEmitter<ToTheChat> for Cockpit {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileMoved {
    pub from: PathBuf,
    pub to: PathBuf,
}

impl EventEmitter<FileMoved> for Cockpit {}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Found {
    Text(PathBuf),
    Other(PathBuf),
}

fn inside(root: &Path, path: &str) -> Option<String> {
    let path = Path::new(path.split_once(':').map_or(path, |(path, _)| path));
    let path = path.strip_prefix(root).unwrap_or(path);
    let is_plain = path
        .components()
        .all(|part| matches!(part, Component::Normal(_) | Component::CurDir));
    let plain: PathBuf = path
        .components()
        .filter(|part| matches!(part, Component::Normal(_)))
        .collect();
    let plain = plain.to_str()?.to_owned();
    (is_plain && !plain.is_empty()).then_some(plain)
}

fn find(root: &Path, path: &str) -> Option<Found> {
    let root = root.canonicalize().ok()?;
    let file = root.join(path).canonicalize().ok()?;
    if !file.starts_with(&root) {
        return None;
    }
    let about = std::fs::metadata(&file).ok()?;
    let is_text = about.is_file() && !runs(&about) && Lang::of_path(path).is_some();
    Some(if is_text {
        Found::Text(file)
    } else {
        Found::Other(file)
    })
}

fn up_to_the_repository(root: &Path) -> Vec<&Path> {
    let mut folders: Vec<&Path> = Vec::new();
    for folder in root.ancestors() {
        folders.push(folder);
        if folder.join(".git").exists() {
            return folders;
        }
    }
    vec![root]
}

pub(crate) fn is_a_file_near(root: &Path, path: &str) -> bool {
    find_near(root, path).is_some()
}

fn find_near(root: &Path, path: &str) -> Option<Found> {
    up_to_the_repository(root)
        .into_iter()
        .find_map(|folder| find(folder, &inside(folder, path)?))
}

#[cfg(unix)]
fn runs(about: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt as _;
    about.permissions().mode() & 0o111 != 0
}

#[cfg(not(unix))]
fn runs(_: &std::fs::Metadata) -> bool {
    true
}

impl Cockpit {
    pub(super) fn hears_the_terminals(
        terminals: &Entity<Terminals>,
        cx: &mut Context<Self>,
    ) -> Subscription {
        let events = cx.subscribe(terminals, Self::on_terminal_event);
        let places = cx.subscribe(terminals, |cockpit, _, told: &PlaceTold, cx| {
            cockpit.open_told_place(told.session, &told.place, cx);
        });
        Subscription::join(events, places)
    }

    pub fn edit_file(&mut self, session: SessionId, path: &str, cx: &mut Context<Self>) {
        if let Some(session) = self.state.session(session) {
            let path = session.project_root.join(path);
            self.open_in_code(path, false, cx);
        }
    }

    pub fn edit_file_at(
        &mut self,
        session: SessionId,
        path: &str,
        line: u32,
        cx: &mut Context<Self>,
    ) {
        if let Some(session) = self.state.session(session) {
            let path = session.project_root.join(path);
            let line = usize::try_from(line).unwrap_or(usize::MAX);
            self.open_at(path, Some(Spot::line(line)), cx);
        }
    }

    pub fn open_in_code(&mut self, path: PathBuf, is_look: bool, cx: &mut Context<Self>) {
        self.file_in_front = Some(path.clone());
        cx.emit(EditFile {
            path,
            is_look,
            spot: None,
        });
    }

    pub fn open_at(&mut self, path: PathBuf, spot: Option<Spot>, cx: &mut Context<Self>) {
        self.file_in_front = Some(path.clone());
        cx.emit(EditFile {
            path,
            is_look: false,
            spot,
        });
    }

    pub fn gives_to_the_chat(&self, path: Option<PathBuf>, cx: &mut Context<Self>) {
        cx.emit(ToTheChat(path));
    }

    pub fn file_in_front(&self) -> Option<&Path> {
        self.file_in_front.as_deref()
    }

    pub fn has_in_front(&mut self, path: Option<&Path>, cx: &mut Context<Self>) {
        if self.file_in_front.as_deref() != path {
            self.file_in_front = path.map(Path::to_owned);
            cx.notify();
        }
    }

    pub fn unsaved_files(&self) -> &[PathBuf] {
        self.sharing.unsaved()
    }

    pub(crate) fn has_unsaved_files(&mut self, files: Vec<PathBuf>, cx: &mut Context<Self>) {
        if self.sharing.are_unsaved(files) {
            cx.notify();
        }
    }

    pub fn root_of_the_files(&self, project: Option<ProjectId>) -> Option<PathBuf> {
        let session = self.selected_session();
        let copy = session.map(|it| it.project_root.clone());
        let project = project.or_else(|| session?.project_id);
        let project = project.and_then(|id| self.state.project(id));
        let project = project.map(|project| project.root.clone());
        let in_front = self.file_in_front();
        let holds = |root: &PathBuf| in_front.is_some_and(|path| path.starts_with(root));
        match self.view {
            CenterView::Session | CenterView::Variants(_) => copy.or(project),
            CenterView::Code => {
                let holds_it = copy.clone().filter(holds);
                let holds_it = holds_it.or_else(|| project.clone().filter(holds));
                holds_it.or(copy).or(project)
            }
            _ => project.or(copy),
        }
    }

    pub fn root_at_hand(&self) -> Option<PathBuf> {
        let root = |id: ProjectId| Some(self.state.project(id)?.root.clone());
        let shown = match self.view {
            CenterView::Project(id) => root(id),
            _ => None,
        };
        let in_front = self.file_in_front();
        let projects = self.state.projects().iter().map(|project| &project.root);
        let of_the_file = projects
            .clone()
            .find(|root| in_front.is_some_and(|path| path.starts_with(root)));
        let session = self.root_of_the_files(None);
        let has_the_file = |root: &PathBuf| in_front.is_none_or(|path| path.starts_with(root));
        shown
            .or_else(|| session.clone().filter(has_the_file))
            .or_else(|| of_the_file.cloned())
            .or(session)
            .or_else(|| projects.clone().next().cloned())
    }

    pub fn open_told_place(&mut self, session: SessionId, place: &Place, cx: &mut Context<Self>) {
        let Some(root) = self
            .state
            .session(session)
            .map(|it| it.project_root.clone())
        else {
            return;
        };
        let number = |number: u32| usize::try_from(number).unwrap_or(usize::MAX);
        let spot = place.line.map(|line| Spot {
            line: number(line),
            at: place
                .column
                .map_or(At::Start, |column| At::Column(number(column))),
        });
        let (path, wanted) = (place.path.clone(), place.path.clone());
        let found = cx.background_spawn(async move { find_near(&root, &wanted) });
        cx.spawn(async move |this, cx| {
            let found = found.await;
            this.update(cx, |cockpit, cx| match found {
                Some(Found::Text(file)) => cockpit.open_at(file, spot, cx),
                Some(Found::Other(file)) => cx.reveal_path(&file),
                None => cockpit.report(
                    Trouble::new("told-place", say::cockpit::file_is_not_in(), path),
                    cx,
                ),
            })
            .ok();
        })
        .detach();
    }

    pub fn open_drawn_file(&mut self, session: SessionId, path: &str, cx: &mut Context<Self>) {
        let Some(session) = self.state.session(session).cloned() else {
            return;
        };
        let root = session.project_root.clone();
        let changed = inside(&root, path).filter(|path| {
            self.git_of(&session)
                .is_some_and(|view| view.files.iter().any(|file| file.path == *path))
        });
        if let Some(path) = changed {
            self.show_panel_of(session.id, PanelTab::Changes, cx);
            cx.emit(ShowFile {
                session: session.id,
                path,
            });
            return;
        }
        let (path, wanted) = (path.to_owned(), path.to_owned());
        let found = cx.background_spawn(async move { find_near(&root, &wanted) });
        cx.spawn(async move |this, cx| {
            let found = found.await;
            let _ = this.update(cx, |cockpit, cx| match found {
                Some(Found::Text(path)) if Part::Code.is_open() => {
                    cockpit.open_in_code(path, false, cx)
                }
                Some(Found::Text(file)) => cx.open_with_system(&file),
                Some(Found::Other(file)) => cx.reveal_path(&file),
                None => cockpit.report(
                    Trouble::new("drawn-file", say::cockpit::file_is_not_in(), path),
                    cx,
                ),
            });
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_of_a_drawing_stays_in_the_project() {
        let root = Path::new("/work/shop");
        let within = |path: &str| inside(root, path);
        assert_eq!(within("src/main.rs").as_deref(), Some("src/main.rs"));
        assert_eq!(within("./src/main.rs:12").as_deref(), Some("src/main.rs"));
        assert_eq!(within("/work/shop/a.rs").as_deref(), Some("a.rs"));
        for outside in ["../a.rs", "/etc/hosts", "", ".", "src/../../a"] {
            assert_eq!(within(outside), None, "{outside}");
        }
    }

    #[test]
    fn only_a_text_that_does_not_run_is_opened() {
        use std::os::unix::fs::PermissionsExt as _;
        let folder = tempfile::TempDir::new().unwrap();
        let root = folder.path();
        for name in ["a.rs", "run.sh", "b.command"] {
            std::fs::write(root.join(name), "x").unwrap();
        }
        let runs = std::fs::Permissions::from_mode(0o755);
        std::fs::set_permissions(root.join("run.sh"), runs).unwrap();
        assert!(matches!(find(root, "a.rs"), Some(Found::Text(_))));
        assert!(matches!(find(root, "run.sh"), Some(Found::Other(_))));
        assert!(matches!(find(root, "b.command"), Some(Found::Other(_))));
        assert_eq!(find(root, "none.rs"), None);
        std::os::unix::fs::symlink("/etc/hosts", root.join("link.rs")).unwrap();
        assert_eq!(find(root, "link.rs"), None);
    }

    #[test]
    fn a_project_inside_a_repository_leads_to_the_files_beside_it() {
        let folder = tempfile::TempDir::new().unwrap();
        let repository = folder.path().join("repository");
        let project = repository.join("apps/shop");
        std::fs::create_dir_all(&project).unwrap();
        std::fs::write(repository.join("core.rs"), "x").unwrap();
        std::fs::write(folder.path().join("private.rs"), "x").unwrap();
        assert_eq!(find_near(&project, "core.rs"), None);
        std::fs::create_dir(repository.join(".git")).unwrap();
        assert!(matches!(
            find_near(&project, "core.rs"),
            Some(Found::Text(_))
        ));
        let whole = repository.join("core.rs");
        let whole = whole.to_str().unwrap();
        assert!(matches!(find_near(&project, whole), Some(Found::Text(_))));
        assert_eq!(find_near(&project, "private.rs"), None);
        assert_eq!(find_near(&project, "../../../private.rs"), None);
    }
}
