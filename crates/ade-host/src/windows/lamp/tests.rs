use std::sync::Mutex;

use ade_core::phone::PhoneNews;
use ade_core::strangers::Strangers;
use ade_core::{
    Asked, AskedKind, EventBus, PermissionMode, Picks, QuestionAnswer, SessionId, Stage,
    TaskSession, TraceEvent, TraceKind, TracePayload, wire,
};
use tracing_subscriber::layer::{Context, Layer, SubscriberExt as _};

use super::*;
use crate::lamp::Waits;

const NOT_IN_THE_MENU: &str = "the menu does not name this card";
const NO_ANSWER_THERE: &str = "the menu offers no answer to this card";
const NOT_OFFERED: &str = "the menu does not offer this answer";
const NOT_SHOWN: &str = "this card was not shown here";
const REFUSED: &str = "WARN the sign in the menu bar said what the host does not take";

#[derive(Clone, Default)]
struct Journal(Arc<Mutex<Vec<String>>>);

struct Words(String);

impl tracing::field::Visit for Words {
    fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
        if field.name() == "message" {
            self.0 = format!("{value:?}");
        }
    }
}

impl<S: tracing::Subscriber> Layer<S> for Journal {
    fn on_event(&self, event: &tracing::Event<'_>, _: Context<'_, S>) {
        let mut words = Words(String::new());
        event.record(&mut words);
        let line = format!("{} {}", event.metadata().level(), words.0);
        self.0.lock().unwrap().push(line);
    }
}

fn request(number: &str, tool: &str, asked: Option<Asked>) -> TraceEvent {
    let detail = asked.as_ref().map_or("make harbour", |asked| &asked.text);
    let payload = TracePayload::Permission {
        request_id: number.to_owned(),
        tool: tool.to_owned(),
        detail: detail.to_owned(),
        asked,
        decision: None,
        settled: None,
    };
    let asks = TraceKind::Permission;
    TraceEvent::new(SessionId::new(), Stage::Direct, "claude", asks, "").with_payload(payload)
}

fn command(number: &str, text: &str) -> TraceEvent {
    request(number, "Bash", Some(Asked::new(AskedKind::Command, text)))
}

fn question(number: &str, options: &[&str], several: Option<Picks>) -> TraceEvent {
    let payload = TracePayload::Question {
        request_id: number.to_owned(),
        question: "Which port?".to_owned(),
        options: options.iter().map(|option| (*option).to_owned()).collect(),
        several,
        answer: None,
        about: Vec::new(),
        settled: None,
    };
    let asks = TraceKind::Question;
    TraceEvent::new(SessionId::new(), Stage::Direct, "claude", asks, "").with_payload(payload)
}

fn answered(card: &TraceEvent) -> TraceEvent {
    let TracePayload::Permission {
        request_id,
        tool,
        detail,
        ..
    } = card.payload.clone()
    else {
        unreachable!("a request was made");
    };
    card.clone().with_payload(TracePayload::Permission {
        request_id,
        tool,
        detail,
        asked: None,
        decision: Some(PermissionDecision::AllowOnce),
        settled: None,
    })
}

fn roll_of(cards: &[&TraceEvent]) -> Roll {
    let waits = cards.iter().map(|card| {
        let mut session = TaskSession::new("Totals", "", "/work/shop");
        session.id = card.session_id;
        Waits {
            session: Arc::new(session),
            card: Some(Arc::new(TraceEvent::clone(card))),
        }
    });
    Roll {
        waits: waits.collect(),
        ..Roll::default()
    }
}

fn number_of(card: &TraceEvent) -> String {
    let (number, _) = crate::cards::number_of(card).unwrap();
    number.to_owned()
}

fn granted(card: &TraceEvent, decision: PermissionDecision, reason: Option<&str>) -> BusEvent {
    BusEvent::Reply(Arc::new(UserReply::Permission {
        session_id: card.session_id,
        request_id: number_of(card),
        decision,
        reason: reason.map(str::to_owned),
    }))
}

fn chosen(card: &TraceEvent, answer: QuestionAnswer) -> BusEvent {
    BusEvent::Reply(Arc::new(UserReply::Question {
        session_id: card.session_id,
        request_id: number_of(card),
        answer,
    }))
}

fn said(reply: UserReply) -> BusEvent {
    BusEvent::Reply(Arc::new(reply))
}

struct Sign {
    windows: Windows,
    clerk: Clerk,
    lamp: WindowId,
    number: u64,
}

