use std::collections::HashMap;
use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, DiffStat, Folder, GroupState, ProjectId, QueueStep, QueueTaskId,
    QueuedTask, SessionId, TaskSession, Variant, VariantGroup, VariantGroupId, title_of,
};

#[derive(Debug, Default)]
pub struct Ways {
    groups: Vec<Arc<VariantGroup>>,
    tasks: HashMap<QueueTaskId, Arc<QueuedTask>>,
    faces: Vec<Arc<TaskSession>>,
}

pub fn name_of(group: &VariantGroup) -> String {
    title_of(&group.text).unwrap_or_else(|| group.text.trim().to_owned())
}

fn weight(step: QueueStep) -> u8 {
    match step {
        QueueStep::Asked => 0,
        QueueStep::Working | QueueStep::Starting | QueueStep::Preparing | QueueStep::Checking => 1,
        QueueStep::Limited => 2,
        QueueStep::Waiting => 3,
        QueueStep::Done => 4,
        QueueStep::Failed | QueueStep::Stopped | QueueStep::Skipped => 5,
    }
}

pub fn lead(group: &VariantGroup) -> Option<&Variant> {
    let variants = group.variants.iter();
    variants.min_by_key(|variant| (weight(variant.course.step), variant.no))
}

pub fn none_worked(group: &VariantGroup) -> bool {
    let mut variants = group.variants.iter();
    group.is_over() && !variants.any(|variant| variant.course.step == QueueStep::Done)
}

pub fn goes_on_again(variant: &Variant, session: &TaskSession) -> bool {
    let began = session.turn_started_at;
    let is_later = began.is_some_and(|began| began > variant.course.since);
    let is_at_work = matches!(
        session.agent_status,
        AgentStatus::Working | AgentStatus::NeedsYou
    );
    variant.course.step.is_over() && is_later && is_at_work
}

fn status_of(group: &VariantGroup, lead: &Variant) -> AgentStatus {
    match lead.course.step {
        QueueStep::Asked => AgentStatus::NeedsYou,
        _ if none_worked(group) && group.is_judged => AgentStatus::Failed,
        _ if group.is_over() && group.is_judged => AgentStatus::ReadyForReview,
        _ => AgentStatus::Working,
    }
}

impl Ways {
    pub fn groups(&self) -> &[Arc<VariantGroup>] {
        &self.groups
    }

    pub fn group(&self, id: VariantGroupId) -> Option<&Arc<VariantGroup>> {
        self.groups.iter().find(|group| group.id == id)
    }

    pub fn of_session(&self, session: SessionId) -> Option<&Arc<VariantGroup>> {
        let mut groups = self.groups.iter();
        groups.find(|group| group.of_session(session).is_some())
    }

    pub fn of_task(&self, task: QueueTaskId) -> Option<&Arc<VariantGroup>> {
        let mut groups = self.groups.iter();
        groups.find(|group| group.of_task(task).is_some())
    }

    pub fn open_one(&self, session: SessionId) -> Option<&Arc<VariantGroup>> {
        let group = self.of_session(session);
        group.filter(|group| !group.is_decided())
    }

    pub(super) fn stands_behind(&self, session: SessionId) -> bool {
        self.of_session(session).is_some_and(|group| {
            let own = group.of_session(session).map(|variant| variant.no);
            let is_with_the_person = |variant: &Variant| variant.folder == Folder::WithThePerson;
            let was_left = group.of_session(session).is_some_and(is_with_the_person);
            match group.state {
                GroupState::Running | GroupState::Ready => true,
                GroupState::Chosen | GroupState::None => own != group.chosen && !was_left,
                GroupState::Gone => !was_left,
            }
        })
    }

    pub fn face_of(&self, group: VariantGroupId) -> Option<&Arc<TaskSession>> {
        let group = self.group(group)?;
        let mut faces = self.faces.iter();
        faces.find(|face| group.of_session(face.id).is_some())
    }

    pub(super) fn faces(&self) -> impl Iterator<Item = &Arc<TaskSession>> {
        self.faces.iter()
    }

    pub(super) fn keep_their_copies(&self) -> impl Iterator<Item = SessionId> {
        self.groups.iter().flat_map(|group| group.holds())
    }

    pub(super) fn hold_in(&self, project: ProjectId) -> usize {
        let groups = self.groups.iter();
        let groups = groups.filter(|group| group.project_id == project && group.has_copies);
        groups.map(|group| group.holds().count()).sum()
    }

    pub(super) fn hears(&mut self, event: &BusEvent) -> bool {
        match event {
            BusEvent::Variants(group) => {
                self.groups.retain(|known| known.id != group.id);
                self.groups.push(Arc::clone(group));
                self.groups.sort_by_key(|group| (group.made_at, group.id));
            }
            BusEvent::VariantsGone(id) => self.groups.retain(|group| group.id != *id),
            BusEvent::ProjectRemoved(id) => {
                self.groups.retain(|group| group.project_id != *id);
                return false;
            }
            BusEvent::QueueTask(task) if self.of_task(task.id).is_some() => {
                self.takes(Arc::clone(task));
            }
            BusEvent::QueueMorning(morning) => return self.of_task(morning.task).is_some(),
            BusEvent::QueueTaskRemoved(id) => return self.tasks.remove(id).is_some(),
            _ => return false,
        }
        true
    }

