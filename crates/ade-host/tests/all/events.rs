use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_core::{
    BusEvent, BusQueue, SessionId, Stage, TaskSession, ToolStatus, TraceEvent, TraceKind,
    TracePayload, UserReply, WindowId, wire,
};
use ade_host::wire::{ToHost, ToWindow};
use ade_host::{LONGEST_EVENT, LetterError, Letters};
use serde_json::{Value, json};

use crate::house::House;
use crate::window::{PATIENCE, Window};

const SOON: Duration = Duration::from_millis(200);

fn state(title: &str) -> BusEvent {
    BusEvent::Session(Arc::new(TaskSession::new(title, "", "/work")))
}

fn reply(request: &str) -> BusEvent {
    BusEvent::Reply(Arc::new(UserReply::Question {
        session_id: SessionId::new(),
        request_id: request.to_owned(),
        answer: ade_core::QuestionAnswer::Chosen { index: 0 },
    }))
}

fn card(request: &str, detail: String) -> BusEvent {
    let row = TraceEvent::new(
        SessionId::new(),
        Stage::Direct,
        "claude",
        TraceKind::Permission,
        "",
    )
    .with_payload(TracePayload::Permission {
        request_id: request.to_owned(),
        tool: "Bash".to_owned(),
        detail,
        asked: None,
        decision: None,
        settled: None,
    });
    BusEvent::Trace(Arc::new(row))
}

fn name(event: &BusEvent) -> String {
    match event {
        BusEvent::Trace(row) => match &row.payload {
            TracePayload::Permission { request_id, .. } => format!("card {request_id}"),
            other => format!("{other:?}"),
        },
        BusEvent::Session(session) => session.title.clone(),
        BusEvent::Reply(reply) => reply.request_id().unwrap_or_default().to_owned(),
        other => format!("{other:?}"),
    }
}

async fn told(window: &mut Window) -> String {
    match window.hears().await {
        ToWindow::Event(written) => name(&wire::read(&written).unwrap()),
        ToWindow::Heard(number) => format!("heard {number}"),
        ToWindow::Lagged(count) => format!("lagged {count}"),
        ToWindow::Refused(refusal) => {
            format!("refused {:?}: {}", refusal.event, refusal.why)
        }
        other => format!("{other:?}"),
    }
}

async fn all_heard(queue: &mut BusQueue) -> Vec<String> {
    let mut all = Vec::new();
    while let Ok(Some(event)) = tokio::time::timeout(SOON, queue.recv()).await {
        all.push(name(&event));
    }
    all
}

#[tokio::test]
async fn events_go_both_ways_once_and_reach_the_other_window() {
    let house = House::stands().await;
    let mut heard = house.bus.queue(|_| true);
    let mut one = house.lets_in(WindowId::new()).await;
    let mut two = house.lets_in(WindowId::new()).await;
    house.bus.publish(state("from the host"));
    assert_eq!(told(&mut one).await, "from the host");
    assert_eq!(told(&mut two).await, "from the host");
    one.says(Letters::default().writes(&state("from a window")).unwrap())
        .await;
    assert_eq!(told(&mut one).await, "heard 1", "and nothing comes back");
    assert_eq!(told(&mut two).await, "from a window");
    let all = all_heard(&mut heard).await;
    assert_eq!(all, ["from the host", "from a window"]);
}

#[tokio::test]
async fn a_window_has_one_bridge_the_old_one_goes_before_the_new_one_stands() {
    let house = House::stands().await;
    let mut heard = house.bus.queue(|_| true);
    let id = WindowId::new();
    let mut before = house.lets_in(id).await;
    let mut now = house.lets_in(id).await;
    before.is_shown_out().await;
    house.bus.publish(state("once"));
    assert_eq!(told(&mut now).await, "once");
    now.says(Letters::default().writes(&state("only once")).unwrap())
        .await;
    assert_eq!(told(&mut now).await, "heard 1");
    assert_eq!(all_heard(&mut heard).await, ["once", "only once"]);
}

