use super::act::Act;
use super::call::Call;
use super::step::Found;
use crate::guard::on_github;

const READS: [&str; 15] = [
    "status",
    "diff",
    "log",
    "show",
    "blame",
    "rev-parse",
    "rev-list",
    "ls-files",
    "ls-tree",
    "describe",
    "shortlog",
    "reflog",
    "grep",
    "merge-base",
    "cat-file",
];
const RUNS_ANOTHER: [&str; 5] = [
    "--output",
    "--ext-diff",
    "--open-files-in-pager",
    "--textconv",
    "--filters",
];
const LOOKS: [&str; 7] = [
    "view", "list", "checks", "diff", "status", "watch", "search",
];

const LISTS_BRANCHES: [&str; 8] = [
    "--list",
    "--contains",
    "--no-contains",
    "--merged",
    "--no-merged",
    "--points-at",
    "--sort",
    "--format",
];
const MAKES_A_BRANCH: [&str; 5] = ["-t", "--track", "--no-track", "-q", "--quiet"];

pub(super) fn act(call: Call<'_>) -> Option<Found> {
    match call.program {
        "git" => Some(match git(call) {
            Some(act) if runs_a_program(call) => Found::Doubts(act),
            act => act.into(),
        }),
        "gh" | "glab" => Some(github(call).into()),
        _ => None,
    }
}

fn runs_a_program(call: Call<'_>) -> bool {
    let is = |name: &str| call.words().any(|word| word == name);
    is("rebase") && call.has_letter('x')
        || is("clone") && (call.has_letter('u') || call.has_letter('c'))
}

fn git(call: Call<'_>) -> Option<Act> {
    let mut at = 0;
    loop {
        match call.all.get(at).map(String::as_str)? {
            "-C" => at += 2,
            "--no-pager" => at += 1,
            _ => break,
        }
    }
    let call = call.after(at + 1);
    let rest = call.rest();
    let first = rest.first().copied().unwrap_or_default();
    let is_dry = call.has(&["--dry-run"]);
    Some(match call.program {
        "reflog" if matches!(first, "expire" | "delete" | "drop") => Act::ThrowChangesAway,
        "grep" if call.has_letter('O') => return None,
        read if READS.contains(&read) => {
            return (!call.has(&RUNS_ANOTHER)).then_some(Act::ReadGit);
        }
        "remote" => return rest.is_empty().then_some(Act::ReadGit),
        "add" => Act::PickForCommit,
        "rm" if call.has(&["--cached"]) => Act::PickForCommit,
        "rm" => Act::DeleteFiles,
        "merge" | "rebase" | "cherry-pick" | "revert" | "am"
            if call.has(&["--abort", "--quit"]) =>
        {
            Act::ThrowChangesAway
        }
        "commit" if call.has(&["--amend"]) => Act::RewriteCommits,
        "commit" => Act::Commit,
        "push" => push(call, &rest),
        "fetch" | "clone" => Act::FetchCommits,
        "pull" | "merge" | "cherry-pick" | "revert" | "apply" | "am" => Act::BringChanges,
        "rebase" => Act::RewriteCommits,
        "reset" if call.has(&["--hard", "--merge", "--keep"]) => Act::ThrowChangesAway,
        "reset" => Act::RewriteCommits,
        "restore" => {
            let staged = call.has(&["--staged"]) || call.has_letter('S');
            let in_the_folder = call.has(&["--worktree"]) || call.has_letter('W');
            match staged && !in_the_folder {
                true => Act::PickForCommit,
                false => Act::ThrowChangesAway,
            }
        }
        "clean" if is_dry || call.has_letter('n') => Act::LookThroughFolders,
        "clean" => Act::ThrowChangesAway,
        "checkout" => return checkout(call),
        "switch" if call.has(&["--discard-changes", "--force"]) || call.has_letter('f') => {
            Act::ThrowChangesAway
        }
        "switch" if call.has(&["--force-create"]) || call.has_letter('C') => Act::ReplaceBranch,
        "switch" => Act::SwitchBranch,
        "branch" => return branch(call, &rest),
        "worktree" => match first {
            "add" => Act::SwitchBranch,
            "list" => Act::ReadGit,
            _ => Act::ThrowChangesAway,
        },
        "stash" => match first {
            "drop" | "clear" => Act::ThrowChangesAway,
            "list" | "show" => Act::ReadGit,
            "pop" | "apply" => Act::BringChanges,
            _ => Act::PutAside,
        },
        "tag" => {
            let lists = call.has(&["--list"]) || call.has_letter('l') || rest.is_empty();
            let moves = call.has(&["--force"]) || call.has_letter('f');
            match call.has(&["--delete"]) || call.has_letter('d') {
                true => Act::DeleteTag,
                false if moves => return None,
                false if lists => Act::ReadGit,
                false => Act::Tag,
            }
        }
        _ => return None,
    })
}

