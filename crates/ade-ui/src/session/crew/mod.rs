mod block;
mod disc;
mod order;
pub(crate) mod row;
mod sight;
mod told;

pub(super) use block::block;
pub(super) use row::alone;

use std::collections::HashSet;
use std::sync::Arc;

use ade_core::{EventId, RowKind, Standing, Subagent, SubagentState, TimelineItem};
use gpui_kit::{App, Context, Window};

use super::SessionView;
use super::subagent::state_of;
use crate::motion::{Edge, Toggles};
use disc::Places;

#[derive(Default)]
pub(super) struct Crews {
    open: HashSet<EventId>,
    folds: Toggles<EventId>,
    places: Places,
    opened: Option<sight::Opened>,
}

pub(super) enum Part {
    Leads(Vec<Arc<Subagent>>),
    Follows,
}

fn belongs(item: &TimelineItem) -> bool {
    match item {
        TimelineItem::Subagent(_) => true,
        TimelineItem::Row(row) => row.kind() == RowKind::Letter && !row.failed(),
        _ => false,
    }
}

fn lead_of(items: &[TimelineItem], ix: usize) -> Option<usize> {
    if !belongs(items.get(ix)?) {
        return None;
    }
    let run = items[..=ix].iter().rposition(|item| !belongs(item));
    let from = run.map_or(0, |before| before + 1);
    let lead = items[from..=ix]
        .iter()
        .position(TimelineItem::is_subagent)?;
    Some(from + lead)
}

fn members(items: &[TimelineItem], lead: usize) -> Vec<Arc<Subagent>> {
    let run = items[lead..].iter().take_while(|item| belongs(item));
    run.filter_map(|item| match item {
        TimelineItem::Subagent(subagent) => Some(Arc::clone(subagent)),
        _ => None,
    })
    .collect()
}

impl SessionView {
    pub(super) fn told_items<'a>(&self, cx: &'a App) -> &'a [TimelineItem] {
        let state = self.cockpit.read(cx).state();
        let timeline = self.shown.and_then(|shown| state.timeline(shown));
        timeline.map_or(&[], |timeline| timeline.items())
    }

    pub(super) fn crew_lead(&self, ix: usize, cx: &App) -> Option<usize> {
        lead_of(self.told_items(cx), ix)
    }

    pub(super) fn crew_at(&self, ix: usize, cx: &App) -> Option<Part> {
        let items = self.told_items(cx);
        let lead = lead_of(items, ix)?;
        if lead != ix {
            return Some(Part::Follows);
        }
        let cockpit = self.cockpit.read(cx);
        let mut crew = members(items, lead);
        crew.retain(|member| !cockpit.is_unplaced(member.key()));
        Some(match crew.is_empty() {
            true => Part::Follows,
            false => Part::Leads(crew),
        })
    }

    pub(super) fn heard_of(&self, member: &Subagent, cx: &App) -> Vec<TimelineItem> {
        let others = self.cockpit.read(cx).also_heard_as(member.key());
        let told = self.told_items(cx).iter().filter_map(|item| match item {
            TimelineItem::Subagent(other) if others.contains(&other.key()) => Some(other),
            _ => None,
        });
        let heard = told.flat_map(|other| other.items());
        heard.chain(member.items()).cloned().collect()
    }

    pub(super) fn crew_of_several(&self, ix: usize, cx: &App) -> Option<Vec<EventId>> {
        let Some(Part::Leads(crew)) = self.crew_at(ix, cx) else {
            return None;
        };
        (crew.len() > 1).then(|| crew.iter().map(|member| member.key()).collect())
    }

    pub fn is_crew_open(&self, lead: EventId) -> bool {
        self.crews.open.contains(&lead)
    }

    fn crew_edge(&self, lead: EventId, window: &Window, cx: &App) -> Edge {
        let open = self.is_crew_open(lead);
        Edge::shown(open, self.crews.folds.since(lead), window, cx)
    }

    pub(super) fn crews_move(&self, cx: &App) -> bool {
        self.crews.folds.moving(cx)
    }

    fn turn_crew(&mut self, lead: EventId, opens: bool, cx: &App) {
        match opens {
            true => self.crews.open.insert(lead),
            false => self.crews.open.remove(&lead),
        };
        self.crews.folds.turn(lead, opens, cx);
    }

    pub(super) fn toggle_crew(&mut self, lead: EventId, ix: usize, cx: &mut Context<Self>) {
        let opens = !self.is_crew_open(lead);
        self.turn_crew(lead, opens, cx);
        self.crews.opened = opens.then(|| sight::Opened::at(ix));
        self.walk.stand(super::walk::Spot::Crew(lead));
        self.goes_elsewhere();
        self.list.remeasure_items(ix..ix + 1);
        cx.notify();
    }

    pub(super) fn unfold_to(&mut self, ix: usize, cx: &App) -> usize {
        let Some(lead) = self.crew_lead(ix, cx) else {
            return ix;
        };
        let several = self.crew_of_several(lead, cx);
        let first = several.and_then(|crew| crew.first().copied());
        if let Some(first) = first.filter(|first| !self.is_crew_open(*first)) {
            self.turn_crew(first, true, cx);
        }
        lead
    }

    fn standing_of(&self, member: &Subagent, cx: &App) -> Standing {
        let known = self.cockpit.read(cx).standing_of(member.key());
        known.unwrap_or_else(|| match state_of(member, self.shown_status(cx)) {
            SubagentState::Working => Standing::Works,
            SubagentState::Waiting => Standing::AsksYou,
            SubagentState::Done => Standing::Done,
            SubagentState::Failed => Standing::Failed,
            SubagentState::Stopped => Standing::Stopped,
            SubagentState::Left => Standing::Left,
        })
    }
}

#[cfg(test)]
mod tests {
    use ade_core::{BusEvent, Scene, Timeline};

    use super::*;

    fn told(scene: Scene) -> Timeline {
        let staged = scene.set();
        let mut timeline = Timeline::default();
        for event in &staged.events {
            if let BusEvent::Trace(trace) = event
                && Some(trace.session_id) == staged.shown
            {
                timeline.apply(Arc::clone(trace));
            }
        }
        timeline
    }

    #[test]
    fn agents_that_follow_each_other_stand_once_as_one_crew() {
        let timeline = told(Scene::Team);
        let items = timeline.items();
        let leads: Vec<usize> = (0..items.len())
            .filter(|ix| lead_of(items, *ix) == Some(*ix))
            .collect();
        assert_eq!(leads.len(), 1, "one row for the whole team");
        let crew = members(items, leads[0]);
        let all = items.iter().filter(|item| item.is_subagent()).count();
        assert_eq!(crew.len(), all, "nobody is lost");
    }

    #[test]
    fn what_is_said_between_two_launches_parts_the_crews() {
        let timeline = told(Scene::Team);
        let subagents = timeline.items().iter().filter(|item| item.is_subagent());
        let agents: Vec<TimelineItem> = subagents.cloned().collect();
        let said = timeline
            .items()
            .iter()
            .find(|item| matches!(item, TimelineItem::Text(_)))
            .cloned()
            .unwrap();
        let items = [
            agents[0].clone(),
            said,
            agents[1].clone(),
            agents[2].clone(),
        ];
        assert_eq!(lead_of(&items, 0), Some(0));
        assert_eq!(lead_of(&items, 1), None);
        assert_eq!(lead_of(&items, 3), Some(2));
        assert_eq!(members(&items, 0).len(), 1);
        assert_eq!(members(&items, 2).len(), 2);
    }
}
