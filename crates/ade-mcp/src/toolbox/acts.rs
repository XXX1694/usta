use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use ade_bridge::Caller;
use ade_devices::live::{Area, Place};
use tokio::sync::broadcast;

use super::words;
use crate::catalog;

const KEPT_NEWS: usize = 256;
const KEPT_CALLS: usize = 256;
const CUT_SHORT: &str = "It was cut short.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Screen,
    Console,
    Picture,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Deed {
    Tap,
    Type,
    Key,
    Swipe { ends: Option<(Place, Place)> },
    Look(Look),
    Open,
    Check { passed: bool },
}

impl Look {
    pub(super) fn words(self) -> &'static str {
        match self {
            Look::Screen => "Read the screen",
            Look::Console => "Read the console",
            Look::Picture => "Take a screenshot",
        }
    }
}

impl Deed {
    pub fn tool(&self) -> Option<&'static str> {
        Some(match self {
            Deed::Tap => catalog::DEVICE_TAP,
            Deed::Type => catalog::DEVICE_TYPE,
            Deed::Key => catalog::DEVICE_KEY,
            Deed::Swipe { .. } => catalog::DEVICE_SWIPE,
            Deed::Look(Look::Screen) => catalog::GET_TREE,
            Deed::Look(Look::Console) => catalog::WEB_CONSOLE,
            Deed::Look(Look::Picture) => catalog::DEVICE_SCREENSHOT,
            Deed::Open => catalog::OPEN_APP,
            Deed::Check { .. } => return None,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Act {
    pub id: u64,
    pub screen: String,
    pub by: Caller,
    pub proven: bool,
    pub deed: Deed,
    pub area: Option<Area>,
    pub words: String,
    pub named: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum News {
    Began(Arc<Act>),
    By {
        act: u64,
        by: Caller,
    },
    At {
        act: u64,
        area: Area,
    },
    Landed {
        act: u64,
    },
    Failed {
        act: u64,
        why: String,
    },
    Heads {
        screen: String,
        by: Caller,
        area: Area,
    },
}

#[derive(Default)]
struct Calls {
    known: VecDeque<(String, Caller)>,
    unproven: VecDeque<(String, u64)>,
}

pub(crate) struct Acts {
    news: broadcast::Sender<News>,
    begun: AtomicU64,
    calls: Mutex<Calls>,
}

impl Default for Acts {
    fn default() -> Self {
        Self {
            news: broadcast::channel(KEPT_NEWS).0,
            begun: AtomicU64::new(0),
            calls: Mutex::default(),
        }
    }
}

pub(crate) struct Draft {
    pub screen: String,
    pub deed: Deed,
    pub area: Option<Area>,
    pub words: String,
}

pub(crate) struct Begun<'a> {
    acts: &'a Acts,
    act: u64,
    ended: bool,
}

fn kept<T>(line: &mut VecDeque<T>, one: T) {
    if line.len() == KEPT_CALLS {
        line.pop_front();
    }
    line.push_back(one);
}

impl Acts {
    pub(crate) fn news(&self) -> broadcast::Receiver<News> {
        self.news.subscribe()
    }

    pub(crate) fn heard(&self, tool_use: &str, by: Caller) {
        let mut calls = self.calls();
        let Calls { known, unproven } = &mut *calls;
        for (_, act) in unproven.iter().filter(|(call, _)| call == tool_use) {
            self.tell(News::By {
                act: *act,
                by: by.clone(),
            });
        }
        unproven.retain(|(call, _)| call != tool_use);
        kept(known, (tool_use.to_owned(), by));
    }

    pub(crate) fn begin(&self, tool_use: Option<&str>, draft: Draft) -> Begun<'_> {
        let act = self.begun.fetch_add(1, Ordering::Relaxed) + 1;
        let mut calls = self.calls();
        let by = tool_use.and_then(|id| {
            let known = calls.known.iter().rev().find(|(call, _)| call == id);
            known.map(|(_, by)| by.clone())
        });
        let proven = by.is_some() || tool_use.is_none();
        if let Some(id) = tool_use.filter(|_| !proven) {
            kept(&mut calls.unproven, (id.to_owned(), act));
        }
        self.announce(act, by.unwrap_or_default(), proven, draft);
        drop(calls);
        Begun {
            acts: self,
            act,
            ended: false,
        }
    }

    pub(crate) fn heads(&self, by: Option<Caller>, screen: &str, area: Area) {
        if let Some(by) = by {
            let screen = screen.to_owned();
            self.tell(News::Heads { screen, by, area });
        }
    }

    pub(crate) fn who_called(&self, tool_use: Option<&str>) -> Option<Caller> {
        let Some(id) = tool_use else {
            return Some(Caller::default());
        };
        let calls = self.calls();
        let known = calls.known.iter().rev().find(|(call, _)| call == id);
        known.map(|(_, by)| by.clone())
    }

    pub(crate) fn begin_by(&self, by: Caller, draft: Draft) -> Begun<'_> {
        let act = self.begun.fetch_add(1, Ordering::Relaxed) + 1;
        self.announce(act, by, true, draft);
        Begun {
            acts: self,
            act,
            ended: false,
        }
    }

    fn announce(&self, act: u64, by: Caller, proven: bool, draft: Draft) {
        self.tell(News::Began(Arc::new(Act {
            id: act,
            screen: draft.screen,
            by,
            proven,
            deed: draft.deed,
            area: draft.area,
            named: words::named(&draft.words),
            words: draft.words,
        })));
    }

    fn tell(&self, news: News) {
        let _ = self.news.send(news);
    }

    fn calls(&self) -> MutexGuard<'_, Calls> {
        self.calls.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Begun<'_> {
    pub(crate) fn landed(mut self, found: Option<Area>) {
        let act = self.act;
        if let Some(area) = found {
            self.acts.tell(News::At { act, area });
        }
        self.end(News::Landed { act });
    }

    pub(crate) fn failed(mut self, why: String) {
        let act = self.act;
        self.end(News::Failed { act, why });
    }

    fn end(&mut self, news: News) {
        self.ended = true;
        self.acts.tell(news);
    }
}

impl Drop for Begun<'_> {
    fn drop(&mut self) {
        if !self.ended {
            let (act, why) = (self.act, CUT_SHORT.to_owned());
            self.end(News::Failed { act, why });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draft() -> Draft {
        Draft {
            screen: "ios:one".to_owned(),
            deed: Deed::Tap,
            area: None,
            words: "Tap Sign in".to_owned(),
        }
    }

    fn by(agent: &str) -> Caller {
        Caller {
            agent: Some(agent.to_owned()),
            kind: Some("qa".to_owned()),
        }
    }

    fn all(news: &mut broadcast::Receiver<News>) -> Vec<News> {
        std::iter::from_fn(|| news.try_recv().ok()).collect()
    }

    #[test]
    fn a_call_that_was_announced_belongs_to_its_agent() {
        let acts = Acts::default();
        let mut news = acts.news();
        acts.heard("toolu_1", by("a1"));
        acts.heard("toolu_2", by("b2"));
        acts.begin(Some("toolu_2"), draft()).landed(None);
        acts.begin(Some("toolu_1"), draft()).landed(None);
        acts.begin(None, draft()).landed(None);
        let owners: Vec<(Option<String>, bool)> = all(&mut news)
            .into_iter()
            .filter_map(|news| match news {
                News::Began(act) => Some((act.by.agent.clone(), act.proven)),
                _ => None,
            })
            .collect();
        assert_eq!(
            owners,
            [
                (Some("b2".to_owned()), true),
                (Some("a1".to_owned()), true),
                (None, true)
            ]
        );
    }

    #[test]
    fn a_proof_that_comes_late_names_the_agent_afterwards_and_only_once() {
        let acts = Acts::default();
        let mut news = acts.news();
        acts.begin(Some("toolu_1"), draft()).landed(None);
        acts.heard("toolu_9", by("b2"));
        acts.heard("toolu_1", by("a1"));
        acts.heard("toolu_1", by("a1"));
        let told = all(&mut news);
        let News::Began(act) = &told[0] else {
            panic!("no beginning");
        };
        assert!(!act.proven && act.by == Caller::default());
        assert_eq!(
            told[1..],
            [
                News::Landed { act: 1 },
                News::By {
                    act: 1,
                    by: by("a1")
                }
            ]
        );
    }

    #[test]
    fn an_act_that_is_dropped_has_failed() {
        let acts = Acts::default();
        let mut news = acts.news();
        drop(acts.begin(None, draft()));
        assert!(matches!(all(&mut news)[1], News::Failed { act: 1, .. }));
    }

    #[test]
    fn calls_nobody_makes_do_not_pile_up() {
        let acts = Acts::default();
        for call in 0..KEPT_CALLS * 3 {
            acts.heard(&format!("toolu_{call}"), Caller::default());
            acts.begin(Some(&format!("other_{call}")), draft())
                .landed(None);
        }
        let calls = acts.calls();
        assert_eq!(calls.known.len(), KEPT_CALLS);
        assert_eq!(calls.unproven.len(), KEPT_CALLS);
    }
}
