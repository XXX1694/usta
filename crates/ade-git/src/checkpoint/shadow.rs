use std::fs::{self, File};
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use ade_core::{ChildOutput, ProvenChange};

use super::alone::{alone_in, lets_go_without_a_trace};
use super::files::listed;
use super::out::usta_was_taken_out_of;
use crate::error::GitError;
use crate::own::Own;
use crate::run::Git;

const READY: &str = "info/attributes";
const INDEX: &str = "index";
pub(super) const RETURN_INDEX: &str = "return-index";
const MOST_PACKED_FILES: usize = 60;
const LIMIT: Duration = Duration::from_secs(120);
const LOOK: Duration = Duration::from_millis(20);
pub(super) const RAW: &str = "* -text -filter -ident -working-tree-encoding\n";
pub(super) const CONFIG: &str = "[core]\n\tbare = false\n\thooksPath = /dev/null\n\tfsmonitor = false\n\
     \tsplitIndex = false\n\tlogAllRefUpdates = false\n\tautocrlf = false\n\tsafecrlf = false\n\
     \tattributesFile = /dev/null\n\tsparseCheckout = false\n[gc]\n\tauto = 0\n\
     [maintenance]\n\tauto = false\n[index]\n\tsparse = false\n";
pub(crate) const NOBODY: [(&str, &str); 4] = [
    ("GIT_AUTHOR_NAME", "Usta"),
    ("GIT_AUTHOR_EMAIL", "usta@example.invalid"),
    ("GIT_COMMITTER_NAME", "Usta"),
    ("GIT_COMMITTER_EMAIL", "usta@example.invalid"),
];

pub(super) struct Change {
    pub(super) path: String,
    pub(super) is_gone: bool,
}

pub(super) struct Shadow {
    root: PathBuf,
    own: PathBuf,
    pub(super) theirs: PathBuf,
    _alone: File,
}

pub(super) fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

pub(crate) fn fed(paths: &[String]) -> Vec<u8> {
    let mut fed = Vec::new();
    for path in paths {
        fed.extend_from_slice(path.as_bytes());
        fed.push(0);
    }
    fed
}

pub(crate) fn quoted(path: &Path) -> String {
    let path = path.to_string_lossy();
    format!("\"{}\"", path.replace('\\', "\\\\").replace('"', "\\\""))
}

impl Shadow {
    pub(super) fn existing(
        asked: &Path,
        root: &Path,
        git_dir: &Path,
        common: &Path,
    ) -> Result<Option<Self>, GitError> {
        if !Own::Points.within(git_dir).join(READY).is_file() {
            return Ok(None);
        }
        match Self::open(asked, root, git_dir, common) {
            Err(GitError::TakenOut(_)) => Ok(None),
            opened => opened.map(Some),
        }
    }

    pub(super) fn open(
        asked: &Path,
        root: &Path,
        git_dir: &Path,
        common: &Path,
    ) -> Result<Self, GitError> {
        let is_out = || usta_was_taken_out_of(asked, root);
        if is_out() {
            return Err(GitError::TakenOut(root.to_path_buf()));
        }
        let alone = alone_in(git_dir)?;
        if is_out() {
            lets_go_without_a_trace(git_dir, alone);
            return Err(GitError::TakenOut(root.to_path_buf()));
        }
        let own = Own::Points.within(git_dir);
        fs::create_dir_all(&own)?;
        fs::set_permissions(&own, fs::Permissions::from_mode(0o700))?;
        let shadow = Self {
            root: root.to_path_buf(),
            own,
            theirs: common.join("objects"),
            _alone: alone,
        };
        for left in [INDEX, RETURN_INDEX] {
            let _ = fs::remove_file(shadow.own.join(format!("{left}.lock")));
        }
        if !shadow.own.join(READY).is_file() {
            shadow.begin()?;
        }
        Ok(shadow)
    }

