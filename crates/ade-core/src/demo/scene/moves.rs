use ade_words::{Tongue, said_in};
use serde_json::json;

use super::beat::{Move, Who};
use super::teller::Teller;
use super::tongue::{in_the_tongue, line};
use crate::deeds::{self, Named, Tense};
use crate::demo::script::Step;
use crate::fact::Fact;
use crate::session::{AgentStatus, GateStatus};
use crate::trace::{ToolStatus, TraceKind, TracePayload};

const MILLIS: u64 = 1_000;
const WRITING: i64 = 9;
const TALKING: i64 = 5;
const JOINTS: [&str; 2] = [" on ", " of "];
const PHONES: [&str; 3] = ["Harbor phone", "iPhone 17 Pro", "Pixel 9 Pro"];
const WAITING: &str = "Waiting for an answer";

pub(super) struct Shown {
    pub(super) kind: TraceKind,
    pub(super) summary: String,
    pub(super) payload: TracePayload,
}

fn whole_seconds(millis: u64) -> i64 {
    i64::try_from(millis.div_ceil(MILLIS)).unwrap_or(1)
}

pub(super) fn seconds_of(step: &Step) -> i64 {
    match step {
        Step::Tool { millis, .. } | Step::Shell { millis, .. } | Step::Gate { millis, .. } => {
            whole_seconds(*millis)
        }
        Step::Edit { .. } => WRITING,
        Step::Say(_) | Step::Think(_) => TALKING,
        _ => 1,
    }
}

fn spoken(kind: TraceKind, text: &str) -> Shown {
    let text = text.trim_end();
    Shown {
        kind,
        summary: text.lines().next().unwrap_or_default().to_owned(),
        payload: TracePayload::Text {
            text: text.to_owned(),
        },
    }
}

fn said(tool: &str, target: &str, done: bool) -> String {
    let tense = if done { Tense::Done } else { Tense::Running };
    match deeds::of(tool) {
        Some(deed) => said_in(Tongue::English, || deed.say(tense, Some(target))),
        None => format!("{tool} {target}"),
    }
}

fn named(target: &str) -> Named {
    let parts = JOINTS.iter().find_map(|joint| {
        let (_, device) = target.rsplit_once(joint)?;
        PHONES.contains(&device).then(|| device.to_owned())
    });
    Named {
        said: target.to_owned(),
        on: parts,
    }
}

pub(super) fn fact_of(step: &Step) -> Option<Fact> {
    let Step::Tool { tool, target, .. } = step else {
        return None;
    };
    deeds::of(tool).filter(|_| !target.is_empty())?;
    Some(Fact::Deed {
        tool: (*tool).to_owned(),
        named: Some(named(target)),
    })
}

pub(super) fn shown(step: &Step, done: bool) -> Option<Shown> {
    Some(match step {
        Step::Think(text) => spoken(TraceKind::Thought, text),
        Step::Say(text) => spoken(TraceKind::Message, in_the_tongue(text)),
        Step::Tool {
            tool,
            target,
            output,
            ..
        } => Shown {
            kind: TraceKind::ToolCall,
            summary: said(tool, target, done),
            payload: TracePayload::Tool {
                tool: (*tool).to_owned(),
                input: match target.is_empty() || deeds::of(tool).is_some() {
                    true => json!({}),
                    false => json!({ "target": target }),
                },
                output: done.then(|| (*output).to_owned()),
                status: if done {
                    ToolStatus::Completed
                } else {
                    ToolStatus::Running
                },
            },
        },
        Step::Edit {
            path,
            added,
            removed,
            diff,
        } => {
            let name = path.rsplit('/').next().unwrap_or(path);
            Shown {
                kind: TraceKind::FileEdit,
                summary: format!("Edit {name} (+{added} −{removed})"),
                payload: TracePayload::FileEdit {
                    path: (*path).to_owned(),
                    added: *added,
                    removed: *removed,
                    diff: diff.trim_end_matches('\n').to_owned(),
                },
            }
        }
        Step::Shell {
            command,
            output,
            exit_code,
            ..
        } => Shown {
            kind: TraceKind::Command,
            summary: (*command).to_owned(),
            payload: TracePayload::Command {
                command: (*command).to_owned(),
                exit_code: done.then_some(*exit_code),
                output: if done { *output } else { "" }.to_owned(),
            },
        },
        Step::Gate {
            check,
            command,
            passed,
            output,
            ..
        } => Shown {
            kind: TraceKind::GateCheck,
            summary: (*command).to_owned(),
            payload: TracePayload::Gate {
                check: (*check).to_owned(),
                command: (*command).to_owned(),
                status: match (done, passed) {
                    (false, _) => GateStatus::Running,
                    (true, true) => GateStatus::Passed,
                    (true, false) => GateStatus::Failed,
                },
                output: if done { *output } else { "" }.to_owned(),
                ended: None,
            },
        },
        Step::Device {
            platform,
            action,
            detail,
        } => Shown {
            kind: TraceKind::DeviceAction,
            summary: format!("{action} · {}", in_the_tongue(detail)),
            payload: TracePayload::Device {
                platform: (*platform).to_owned(),
                action: (*action).to_owned(),
                detail: in_the_tongue(detail).to_owned(),
                capture: None,
            },
        },
        Step::Draw {
            key,
            title,
            drawing,
        } => Shown {
            kind: TraceKind::Drawing,
            summary: (*title).to_owned(),
            payload: TracePayload::Drawing {
                key: (*key).to_owned(),
                drawing: serde_json::from_str(drawing).unwrap_or_default(),
            },
        },
        _ => return None,
    })
}

