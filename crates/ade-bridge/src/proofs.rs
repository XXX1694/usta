use std::collections::{HashMap, HashSet};
use std::fs;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use ade_core::{
    AgentStatus, BusEvent, BusQueue, CheckpointNews, EventBus, Proof, ProvenChange, SessionId,
    TaskSession, TraceEvent, TraceKind, TracePayload,
};
use ade_git::{Checkpoints, GitError};
use ade_project::OwnConfigs;
use ade_project::safe::{private_folder, replace_as};
use chrono::{DateTime, Utc};

const FOLDER: &str = "proofs";
const KEPT: usize = 20;
const SETTLING: Duration = Duration::from_millis(400);

struct Place {
    folder: PathBuf,
    is_at_work: bool,
    stands: Option<PathBuf>,
}

struct Task {
    proof: Proof,
    folder: PathBuf,
    point: Option<String>,
    last_words: Option<String>,
    beside: HashSet<PathBuf>,
}

struct Due {
    session: SessionId,
    task: Task,
}

pub(crate) struct Proofs {
    home: PathBuf,
    bus: EventBus,
    heard: BusQueue,
    places: HashMap<SessionId, Place>,
    points: HashMap<SessionId, String>,
    tasks: HashMap<SessionId, Task>,
}

impl Proofs {
    pub(crate) fn of(home: &Path, bus: &EventBus) -> Self {
        Self {
            home: home.to_path_buf(),
            heard: bus.queue(is_about_a_task),
            bus: bus.clone(),
            places: HashMap::new(),
            points: HashMap::new(),
            tasks: HashMap::new(),
        }
    }

    pub(crate) async fn collect(&mut self) {
        let Self {
            home,
            bus,
            heard,
            places,
            points,
            tasks,
        } = self;
        loop {
            match heard.recv().await {
                Some(BusEvent::Session(session)) => {
                    let known = places.remove(&session.id);
                    let known = known.filter(|known| known.folder == session.project_root);
                    let place = Place {
                        folder: session.project_root.clone(),
                        is_at_work: is_at_work(&session),
                        stands: known.and_then(|known| known.stands),
                    };
                    if place.is_at_work {
                        let others = tasks.iter_mut().filter(|(id, _)| **id != session.id);
                        for (_, task) in others {
                            task.beside.insert(place.folder.clone());
                        }
                    }
                    let place = places.entry(session.id).insert_entry(place).into_mut();
                    if has_come_to_rest(&session)
                        && let Some(task) = tasks.remove(&session.id)
                    {
                        place.stands = Some(task.proof.stands_in().to_path_buf());
                        let due = Due {
                            session: session.id,
                            task,
                        };
                        tokio::spawn(write_down(home.clone(), bus.clone(), due));
                    }
                }
                Some(BusEvent::Checkpoint(session, news)) => {
                    if let CheckpointNews::Taken(point) = news.as_ref() {
                        points.insert(session, point.id.clone());
                        if let Some(task) = tasks.get_mut(&session) {
                            task.point.get_or_insert_with(|| point.id.clone());
                        }
                    }
                }
                Some(BusEvent::Trace(event)) => {
                    let session = event.session_id;
                    if let Some(asked) = asked_in(&event) {
                        let before = tasks.remove(&session);
                        let place = places.get(&session);
                        let stands = match before {
                            Some(task) => Some(task.proof.stands_in().to_path_buf()),
                            None => place.and_then(|place| place.stands.clone()),
                        };
                        let folder = place.map(|place| place.folder.clone()).unwrap_or_default();
                        let proof = Proof::begins(session, asked, event.started_at);
                        let proof = proof.works_in(&folder, stands);
                        let beside = places
                            .iter()
                            .filter(|(id, place)| **id != session && place.is_at_work)
                            .map(|(_, place)| place.folder.clone())
                            .collect();
                        let task = Task {
                            proof,
                            folder,
                            point: points.remove(&session),
                            last_words: None,
                            beside,
                        };
                        tasks.insert(session, task);
                    } else if let Some(task) = tasks.get_mut(&session) {
                        task.hear(&event);
                    }
                }
                Some(BusEvent::SessionDeleted(session)) => {
                    tasks.remove(&session);
                    points.remove(&session);
                    places.remove(&session);
                    let gone = home.join(FOLDER).join(session.to_string());
                    let _ = tokio::task::spawn_blocking(move || fs::remove_dir_all(gone)).await;
                }
                None => return,
                _ => {}
            }
        }
    }
}

