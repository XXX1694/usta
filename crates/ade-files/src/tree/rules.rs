use std::path::{Path, PathBuf};

use ignore::Match;
use ignore::gitignore::{Gitignore, GitignoreBuilder};

const OF_A_FOLDER: &str = ".gitignore";
const OF_A_REPOSITORY: &str = ".git/info/exclude";

pub(super) struct Rules {
    root: PathBuf,
    nearest_first: Vec<Gitignore>,
    everywhere: Gitignore,
}

fn read(folder: &Path, file: &Path) -> Option<Gitignore> {
    if !file.is_file() {
        return None;
    }
    let mut builder = GitignoreBuilder::new(folder);
    builder.add(file);
    builder.build().ok()
}

impl Rules {
    pub(super) fn of(root: &Path, folder: &Path) -> Self {
        let inside = folder
            .ancestors()
            .take_while(|folder| folder.starts_with(root));
        let of_folders = inside.filter_map(|folder| read(folder, &folder.join(OF_A_FOLDER)));
        let of_the_repository = read(root, &root.join(OF_A_REPOSITORY));
        Self {
            root: root.to_owned(),
            nearest_first: of_folders.chain(of_the_repository).collect(),
            everywhere: Gitignore::global().0,
        }
    }

    fn ignores_itself(&self, path: &Path, is_folder: bool) -> bool {
        let here = self
            .nearest_first
            .iter()
            .filter(|rules| path != rules.path() && path.starts_with(rules.path()));
        let told =
            here.chain([&self.everywhere])
                .find_map(|rules| match rules.matched(path, is_folder) {
                    Match::None => None,
                    Match::Ignore(_) => Some(true),
                    Match::Whitelist(_) => Some(false),
                });
        told.unwrap_or(false)
    }

    pub(super) fn ignore(&self, path: &Path, is_folder: bool) -> bool {
        let folders = path.ancestors().skip(1);
        let mut folders =
            folders.take_while(|folder| folder.starts_with(&self.root) && *folder != self.root);
        self.ignores_itself(path, is_folder) || folders.any(|it| self.ignores_itself(it, true))
    }
}
