use super::docker::after;
use crate::wish::Act;
use crate::wish::call::Call;

const VALUED: [&str; 5] = ["-C", "-c", "--git-dir", "--work-tree", "--namespace"];
const VALUED_IN_PUSH: [&str; 5] = ["-o", "--push-option", "--repo", "--receive-pack", "--exec"];

pub(super) fn act(call: Call<'_>, own_branch: Option<&str>) -> Option<Act> {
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
    let own = own_branch.filter(|_| !goes_wide);
    let stays = own.is_some_and(|own| forced.iter().all(|name| is_own(name, own)));
    (!stays).then_some(Act::OverwriteBranch)
}

fn is_own(name: &str, own: &str) -> bool {
    let name = name.trim_start_matches('+');
    let there = name.rsplit(':').next().unwrap_or(name);
    let there = there.strip_prefix("refs/heads/").unwrap_or(there);
    there == own || matches!(there, "HEAD" | "@")
}