fn is_about_a_task(event: &BusEvent) -> bool {
    matches!(
        event,
        BusEvent::Session(_)
            | BusEvent::Checkpoint(..)
            | BusEvent::Trace(_)
            | BusEvent::SessionDeleted(_)
    )
}

fn has_come_to_rest(session: &TaskSession) -> bool {
    !session.waits_for_subagents
        && !matches!(
            session.agent_status,
            AgentStatus::Working | AgentStatus::NeedsYou
        )
}

fn is_at_work(session: &TaskSession) -> bool {
    session.waits_for_subagents || session.agent_status == AgentStatus::Working
}

fn share_files(folder: &Path, other: &Path, session: SessionId) -> bool {
    if folder == other {
        return true;
    }
    let root = |folder: &Path| Checkpoints::of(folder, &session.to_string()).ok();
    match (root(folder), root(other)) {
        (Some(mine), Some(theirs)) => mine.root() == theirs.root(),
        _ => false,
    }
}

pub fn latest_proof(
    home: &Path,
    session: SessionId,
    folder: &Path,
    files: &[String],
) -> Option<Proof> {
    let kept = home.join(FOLDER).join(session.to_string());
    let written = fs::read_dir(kept).ok()?;
    let written = written.filter_map(|entry| Some(entry.ok()?.path()));
    let newest = written.filter(|file| file.extension().is_some_and(|end| end == "json"));
    let page = newest.max()?;
    let mut proof: Proof = serde_json::from_slice(&fs::read(&page).ok()?).ok()?;
    let arrived = arrived_since(folder, proof.head.as_deref());
    let own = proof.changes.iter().map(|change| change.path.as_str());
    let all = own.chain(files.iter().map(String::as_str));
    let own_configs = OwnConfigs::at(home);
    let touched = match &arrived {
        Ok(arrived) => {
            let all = all.chain(arrived.iter().map(String::as_str));
            touched(folder, all, &own_configs).into_iter().max()
        }
        Err(_) => (proof.changed_at <= Some(proof.ended_at)).then(Utc::now),
    };
    if let Some(at) = touched.filter(|at| Some(*at) > proof.changed_at.max(Some(proof.ended_at))) {
        proof.may_have_changed(at);
        remember(&page, &proof);
    }
    Some(proof)
}

fn arrived_since(folder: &Path, head: Option<&str>) -> Result<Vec<String>, GitError> {
    let now = ade_git::stands_at(folder);
    match head.filter(|head| now.as_deref().is_some_and(|now| now != *head)) {
        Some(head) => ade_git::paths_since(folder, head),
        None => Ok(Vec::new()),
    }
}

fn remember(page: &Path, proof: &Proof) {
    let written = serde_json::to_vec_pretty(proof).map_err(std::io::Error::from);
    if let Err(error) = written.and_then(|whole| replace_as(page, &whole, Some(0o600))) {
        tracing::warn!(%error, "a proof does not remember that something changed since");
    }
}

fn paths(changes: &[ProvenChange]) -> impl Iterator<Item = &str> {
    changes.iter().map(|change| change.path.as_str())
}

fn top_of(folder: &Path) -> PathBuf {
    let root = Checkpoints::of(folder, "any").map(|kept| kept.root().to_path_buf());
    root.unwrap_or_else(|_| folder.to_path_buf())
}

fn touched<'a>(
    folder: &Path,
    files: impl IntoIterator<Item = &'a str>,
    own_configs: &OwnConfigs,
) -> Vec<DateTime<Utc>> {
    let root = top_of(folder);
    let touched = files.into_iter().filter_map(|path| {
        let file = root.join(path);
        if own_configs.wrote(&file) {
            return None;
        }
        let there = file
            .ancestors()
            .take_while(|place| *place != root)
            .chain([root.as_path()])
            .find_map(|place| fs::symlink_metadata(place).ok())?;
        let nanoseconds = u32::try_from(there.ctime_nsec()).unwrap_or_default();
        let moved = DateTime::from_timestamp(there.ctime(), nanoseconds)?;
        Some(moved.max(there.modified().ok()?.into()))
    });
    touched.collect()
}

fn asked_in(event: &TraceEvent) -> Option<&str> {
    match &event.payload {
        TracePayload::Text { text } if event.kind == TraceKind::Prompt => Some(text),
        _ => None,
    }
}

impl Task {
    fn hear(&mut self, event: &TraceEvent) {
        self.proof.hear(event);
        if event.kind == TraceKind::Message
            && event.agent_id.is_none()
            && let TracePayload::Text { text } = &event.payload
        {
            self.last_words = Some(text.clone());
        }
    }
}

