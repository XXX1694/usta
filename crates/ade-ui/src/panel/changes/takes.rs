use ade_git::{ChangeKind, FileStatus, is_a_secret, is_private};
use ade_words as say;

use crate::cockpit::GitView;

pub(super) fn what_goes_in(view: &GitView, is_named: bool) -> String {
    if view.files.is_empty() {
        return say::panel::every_change_is_committed().to_owned();
    }
    let staged: Vec<&FileStatus> = view.staged().collect();
    if !staged.is_empty() {
        return what_is_staged(&staged, is_named);
    }
    let seen = view.files.iter().filter(|file| !is_a_secret(file)).count();
    match (view.private_file(), is_named) {
        (Some(secret), _) if seen == 0 => say::panel::only_a_private_one(secret),
        (Some(secret), false) => say::panel::looks_private_and_stays(secret),
        (Some(secret), true) => {
            say::panel::without_a_private_one(say::panel::files_you_see(seen), secret)
        }
        (None, false) => say::panel::say_in_one_line().to_owned(),
        (None, true) => say::panel::files_you_see(seen),
    }
}

fn what_is_staged(staged: &[&FileStatus], is_named: bool) -> String {
    let taken = say::panel::files_you_staged(staged.len());
    let mut kept = staged
        .iter()
        .filter(|file| file.staged != Some(ChangeKind::Deleted));
    match (kept.find(|file| is_private(&file.path)), is_named) {
        (Some(secret), true) => say::panel::and_a_private_one(taken, &secret.path),
        (Some(secret), false) => say::panel::looks_private(&secret.path),
        (None, true) => taken,
        (None, false) => say::panel::say_in_one_line().to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use ade_git::{FileDiff, Snapshot};

    use super::*;

    fn view(files: &[(&str, bool)]) -> GitView {
        let kind = Some(ChangeKind::Modified);
        let status = |(path, staged): &(&str, bool)| FileStatus {
            path: (*path).to_owned(),
            old_path: None,
            staged: kind.filter(|_| *staged),
            unstaged: kind.filter(|_| !staged),
        };
        let diff = |(path, staged): &(&str, bool)| FileDiff {
            path: (*path).to_owned(),
            old_path: None,
            kind: ChangeKind::Modified,
            staged: *staged,
            added: 1,
            removed: 0,
            binary: false,
            too_large: false,
            not_here: false,
            stamp: None,
            hunks: Vec::new(),
        };
        GitView {
            snapshot: Snapshot {
                root: "/work/shop".into(),
                branch: None,
                head: None,
                committed_at: None,
                elsewhere: ade_git::Elsewhere::default(),
                upstream: None,
                ahead: 0,
                behind: 0,
                files: files.iter().map(status).collect(),
            },
            files: files.iter().map(diff).collect(),
            base: None,
            unmerged: 0,
            is_counted: true,
            remote: false,
            server: None,
            repo: None,
            under_way: None,
            merging: None,
            made: Vec::new(),
            earlier: Vec::new(),
        }
    }

    #[test]
    fn the_button_says_what_a_commit_takes() {
        let (cart, tax, secret) = (("cart.js", false), ("tax.js", true), (".env", false));
        let chosen = (".env.local", true);
        for (files, is_named, said) in [
            (vec![], true, "Every change is committed"),
            (vec![cart], true, "The 1 file you see"),
            (vec![cart], false, "Say in one line what changed"),
            (vec![cart, tax], true, "Only the 1 file that you staged"),
            (
                vec![cart, secret],
                true,
                "The 1 file you see. .env looks private and stays out",
            ),
            (
                vec![cart, secret],
                false,
                ".env looks private and stays out. Say in one line what changed",
            ),
            (
                vec![secret],
                true,
                ".env looks private. Stage it if it has to be committed",
            ),
            (
                vec![cart, tax, chosen],
                true,
                "Only the 2 files that you staged, .env.local too",
            ),
        ] {
            assert_eq!(what_goes_in(&view(&files), is_named), said);
        }
    }
}
