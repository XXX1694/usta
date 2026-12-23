use std::collections::HashSet;
use std::path::{Component, Path, PathBuf};

use notify::event::{EventKind, ModifyKind};

use crate::ignored;
use crate::watch::Judge;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Relevance {
    Noise,
    Change,
    Layout,
}

pub(crate) struct Filter {
    root: PathBuf,
    git_dir: PathBuf,
    ignored: HashSet<String>,
}

impl Filter {
    pub(crate) fn new(root: PathBuf, git_dir: PathBuf) -> Self {
        let mut filter = Filter {
            root,
            git_dir,
            ignored: HashSet::new(),
        };
        filter.relearn();
        filter
    }

    fn weigh(&self, path: &Path, reshapes: bool) -> Relevance {
        if let Ok(inside) = path.strip_prefix(&self.git_dir) {
            return weigh_git(inside);
        }
        let Ok(inside) = path.strip_prefix(&self.root) else {
            return Relevance::Noise;
        };
        let is_git = |part: Component<'_>| part.as_os_str() == ".git";
        if inside.as_os_str().is_empty() || inside.components().any(is_git) {
            return Relevance::Noise;
        }
        if self.is_ignored(inside) {
            return Relevance::Noise;
        }
        if reshapes || inside.file_name().is_some_and(|name| name == ".gitignore") {
            return Relevance::Layout;
        }
        Relevance::Change
    }

    fn is_ignored(&self, inside: &Path) -> bool {
        inside
            .ancestors()
            .filter_map(Path::to_str)
            .any(|ancestor| self.ignored.contains(ancestor))
    }
}

impl Judge for Filter {
    fn relearn(&mut self) {
        if let Ok(directories) = ignored::directories(&self.root) {
            self.ignored = directories.into_iter().collect();
        }
    }

    fn judge(&self, event: &notify::Result<notify::Event>) -> Relevance {
        let Ok(event) = event else {
            return Relevance::Layout;
        };
        if event.need_rescan() {
            return Relevance::Layout;
        }
        let reshapes = matches!(
            event.kind,
            EventKind::Create(_) | EventKind::Modify(ModifyKind::Name(_))
        );
        event
            .paths
            .iter()
            .map(|path| self.weigh(path, reshapes))
            .max()
            .unwrap_or(Relevance::Noise)
    }
}

fn weigh_git(inside: &Path) -> Relevance {
    let Some(name) = inside.to_str() else {
        return Relevance::Noise;
    };
    if name.ends_with(".lock") {
        Relevance::Noise
    } else if name == "info/exclude" {
        Relevance::Layout
    } else if matches!(name, "HEAD" | "index" | "MERGE_HEAD" | "ORIG_HEAD")
        || name.starts_with("refs/")
    {
        Relevance::Change
    } else {
        Relevance::Noise
    }
}