async fn write_down(home: PathBuf, bus: EventBus, due: Due) {
    tokio::time::sleep(SETTLING).await;
    let written = tokio::task::spawn_blocking(move || {
        let Due { session, task } = due;
        let mut proof = task.proof;
        let words = task.last_words.as_deref().and_then(first_sentence);
        proof.ends(words);
        let own_configs = OwnConfigs::at(&home);
        let mut counted = changes_in(&task.folder, session, task.point.as_deref());
        if let Some(counted) = &mut counted {
            let root = top_of(&task.folder);
            counted.retain(|change| !own_configs.wrote(&root.join(&change.path)));
        }
        let shares = |other: &PathBuf| share_files(&task.folder, other, session);
        proof.shared = task.beside.iter().any(shares);
        let found = paths(counted.as_deref().unwrap_or_default());
        let all = paths(&proof.changes).chain(found);
        let touched = touched(&task.folder, all, &own_configs).into_iter();
        let by_others = touched.filter(|at| !proof.is_written_by_its_checks(*at));
        if let Some(at) = by_others.max() {
            proof.may_have_changed(at);
        }
        proof.changes = counted.unwrap_or(proof.changes);
        proof.head = ade_git::stands_at(&task.folder);
        if !proof.says_something() {
            return None;
        }
        if let Err(error) = keep(&home, &proof) {
            tracing::warn!(%error, "the proof of a task could not be written");
        }
        Some(proof)
    })
    .await;
    if let Ok(Some(proof)) = written {
        bus.publish(BusEvent::Proof(Arc::new(proof)));
    }
}

fn first_sentence(text: &str) -> Option<String> {
    let line = text
        .lines()
        .map(|line| line.trim_start_matches(|sign: char| "#*_> `".contains(sign)))
        .find(|line| !line.is_empty())?;
    let end = line.find(". ").map_or(line.len(), |at| at + 1);
    Some(line[..end].to_owned())
}

fn changes_in(folder: &Path, session: SessionId, point: Option<&str>) -> Option<Vec<ProvenChange>> {
    let kept = Checkpoints::of(folder, &session.to_string()).ok()?;
    kept.changes_since(point?).ok()
}

fn keep(home: &Path, proof: &Proof) -> std::io::Result<()> {
    let folder = home.join(FOLDER).join(proof.session_id.to_string());
    private_folder(&folder)?;
    let name = proof.began_at.format("%Y%m%dT%H%M%S%3f").to_string();
    let whole = serde_json::to_vec_pretty(proof)?;
    replace_as(&folder.join(format!("{name}.json")), &whole, Some(0o600))?;
    let page = proof.markdown();
    replace_as(
        &folder.join(format!("{name}.md")),
        page.as_bytes(),
        Some(0o600),
    )?;
    let mut names: Vec<PathBuf> = fs::read_dir(&folder)?
        .filter_map(|entry| Some(entry.ok()?.path()))
        .collect();
    names.sort_unstable();
    let extra = names.len().saturating_sub(KEPT * 2);
    for old in &names[..extra] {
        fs::remove_file(old)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_agent_adds_one_sentence() {
        let said = "\n## Done\nThe form works. It also";
        assert_eq!(first_sentence(said).as_deref(), Some("Done"));
        let said = "The form works. It asks.";
        assert_eq!(first_sentence(said).as_deref(), Some("The form works."));
        assert_eq!(first_sentence("\n \n"), None);
    }

    #[test]
    fn a_proof_is_read_after_a_restart_and_knows_what_changed_since() {
        let place = tempfile::tempdir().unwrap();
        let (home, folder) = (place.path().join("home"), place.path().join("work"));
        fs::create_dir_all(&folder).unwrap();
        let session = SessionId::new();
        assert_eq!(latest_proof(&home, session, &folder, &[]), None);
        let mut proof = Proof::begins(session, "Add coupons", Utc::now());
        proof.changes = vec![ProvenChange {
            path: "a.rs".to_owned(),
            added: 1,
            removed: 0,
        }];
        fs::write(folder.join("a.rs"), "one").unwrap();
        proof.ended_at = Utc::now() + chrono::TimeDelta::seconds(60);
        fs::create_dir_all(&home).unwrap();
        keep(&home, &proof).unwrap();
        let read = latest_proof(&home, session, &folder, &[]).unwrap();
        assert_eq!(read, proof, "nothing was touched");

        proof.ended_at = Utc::now() - chrono::TimeDelta::seconds(60);
        keep(&home, &proof).unwrap();
        let read = latest_proof(&home, session, &folder, &[]).unwrap();
        assert!(read.changed_at > Some(proof.ended_at));
    }
}
