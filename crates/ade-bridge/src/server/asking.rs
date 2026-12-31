use std::sync::Arc;
use std::time::Duration;

use ade_core::SessionId;
use axum::extract::{Path, Request, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde_json::Value;
use tokio::sync::oneshot;

use super::before::{BEFORE_TOOL, judged};
use super::body::whole;
use super::looks::Seen;
use super::{Incoming, Looked, Shared, event, looks, session_in};
use crate::denial::{denied, joined};
use crate::event::{HookEvent, HookKind};
use crate::forwarder::ASK_HEADER;
use crate::patience::Patience;
use crate::phone::phone_in;
use crate::tools::Card;
use crate::visit::Visit;

const GUARDED: &str = "PreToolUse";
const UNREADABLE: &str = "Usta could not read this call, so it does not run. Write it another way: \
half of an emoji or a broken character may stand in it.";
const TOO_LARGE: &str = "This call is too large for Usta to check, so it does not run. Do the same \
in smaller parts.";
const LOOK_AGAIN: Duration = Duration::from_secs(15);
const PAUSES_WHEN_LOST: [Duration; 4] = [
    Duration::ZERO,
    Duration::from_millis(100),
    Duration::from_millis(300),
    Duration::from_millis(900),
];
const FACT_IS_DUE: Duration = Duration::from_millis(500);
const BRIEF_IS_DUE: Duration = Duration::from_millis(1_500);
const FILES_ARE_DUE: Duration = Duration::from_secs(6);

type Decided = oneshot::Receiver<Option<Value>>;

enum Told {
    This(Option<Value>),
    Lost,
    TooLate,
}

struct Waiting {
    shared: Shared,
    session: SessionId,
    visit: Visit,
    patience: Patience,
    card: Option<Card>,
    answered: bool,
}

impl Waiting {
    fn asks(&mut self, event: HookEvent, looked: Looked) -> Option<Decided> {
        self.visit = self.shared.comes_again(&self.visit);
        let (answer, decided) = oneshot::channel();
        let sent = self.shared.incoming.send(Incoming::Ask {
            session: self.session,
            visit: self.visit.clone(),
            event,
            looked,
            answer,
        });
        sent.is_ok().then_some(decided)
    }

    async fn decision(&mut self, mut decided: Decided) -> Told {
        loop {
            let left = self.patience.left();
            if left.is_zero() {
                break;
            }
            let pause = left.min(LOOK_AGAIN);
            if let Ok(told) = tokio::time::timeout(pause, &mut decided).await {
                self.answered = told.is_ok();
                return told.map_or(Told::Lost, Told::This);
            }
        }
        decided.close();
        let told = decided.try_recv();
        self.answered = told.is_ok();
        told.map_or(Told::TooLate, Told::This)
    }
}

impl Drop for Waiting {
    fn drop(&mut self) {
        if !self.answered {
            if !self.patience.has_run_out() {
                self.shared.card_is_left(self.card.as_ref());
            }
            let _ = self.shared.incoming.send(Incoming::Abandoned {
                session: self.session,
                visit: self.visit.clone(),
                expired: self.patience.has_run_out(),
            });
        }
    }
}

fn due_within(kind: &HookKind, for_the_person: Duration) -> Duration {
    match kind {
        HookKind::PreToolUse(_) => FACT_IS_DUE,
        HookKind::SessionStart { .. } | HookKind::SubagentStart => BRIEF_IS_DUE,
        HookKind::UserPromptSubmit { .. } => FILES_ARE_DUE,
        _ => for_the_person,
    }
}

fn said(decision: Option<&Value>) -> Response {
    match decision {
        Some(decision) => (
            [(header::CONTENT_TYPE, "application/json")],
            decision.to_string(),
        )
            .into_response(),
        None => StatusCode::NO_CONTENT.into_response(),
    }
}

pub(super) async fn ask(
    State(shared): State<Shared>,
    Path(hook): Path<String>,
    headers: HeaderMap,
    request: Request,
) -> Response {
    let Some(session) = session_in(&headers) else {
        return StatusCode::NO_CONTENT.into_response();
    };
    let Some(body) = whole(request.into_body()).await else {
        return match hook == GUARDED {
            true => said(Some(&denied(TOO_LARGE))),
            false => StatusCode::PAYLOAD_TOO_LARGE.into_response(),
        };
    };
    if hook == BEFORE_TOOL {
        return judged(&shared, session, &body).await;
    }
    let phone = phone_in(&headers);
    let heard = || {
        event(&hook, &body).map(|mut heard| {
            heard.common.phone = phone.clone();
            heard
        })
    };
    let asked = match heard() {
        Ok(asked) => asked,
        Err(_) if hook == GUARDED => return said(Some(&denied(UNREADABLE))),
        Err(status) => return status.into_response(),
    };
    let name = headers.get(ASK_HEADER).and_then(|name| name.to_str().ok());
    let again = || heard().ok();
    said(shared.is_asked(session, name, asked, again).await.as_ref())
}

impl Shared {
    pub(crate) async fn is_asked(
        &self,
        session: SessionId,
        name: Option<&str>,
        asked: HookEvent,
        again: impl Fn() -> Option<HookEvent>,
    ) -> Option<Value> {
        let verdict = self.guards.verdict(session, &asked).await;
        self.begins_on_a_phone(session, &asked);
        let Seen {
            mut looked,
            card,
            unread,
        } = looks::look(self, session, &asked).await;
        let refusal = verdict.refusal.or(unread);
        let question = verdict.question;
        looked.is_refused = refusal.is_some();
        looked.calling = verdict.calling.map(Arc::new);
        looked.passed = self.is_heard_again(session);
        let is_shown = looked.may_be_shown && !self.guards.would_ask(session, &asked).await;
        looked.may_be_shown = is_shown;
        let mut waiting = Waiting {
            patience: Patience::starting(due_within(&asked.kind, self.patience)),
            visit: self.comes_first(name, &asked),
            shared: self.clone(),
            session,
            card: card.clone(),
            answered: refusal.is_some(),
        };
        if refusal.is_some() {
            waiting.asks(asked, looked);
            return refusal;
        }
        let mut asked = Some(asked);
        for pause in PAUSES_WHEN_LOST {
            tokio::time::sleep(pause.min(waiting.patience.left())).await;
            let Some(asked) = asked.take().or_else(&again) else {
                break;
            };
            let Some(decided) = waiting.asks(asked, looked.clone()) else {
                break;
            };
            match waiting.decision(decided).await {
                Told::This(decision) => {
                    self.card_is_answered(card.as_ref(), decision.as_ref())
                        .await;
                    return joined(decision, question);
                }
                Told::TooLate => break,
                Told::Lost => {}
            }
        }
        question
    }
}
