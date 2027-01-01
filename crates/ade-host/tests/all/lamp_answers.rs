use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use ade_core::{
    BusEvent, PermissionDecision, QueueStep, QueueTaskId, TaskSession, TraceEvent, TracePayload,
    UserReply, wire,
};
use ade_host::Roll;
use ade_host::wire::{Spawn, ToHost, ToWindow, When};

use crate::house::House;
use crate::lamp::{LAMP, a_yard_with, heard, lines_of, refusals, says, step_of, until};
use crate::window::shell;
use crate::yard::Yard;

const ONLY_ANSWERS: &str = "the sign only answers a card";
const NOT_IN_THE_MENU: &str = "the menu does not name this card";
const NOT_OFFERED: &str = "the menu does not offer this answer";

struct Asked {
    house: House,
    root: PathBuf,
    id: QueueTaskId,
    card: TraceEvent,
    terminal: ade_core::TerminalId,
}

impl Asked {
    fn request(&self) -> &str {
        let TracePayload::Permission { request_id, .. } = &self.card.payload else {
            unreachable!("a request was waited for");
        };
        request_id
    }

    fn reply(&self, request: &str, decision: PermissionDecision, reason: Option<&str>) -> BusEvent {
        BusEvent::Reply(Arc::new(UserReply::Permission {
            session_id: self.card.session_id,
            request_id: request.to_owned(),
            decision,
            reason: reason.map(str::to_owned),
        }))
    }

    async fn ends_and_the_lamp_goes_out(&self) {
        until("the task to end", || {
            (step_of(&self.root, self.id) == Some(QueueStep::Done)).then_some(())
        })
        .await;
        until("the lamp to go out when nobody is left", || {
            (lines_of(&self.root, "lamp-out") == 1).then_some(())
        })
        .await;
        assert_eq!(lines_of(&self.root, "lamp-lit"), 1);
    }
}

fn told(number: u64, event: &BusEvent) -> ToHost {
    ToHost::Publish(number, wire::write(event).unwrap())
}

async fn one_waits_with_the_window_closed() -> Asked {
    let (mut yard, root) = a_yard_with(LAMP, true).await;
    let id = yard.adds(yard.draft("one asks")).await;
    let card = yard.shows_a_card().await;
    let asked = yard.is_in(id, QueueStep::Asked).await;
    let terminal = yard.terminal_of(asked.session_id.unwrap()).await.unwrap();
    assert_eq!(lines_of(&root, "lamp-lit"), 0, "a window is open");
    let Yard { house, window, .. } = yard;
    drop(window);
    let asked = Asked {
        house,
        root,
        id,
        card,
        terminal,
    };
    let waits = |roll: &Roll| roll.cards().any(|number| number == asked.request());
    let roll = until("the roll with the one who waits", || {
        let mut rolls = heard(&asked.root)
            .into_iter()
            .filter_map(|said| match said {
                ToWindow::Roll(roll) => Some(roll),
                _ => None,
            });
        rolls.find(waits)
    })
    .await;
    assert_eq!((roll.works, roll.waiting()), (0, 1));
    assert_eq!(roll.waits[0].session.id, asked.card.session_id);
    assert_eq!(lines_of(&asked.root, "lamp-lit"), 1);
    asked
}

#[tokio::test(flavor = "multi_thread")]
async fn who_waits_with_the_window_closed_is_told_and_answered_through_the_guard() {
    let asked = one_waits_with_the_window_closed().await;
    let (root, request) = (&asked.root, asked.request());
    let spawned = root.join("spawned");
    let touches = format!("touch '{}'", spawned.display());
    let stranger = BusEvent::Session(Arc::new(TaskSession::new("From the lamp", "", "/work")));
    let (once, always) = (
        PermissionDecision::AllowOnce,
        PermissionDecision::AllowAlways,
    );
    let not_its_words = [
        ToHost::Spawn(Spawn::of(
            ade_core::TerminalId::new(),
            None,
            &shell(&touches),
        )),
        ToHost::Input(asked.terminal, b"yes\r".to_vec()),
        ToHost::Stop(When::Now),
        told(1, &stranger),
        told(2, &asked.reply(request, always, None)),
        told(3, &asked.reply("guessed", once, None)),
        told(4, &asked.reply(request, once, Some("and go on"))),
    ];
    says(root, 1, &not_its_words);
    let refused = until("every refusal", || {
        Some(refusals(root)).filter(|all| all.len() == not_its_words.len())
    })
    .await;
    let (plain, numbered): (Vec<_>, Vec<_>) =
        refused.iter().partition(|(event, _)| event.is_none());
    assert!(
        plain.iter().all(|(_, why)| why == ONLY_ANSWERS),
        "{plain:?}"
    );
    assert_eq!(plain.len(), 3, "no terminal, no typing, no stop");
    let numbered: Vec<(Option<u64>, &str)> = numbered
        .iter()
        .map(|(event, why)| (*event, why.as_str()))
        .collect();
    assert_eq!(
        numbered,
        [
            (Some(1), ONLY_ANSWERS),
            (Some(2), NOT_OFFERED),
            (Some(3), NOT_IN_THE_MENU),
            (Some(4), NOT_OFFERED),
        ]
    );
    assert_eq!(
        fs::read_to_string(root.join("answers")).unwrap_or_default(),
        ""
    );
    assert_eq!(step_of(root, asked.id), Some(QueueStep::Asked));

    says(root, 2, &[told(5, &asked.reply(request, once, None))]);
    until("the word that the answer was heard", || {
        heard(root).contains(&ToWindow::Heard(5)).then_some(())
    })
    .await;
    asked.ends_and_the_lamp_goes_out().await;
    let answers = fs::read_to_string(root.join("answers")).unwrap();
    assert_eq!(answers.matches("\"allow\"").count(), 1, "{answers}");
    assert!(!spawned.exists(), "the lamp starts nothing");
    let typed = fs::read_to_string(root.join("raw")).unwrap_or_default();
    assert!(!typed.contains("yes"), "the lamp types nothing: {typed}");
    let is_for_a_sign = |said: &ToWindow| {
        matches!(
            said,
            ToWindow::Roll(_) | ToWindow::Heard(_) | ToWindow::Refused(_)
        )
    };
    let told: Vec<ToWindow> = heard(root);
    let others: Vec<&ToWindow> = told.iter().filter(|said| !is_for_a_sign(said)).collect();
    assert!(others.is_empty(), "a sign is told no more: {others:?}");
    drop(asked.house);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_plain_deny_from_the_sign_reaches_the_agent_as_a_denial() {
    let asked = one_waits_with_the_window_closed().await;
    let (root, request) = (&asked.root, asked.request());
    let deny = asked.reply(request, PermissionDecision::Deny, None);
    says(root, 1, &[told(1, &deny)]);
    until("the word that the answer was heard", || {
        heard(root).contains(&ToWindow::Heard(1)).then_some(())
    })
    .await;
    asked.ends_and_the_lamp_goes_out().await;
    let answers = fs::read_to_string(root.join("answers")).unwrap();
    assert_eq!(answers.matches("\"deny\"").count(), 1, "{answers}");
    assert_eq!(answers.matches("\"allow\"").count(), 0, "{answers}");
    assert_eq!(refusals(root), [], "a plain Deny is its word");
    drop(asked.house);
}
