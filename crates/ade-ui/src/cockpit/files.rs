use std::path::{Component, Path, PathBuf};

use ade_core::SessionId;
use gpui_kit::{AppContext as _, Context, EventEmitter};

use super::{Cockpit, PanelTab, Trouble};
use crate::syntax::Lang;

const NOT_THERE: &str = "The file is not in the project";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShowFile {
    pub session: SessionId,
    pub path: String,
}

impl EventEmitter<ShowFile> for Cockpit {}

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
    pub fn open_drawn_file(&mut self, path: &str, cx: &mut Context<Self>) {
        let Some(session) = self.selected_session().cloned() else {
            return;
        };
        let root = session.project_root.clone();
        let Some(path) = inside(&root, path) else {
            return self.report(Trouble::new("drawn-file", NOT_THERE, path.to_owned()), cx);
        };
        let is_changed = self
            .git_of(&session)
            .is_some_and(|view| view.files.iter().any(|file| file.path == path));
        if is_changed {
            self.show_panel(PanelTab::Changes, cx);
            cx.emit(ShowFile {
                session: session.id,
                path,
            });
            return;
        }
        let wanted = path.clone();
        let found = cx.background_spawn(async move { find(&root, &wanted) });
        cx.spawn(async move |this, cx| {
            let found = found.await;
            let _ = this.update(cx, |cockpit, cx| match found {
                Some(Found::Text(file)) => cx.open_with_system(&file),
                Some(Found::Other(file)) => cx.reveal_path(&file),
                None => cockpit.report(Trouble::new("drawn-file", NOT_THERE, path), cx),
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
}
