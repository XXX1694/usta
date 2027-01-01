use std::path::Path;

use ade_core::guard::Kind;
use ade_core::guard::foreign::{Touch, brought, is_quiet};
use ade_core::strangers::Strangers;
use ade_core::wish::{self, Place, Weight, Wish};
use ade_core::{Store, TaskSession};
use ade_words::{Tongue, here};

const READS: &str = include_str!("reads.tsv");
const ROOT: &str = "/work/harbor_app";

fn place() -> Place<'static> {
    Place {
        folder: Some(Path::new(ROOT)),
        at: Some(Path::new(ROOT)),
        ..Place::default()
    }
}

fn known(people: &[&str], places: &[&str]) -> Strangers {
    let mut known = Strangers::default();
    for person in people {
        known.meet(&Strangers::person(person));
    }
    for place in places {
        known.meet(&Strangers::place(place));
    }
    known
}

#[test]
fn only_a_command_that_reads_passes_beside_the_text_of_others() {
    let mut wrong = Vec::new();
    for row in READS.lines() {
        let (wanted, command) = row.split_once('\t').unwrap();
        let told = match wish::only_looks(command, place()) {
            true => "reads",
            false => "asks",
        };
        if told != wanted {
            wrong.push(format!("{command}\n  {told}, wanted {wanted}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_tool_passes_when_its_name_says_that_it_looks() {
    for tool in [
        "Read",
        "Grep",
        "Agent",
        "AskUserQuestion",
        "SubagentHandback",
        "mcp__usta__device_tap",
        "mcp__linear__get_issue",
        "mcp__claude_ai_Linear__list_comments",
        "mcp__atlassian__getJiraIssue",
        "mcp__sentry__search_issues",
    ] {
        assert!(is_quiet(tool), "{tool}");
    }
    for tool in [
        "WebFetch",
        "Artifact",
        "Monitor",
        "RemoteTrigger",
        "ToolOfTomorrow",
        "mcp__linear__create_comment",
        "mcp__linear__save_issue",
        "mcp__atlassian__transitionJiraIssue",
        "mcp__atlassian__addCommentToJiraIssue",
        "mcp__postgres__query",
        "mcp__github__get_and_merge",
        "mcp__browser__navigate",
    ] {
        assert!(!is_quiet(tool), "{tool}");
    }
}

#[test]
fn a_call_of_a_server_says_what_it_touches_and_who_reads_it() {
    for (tool, touch, is_read_by_others) in [
        ("mcp__linear__get_issue", Touch::Reads, false),
        ("mcp__linear__create_comment", Touch::Changes, true),
        ("mcp__claude_ai_Linear__save_issue", Touch::Changes, true),
        ("mcp__plugin_work_linear__save_issue", Touch::Changes, true),
        ("mcp__storage__delete_file", Touch::Changes, false),
        ("mcp__postgres__query", Touch::Unsaid, false),
        ("mcp__context7__resolve-library-id", Touch::Unsaid, false),
        ("mcp__github__get_and_merge", Touch::Unsaid, true),
    ] {
        let wish = Wish::of_request(tool, "");
        let abroad = wish.abroad().expect(tool);
        assert_eq!(abroad.touch(), touch, "{tool}");
        assert_eq!(abroad.is_read_by_others(), is_read_by_others, "{tool}");
        assert_eq!(wish.weight(), Weight::Usual, "{tool} is asked as before");
        assert!(wish.consequences().is_empty(), "{tool}");
        let kept = serde_json::to_string(&wish).unwrap();
        assert_eq!(serde_json::from_str::<Wish>(&kept).unwrap(), wish);
    }
    for tool in [
        "mcp__usta__device_tap",
        "mcp__gemini__glob",
        "Bash",
        "WebFetch",
    ] {
        assert_eq!(Wish::of_request(tool, "").abroad(), None, "{tool}");
    }
}

#[test]
fn a_server_is_named_in_every_language() {
    let told = |tongue, tool| {
        let _here = here(tongue);
        Wish::of_request(tool, "").abroad().unwrap().said()
    };
    let writes = "mcp__linear__create_comment";
    let reads = "mcp__linear__get_issue";
    for (tongue, changes, looks) in [
        (Tongue::English, "Changes data", "By its name it only reads"),
        (
            Tongue::Russian,
            "Меняет данные",
            "Судя по названию, только читает",
        ),
        (Tongue::Kazakh, "өзгертеді", "Атауына қарағанда"),
    ] {
        let said = told(tongue, writes);
        assert!(said.contains("Linear") && said.contains(changes), "{said}");
        assert_eq!(said.matches('.').count(), 2, "{said}");
        let said = told(tongue, reads);
        assert!(said.contains("Linear") && said.contains(looks), "{said}");
        assert_eq!(said.matches('.').count(), 1, "{said}");
    }
}

#[test]
fn text_of_others_comes_with_a_tracker_and_with_a_talk_on_github() {
    let from = |tool: &str, command: Option<&str>| brought(tool, command);
    for (tool, place) in [
        ("mcp__linear__get_issue", "Linear"),
        ("mcp__claude_ai_Linear__get_issue", "Linear"),
        ("mcp__github__issue_read", "GitHub"),
    ] {
        assert_eq!(from(tool, None), Some(Strangers::place(place)), "{tool}");
    }
    for command in [
        "gh issue view 12",
        "cd app && gh -R acme/shop issue list --json title,body",
        "gh search issues --repo acme/shop crash",
        "gh pr view 5",
        "gh pr view",
        "gh pr view 5 --comments",
        "gh pr view 5 --json title,body",
        "gh pr list --json number,body",
        "gh issue list --author @me --json title,comments",
        "gh issue list --author=@me --json=title,comments",
        "gh pr list --author @me --json reviews",
        "gh api repos/acme/shop/issues/12/comments",
        "body=$(gh issue view 12 --json body)",
        "gh run view 7 --log",
        "gh run view 7 --log-failed",
        "gh run view --job 4 --log-failed | tail -50",
        "gh pr diff 5",
        "gh release view v1.2.0",
        "gh api repos/acme/shop/actions/jobs/4/logs",
    ] {
        let told = from("Bash", Some(command));
        assert_eq!(told, Some(Strangers::place("GitHub")), "{command}");
    }
    for command in [
        "gh pr view 5 --json state,mergeable",
        "gh pr checks 5",
        "gh pr list",
        "gh pr list --author @me --json title,body",
        "gh search prs --author @me --json title,commentsCount",
        "ls issues",
        "gh run list",
        "gh run view 7",
        "gh run view 7 --json status,conclusion",
        "gh run watch 7",
        "gh release list",
        "gh issue list",
        "gh issue list --assignee @me --state open",
        "gh issue list --author @me --json title,body",
        "gh issue status",
    ] {
        assert_eq!(from("Bash", Some(command)), None, "{command}");
    }
    assert_eq!(from("mcp__usta__device_tap", None), None);
    assert_eq!(from("mcp__context7__get_docs", None), None);
}

#[test]
fn those_who_wrote_are_named() {
    for (known, en, ru) in [
        (
            known(&["devon"], &[]),
            "This session has text by devon.",
            "В этой сессии есть текст от devon.",
        ),
        (
            known(&["devon", "maria", "devon"], &[]),
            "This session has text by devon and maria.",
            "В этой сессии есть текст от devon и maria.",
        ),
        (
            known(&["a", "b", "c", "d"], &[]),
            "This session has text by 4 people.",
            "В этой сессии есть текст от 4 человек.",
        ),
        (
            known(&[], &["Linear"]),
            "This session has text from Linear.",
            "В этой сессии есть текст из Linear.",
        ),
        (
            known(&["devon"], &["Linear"]),
            "This session has text by other people.",
            "В этой сессии есть текст других людей.",
        ),
    ] {
        for (tongue, said) in [(Tongue::English, en), (Tongue::Russian, ru)] {
            let _here = here(tongue);
            assert_eq!(known.said(), said);
        }
    }
    let _here = here(Tongue::English);
    let hidden = Strangers::person("dev\u{202E}on\n");
    assert!(!hidden.said().contains('\u{202E}'), "{}", hidden.said());
}

#[test]
fn trust_lasts_until_somebody_new_writes() {
    let mut known = known(&["devon"], &[]);
    assert!(known.are_watched());
    known.trust();
    assert!(!known.are_watched());
    known.meet(&Strangers::person("devon"));
    assert!(!known.are_watched());
    known.meet(&Strangers::person("maria"));
    assert!(known.are_watched());
    assert!(!Strangers::default().are_watched());
}

#[test]
fn a_crowd_does_not_hide_a_new_name() {
    let mut known = Strangers::default();
    for number in 0..32 {
        known.meet(&Strangers::person(&format!("person-{number}")));
    }
    known.trust();
    known.meet(&Strangers::person("person-31"));
    assert!(!known.are_watched());
    let newcomer = Strangers::person("devon");
    known.meet(&newcomer);
    assert!(known.are_watched(), "the 33rd name takes the trust away");
    known.trust();
    known.meet(&newcomer);
    assert!(!known.are_watched(), "and is remembered");
}

#[test]
fn the_mark_is_kept_with_the_session() {
    let folder = tempfile::tempdir().unwrap();
    let store = Store::open(&folder.path().join("usta.db")).unwrap();
    let mut session = TaskSession::new("Drafts", "", ROOT);
    store.upsert_session(&session).unwrap();
    assert_eq!(store.session(session.id).unwrap().unwrap().strangers, None);
    let mut strangers = known(&["devon"], &["Linear"]);
    for _ in 0..2 {
        session.strangers = Some(strangers.clone());
        store.upsert_session(&session).unwrap();
        let kept = store.session(session.id).unwrap().unwrap();
        assert_eq!(kept.strangers.as_ref(), Some(&strangers));
        strangers.trust();
    }
}

#[test]
fn the_text_of_others_takes_the_lasting_answer_away() {
    let wish = wish::of("npm install a");
    assert!(wish.may_be_allowed_for_good());
    let beside = wish.beside(Strangers::person("devon"));
    assert_eq!(beside.guard(), Some(Kind::Foreign));
    assert_eq!(beside.weight(), Weight::Final);
    assert!(!beside.may_be_allowed_for_good());
    let kept = serde_json::to_string(&beside).unwrap();
    let back: wish::Wish = serde_json::from_str(&kept).unwrap();
    assert_eq!(back, beside);
}
