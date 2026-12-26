use super::docker::after;
use crate::session::TaskSession;
use crate::wish::Act;
use crate::wish::call::Call;
use crate::wish::ground::Ground;

const VALUED: [&str; 5] = ["-C", "-c", "--git-dir", "--work-tree", "--namespace"];
const VALUED_IN_PUSH: [&str; 5] = ["-o", "--push-option", "--repo", "--receive-pack", "--exec"];
const OF_EVERYBODY: [&str; 14] = [
    "beta",
    "canary",
    "dev",
    "develop",
    "development",
    "gh-pages",
    "main",
    "master",
    "next",
    "prod",
    "production",
    "release",
    "staging",
    "trunk",
];

pub fn own_branch(session: &TaskSession) -> Option<&str> {
    let branch = session.branch.as_deref()?;
    let is_shared = OF_EVERYBODY.contains(&branch) || branch.starts_with("release/");
    (session.slot.is_some() || !is_shared).then_some(branch)
}

pub(super) struct Standing<'a> {
    pub(super) ground: &'a Ground,
    pub(super) own_branch: Option<&'a str>,
    pub(super) is_on_it: bool,
}

pub(super) fn goes_to_a_branch(call: Call<'_>) -> Option<&str> {
    let git = Some(call).filter(|call| call.program == "git")?;
    let moves = after(git, &VALUED)?;
    let named = moves.rest().first().copied().unwrap_or("-");
    let last = named.rsplit('/').next().unwrap_or(named);
    let makes_one = ['b', 'B', 't'].iter().any(|it| moves.has_letter(*it));
    let is_alone = moves.rest().len() < 2 && !named.starts_with('.');
    match moves.program {
        "switch" => Some(named),
        "checkout" if moves.has(&["--"]) => None,
        "checkout" if makes_one || is_alone || !last.contains('.') => Some(named),
        _ => None,
    }
}

pub(super) fn act(call: Call<'_>, standing: &Standing<'_>) -> Option<Act> {
    let git = Some(call).filter(|call| call.program == "git")?;
    let push = after(git, &VALUED).filter(|call| call.program == "push")?;
    if push.has(&["--dry-run"]) || push.has_letter('n') {
        return None;
    }
    let named = push.without_values_of(&VALUED_IN_PUSH);
    let refs = named.get(1..).unwrap_or_default();
    let deletes = push.has(&["--delete", "--mirror", "--prune"])
        || push.has_letter('d')
        || refs.iter().any(|name| name.starts_with(':'));
    if deletes {
        return Some(Act::DeleteOnServer);
    }
    let forces_all = push.has(&["--force", "--force-with-lease"]) || push.has_letter('f');
    let forced: Vec<&str> = refs
        .iter()
        .copied()
        .filter(|name| forces_all || name.starts_with('+'))
        .collect();
    if !forces_all && forced.is_empty() {
        return None;
    }
    let goes_wide = push.has(&["--all", "--branches", "--tags"]);
    let own = standing.own_branch;
    let own = own.filter(|_| !goes_wide && !is_elsewhere(git, standing.ground));
    let is_on_it = standing.is_on_it;
    let stays = own.is_some_and(|own| {
        let all_own = forced.iter().all(|name| is_own(name, own, is_on_it));
        all_own && (is_on_it || !forced.is_empty())
    });
    (!stays).then_some(Act::OverwriteBranch)
}

fn is_elsewhere(git: Call<'_>, ground: &Ground) -> bool {
    let mut words = git.words();
    let folder = match words.next() {
        Some("-C") => words.next(),
        _ => None,
    };
    let Some(folder) = folder else {
        return ground.is_left() || git.has(&["--git-dir", "--work-tree"]);
    };
    let mut there = ground.clone();
    there.goes_to(Some(folder));
    there.is_left()
}

fn is_own(name: &str, own: &str, is_on_it: bool) -> bool {
    let name = name.trim_start_matches('+');
    let there = name.rsplit(':').next().unwrap_or(name);
    let there = there.strip_prefix("refs/heads/").unwrap_or(there);
    there == own || is_on_it && matches!(there, "HEAD" | "@")
}
