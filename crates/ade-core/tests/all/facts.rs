use ade_core::{
    AgentStatus, Cause, EventId, Fact, Line, Stage, Store, TaskSession, Toil, TraceEvent,
    TraceKind, TracePayload, Trouble,
};
use ade_words::{Told, Tongue, here};
use rusqlite::Connection;

use crate::source::{self, Kind, Token, told};

fn session() -> TaskSession {
    TaskSession::new("Sticky header", "Make it stick", "/work/atlas")
}

fn event(session: &TaskSession, kind: TraceKind, said: impl Into<Line>) -> TraceEvent {
    TraceEvent::new(session.id, Stage::Direct, "claude", kind, said)
}

#[test]
fn a_fact_lives_beside_the_english_sentence_and_comes_back_from_the_store() {
    let home = tempfile::tempdir().unwrap();
    let store = Store::open(&home.path().join("usta.db")).unwrap();
    let mut session = session();
    session.does(Told::Reading {
        file: "split.rs".to_owned(),
    });
    session.asks_for(Told::AllowTool {
        tool: "Bash".to_owned(),
        what: "cargo test".to_owned(),
    });
    store.upsert_session(&session).unwrap();
    let gate = Told::CheckRuns {
        name: "tests".to_owned(),
    };
    let row = event(&session, TraceKind::GateCheck, gate.clone());
    store.upsert_trace_event(&row).unwrap();

    let read = store.session(session.id).unwrap().unwrap();
    assert_eq!(read.activity.as_deref(), Some("Reading split.rs"));
    assert_eq!(read.attention.as_deref(), Some("Allow Bash: cargo test"));
    assert_eq!(read.toil(), Toil::Reads);
    let told = store.trace_events(session.id).unwrap();
    assert_eq!(told[0].summary, "Checking tests");
    assert_eq!(told[0].fact, Some(Fact::Told(gate)));

    let _here = here(Tongue::Russian);
    assert_eq!(read.activity_said().as_deref(), Some("Читает split.rs"));
    assert_eq!(
        read.attention_said().as_deref(),
        Some("Разрешить Bash: cargo test")
    );
    assert_eq!(told[0].said(), "Проверка tests");
}

#[test]
fn every_fact_speaks_three_tongues() {
    for (key, english) in Told::ENGLISH {
        let part = |name: &str| match matches!(name, "n" | "tries") {
            true => Some("2".to_owned()),
            false => Some(format!("<{name}>")),
        };
        let fact = Told::of(key, part).unwrap();
        for tongue in Tongue::ALL {
            let _here = here(tongue);
            let said = fact.say();
            assert!(!said.is_empty() && !said.contains('{'), "{key}: {said}");
            for (name, value) in fact.parts() {
                assert!(said.contains(&value), "{key} drops {name}: {said}");
            }
        }
        assert!(!english.is_empty());
    }
}

#[test]
fn old_rows_are_recalled() {
    let session = session();
    let _here = here(Tongue::Russian);
    for (kind, english, russian) in [
        (TraceKind::Error, "Interrupted", "Прервано"),
        (TraceKind::Error, "Context compacted", "Контекст сжат"),
        (
            TraceKind::Subagent,
            "Ended without a report",
            "Закончил без отчёта",
        ),
        (
            TraceKind::Error,
            "Plan limit used up",
            "Лимит плана исчерпан",
        ),
        (
            TraceKind::Permission,
            "Bash asks to use cargo test",
            "Bash просит разрешения: cargo test",
        ),
        (TraceKind::GateCheck, "Checking tests", "Проверка tests"),
        (TraceKind::Message, "Interrupted", "Interrupted"),
        (TraceKind::Error, "The tests are red", "The tests are red"),
        (TraceKind::Error, "npm install failed", "npm install failed"),
        (
            TraceKind::Error,
            "Running out of memory",
            "Running out of memory",
        ),
    ] {
        let row = event(&session, kind, english);
        assert_eq!(row.said(), russian, "{english}");
        assert_eq!(row.summary, english);
    }
}

#[test]
fn a_trouble_is_known_by_its_fact_and_not_by_its_words() {
    let mut session = session();
    session.agent_status = AgentStatus::NeedsYou;
    session.trouble = Some(Trouble::new(Cause::Offline));
    session.asks_for(Cause::Offline.told());
    assert!(!session.asks_in_its_terminal());
    session.attention = Some("No connection to Claude".to_owned());
    session.attention_fact = None;
    assert!(
        !session.asks_in_its_terminal(),
        "a session of an older Usta"
    );
    session.asks_for("Which port?");
    assert!(session.asks_in_its_terminal());
    let row = event(&session, TraceKind::Error, Cause::Offline.told());
    assert!(row.is_about(&Told::Offline) && !row.is_about(&Told::Overloaded));
}

