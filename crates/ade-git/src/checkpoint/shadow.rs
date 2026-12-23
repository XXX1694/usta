use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use ade_core::{Checkpoint, ProvenChange};
use chrono::{DateTime, Utc};

use crate::error::GitError;
use crate::run::Git;

const FOLDER: &str = "usta/checkpoints";
const REFS: &str = "refs/usta";
const NOBODY: [(&str, &str); 4] = [
    ("GIT_AUTHOR_NAME", "Usta"),
    ("GIT_AUTHOR_EMAIL", "usta@example.invalid"),
    ("GIT_COMMITTER_NAME", "Usta"),
    ("GIT_COMMITTER_EMAIL", "usta@example.invalid"),
];
const LEFT_OUT: &str = "Left-Out: ";
const HEAD: &str = "Head: ";
const LOOSE_BEFORE_TIDYING: usize = 24;

pub(super) struct Change {
    pub(super) path: String,
    pub(super) is_gone: bool,
}

pub(super) struct Shadow {
    root: PathBuf,
    own: PathBuf,
    _alone: File,
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn listed(bytes: &[u8]) -> Vec<String> {
    bytes
        .split(|byte| *byte == 0)
        .filter(|path| !path.is_empty() && !path.ends_with(b"/"))
        .filter_map(|path| std::str::from_utf8(path).ok())
        .map(str::to_owned)
        .collect()
}

fn fed(paths: &[String]) -> Vec<u8> {
    let mut fed = Vec::new();
    for path in paths {
        fed.extend_from_slice(path.as_bytes());
        fed.push(0);
    }
    fed
}

impl Shadow {
    pub(super) fn existing(root: &Path, git_dir: &Path) -> Result<Option<Self>, GitError> {
        let own = git_dir.join(FOLDER);
        if !own.join("HEAD").is_file() {
            return Ok(None);
        }
        let alone = File::create(own.join("usta.lock"))?;
        alone.lock()?;
        Ok(Some(Self {
            root: root.to_path_buf(),
            own,
            _alone: alone,
        }))
    }

    pub(super) fn open(root: &Path, git_dir: &Path, common: &Path) -> Result<Self, GitError> {
        let own = git_dir.join(FOLDER);
        fs::create_dir_all(&own)?;
        let alone = File::create(own.join("usta.lock"))?;
        alone.lock()?;
        let shadow = Self {
            root: root.to_path_buf(),
            own,
            _alone: alone,
        };
        if !shadow.own.join("HEAD").is_file() {
            shadow.begin(git_dir, common)?;
        }
        let exclude = fs::read(common.join("info/exclude")).unwrap_or_default();
        fs::create_dir_all(shadow.own.join("info"))?;
        fs::write(shadow.own.join("info/exclude"), exclude)?;
        Ok(shadow)
    }

    fn begin(&self, git_dir: &Path, common: &Path) -> Result<(), GitError> {
        let format = Git::at(&self.root).text(&["rev-parse", "--show-object-format"])?;
        let format = format!("--object-format={format}");
        let own = self.own.to_string_lossy().into_owned();
        Git::at(&self.root).run(&["init", "--quiet", "--bare", "--template=", &format, &own])?;
        let config = format!(
            "[include]\n\tpath = {}\n[core]\n\tbare = false\n\tworktree = {}\n\
             \thooksPath = /dev/null\n\tfsmonitor = false\n\tsplitIndex = false\n\
             \tlogAllRefUpdates = false\n[gc]\n\tauto = 0\n[index]\n\tsparse = false\n",
            quoted(&common.join("config")),
            quoted(&self.root),
        );
        let written = fs::read_to_string(self.own.join("config"))?;
        fs::write(self.own.join("config"), format!("{written}{config}"))?;
        let objects = self.own.join("objects/info");
        fs::create_dir_all(&objects)?;
        let theirs = common.join("objects");
        fs::write(
            objects.join("alternates"),
            format!("{}\n", theirs.display()),
        )?;
        if fs::copy(git_dir.join("index"), self.own.join("index")).is_ok()
            && self
                .run(&["ls-files", "--error-unmatch", "--", ":/"], &[])
                .is_err()
            && self.run(&["ls-files", "-z"], &[]).is_err()
        {
            fs::remove_file(self.own.join("index"))?;
        }
        Ok(())
    }

