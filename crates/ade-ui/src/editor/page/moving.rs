use std::path::{Path, PathBuf};

use gpui_kit::{Context, Window};

use super::CodePage;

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
        let tabs = self.desk.tabs().iter();
        let moves = tabs.filter_map(|tab| Some((tab.path.clone(), moved(&tab.path, from, to)?)));
        let moves: Vec<(PathBuf, PathBuf)> = moves.collect();
        for (was, is) in &moves {
            self.desk.moves(was, is);
            if let Some(opened) = self.opened.remove(was) {
                opened.document.update(cx, |document, cx| {
                    document.is_now_at(is, window, cx);
                });
                self.opened.insert(is.clone(), opened);
            }
        }
        if !moves.is_empty() {
            self.remembers_soon(cx);
            cx.notify();
        }
    }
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
