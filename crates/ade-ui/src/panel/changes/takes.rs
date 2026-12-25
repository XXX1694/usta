use crate::cockpit::GitView;
use crate::format::counted;

const NOTHING_NEW: &str = "Every change is committed";
const SAY_WHAT: &str = "Say in one line what changed";

pub(super) fn what_goes_in(view: &GitView, is_named: bool) -> String {
    let statuses = &view.snapshot.files;
    let staged = statuses.iter().filter(|file| file.staged.is_some()).count();
    let taken = match staged {
        0 => format!("The {} you see", counted(view.files.len(), "file")),
        _ => format!("Only the {} that you staged", counted(staged, "file")),
    };
    match (is_named, view.private_file()) {
        _ if view.files.is_empty() => NOTHING_NEW.to_owned(),
        (false, Some(private)) => format!("{private} looks private. {SAY_WHAT}"),
        (false, None) => SAY_WHAT.to_owned(),
        (true, Some(private)) if staged == 0 => format!("{taken}, {private} too"),
        (true, _) => taken,
    }
}

#[cfg(test)]
mod tests {
    use ade_git::{ChangeKind, FileDiff, FileStatus, Snapshot};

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
            stamp: None,
            hunks: Vec::new(),
        };
        GitView {
            snapshot: Snapshot {
                root: "/work/shop".into(),
                branch: None,
                head: None,
                committed_at: None,
                upstream: None,
                ahead: 0,
                behind: 0,
                files: files.iter().map(status).collect(),
            },
            files: files.iter().map(diff).collect(),
            base: None,
            unmerged: 0,
            remote: false,
            server: None,
            under_way: None,
        }
    }

    #[test]
    fn the_button_says_what_a_commit_takes() {
        let (cart, tax, secret) = (("cart.js", false), ("tax.js", true), (".env", false));
        for (files, is_named, said) in [
            (vec![], true, "Every change is committed"),
            (vec![cart], true, "The 1 file you see"),
            (vec![cart], false, "Say in one line what changed"),
            (vec![cart, tax], true, "Only the 1 file that you staged"),
            (vec![cart, secret], true, "The 2 files you see, .env too"),
            (
                vec![cart, secret],
                false,
                ".env looks private. Say in one line what changed",
            ),
        ] {
            assert_eq!(what_goes_in(&view(&files), is_named), said);
        }
    }
}