    fn command(&self, arguments: &[&str]) -> Command {
        let mut command = Git::at(&self.root).prepared(arguments);
        command
            .env("GIT_DIR", &self.own)
            .env("GIT_WORK_TREE", &self.root)
            .env("GIT_INDEX_FILE", self.own.join("index"))
            .envs(NOBODY);
        command
    }

    fn run(&self, arguments: &[&str], input: &[u8]) -> Result<Vec<u8>, GitError> {
        let mut child = self
            .command(arguments)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let pipe = child.stdin.take();
        let output = std::thread::scope(|scope| {
            scope.spawn(move || {
                if let Some(mut pipe) = pipe {
                    let _ = std::io::Write::write_all(&mut pipe, input);
                }
            });
            child.wait_with_output()
        })?;
        if output.status.success() {
            return Ok(output.stdout);
        }
        Err(GitError::Command {
            args: arguments.iter().map(|it| (*it).to_owned()).collect(),
            stderr: text(&output.stderr),
        })
    }

    pub(super) fn changed(&self) -> Result<Vec<String>, GitError> {
        let others = ["ls-files", "-z", "--others", "--exclude-standard"];
        let mut changed = listed(&self.run(&others, &[])?);
        changed.extend(listed(&self.run(&["ls-files", "-z", "--modified"], &[])?));
        changed.sort_unstable();
        changed.dedup();
        Ok(changed)
    }

    pub(super) fn take_up(&self, taken: &[String], left_out: &[String]) -> Result<(), GitError> {
        let add = [
            "update-index",
            "-z",
            "--add",
            "--remove",
            "--replace",
            "--stdin",
        ];
        self.run(&add, &fed(taken))?;
        let drop = ["update-index", "-z", "--force-remove", "--stdin"];
        self.run(&drop, &fed(left_out))?;
        Ok(())
    }

    fn name(session: &str, id: &str) -> String {
        format!("{REFS}/{session}/{id}")
    }

    pub(super) fn commit(&self, session: &str, id: &str) -> Result<String, GitError> {
        if id.is_empty() || !id.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(GitError::InvalidName(id.to_owned()));
        }
        let name = Self::name(session, id);
        let found = self.run(&["rev-parse", "--verify", "--quiet", &name], &[]);
        let commit = found.map_err(|_| GitError::InvalidName(id.to_owned()))?;
        Ok(text(&commit).trim().to_owned())
    }

    pub(super) fn free_id(&self, session: &str, from: u64) -> Result<String, GitError> {
        let newest = self.kept(session)?.into_iter().next_back();
        let newest = newest.and_then(|kept| kept.id.parse::<u64>().ok());
        Ok(newest
            .map_or(from, |newest| from.max(newest + 1))
            .to_string())
    }

    pub(super) fn keep(
        &self,
        session: &str,
        id: &str,
        note: &str,
        left_out: &[String],
    ) -> Result<Checkpoint, GitError> {
        let tree = text(&self.run(&["write-tree"], &[])?).trim().to_owned();
        let head = Git::at(&self.root).text(&["rev-parse", "--verify", "--quiet", "HEAD"]);
        let mut message = format!("{note}\n\n");
        if let Ok(head) = head {
            message.push_str(&format!("{HEAD}{head}\n"));
        }
        for path in left_out {
            message.push_str(&format!("{LEFT_OUT}{}\n", path.escape_default()));
        }
        let commit = self.run(&["commit-tree", &tree], message.as_bytes())?;
        let commit = text(&commit).trim().to_owned();
        self.run(&["update-ref", &Self::name(session, id), &commit], &[])?;
        Ok(Checkpoint {
            id: id.to_owned(),
            note: note.to_owned(),
            taken_at: moment(id),
            left_out: left_out.to_vec(),
        })
    }

