use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use ade_git::{
    Checkpoints, GitError, begin, changes, compare_url, default_branch, files_of, free_branch,
    has_commits, has_origin, home_page, ignored_among, ignored_directories, is_repository,
    origin_address, read_log, secrets_ignored, secrets_of, secrets_unkept, snapshot, stands_at,
    stays_in_the_project, subjects_since, to_commit, trust, under_way, untrusted_commands, watch,
};

use crate::script::script;
use crate::support::{Repo, git, write};

const ATTRIBUTES: &str = "* filter=x diff=x merge=x\n";
const LONG_ENOUGH: &str = "one\ntwo\nthree\nfour\nfive\nsix\nseven\neight\n";
const LONG_AGO: SystemTime = SystemTime::UNIX_EPOCH;
const NOWHERE: &str = "ssh://git@127.0.0.1:1/shop.git";

type Read = fn(&Path);

const READS: [(&str, Read); 22] = [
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

struct Stranger {
    repo: Repo,
    opened: PathBuf,
    mark: PathBuf,
}

impl Stranger {
    fn new() -> Self {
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

    fn touch(&self) -> String {
        format!("touch '{}'", self.mark.display())
    }

    fn set(self, key: &str, value: impl Fn(&Self) -> String) -> Self {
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

    fn edits_a_file_without_a_change_of_its_length(&self) {
        self.repo.write("a.txt", "six\n");
        let file = File::options().write(true).open(self.repo.path("a.txt"));
        file.unwrap().set_modified(LONG_AGO).unwrap();
    }

    fn ran(&self) -> bool {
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

struct Case {
    config: &'static str,
    asks_about: Option<&'static str>,
    made: Made,
}

fn asked(config: &'static str, asks_about: &'static str, made: Made) -> Case {
    Case {
        config,
        asks_about: Some(asks_about),
        made,
    }
}

fn never_started(config: &'static str, made: Made) -> Case {
    Case {
        config,
        asks_about: None,
        made,
    }
}

fn seen_from_a_linked_worktree() -> Stranger {
    let mut stranger = Stranger::new();
    stranger.opened = stranger.repo.worktree("linked", "side");
    stranger
}

fn commands_git_gets_from_a_folder() -> Vec<Case> {
    vec![
        asked("filter clean", "filter.x.clean", || {
            Stranger::new().set("filter.x.clean", cat)
        }),
        asked("filter smudge", "filter.x.smudge", || {
            Stranger::new().set("filter.x.smudge", cat)
        }),
        asked("filter process", "filter.x.process", || {
            Stranger::new().set("filter.x.process", fails)
        }),
        asked("ssh command", "core.sshcommand", || {
            Stranger::new().set("core.sshCommand", fails)
        }),
        asked("credential helper", "credential.helper", || {
            Stranger::new().set("credential.helper", |it| format!("!{}", it.touch()))
        }),
        asked("merge driver", "merge.x.driver", || {
            Stranger::new().set("merge.x.driver", fails)
        }),
        asked("alternate refs", "core.alternaterefscommand", || {
            Stranger::new().set("core.alternateRefsCommand", Stranger::touch)
        }),
        asked("hooks path", "core.hookspath", || {
            let stranger = Stranger::new();
            stranger.hooks_in(&stranger.repo.base.join("hooks"));
            stranger.set("core.hooksPath", |_| "../hooks".to_owned())
        }),
        asked("include", "filter.x.clean", || {
            Stranger::new().included("include")
        }),
        asked("include for an address", "filter.x.clean", || {
            Stranger::new()
                .included("includeIf \"hasconfig:remote.*.url:ssh://git@127.0.0.1:1/**\"")
        }),
        asked("config of the worktree", "filter.x.clean", || {
            let stranger = Stranger::new().set("extensions.worktreeConfig", |_| "true".to_owned());
            let clean = cat(&stranger);
            let set = ["config", "--worktree", "filter.x.clean", &clean];
            stranger.repo.git(&set);
            stranger
        }),
        asked("filter of a module", "filter.x.clean", || {
            Stranger::new()
                .with_a_module()
                .in_the_module("filter.x.clean", cat)
        }),
        asked("filter from a linked worktree", "filter.x.clean", || {
            seen_from_a_linked_worktree().set("filter.x.clean", cat)
        }),
        never_started("fsmonitor", || Stranger::new().set("core.fsmonitor", fails)),
        never_started("fsmonitor of a module", || {
            Stranger::new()
                .with_a_module()
                .in_the_module("core.fsmonitor", fails)
        }),
        never_started("fsmonitor from a linked worktree", || {
            seen_from_a_linked_worktree().set("core.fsmonitor", fails)
        }),
        never_started("diff command", || {
            Stranger::new().set("diff.x.command", Stranger::touch)
        }),
        never_started("diff external", || {
            Stranger::new().set("diff.external", Stranger::touch)
        }),
        never_started("diff textconv", || {
            Stranger::new().set("diff.x.textconv", cat)
        }),
        never_started("pager", || Stranger::new().set("core.pager", cat)),
        never_started("editor", || {
            Stranger::new().set("core.editor", Stranger::touch)
        }),
        never_started("hooks in the folder", || {
            let stranger = Stranger::new();
            stranger.hooks_in(&stranger.repo.path(".git/hooks"));
            stranger
        }),
    ]
}

fn reads_that_ran(stranger: &Stranger) -> Vec<&'static str> {
    stranger.ran();
    let mut ran = Vec::new();
    for (name, read) in READS {
        let edit = format!("for {name}\n");
        write(&stranger.opened, "a.txt", edit.as_bytes());
        read(&stranger.opened);
        if stranger.ran() {
            ran.push(name);
        }
    }
    ran
}

#[test]
fn a_folder_of_a_stranger_runs_nothing_while_it_is_looked_at() {
    for case in commands_git_gets_from_a_folder() {
        let stranger = (case.made)();
        let ran = reads_that_ran(&stranger);
        assert!(ran.is_empty(), "{} ran in {ran:?}", case.config);
        let asks = untrusted_commands(&stranger.opened);
        let names: Vec<&str> = asks.iter().map(|command| command.name.as_str()).collect();
        let expected: Vec<&str> = case.asks_about.into_iter().collect();
        assert_eq!(names, expected, "{}", case.config);
        let is_read = snapshot(&stranger.opened).is_ok();
        assert_eq!(is_read, case.asks_about.is_none(), "{}", case.config);
    }
}

#[test]
fn git_works_as_before_after_a_yes() {
    let stranger = Stranger::new().set("filter.x.clean", cat);
    let refused = snapshot(&stranger.opened).unwrap_err();
    assert!(matches!(refused, GitError::Untrusted(_)), "{refused}");
    assert!(!stranger.ran());

    let asks = untrusted_commands(&stranger.opened);
    assert_eq!(asks[0].runs, cat(&stranger));
    trust(&stranger.opened, &asks).unwrap();

    stranger.edits_a_file_without_a_change_of_its_length();
    assert!(untrusted_commands(&stranger.opened).is_empty());
    assert!(!snapshot(&stranger.opened).unwrap().is_clean());
    assert!(stranger.ran(), "the person agreed to it");
    let linked = stranger.repo.worktree("linked", "side");
    assert!(
        snapshot(&linked).is_ok(),
        "one answer for all its worktrees"
    );
}

#[test]
fn another_command_is_asked_about_again() {
    let stranger = Stranger::new().set("filter.x.clean", |_| "cat".to_owned());
    trust(&stranger.opened, &untrusted_commands(&stranger.opened)).unwrap();
    assert!(snapshot(&stranger.opened).is_ok());

    let stranger = stranger.set("filter.x.clean", cat);
    let asks = untrusted_commands(&stranger.opened);
    assert_eq!(asks.len(), 1);
    assert_eq!(asks[0].runs, cat(&stranger));
    assert!(snapshot(&stranger.opened).is_err());
    assert!(!stranger.ran());

    let stranger = stranger.set("filter.x.clean", |_| "cat".to_owned());
    assert!(
        snapshot(&stranger.opened).is_ok(),
        "the first yes still counts"
    );
}

#[test]
fn a_yes_for_one_folder_is_no_yes_for_another() {
    let one = Stranger::new().set("filter.x.clean", |_| "cat".to_owned());
    let other = Stranger::new().set("filter.x.clean", |_| "cat".to_owned());
    trust(&one.opened, &untrusted_commands(&one.opened)).unwrap();
    assert_eq!(untrusted_commands(&other.opened).len(), 1);
}

#[test]
fn a_module_that_comes_later_is_looked_into() {
    let stranger = Stranger::new();
    assert!(snapshot(&stranger.opened).is_ok());
    let stranger = stranger.with_a_module();
    assert!(snapshot(&stranger.opened).is_ok());
    let stranger = stranger.in_the_module("filter.x.clean", cat);
    let asks = untrusted_commands(&stranger.opened);
    assert_eq!(asks[0].module, "module");
    assert!(snapshot(&stranger.opened).is_err());
    assert!(!stranger.ran());
}

#[test]
fn an_index_nobody_can_read_closes_git_and_not_the_history() {
    let stranger = Stranger::new();
    fs::write(stranger.repo.path(".git/index"), "no index").unwrap();
    let listed = files_of(&stranger.opened).unwrap_err();
    assert!(matches!(listed, GitError::Unreadable(_)), "{listed}");
    assert!(snapshot(&stranger.opened).is_err());
    assert_eq!(
        default_branch(&stranger.opened).unwrap(),
        Some("main".to_owned())
    );
    assert!(read_log(&stranger.opened, |_| ()).is_ok());
}

#[test]
fn secrets_stay_covered_while_git_is_closed() {
    let stranger = Stranger::new().set("filter.x.clean", cat);
    stranger
        .repo
        .write("web/.env", "TOKEN=a-long-secret-of-the-web\n");
    let known = secrets_of(&stranger.opened);
    let covered = known.veiled("TOKEN=a-long-secret-of-the-web").unwrap();
    assert!(!covered.contains("a-long-secret"), "{covered}");
    let unkept = secrets_unkept(&stranger.opened).unwrap();
    assert_eq!(unkept.new, ["web/.env"]);
    assert!(!stranger.ran());
}

#[test]
fn a_folder_of_a_stranger_is_still_a_repository() {
    let stranger = Stranger::new().set("filter.x.clean", cat);
    assert!(is_repository(&stranger.opened) && has_commits(&stranger.opened));
    begin(&stranger.opened).unwrap();
    assert_eq!(untrusted_commands(&stranger.opened).len(), 1);
    assert!(!stranger.ran());
}
