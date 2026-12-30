use std::path::Path;

use ade_git::{Begun, Brought, Committed, GitError, Reverted};
use ade_words as say;

use super::stopping::Limits;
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
    limits: &Limits,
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
        GitAction::Commit(message) => {
            ade_git::commit_seen_within(root, &message, seen.as_listed(), &limits.commit)
                .map(|done| without_what_was_set_aside(done, seen))
                .map(|done| Done {
                    note: Some(told_of(&done)),
                    committed: true,
                    is_whole: done.left_out.is_empty(),
                    made: ade_git::find_commit(root, HEAD).ok(),
                    ..Done::default()
                })
                .map_err(stopped)
        }
        GitAction::Push => ade_git::push_within(root, &limits.push)
            .map(|()| Done::told(say::cockpit::pushed()))
            .map_err(stopped),
        GitAction::OpenPr => {
            ade_git::push_within(root, &limits.push).map_err(stopped)?;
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
        GitAction::MergeHere(other) => stays_open(root, &other).map_err(stopped),
        GitAction::MeetTheBase(base) => {
            match ade_git::bring_in_the_base(root, &base).map_err(stopped)? {
                Brought::Conflicts(_) => {
                    stays_open(root, &format!("origin/{base}")).map_err(stopped)
                }
                _ => Ok(Done::told(say::git::newer_are_here())),
            }
        }
        GitAction::TakeASide { path, side } => ade_git::take_a_side(root, &path, side)
            .map(quiet)
            .map_err(stopped),
        GitAction::FinishTheMerge => {
            let other = seen.merging.as_ref().map(|merging| merging.other.clone());
            let commit = ade_git::finish_merging(root).map_err(stopped)?;
            Ok(Done {
                made: ade_git::find_commit(root, HEAD).ok(),
                ..Done::told(&say::cockpit::merged_with(
                    other.unwrap_or_default(),
                    commit,
                ))
            })
        }
        GitAction::GiveUpTheMerge => ade_git::give_up_merging(root)
            .map(|()| Done::told(say::cockpit::merge_given_up()))
            .map_err(stopped),
        GitAction::BringIn(then) => go_on(
            ade_git::bring_in(root).map_err(stopped)?,
            "",
            *then,
            (doing, seen),
            limits,
        ),
        GitAction::JoinIn(then) => {
            let brought = ade_git::bring_in_a_stranger(root).map_err(stopped)?;
            go_on(brought, OF_ITS_OWN, *then, (doing, seen), limits)
        }
        GitAction::SetServer(address) => {
            let before = ade_git::set_origin(root, &address).map_err(stopped)?;
            perform(doing, GitAction::Push, seen, limits).map_err(|fault| match doing.session {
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
                Some(then) => perform(doing, *then, seen, limits),
                None => Ok(Done::default()),
            }
        }
    }
}

fn stays_open(root: &Path, other: &str) -> Result<Done, GitError> {
    Ok(match ade_git::merge_here(root, other)? {
        Begun::Nothing => Done::told(&say::cockpit::already_has_everything(other)),
        Begun::Whole(commit) => Done::told(&say::cockpit::merged_with(other, commit)),
        Begun::Parted(files) => Done {
            edits: files.first().map(|first| root.join(first)),
            ..Done::default()
        },
    })
}

fn without_what_was_set_aside(mut done: Committed, seen: &GitView) -> Committed {
    done.left_out
        .retain(|path| seen.set_aside() != Some(path.as_str()));
    done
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
    (doing, seen): (&Doing, &GitView),
    limits: &Limits,
) -> Result<Done, Box<Fault>> {
    let Brought::Conflicts(files) = brought else {
        return perform(doing, then, seen, limits);
    };
    Err(Box::new(stands_in_the_way((&files, remark), doing)))
}

fn stands_in_the_way((files, remark): (&[String], &str), doing: &Doing) -> Fault {
    let here = ade_git::snapshot(&doing.root).ok();
    let branch = here.and_then(|seen| seen.branch).unwrap_or_default();
    let theirs = format!("origin/{branch}{remark}");
    about_conflict(files, &theirs, doing)
}
