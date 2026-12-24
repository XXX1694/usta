use std::path::PathBuf;

use ade_core::SessionId;
use ade_git::{GitError, NotReady};
use gpui_kit::assets::IconName;

use super::git::{Doing, about_git};
use super::{Fault, Mend};

const NAMED: usize = 26;
const TITLED: usize = 20;

pub(crate) fn about_neighbour(title: &str, path: &str, other: SessionId) -> Fault {
    let title: String = match title.chars().count() > TITLED {
        true => title.chars().take(TITLED - 1).chain(['…']).collect(),
        false => title.to_owned(),
    };
    Fault::new(
        "same-files",
        IconName::UsersRound,
        "Another agent edits the same files",
        format!(
            "“{title}” changes {} too, so both are mixed here.",
            short(path)
        ),
    )
    .mended_by(Mend::OpenSession(other))
    .quiet()
}

pub(crate) const FULL: &str = "worktrees-full";

pub(crate) fn about_conflict(files: &[String], theirs: &str, doing: &Doing) -> Fault {
    let first = files.first().map_or("", String::as_str);
    let place = match files.len() {
        0 | 1 => short(first),
        2 => format!("{} and 1 more", short(first)),
        many => format!("{} and {} more", short(first), many - 1),
    };
    let words = format!(
        "Merge {theirs} into this branch and resolve the conflicts in {}, so that both changes keep their meaning. Then run the checks and commit.",
        files.join(", ")
    );
    Fault::new(
        "merge-conflict",
        IconName::GitMerge,
        "Both sides changed the same lines",
        format!("In {place}. Nothing was changed, the agent can bring both together."),
    )
    .maybe(doing.asks(words))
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
            "The project folder is not on a branch".to_owned(),
            "Switch it to its main branch, then merge again.".to_owned(),
        ),
        NotReady::OnAnotherBranch { into, .. } => (
            "The project folder is on another branch".to_owned(),
            format!("Switch it to {} first, then merge again.", short(into)),
        ),
        NotReady::Unfinished(begun) => (
            format!("A {begun} waits in the project folder"),
            "Finish it there first, then merge again.".to_owned(),
        ),
        NotReady::Uncommitted => (
            "The project folder has uncommitted changes".to_owned(),
            "Commit them there first, so that nothing gets mixed. Then merge again.".to_owned(),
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
        "This worktree changed while you looked",
        "Nothing was removed. The list shows what is there now.",
    )
    .quiet()
}

pub(crate) fn about_worktree(error: &GitError, doing: &Doing) -> Fault {
    match error {
        GitError::PoolFull => Fault::new(
            FULL,
            IconName::Layers,
            "Every worktree of this project is in use",
            "Merge or end one of their sessions, or allow more of them in the project.",
        )
        .mended_by(Mend::OpenProjectAt(doing.root.clone())),
        GitError::PoolKeeps => Fault::new(
            FULL,
            IconName::Layers,
            "No worktree is free, one holds files of yours",
            "Look at them under Worktrees in the project, or allow more worktrees there.",
        )
        .mended_by(Mend::OpenProjectAt(doing.root.clone())),
        GitError::SlotKeeps(_) => Fault::new(
            "worktree-keeps",
            IconName::Layers,
            "The worktree of this session holds other files",
            "Only it has them. Look at them under Worktrees in the project, then resume.",
        )
        .mended_by(Mend::OpenProjectAt(doing.root.clone())),
        GitError::InvalidName(name) => Fault::new(
            "branch-name",
            IconName::GitBranch,
            "This name does not fit a branch",
            format!(
                "“{}” has signs git does not take. Letters, numbers, - and / do.",
                short(name)
            ),
        ),
        GitError::BranchExists(name) => Fault::new(
            "branch-taken",
            IconName::GitBranch,
            "This branch exists already",
            format!("Give the new one another name than “{}”.", short(name)),
        ),
        GitError::MainNotReady(reason) => about_the_project_folder(reason, doing.root.clone()),
        GitError::SlotTaken(_) => Fault::new(
            "worktree-taken",
            IconName::Layers,
            "Another session works in this worktree now",
            "Merge or end that one first, then resume this session.",
        ),
        GitError::NoSuchSlot(_) => Fault::new(
            "worktree-gone",
            IconName::FolderX,
            "The worktree of this session was removed",
            "Its commits are still on its branch. Start a new session to go on.",
        ),
        GitError::SlotDirty => Fault::new(
            "worktree-uncommitted",
            IconName::PencilLine,
            "This worktree has uncommitted changes",
            "Commit them, then merge.",
        ),
        other => about_git(other, doing),
    }
}

#[cfg(test)]
mod tests {
    use ade_git::Halfway;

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
    fn a_conflict_names_its_files_and_asks_the_agent() {
        let files = ["src/cart.ts".to_owned(), "src/api.ts".to_owned()];
        let fault = about_conflict(&files, "main", &doing());
        assert!(fault.advice().starts_with("In cart.ts and 1 more."));
        assert_eq!(fault.answer(), Some("Ask the agent"));
        let Some(Mend::Ask(_, words)) = &fault.main else {
            panic!("the agent is asked");
        };
        assert!(words.contains("src/cart.ts, src/api.ts"), "{words}");
    }

    #[test]
    fn whatever_stops_a_worktree_has_plain_words() {
        let long = "feature/a-branch-with-a-name-that-does-not-end".to_owned();
        let files = ["src/a/very/long/way/ОченьДлинноеИмяФайлаКорзины.tsx".to_owned()];
        let mut faults = vec![
            about_conflict(&files, "main", &doing()),
            about_neighbour(&long, &files[0], SessionId::new()),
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