impl Sign {
    fn says(&mut self, event: &BusEvent, roll: &Roll) -> Result<u64, &'static str> {
        self.number += 1;
        let written = wire::write(event).unwrap();
        let said = (self.number, written.as_slice());
        self.windows.answers(self.lamp, said, roll, &self.clerk)
    }
}

#[tokio::test]
async fn the_sign_may_say_nothing_but_a_plain_answer_to_a_card_of_its_menu() {
    let journal = Journal::default();
    let written = tracing_subscriber::registry().with(journal.clone());
    let _writes = tracing::subscriber::set_default(written);
    let bus = EventBus::default();
    let mut heard = bus.queue(|event| matches!(event, BusEvent::Reply(_)));

    let (asks, also) = (command("r1", "make harbour"), command("r2", "make quay"));
    let chooses = question("q1", &["3000", "8080"], None);
    let picks = question("q2", &["3000", "8080"], Some(Picks::default()));
    let unnamed = command("r3", "make harbour");
    let gone = command("r4", "make harbour");
    let mut cut = Asked::new(AskedKind::Command, "make harbour");
    cut.hidden = 1;
    let mut in_terminal = Asked::new(AskedKind::Command, "make harbour");
    in_terminal.in_terminal = true;
    let (edit, plan) = (
        Asked::new(AskedKind::Change, "-old\n+new"),
        Asked::new(AskedKind::Plan, "1. Ship"),
    );
    let four_lines = format!("frobnicate {}", "harbour ".repeat(26));
    let only_opened = [
        (
            "a part of it is not shown",
            request("o1", "Bash", Some(cut)),
        ),
        (
            "the terminal asks",
            request("o2", "Bash", Some(in_terminal)),
        ),
        ("nobody read it whole", request("o3", "Bash", None)),
        ("an edit", request("o4", "Edit", Some(edit))),
        ("a plan", request("o5", "ExitPlanMode", Some(plan))),
        ("what cannot be undone", command("o6", "rm -rf build")),
        ("a command of four lines", command("o7", &four_lines)),
        ("a word no line holds", command("o8", &"e".repeat(73))),
    ];
    let windows = Windows::on(bus.clone());
    let waiting = [&asks, &also, &chooses, &picks, &unnamed, &gone];
    let waiting = waiting
        .into_iter()
        .chain(only_opened.iter().map(|(_, card)| card));
    for card in waiting {
        bus.publish(BusEvent::Trace(Arc::new(card.clone())));
    }
    let mut named = vec![&asks, &also, &chooses, &picks, &gone];
    named.extend(only_opened.iter().map(|(_, card)| card));
    let roll = roll_of(&named);
    let clerk = Clerk::sits_down(bus.clone(), None, None);
    let (lamp, outbox) = (WindowId::new(), Arc::<Outbox>::default());
    bus.publish(BusEvent::Trace(Arc::new(answered(&gone))));
    windows.hears_the_lamp(lamp, &outbox);
    let mut sign = Sign {
        windows,
        clerk,
        lamp,
        number: 0,
    };
    let (once, deny) = (PermissionDecision::AllowOnce, PermissionDecision::Deny);
    let (session_id, news) = (asks.session_id, PhoneNews::Wanted);

    let grant = |decision| granted(&asks, decision, None);
    let several = |card: &TraceEvent| {
        said(UserReply::Several {
            session_id: card.session_id,
            request_id: number_of(card),
            picks: Picks::default(),
        })
    };
    let of_another = said(UserReply::Permission {
        session_id: also.session_id,
        request_id: "r1".to_owned(),
        decision: once,
        reason: None,
    });
    let stranger = TaskSession::new("From the sign", "", "/work");
    let (mode, strangers) = (PermissionMode::Auto, Strangers::default());
    let (first, third) = (
        QuestionAnswer::Chosen { index: 0 },
        QuestionAnswer::Chosen { index: 2 },
    );
    let not_offered = vec![
        ("always", grant(PermissionDecision::AllowAlways)),
        (
            "the edits too",
            grant(PermissionDecision::AllowAcceptingEdits),
        ),
        ("and auto mode", grant(PermissionDecision::AllowInAuto)),
        ("cancelled", grant(PermissionDecision::Cancelled)),
        ("not asked", grant(PermissionDecision::NotAsked)),
        ("with words", granted(&asks, once, Some("and go on"))),
        ("denied with words", granted(&asks, deny, Some("otherwise"))),
        ("a question is not allowed", granted(&chooses, once, None)),
        ("skipped", chosen(&chooses, QuestionAnswer::Skipped)),
        ("no such answer", chosen(&chooses, third)),
        ("a request is not chosen", chosen(&asks, first)),
        ("several for a question of one", several(&chooses)),
        ("a card of another session", of_another),
    ];
    let no_answer = vec![
        ("a mode", UserReply::PermissionMode { session_id, mode }),
        (
            "strangers",
            UserReply::HasTextOf {
                session_id,
                strangers,
            },
        ),
        ("trust", UserReply::TrustsTheText { session_id }),
        (
            "asks in the terminal",
            UserReply::AsksInTerminal { session_id },
        ),
        (
            "answered there",
            UserReply::AnsweredInTerminal { session_id },
        ),
        ("the phone", UserReply::Phone { session_id, news }),
    ];
    let mut no_answer: Vec<_> = no_answer
        .into_iter()
        .map(|(why, reply)| (why, said(reply)))
        .collect();
    no_answer.extend([
        ("a session", BusEvent::Session(Arc::new(stranger))),
        ("a session that goes", BusEvent::SessionDeleted(session_id)),
        (
            "the rules of the queue",
            BusEvent::QueueState(Arc::default()),
        ),
        ("a card", BusEvent::Trace(Arc::new(answered(&asks)))),
    ]);
    let mut no_answer_there = vec![
        ("several answers", several(&picks)),
        ("one of several", chosen(&picks, first)),
    ];
    for (why, card) in &only_opened {
        no_answer_there.push((*why, granted(card, once, None)));
        no_answer_there.push((*why, granted(card, deny, None)));
    }
    let nobody_asked = command("r9", "make harbour");
    let not_named = vec![
        ("the menu does not name it", granted(&unnamed, once, None)),
        ("nobody asked it", granted(&nobody_asked, once, None)),
    ];
    let not_shown = vec![("answered meanwhile", granted(&gone, once, None))];
    let refused = [
        (NOT_OFFERED, not_offered),
        (NO_ANSWER, no_answer),
        (NO_ANSWER_THERE, no_answer_there),
        (NOT_IN_THE_MENU, not_named),
        (NOT_SHOWN, not_shown),
    ];
    let mut refusals = 0;
    for (reason, said) in &refused {
        for (why, event) in said {
            assert_eq!(sign.says(event, &roll), Err(*reason), "{why}");
            refusals += 1;
        }
    }
    assert!(refusals > 40, "{refusals}");
    assert_eq!(*journal.0.lock().unwrap(), vec![REFUSED; refusals]);

    let without_words = Roll {
        waits: vec![Waits {
            card: None,
            ..roll.waits[0].clone()
        }],
        ..Roll::default()
    };
    let unread = sign.says(&granted(&asks, once, None), &without_words);
    assert_eq!(unread, Err(NOT_IN_THE_MENU), "its words did not come");
    let nobody = sign.says(&granted(&asks, once, None), &Roll::default());
    assert_eq!(nobody, Err(NOT_IN_THE_MENU), "the menu is empty");

    let taken = [
        granted(&asks, deny, None),
        granted(&also, once, None),
        chosen(&chooses, QuestionAnswer::Chosen { index: 1 }),
    ];
    for event in &taken {
        assert_eq!(sign.says(event, &roll), Ok(sign.number));
    }
    assert_eq!(
        journal.0.lock().unwrap()[refusals + 2..],
        [
            "INFO the sign in the menu bar denied a request",
            "INFO the sign in the menu bar allowed a request",
            "INFO the sign in the menu bar answered a question",
        ]
    );
    sign.clerk.finishes().await;
    let after = UserReply::TrustsTheText { session_id };
    bus.publish_reply(after.clone());
    let mut came = Vec::new();
    while came.len() <= taken.len() {
        let Some(BusEvent::Reply(reply)) = heard.recv().await else {
            unreachable!("only answers were waited for");
        };
        came.push(UserReply::clone(&reply));
    }
    let wanted = taken.iter().map(|event| match event {
        BusEvent::Reply(reply) => UserReply::clone(reply),
        other => unreachable!("{other:?}"),
    });
    let wanted: Vec<UserReply> = wanted.chain([after]).collect();
    assert_eq!(
        came, wanted,
        "nothing but the three answers reached the agents"
    );
}
