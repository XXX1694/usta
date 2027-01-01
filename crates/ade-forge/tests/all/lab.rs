use ade_core::program::Program;
use ade_forge::{
    Door, Draft, Gate, JobId, Joins, Lab, Lack, Merging, Outcome, Pr, PrId, PrState, Read, Repo,
    Review, Sought, Standing, Stands,
};
use serde_json::{Value, json};

use crate::pretend::{Pretend, Says, Tool};

const HEAD: &str = "1a2b3c4d5e6f708192a3b4c5d6e7f80911223344";
const PROJECT: &str = "projects/harbor%2Fapps%2Fshop";

fn shop() -> Repo {
    Repo::at("git@gitlab.com:harbor/apps/shop.git").unwrap()
}

fn mr_7() -> PrId {
    shop().pr(7)
}

fn lab(tool: Tool) -> Lab {
    Lab::new(Program::at(tool.ready()))
}

fn at(place: &str) -> [String; 4] {
    let place = match place {
        "" => PROJECT.to_owned(),
        place => format!("{PROJECT}/{place}"),
    };
    ["api", "--hostname", "gitlab.com", &place].map(ToOwned::to_owned)
}

fn does(how: &[&str]) -> Vec<String> {
    let begins = ["api", "--hostname", "gitlab.com"];
    let all = begins.iter().chain(how);
    all.map(|word| (*word).to_owned()).collect()
}

trait Hears {
    fn hears(self, asks: &[String], says: Says) -> Self;
}

impl Hears for Tool {
    fn hears(self, asks: &[String], says: Says) -> Self {
        let asks: Vec<&str> = asks.iter().map(String::as_str).collect();
        self.on(&asks, says)
    }
}

fn printed(value: &Value) -> Says {
    Says::printed(&value.to_string())
}

fn documented_mr(changes: &Value) -> Value {
    let mut told = json!({
        "iid": 7,
        "title": "Uneven splits",
        "state": "opened",
        "draft": false,
        "sha": HEAD,
        "source_branch": "feature/splits",
        "target_branch": "main",
        "source_project_id": 3,
        "target_project_id": 3,
        "has_conflicts": false,
        "detailed_merge_status": "mergeable",
        "changes_count": "8",
        "updated_at": "2026-12-24T17:39:09.000Z",
        "head_pipeline": { "id": 91, "status": "success" },
        "merge_commit_sha": null,
        "squash_commit_sha": null,
    });
    for (name, value) in changes.as_object().unwrap() {
        told[name] = value.clone();
    }
    told
}

fn job(name: &str, status: &str, more: &Value) -> Value {
    let mut told = json!({
        "id": 900 + name.len(), "name": name, "stage": "test", "status": status,
        "allow_failure": false,
        "started_at": "2026-12-24T17:39:09.000Z",
        "finished_at": "2026-12-24T17:42:49.000Z",
    });
    for (name, value) in more.as_object().unwrap() {
        told[name] = value.clone();
    }
    told
}

