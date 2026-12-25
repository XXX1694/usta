use super::Why;
use super::words::{self, Parting, Work};
use crate::cockpit::GitWork;

fn name(work: GitWork) -> &'static str {
    match work {
        GitWork::Merge => "merge",
        GitWork::Commit => "commit",
        GitWork::Push => "push",
    }
}

pub(super) fn parting(why: Why, work: &Work<'_>) -> Parting {
    match words::parting(why, &Work { git: &[], ..*work }) {
        Some(others) => Parting {
            note: format!("{} {}", others.note, beside_others(work.git)),
            ..others
        },
        None => Parting {
            title: headline(why, work.git),
            note: alone(work.git).to_owned(),
            answer: why.answer(),
        },
    }
}

fn headline(why: Why, git: &[GitWork]) -> String {
    let when = why.when();
    match git {
        [only] => format!("A {} stops {when}", name(*only)),
        many => format!("{} git actions stop {when}", many.len()),
    }
}

fn alone(git: &[GitWork]) -> &'static str {
    match git {
        [GitWork::Push] => "It won't arrive. Cancel lets it finish.",
        [_] => "It can stay half done. Cancel lets it finish.",
        _ => "They won't be finished. Cancel lets them finish.",
    }
}

fn beside_others(git: &[GitWork]) -> String {
    match git {
        [GitWork::Push] => "A push is under way and won't arrive.".to_owned(),
        [only] => format!("A {} is under way and can stay half done.", name(*only)),
        many => format!(
            "{} git actions are under way and won't be finished.",
            many.len()
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_end_of_the_day_says_what_git_leaves_half_done() {
        let asked = |why: Why, git: &[GitWork], agents: usize| {
            let work = Work {
                working: agents,
                running: agents,
                is_kept: true,
                git,
                ..Work::default()
            };
            words::parting(why, &work).map(|parting| (parting.title, parting.note, parting.answer))
        };
        let (title, note, answer) = asked(Why::LogOut, &[GitWork::Merge], 0).unwrap();
        assert_eq!(title, "A merge stops when you log out");
        assert_eq!(note, "It can stay half done. Cancel lets it finish.");
        assert_eq!(answer, "Stop and log out");

        let two = [GitWork::Commit, GitWork::Push];
        let (title, note, _) = asked(Why::Restart, &two, 0).unwrap();
        assert_eq!(title, "2 git actions stop when the Mac restarts");
        assert_eq!(note, "They won't be finished. Cancel lets them finish.");

        let (title, note, _) = asked(Why::LogOut, &[GitWork::Push], 0).unwrap();
        assert_eq!(title, "A push stops when you log out");
        assert_eq!(note, "It won't arrive. Cancel lets it finish.");

        let (title, note, _) = asked(Why::ShutDown, &[GitWork::Push], 1).unwrap();
        assert_eq!(title, "1 session stops when the Mac shuts down");
        assert_eq!(
            note,
            "Its conversation and changes are saved. Open Usta again to go on. A push is under \
             way and won't arrive."
        );
        assert_eq!(asked(Why::LogOut, &[], 0), None);
    }
}
