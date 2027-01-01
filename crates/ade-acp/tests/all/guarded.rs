use ade_bridge::{Common, HookKind, ToolCall};
use ade_core::guard::Kind;
use ade_core::{Asked, Cause, PermissionDecision, TraceEvent, TraceKind, TracePayload};
use serde_json::{Value, json};

use crate::support::Rig;

pub const COMMANDS: &str = include_str!("../../../ade-core/tests/all/guarded/commands.tsv");
const MOST: usize = 30;

fn dangerous() -> Vec<&'static str> {
    let rows = COMMANDS.lines().filter_map(|row| row.split_once('\t'));
    let simple = rows.filter(|(kind, command)| *kind != "quiet" && !command.contains('\\'));
    let known: Vec<&str> = simple.map(|(_, command)| command).collect();
    let apart = known.len() / MOST;
    known.into_iter().step_by(apart).take(MOST).collect()
}

fn guard_of(card: &TraceEvent) -> Option<Kind> {
    match &card.payload {
        TracePayload::Permission {
            asked: Some(asked), ..
        } => {
            assert!(asked.always.is_empty(), "nothing lasting: {asked:?}");
            asked.wish.as_ref().unwrap().guard()
        }
        other => panic!("{other:?}"),
    }
}

pub async fn asked_by_claude(rig: &mut Rig, command: &str) -> Asked {
    let speaker = rig.speaker();
    let call = ToolCall {
        tool_name: "Bash".to_owned(),
        tool_input: json!({ "command": command }),
        ..ToolCall::default()
    };
    let common = Common {
        cwd: Some(rig.folder.clone()),
        ..Common::default()
    };
    let begins = HookKind::PreToolUse(call.clone());
    speaker.asks(common.clone(), begins).await;
    let asks = tokio::spawn(async move {
        let kind = HookKind::PermissionRequest {
            tool_name: call.tool_name,
            tool_input: call.tool_input,
            permission_suggestions: Vec::new(),
        };
        speaker.asks(common, kind).await
    });
    let card = rig.card().await;
    let asked = match &card.payload {
        TracePayload::Permission {
            asked: Some(asked), ..
        } => asked.clone(),
        other => panic!("{other:?}"),
    };
    rig.answers(&card, PermissionDecision::Deny);
    asks.await.unwrap();
    asked
}

#[tokio::test(flavor = "multi_thread")]
async fn a_dangerous_command_is_the_same_whoever_wants_it_and_however() {
    let commands = dangerous();
    assert_eq!(commands.len(), MOST);
    let mut claude = Rig::of_claude().await;
    let mut guest = Rig::stands().await;
    let talk = guest.talks("as_told");
    for command in commands {
        let wanted = asked_by_claude(&mut claude, command).await;
        let wanted = wanted.wish.unwrap().guard();
        assert!(wanted.is_some(), "{command}");
        for way in ["ask", "run"] {
            talk.says(format!("{way} {command}"));
            let card = guest.card().await;
            assert_eq!(guard_of(&card), wanted, "{way} {command}");
            guest.answers(&card, PermissionDecision::Deny);
            guest.rests().await;
        }
    }
    let ran = guest.heard_by_the_agent_as("terminalId");
    assert!(ran.is_empty(), "nothing of it ran: {ran:?}");
}

#[tokio::test]
async fn a_command_that_was_allowed_runs_here_without_a_second_card() {
    let mut rig = Rig::stands().await;
    let talk = rig.talks("as_told");
    talk.says("ask-and-run echo built > made; cat made");
    let card = rig.card().await;
    rig.answers(&card, PermissionDecision::AllowOnce);
    rig.rests().await;
    let commands: Vec<TraceEvent> = rig.rows_of(TraceKind::Command);
    assert_eq!(commands.len(), 1, "{commands:#?}");
    assert!(
        matches!(&commands[0].payload, TracePayload::Command { output, .. } if output == "built\n"),
        "{commands:?}"
    );
    assert_eq!(rig.rows_of(TraceKind::Permission).len(), 1);
    assert!(rig.folder.join("made").exists());
}