impl Teller {
    pub(super) fn make(&mut self, step: &'static Move) {
        match step {
            Move::Does(Who::Main, step) => self.play(step),
            Move::Does(Who::Helper(at), step) => {
                let by = self.member(*at);
                self.step(
                    step,
                    by.as_ref().map(|(launch, agent)| (*launch, agent.as_str())),
                );
            }
            Move::Begins(who, step) => self.begins(*who, step),
            Move::Ends(who) => self.ends(*who),
            Move::Reports(at, text) => {
                if let Some((launch, agent)) = self.member(*at) {
                    self.report(launch, &agent, text);
                }
            }
            Move::Asks(at, request, attention) => {
                self.ends(Who::Helper(*at));
                let author = self.crew.get(*at).cloned();
                self.request(request, author.as_ref());
                self.session.agent_status = AgentStatus::NeedsYou;
                let now = self.now;
                self.session.goes_back_to(line(WAITING), now);
                self.session.asks_for(line(attention));
            }
            Move::Turns { status, activity } => {
                self.session.agent_status = *status;
                let now = self.now;
                self.session.goes_back_to(line(activity), now);
                self.session.asks_for_nothing();
            }
            Move::Calls(..) | Move::Shows(_) | Move::Tells(_) | Move::Queues(_) | Move::Rests => {}
            Move::Puts {
                question,
                options,
                about,
            } => {
                self.question(question, (options, about), None);
                self.session.agent_status = AgentStatus::NeedsYou;
                let now = self.now;
                self.session.goes_back_to(line(WAITING), now);
                self.session.asks_for(line(question));
            }
            Move::Hires(by, hire) => self.hires(*by, hire),
            Move::Writes {
                by,
                to,
                line,
                text,
                wakes,
            } => self.writes((*by, *to), (line, text), *wakes),
            Move::HandsIn(at, text, tokens) => self.hands_in(*at, text, *tokens),
            Move::Fails(at, why) => self.fails(*at, why),
        }
    }

    pub(super) fn member(&self, at: usize) -> Option<(crate::ids::EventId, String)> {
        let member = self.crew.get(at)?;
        Some((member.launch, member.agent.clone()))
    }

    fn begins(&mut self, who: Who, step: &'static Step) {
        self.goes_on(who);
        let by = match who {
            Who::Main => None,
            Who::Helper(at) => self.member(at),
        };
        let by = by.as_ref().map(|(launch, agent)| (*launch, agent.as_str()));
        let Some(event) = self.drawn(step, by, false) else {
            return;
        };
        self.show(event.clone());
        let running = Some((event, step));
        match who {
            Who::Main => self.own = running,
            Who::Helper(at) => {
                if let Some(member) = self.crew.get_mut(at) {
                    member.running = running;
                }
            }
        }
    }

    fn ends(&mut self, who: Who) {
        let running = match who {
            Who::Main => self.own.take(),
            Who::Helper(at) => self
                .crew
                .get_mut(at)
                .and_then(|member| member.running.take()),
        };
        let Some((event, step)) = running else {
            return;
        };
        if let Some(ended) = shown(step, true) {
            self.count(step);
            self.publish(event.with_payload(ended.payload), 0);
        }
    }
}
