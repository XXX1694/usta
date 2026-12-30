use ade_words as say;

use super::Phrased as _;
use super::git::{asks, called};
use std::path::PathBuf;

use ade_core::SessionId;
use ade_git::{GitError, NotReady};
use gpui_kit::assets::IconName;

use super::git::{Doing, about_git};
use super::{Fault, Mend};
use crate::closed::Part;

const NAMED: usize = 26;
const TITLED: usize = 20;
const WHOLE_TITLE: usize = 56;

fn cut(title: &str, most: usize) -> String {
    match title.chars().count() > most {
        true => title.chars().take(most - 1).chain(['…']).collect(),
        false => title.to_owned(),
    }
}

pub(crate) fn about_neighbour(title: &str, path: &str, other: SessionId) -> Fault {
    let title = cut(title, TITLED);
    Fault::new(
        "same-files",
        IconName::UsersRound,
        say::fault::another_agent_edits_same,
        {
            let file = short(path);
            move || say::fault::both_change_it(&title, &file)
        },
    )
    .mended_by(Mend::OpenSession(other))
    .quiet()
}

pub(crate) fn about_a_collision(title: &str, path: &str, other: SessionId) -> Fault {
    Fault::new(
        "will-collide",
        IconName::GitMerge,
        {
            let file = short(path);
            move || say::collide::will_collide(&file)
        },
        {
            let title = cut(title, WHOLE_TITLE);
            move || say::collide::changes_the_same_lines(&title)
        },
    )
    .mended_by(Mend::OpenBeside(other))
    .quiet()
}

pub(crate) const FULL: &str = "worktrees-full";

fn settles_here(theirs: &str, doing: &Doing) -> Option<Mend> {
    let is_a_name = !theirs.is_empty() && !theirs.contains(' ');
    let is_offered = is_a_name && Part::Code.is_open();
    let session = doing.session.filter(|_| is_offered)?;
    Some(Mend::SettleHere(session, theirs.to_owned()))
}

pub(crate) fn about_conflict(files: &[String], theirs: &str, doing: &Doing) -> Fault {
    let first = files.first().map_or("", String::as_str);
    let (first, others) = (short(first), files.len().saturating_sub(1));
    let settles = settles_here(theirs, doing);
    let asks = doing.asks(asks::to_resolve(theirs, files));
    let place = move || match others {
        0 => first.clone(),
        others => say::fault::file_and_more(&first, others),
    };
    Fault::new(
        "merge-conflict",
        IconName::GitMerge,
        say::fault::both_sides_changed_same,
        move || say::fault::conflict_in(place()),
    )
    .maybe(settles.clone().or_else(|| asks.clone()))
    .maybe_also(settles.and(asks))
    .said(files.join("\n"))
    .shows_the_work()
}

fn short(path: &str) -> String {
    let name = path.rsplit('/').next().unwrap_or(path);
    if name.chars().count() <= NAMED {
        return name.to_owned();
    }
    let kept: String = name.chars().take(NAMED - 1).collect();
    format!("{kept}…")
}

pub(crate) fn about_the_project_folder(reason: &NotReady, root: PathBuf) -> Fault {
    let (headline, advice) = match reason {
        NotReady::Detached => (
            say::fault::project_folder_is_not_on.phrase(),
            say::fault::switch_it_to_its.phrase(),
        ),
        NotReady::OnAnotherBranch { into, .. } => {
            let into = short(into);
            (
                say::fault::project_folder_is_on.phrase(),
                (move || say::fault::switch_it_to(&into)).phrase(),
            )
        }
        NotReady::Unfinished(begun) => {
            let begun = *begun;
            (
                (move || say::fault::waits_in_the_folder(called(begun))).phrase(),
                say::fault::finish_it_there_first.phrase(),
            )
        }
        NotReady::Uncommitted => (
            say::fault::project_folder_has_uncommitted.phrase(),
            say::fault::commit_them_there_first.phrase(),
        ),
    };
    Fault::new(
        "merge-folder-not-ready",
        IconName::GitMerge,
        headline,
        advice,
    )
    .mended_by(Mend::Reveal(root))
}

pub(crate) fn about_a_changed_worktree() -> Fault {
    Fault::new(
        "worktree-changed",
        IconName::Layers,
        say::fault::this_worktree_changed_while,
        say::fault::nothing_was_removed_list,
    )
    .quiet()
}

pub(crate) fn about_spare_worktrees(root: PathBuf, first: &str, held: Vec<SessionId>) -> Fault {
    let first = cut(first, TITLED);
    let others = held.len().saturating_sub(1);
    let advice = move || match others {
        0 => say::fault::one_only_answered(&first),
        others => say::fault::some_only_answered(&first, others),
    };
    Fault::new(
        FULL,
        IconName::Layers,
        say::fault::every_worktree_of_this,
        advice,
    )
    .mended_by(Mend::FreeWorktrees(held))
    .or_by(Mend::OpenProjectAt(root))
}

