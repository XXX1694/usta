use std::path::PathBuf;

use ade_ui::Shell;
use ade_ui::cockpit::GitAction;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use super::open;
use super::repo::{commit_all, git, write};
use super::review::{Desk, desk};

pub fn origin(desk: &Desk) -> PathBuf {
    let origin = desk.repo.base.join("origin.git");
    let address = origin.to_str().unwrap();
    git(&desk.repo.base, &["init", "--quiet", "--bare", address]);
    origin
}

pub fn shared(desk: &Desk) -> PathBuf {
    let origin = origin(desk);
    let address = origin.to_str().unwrap();
    desk.repo.git(&["remote", "add", "origin", address]);
    desk.repo
        .git(&["push", "--quiet", "--set-upstream", "origin", "main"]);
    origin
}

pub fn a_colleague_pushes(desk: &Desk, file: &str, text: &str) {
    let other = desk.repo.base.join("colleague");
    let origin = desk.repo.base.join("origin.git");
    git(
        &desk.repo.base,
        &[
            "clone",
            "--quiet",
            origin.to_str().unwrap(),
            other.to_str().unwrap(),
        ],
    );
    write(&other, file, text);
    commit_all(&other, "from a colleague");
    git(&other, &["push", "--quiet", "origin", "main"]);
}

pub fn tips(desk: &Desk) -> (String, String) {
    let there = desk.repo.base.join("origin.git");
    let mine = desk.repo.git(&["rev-parse", "HEAD"]);
    (mine, git(&there, &["rev-parse", "refs/heads/main"]))
}

pub fn push(desk: &Desk, cx: &mut VisualTestContext) {
    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.git_act(desk.session, GitAction::Push, cx)
    });
    desk.wait_for_git(cx);
}

pub fn started(cx: &mut TestAppContext) -> (Desk, Entity<Shell>, &mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    (desk, shell, cx)
}