#[test]
fn a_fact_of_a_later_usta_leaves_the_english_sentence() {
    let home = tempfile::tempdir().unwrap();
    let file = home.path().join("usta.db");
    let store = Store::open(&file).unwrap();
    let session = session();
    store.upsert_session(&session).unwrap();
    let row = event(&session, TraceKind::Error, Told::Interrupted)
        .with_id(EventId::new())
        .with_payload(TracePayload::None);
    store.upsert_trace_event(&row).unwrap();
    drop(store);
    let raw = Connection::open(&file).unwrap();
    raw.execute(
        r#"UPDATE trace_events SET fact = '{"is":"from_later"}', summary = 'Something newer'"#,
        [],
    )
    .unwrap();
    drop(raw);
    let read = Store::open(&file)
        .unwrap()
        .trace_events(session.id)
        .unwrap();
    assert_eq!(
        (read[0].fact.clone(), read[0].said()),
        (None, "Something newer".to_owned())
    );
}

const SENTENCES: [&str; 3] = ["summary", "activity", "attention"];
const LOOKS: [&str; 6] = [
    "starts_with",
    "ends_with",
    "contains",
    "strip_prefix",
    "split_once",
    "eq_ignore_ascii_case",
];

fn decides(tokens: &[Token]) -> bool {
    let is_a_sentence = tokens[0].is(".")
        && tokens.len() > 3
        && SENTENCES.contains(&tokens[1].text.as_str())
        && !tokens[2].is("(");
    let ends = |token: &Token| [";", "{", "}", ","].iter().any(|end| token.is(end));
    let is_fixed = |token: Option<&Token>| {
        token.is_some_and(|token| {
            let is_const = token.text.len() > 2
                && token
                    .text
                    .chars()
                    .all(|it| it.is_ascii_uppercase() || it == '_');
            (token.kind == Kind::Text && !token.text.is_empty()) || is_const
        })
    };
    let rest: Vec<&Token> = tokens
        .iter()
        .skip(2)
        .take_while(|token| !ends(token))
        .collect();
    is_a_sentence
        && (0..rest.len()).any(|at| {
            let next = |by: usize| rest.get(at + by).copied();
            let is_same =
                next(1).is_some_and(|it| it.is("=")) && (rest[at].is("=") || rest[at].is("!"));
            let after = match next(2).is_some_and(|it| it.is("Some")) {
                true => next(4),
                false => next(2),
            };
            let is_looked_into = LOOKS.contains(&rest[at].text.as_str()) && is_fixed(next(2));
            (is_same && is_fixed(after)) || is_looked_into
        })
}

#[test]
fn no_sentence_decides() {
    let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut found = Vec::new();
    for name in ["ade-core", "ade-bridge", "ade-ui", "ade-mcp", "ade-board"] {
        for file in source::files(&crates.join(name).join("src")) {
            let tokens = source::read(&file);
            let lines = (0..tokens.len()).filter(|at| decides(&tokens[*at..]));
            found.extend(lines.map(|at| format!("{}:{}", file.display(), tokens[at].line)));
        }
    }
    assert!(
        found.is_empty(),
        "ask the fact, not the sentence:\n{}",
        found.join("\n")
    );
    let sees = |text: &str| decides(&source::tokens(text));
    assert!(sees(".summary == LEFT"));
    assert!(sees(".activity.as_deref() == Some(\"Interrupted\")"));
    assert!(sees(".attention.starts_with(\"Allow \")"));
    assert!(!sees(".summary == text"));
    assert!(told(&source::tokens("a b"), &["a", "b"]));
}

#[test]
fn a_deed_keeps_its_name_through_every_tense() {
    let session = session();
    let input = serde_json::json!({ "target": "Harbor" });
    let deed = Fact::Deed {
        tool: "usta: open_app".to_owned(),
        named: Some("Harbor".to_owned()),
    };
    let row = event(&session, TraceKind::ToolCall, deed);
    let running = row.clone().with_payload(TracePayload::Tool {
        tool: "usta: open_app".to_owned(),
        input,
        output: None,
        status: ade_core::ToolStatus::Running,
    });
    assert_eq!(running.said(), "Opening Harbor");
    let mut done = running.finished();
    done.summary = done.deed_in(ade_core::deeds::Tense::Done).unwrap();
    assert_eq!(done.summary, "Opened Harbor");
    assert_eq!(
        done.deed_in(ade_core::deeds::Tense::Asked).as_deref(),
        Some("Open Harbor")
    );
    done.summary = "Tapped Sign in".to_owned();
    assert_eq!(
        done.deed_in(ade_core::deeds::Tense::Done),
        None,
        "another sentence"
    );
}

#[test]
fn why_a_session_was_not_resumed_is_told_in_the_tongue_of_the_moment() {
    let mut session = session();
    session.does(Told::NotResumed {
        why: "The worktree of this session was removed".to_owned(),
    });
    let english = "Not resumed. The worktree of this session was removed";
    assert_eq!(session.activity.as_deref(), Some(english));
    let _here = here(Tongue::Russian);
    assert_eq!(
        session.activity_said().as_deref(),
        Some("Не возобновилась. Рабочую копию этой сессии удалили")
    );
    session.does(Told::NotResumed {
        why: "Something nobody wrote down".to_owned(),
    });
    let said = session.activity_said().unwrap();
    assert_eq!(said, "Не возобновилась. Something nobody wrote down");
}