    fn begin(&self) -> Result<(), GitError> {
        let main = Git::at(&self.root);
        let format = main.text(&["rev-parse", "--show-object-format"])?;
        let format = format!("--object-format={format}");
        let own = self.own.to_string_lossy().into_owned();
        main.run(&["init", "--quiet", "--bare", "--template=", &format, &own])?;
        let config = self.own.join("config");
        let written = fs::read_to_string(&config)?;
        if !written.contains(CONFIG) {
            let worktree = format!("[core]\n\tworktree = {}\n", quoted(&self.root));
            fs::write(&config, format!("{written}{CONFIG}{worktree}"))?;
        }
        fs::create_dir_all(self.own.join("info"))?;
        fs::write(self.own.join(READY), RAW)?;
        Ok(())
    }

    pub(super) fn own(&self, name: &str) -> PathBuf {
        self.own.join(name)
    }

    fn command(&self, arguments: &[&str], index: &str, borrows: bool) -> Result<Command, GitError> {
        let mut command = Git::at(&self.root).prepared(arguments)?;
        command
            .env("GIT_DIR", &self.own)
            .env("GIT_WORK_TREE", &self.root)
            .env("GIT_INDEX_FILE", self.own.join(index))
            .envs(NOBODY);
        if borrows {
            command.env("GIT_ALTERNATE_OBJECT_DIRECTORIES", quoted(&self.theirs));
        }
        Ok(command)
    }

    pub(super) fn run(&self, arguments: &[&str], input: &[u8]) -> Result<Vec<u8>, GitError> {
        finished(self.command(arguments, INDEX, true)?, arguments, input)
    }

    pub(super) fn run_aside(&self, arguments: &[&str], input: &[u8]) -> Result<Vec<u8>, GitError> {
        let command = self.command(arguments, RETURN_INDEX, true)?;
        finished(command, arguments, input)
    }

    fn run_alone(&self, arguments: &[&str], input: &[u8]) -> Result<Vec<u8>, GitError> {
        finished(self.command(arguments, INDEX, false)?, arguments, input)
    }

    pub(super) fn known(&self) -> Result<Vec<String>, GitError> {
        Ok(listed(&self.run(&["ls-files", "-z"], &[])?))
    }

    pub(super) fn take_up(&self, taken: &[String], gone: &[String]) -> Result<(), GitError> {
        if !gone.is_empty() {
            let drop = ["update-index", "-z", "--force-remove", "--stdin"];
            self.run(&drop, &fed(gone))?;
        }
        let add = [
            "update-index",
            "-z",
            "--add",
            "--remove",
            "--replace",
            "--stdin",
        ];
        self.run(&add, &fed(taken))?;
        Ok(())
    }

    pub(super) fn tree(&self) -> Result<String, GitError> {
        Ok(text(&self.run(&["write-tree"], &[])?).trim().to_owned())
    }

    pub(super) fn head(&self) -> Option<String> {
        let head = ["rev-parse", "--verify", "--quiet", "HEAD"];
        Git::at(&self.root).text(&head).ok()
    }

    pub(super) fn stand_on_own_feet(
        &self,
        commit: &str,
        head: Option<&str>,
    ) -> Result<(), GitError> {
        let wanted = match head {
            Some(head) => format!("{commit}\n^{head}\n^{head}^{{tree}}\n"),
            None => format!("{commit}\n"),
        };
        let list = ["rev-list", "--objects", "--no-object-names", "--stdin"];
        let objects = self.run(&list, wanted.as_bytes())?;
        let check = ["cat-file", "--batch-check=%(objectname)"];
        let found = text(&self.run_alone(&check, &objects)?);
        let borrowed: String = found
            .lines()
            .filter_map(|line| line.strip_suffix(" missing"))
            .map(|object| format!("{object}\n"))
            .collect();
        if !borrowed.is_empty() {
            let pack = self.own("objects/pack/pack");
            let pack = pack.to_string_lossy();
            self.run(&["pack-objects", "-q", &pack], borrowed.as_bytes())?;
        }
        Ok(())
    }

    pub(super) fn differences(&self, from: &str, to: &str) -> Result<Vec<Change>, GitError> {
        let compare = [
            "diff-tree",
            "-r",
            "-z",
            "--no-renames",
            "--name-status",
            from,
            to,
        ];
        let mut parts = listed(&self.run(&compare, &[])?).into_iter();
        let mut changes = Vec::new();
        while let (Some(status), Some(path)) = (parts.next(), parts.next()) {
            changes.push(Change {
                path,
                is_gone: status == "D",
            });
        }
        Ok(changes)
    }

