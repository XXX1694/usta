use ade_core::TaskSession;
use ade_git::Met;

use super::{Collision, Ground};

const MOST_NAMED: usize = 8;
const LONGEST_NAME: usize = 60;

fn title_of(session: &TaskSession) -> String {
    let title = session.shown_title().split_whitespace();
    let title = title.collect::<Vec<_>>().join(" ");
    title.chars().take(LONGEST_NAME).collect()
}

fn listed(files: &[&Met]) -> String {
    let named = files.iter().take(MOST_NAMED).map(|met| match met.places {
        0 => format!("`{}`", met.path),
        1 => format!("`{}` (1 place)", met.path),
        places => format!("`{}` ({places} places)", met.path),
    });
    let named = named.collect::<Vec<_>>().join(", ");
    match files.len().saturating_sub(MOST_NAMED) {
        0 => named,
        more => format!("{named} and {more} more"),
    }
}

pub(super) fn letter(collision: &Collision, other: &TaskSession) -> String {
    let title = title_of(other);
    match collision.ground {
        Ground::OneFolder => {
            let files: Vec<&Met> = collision.files.iter().collect();
            let changed = match files.is_empty() {
                true => String::new(),
                false => format!(" You both changed {}.", listed(&files)),
            };
            format!(
                "Another session, “{title}”, works in this same folder.{changed} Read a file again before you change it, do not undo or overwrite changes that are not yours, and commit only your own files."
            )
        }
        Ground::TwoCopies => {
            let files: Vec<&Met> = collision.clashes().collect();
            let branch = other.branch.as_ref();
            let branch = branch.map(|branch| format!(", branch `{branch}`"));
            format!(
                "Another session, “{title}”{}, changes the same lines in its own worktree. A trial merge collides in {}. Keep your change there as small as you can, or put it in another place, and tell me what both sides have to agree on. Do not touch the other worktree.",
                branch.unwrap_or_default(),
                listed(&files)
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use ade_core::SessionId;

    use super::*;

    fn met(path: &str, places: u32) -> Met {
        Met {
            path: path.to_owned(),
            places,
        }
    }

    fn collision(ground: Ground, files: Vec<Met>) -> Collision {
        Collision {
            both: [SessionId::new(), SessionId::new()],
            ground,
            files: files.into(),
        }
    }

    #[test]
    fn the_letter_names_the_other_and_only_what_collides() {
        let other = TaskSession::new("Profile\npage", "x", "/slots/2").with_branch("task/profile");
        let files = vec![met("lib/theme.dart", 2), met("lib/cart.dart", 0)];
        let told = letter(&collision(Ground::TwoCopies, files), &other);
        assert!(told.contains("“Profile page”, branch `task/profile`"));
        assert!(told.contains("`lib/theme.dart` (2 places)."), "{told}");
        assert!(!told.contains("cart.dart"), "{told}");
    }

    #[test]
    fn in_one_folder_it_says_what_both_changed_if_that_is_known() {
        let other = TaskSession::new("Profile", "x", "/work/shop");
        let quiet = letter(&collision(Ground::OneFolder, Vec::new()), &other);
        assert!(!quiet.contains("You both"), "{quiet}");
        let many = (0..10).map(|at| met(&format!("{at}.rs"), 0)).collect();
        let told = letter(&collision(Ground::OneFolder, many), &other);
        assert!(told.contains("`7.rs` and 2 more."), "{told}");
    }
}
