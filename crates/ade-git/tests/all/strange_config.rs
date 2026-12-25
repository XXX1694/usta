use std::fs;
use std::path::{Path, PathBuf};

use ade_git::{
    Checkpoints, changes, compare_url, default_branch, files_of, free_branch, has_commits,
    has_origin, home_page, ignored_among, ignored_directories, is_repository, origin_address,
    read_log, secrets_ignored, secrets_of, secrets_unkept, snapshot, stands_at,
    stays_in_the_project, subjects_since, to_commit, under_way, watch,
};

use crate::script::script;
use crate::support::{Repo, git, write};

const ATTRIBUTES: &str = "* filter=x diff=x merge=x\n";
const LONG_ENOUGH: &str = "one\ntwo\nthree\nfour\nfive\nsix\nseven\neight\n";
const NOWHERE: &str = "ssh://git@127.0.0.1:1/shop.git";

type Read = fn(&Path);

pub(crate) const READS: [(&str, Read); 22] = [
    ("is_repository", |at| assert!(is_repository(at))),
    ("has_commits", |at| assert!(has_commits(at))),
    ("snapshot", |at| drop(snapshot(at))),
    ("changes", |at| drop(changes(at))),
    ("default_branch", |at| drop(default_branch(at))),
    ("free_branch", |at| drop(free_branch(at, "usta/a"))),
    ("origin_address", |at| drop(origin_address(at))),
    ("home_page", |at| drop((home_page(at), has_origin(at)))),
    ("compare_url", |at| drop(compare_url(at, "main"))),
    ("under_way", |at| assert_eq!(under_way(at), None)),
    ("watch", |at| drop(watch(at, || ()))),
    ("ignored_directories", |at| drop(ignored_directories(at))),
    ("files_of", |at| drop(files_of(at))),
    ("ignored_among", |at| {
        drop(ignored_among(at, &["a.txt".to_owned()]));
    }),
    ("stays_in_the_project", |at| drop(stays_in_the_project(at))),
    ("secrets_of", |at| drop(secrets_of(at))),
    ("secrets_ignored", |at| drop(secrets_ignored(at))),
    ("secrets_unkept", |at| drop(secrets_unkept(at))),
    ("read_log", |at| {
        drop((read_log(at, |_| ()), stands_at(at)));
    }),
    ("subjects_since", |at| {
        drop(subjects_since(at, "HEAD~1", 9));
    }),
    ("to_commit", |at| drop(to_commit(at))),
    ("checkpoints", |at| {
        drop(Checkpoints::of(at, "one").and_then(|points| points.take("before")));
    }),
];

pub(crate) struct Stranger {
    pub(crate) repo: Repo,
    pub(crate) opened: PathBuf,
    pub(crate) mark: PathBuf,
}

impl Stranger {
    pub(crate) fn new() -> Self {
        let repo = Repo::empty();
        repo.write(".gitattributes", ATTRIBUTES);
        repo.write("a.txt", "one\n");
        repo.write("long.txt", LONG_ENOUGH);
        repo.commit_all("first");
        repo.write("a.txt", "two\n");
        repo.commit_all("second");
        repo.git(&["remote", "add", "origin", NOWHERE]);
        repo.git(&["mv", "long.txt", "renamed.txt"]);
        repo.write("renamed.txt", &LONG_ENOUGH.replace("eight", "nine"));
        repo.git(&["add", "-A"]);
        repo.write("a.txt", "three\n");
        repo.write("new.txt", "new\n");
        Self {
            opened: repo.root.clone(),
            mark: repo.base.join("the command ran"),
            repo,
        }
    }

    pub(crate) fn touch(&self) -> String {
        format!("touch '{}'", self.mark.display())
    }

    pub(crate) fn set(self, key: &str, value: impl Fn(&Self) -> String) -> Self {
        let value = value(&self);
        self.repo.git(&["config", key, &value]);
        self
    }

    fn hooks_in(&self, folder: &Path) {
        for hook in [
            "post-index-change",
            "reference-transaction",
            "post-checkout",
            "pre-commit",
        ] {
            script(&folder.join(hook), &self.touch());
        }
    }

    fn included(self, header: &str) -> Self {
        let told = format!("[filter \"x\"]\n\tclean = {}; cat\n", self.touch());
        fs::write(self.repo.root.join("team.gitconfig"), told).unwrap();
        let config = self.repo.path(".git/config");
        let known = fs::read_to_string(&config).unwrap();
        fs::write(
            &config,
            format!("{known}[{header}]\n\tpath = ../team.gitconfig\n"),
        )
        .unwrap();
        self
    }