fn push(call: Call<'_>, rest: &[&str]) -> Act {
    let deletes = call.has(&["--delete", "--mirror", "--prune"])
        || call.has_letter('d')
        || rest.iter().any(|word| word.starts_with(':'));
    let overwrites = call.has(&["--force", "--force-with-lease", "--force-if-includes"])
        || call.has_letter('f')
        || rest.iter().any(|word| word.starts_with('+'));
    match (deletes, overwrites) {
        (true, _) => Act::DeleteOnServer,
        (_, true) => Act::OverwriteBranch,
        _ => Act::Push,
    }
}

fn branch(call: Call<'_>, rest: &[&str]) -> Option<Act> {
    let has = |letter| call.has_letter(letter);
    let forces = has('f') || call.has(&["--force"]);
    let lists = has('l') || call.has(&LISTS_BRANCHES);
    Some(match rest.is_empty() {
        _ if has('d') || has('D') || call.has(&["--delete"]) => Act::DeleteBranch,
        _ if forces || has('M') || has('C') => Act::ReplaceBranch,
        _ if has('m') || has('c') || call.has(&["--move", "--copy"]) => return None,
        true => Act::ReadGit,
        false if lists => Act::ReadGit,
        false if call.flags().all(|flag| MAKES_A_BRANCH.contains(&flag)) => Act::CreateBranch,
        false => return None,
    })
}

fn checkout(call: Call<'_>) -> Option<Act> {
    let drops = call.has(&["--", "--force", "--ours", "--theirs", "."]) || call.has_letter('f');
    let is_new = call.has_letter('b') || call.has(&["--orphan"]);
    match (drops, is_new) {
        (true, _) => Some(Act::ThrowChangesAway),
        _ if call.has_letter('B') => Some(Act::ReplaceBranch),
        (_, true) => Some(Act::SwitchBranch),
        _ => None,
    }
}

fn github(call: Call<'_>) -> Option<Act> {
    if let Some(act) = on_github::act(call) {
        return Some(act);
    }
    let rest = call.without_values_of(&["-R", "--repo"]);
    let what = rest.first().copied()?;
    let does = rest.get(1).copied().unwrap_or_default();
    Some(match (what, does) {
        ("pr" | "mr", "create") => Act::OpenPullRequest,
        ("pr" | "mr", "checkout") => Act::SwitchBranch,
        ("auth", "token") => Act::ReadSecrets,
        ("auth", "status") => Act::ReadGithub,
        ("auth" | "alias" | "config" | "extension", _) => return None,
        ("repo", "clone") => Act::FetchCommits,
        ("api", _) => {
            let writes = [
                "-X",
                "--method",
                "-f",
                "-F",
                "--field",
                "--raw-field",
                "--input",
            ];
            let asks_only = call
                .all
                .windows(2)
                .any(|pair| matches!(pair[0].as_str(), "-X" | "--method") && pair[1] == "GET");
            match (call.has(&writes) || call.has_letter('X')) && !asks_only {
                true => Act::ChangeGithub,
                false => Act::ReadGithub,
            }
        }
        (_, "delete") => Act::DeleteOnAServer,
        (one, two) if LOOKS.contains(&one) || LOOKS.contains(&two) => Act::ReadGithub,
        _ => Act::ChangeGithub,
    })
}
