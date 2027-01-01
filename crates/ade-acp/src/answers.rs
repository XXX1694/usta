use std::time::Duration;

use ade_bridge::{DENIED, HookKind, RAN_ANOTHER, RAN_UNASKED};
use serde_json::{Value, json};
use tokio::time::Instant;

use crate::allow::What;
use crate::calls::{Now, Wanted};
use crate::files::real;
use crate::life::{Life, STOPS_WITHIN};
use crate::may::Decision;
use crate::requests::Errand;
use crate::said::word;
use crate::speech::Answer;
use crate::watch::Seen;

const MAY_STILL_ASK: Duration = Duration::from_millis(500);
const FOR_GOOD: Decision = Decision::Yes { for_good: true };

impl Life {
    fn is_answered(&mut self, id: &Value, answer: Answer) -> bool {
        let at = self.open.iter().position(|(open, _)| open == id);
        if let Some(at) = at {
            let _ = self.open.remove(at);
            self.link.answers(id, answer);
        }
        at.is_some()
    }

    pub(crate) fn lets_go_of_questions(&mut self) {
        self.questions.abort_all();
        for (id, cancelled) in std::mem::take(&mut self.open) {
            self.link.answers(&id, cancelled);
        }
    }

    pub(crate) async fn is_done(&mut self, errand: Errand) {
        match errand {
            Errand::Decided {
                id,
                call,
                choices,
                wanted,
                decision,
            } => {
                let is_a_yes = choices.is_a_yes(&decision);
                if is_a_yes {
                    let whats = wanted.what.iter();
                    whats.for_each(|what| self.speaker.gives(what.told()));
                }
                if !self.is_answered(&id, Ok(choices.outcome(&decision))) {
                    return;
                }
                if is_a_yes {
                    self.is_granted(&call, wanted, &decision).await;
                }
                self.hears_why(decision);
            }
            Errand::Read {
                id,
                place,
                call,
                answer,
                decision,
            } => {
                if let (Ok(told), Some(call)) = (&answer, call) {
                    self.yes.is_given_to_read(place, decision == FOR_GOOD);
                    self.was_read(call, told).await;
                }
                self.is_answered(&id, answer);
            }
            Errand::Wrote {
                id,
                place,
                deed,
                answer,
                decision,
            } => {
                if let (Ok(_), Some(what)) = (&answer, deed.what()) {
                    self.is_given(&What::File(place), &decision);
                    self.watch.was_done_by_us(&what);
                    self.unseen
                        .retain(|known| known.what().as_ref() != Some(&what));
                    self.unseen.push(deed);
                }
                self.is_answered(&id, answer);
            }
            Errand::MayRun {
                id,
                run,
                row,
                decision,
            } => {
                if let Decision::Yes { .. } = decision {
                    self.is_given(&What::Command(run.line()), &decision);
                    if self.open.iter().any(|(open, _)| *open == id) {
                        self.open.retain(|(open, _)| *open != id);
                        self.runs(&id, &run, row);
                    }
                    return;
                }
                self.is_answered(&id, Err(decision.refusal()));
            }
            Errand::Answered(id, answer) => {
                self.is_answered(&id, answer);
            }
            Errand::Told(name, id, status) => self.tells_the_end(&name, &id, status).await,
            Errand::Ended(name, status) => self.terminal_ends(&name, status).await,
            Errand::Noticed { call, reason } => {
                let id = call.tool_use_id.clone().unwrap_or_default();
                if self.watch.was_allowed(&id) {
                    return;
                }
                let what = word(&call.tool_input, "command").map(str::to_owned);
                let what = what.or_else(|| What::by(&call).map(|what| what.told()));
                let what = what.unwrap_or_else(|| call.tool_name.clone());
                self.speaker.did_unasked(call);
                if reason.is_some() {
                    self.is_alarmed(RAN_UNASKED, &what).await;
                }
            }
            Errand::Checked(verdict) => self.is_checked(verdict.as_ref()).await,
        }
    }

    async fn is_granted(&mut self, call: &str, wanted: Wanted, decision: &Decision) {
        for what in &wanted.what {
            self.is_given(what, decision);
            match what {
                What::Command(command) => self.yes.is_given_once(command),
                What::Read(path) => {
                    if let Some(place) = real(path).await {
                        self.yes.is_given_to_read(place, *decision == FOR_GOOD);
                    }
                }
                What::File(_) => {}
            }
        }
        for (path, becomes) in wanted.becomes {
            self.yes.is_given_to_a_change(path, becomes);
        }
        self.watch.is_allowed(call, wanted.what);
    }

    fn is_given(&mut self, what: &What, decision: &Decision) {
        if *decision == FOR_GOOD {
            self.yes.is_given_for_good(what, &self.folder);
        }
    }

    fn hears_why(&mut self, decision: Decision) {
        match decision {
            Decision::No(Some(reason)) if self.turn.is_some() && reason != DENIED => {
                self.waiting.push_back(reason);
            }
            Decision::Refused(reason) => {
                let known = self.brief.take().into_iter();
                let all: Vec<String> = known.chain([reason]).collect();
                self.brief = Some(all.join("\n"));
            }
            _ => {}
        }
    }

    pub(crate) async fn notices(&mut self, now: Now) {
        let id = now.call.tool_use_id.clone().unwrap_or_default();
        self.unseen.retain(|known| {
            let known = known.what();
            !known.is_some_and(|known| now.what.contains(&known))
        });
        let lasting = self.yes.lasting_of(&now.what).await;
        match self.watch.looks(&id, &now.what, now.acts, &lasting) {
            Seen::Fine => {}
            Seen::Another { asked, ran } => {
                let both = [asked.told(), ran.told()].join("\n");
                self.is_alarmed(RAN_ANOTHER, &both).await;
            }
            Seen::Unasked => {
                let (speaker, common) = (self.speaker.clone(), self.common());
                self.jobs.spawn(async move {
                    if !now.is_over {
                        tokio::time::sleep(MAY_STILL_ASK).await;
                    }
                    let call = now.call;
                    let reason = speaker.judges(common, call.clone()).await;
                    Errand::Noticed { call, reason }
                });
            }
        }
    }

    async fn is_alarmed(&mut self, why: &str, what: &str) {
        if std::mem::replace(&mut self.watch.is_alarmed, true) {
            return;
        }
        self.lets_go_of_questions();
        self.waiting.clear();
        self.checks.abort_all();
        self.tells(HookKind::StopFailure {
            error: why.into(),
            error_details: what.into(),
            last_assistant_message: None,
        })
        .await;
        let whose = json!({ "sessionId": self.conversation });
        self.link.tells("session/cancel", &whose);
        if let Some(turn) = &mut self.turn {
            turn.ends_by(Instant::now() + STOPS_WITHIN);
        }
    }

    pub(crate) async fn tells_what_no_call_told(&mut self) {
        for deed in std::mem::take(&mut self.unseen) {
            let id = self.makes("wrote");
            let call = deed.call(&id);
            self.tells(HookKind::PreToolUse(call.clone())).await;
            self.tells(HookKind::PostToolUse {
                tool_name: call.tool_name,
                tool_input: call.tool_input,
                tool_use_id: Some(id),
                tool_response: deed.done,
                duration_ms: None,
            })
            .await;
        }
    }
}
