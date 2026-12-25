use crate::wish::Act;
use crate::wish::call::Call;

const VALUED_IN_API: [&str; 16] = [
    "-X",
    "--method",
    "-f",
    "--raw-field",
    "-F",
    "--field",
    "-H",
    "--header",
    "--input",
    "-q",
    "--jq",
    "-t",
    "--template",
    "--cache",
    "-p",
    "--hostname",
];
const SENDS: [&str; 5] = ["-f", "--raw-field", "-F", "--field", "--input"];
const MERGES: [&str; 3] = [
    "mergePullRequest",
    "mergeBranch",
    "enablePullRequestAutoMerge",
];

pub(crate) fn act(call: Call<'_>) -> Option<Act> {
    if call.has(&["--help", "-h"]) {
        return None;
    }
    match call.program {
        "gh" => on_github(call),
        "glab" => on_gitlab(call),
        _ => None,
    }
}

fn on_github(call: Call<'_>) -> Option<Act> {
    let rest = call.without_values_of(&["-R", "--repo"]);
    let what = rest.first().copied()?;
    let does = rest.get(1).copied().unwrap_or_default();
    Some(match (what, does) {
        ("pr", "merge") => Act::MergePullRequest,
        ("release", "create" | "new") if is_a_draft(call) => return None,
        ("release", "create" | "new") => Act::PublishRelease,
        ("release", "upload") if call.has(&["--clobber"]) => Act::PublishRelease,
        ("release", "edit") if call.words().any(|word| word == "--draft=false") => {
            Act::PublishRelease
        }
        ("release" | "repo" | "secret" | "issue", "delete" | "remove") => Act::DeleteOnAServer,
        ("repo", "edit" | "rename" | "archive") => Act::ChangeRepository,
        ("secret", "set") => Act::ChangeSecret,
        ("workflow", "run") => Act::StartWorkflow,
        ("api", _) => return through_the_api(call),
        _ => return None,
    })
}

fn on_gitlab(call: Call<'_>) -> Option<Act> {
    let rest = call.without_values_of(&["-R", "--repo"]);
    match rest.as_slice() {
        ["mr", "merge" | "accept", ..] => Some(Act::MergePullRequest),
        ["release", "create" | "upload", ..] => Some(Act::PublishRelease),
        ["repo" | "release" | "variable" | "issue", "delete", ..] => Some(Act::DeleteOnAServer),
        ["variable", "set" | "update", ..] => Some(Act::ChangeSecret),
        ["api", ..] => through_the_api(call),
        _ => None,
    }
}

fn is_a_draft(call: Call<'_>) -> bool {
    call.words()
        .any(|word| matches!(word, "--draft" | "--draft=true" | "-d"))
}

fn through_the_api(call: Call<'_>) -> Option<Act> {
    let told = call.without_values_of(&VALUED_IN_API);
    let path = told.get(1)?.trim_end_matches('/');
    if path == "graphql" {
        return by_a_mutation(call);
    }
    let method = call.value_of(Some('X'), &["--method"]);
    let method = method.map(str::to_uppercase);
    match method.as_deref() {
        Some("DELETE") => Some(Act::DeleteOnAServer),
        Some("GET" | "HEAD") => None,
        None if !call.has(&SENDS) => None,
        Some("PATCH") if path.contains("/git/refs/") => {
            let is_forced = call.words().any(|word| word == "force=true");
            is_forced.then_some(Act::OverwriteBranch)
        }
        None | Some("POST") if path.ends_with("/releases") => {
            let is_a_draft = call.words().any(|word| word == "draft=true");
            (!is_a_draft).then_some(Act::PublishRelease)
        }
        _ => {
            let merges = path.ends_with("/merge") || path.ends_with("/merges");
            merges.then_some(Act::MergePullRequest)
        }
    }
}

fn by_a_mutation(call: Call<'_>) -> Option<Act> {
    let asked = call.all.join(" ");
    if !asked.contains("mutation") {
        return None;
    }
    if MERGES.iter().any(|name| asked.contains(name)) {
        return Some(Act::MergePullRequest);
    }
    asked.contains("delete").then_some(Act::DeleteOnAServer)
}
