use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use ade_core::{
    AgentStatus, BusEvent, BusRecv, BusSubscription, CheckpointNews, EventBus, Proof, ProvenChange,
    SessionId, TaskSession, TraceEvent, TraceKind, TracePayload,
};
use ade_git::Checkpoints;
use ade_project::safe::{private_folder, replace_as};

const FOLDER: &str = "proofs";
const KEPT: usize = 20;
const SETTLING: Duration = Duration::from_millis(400);

struct Place {
    folder: PathBuf,
    is_at_work: bool,
}

struct Task {
    proof: Proof,
    folder: PathBuf,
    point: Option<String>,
    last_words: Option<String>,
}

struct Due {
    session: SessionId,
    task: Task,
}

pub(crate) async fn collect(home: PathBuf, bus: EventBus, mut heard: BusSubscription) {
    let mut places: HashMap<SessionId, Place> = HashMap::new();
    let mut points: HashMap<SessionId, String> = HashMap::new();
    let mut tasks: HashMap<SessionId, Task> = HashMap::new();
    loop {
        match heard.recv().await {
            BusRecv::Event(BusEvent::Session(session)) => {
                let place = Place {
                    folder: session.project_root.clone(),
                    is_at_work: is_at_work(&session),
                };
                if place.is_at_work {
                    let others = tasks.iter_mut().filter(|(id, _)| **id != session.id);
                    for (_, task) in others {
                        task.proof.shared |= is_the_same(&task.folder, &place.folder);
                    }
                }
                places.insert(session.id, place);
                if has_come_to_rest(&session)
                    && let Some(task) = tasks.remove(&session.id)
                {
                    let due = Due {
                        session: session.id,
                        task,
                    };
                    tokio::spawn(write_down(home.clone(), bus.clone(), due));
                }
            }
            BusRecv::Event(BusEvent::Checkpoint(session, news)) => {
                if let CheckpointNews::Taken(point) = news.as_ref() {
                    points.insert(session, point.id.clone());
                    if let Some(task) = tasks.get_mut(&session) {
                        task.point.get_or_insert_with(|| point.id.clone());
                    }
                }
            }
            BusRecv::Event(BusEvent::Trace(event)) => {
                let session = event.session_id;
                if let Some(asked) = asked_in(&event) {
                    let mut proof = Proof::begins(session, asked, event.started_at);
                    let folder = places
                        .get(&session)
                        .map(|place| place.folder.clone())
                        .unwrap_or_default();
                    proof.shared = places.iter().any(|(id, place)| {
                        *id != session && place.is_at_work && is_the_same(&folder, &place.folder)
                    });
                    let task = Task {
                        proof,
                        folder,
                        point: points.remove(&session),
                        last_words: None,
                    };
                    tasks.insert(session, task);
                } else if let Some(task) = tasks.get_mut(&session) {
                    task.hear(&event);
                }
            }
            BusRecv::Event(BusEvent::SessionDeleted(session)) => {
                tasks.remove(&session);
                points.remove(&session);
                places.remove(&session);
                let gone = home.join(FOLDER).join(session.to_string());
                let _ = tokio::task::spawn_blocking(move || fs::remove_dir_all(gone)).await;
            }
            BusRecv::Closed => return,
            _ => {}
        }
    }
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

fn is_the_same(folder: &Path, other: &Path) -> bool {
    !folder.as_os_str().is_empty() && folder == other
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
        if let Some(changes) = changes_in(&task.folder, session, task.point.as_deref()) {
            proof.changes = changes;
        }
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
}