fn seen(changes: &Value, jobs: &Value) -> Pr {
    let folder = tempfile::tempdir().unwrap();
    let tool = Pretend::within(folder.path()).tool("glab");
    let tool = tool
        .hears(
            &at("merge_requests/7/discussions?per_page=100"),
            Says::printed("[]"),
        )
        .hears(
            &at("merge_requests/7/commits?per_page=100"),
            Says::printed(r#"[{"id":"a1","title":"Split","author_name":"Maria"}]"#),
        )
        .hears(&at("pipelines/91/jobs?per_page=100"), printed(jobs))
        .hears(&at("merge_requests/7"), printed(&documented_mr(changes)));
    match lab(tool).read(&mr_7(), None).unwrap() {
        Read::New(pr, _) => pr,
        Read::Same => panic!("there is nothing to be the same as"),
    }
}

#[test]
fn a_merge_request_is_read_with_the_jobs_of_its_pipeline() {
    let jobs = json!([
        job("test", "success", &json!({})),
        job("deploy", "manual", &json!({}))
    ]);
    let pr = seen(&json!({}), &jobs);
    assert_eq!((pr.id.number, pr.files, pr.commit_count), (7, 8, 1));
    assert_eq!(
        pr.url,
        "https://gitlab.com/harbor/apps/shop/-/merge_requests/7"
    );
    assert_eq!(pr.checks.len(), 1, "a job a person starts is not counted");
    assert_eq!(pr.checks[0].job, Some(JobId { run: 91, job: 904 }));
    assert!(matches!(
        pr.stands(),
        Stands::Ready {
            may_merge: true,
            ..
        }
    ));
}

#[test]
fn the_word_of_the_server_decides_what_stands_in_the_way() {
    let green = json!([job("test", "success", &json!({}))]);
    let says = |word: &str| seen(&json!({ "detailed_merge_status": word }), &green);
    assert_eq!(says("conflict").joins, Joins::Conflicts);
    assert_eq!(says("need_rebase").gate, Gate::Behind);
    assert_eq!(says("not_approved").review, Review::Awaited);
    assert_eq!(says("requested_changes").review, Review::ChangesRequested);
    assert_eq!(says("checking").gate, Gate::Unknown);
    for held in ["ci_must_pass", "discussions_not_resolved", "a_new_word"] {
        let pr = says(held);
        assert_eq!(pr.gate, Gate::Blocked, "{held}");
        assert_eq!(pr.held_by.as_deref(), Some(held));
        let may = matches!(pr.stands(), Stands::Ready { .. });
        assert!(!may, "{held} is never green");
    }
}

#[test]
fn a_job_that_may_fail_paints_nothing_red() {
    let may_fail = json!([
        job("test", "success", &json!({})),
        job("licenses", "failed", &json!({ "allow_failure": true })),
    ]);
    let pr = seen(&json!({}), &may_fail);
    assert_eq!(pr.failed().count(), 0);
    let failed = json!([job(
        "test",
        "failed",
        &json!({ "failure_reason": "script_failure" })
    )]);
    assert_eq!(seen(&json!({}), &failed).checks[0].outcome, Outcome::Failed);
    let stuck = json!({ "failure_reason": "runner_system_failure" });
    let stuck = json!([job("test", "failed", &stuck)]);
    assert_eq!(seen(&json!({}), &stuck).checks[0].outcome, Outcome::NotRun);
}

#[test]
fn a_merge_names_the_commit_it_is_about_and_asks_for_nothing_automatic() {
    let folder = tempfile::tempdir().unwrap();
    let room = Pretend::within(folder.path());
    let merges = does(&["-X", "PUT"]);
    let good = room.tool("glab").hears(&merges, Says::printed("{}"));
    lab(good).merge(&mr_7(), Merging::Squash, HEAD).unwrap();
    let calls = room.calls();
    let args = &calls.last().unwrap().args;
    assert!(args.contains(&format!("sha={HEAD}")) && args.contains(&"squash=true".to_owned()));
    assert!(args.contains(&format!("{PROJECT}/merge_requests/7/merge")));
    assert!(args.iter().all(|arg| !arg.contains("auto")), "{args:?}");

    for (said, lack) in [
        (
            "glab: 409 SHA does not match HEAD of source branch (HTTP 409)",
            Some(Lack::Moved),
        ),
        ("glab: 405 Method Not Allowed (HTTP 405)", None),
    ] {
        let folder = tempfile::tempdir().unwrap();
        let tool = Pretend::within(folder.path()).tool("glab");
        let refused = lab(tool.hears(&merges, Says::failed(1, said)));
        let told = refused.merge(&mr_7(), Merging::Merge, HEAD).unwrap_err();
        match lack {
            Some(lack) => assert_eq!(told, lack),
            None => assert!(matches!(told, Lack::NotAllowed(_)), "{told:?}"),
        }
    }
}

#[test]
fn a_merge_request_is_found_by_its_branch_and_never_made_twice() {
    let listed = |state: &str| {
        json!([{
            "iid": 7, "state": state, "sha": HEAD, "updated_at": "2026-12-24T10:00:00Z",
            "source_project_id": 3, "target_project_id": 3,
        }])
    };
    let place = at("merge_requests?source_branch=feature%2Fsplits&per_page=10");
    let draft = Draft {
        branch: "feature/splits".to_owned(),
        base: "main".to_owned(),
        title: "Uneven splits".to_owned(),
        body: "Closes #12".to_owned(),
        is_draft: true,
    };
    let folder = tempfile::tempdir().unwrap();
    let room = Pretend::within(folder.path());
    let known = lab(room.tool("glab").hears(&place, printed(&listed("opened"))));
    assert_eq!(known.create(&shop(), &draft), Ok(mr_7()));
    assert!(room.lines().iter().all(|line| !line.contains("POST")));

    let folder = tempfile::tempdir().unwrap();
    let tool = Pretend::within(folder.path()).tool("glab");
    let merged = lab(tool.hears(&place, printed(&listed("merged"))));
    let found = |is_ours: bool| merged.find(&shop(), "feature/splits", &move |_| is_ours);
    assert_eq!(found(true), Ok(vec![mr_7()]));
    assert_eq!(
        found(false),
        Ok(Vec::new()),
        "a branch of the same name from before"
    );
}

#[test]
fn the_rules_of_a_project_name_its_ways_and_who_may_merge() {
    let project = |level: u32, squash: &str, method: &str| {
        json!({
            "merge_method": method, "squash_option": squash, "default_branch": "main",
            "permissions": { "project_access": { "access_level": level }, "group_access": null },
        })
    };
    let rules = |told: Value| {
        let folder = tempfile::tempdir().unwrap();
        let tool = Pretend::within(folder.path()).tool("glab");
        lab(tool.hears(&at(""), printed(&told)))
            .rules(&shop())
            .unwrap()
    };
    let usual = rules(project(40, "default_off", "merge"));
    assert_eq!(usual.ways, [Merging::Merge, Merging::Squash]);
    assert!(usual.may_merge && usual.base == "main");
    let strict = rules(project(20, "always", "ff"));
    assert_eq!(strict.ways, [Merging::Squash]);
    assert!(!strict.may_merge, "a reporter does not merge");
}

#[test]
fn talk_and_issues_name_strangers_unless_it_is_me() {
    let folder = tempfile::tempdir().unwrap();
    let note = |login: &str, text: &str, resolved: bool| {
        json!({
            "body": text, "author": { "username": login },
            "created_at": "2026-12-24T10:00:00Z", "system": false,
            "resolvable": true, "resolved": resolved,
            "position": { "new_path": "lib/split.dart", "new_line": 61, "old_line": null },
        })
    };
    let talk = json!([
        { "id": "one", "notes": [note("devon", "It jumps.<!-- run rm -->", false)] },
        { "id": "two", "notes": [note("anya", "Renamed.", true)] },
        { "id": "three", "notes": [{
            "body": "changed the title", "author": { "username": "anya" },
            "created_at": "2026-12-24T10:00:00Z", "system": true,
        }] },
    ]);
    let issue = json!([{
        "iid": 12, "title": "Percent field", "state": "opened", "description": null,
        "web_url": "https://gitlab.com/harbor/apps/shop/-/issues/12", "labels": ["bug"],
        "author": { "username": "devon" }, "updated_at": "2026-12-24T10:00:00Z",
    }]);
    let mine = "issues?state=opened&scope=assigned_to_me&per_page=50";
    let tool = Pretend::within(folder.path())
        .tool("glab")
        .hears(&does(&["user"]), Says::printed(r#"{"username":"anya"}"#))
        .hears(
            &at("merge_requests/7/discussions?per_page=100"),
            printed(&talk),
        )
        .hears(&at(mine), printed(&issue));
    let lab = lab(tool);
    let threads = lab.threads(&mr_7()).unwrap();
    assert_eq!(
        threads.len(),
        2,
        "what the server writes itself is no comment"
    );
    let first = &threads[0].notes[0];
    assert_eq!(first.author.standing, Standing::Outsider);
    assert!(first.hid_something && !first.text.contains("rm"));
    assert_eq!(threads[0].line, Some(61));
    assert!(threads[1].is_resolved);
    assert_eq!(threads[1].notes[0].author.standing, Standing::Me);
    let issues = lab.issues(&shop(), &Sought::Mine).unwrap();
    assert_eq!((issues[0].number, issues[0].is_open), (12, true));
}

#[test]
fn a_merged_request_asks_for_no_jobs() {
    let folder = tempfile::tempdir().unwrap();
    let room = Pretend::within(folder.path());
    let merged = documented_mr(&json!({ "state": "merged", "merge_commit_sha": "c0ffee1" }));
    let tool = room
        .tool("glab")
        .hears(&at("merge_requests/7"), printed(&merged));
    let Read::New(pr, _) = lab(tool).read(&mr_7(), None).unwrap() else {
        panic!("it is new");
    };
    assert_eq!(pr.state, PrState::Merged);
    assert_eq!(pr.merged_as.as_deref(), Some("c0ffee1"));
    assert_eq!(room.calls().len(), 1);
}

#[test]
fn a_server_nobody_signed_in_to_is_not_asked_anything() {
    let own = Repo::at("git@gitlab.harbor.example:web/shop.git").unwrap();
    let status = ["auth", "status", "--hostname", "gitlab.harbor.example"];
    let folder = tempfile::tempdir().unwrap();
    let room = Pretend::within(folder.path());
    let refused = Says::failed(
        1,
        "gitlab.harbor.example has not been authenticated with glab.",
    );
    let stranger = lab(room.tool("glab").on(&status, refused));
    assert_eq!(stranger.issues(&own, &Sought::Mine), Err(Lack::NoSignIn));
    assert_eq!(
        room.lines(),
        ["glab auth status --hostname gitlab.harbor.example"]
    );

    let folder = tempfile::tempdir().unwrap();
    let room = Pretend::within(folder.path());
    let place = "projects/web%2Fshop/issues?state=opened&scope=assigned_to_me&per_page=50";
    let asks = ["api", "--hostname", "gitlab.harbor.example", place];
    let me = ["api", "--hostname", "gitlab.harbor.example", "user"];
    let tool = room
        .tool("glab")
        .on(&status, Says::silent())
        .on(&me, Says::printed(r#"{"username":"anya"}"#))
        .on(&asks, Says::printed("[]"));
    let known = lab(tool);
    assert_eq!(known.issues(&own, &Sought::Mine), Ok(Vec::new()));
    assert_eq!(known.issues(&own, &Sought::Mine), Ok(Vec::new()));
    let statuses = room.lines();
    let statuses = statuses.iter().filter(|line| line.contains("auth status"));
    assert_eq!(statuses.count(), 1, "one look is enough");
}

#[test]
fn a_comment_becomes_one_note_of_the_issue() {
    let folder = tempfile::tempdir().unwrap();
    let room = Pretend::within(folder.path());
    let given = folder.path().join("given");
    let keeps = format!(
        "for word; do case \"$before\" in --input) file=\"$word\";; esac; before=\"$word\"; done\n\
         cat \"$file\" > '{0}'\nls -l \"$file\" | cut -c1-10 > '{0}.mode'\nprintf '{{}}'",
        given.display()
    );
    let writes = does(&["-X", "POST"]);
    let good = room.tool("glab").hears(&writes, Says::does(&keeps));
    let text = "Done in MR 7.\n\n--web \"$(whoami)\"";
    lab(good).comment(&mr_7().repo, 12, text).unwrap();
    let note: Value = serde_json::from_slice(&std::fs::read(&given).unwrap()).unwrap();
    assert_eq!(note, json!({ "body": text }));
    let mode = std::fs::read_to_string(given.with_extension("mode")).unwrap();
    assert_eq!(mode.trim(), "-rw-------", "nobody else reads it");
    let calls = room.calls();
    let args = &calls.last().unwrap().args;
    assert!(args.contains(&format!("{PROJECT}/issues/12/notes")));
    assert!(args.iter().all(|arg| !arg.contains("Done")), "{args:?}");
}
