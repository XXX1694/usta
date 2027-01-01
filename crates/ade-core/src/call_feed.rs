use std::sync::Arc;

use chrono::TimeDelta;

use crate::server_call::ServerCall;
use crate::trace::TraceEvent;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Chosen {
    pub server: Option<String>,
    pub only_failed: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CallFeed {
    calls: Vec<Arc<TraceEvent>>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shown<'a> {
    pub calls: Vec<&'a Arc<TraceEvent>>,
    pub failed: usize,
    pub lasted: TimeDelta,
}

impl CallFeed {
    pub fn of<'a>(events: impl IntoIterator<Item = &'a Arc<TraceEvent>>) -> Self {
        let calls = events.into_iter();
        let mut calls: Vec<Arc<TraceEvent>> = calls
            .filter(|event| ServerCall::of(event).is_some())
            .cloned()
            .collect();
        calls.sort_by_key(|event| event.started_at);
        Self { calls }
    }

    pub fn len(&self) -> usize {
        self.calls.len()
    }

    pub fn is_empty(&self) -> bool {
        self.calls.is_empty()
    }

    pub fn servers(&self) -> Vec<&str> {
        let mut servers = Vec::new();
        for call in self.calls.iter().filter_map(|event| ServerCall::of(event)) {
            if !servers.contains(&call.server) {
                servers.push(call.server);
            }
        }
        servers
    }

    pub fn shown(&self, chosen: &Chosen) -> Shown<'_> {
        let fits = |event: &&Arc<TraceEvent>| {
            ServerCall::of(event).is_some_and(|call| {
                let is_of_it = chosen.server.as_deref().is_none_or(|it| it == call.server);
                is_of_it && (call.failed() || !chosen.only_failed)
            })
        };
        let calls: Vec<&Arc<TraceEvent>> = self.calls.iter().filter(fits).collect();
        let failed =
            |event: &&&Arc<TraceEvent>| ServerCall::of(event).is_some_and(|it| it.failed());
        Shown {
            failed: calls.iter().filter(failed).count(),
            lasted: calls.iter().filter_map(|event| event.duration()).sum(),
            calls,
        }
    }
}