    pub(super) fn kept(&self, session: &str) -> Result<Vec<Checkpoint>, GitError> {
        let format = "--format=%(refname:lstrip=3)%00%(contents)%00%00";
        let names = format!("{REFS}/{session}/");
        let found = text(&self.run(&["for-each-ref", "--sort=refname", format, &names], &[])?);
        let mut kept: Vec<Checkpoint> = found
            .split("\0\0")
            .filter_map(|entry| entry.trim_start_matches('\n').split_once('\0'))
            .map(|(id, message)| Checkpoint {
                id: id.to_owned(),
                note: message.lines().next().unwrap_or_default().to_owned(),
                taken_at: moment(id),
                left_out: message
                    .lines()
                    .filter_map(|line| line.strip_prefix(LEFT_OUT))
                    .map(str::to_owned)
                    .collect(),
            })
            .collect();
        kept.sort_by_key(|kept| kept.id.parse::<u64>().unwrap_or_default());
        Ok(kept)
    }

    pub(super) fn head_of(&self, commit: &str) -> Result<Option<String>, GitError> {
        let message = text(&self.run(&["show", "--no-patch", "--format=%B", commit], &[])?);
        let head = message.lines().find_map(|line| line.strip_prefix(HEAD));
        Ok(head.map(str::to_owned))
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
        let found = self.run(&compare, &[])?;
        let mut parts = found
            .split(|byte| *byte == 0)
            .filter(|part| !part.is_empty());
        let mut changes = Vec::new();
        while let (Some(status), Some(path)) = (parts.next(), parts.next()) {
            changes.push(Change {
                path: text(path),
                is_gone: status == b"D",
            });
        }
        Ok(changes)
    }

    pub(super) fn counted(&self, from: &str) -> Result<Vec<ProvenChange>, GitError> {
        let tree = text(&self.run(&["write-tree"], &[])?).trim().to_owned();
        let count = [
            "diff-tree",
            "-r",
            "-z",
            "--no-renames",
            "--numstat",
            from,
            &tree,
        ];
        let found = text(&self.run(&count, &[])?);
        let changes = found.split('\0').filter_map(|line| {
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

    pub(super) fn write_files(&self, commit: &str, paths: &[String]) -> Result<(), GitError> {
        self.run(&["read-tree", commit], &[])?;
        let write = ["checkout-index", "--force", "--index", "-z", "--stdin"];
        self.run(&write, &fed(paths))?;
        Ok(())
    }

    pub(super) fn sweep(
        &self,
        session: &str,
        most: usize,
        oldest: DateTime<Utc>,
    ) -> Result<(), GitError> {
        let mine = self.kept(session)?;
        let extra = mine.len().saturating_sub(most);
        let mut gone: Vec<String> = mine[..extra]
            .iter()
            .map(|kept| Self::name(session, &kept.id))
            .collect();
        let all = text(&self.run(&["for-each-ref", "--format=%(refname)", REFS], &[])?);
        for name in all.lines() {
            let id = name.rsplit('/').next().unwrap_or_default();
            if moment(id) < oldest && !gone.iter().any(|known| known == name) {
                gone.push(name.to_owned());
            }
        }
        self.drop_refs(&gone)
    }

    pub(super) fn drop_all(&self, session: &str) -> Result<(), GitError> {
        let kept = self.kept(session)?;
        let names: Vec<String> = kept
            .iter()
            .map(|kept| Self::name(session, &kept.id))
            .collect();
        self.drop_refs(&names)
    }

    fn drop_refs(&self, names: &[String]) -> Result<(), GitError> {
        if names.is_empty() {
            return Ok(());
        }
        let orders: String = names
            .iter()
            .map(|name| format!("delete {name}\n"))
            .collect();
        self.run(&["update-ref", "--stdin"], orders.as_bytes())?;
        if self.loose() >= LOOSE_BEFORE_TIDYING {
            self.run(&["repack", "-a", "-d", "-l", "-q"], &[])?;
        }
        self.run(&["prune", "--expire=now"], &[])?;
        Ok(())
    }

    fn loose(&self) -> usize {
        fs::read_dir(self.own.join("objects/17")).map_or(0, Iterator::count)
    }
}

fn moment(id: &str) -> DateTime<Utc> {
    id.parse()
        .ok()
        .and_then(DateTime::from_timestamp_millis)
        .unwrap_or_default()
}

fn quoted(path: &Path) -> String {
    let path = path.to_string_lossy();
    format!("\"{}\"", path.replace('\\', "\\\\").replace('"', "\\\""))
}