pub(crate) fn about_worktree(error: &GitError, doing: &Doing) -> Fault {
    match error {
        GitError::PoolFull => Fault::new(
            FULL,
            IconName::Layers,
            say::fault::every_worktree_of_this,
            say::fault::merge_or_end_one,
        )
        .mended_by(Mend::OpenProjectAt(doing.root.clone())),
        GitError::PoolKeeps => Fault::new(
            FULL,
            IconName::Layers,
            say::fault::no_worktree_is_free,
            say::fault::look_at_them_under,
        )
        .mended_by(Mend::OpenProjectAt(doing.root.clone())),
        GitError::SlotKeeps(_) => Fault::new(
            "worktree-keeps",
            IconName::Layers,
            say::fault::worktree_of_this_session,
            say::fault::only_it_has_them,
        )
        .mended_by(Mend::OpenProjectAt(doing.root.clone())),
        GitError::InvalidName(name) => Fault::new(
            "branch-name",
            IconName::GitBranch,
            say::fault::this_name_does_not,
            {
                let name = short(name);
                move || say::fault::signs_git_does_not_take(&name)
            },
        ),
        GitError::BranchExists(name) => Fault::new(
            "branch-taken",
            IconName::GitBranch,
            say::fault::this_branch_exists_already,
            {
                let name = short(name);
                move || say::fault::another_name_than(&name)
            },
        ),
        GitError::MainNotReady(reason) => about_the_project_folder(reason, doing.root.clone()),
        GitError::SlotTaken(_) => Fault::new(
            "worktree-taken",
            IconName::Layers,
            say::fault::another_session_works_in,
            say::fault::merge_or_end_that,
        ),
        GitError::NoSuchSlot(_) => Fault::new(
            "worktree-gone",
            IconName::FolderX,
            say::fault::worktree_of_this_session_was,
            say::fault::its_commits_are_still,
        ),
        GitError::SlotDirty => Fault::new(
            "worktree-uncommitted",
            IconName::PencilLine,
            say::fault::this_worktree_has_uncommitted,
            say::fault::commit_them_then_merge,
        ),
        other => about_git(other, doing),
    }
}

#[cfg(test)]
mod tests {
    use ade_git::Halfway;
    use ade_words::{Tongue, said_in};

    use super::super::rules;
    use super::*;
    use crate::cockpit::GitAction;

    fn doing() -> Doing {
        Doing {
            root: PathBuf::from("/work/shop"),
            session: Some(SessionId::new()),
            action: Some(GitAction::OpenPr),
        }
    }

    #[test]
    fn a_conflict_names_its_files_and_is_settled_here_or_by_the_agent() {
        let files = ["src/cart.ts".to_owned(), "src/api.ts".to_owned()];
        let fault = about_conflict(&files, "main", &doing());
        assert!(fault.advice().starts_with("In cart.ts and 1 more."));
        assert_eq!(fault.answer(), Some(say::fault::settle_it_here()));
        let Some(Mend::Ask(_, words)) = &fault.also else {
            panic!("the agent is asked");
        };
        assert!(words.contains("src/cart.ts, src/api.ts"), "{words}");
    }

    #[test]
    fn who_only_answered_is_named_in_plain_words_of_one_measure() {
        let long = "Raise the price of the tea to 750 and tell the kitchen";
        let held = |count: usize| (0..count).map(|_| SessionId::new()).collect();
        let named = "“Raise the price of …”";
        let one = "only answered. Free its worktree, the conversation stays.";
        let more = "more only answered. Free them, the conversations stay.";
        let said = [
            (1, format!("{named} {one}")),
            (2, format!("{named} and 1 {more}")),
            (12, format!("{named} and 11 {more}")),
        ];
        for (count, advice) in said {
            let fault = about_spare_worktrees(doing().root, long, held(count));
            let told = said_in(Tongue::English, || fault.advice());
            assert_eq!(told, advice, "{count}");
            assert_eq!(fault.answer(), Some(say::fault::free_worktrees()));
            assert!(matches!(fault.also, Some(Mend::OpenProjectAt(_))));
            rules::hold_for(&[fault]);
        }
        let russian = about_spare_worktrees(doing().root, "Чай", held(3));
        assert_eq!(
            said_in(Tongue::Russian, || russian.advice()),
            "«Чай» и ещё 2 только ответили. Освободите их копии, разговоры останутся."
        );
    }

    #[test]
    fn whatever_stops_a_worktree_has_plain_words() {
        let long = "feature/a-branch-with-a-name-that-does-not-end".to_owned();
        let files = ["src/a/very/long/way/ОченьДлинноеИмяФайлаКорзины.tsx".to_owned()];
        let mut faults = vec![
            about_conflict(&files, "main", &doing()),
            about_neighbour(&long, &files[0], SessionId::new()),
            about_a_collision(&long, &files[0], SessionId::new()),
            about_a_changed_worktree(),
        ];
        for error in [
            GitError::PoolFull,
            GitError::PoolKeeps,
            GitError::SlotKeeps(1),
            GitError::InvalidName(long.clone()),
            GitError::BranchExists(long.clone()),
            GitError::SlotTaken(1),
            GitError::NoSuchSlot(1),
            GitError::SlotDirty,
            GitError::MainNotReady(NotReady::Detached),
            GitError::MainNotReady(NotReady::Unfinished(Halfway::Merge)),
            GitError::MainNotReady(NotReady::Uncommitted),
            GitError::MainNotReady(NotReady::OnAnotherBranch {
                current: long.clone(),
                into: long,
            }),
        ] {
            faults.push(about_worktree(&error, &doing()));
        }
        rules::hold_for(&faults);
    }
}