#[tokio::test]
async fn an_answer_lost_with_the_connection_is_told_again_and_counts_once() {
    let house = House::stands().await;
    let (id, mut letters) = (WindowId::new(), Letters::default());
    let mut window = house.lets_in(id).await;
    for request in ["first", "second"] {
        house.bus.publish(card(request, "make".to_owned()));
        assert_eq!(told(&mut window).await, format!("card {request}"));
    }
    let mut heard = house.bus.queue(|_| true);
    window.says(letters.writes(&reply("first")).unwrap()).await;
    assert_eq!(all_heard(&mut heard).await, ["first"]);
    letters.writes(&reply("second")).unwrap();
    drop(window);

    let mut again = house.lets_in(id).await;
    assert_eq!(again.welcome.heard, 1);
    for request in ["first", "second"] {
        let card = format!("card {request}");
        assert_eq!(told(&mut again).await, card, "what waits is shown again");
    }
    let unheard = letters.again(again.welcome.heard);
    assert_eq!(unheard.len(), 1);
    for said in unheard.iter().chain(&unheard) {
        again.says(said.clone()).await;
    }
    assert_eq!(told(&mut again).await, "heard 2");
    assert_eq!(told(&mut again).await, "heard 2");
    assert_eq!(all_heard(&mut heard).await, ["second"]);
    letters.were_heard(2);
    assert!(letters.again(2).is_empty());
}

#[tokio::test]
async fn a_card_reaches_the_window_however_long_it_is_and_however_far_it_fell_behind() {
    let house = House::stands().await;
    let mut window = house.lets_in(WindowId::new()).await;
    for number in 0..12_000 {
        house.bus.publish(state(&number.to_string()));
    }
    let long = "x".repeat(LONGEST_EVENT + 1);
    house.bus.publish(card("late", "make".to_owned()));
    house.bus.publish(card("long", long));
    let mut cards = Vec::new();
    loop {
        let said = told(&mut window).await;
        if said.starts_with("card") {
            cards.push(said);
        } else if said.starts_with("lagged") {
            break;
        }
    }
    assert_eq!(cards, ["card late", "card long"]);
}

#[tokio::test]
async fn a_refusal_lost_with_the_connection_is_told_with_the_welcome() {
    let house = House::stands().await;
    let (id, mut letters) = (WindowId::new(), Letters::default());
    let mut window = house.lets_in(id).await;
    let plain = letters.writes(&state("plain")).unwrap();
    let answer = letters.writes(&reply("guessed")).unwrap();
    window.says(plain).await;
    window.says(answer).await;
    drop(window);
    let begun = Instant::now();
    let again = loop {
        let again = house.lets_in(id).await;
        if again.welcome.heard == 2 {
            break again;
        }
        assert!(begun.elapsed() < PATIENCE);
        tokio::time::sleep(Duration::from_millis(20)).await;
    };
    assert_eq!(again.welcome.refused, [2]);
    let lost = letters.were_refused(&again.welcome.refused);
    assert_eq!(lost.iter().map(name).collect::<Vec<_>>(), ["guessed"]);
    assert!(letters.again(again.welcome.heard).is_empty());
}

#[tokio::test]
async fn a_card_of_a_deleted_session_is_shown_to_nobody() {
    let house = House::stands().await;
    let card = card("late", "make".to_owned());
    let BusEvent::Trace(row) = &card else {
        panic!("a card is a row");
    };
    let session = row.session_id;
    house.bus.publish(card.clone());
    let mut window = house.lets_in(WindowId::new()).await;
    assert_eq!(told(&mut window).await, "card late");
    house.bus.publish(BusEvent::SessionDeleted(session));
    let mut next = house.lets_in(WindowId::new()).await;
    house.bus.publish(state("after it"));
    assert_eq!(told(&mut next).await, "after it");
}

#[tokio::test]
async fn only_an_answer_to_a_card_this_window_was_shown_is_taken() {
    let house = House::stands().await;
    let mut heard = house.bus.queue(|event| matches!(event, BusEvent::Reply(_)));
    let mut window = house.lets_in(WindowId::new()).await;
    let mut letters = Letters::default();
    window
        .says(letters.writes(&reply("guessed")).unwrap())
        .await;
    let not_shown = "refused Some(1): this card was not shown here";
    assert_eq!(told(&mut window).await, not_shown);
    house.bus.publish(card("real", "make".to_owned()));
    assert_eq!(told(&mut window).await, "card real");
    window.says(letters.writes(&reply("real")).unwrap()).await;
    assert_eq!(told(&mut window).await, "heard 2");
    assert_eq!(all_heard(&mut heard).await, ["real"]);
}

#[tokio::test]
async fn what_only_a_host_says_is_not_taken_from_a_window() {
    let house = House::stands().await;
    let mut heard = house.bus.queue(|_| true);
    let mut window = house.lets_in(WindowId::new()).await;
    let forged = card("forged", "rm -r build".to_owned());
    window
        .says(Letters::default().writes(&forged).unwrap())
        .await;
    let refused = "refused Some(1): a window does not say this";
    assert_eq!(told(&mut window).await, refused);
    assert!(all_heard(&mut heard).await.is_empty());
}

