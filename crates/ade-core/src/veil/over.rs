use std::borrow::Cow;
use std::sync::Arc;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::printed::without_named;
use super::values::Values;
use crate::bus::BusEvent;
use crate::change::SessionChange;
use crate::given;
use crate::private::is_private;
use crate::queue::{QueueReason, QueuedTask, TaskCheck};
use crate::trace::{TraceEvent, TracePayload};
use crate::variants::VariantGroup;

pub const HIDDEN: &str = "<hidden, a file with secrets>";
const PATHS: [&str; 3] = ["file_path", "path", "notebook_path"];
const HOLD_CONTENT: [&str; 4] = ["content", "old_string", "new_string", "edits"];
const STAND_FOR_THINGS: [&str; 14] = [
    "id",
    "project_root",
    "transcript",
    "agent_session",
    "agent",
    "branch",
    "model",
    "path",
    "file_path",
    "capture",
    "hash",
    "started_at",
    "finished_at",
    "type",
];

impl Values {
    pub fn over(&self, event: BusEvent) -> BusEvent {
        match event {
            BusEvent::Trace(event) => BusEvent::Trace(self.trace(event)),
            BusEvent::Session(session) => BusEvent::Session(self.told(session)),
            BusEvent::Activity(activity) => BusEvent::Activity(self.told(activity)),
            BusEvent::Handoff(packet) => BusEvent::Handoff(self.told(packet)),
            BusEvent::Proof(proof) => BusEvent::Proof(self.told(proof)),
            BusEvent::Whisper(session, said) => BusEvent::Whisper(session, self.told(said)),
            BusEvent::Checkpoint(session, news) => BusEvent::Checkpoint(session, self.told(news)),
            BusEvent::QueueTask(task) => BusEvent::QueueTask(self.queued(task)),
            BusEvent::QueueMorning(morning) => BusEvent::QueueMorning(self.told(morning)),
            BusEvent::Variants(group) => BusEvent::Variants(self.variants(group)),
            BusEvent::Change(session, change) if !matches!(*change, SessionChange::Root(_)) => {
                BusEvent::Change(session, self.told(change))
            }
            BusEvent::Forge(session, Some(followed)) => {
                BusEvent::Forge(session, Some(self.told(followed)))
            }
            other => other,
        }
    }

    pub fn queued(&self, task: Arc<QueuedTask>) -> Arc<QueuedTask> {
        let reason = self.told(Arc::new(task.reason.clone()));
        let is_over = task.step.is_over();
        let forgets = |written: &str| is_over.then(|| self.veiled(written)).flatten();
        let text = forgets(&task.text);
        let check = match &task.check {
            TaskCheck::Own(line) => forgets(line).map(TaskCheck::Own),
            TaskCheck::Project | TaskCheck::None => None,
        };
        if *reason == task.reason && text.is_none() && check.is_none() {
            return task;
        }
        let reason = Option::<QueueReason>::clone(&reason);
        Arc::new(QueuedTask {
            reason,
            text: text.unwrap_or_else(|| task.text.clone()),
            check: check.unwrap_or_else(|| task.check.clone()),
            ..QueuedTask::clone(&task)
        })
    }

    pub fn variants(&self, group: Arc<VariantGroup>) -> Arc<VariantGroup> {
        if group.is_over() {
            return self.told(group);
        }
        let mut told = VariantGroup::clone(&self.told(Arc::clone(&group)));
        told.text.clone_from(&group.text);
        for (told, own) in told.variants.iter_mut().zip(&group.variants) {
            told.hint.clone_from(&own.hint);
        }
        Arc::new(told)
    }

    fn trace(&self, event: Arc<TraceEvent>) -> Arc<TraceEvent> {
        let event = match without_the_content(&event.payload) {
            Some(payload) => {
                let mut event = TraceEvent::clone(&event);
                event.payload = payload;
                Arc::new(event)
            }
            None => event,
        };
        self.told(event)
    }

    fn told<T: Serialize + DeserializeOwned>(&self, thing: Arc<T>) -> Arc<T> {
        let Ok(mut value) = serde_json::to_value(&*thing) else {
            return thing;
        };
        if !self.walks(&mut value) {
            return thing;
        }
        serde_json::from_value(value).map_or(thing, Arc::new)
    }

    fn walks(&self, value: &mut Value) -> bool {
        match value {
            Value::String(text) => match self.veiled(text) {
                Some(told) => {
                    *text = told;
                    true
                }
                None => false,
            },
            Value::Array(all) => all
                .iter_mut()
                .fold(false, |changed, one| self.walks(one) | changed),
            Value::Object(all) => all
                .iter_mut()
                .filter(|(name, _)| !stands_for_a_thing(name))
                .fold(false, |changed, (_, one)| self.walks(one) | changed),
            _ => false,
        }
    }
}

fn stands_for_a_thing(name: &str) -> bool {
    STAND_FOR_THINGS.contains(&name) || name.ends_with("_id")
}

fn without_the_content(payload: &TracePayload) -> Option<TracePayload> {
    match payload {
        TracePayload::FileEdit {
            path,
            added,
            removed,
            diff,
        } if is_private(path) && !diff.is_empty() => Some(TracePayload::FileEdit {
            path: path.clone(),
            added: *added,
            removed: *removed,
            diff: String::new(),
        }),
        TracePayload::Command {
            command,
            exit_code,
            output,
        } if given::is_named_in(command) && !output.is_empty() => Some(TracePayload::Command {
            command: command.clone(),
            exit_code: *exit_code,
            output: HIDDEN.to_owned(),
        }),
        TracePayload::Command {
            command,
            exit_code,
            output,
        } => match without_named(output) {
            Cow::Owned(output) => Some(TracePayload::Command {
                command: command.clone(),
                exit_code: *exit_code,
                output,
            }),
            Cow::Borrowed(_) => None,
        },
        TracePayload::Tool {
            tool,
            input,
            output,
            status,
        } if is_about_a_private_file(input) => {
            let mut input = input.clone();
            if let Value::Object(input) = &mut input {
                for name in HOLD_CONTENT {
                    if let Some(content) = input.get_mut(name) {
                        *content = Value::from(HIDDEN);
                    }
                }
            }
            Some(TracePayload::Tool {
                tool: tool.clone(),
                input,
                output: output.as_ref().map(|_| HIDDEN.to_owned()),
                status: *status,
            })
        }
        _ => None,
    }
}

fn is_about_a_private_file(input: &Value) -> bool {
    let mut named = PATHS.iter().filter_map(|name| input.get(name)?.as_str());
    named.any(|path| is_private(path) || given::is_named_in(path))
}
