use ade_git::{Brought, Committed, GitError, Reverted};
use ade_words as say;

use super::{Done, GitAction};
use crate::cockpit::GitView;
use crate::fault::{
    Doing, Fault, about_an_address, about_conflict, about_git, about_worktree, leads_nowhere,
};

const FALLBACK_BASE: &str = "main";
const HEAD: &str = "HEAD";

pub(super) fn perform(
    doing: &Doing,
    action: GitAction,
    seen: &GitView,
) -> Result<Done, Box<Fault>> {
    let doing = &Doing {
        action: Some(action.clone()),
        ..doing.clone()
    };
    let root = doing.root.as_path();
    let stopped = |error: GitError| Box::new(about_git(&error, doing));
    let quiet = |()| Done::default();
    let kept = |said: &str, reverted: Reverted| Done {
        note: Some(said.to_owned()),
        undo: Some(reverted),
        ..Done::default()
    };
    match action {
        GitAction::Stage(path) => ade_git::stage(root, &path).map(quiet).map_err(stopped),
        GitAction::Unstage(path) => ade_git::unstage(root, &path).map(quiet).map_err(stopped),
        GitAction::RevertHunk { file, hunk } => ade_git::revert_hunk(root, &file, hunk)
            .map(|reverted| kept(say::cockpit::change_discarded(), reverted))
            .map_err(stopped),
        GitAction::Discard(file) => ade_git::discard_file(root, &file)
            .map(|reverted| kept(say::cockpit::changes_discarded(), reverted))
            .map_err(stopped),
        GitAction::DiscardAll(files) => match ade_git::discard_every(root, &files) {
            Ok(reverted) => Ok(kept(say::cockpit::changes_discarded(), reverted)),
            Err(broken) => match broken.left {
                Some(left) => Ok(kept(
                    &say::git::discarded_in_part(left.files, files.len()),
                    left.reverted,
                )),
                None => Err(stopped(broken.error)),
            },
        },
        GitAction::BeginBranch(name) => ade_git::begin_branch(root, &name)
            .map(|()| Done::told(say::git::branch_begun()))
            .map_err(|error| Box::new(about_worktree(&error, doing))),
        GitAction::Commit(message) => ade_git::commit_seen(root, &message, seen.as_listed())
            .map(|done| Done {
                note: Some(told_of(&done)),
                committed: true,
                is_whole: done.left_out.is_empty(),
                made: ade_git::find_commit(root, HEAD).ok(),
                ..Done::default()
            })
            .map_err(stopped),
        GitAction::Push => ade_git::push(root)
            .map(|()| Done::told(say::cockpit::pushed()))
            .map_err(stopped),
        GitAction::OpenPr => {
            ade_git::push(root).map_err(stopped)?;
            let url = ade_git::compare_url(root, seen.base.as_deref().unwrap_or(FALLBACK_BASE))
                .map_err(stopped)?;
            Ok(Done {
                says_more: url.is_none(),
                open: url.clone(),
                ..Done::told(url.map_or(say::cockpit::pushed_open_pull_request(), |_| {
                    say::cockpit::pushed()
                }))
            })
        }
        GitAction::Get => match ade_git::bring_in(root).map_err(stopped)? {
            Brought::Conflicts(files) => Err(Box::new(stands_in_the_way((&files, ""), doing))),
            _ => Ok(Done::told(say::git::newer_are_here())),
        },
        GitAction::GetTheBase(base) => {
            match ade_git::bring_in_the_base(root, &base).map_err(stopped)? {
                Brought::Conflicts(files) => {
                    let theirs = format!("origin/{base}");
                    Err(Box::new(about_conflict(&files, &theirs, doing)))
                }
                _ => Ok(Done::told(say::git::newer_are_here())),
            }
        }
        GitAction::BringIn(then) => go_on(
            ade_git::bring_in(root).map_err(stopped)?,
            "",
            *then,
            doing,
            seen,
        ),
        GitAction::JoinIn(then) => {
            let brought = ade_git::bring_in_a_stranger(root).map_err(stopped)?;
            go_on(brought, OF_ITS_OWN, *then, doing, seen)
        }
        GitAction::SetServer(address) => {
            let before = ade_git::set_origin(root, &address).map_err(stopped)?;
            perform(doing, GitAction::Push, seen).map_err(|fault| match doing.session {
                Some(session) if leads_nowhere(&fault) => {
                    if let Err(error) = ade_git::restore_origin(root, before.as_deref()) {
                        tracing::warn!(kind = %error.in_short(), "a wrong address of the server stays");
                    }
                    Box::new(about_an_address(address, session, *fault))
                }
                _ => fault,
            })
        }
        GitAction::Introduce { name, email, then } => {
            ade_git::introduce(root, &name, &email).map_err(stopped)?;
            match then {
                Some(then) => perform(doing, *then, seen),
                None => Ok(Done::default()),
            }
        }
    }
}

fn told_of(done: &Committed) -> String {
    match (done.left_out.as_slice(), done.secrets.as_slice()) {
        ([], []) => say::cockpit::committed_as(&done.commit),
        ([], [secret, ..]) => say::cockpit::committed_without_a_secret(&done.commit, secret),
        ([one], _) => say::cockpit::committed_without_one(&done.commit, one),
        (many, _) => say::cockpit::committed_without(many.len(), &done.commit),
    }
}

const OF_ITS_OWN: &str = " (it has a history of its own, so allow unrelated histories)";

fn go_on(
    brought: Brought,
    remark: &str,
    then: GitAction,
    doing: &Doing,
    seen: &GitView,
) -> Result<Done, Box<Fault>> {
    let Brought::Conflicts(files) = brought else {
        return perform(doing, then, seen);
    };
    Err(Box::new(stands_in_the_way((&files, remark), doing)))
}

fn stands_in_the_way((files, remark): (&[String], &str), doing: &Doing) -> Fault {
    let here = ade_git::snapshot(&doing.root).ok();
    let branch = here.and_then(|seen| seen.branch).unwrap_or_default();
    let theirs = format!("origin/{branch}{remark}");
    about_conflict(files, &theirs, doing)
}
