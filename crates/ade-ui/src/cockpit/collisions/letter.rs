use ade_core::TaskSession;
use ade_git::Met;
use ade_words as say;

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
        places => format!("`{}` ({})", met.path, say::collide::places(places as usize)),
    });
    let named = named.collect::<Vec<_>>().join(", ");
    match files.len().saturating_sub(MOST_NAMED) {
        0 => named,
        more => say::collide::letter_and_more(&named, more),
    }
}

fn in_one_folder(title: &str, files: &[&Met]) -> String {
    let asks = say::collide::letter_of_one_folder(title);
    match files.is_empty() {
        true => asks,
        false => format!(
            "{asks} {}",
            say::collide::letter_both_changed(&listed(files))
        ),
    }
}

pub(super) fn letter(collision: &Collision, other: &TaskSession) -> String {
    let title = title_of(other);
    match collision.ground {
        Ground::OneFolder => in_one_folder(&title, &collision.files.iter().collect::<Vec<_>>()),
        Ground::TwoCopies => {
            let who = match &other.branch {
                Some(branch) => say::collide::letter_who_on_a_branch(&title, branch),
                None => say::collide::letter_who(&title),
            };
            let files = listed(&collision.clashes().collect::<Vec<_>>());
            say::collide::letter_of_two_copies(&who, &files)
        }
    }
}

#[cfg(test)]
mod tests {
    use ade_core::SessionId;
    use ade_words::{Tongue, here};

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
    fn a_person_sends_the_letter_in_the_tongue_of_the_window() {
        let other = TaskSession::new("Profile", "x", "/slots/2").with_branch("task/profile");
        let files = || vec![met("lib/theme.dart", 2), met("lib/cart.dart", 1)];
        for (tongue, who, places) in [
            (
                Tongue::Russian,
                "«Profile», ветка `task/profile`,",
                "2 места",
            ),
            (
                Tongue::Kazakh,
                "`task/profile` тармағындағы «Profile»",
                "2 жер",
            ),
        ] {
            let _here = here(tongue);
            let copies = letter(&collision(Ground::TwoCopies, files()), &other);
            assert!(copies.contains(who), "{copies}");
            assert!(
                copies.contains(&format!("`lib/theme.dart` ({places})")),
                "{copies}"
            );
            let folder = letter(&collision(Ground::OneFolder, files()), &other);
            for english in ["ession", "changed", "place", "worktree"] {
                assert!(!copies.contains(english), "{copies}");
                assert!(!folder.contains(english), "{folder}");
            }
        }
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
