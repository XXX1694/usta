use ade_bridge::{HookKind, ToolCall};
use serde_json::{Value, json};

use crate::allow::is_in_one_of;
use crate::deed::{Deed, changed};
use crate::files::{NO_FILE, Read, Write, is_plain_in, leads_to, may_be_read_unasked};
use crate::life::Life;
use crate::may::{Decision, NOT_ALLOWED};
use crate::requests::Errand;
use crate::speech::{Answer, CANCELLED, NOT_FOUND, Refusal};

const GRANTED: Decision = Decision::Yes { for_good: false };

fn cancelled() -> Answer {
    Err(Refusal::new(CANCELLED, NOT_ALLOWED))
}

impl Life {
    pub(crate) fn reads(&mut self, id: Value, read: Read) {
        let (folder, granted) = (self.folder.clone(), self.yes.places_to_read());
        let deed = Deed {
            tool: "Read".to_owned(),
            input: json!({ "file_path": read.path.to_string_lossy() }),
            done: Value::Null,
        };
        let call = deed.call(&self.makes("read"));
        let question = self.question(call.clone(), false, Vec::new());
        let asked = id.clone();
        self.waits_for_the_person(&id, cancelled(), async move {
            let Some(place) = read.place().await else {
                return Errand::Answered(asked, Err(Refusal::new(NOT_FOUND, NO_FILE)));
            };
            let is_plain = may_be_read_unasked(&read.path, &place, &folder).await;
            let decision = match is_plain || granted.contains(&place) {
                true => GRANTED,
                false => question.decides().await,
            };
            let answer = match &decision {
                Decision::Yes { .. } => read.at(place.clone()).is_answered().await,
                other => Err(other.refusal()),
            };
            Errand::Read {
                id: asked,
                place,
                call: (!is_plain).then_some(call),
                answer,
                decision,
            }
        });
    }

    pub(crate) async fn was_read(&mut self, call: ToolCall, told: &Value) {
        self.tells(HookKind::PreToolUse(call.clone())).await;
        self.tells(HookKind::PostToolUse {
            tool_name: call.tool_name,
            tool_input: call.tool_input,
            tool_use_id: call.tool_use_id,
            tool_response: json!({ "stdout": told["content"] }),
            duration_ms: None,
        })
        .await;
    }

    pub(crate) fn writes(&mut self, id: Value, write: Write) {
        let was_granted = self.yes.takes_the_change(&write.path, &write.content);
        let (folder, granted) = (self.folder.clone(), self.yes.folders());
        let asked = id.clone();
        let name = self.makes("write");
        let mut question = self.question(ToolCall::default(), false, Vec::new());
        self.waits_for_the_person(&id, cancelled(), async move {
            let before = match write.before().await {
                Ok(before) => before,
                Err(refusal) => return Errand::Answered(asked, Err(refusal)),
            };
            let path = write.path.to_string_lossy();
            let deed = changed(&path, before.as_deref(), &write.content);
            let place = leads_to(&write.path, &folder).await;
            let place = place.unwrap_or_else(|| write.path.clone());
            let there = place.to_string_lossy();
            let shown = changed(&there, before.as_deref(), &write.content);
            question.call = shown.call(&name);
            let decision = match was_granted {
                true => question.after_a_yes().await,
                false => {
                    question.is_known = is_plain_in(&write.path, &folder).await
                        || is_in_one_of(&granted, &write.path).await;
                    question.decides().await
                }
            };
            let answer = match &decision {
                Decision::Yes { .. } => write.is_done().await,
                other => Err(other.refusal()),
            };
            Errand::Wrote {
                id: asked,
                place,
                deed,
                answer,
                decision,
            }
        });
    }
}
