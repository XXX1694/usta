use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::thread;

use ade_bridge::Tools;
use ade_core::{Call, Called, SessionId};
use ade_mcp::{Asked, Caller, Toolbox};

const THREAD: &str = "usta-demo-agent";

type Job = &'static [Call];

pub(super) struct Agents {
    toolbox: Toolbox,
    hands: HashMap<Option<String>, Sender<Job>>,
    calls: Arc<AtomicU64>,
    at_work: Arc<AtomicUsize>,
}

struct Agent {
    name: Option<String>,
    session: SessionId,
    toolbox: Toolbox,
    calls: Arc<AtomicU64>,
    at_work: Arc<AtomicUsize>,
}

impl Agents {
    pub(super) fn with(toolbox: Toolbox) -> Self {
        Self {
            toolbox,
            hands: HashMap::new(),
            calls: Arc::default(),
            at_work: Arc::default(),
        }
    }

    pub(super) fn are_idle(&self) -> bool {
        self.at_work.load(Ordering::SeqCst) == 0
    }

    pub(super) fn call(&mut self, session: SessionId, called: Called) {
        let Called { agent, calls } = called;
        let hand = self.hands.entry(agent.clone()).or_insert_with(|| {
            Agent {
                name: agent,
                session,
                toolbox: self.toolbox.clone(),
                calls: Arc::clone(&self.calls),
                at_work: Arc::clone(&self.at_work),
            }
            .sit_down()
        });
        self.at_work.fetch_add(1, Ordering::SeqCst);
        if hand.send(calls).is_err() {
            self.at_work.fetch_sub(1, Ordering::SeqCst);
        }
    }
}

impl Agent {
    fn sit_down(self) -> Sender<Job> {
        let (hand, jobs) = channel::<Job>();
        let started = thread::Builder::new()
            .name(THREAD.to_owned())
            .spawn(move || {
                for calls in jobs {
                    for call in calls {
                        self.make(call);
                    }
                    self.at_work.fetch_sub(1, Ordering::SeqCst);
                }
            });
        if let Err(error) = started {
            tracing::warn!(%error, "an agent of the demo has no thread");
        }
        hand
    }

    fn make(&self, call: &Call) {
        let number = self.calls.fetch_add(1, Ordering::SeqCst);
        let tool_use = format!("toolu_demo_{number}");
        let by = Caller {
            agent: self.name.clone(),
            kind: self.name.clone(),
        };
        self.toolbox.heard(self.session, &tool_use, by);
        let reply = self.toolbox.answer_now(&Asked {
            session: self.session,
            tool: call.tool.to_owned(),
            arguments: call.arguments(),
            tool_use: Some(tool_use),
        });
        tracing::debug!(tool = call.tool, failed = reply.failed, "{}", reply.text);
    }
}