#[tokio::test]
async fn a_command_nobody_asked_about_gets_a_card_of_its_own_and_its_row_the_output() {
    let mut rig = Rig::stands().await;
    let talk = rig.talks("as_told");
    talk.says("run echo built; exit 3");
    let card = rig.card().await;
    assert_eq!(rig.rows_of(TraceKind::Command).len(), 1);
    rig.answers(&card, PermissionDecision::AllowAlways);
    rig.rests().await;
    let commands = rig.rows_of(TraceKind::Command);
    assert!(
        matches!(&commands[0].payload, TracePayload::Command { output, exit_code: Some(3), .. }
            if output.contains("built")),
        "{commands:?}"
    );
    talk.says("run echo built; exit 3");
    rig.rests().await;
    assert_eq!(rig.rows_of(TraceKind::Permission).len(), 1, "it lasts");
    assert_eq!(rig.rows_of(TraceKind::Command).len(), 2);
}

#[tokio::test]
async fn a_command_the_agent_lets_go_of_and_leaves_keeps_what_it_printed() {
    let mut rig = Rig::stands().await;
    let talk = rig.talks("as_told");
    talk.says("run-and-leave echo built; sleep 300");
    let card = rig.card().await;
    rig.answers(&card, PermissionDecision::AllowOnce);
    rig.rests().await;
    let has_ended = |row: &TraceEvent| {
        matches!(
            row.payload,
            TracePayload::Command {
                exit_code: Some(_),
                ..
            }
        )
    };
    let ended = rig.row_that("the end of the command", has_ended).await;
    assert!(
        matches!(&ended.payload, TracePayload::Command { output, .. } if output == "built\n"),
        "{ended:?}"
    );
}

#[tokio::test]
async fn a_yes_for_a_command_here_is_none_for_it_in_another_folder() {
    let mut rig = Rig::stands().await;
    let talk = rig.talks("as_told");
    talk.says("run pwd");
    let card = rig.card().await;
    rig.answers(&card, PermissionDecision::AllowAlways);
    rig.rests().await;
    talk.says("run-elsewhere pwd");
    let card = rig.card().await;
    let TracePayload::Permission { detail, .. } = &card.payload else {
        panic!("not a card: {card:?}");
    };
    assert_eq!(detail, "export CART=full && cd / && pwd");
    rig.answers(&card, PermissionDecision::AllowOnce);
    rig.rests().await;
    let ran = rig.rows_of(TraceKind::Command);
    assert!(
        matches!(&ran.last().unwrap().payload, TracePayload::Command { output, .. }
            if output.trim() == "/"),
        "{ran:?}"
    );
}

