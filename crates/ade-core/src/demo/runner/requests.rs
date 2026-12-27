use std::time::Duration;

use tokio::time::{Instant, sleep_until};

use super::Runner;
use crate::activity::ActivityState;
use crate::asked::{Asked, AskedKind};
use crate::bus::{BusEvent, BusRecv};
use crate::fact::Line;
use crate::reply::UserReply;
use crate::session::AgentStatus;
use crate::trace::{PermissionDecision, QuestionAnswer, TraceKind, TracePayload};

const PLAN_READY: &str = "Plan ready for review";

impl Runner {
    pub(super) async fn ask(
        &mut self,
        tool: &'static str,
        detail: &'static str,
        asked: Option<Asked>,
        wait_millis: u64,
    ) {
        let request_id = format!("{tool}:{detail}");
        let payload = |decision: Option<PermissionDecision>| TracePayload::Permission {
            request_id: request_id.clone(),
            tool: tool.to_owned(),
            detail: detail.to_owned(),
            asked: decision.is_none().then(|| asked.clone()).flatten(),
            decision,
            settled: None,
        };
        let plan = asked
            .as_ref()
            .is_some_and(|asked| asked.kind == AskedKind::Plan);
        let (summary, attention) = if plan {
            (PLAN_READY.to_owned(), PLAN_READY.to_owned())
        } else {
            (
                format!("{tool} wants to run {detail}"),
                format!("Allow {tool}: {detail}"),
            )
        };
        let request = self
            .raw(TraceKind::Permission, summary)
            .with_payload(payload(None));
        self.bus.publish_trace(request.clone());
        self.wait_for_user(attention);
        let decision = self
            .await_reply(Duration::from_millis(wait_millis), |reply| match reply {
                UserReply::Permission {
                    request_id: id,
                    decision,
                    ..
                } if *id == request_id => Some(*decision),
                _ => None,
            })
            .await
            .unwrap_or(PermissionDecision::Cancelled);
        let decided = request.with_payload(payload(Some(decision)));
        self.bus.publish_trace(decided.finished());
        self.resume_work();
        if matches!(
            decision,
            PermissionDecision::Deny | PermissionDecision::Cancelled
        ) {
            self.denied = Some(detail);
            let answer = if plan {
                "Understood. I'll keep planning."
            } else {
                "Understood. I'll continue without running that command."
            };
            self.note(TraceKind::Message, answer);
        }
    }

    pub(super) async fn question(
        &mut self,
        question: &'static str,
        options: &'static [&'static str],
        wait_millis: u64,
    ) {
        let request_id = format!("question:{question}");
        let payload = |answer| TracePayload::Question {
            request_id: request_id.clone(),
            question: question.to_owned(),
            options: options.iter().map(|option| (*option).to_owned()).collect(),
            many: false,
            answer,
            about: Vec::new(),
            settled: None,
        };
        let request = self
            .raw(TraceKind::Question, question)
            .with_payload(payload(None));
        self.bus.publish_trace(request.clone());
        self.wait_for_user(question.to_owned());
        let answer = self
            .await_reply(Duration::from_millis(wait_millis), |reply| match reply {
                UserReply::Question {
                    request_id: id,
                    answer,
                    ..
                } if *id == request_id => Some(*answer),
                _ => None,
            })
            .await
            .unwrap_or(QuestionAnswer::Skipped);
        let answered = request.with_payload(payload(Some(answer)));
        self.bus.publish_trace(answered.finished());
        self.resume_work();
        let chosen = match answer {
            QuestionAnswer::Chosen { index } => options.get(index).map(|&option| option.to_owned()),
            QuestionAnswer::Several { picks } => picks.named(options).map(|named| named.join(", ")),
            QuestionAnswer::Skipped => None,
        };
        let follow_up = match chosen {
            Some(option) => format!("Going with \"{option}\"."),
            None => "No preference given, so I'll take the simplest option.".to_owned(),
        };
        self.note(TraceKind::Message, &follow_up);
    }

    pub(super) fn drain_inbox(&mut self) {
        while let Some(message) = self.inbox.try_recv() {
            match message {
                BusRecv::Event(BusEvent::Reply(reply)) => self.apply_mode(&reply),
                BusRecv::Closed => break,
                _ => {}
            }
        }
    }

    fn wait_for_user(&mut self, attention: String) {
        self.set_activity_state(ActivityState::NeedsYou);
        self.session.agent_status = AgentStatus::NeedsYou;
        self.session.asks_for(Line::recalled(attention));
        self.publish_session();
    }

    fn resume_work(&mut self) {
        self.set_activity_state(ActivityState::Running);
        self.session.agent_status = AgentStatus::Working;
        self.session.asks_for_nothing();
        self.publish_session();
    }

    async fn await_reply<T>(
        &mut self,
        wait: Duration,
        mut pick: impl FnMut(&UserReply) -> Option<T>,
    ) -> Option<T> {
        let deadline = Instant::now() + wait;
        loop {
            let message = tokio::select! {
                () = sleep_until(deadline) => return None,
                message = self.inbox.recv() => message,
            };
            match message {
                BusRecv::Event(BusEvent::Reply(reply)) if reply.session_id() == self.session.id => {
                    if let Some(found) = pick(&reply) {
                        return Some(found);
                    }
                    self.apply_mode(&reply);
                }
                BusRecv::Closed => return None,
                _ => {}
            }
        }
    }

    fn apply_mode(&mut self, reply: &UserReply) {
        if let UserReply::PermissionMode { session_id, mode } = reply
            && *session_id == self.session.id
        {
            self.session.permission_mode = *mode;
            self.publish_session();
        }
    }
}
