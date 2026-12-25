use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_files::tree::{NotMade, rename};
use gpui_kit::{App, AppContext as _, Context, Task, Window};

use super::CodePage;
use super::leaving::{has_unsaved_under, page};
use crate::editor::disk::Disk;

fn moved(path: &Path, from: &Path, to: &Path) -> Option<PathBuf> {
    let inside = path.strip_prefix(from).ok()?;
    match inside.as_os_str().is_empty() {
        true => Some(to.to_owned()),
        false => Some(to.join(inside)),
    }
}

impl CodePage {
    pub(super) fn follows_a_move(
        &mut self,
        from: &Path,
        to: &Path,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let tabs = self.desk.tabs().iter().map(|tab| &tab.path);
        let known = tabs.chain(self.opened.keys()).chain(self.let_go.keys());
        let moves = known.filter_map(|path| Some((path.clone(), moved(path, from, to)?)));
        let moves: BTreeMap<PathBuf, PathBuf> = moves.collect();
        for (was, is) in &moves {
            if self.holds_an_unsaved(is, cx) {
                continue;
            }
            self.desk.moves(was, is);
            self.trail.moves(was, is);
            if let Some(areas) = &mut self.areas {
                areas.moves(was, is);
            }
            self.speaks_no_more_of(was);
            for all in [&mut self.opened, &mut self.let_go] {
                if let Some(opened) = all.remove(was) {
                    opened.document.update(cx, |document, cx| {
                        document.is_now_at(is, window, cx);
                    });
                    all.insert(is.clone(), opened);
                }
            }
        }
        if let Some(recall) = &mut self.recalled {
            for path in &mut recall.unsaved {
                if let Some(is) = moved(path, from, to) {
                    *path = is;
                }
            }
        }
        if !moves.is_empty() {
            self.remembers_soon(cx);
            cx.notify();
        }
    }

    fn holds_an_unsaved(&self, path: &Path, cx: &App) -> bool {
        self.document(path)
            .is_some_and(|document| document.read(cx).is_edited())
    }
}

pub fn renames(from: PathBuf, to: PathBuf, cx: &App) -> Task<Result<(), NotMade>> {
    let disk = page(cx).map(|page| Arc::clone(&page.read(cx).disk));
    let is_held = has_unsaved_under(&to, cx);
    cx.background_spawn(async move {
        let has_a_draft = |disk: &Arc<Disk>| disk.has_unsaved_under(&to);
        if is_held || disk.as_ref().is_some_and(has_a_draft) {
            return Err(NotMade::Unsaved);
        }
        rename(&from, &to)?;
        if let Some(disk) = disk {
            disk.goes_along(&from, &to);
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tab_goes_with_its_file_and_with_its_folder() {
        let is = |path: &str, from: &str, to: &str| {
            let moved = moved(Path::new(path), Path::new(from), Path::new(to));
            moved.map(|path| path.display().to_string())
        };
        assert_eq!(
            is("/w/a.rs", "/w/a.rs", "/w/b.rs").as_deref(),
            Some("/w/b.rs")
        );
        let inside = is("/w/lib/x/a.rs", "/w/lib", "/w/src");
        assert_eq!(inside.as_deref(), Some("/w/src/x/a.rs"));
        assert_eq!(is("/w/library.rs", "/w/lib", "/w/src"), None);
    }
}