    pub(super) fn counted(&self, from: &str) -> Result<Vec<ProvenChange>, GitError> {
        self.counted_to(from, &self.tree()?)
    }

    pub(super) fn counted_to(&self, from: &str, to: &str) -> Result<Vec<ProvenChange>, GitError> {
        let count = [
            "diff-tree",
            "-r",
            "-z",
            "--no-renames",
            "--numstat",
            from,
            to,
        ];
        let found = listed(&self.run(&count, &[])?);
        let changes = found.iter().filter_map(|line| {
            let mut parts = line.splitn(3, '\t');
            let added = parts.next()?.trim().parse().unwrap_or_default();
            let removed = parts.next()?.parse().unwrap_or_default();
            Some(ProvenChange {
                path: parts.next()?.to_owned(),
                added,
                removed,
            })
        });
        Ok(changes.collect())
    }

    pub(super) fn start_anew(&self) -> Result<(), GitError> {
        match fs::remove_file(self.own(INDEX)) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error.into()),
            _ => Ok(()),
        }
    }

    pub(super) fn tidy(&self) -> Result<(), GitError> {
        self.run(&["prune", "--expire=now"], &[])?;
        match self.packs().len() > MOST_PACKED_FILES {
            true => self.pack_anew(),
            false => Ok(()),
        }
    }

    pub(super) fn pack_anew(&self) -> Result<(), GitError> {
        let packs = self.packs();
        let all = ["rev-list", "--objects", "--no-object-names", "--all"];
        let objects = self.run(&all, &[])?;
        let check = ["cat-file", "--batch-check=%(objectname)"];
        let found = text(&self.run_alone(&check, &objects)?);
        let own: String = found
            .lines()
            .filter(|line| !line.ends_with(" missing"))
            .map(|object| format!("{object}\n"))
            .collect();
        let pack = self.own("objects/pack/pack");
        let name = self.run(
            &["pack-objects", "-q", &pack.to_string_lossy()],
            own.as_bytes(),
        )?;
        let name = text(&name);
        for old in packs {
            if !old.to_string_lossy().contains(name.trim()) {
                fs::remove_file(old)?;
            }
        }
        Ok(())
    }

    fn packs(&self) -> Vec<PathBuf> {
        let entries = fs::read_dir(self.own("objects/pack")).into_iter().flatten();
        entries.flatten().map(|entry| entry.path()).collect()
    }

    pub(super) fn vanish(self) -> Result<(), GitError> {
        fs::remove_dir_all(&self.own)?;
        Ok(())
    }
}

pub(super) fn finished(
    mut command: Command,
    arguments: &[&str],
    input: &[u8],
) -> Result<Vec<u8>, GitError> {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let pipe = child.stdin.take();
    let mut heard = ChildOutput::of(&mut child);
    let deadline = Instant::now() + LIMIT;
    let status = thread::scope(|scope| {
        scope.spawn(move || {
            if let Some(mut pipe) = pipe {
                let _ = std::io::Write::write_all(&mut pipe, input);
            }
        });
        loop {
            if let Some(status) = child.try_wait()? {
                return Ok(Some(status));
            }
            if Instant::now() >= deadline {
                child.kill()?;
                child.wait()?;
                return Ok(None);
            }
            heard.listen(LOOK);
        }
    });
    let status = status.map_err(|error: std::io::Error| GitError::from(error))?;
    let Some(status) = status else {
        return Err(GitError::TimedOut(arguments.join(" ")));
    };
    let (printed, complained) = heard.rest();
    if status.success() {
        return Ok(printed);
    }
    Err(GitError::Command {
        args: arguments.iter().map(|it| (*it).to_owned()).collect(),
        stderr: text(&complained),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pipe_somebody_took_along_does_not_hold_a_point_for_ever() {
        let mut command = Command::new("/bin/sh");
        command.args(["-c", "cat; sleep 30 &"]);
        let input = "an hour of work\n".repeat(200_000).into_bytes();
        let begun = Instant::now();
        let said = finished(command, &["cat"], &input).unwrap();
        assert_eq!(said.len(), input.len());
        assert!(said == input, "nothing is lost");
        assert!(begun.elapsed() < Duration::from_secs(15));
    }
}
