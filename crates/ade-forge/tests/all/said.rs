use ade_core::program::Program;
use ade_forge::{Hub, PrId, Repo};
use serde_json::{Value, json};

use crate::pretend::{Pretend, Says, Tool};

pub const HEAD: &str = "1a2b3c4d5e6f708192a3b4c5d6e7f80911223344";
pub const PULLS: &str = "repos/harbor/app/pulls/42";

pub fn runs() -> String {
    format!("repos/harbor/app/commits/{HEAD}/check-runs?per_page=100")
}

pub fn statuses() -> String {
    format!("repos/harbor/app/commits/{HEAD}/status")
}

pub fn harbor() -> Repo {
    Repo::at("git@github.com:harbor/app.git").unwrap()
}

pub fn pr_42() -> PrId {
    harbor().pr(42)
}

pub fn hub(tool: Tool) -> Hub {
    Hub::new(Program::at(tool.ready()))
}

pub fn run(name: &str, status: &str, conclusion: &str, job: u64) -> Value {
    json!({
        "__typename": "CheckRun",
        "name": name,
        "workflowName": "ci",
        "status": status,
        "conclusion": conclusion,
        "startedAt": "2026-12-24T17:39:09Z",
        "completedAt": "2026-12-24T17:42:49Z",
        "detailsUrl": format!("https://github.com/harbor/app/actions/runs/7/job/{job}"),
    })
}

pub fn pr(changes: Value) -> Value {
    let mut told = json!({
        "number": 42,
        "url": "https://github.com/harbor/app/pull/42",
        "title": "Uneven splits for shared expenses",
        "state": "OPEN",
        "isDraft": false,
        "mergeable": "MERGEABLE",
        "mergeStateStatus": "CLEAN",
        "reviewDecision": "",
        "latestReviews": [],
        "headRefName": "feature/uneven-splits",
        "headRefOid": HEAD,
        "baseRefName": "main",
        "isCrossRepository": false,
        "mergeCommit": null,
        "closingIssuesReferences": [{"id": "I_1", "number": 12, "url": "https://github.com/harbor/app/issues/12"}],
        "statusCheckRollup": [],
        "commits": [{
            "authoredDate": "2026-12-24T17:39:01Z",
            "authors": [{"email": "maria@harbor.example", "id": "U_1", "login": "maria", "name": "Maria"}],
            "committedDate": "2026-12-24T17:39:01Z",
            "messageBody": "",
            "messageHeadline": "Split by percent",
            "oid": HEAD,
        }],
        "changedFiles": 8,
        "additions": 99,
        "deletions": 10,
        "updatedAt": "2026-12-24T17:48:05Z",
    });
    if let (Some(told), Value::Object(changes)) = (told.as_object_mut(), changes) {
        told.extend(changes);
    }
    told
}

pub fn answered(mark: &str, body: &Value) -> Says {
    Says::printed(&format!(
        "HTTP/2.0 200 OK\r\nEtag: {mark}\r\nX-Ratelimit-Remaining: 4935\r\n\r\n{body}"
    ))
}

pub fn same() -> Says {
    Says::does("printf 'HTTP/2.0 304 Not Modified\\r\\n\\r\\n'\necho 'gh: HTTP 304' >&2\nexit 1")
}

pub fn api(place: &str) -> [&str; 5] {
    ["api", "--hostname", "github.com", "-i", place]
}

pub fn plain_api(place: &str) -> [&str; 4] {
    ["api", "--hostname", "github.com", place]
}

pub fn quiet_talk() -> Value {
    json!({"data": {"repository": {"pullRequest": {
        "isInMergeQueue": false,
        "reviewThreads": {"nodes": []},
    }}}})
}

pub fn marks(room: &Pretend) -> Tool {
    let head = json!({"number": 42, "head": {"sha": HEAD}});
    room.tool("gh")
        .on(&api(PULLS), answered("\"pr-1\"", &head))
        .on(
            &api(&runs()),
            answered("W/\"runs-1\"", &json!({"total_count": 0})),
        )
        .on(
            &api(&statuses()),
            answered("\"status-1\"", &json!({"state": "pending"})),
        )
}

pub fn told(room: &Pretend, pr: &Value) -> Tool {
    marks(room)
        .on(&["pr", "view", "42"], Says::printed(&pr.to_string()))
        .on(
            &["api", "--hostname", "github.com", "graphql"],
            Says::printed(&quiet_talk().to_string()),
        )
}