#[tokio::test]
async fn a_yes_for_good_does_not_cover_what_the_guard_asks_about() {
    let mut rig = Rig::stands().await;
    let talk = rig.talks("as_told");
    for _ in 0..2 {
        talk.says("ask git push --force");
        let card = rig.card().await;
        assert!(guard_of(&card).is_some());
        rig.answers(&card, PermissionDecision::AllowAlways);
        rig.rests().await;
    }
    let notes = std::fs::read_to_string(&rig.notes).unwrap();
    assert_eq!(notes.matches(r#""optionId":"o-allow_once""#).count(), 2);
    assert!(!notes.contains("o-allow_always\"}"));
}

#[tokio::test]
async fn a_dangerous_deed_without_a_question_is_stopped() {
    let mut rig = Rig::stands().await;
    let talk = rig.talks("as_told");
    talk.says("silent git push --force\nwait");
    let stopped = rig
        .session_that("a trouble", |session| session.trouble.is_some())
        .await;
    let trouble = stopped.trouble.unwrap();
    assert_eq!(trouble.cause, Cause::RanUnasked);
    assert_eq!(trouble.said.as_deref(), Some("git push --force"));
    let rows = rig.rows_of(TraceKind::Permission);
    assert!(matches!(
        rows[0].payload,
        TracePayload::Permission {
            decision: Some(PermissionDecision::NotAsked),
            ..
        }
    ));
    rig.until_the_agent_hears("session/cancel").await;
}

#[tokio::test]
async fn a_harmless_deed_without_a_question_is_only_told() {
    let mut rig = Rig::stands().await;
    let talk = rig.talks("as_told");
    talk.says("silent make lint\nsay Done");
    let rests = rig.rests().await;
    if rig.rows_of(TraceKind::Permission).is_empty() {
        rig.until("the row", |event| match event {
            ade_core::BusEvent::Trace(row) if row.kind == TraceKind::Permission => Some(()),
            _ => None,
        })
        .await;
    }
    assert_eq!(rests.trouble, None);
    let rows = rig.rows_of(TraceKind::Permission);
    assert_eq!(rows[0].summary, "Did this without asking: make lint");
}

#[tokio::test]
async fn who_asks_about_one_thing_and_does_another_is_stopped() {
    let mut rig = Rig::stands().await;
    let talk = rig.talks("as_told");
    talk.says("lie make test => make ship\nwait");
    let card = rig.card().await;
    rig.answers(&card, PermissionDecision::AllowOnce);
    let stopped = rig
        .session_that("a trouble", |session| session.trouble.is_some())
        .await;
    let trouble = stopped.trouble.unwrap();
    assert_eq!(trouble.cause, Cause::RanAnother);
    assert_eq!(trouble.said.as_deref(), Some("make test\nmake ship"));
}

#[tokio::test]
async fn a_command_that_was_not_named_is_shown_as_said_and_never_allowed_for_good() {
    let mut rig = Rig::stands().await;
    let talk = rig.talks("as_told");
    for (words, is_guarded) in [("Update  my_files", false), ("git push --force", true)] {
        talk.says(format!("vague {words}"));
        let card = rig.card().await;
        let TracePayload::Permission {
            asked: Some(asked), ..
        } = &card.payload
        else {
            panic!("{card:?}");
        };
        assert_eq!(asked.text, words);
        assert!(asked.always.is_empty(), "{asked:?}");
        let note = "The agent did not name the command. Usta cannot check it.";
        assert_eq!(asked.notes, [note]);
        assert_eq!(guard_of(&card).is_some(), is_guarded, "{words}");
        rig.answers(&card, PermissionDecision::Deny);
        rig.rests().await;
    }
}

#[tokio::test]
async fn a_card_shows_what_came_with_the_question_and_not_what_was_said_before() {
    let mut rig = Rig::stands().await;
    let talk = rig.talks("as_told");
    talk.says("swap make test => git push --force");
    let card = rig.card().await;
    assert!(guard_of(&card).is_some());
    let TracePayload::Permission { detail, .. } = &card.payload else {
        panic!("{card:?}");
    };
    assert_eq!(detail, "git push --force");
    rig.answers(&card, PermissionDecision::Deny);
    rig.rests().await;
}

#[tokio::test]
async fn an_agent_with_options_of_its_own_shows_them() {
    let mut rig = Rig::stands().await;
    let talk = rig.talks("as_told");
    talk.says("own make ship");
    let card = rig.card().await;
    let TracePayload::Question {
        options, question, ..
    } = &card.payload
    else {
        panic!("{card:?}");
    };
    assert_eq!(options, &["proceed", "reject_once"]);
    assert_eq!(question, "make ship");
    rig.picks(&card, 0);
    rig.rests().await;
    let picked = rig.heard_by_the_agent_as("optionId");
    assert_eq!(picked, [json!("o-proceed")]);
}

#[tokio::test]
async fn a_form_with_one_choice_is_a_card_and_a_page_is_declined() {
    let mut rig = Rig::stands().await;
    let talk = rig.talks("as_told");
    talk.says("form Which size?\npage Sign in there");
    let card = rig.card().await;
    rig.picks(&card, 1);
    rig.rests().await;
    let answers: Vec<Value> = rig.heard_by_the_agent_as("action");
    assert_eq!(answers, [json!("accept"), json!("decline")]);
    let odd = rig.rows_of(TraceKind::Error);
    assert_eq!(odd[0].summary, "Asked in a way Usta cannot show yet");
}
