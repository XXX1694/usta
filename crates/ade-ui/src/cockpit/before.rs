mod compared;

use std::collections::{HashMap, HashSet};
use std::io;
use std::path::PathBuf;
use std::sync::Arc;

use ade_board::{RunIs, RunState, Stands, accept, pairs, side_by_side};
use ade_core::pointed::{Compared as Told, Seen};
use ade_core::{AgentStatus, SessionId, TaskSession, TimelineItem};
use chrono::{DateTime, Utc};
use gpui_kit::{AppContext as _, Context, Entity, Task};
use image::ImageFormat;

pub use self::compared::{Comparison, Judged, LookAt, Unseen};
use super::Cockpit;
use crate::board::{Desk, Moved};
use crate::closed::Part;

const LOOKS: &str = "looks";

#[derive(Default)]
pub(super) struct Before {
    of: HashMap<SessionId, Arc<Comparison>>,
    known: HashSet<String>,
}

struct Accepted {
    at: PathBuf,
    by: String,
}

impl Cockpit {
    fn accepted_looks(&self, session: SessionId) -> Option<Accepted> {
        let session = self.state.session(session)?;
        let project = session.project_id?.to_string();
        let copy = || session.project_root.display().to_string();
        Some(Accepted {
            at: self.home_or_aside().join(LOOKS).join(project),
            by: session.branch.clone().unwrap_or_else(copy),
        })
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
            let has_screens = |run: &RunState| {
                let mut steps = run.lanes.iter().flat_map(|lane| &lane.steps);
                steps.any(|step| step.look.is_some() || step.no_look.is_some())
            };
            let session: Option<SessionId> = run.owner.parse().ok();
            let place = session.and_then(|session| Some((session, self.accepted_looks(session)?)));
            let Some((session, accepted)) = place.filter(|_| has_screens(&run)) else {
                continue;
            };
            let compared = Arc::clone(&run);
            let found =
                cx.background_spawn(async move { pairs(&compared, &accepted.at, &accepted.by) });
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
        let known = self.before.of.get(&session);
        let known = known.filter(|known| self.is_of_this_turn(session, known.at));
        let whole = match known {
            Some(known) => known.followed_by(comparison),
            None => comparison,
        };
        self.before.of.insert(session, Arc::new(whole));
        cx.notify();
    }

    fn is_of_this_turn(&self, session: SessionId, at: DateTime<Utc>) -> bool {
        let timeline = self.state.timeline(session);
        let mut items = timeline
            .into_iter()
            .flat_map(|told| told.items().iter().rev());
        let asked = items.find_map(|item| match item {
            TimelineItem::Prompt(event) => Some(event.started_at),
            _ => None,
        });
        asked.is_none_or(|asked| asked <= at)
    }

    pub fn looks_of(&self, session: &TaskSession) -> Option<&Arc<Comparison>> {
        let comparison = self.before.of.get(&session.id)?;
        let is_busy = matches!(
            session.agent_status,
            AgentStatus::Working | AgentStatus::NeedsYou
        );
        let is_told = !is_busy && !comparison.judged.is_empty();
        (is_told && self.is_of_this_turn(session.id, comparison.at)).then_some(comparison)
    }

    pub fn accept_the_look(
        &mut self,
        session: SessionId,
        at: Vec<LookAt>,
        cx: &mut Context<Self>,
    ) -> Option<Task<io::Result<()>>> {
        let accepted = self.accepted_looks(session)?;
        let comparison = Arc::clone(self.before.of.get(&session)?);
        let chosen = at.iter().filter_map(|at| comparison.find(at));
        let chosen: Vec<Judged> = chosen.cloned().collect();
        let written = cx.background_spawn(async move {
            let Accepted { at, by } = &accepted;
            chosen
                .iter()
                .try_for_each(|judged| accept(&judged.run, &judged.pair, at, by))
        });
        Some(cx.spawn(async move |this, cx| {
            written.await?;
            this.update(cx, |this, cx| {
                if let Some(known) = this.before.of.get_mut(&session) {
                    let known = Arc::make_mut(known);
                    for at in &at {
                        known.accept(at);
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
        at: &LookAt,
        cx: &Context<Self>,
    ) -> Option<Task<io::Result<PathBuf>>> {
        let home = self.home_or_aside();
        let root = self.state.session(session)?.project_root.clone();
        let judged = self.before.of.get(&session)?.find(at)?.clone();
        Some(cx.background_spawn(async move {
            let Judged { run, pair, .. } = &judged;
            let lane = judged.lane();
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
                step: judged.step().to_owned(),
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
