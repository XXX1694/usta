use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use tempfile::TempDir;

use super::trial::Side;
use crate::checkpoint::{NOBODY, fed, quoted};
use crate::error::GitError;
use crate::foresight::names_in;
use crate::repo;
use crate::run::{Git, failure};

const CLEAN: i32 = 0;
const CONFLICTS: i32 = 1;
const MOST_COUNTED: usize = 200;
const OBJECTS: &str = "objects";
const ON_ITS_OWN: [(&str, &str); 4] = [
    ("core.fsmonitor", "false"),
    ("core.hooksPath", "/dev/null"),
    ("core.safecrlf", "false"),
    ("core.splitIndex", "false"),
];

pub(super) struct Room<'a> {
    folder: TempDir,
    root: &'a Path,
    borrowed: String,
}

pub(super) struct Merged {
    pub(super) tree: String,
    pub(super) clashes: BTreeMap<String, u32>,
}

impl<'a> Room<'a> {
    pub(super) fn beside(root: &'a Path, common: &Path) -> Result<Self, GitError> {
        let folder = tempfile::Builder::new().prefix("usta-trial-").tempdir()?;
        std::fs::create_dir(folder.path().join(OBJECTS))?;
        Ok(Self {
            folder,
            root,
            borrowed: quoted(&common.join(OBJECTS)),
        })
    }

    fn git<'b>(&self, root: &'b Path) -> Result<Git<'b>, GitError> {
        let objects = self.folder.path().join(OBJECTS);
        let git = Git::at(root)
            .literal()
            .with("GIT_OBJECT_DIRECTORY", repo::utf8(&objects)?)
            .with("GIT_ALTERNATE_OBJECT_DIRECTORIES", &self.borrowed);
        let settings = ON_ITS_OWN.into_iter();
        Ok(settings.fold(git, |git, (name, value)| git.set(name, value)))
    }

    fn by_nobody<'b>(&self, root: &'b Path) -> Result<Git<'b>, GitError> {
        let nobody = NOBODY.into_iter();
        Ok(nobody.fold(self.git(root)?, |git, (name, value)| git.with(name, value)))
    }

    pub(super) fn commit(&self, side: &Side, name: &str) -> Result<String, GitError> {
        if side.taken.is_empty() {
            return Ok(side.head.clone());
        }
        let index: PathBuf = self.folder.path().join(name);
        let git = self
            .by_nobody(&side.root)?
            .with("GIT_INDEX_FILE", repo::utf8(&index)?);
        git.run(&["read-tree", &side.head])?;
        let takes = [
            "update-index",
            "-z",
            "--add",
            "--remove",
            "--replace",
            "--stdin",
        ];
        let taken: Vec<String> = side.taken.keys().cloned().collect();
        git.answer(&takes, &fed(&taken))?;
        let tree = git.text(&["write-tree"])?;
        git.text(&["commit-tree", &tree, "-p", &side.head, "-m", name])
    }

    pub(super) fn joined(&self, tree: &str, one: &str, other: &str) -> Result<String, GitError> {
        let joins = ["commit-tree", tree, "-p", one, "-p", other, "-m", "joined"];
        self.by_nobody(self.root)?.text(&joins)
    }

    pub(super) fn where_they_part(&self, ours: &str, theirs: &str) -> Result<String, GitError> {
        let told = self.git(self.root)?.text(&["merge-base", ours, theirs])?;
        Ok(told.lines().next().unwrap_or_default().to_owned())
    }

    pub(super) fn merged(&self, ours: &str, theirs: &str) -> Result<Merged, GitError> {
        let tries = [
            "merge-tree",
            "--write-tree",
            "--name-only",
            "-z",
            "--no-messages",
            ours,
            theirs,
        ];
        let output = self.git(self.root)?.output(&tries)?;
        let told = match output.status.code() {
            Some(CLEAN | CONFLICTS) => names_in(&output.stdout),
            _ => return Err(failure(&tries, &output)),
        };
        let Some((tree, files)) = told.split_first() else {
            return Err(failure(&tries, &output));
        };
        let marked = match files.is_empty() {
            true => BTreeMap::new(),
            false => self.marked(ours, tree, files)?,
        };
        let places = |path: &String| marked.get(path).copied().unwrap_or(1);
        let files = files.iter();
        Ok(Merged {
            clashes: files.map(|path| (path.clone(), places(path))).collect(),
            tree: tree.clone(),
        })
    }

    fn marked(
        &self,
        ours: &str,
        tree: &str,
        files: &[String],
    ) -> Result<BTreeMap<String, u32>, GitError> {
        let mark = format!("< {ours}");
        let mut asks = vec!["grep", "-c", "-z", "-F", "-a", "-e", &mark, tree, "--"];
        asks.extend(files.iter().take(MOST_COUNTED).map(String::as_str));
        let told = self.git(self.root)?.differences(&asks)?;
        let told = String::from_utf8_lossy(&told).into_owned();
        let before = format!("{tree}:");
        let mut counted = BTreeMap::new();
        let mut rest = told.as_str();
        while let Some((path, after)) = rest.split_once('\0') {
            let (count, next) = after.split_once('\n').unwrap_or((after, ""));
            let path = path.strip_prefix(&before).unwrap_or(path);
            if let Ok(count) = count.parse() {
                counted.insert(path.to_owned(), count);
            }
            rest = next;
        }
        Ok(counted)
    }

    pub(super) fn contents<const N: usize>(
        &self,
        commits: [&str; N],
        files: &[String],
    ) -> Result<Vec<[String; N]>, GitError> {
        let asked: String = files
            .iter()
            .flat_map(|path| commits.map(|commit| format!("{commit}:{path}\n")))
            .collect();
        let check = ["cat-file", "--batch-check=%(objectname)"];
        let told = self.git(self.root)?.picks(&check, asked.into_bytes())?;
        let told = String::from_utf8_lossy(&told).into_owned();
        let object = |line: &str| match line.ends_with(" missing") {
            true => String::new(),
            false => line.to_owned(),
        };
        let objects: Vec<String> = told.lines().map(object).collect();
        Ok(objects.as_chunks::<N>().0.to_vec())
    }

    pub(super) fn said_to_be_generated(&self, files: &[String]) -> Result<Vec<String>, GitError> {
        let asks = ["check-attr", "-z", "--stdin", "linguist-generated"];
        let told = self.git(self.root)?.picks(&asks, fed(files))?;
        let told = names_in(&told);
        let (told, _) = told.as_chunks::<3>();
        let marked = told
            .iter()
            .filter(|[_, _, value]| value == "set" || value == "true");
        Ok(marked.map(|[path, ..]| path.clone()).collect())
    }
}
