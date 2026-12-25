use std::collections::{HashMap, HashSet};
use std::io;
use std::path::PathBuf;
use std::sync::Arc;

use ade_board::{Pair, RunIs, RunState, Stands, accept, pairs, side_by_side};
use ade_core::pointed::{Compared as Told, Seen};
use ade_core::{AgentStatus, SessionId, TaskSession, TimelineItem, time};
use chrono::{DateTime, Utc};
use gpui_kit::{AppContext as _, Context, Entity, Task};
use image::ImageFormat;

use super::Cockpit;
use crate::board::{Desk, Moved};
use crate::closed::Part;

const LOOKS: &str = "looks";

#[derive(Clone, Debug)]
pub struct Judged {
    pub pair: Pair,
    pub is_accepted: bool,
}

#[derive(Clone, Debug)]
pub struct Comparison {
    pub run: Arc<RunState>,
    pub judged: Vec<Judged>,
    pub at: DateTime<Utc>,
}

#[derive(Default)]
pub(super) struct Before {
    of: HashMap<SessionId, Arc<Comparison>>,
    known: HashSet<String>,
}

impl Judged {
    pub fn is_open(&self) -> bool {
        !self.is_accepted && self.pair.stands != Stands::Same
    }
}

impl Comparison {
    pub fn new(run: Arc<RunState>, pairs: Vec<Pair>) -> Self {
        let judged = pairs.into_iter().map(|pair| Judged {
            pair,
            is_accepted: false,
        });
        Self {
            run,
            judged: judged.collect(),
            at: time::now(),
        }
    }

    pub fn open(&self) -> impl Iterator<Item = usize> + '_ {
        let judged = self.judged.iter().enumerate();
        judged
            .filter(|(_, judged)| judged.is_open())
            .map(|(at, _)| at)
    }
}

impl Cockpit {
    fn accepted_looks(&self, session: SessionId) -> Option<PathBuf> {
        let project = self.state.session(session)?.project_id?;
        Some(self.home_or_aside().join(LOOKS).join(project.to_string()))
    }

    pub(super) fn compare_what_ended(
        &mut self,
        desk: Entity<Desk>,
        _: &Moved,
        cx: &mut Context<Self>,
    ) {
        if !Part::Before.is_open() {
            return;
        }
        let runs = desk.read(cx).state().runs.clone();
        for run in runs.into_iter().filter(|run| run.is != RunIs::Going) {
            if !self.before.known.insert(run.id.clone()) {
                continue;
            }
            let has_looks = |run: &RunState| {
                let mut steps = run.lanes.iter().flat_map(|lane| &lane.steps);
                steps.any(|step| step.look.is_some())
            };
            let session: Option<SessionId> = run.owner.parse().ok();
            let place = session.and_then(|session| Some((session, self.accepted_looks(session)?)));
            let Some((session, accepted)) = place.filter(|_| has_looks(&run)) else {
                continue;
            };
            let compared = Arc::clone(&run);
            let found = cx.background_spawn(async move { pairs(&compared, &accepted) });
            cx.spawn(async move |this, cx| {
                let pairs = found.await;
                this.update(cx, |this, cx| {
                    this.shows_the_looks(session, Comparison::new(run, pairs), cx);
                })
                .ok();
            })
            .detach();
        }
    }

    pub fn shows_the_looks(
        &mut self,
        session: SessionId,
        comparison: Comparison,
        cx: &mut Context<Self>,
    ) {
        if !comparison.judged.is_empty() {
            self.before.of.insert(session, Arc::new(comparison));
            cx.notify();
        }
    }

    pub fn looks_of(&self, session: &TaskSession) -> Option<&Arc<Comparison>> {
        let comparison = self.before.of.get(&session.id)?;
        let is_busy = matches!(
            session.agent_status,
            AgentStatus::Working | AgentStatus::NeedsYou
        );
        let timeline = self.state.timeline(session.id);
        let mut items = timeline
            .into_iter()
            .flat_map(|told| told.items().iter().rev());
        let asked = items.find_map(|item| match item {
            TimelineItem::Prompt(event) => Some(event.started_at),
            _ => None,
        });
        let is_of_this_turn = asked.is_none_or(|asked| asked <= comparison.at);
        (is_of_this_turn && !is_busy).then_some(comparison)
    }

    pub fn accept_the_look(
        &mut self,
        session: SessionId,
        at: Vec<usize>,
        cx: &mut Context<Self>,
    ) -> Option<Task<io::Result<()>>> {
        let accepted = self.accepted_looks(session)?;
        let comparison = Arc::clone(self.before.of.get(&session)?);
        let chosen = at.iter().filter_map(|at| comparison.judged.get(*at));
        let chosen: Vec<Pair> = chosen.map(|judged| judged.pair.clone()).collect();
        let run = Arc::clone(&comparison.run);
        let written = cx.background_spawn(async move {
            chosen
                .iter()
                .try_for_each(|pair| accept(&run, pair, &accepted))
        });
        Some(cx.spawn(async move |this, cx| {
            written.await?;
            this.update(cx, |this, cx| {
                if let Some(known) = this.before.of.get_mut(&session) {
                    let known = Arc::make_mut(known);
                    for at in at {
                        if let Some(judged) = known.judged.get_mut(at) {
                            judged.is_accepted = true;
                        }
                    }
                }
                cx.notify();
            })
            .map_err(io::Error::other)
        }))
    }

    pub fn writes_a_look(
        &self,
        session: SessionId,
        at: usize,
        cx: &Context<Self>,
    ) -> Option<Task<io::Result<PathBuf>>> {
        let home = self.home_or_aside();
        let root = self.state.session(session)?.project_root.clone();
        let comparison = Arc::clone(self.before.of.get(&session)?);
        Some(cx.background_spawn(async move {
            let Judged { pair, .. } = &comparison.judged[at];
            let run = &comparison.run;
            let lane = &run.lanes[pair.lane];
            let read = |look: &ade_board::Look| image::open(&look.file);
            let before = pair.before.as_ref().map(read).transpose();
            let before = before.map_err(io::Error::other)?;
            let after = read(&pair.after).map_err(io::Error::other)?;
            let places = match &pair.stands {
                Stands::Changed(places) => places.clone(),
                _ => Vec::new(),
            };
            let picture = side_by_side(
                before.map(|picture| picture.into_rgb8()).as_ref(),
                &after.into_rgb8(),
                &places,
            );
            let mut png = io::Cursor::new(Vec::new());
            let written = picture.write_to(&mut png, ImageFormat::Png);
            written.map_err(io::Error::other)?;
            let told = Told {
                scenario: run.scenario.clone(),
                step: run.steps[pair.step].clone(),
                device: format!("{} ({})", lane.name, lane.platform),
                size: pair.after.size,
                places: places
                    .iter()
                    .map(|it| Seen {
                        left: it.left,
                        top: it.top,
                        width: it.width(),
                        height: it.height(),
                    })
                    .collect(),
                has_before: pair.before.is_some(),
            };
            let values = ade_git::secrets_of(&root);
            told.write(&home, session, &values, &png.into_inner())
        }))
    }
}
