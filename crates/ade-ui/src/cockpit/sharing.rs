mod edits;
#[cfg(test)]
mod heard;
mod learnt;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_core::{
    AgentKind, AgentStatus, BusEvent, BusRecv, SessionId, TaskSession, ToolStatus, TraceEvent,
    TracePayload,
};
use gpui_kit::Context;

use super::{Cockpit, GitView};
use crate::crew::capitalized;
use crate::fault::{Fault, about_neighbour};
use edits::{Edits, Looked};

const AT_ONCE: Duration = Duration::from_secs(5);
const STAYS: Duration = Duration::from_secs(3);
const LONGEST: Duration = Duration::from_secs(600);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Does {
    Reads,
    Edits,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hand {
    pub name: String,
    pub does: Does,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Where {
    Line(usize),
    Words(String),
    Somewhere,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edited {
    pub path: PathBuf,
    pub name: String,
    pub at: Instant,
    pub place: Where,
}

struct Touch {
    session: SessionId,
    helper: Option<String>,
    does: Does,
    at: Instant,
    is_over: bool,
    place: Where,
}

fn line_of(diff: &str) -> Option<usize> {
    let mut lines = diff.lines();
    let head = lines.find_map(|line| line.strip_prefix("@@ "))?;
    let start = head.split('+').nth(1)?.split([',', ' ']).next()?;
    let start: usize = start.parse().ok()?;
    Some(start + lines.take_while(|line| line.starts_with(' ')).count())
}

fn place_of(event: &TraceEvent) -> Where {
    match &event.payload {
        TracePayload::FileEdit { diff, .. } => line_of(diff).map_or(Where::Somewhere, Where::Line),
        TracePayload::Tool { input, .. } => {
            let first = input.pointer("/edits/0/old_string");
            let words = input.get("old_string").or(first);
            let words = words
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default();
            let line = words.lines().find(|line| !line.trim().is_empty());
            line.map_or(Where::Somewhere, |line| Where::Words(line.to_owned()))
        }
        _ => Where::Somewhere,
    }
}

fn touched(event: &TraceEvent) -> Option<(&str, Does, bool)> {
    match &event.payload {
        TracePayload::FileEdit { path, .. } => Some((path, Does::Edits, true)),
        TracePayload::Tool { input, status, .. } => {
            let path = input
                .get("file_path")
                .or_else(|| input.get("notebook_path"));
            let does = match input.get("content").or_else(|| input.get("old_string")) {
                Some(_) => Does::Edits,
                None if input.get("edits").is_some() => Does::Edits,
                None => Does::Reads,
            };
            Some((path?.as_str()?, does, *status != ToolStatus::Running))
        }
        _ => None,
    }
}

#[derive(Default)]
pub(super) struct Sharing {
    touches: HashMap<PathBuf, Vec<Touch>>,
    edits: HashMap<SessionId, Edits>,
    learnt: HashSet<SessionId>,
    turns: u64,
    changed: HashSet<SessionId>,
    dismissed: HashSet<(SessionId, SessionId)>,
    unsaved: Vec<PathBuf>,
}

impl Sharing {
    pub(super) fn forget(&mut self, id: SessionId) {
        self.edits.remove(&id);
        self.learnt.remove(&id);
        for touches in self.touches.values_mut() {
            touches.retain(|touch| touch.session != id);
        }
        self.changed.remove(&id);
        self.dismissed
            .retain(|(viewer, other)| *viewer != id && *other != id);
    }

    fn touch(&mut self, path: &str, touch: Touch) {
        let touches = self.touches.entry(PathBuf::from(path)).or_default();
        let is_the_same =
            |known: &Touch| (known.session, &known.helper) == (touch.session, &touch.helper);
        touches.retain(|known| !is_the_same(known));
        touches.push(touch);
    }

    pub(super) fn note_changed_files(&mut self, id: SessionId) {
        self.changed.insert(id);
    }

    pub(super) fn unsaved(&self) -> &[PathBuf] {
        &self.unsaved
    }

    pub(super) fn are_unsaved(&mut self, files: Vec<PathBuf>) -> bool {
        let is_news = self.unsaved != files;
        self.unsaved = files;
        is_news
    }

    pub(super) fn has_changed_files(&self, id: SessionId) -> bool {
        self.changed.contains(&id)
    }
}

fn left_its_copy(session: &TaskSession) -> bool {
    session.was_let_go() && session.slot.is_some()
}

pub(super) fn works_there(session: &TaskSession) -> bool {
    let is_there = session.is_active() || left_its_copy(session);
    is_there && session.agent != AgentKind::Shell
}

pub(super) fn has_its_own_changes(session: &TaskSession) -> bool {
    session.is_active() || session.was_let_go()
}

fn is_at_it(session: &TaskSession) -> bool {
    let status = session.agent_status;
    works_there(session) && matches!(status, AgentStatus::Working | AgentStatus::NeedsYou)
}

impl Cockpit {
    pub(super) fn follow_edits(&mut self, batch: &[BusRecv], at: Instant) {
        let mut edited: Vec<(SessionId, &str)> = Vec::new();
        for message in batch {
            let BusRecv::Event(BusEvent::Trace(event)) = message else {
                continue;
            };
            if let Some((path, does, is_over)) = touched(event) {
                let touch = Touch {
                    session: event.session_id,
                    helper: event.agent_id.clone(),
                    does,
                    at,
                    is_over,
                    place: place_of(event),
                };
                self.sharing.touch(path, touch);
            }
            if let TracePayload::FileEdit { path, .. } = &event.payload {
                self.sharing.note_changed_files(event.session_id);
                let at = event.finished_at.unwrap_or(event.started_at);
                self.sharing.note_an_edit(event.session_id, path, at);
                edited.push((event.session_id, path));
            }
        }
        for (id, path) in edited {
            if self.git_shows_it_changed(id, path) {
                self.sharing.was_seen_changed(id, path);
            }
        }
    }

    fn git_shows_it_changed(&self, id: SessionId, path: &str) -> bool {
        let known = self.state.session(id);
        let seen = known.and_then(|known| Some((&known.project_root, self.git_of(known)?)));
        seen.is_some_and(|(root, view)| {
            let dirty: Vec<&str> = view.files.iter().map(|file| file.path.as_str()).collect();
            let looked = Looked {
                roots: [root, &view.snapshot.root],
                dirty: &dirty,
                committed: None,
                at_work: &[],
            };
            looked.shows(path)
        })
    }

    fn name_of(&self, touch: &Touch) -> Option<String> {
        let helper = touch.helper.as_deref().and_then(|id| self.helper_named(id));
        let lead = self.state.session(touch.session)?.agent;
        Some(helper.unwrap_or_else(|| capitalized(lead.label())))
    }

    pub fn hand_in(&self, path: &Path, at: Instant) -> Option<String> {
        let touches = self.sharing.touches.get(path)?.iter().rev();
        let mut edits = touches.filter(|touch| touch.does == Does::Edits);
        let near = |touch: &&Touch| touch.at.max(at) - touch.at.min(at) <= AT_ONCE;
        self.name_of(edits.find(near)?)
    }

    pub fn edit_to_follow(
        &self,
        id: SessionId,
        in_front: Option<&Path>,
        now: Instant,
    ) -> Option<Edited> {
        let all = self.sharing.touches.iter();
        let all = all.flat_map(|(path, touches)| touches.iter().map(move |it| (path, it)));
        let edits = all.filter(|(_, it)| it.session == id && it.does == Does::Edits);
        let went_on = |known: &Touch| {
            let mut later = edits.clone();
            later.any(|(_, it)| it.helper == known.helper && it.at > known.at)
        };
        let goes_on = |(path, it): &(&PathBuf, &Touch)| {
            let stood = now.saturating_duration_since(it.at);
            let is_in_front = Some(path.as_path()) == in_front;
            is_in_front && !it.is_over && stood < LONGEST && !went_on(it)
        };
        let here = edits.clone().find(goes_on);
        let (path, touch) = here.or_else(|| edits.max_by_key(|(_, it)| it.at))?;
        Some(Edited {
            path: path.clone(),
            name: self.name_of(touch)?,
            at: touch.at,
            place: touch.place.clone(),
        })
    }

    pub fn hands_now(&self, now: Instant) -> HashMap<PathBuf, Vec<Hand>> {
        let is_there = |touch: &&Touch| {
            let stood = now.saturating_duration_since(touch.at);
            stood < if touch.is_over { STAYS } else { LONGEST }
        };
        let hand = |touch: &Touch| {
            Some(Hand {
                name: self.name_of(touch)?,
                does: touch.does,
            })
        };
        let all = self.sharing.touches.iter().map(|(path, touches)| {
            let hands = touches.iter().filter(is_there).filter_map(hand);
            (path.clone(), hands.collect::<Vec<Hand>>())
        });
        all.filter(|(_, hands)| !hands.is_empty()).collect()
    }

    pub fn agent_in(&self, project: ade_core::ProjectId) -> Option<&Arc<TaskSession>> {
        let root = &self.state.project(project)?.root;
        self.state
            .sessions()
            .iter()
            .filter(|session| is_at_it(session) && session.project_root == *root)
            .max_by_key(|session| session.updated_at)
    }

    pub(super) fn shows_git_of(&self, session: &TaskSession) -> bool {
        let is_there = has_its_own_changes(session) || self.is_in_use(session.id);
        is_there && !self.left_its_worktree(session)
    }

    pub(super) fn lands_the_edits(&mut self, root: &Path, view: &GitView) {
        let here = self.state.sessions().iter();
        let here = here.filter(|session| session.project_root == root);
        let here: Vec<&Arc<TaskSession>> = here.collect();
        let at_work = here.iter().filter(|session| is_at_it(session));
        let at_work: Vec<SessionId> = at_work.map(|session| session.id).collect();
        let here: Vec<SessionId> = here.iter().map(|session| session.id).collect();
        let dirty: Vec<&str> = view.files.iter().map(|file| file.path.as_str()).collect();
        let looked = Looked {
            roots: [root, &view.snapshot.root],
            dirty: &dirty,
            committed: view.snapshot.committed_at,
            at_work: &at_work,
        };
        self.sharing.land(&here, looked);
    }

    pub(crate) fn has_loose_work(&self, session: &TaskSession) -> Option<bool> {
        match session.slot {
            Some(_) => Some(session.diff.files > 0),
            None => self.sharing.has_loose_edits(session.id),
        }
    }

    pub(crate) fn took_its_edits_back(&self, session: &TaskSession) -> bool {
        self.sharing.took_every_edit_back(session.id)
    }

    pub(super) fn has_work_to_commit(&self, session: SessionId) -> bool {
        let is_working = self.state.session(session).is_some_and(|it| is_at_it(it));
        is_working || self.sharing.has_loose_edits(session) != Some(false)
    }

    pub(crate) fn has_handed_all_in(&self, session: &TaskSession) -> bool {
        let is_at_rest = !is_at_it(session) && session.slot.is_none();
        is_at_rest && self.has_loose_work(session) == Some(false)
    }

    pub fn neighbour_in_the_same_files(&self, id: SessionId) -> Option<(SessionId, &str)> {
        let is_here = |known: &&Arc<TaskSession>| works_there(known) || known.was_let_go();
        let session = self.state.session(id).filter(is_here)?;
        let is_beside = |other: &&Arc<TaskSession>| {
            let is_another = other.id != id && other.project_root == session.project_root;
            is_another && is_here(other) && !self.sharing.dismissed.contains(&(id, other.id))
        };
        let mut beside = self.state.sessions().iter().filter(is_beside);
        beside.find_map(|other| {
            let both = self.sharing.edited_by_both(id, other.id).min()?;
            Some((other.id, both))
        })
    }

    pub fn fault_of_sharing(&self, id: SessionId) -> Option<Fault> {
        let Some((other, path)) = self.neighbour_in_the_same_files(id) else {
            return self.fault_of_collision(id);
        };
        let title = &self.state.session(other)?.title;
        Some(about_neighbour(title, path, other))
    }

    pub fn dismiss_sharing(&mut self, id: SessionId, cx: &mut Context<Self>) {
        if self.neighbour_in_the_same_files(id).is_none()
            && let Some(collision) = self.clash_of(id)
        {
            self.hides_collision(&collision, cx);
        }
        while let Some((other, _)) = self.neighbour_in_the_same_files(id) {
            self.sharing.dismissed.insert((id, other));
        }
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_changed_line_of_a_diff_is_told() {
        let diff = "@@ -10,4 +12,5 @@\n one\n two\n-three\n+3\n four";
        assert_eq!(line_of(diff), Some(14));
        assert_eq!(line_of("@@ -0,0 +1 @@\n+new"), Some(1));
        assert_eq!(line_of("+a whole file"), None);
    }
}
