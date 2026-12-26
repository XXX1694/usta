use std::time::Duration;

use ade_core::{
    PermissionDecision, PhoneLink, QuestionAnswer, Settled, TaskSession, TraceEvent, TracePayload,
};
use serde_json::{Value, json};
use tokio::net::TcpStream;

use super::{Answered, Rig, answer_on, hook, open_with, waiting_card};

pub const ID: &str = "cse_01AbC";
pub const LINK: &str = "https://claude.ai/code/session_01AbC";

pub fn shows_what_is_asked(rig: &Rig) {
    let settings = rig.home.path().join(ade_core::PREFS_FILE);
    std::fs::write(settings, "{\"phone_asks\": \"shown\"}").unwrap();
}

pub async fn opens(rig: &Rig, path: &str, body: &str, phone: Option<&str>) -> TcpStream {
    let bearer = format!("Bearer {}", rig.bridge.token());
    let session = rig.session.id.to_string();
    let mut headers = vec![
        ("Authorization", bearer.as_str()),
        ("X-Usta-Session", session.as_str()),
    ];
    headers.extend(phone.map(|phone| ("X-Usta-Bridge", phone)));
    open_with(rig.bridge.port().unwrap(), path, &headers, body).await
}

pub async fn hears(rig: &mut Rig, event: &str, extra: Value, phone: Option<&str>) -> TaskSession {
    let stream = opens(rig, &format!("/notify/{event}"), &hook(event, extra), phone).await;
    assert_eq!(answer_on(stream).await.0, 204);
    rig.quiet().await;
    rig.latest_session()
}

pub async fn asks(rig: &Rig, extra: Value) -> TcpStream {
    let body = hook("PermissionRequest", extra);
    opens(rig, "/ask/PermissionRequest", &body, Some(ID)).await
}

pub async fn holds(rig: &mut Rig, extra: Value) -> (Answered, TraceEvent) {
    let stream = asks(rig, extra).await;
    let request = tokio::spawn(answer_on(stream));
    let card = rig.until("the permission card", waiting_card).await;
    (request, card)
}

pub async fn is_linked(rig: &mut Rig) {
    let prompt = json!({ "prompt": "Build it" });
    let session = hears(rig, "UserPromptSubmit", prompt, Some(ID)).await;
    assert!(session.phone.link.is_on(), "{:?}", session.phone);
}

pub fn decided(row: &TraceEvent) -> (Option<PermissionDecision>, Option<Settled>) {
    match &row.payload {
        TracePayload::Permission {
            decision, settled, ..
        } => (*decision, *settled),
        other => panic!("not a permission: {other:?}"),
    }
}

pub fn chosen(row: &TraceEvent) -> (Option<QuestionAnswer>, Option<Settled>) {
    match &row.payload {
        TracePayload::Question {
            answer, settled, ..
        } => (*answer, *settled),
        other => panic!("not a question: {other:?}"),
    }
}

pub fn url_of(session: &TaskSession) -> Option<&str> {
    match &session.phone.link {
        PhoneLink::On { url, .. } => url.as_deref(),
        _ => None,
    }
}

pub async fn a_moment() {
    tokio::time::sleep(Duration::from_millis(300)).await;
}
