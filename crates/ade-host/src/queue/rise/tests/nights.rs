use std::collections::BTreeSet;

use ade_core::{
    Cause, Limit, Move, ProjectId, QueueDraft, QueueNews, QueueReason, QueueSend, QueueStep,
    QueuedTask, SendState, SendWhy, SessionId, Store, time,
};
use chrono::{DateTime, TimeDelta, Utc};

use super::super::{Rise, rises};
use crate::queue::talk::{Knows, last_of, what_it_knows};

const NIGHTS: u64 = 600;
const HOURS: usize = 60;
const NIGHT: &str = include_str!("../../../../../../docs/NIGHT.md");

type Ways = BTreeSet<(String, String)>;

fn drawn() -> Ways {
    let mut drawings = NIGHT.split("```mermaid").skip(2);
    let word = drawings.next().unwrap().split("```").next().unwrap();
    let arrows = word.lines().filter_map(|line| line.split_once(" --> "));
    let arrows = arrows.map(|(from, rest)| (from.trim(), rest.split(':').next().unwrap()));
    let own = arrows.filter(|(from, to)| *from != "[*]" && *to != "[*]");
    own.map(|(from, to)| (from.to_owned(), to.to_owned()))
        .collect()
}

struct Dice(u64);

impl Dice {
    fn throws(&mut self, sides: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(self.0 >> 33).unwrap() % sides
    }