    pub(super) fn takes(&mut self, task: Arc<QueuedTask>) {
        self.tasks.insert(task.id, task);
    }

    pub fn task(&self, id: QueueTaskId) -> Option<&Arc<QueuedTask>> {
        self.tasks.get(&id)
    }

    pub(crate) fn tasks(&self) -> impl Iterator<Item = &Arc<QueuedTask>> {
        self.tasks.values()
    }

    fn face(group: &VariantGroup, sessions: &[Arc<TaskSession>]) -> Option<Arc<TaskSession>> {
        let session_of = |variant: &Variant| {
            let mut sessions = sessions.iter();
            sessions.find(|session| session.id == variant.session)
        };
        let status_again = |variant: &Variant| {
            let session = session_of(variant)?;
            goes_on_again(variant, session).then_some(session.agent_status)
        };
        let mut all = group.variants.iter();
        let asks = all.find(|it| status_again(it) == Some(AgentStatus::NeedsYou));
        let lead = asks.or_else(|| lead(group))?;
        let known = session_of(lead);
        let status = match (asks, group.variants.iter().find_map(status_again)) {
            (Some(_), _) => AgentStatus::NeedsYou,
            (None, Some(_)) => AgentStatus::Working,
            (None, None) => status_of(group, lead),
        };
        let mut face = match known {
            Some(known) => TaskSession::clone(known),
            None => TaskSession::new("", "", "")
                .with_id(lead.session)
                .with_project(group.project_id),
        };
        let name = name_of(group);
        face.given_title = Some(name.clone());
        face.title = name;
        face.agent_status = status;
        (face.slot, face.branch, face.diff) = (None, None, DiffStat::default());
        (face.trouble, face.tasks) = (None, Vec::new());
        Some(Arc::new(face))
    }

    pub(super) fn looks_again(&mut self, sessions: &[Arc<TaskSession>]) {
        let open = self.groups.iter().filter(|group| !group.is_decided());
        self.faces = open.filter_map(|it| Self::face(it, sessions)).collect();
    }
}

#[cfg(test)]
mod tests {
    use ade_core::{VariantDraft, VariantsDraft, time};

    use super::*;

    fn group() -> VariantGroup {
        let each = [VariantDraft::default(), VariantDraft::default()];
        let draft = VariantsDraft::new(ProjectId::new(), "Fix the rounding", each);
        let base = ("7c2e91a".to_owned(), None);
        VariantGroup::of(VariantGroupId::new(), &draft, base, 0, time::now()).0
    }

    fn with(steps: [QueueStep; 2], is_judged: bool) -> Ways {
        let mut group = group();
        for (variant, step) in group.variants.iter_mut().zip(steps) {
            variant.course = variant.course.clone().goes(step, time::now());
        }
        group.is_judged = is_judged;
        let mut ways = Ways::default();
        assert!(ways.hears(&BusEvent::Variants(Arc::new(group))));
        ways.looks_again(&[]);
        ways
    }

    #[test]
    fn a_group_has_one_face_and_it_says_what_matters_most() {
        use QueueStep as Step;
        for (steps, is_judged, status, no) in [
            (
                [Step::Waiting, Step::Waiting],
                false,
                AgentStatus::Working,
                1,
            ),
            ([Step::Done, Step::Asked], false, AgentStatus::NeedsYou, 2),
            ([Step::Done, Step::Working], false, AgentStatus::Working, 2),
            ([Step::Done, Step::Failed], false, AgentStatus::Working, 1),
            (
                [Step::Failed, Step::Done],
                true,
                AgentStatus::ReadyForReview,
                2,
            ),
            ([Step::Failed, Step::Stopped], true, AgentStatus::Failed, 1),
        ] {
            let ways = with(steps, is_judged);
            let faces: Vec<_> = ways.faces().collect();
            assert_eq!(faces.len(), 1);
            assert_eq!(faces[0].agent_status, status, "{steps:?}");
            assert_eq!(faces[0].shown_title(), "Fix the rounding");
            let lead = ways.groups()[0].variant(no).unwrap();
            assert_eq!(faces[0].id, lead.session, "{steps:?}");
        }
    }

    #[test]
    fn after_the_choice_the_taken_one_stands_alone() {
        let mut ways = with([QueueStep::Done, QueueStep::Done], true);
        let mut group = VariantGroup::clone(&ways.groups()[0]);
        let [first, second] = [0, 1].map(|at| group.variants[at].session);
        assert!(ways.stands_behind(first) && ways.stands_behind(second));
        assert!(group.takes(Some(2), time::now()));
        ways.hears(&BusEvent::Variants(Arc::new(group.clone())));
        ways.looks_again(&[]);
        assert_eq!(ways.faces().count(), 0);
        assert!(ways.stands_behind(first) && !ways.stands_behind(second));
        assert!(ways.open_one(second).is_none());
        group.variants[0].folder = Folder::WithThePerson;
        ways.hears(&BusEvent::Variants(Arc::new(group.clone())));
        assert!(!ways.stands_behind(first), "the person looks after it");
        ways.hears(&BusEvent::VariantsGone(group.id));
        assert!(ways.groups().is_empty() && !ways.stands_behind(first));
    }
}
