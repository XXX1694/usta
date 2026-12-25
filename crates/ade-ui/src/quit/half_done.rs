use super::Why;
use crate::cockpit::GitWork;

fn name(work: GitWork) -> &'static str {
    match work {
        GitWork::Merge => "merge",
        GitWork::Commit => "commit",
        GitWork::Push => "push",
    }
}

pub(super) fn headline(why: Why, git: &[GitWork]) -> String {
    let when = why.when();
    match git {
        [only] => format!("A {} stops {when}", name(*only)),
        many => format!("{} git actions stop {when}", many.len()),
    }
}

pub(super) fn note(git: &[GitWork], is_alone: bool) -> Option<String> {
    Some(match (git, is_alone) {
        ([], _) => return None,
        ([_], true) => "It can stay half done. Cancel lets it finish.".to_owned(),
        (_, true) => "They can stay half done. Cancel lets them finish.".to_owned(),
        ([only], false) => format!("A {} is under way and can stay half done.", name(*only)),
        (many, false) => format!(
            "{} git actions are under way and can stay half done.",
            many.len()
        ),
    })
}
