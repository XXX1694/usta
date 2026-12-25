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

    pub(super) fn commit(&self, side: &Side, name: &str) -> Result<String, GitError> {
        if side.taken.is_empty() {
            return Ok(side.head.clone());
        }
        let index: PathBuf = self.folder.path().join(name);
        let git = self
            .git(&side.root)?
            .with("GIT_INDEX_FILE", repo::utf8(&index)?);
        let git = NOBODY
            .into_iter()
            .fold(git, |git, (name, value)| git.with(name, value));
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

    pub(super) fn where_they_part(&self, ours: &str, theirs: &str) -> Result<String, GitError> {
        let told = self.git(self.root)?.text(&["merge-base", ours, theirs])?;
        Ok(told.lines().next().unwrap_or_default().to_owned())
    }

    pub(super) fn clashes(
        &self,
        ours: &str,
        theirs: &str,
    ) -> Result<BTreeMap<String, u32>, GitError> {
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
        let files = match output.status.code() {
            Some(CLEAN) => return Ok(BTreeMap::new()),
            Some(CONFLICTS) => names_in(&output.stdout),
            _ => return Err(failure(&tries, &output)),
        };
        let Some((tree, files)) = files.split_first() else {
            return Ok(BTreeMap::new());
        };
        let marked = self.marked(ours, tree, files)?;
        let places = |path: &String| marked.get(path).copied().unwrap_or(1);
        let files = files.iter();
        Ok(files.map(|path| (path.clone(), places(path))).collect())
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

    pub(super) fn contents(
        &self,
        commits: [&str; 3],
        files: &[String],
    ) -> Result<Vec<[String; 3]>, GitError> {
        let asked: String = files
            .iter()
            .flat_map(|path| commits.map(|commit| format!("{commit}:{path}\n")))
            .collect();
        let check = ["cat-file", "--batch-check=%(objectname)"];
        let told = self.git(self.root)?.picks(&check, asked.into_bytes())?;
        let told = String::from_utf8_lossy(&told).into_owned();
        let lines: Vec<&str> = told.lines().collect();
        let of_a_file = lines.chunks_exact(commits.len()).map(|told| {
            let object = |at: usize| match told[at].ends_with(" missing") {
                true => String::new(),
                false => told[at].to_owned(),
            };
            [object(0), object(1), object(2)]
        });
        Ok(of_a_file.collect())
    }

    pub(super) fn said_to_be_generated(&self, files: &[String]) -> Result<Vec<String>, GitError> {
        let asks = ["check-attr", "-z", "--stdin", "linguist-generated"];
        let told = self.git(self.root)?.picks(&asks, fed(files))?;
        let told = names_in(&told);
        let marked = told.chunks_exact(3).filter(|told| {
            let value = told[2].as_str();
            value == "set" || value == "true"
        });
        Ok(marked.map(|told| told[0].clone()).collect())
    }
}
