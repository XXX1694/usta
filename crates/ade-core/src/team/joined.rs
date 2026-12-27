use std::collections::HashMap;

use super::entry::{Entry, What};
use crate::ids::EventId;
use crate::trace::TraceEvent;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Joined {
    pub agent: String,
    pub launch: EventId,
    pub kind: String,
    pub name: Option<String>,
}

#[derive(Default)]
struct Told {
    kind: String,
    name: Option<String>,
}

#[derive(Default)]
struct Known {
    order: Vec<String>,
    under: HashMap<String, (EventId, String)>,
    by_their_launch: HashMap<String, EventId>,
    launches: HashMap<EventId, Told>,
}

impl Known {
    fn stands(&mut self, agent: &str, under: EventId, kind: &str) {
        self.order.retain(|known| known != agent);
        self.order.push(agent.to_owned());
        self.under
            .insert(agent.to_owned(), (under, kind.to_owned()));
    }

    fn hears(&mut self, entry: Entry) {
        match entry.what {
            What::Launch(launch) => {
                if let Some(agent) = &launch.agent {
                    self.stands(agent, entry.id, &launch.kind);
                    self.by_their_launch.insert(agent.clone(), entry.id);
                }
                let told = Told {
                    kind: launch.kind,
                    name: launch.name,
                };
                self.launches.insert(entry.id, told);
            }
            What::Report(report) => {
                let (Some(agent), Some(under)) = (report.agent, entry.by) else {
                    return;
                };
                let under = self.by_their_launch.get(&agent).copied().unwrap_or(under);
                self.stands(&agent, under, &entry.agent);
            }
            _ => {}
        }
    }

    fn all(mut self) -> Vec<Joined> {
        let order = std::mem::take(&mut self.order);
        let joined = order.into_iter().filter_map(|agent| {
            let (launch, said) = self.under.remove(&agent)?;
            let told = self.launches.get(&launch);
            Some(Joined {
                agent,
                launch,
                kind: told.map_or(said, |told| told.kind.clone()),
                name: told.and_then(|told| told.name.clone()),
            })
        });
        joined.collect()
    }
}

impl Joined {
    pub fn among<'a>(rows: impl IntoIterator<Item = &'a TraceEvent>) -> Vec<Self> {
        let mut known = Known::default();
        for entry in rows.into_iter().filter_map(Entry::of) {
            known.hears(entry);
        }
        known.all()
    }
}