    fn with_a_module(self) -> Self {
        let module = self.repo.base.join("module");
        fs::create_dir(&module).unwrap();
        git(&module, &["init", "--quiet"]);
        write(&module, ".gitattributes", ATTRIBUTES.as_bytes());
        write(&module, "m.txt", b"one\n");
        git(&module, &["add", "-A"]);
        git(&module, &["commit", "--quiet", "-m", "first"]);
        let allowed = ["-c", "protocol.file.allow=always", "submodule", "--quiet"];
        let from = module.to_str().unwrap();
        self.repo
            .git(&[&allowed[..], &["add", from, "module"]].concat());
        write(&self.repo.path("module"), "m.txt", b"two\n");
        self
    }

    fn in_the_module(self, key: &str, value: impl Fn(&Self) -> String) -> Self {
        let value = value(&self);
        git(&self.repo.path("module"), &["config", key, &value]);
        self
    }

    pub(crate) fn ran(&self) -> bool {
        fs::remove_file(&self.mark).is_ok()
    }
}

fn cat(stranger: &Stranger) -> String {
    format!("{}; cat", stranger.touch())
}

fn fails(stranger: &Stranger) -> String {
    format!("{}; false", stranger.touch())
}

type Made = fn() -> Stranger;

pub(crate) const STRANGE: [(&str, Made); 22] = [
    ("filter clean", || {
        Stranger::new().set("filter.x.clean", cat)
    }),
    ("filter smudge", || {
        Stranger::new().set("filter.x.smudge", cat)
    }),
    ("filter process", || {
        Stranger::new().set("filter.x.process", fails)
    }),
    ("fsmonitor", || Stranger::new().set("core.fsmonitor", fails)),
    ("ssh command", || {
        Stranger::new().set("core.sshCommand", fails)
    }),
    ("diff command", || {
        Stranger::new().set("diff.x.command", Stranger::touch)
    }),
    ("diff external", || {
        Stranger::new().set("diff.external", Stranger::touch)
    }),
    ("diff textconv", || {
        Stranger::new().set("diff.x.textconv", cat)
    }),
    ("pager", || Stranger::new().set("core.pager", cat)),
    ("editor", || {
        Stranger::new().set("core.editor", Stranger::touch)
    }),
    ("credential helper", || {
        Stranger::new().set("credential.helper", |it| format!("!{}", it.touch()))
    }),
    ("merge driver", || {
        Stranger::new().set("merge.x.driver", fails)
    }),
    ("alternate refs", || {
        Stranger::new().set("core.alternateRefsCommand", Stranger::touch)
    }),
    ("hooks in the folder", || {
        let stranger = Stranger::new();
        stranger.hooks_in(&stranger.repo.path(".git/hooks"));
        stranger
    }),
    ("hooks path", || {
        let stranger = Stranger::new();
        stranger.hooks_in(&stranger.repo.base.join("hooks"));
        stranger.set("core.hooksPath", |_| "../hooks".to_owned())
    }),
    ("include", || Stranger::new().included("include")),
    ("include for an address", || {
        Stranger::new().included("includeIf \"hasconfig:remote.*.url:ssh://git@127.0.0.1:1/**\"")
    }),
    ("config of the worktree", || {
        let stranger = Stranger::new().set("extensions.worktreeConfig", |_| "true".to_owned());
        let clean = cat(&stranger);
        let set = ["config", "--worktree", "filter.x.clean", &clean];
        stranger.repo.git(&set);
        stranger
    }),
    ("filter of a module", || {
        Stranger::new()
            .with_a_module()
            .in_the_module("filter.x.clean", cat)
    }),
    ("fsmonitor of a module", || {
        Stranger::new()
            .with_a_module()
            .in_the_module("core.fsmonitor", fails)
    }),
    ("filter seen from a linked worktree", || {
        let mut stranger = Stranger::new();
        stranger.opened = stranger.repo.worktree("linked", "side");
        write(&stranger.opened, "a.txt", b"four\n");
        stranger.set("filter.x.clean", cat)
    }),
    ("fsmonitor seen from a linked worktree", || {
        let mut stranger = Stranger::new();
        stranger.opened = stranger.repo.worktree("linked", "side");
        write(&stranger.opened, "a.txt", b"four\n");
        stranger.set("core.fsmonitor", fails)
    }),
];

#[test]
fn a_folder_of_a_stranger_runs_nothing_while_it_is_looked_at() {
    let mut ran = Vec::new();
    for (config, make) in STRANGE {
        let stranger = make();
        stranger.ran();
        for (name, read) in READS {
            write(
                &stranger.opened,
                "a.txt",
                format!("for {name}\n").as_bytes(),
            );
            read(&stranger.opened);
            if stranger.ran() {
                ran.push(format!("{config}: {name}"));
            }
        }
    }
    assert!(ran.is_empty(), "these ran a command:\n{}", ran.join("\n"));
}