fn writes_a_file(length: usize) -> BusEvent {
    let input = json!({ "file_path": "/work/a", "content": "x".repeat(length) });
    let row = TraceEvent::new(
        SessionId::new(),
        Stage::Direct,
        "claude",
        TraceKind::ToolCall,
        "",
    )
    .with_payload(TracePayload::Tool {
        tool: "Write".to_owned(),
        input,
        output: None,
        status: ToolStatus::Completed,
    });
    BusEvent::Trace(Arc::new(row))
}

#[tokio::test]
async fn an_event_too_long_for_a_frame_is_left_to_the_store() {
    let house = House::stands().await;
    let mut window = house.lets_in(WindowId::new()).await;
    house.bus.publish(writes_a_file(LONGEST_EVENT));
    house.bus.publish(state("after it"));
    assert_eq!(told(&mut window).await, "lagged 1");
    assert_eq!(told(&mut window).await, "after it");
    let mut letters = Letters::default();
    let refused = letters.writes(&writes_a_file(LONGEST_EVENT));
    assert!(matches!(refused, Err(LetterError::TooLong(_))));
    assert!(letters.again(0).is_empty(), "it is not tried for ever");
}

#[tokio::test]
async fn what_a_tool_of_the_window_did_is_told_to_the_host() {
    let house = House::stands().await;
    let mut heard = house.bus.queue(|_| true);
    let mut window = house.lets_in(WindowId::new()).await;
    let row = |kind, payload| {
        let row = TraceEvent::new(SessionId::new(), Stage::Direct, "usta", kind, "a step");
        BusEvent::Trace(Arc::new(row.with_payload(payload)))
    };
    let drawing = TracePayload::Drawing {
        key: "plan".to_owned(),
        drawing: json!({ "title": "Plan" }),
    };
    let step = TracePayload::Device {
        platform: "ios".to_owned(),
        action: "tap".to_owned(),
        detail: "Pay".to_owned(),
        capture: None,
    };
    let mut letters = Letters::default();
    for (number, event) in [
        row(TraceKind::Drawing, drawing),
        row(TraceKind::DeviceAction, step),
        row(TraceKind::Message, TracePayload::None),
    ]
    .iter()
    .enumerate()
    {
        window.says(letters.writes(event).unwrap()).await;
        let expected = format!("heard {}", number + 1);
        assert_eq!(told(&mut window).await, expected);
    }
    assert_eq!(all_heard(&mut heard).await.len(), 3);
}

#[tokio::test]
async fn a_word_the_host_cannot_read_comes_back_with_its_number() {
    let house = House::stands().await;
    let mut heard = house.bus.queue(|_| true);
    let (id, mut letters) = (WindowId::new(), Letters::default());
    let mut window = house.lets_in(id).await;
    let answer = letters.writes(&reply("newer")).unwrap();
    let ToHost::Publish(first, _) = answer else {
        panic!("a letter is published");
    };
    let newer = json!({ "event": "queue_moved", "of": Value::Null }).to_string();
    for (number, body) in [(first, newer.into_bytes()), (2, b"{".to_vec())] {
        window.says(ToHost::Publish(number, body)).await;
        let refused = format!("refused Some({number}): the host cannot read this");
        assert_eq!(told(&mut window).await, refused);
    }
    let refused = letters.was_refused(first).unwrap();
    assert_eq!(
        name(&refused),
        "newer",
        "the window knows which answer is lost"
    );
    assert!(letters.again(0).is_empty(), "it is not tried for ever");
    let written = wire::write(&state("plain")).unwrap();
    window.says(ToHost::Publish(3, written)).await;
    assert_eq!(told(&mut window).await, "heard 3");
    assert_eq!(all_heard(&mut heard).await, ["plain"]);
}

#[tokio::test]
async fn a_window_that_does_not_read_is_told_that_it_fell_behind() {
    let house = House::stands().await;
    let mut window = house.lets_in(WindowId::new()).await;
    for number in 0..20_000 {
        house.bus.publish(state(&number.to_string()));
        if number % 100 == 0 {
            tokio::task::yield_now().await;
        }
    }
    let project = ade_core::Project::new("still there", "/work");
    house.bus.publish(BusEvent::Project(Arc::new(project)));
    let (mut last, mut has_project, mut lagged) = (0, false, 0);
    while lagged == 0 {
        let said = told(&mut window).await;
        if let Some(count) = said.strip_prefix("lagged ") {
            lagged = count.parse().unwrap();
        } else if said.contains("still there") {
            has_project = true;
        } else {
            let number: usize = said.parse().unwrap();
            assert!(number >= last, "in their order");
            last = number;
        }
    }
    assert!(has_project, "what no store brings back is never left out");
    assert_eq!(last + 1 + lagged, 20_000);
}