    fn is_one_of(&mut self, sides: usize) -> bool {
        self.throws(sides) == 0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Said {
    TheTask,
    GoOn,
}

struct Agent {
    talk: usize,
    knows: bool,
    owes: Option<SendWhy>,
}

struct Night {
    seed: u64,
    dice: Dice,
    store: Store,
    now: DateTime<Utc>,
    task: QueuedTask,
    talks: Vec<Vec<(Said, DateTime<Utc>)>>,
    last_talk: Option<usize>,
    agent: Option<Agent>,
    typed: Vec<String>,
    gone: Ways,
}

impl Night {
    fn begins(seed: u64) -> Self {
        let now = time::now();
        let draft = QueueDraft::new(ProjectId::new(), "Fix the rounding");
        let mut night = Self {
            seed,
            dice: Dice(seed),
            store: Store::open_in_memory().unwrap(),
            now,
            task: QueuedTask::new(draft, 0, now),
            talks: Vec::new(),
            last_talk: None,
            agent: None,
            typed: Vec::new(),
            gone: Ways::new(),
        };
        night.meets(QueueNews::Begins(SessionId::new()));
        let begun = night.meets(QueueNews::IsReady).unwrap();
        night.starts(None, begun.sends);
        night
    }

    fn later(&mut self) -> DateTime<Utc> {
        self.now += TimeDelta::seconds(1);
        self.now
    }

    fn writes(&mut self, key: &str, write: impl FnOnce(&Store)) {
        let before = self.store.send(key).unwrap();
        write(&self.store);
        let after = self.store.send(key).unwrap();
        let (Some(before), Some(after)) = (before, after) else {
            return;
        };
        if (before.state, before.typed_at) != (after.state, after.typed_at) {
            let way = (format!("{:?}", before.state), format!("{:?}", after.state));
            self.gone.insert(way);
        }
    }

    fn keeps(&mut self, send: &QueueSend) {
        self.writes(&send.key, |store| store.keep_send(send).unwrap());
    }

    fn meets(&mut self, news: QueueNews) -> Option<Move> {
        let at = self.later();
        let moved = self.task.meets(news, at).ok()?;
        let send = moved.sends.and_then(|why| moved.task.send(why, 1, at));
        let kept = [moved.task.clone()];
        let key = send.as_ref().map(|send| send.key.clone());
        self.writes(&key.unwrap_or_default(), |store| {
            store.keep_queued(&kept, None, send.as_ref()).unwrap();
        });
        self.task = moved.task.clone();
        if let Some(agent) = &mut self.agent {
            agent.owes = moved.sends.or(agent.owes);
        }
        Some(moved)
    }

    fn starts(&mut self, conversation: Option<usize>, owes: Option<SendWhy>) {
        let talk = conversation.unwrap_or_else(|| {
            self.talks.push(Vec::new());
            self.talks.len() - 1
        });
        if self.dice.throws(4) > 0 {
            self.last_talk = Some(talk);
        }
        let knows = conversation.is_some();
        self.agent = Some(Agent { talk, knows, owes });
    }

    fn was_told(&self, said: Said, since: DateTime<Utc>) -> bool {
        let talk = self.last_talk.map(|talk| &self.talks[talk]);
        talk.is_some_and(|talk| talk.iter().any(|(it, at)| *it == said && *at >= since))
    }

    fn talk_that_knows(&self) -> Option<usize> {
        let knows = match what_it_knows(&self.task, &self.store.sends().unwrap()) {
            Knows::TheTask => true,
            Knows::Nothing => false,
            Knows::WhatTheTalkSays(since) => self.was_told(Said::TheTask, since),
        };
        self.last_talk.filter(|_| knows)
    }

    fn types(&mut self) {
        let is_held = matches!(self.task.step, QueueStep::Asked | QueueStep::Limited);
        let Some(agent) = self.agent.as_ref().filter(|_| !is_held) else {
            return;
        };
        let (Some(why), talk) = (agent.owes, agent.talk) else {
            return;
        };
        self.last_talk = Some(talk);
        let said = match (agent.knows, why) {
            (true, SendWhy::Mend | SendWhy::Reset) => Said::GoOn,
            _ => Said::TheTask,
        };
        let at = self.later();
        let planned = self.task.send(why, 1, at).unwrap();
        let mut send = self.store.send(&planned.key).unwrap().unwrap_or(planned);
        let was_heard = |night: &Self, at| night.was_told(said, at);
        if send.state.is_settled() || send.typed_at.is_some_and(|at| was_heard(self, at)) {
            (send.state, send.heard_at) = (SendState::Heard, Some(at));
            self.keeps(&send);
            self.agent = None;
            return self.falls(Cause::Cut);
        }
        (send.state, send.typed_at) = (SendState::Typed, Some(at));
        self.keeps(&send);
        if self.dice.is_one_of(6) {
            return self.is_cut();
        }
        if self.dice.is_one_of(6) {
            let conversation = self.talk_that_knows();
            return self.starts(conversation, Some(why));
        }
        let at = self.later();
        self.talks[talk].push((said, at));
        self.typed.push(format!("{said:?} for {}", send.key));
        if self.dice.is_one_of(4) {
            self.meets(QueueNews::Asks(QueueReason::Permission));
            return self.is_cut();
        }
        if self.dice.is_one_of(6) {
            return self.is_cut();
        }
        (send.state, send.heard_at) = (SendState::Heard, Some(at));
        self.keeps(&send);
        if self.dice.is_one_of(6) {
            return self.is_cut();
        }
        self.is_heard(why);
    }

    fn is_heard(&mut self, why: SendWhy) {
        if let Some(agent) = &mut self.agent {
            agent.owes = agent.owes.filter(|owed| *owed != why);
            agent.knows = true;
        }
        self.meets(QueueNews::Heard);
    }

    fn falls(&mut self, cause: Cause) {
        let owed = self.agent.as_ref().and_then(|agent| agent.owes);
        let Some(moved) = self.meets(QueueNews::Fell(cause)) else {
            return;
        };
        if moved.task.step == QueueStep::Starting {
            let conversation = self.talk_that_knows();
            self.starts(conversation, moved.sends.or(owed));
        }
    }

    fn was_cut(&mut self) {
        if self.task.started_at.is_none() && self.talk_that_knows().is_some() {
            self.meets(QueueNews::Heard).unwrap();
        }
        let moved = self.meets(QueueNews::Fell(Cause::Cut)).unwrap();
        if moved.task.step == QueueStep::Starting {
            let conversation = self.talk_that_knows();
            self.starts(conversation, moved.sends);
        }
    }

    fn is_cut(&mut self) {
        self.agent = None;
        self.task = self.store.queued(self.task.id).unwrap().unwrap();
        let sends = self.store.sends().unwrap();
        match rises(&self.task, last_of(&self.task, &sends)) {
            Rise::Stays => assert!(self.task.step.is_over(), "{:?} is lost", self.task.step),
            Rise::Prepares | Rise::StartsAnew => self.starts(None, Some(SendWhy::Task)),
            Rise::GoesOn(why) => {
                let conversation = self.talk_that_knows();
                self.starts(conversation, Some(why));
            }
            Rise::AsksTheTalk(why) => self.asks_the_talk(why),
            Rise::WasCut => self.was_cut(),
            Rise::StandsBy => {
                self.meets(QueueNews::Interrupted).unwrap();
                self.starts(self.last_talk, None);
            }
            Rise::WaitsForItsReset => {}
            Rise::ChecksAgain => {
                let asks_in_words = false;
                self.meets(QueueNews::Passed { asks_in_words }).unwrap();
            }
        }
    }

    fn asks_the_talk(&mut self, why: SendWhy) {
        let mut send = self.task.send(why, 1, self.now).unwrap();
        send = self.store.send(&send.key).unwrap().unwrap();
        let typed = send.typed_at.unwrap();
        let said = match why {
            SendWhy::Task => Said::TheTask,
            _ => Said::GoOn,
        };
        let is_the_task = self.task.started_at.is_none() && self.was_told(Said::TheTask, typed);
        if self.was_told(said, typed) || is_the_task {
            (send.state, send.heard_at) = (SendState::Heard, Some(typed));
            self.keeps(&send);
            self.meets(QueueNews::Heard).unwrap();
            return self.was_cut();
        }
        let conversation = match why {
            SendWhy::Task => None,
            _ => self.talk_that_knows(),
        };
        self.starts(conversation, Some(why));
    }

    fn goes_on(&mut self) {
        let agent_lives = self.agent.is_some() && self.dice.is_one_of(2);
        let moved = self.meets(QueueNews::GoesOn { agent_lives });
        if let Some(moved) = moved.filter(|_| !agent_lives) {
            let conversation = self.talk_that_knows();
            self.starts(conversation, moved.sends);
        }
    }

    fn hour_passes(&mut self) {
        let continue_at = self.now;
        match self.dice.throws(24) {
            0 => drop(self.meets(QueueNews::Asks(QueueReason::Permission))),
            1 => drop(self.meets(QueueNews::Answered)),
            2 => self.falls(Cause::SignedOut),
            3 => self.falls(Cause::Offline),
            4 => self.falls(Cause::Crashed { code: 1 }),
            5 => drop(self.meets(QueueNews::Interrupted)),
            6 => {
                let limit = Limit::FiveHour;
                self.meets(QueueNews::LimitReached { limit, continue_at });
            }
            7 => {
                self.meets(QueueNews::IsPutAside);
                self.is_cut();
            }
            8 | 9 => self.goes_on(),
            10 | 11 => self.is_cut(),
            _ => self.types(),
        }
    }

    fn holds(&self) {
        let all = || format!("seed {}: {:?} {:?}", self.seed, self.talks, self.typed);
        let told = self.talks.iter().flatten();
        let told = told.filter(|(said, _)| *said == Said::TheTask).count();
        assert!(told <= 1, "the task was told twice, {}", all());
        for talk in &self.talks {
            let first = talk.first().map(|(said, _)| *said);
            assert_ne!(first, Some(Said::GoOn), "it does not know what, {}", all());
        }
        let mut sent = self.typed.clone();
        sent.sort_unstable();
        sent.dedup();
        assert_eq!(sent.len(), self.typed.len(), "sent twice, {}", all());
        if self.task.step.holds_a_place() {
            assert!(self.agent.is_some(), "{:?} is lost, {}", self.task, all());
        }
    }
}

#[test]
fn a_night_cut_at_any_point_loses_no_task_and_tells_none_twice() {
    let (mut told, mut over) = (0, 0);
    let mut gone = Ways::new();
    for seed in 0..NIGHTS {
        let mut night = Night::begins(seed);
        for _ in 0..HOURS {
            if night.task.step.is_over() {
                break;
            }
            night.hour_passes();
            night.holds();
        }
        told += night.talks.iter().flatten().count();
        over += usize::from(night.task.step.is_over());
        gone.append(&mut night.gone);
    }
    assert!(told > 600 && over > 300, "{told} told, {over} over");
    let drawn = drawn();
    let not_drawn: Vec<_> = gone.difference(&drawn).collect();
    let never_gone: Vec<_> = drawn.difference(&gone).collect();
    assert!(not_drawn.is_empty(), "docs/NIGHT.md lacks {not_drawn:?}");
    assert!(never_gone.is_empty(), "no word goes {never_gone:?}");
}
