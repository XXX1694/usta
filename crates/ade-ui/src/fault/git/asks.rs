use ade_git::Halfway;

use std::path::Path;

pub(super) const MOVE_TO_A_BRANCH: &str = "The server refused my push because this branch is protected. Move my unpushed commits to a new branch with a fitting name and leave this branch as it is on the server. Do not force anything.";
pub(super) const FOLLOW_THE_SERVER: &str = "The server refused my push. Run the push again to read its answer, tell me what its rule asks for, and change the unpushed commits so that it takes them. Do not force anything.";
pub(super) const TAKE_OUT_THE_LARGE: &str = "The server refused my push because a file in the unpushed commits is too large. Find it, take it out of those commits, keep it on the disk and in .gitignore. Do not touch commits that are pushed already.";
pub(super) const TAKE_OUT_THE_SECRET: &str = "The server refused my push because the unpushed commits hold a secret. Find it without printing it, take it out of those commits, move it to a file that git ignores and tell me which key to renew. Do not touch commits that are pushed already.";
pub(super) const REPAIR_THE_CHECK: &str = "The commit was stopped by a git hook of this project. Run the hook, read what it says, repair the cause and tell me what you changed. Do not skip the hook and do not commit.";
pub(super) const REPAIR_THE_PUSH_CHECK: &str = "The push was stopped by the pre-push hook of this project. Run the hook, read what it says, repair the cause and tell me what you changed. Do not skip the hook and do not push.";
pub(super) const FIND_WHAT_HANGS: &str = "A git merge in this project did not end in ten minutes, so it was stopped and taken back. Find out what hangs, a git hook or the signing of commits, and tell me. Change nothing yet.";
pub(super) const FINISH_OURS: &str = "Usta began a merge. A check of the project stopped it, and somebody changed files in the same folder meanwhile, so the merge still stands. Look at git status there, tell me what each side changed, repair what the check found and finish the merge so that both sides and the other changes keep their meaning. Throw nothing away and do not push.";
pub(super) const TELL_WHAT_IS_LEFT: &str = "Usta merged commits while somebody else worked in the same folder. Look at git status and at the last commits there, and tell me in plain words what of the merge is in place, what is missing, and what somebody else did meanwhile. Change nothing yet.";
pub(super) const FINISH_IT: &str = "Look at git status and tell me in plain words what is left. Then finish it so that both sides keep their meaning, and run the checks. Throw nothing away and do not push.";
pub(crate) const RESOLVE_THE_MERGE: &str = "There are unresolved merge conflicts in this folder. Bring both sides together so that both changes keep their meaning, then run the checks and tell me what you decided.";
pub(super) const MAKE_A_BRANCH: &str = "HEAD is detached here. Make a branch with a fitting name from this commit and switch to it, keep all uncommitted changes.";
pub(super) const EXPLAIN_GIT: &str = "A git command failed in this project. Look at git status and at what is unusual in this repository, tell me in plain words what is wrong and what you suggest. Change nothing yet.";

pub(super) fn there(words: &str, root: &Path) -> String {
    format!("{words} The folder is {}", root.display())
}
pub(in crate::fault) const INSTALL: &str =
    "The app of this project does not start because its packages are not installed. Install them.";
pub(in crate::fault) const REPAIR: &str = "The app of this project stops right after it starts. Start it, read what it prints, repair the cause and tell me what it was.";

pub(super) fn to_finish(begun: Halfway) -> String {
    format!("A {begun} is under way in this folder and not finished. {FINISH_IT}")
}

pub(in crate::fault) fn whose_port(port: Option<u16>) -> String {
    let door = port.map_or("Its port".to_owned(), |port| format!("Port {port}"));
    format!(
        "{door} is taken, so the app of this project does not start. Find out which program listens there and tell me. Stop it only after I say so."
    )
}

pub(in crate::fault) fn to_bring(tool: &str) -> String {
    format!(
        "The app of this project needs {tool}, and it is not on this Mac. Tell me the usual way to install it and wait for my yes before you do it."
    )
}

pub(in crate::fault) fn to_look_for(tool: &str) -> String {
    format!(
        "The app of this project stops because {tool} was not found. Find out if it comes with the packages of the project or is a program of its own, and tell me. Wait for my yes before you install anything."
    )
}

pub(in crate::fault) fn to_resolve(theirs: &str, files: &[String]) -> String {
    format!(
        "Merge {theirs} into this branch and resolve the conflicts in {}, so that both changes keep their meaning. Then run the checks and commit.",
        files.join(", ")
    )
}
