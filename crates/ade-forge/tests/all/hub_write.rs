use ade_forge::{Door, Draft, JobId, Lack, Merging};
use serde_json::json;

use crate::pretend::{Pretend, Says};
use crate::said::{HEAD, harbor, hub, pr_42};

const LIST: [&str; 2] = ["pr", "list"];
const CREATE: [&str; 2] = ["pr", "create"];

fn draft() -> Draft {
    Draft {
        branch: "feature/splits".to_owned(),
        base: "main".to_owned(),
        title: "--web, \"quotes\" and кириллица".to_owned(),
        body: "Split by percent.\n\nCloses #12\n".to_owned(),
        is_draft: true,
    }
}

fn listed(number: u64) -> Says {
    let one = json!([{
        "number": number, "state": "OPEN", "headRefOid": HEAD,
        "isCrossRepository": false, "updatedAt": "2026-12-24T10:00:00Z",
    }]);
    Says::printed(&one.to_string())
}

#[test]
fn a_pr_is_created_from_a_file_with_the_words_of_the_person() {
    let folder = tempfile::tempdir().unwrap();
    let room = Pretend::within(folder.path());
    let body = folder.path().join("body");
    let keeps = format!(
        "for word; do case \"$word\" in --body-file=*) file=${{word#--body-file=}};; esac; done\n\
         cat \"$file\" > '{0}'\nls -l \"$file\" | cut -c1-10 > '{0}.mode'\n\
         echo; echo https://github.com/harbor/app/pull/43",
        body.display()
    );
    let tool = room
        .tool("gh")
        .on(&LIST, Says::printed("[]"))
        .on(&CREATE, Says::does(&keeps));
    let made = hub(tool).create(&harbor(), &draft()).unwrap();
    assert_eq!(made, harbor().pr(43));
    assert_eq!(std::fs::read_to_string(&body).unwrap(), draft().body);
    let mode = std::fs::read_to_string(body.with_extension("mode")).unwrap();
    assert_eq!(mode.trim(), "-rw-------", "nobody else reads it");
    let calls = room.calls();
    let create = calls.iter().find(|call| call.args[1] == "create").unwrap();
    for word in [
        "--head=feature/splits",
        "--base=main",
        "--title=--web, \"quotes\" and кириллица",
        "--draft",
    ] {
        assert!(create.args.iter().any(|arg| arg == word), "{word}");
    }
}

#[test]
fn a_branch_that_has_a_pr_never_gets_a_second_one() {
    let folder = tempfile::tempdir().unwrap();
    let room = Pretend::within(folder.path());
    let known = hub(room.tool("gh").on(&LIST, listed(42)));
    assert_eq!(known.create(&harbor(), &draft()), Ok(pr_42()));
    assert!(room.lines().iter().all(|line| !line.contains("create")));
}

#[test]
fn an_answer_that_was_lost_is_looked_up_and_a_refusal_is_told() {
    let folder = tempfile::tempdir().unwrap();
    let room = Pretend::within(&folder.path().join("lost"));
    let lost = Says::failed(1, "Post \"https://api.github.com/graphql\": i/o timeout");
    let tool = room
        .tool("gh")
        .on(&LIST, Says::printed("[]"))
        .then(listed(42));
    let hub_of_the_lost = hub(tool.on(&CREATE, lost));
    assert_eq!(hub_of_the_lost.create(&harbor(), &draft()), Ok(pr_42()));

    let room = Pretend::within(&folder.path().join("refused"));
    let refused = Says::failed(1, "GraphQL: No commits between main and feature/splits");
    let tool = room.tool("gh").on(&LIST, Says::printed("[]"));
    let lack = hub(tool.on(&CREATE, refused)).create(&harbor(), &draft());
    let told = "GraphQL: No commits between main and feature/splits".to_owned();
    assert_eq!(lack, Err(Lack::Said(told)));
}

#[test]
fn a_merge_carries_what_was_seen_and_nothing_that_goes_around_the_rules() {
    for (way, flag) in [
        (Merging::Squash, "--squash"),
        (Merging::Merge, "--merge"),
        (Merging::Rebase, "--rebase"),
    ] {
        let folder = tempfile::tempdir().unwrap();
        let room = Pretend::within(folder.path());
        let hub = hub(room.tool("gh").on(&["pr", "merge"], Says::silent()));
        assert_eq!(hub.merge(&pr_42(), way, HEAD), Ok(()));
        let line =
            format!("gh pr merge 42 -R github.com/harbor/app {flag} --match-head-commit {HEAD}");
        assert_eq!(room.lines(), [line]);
    }
}

#[test]
fn a_new_commit_on_the_server_stops_the_merge() {
    let folder = tempfile::tempdir().unwrap();
    let room = Pretend::within(folder.path());
    let moved =
        "GraphQL: Head branch was modified. Review and try the merge again. (mergePullRequest)";
    let hub = hub(room.tool("gh").on(&["pr", "merge"], Says::failed(1, moved)));
    let merged = hub.merge(&pr_42(), Merging::Squash, HEAD);
    assert_eq!(merged, Err(Lack::Moved));
}

#[test]
fn jobs_of_one_run_start_together_because_a_second_word_would_be_refused() {
    let folder = tempfile::tempdir().unwrap();
    let room = Pretend::within(folder.path());
    let hub = hub(room.tool("gh").on(&["run", "rerun"], Says::silent()));
    let job = |run, job| JobId { run, job };
    hub.run_again(&pr_42(), &[job(7, 1)]).unwrap();
    let three = [job(8, 3), job(7, 1), job(7, 2)];
    hub.run_again(&pr_42(), &three).unwrap();
    assert_eq!(
        room.lines(),
        [
            "gh run rerun 7 -R github.com/harbor/app --job=1",
            "gh run rerun 7 -R github.com/harbor/app --failed",
            "gh run rerun 8 -R github.com/harbor/app --job=3",
        ]
    );
}

#[test]
fn a_branch_goes_only_while_it_stands_where_it_was_merged() {
    let place = "repos/harbor/app/git/ref/heads/fix/%2312";
    let ask = ["api", "--hostname", "github.com", place];
    let gone = ["api", "--hostname", "github.com", "-X", "DELETE"];
    let stands = |sha: &str| Says::printed(&json!({"object": {"sha": sha}}).to_string());
    let deletes = |says: Says| {
        let folder = tempfile::tempdir().unwrap();
        let room = Pretend::within(folder.path());
        let hub = hub(room.tool("gh").on(&gone, Says::silent()).on(&ask, says));
        let done = hub.delete_branch(&harbor(), "fix/#12", HEAD);
        let lines = room.lines();
        (
            done,
            lines.iter().filter(|line| line.contains("DELETE")).count(),
        )
    };
    assert_eq!(deletes(stands(HEAD)), (Ok(()), 1));
    assert_eq!(deletes(stands("9f8e7d6c")), (Err(Lack::Moved), 0));
    let missing = Says::failed(1, "gh: Not Found (HTTP 404)");
    assert_eq!(deletes(missing), (Ok(()), 0), "it is gone already");
}

#[test]
fn no_source_of_the_forge_goes_around_the_rules_or_reads_a_token() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut folders = vec![root];
    let mut read = 0;
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap();
            read += 1;
            for never in [
                "--admin",
                "\"--auto\"",
                "--delete-branch",
                "\"token\"",
                "--show-token",
            ] {
                assert!(!text.contains(never), "{never} in {}", path.display());
            }
        }
    }
    assert!(read > 10);
}
