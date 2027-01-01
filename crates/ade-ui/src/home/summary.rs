use std::path::PathBuf;
use std::sync::Arc;

use ade_core::veil::for_others;
use ade_core::{Outcome, QueueStep, QueuedTask, SessionId, TaskSession, time};
use ade_words as say;
use chrono::TimeDelta;
use gpui_kit::{App, ClipboardItem, Entity, Window};

use super::away::Away;
use super::entry::{Entry, entries};
use super::queue::Over;
use super::shown::text_of;
use crate::cockpit::{Cockpit, HomeKey};
use crate::queue;
use crate::queue::morning::{Night, When};
use crate::signal::Sign;
use crate::toasts::{self, Toast};

const COPIED_KEY: &str = "summary-copied";
const ENDS: [char; 4] = ['.', '!', '?', '…'];
const LATELY: TimeDelta = TimeDelta::hours(24);

struct Said {
    order: Outcome,
    line: String,
}

#[derive(Default)]
struct Projects(Vec<(PathBuf, String, Vec<Said>)>);

impl Projects {
    fn known(cockpit: &Cockpit) -> Self {
        let known = cockpit.state().projects().iter();
        let named = known.map(|it| (it.root.clone(), it.name.clone(), Vec::new()));
        Self(named.collect())
    }

    fn takes(&mut self, root: PathBuf, said: Said) {
        if let Some((_, _, lines)) = self.0.iter_mut().find(|(known, ..)| *known == root) {
            return lines.push(said);
        }
        let name = root.file_name().unwrap_or(root.as_os_str());
        let name = name.to_string_lossy().into_owned();
        self.0.push((root, name, vec![said]));
    }

    fn told(self) -> Vec<String> {
        let with_news = self.0.into_iter().filter(|(.., lines)| !lines.is_empty());
        let told = with_news.map(|(_, name, mut lines)| {
            lines.sort_by_key(|said| said.order);
            let lines = lines.into_iter().map(|said| said.line);
            let name = std::iter::once(for_others(&name));
            name.chain(lines).collect::<Vec<_>>().join("\n")
        });
        told.collect()
    }
}

fn is_told(task: &QueuedTask, away: &Away) -> bool {
    let is_after_a_night = away.when() == When::Overnight;
    let is_late = |at| !is_after_a_night && time::now() - at <= LATELY;
    let ended_lately = |at| away.covers(at) || is_late(at);
    let is_news = task.seen_at.is_none();
    task.step.is_over() && (is_news || task.ended_at.is_some_and(ended_lately))
}

pub(super) fn over<'a>(
    cockpit: &'a Cockpit,
    away: &Away,
) -> impl Iterator<Item = &'a Arc<QueuedTask>> {
    let tasks = cockpit.state().queue().tasks().iter();
    tasks.filter(move |task| is_told(task, away))
}

pub(super) fn when(cockpit: &Cockpit, away: &Away) -> When {
    let was_seen_before = |task: &Arc<QueuedTask>| {
        let is_covered = task.ended_at.is_some_and(|at| away.covers(at));
        task.seen_at.is_some() && !is_covered
    };
    match over(cockpit, away).any(was_seen_before) {
        true => When::Lately,
        false => away.when(),
    }
}

pub(super) fn is_in_the_queue(cockpit: &Cockpit) -> bool {
    let away = Away::told_whole(cockpit);
    over(cockpit, &away).next().is_some()
}

fn begins_alike(one: &str, other: &str) -> bool {
    let first = |text: &str| text.split([' ', '.']).next().map(str::to_lowercase);
    first(one) == first(other)
}

fn whole(said: String) -> String {
    match said.ends_with(ENDS) {
        true => said,
        false => format!("{said}."),
    }
}

fn line(
    (name, state, words): (&str, Option<&str>, &[String]),
    session: Option<SessionId>,
    cockpit: &Cockpit,
) -> String {
    let is_said = |state: &&str| !words.iter().any(|words| begins_alike(state, words));
    let state = state.filter(is_said).map(str::to_owned);
    let said: Vec<String> = state
        .into_iter()
        .chain(words.iter().cloned())
        .map(whole)
        .collect();
    let said = for_others(&said.join(" "));
    let pr = session.and_then(|id| cockpit.pr_of(id)?.id());
    let parts = [Some(said), pr.map(|pr| pr.page())];
    let parts = parts.into_iter().flatten().filter(|it| !it.is_empty());
    let parts = parts.collect::<Vec<_>>().join(" ");
    let name = for_others(name).replace('\n', " ");
    match parts.is_empty() {
        true => format!("- {name}"),
        false => format!("- {name}: {parts}"),
    }
}

fn of_a_task(task: &Arc<QueuedTask>, cockpit: &Cockpit) -> Said {
    if !task.step.is_over() {
        let (order, state) = match task.step {
            QueueStep::Asked => (Outcome::WaitsForYou, say::night::waits()),
            _ => (Outcome::Skipped, say::night::works()),
        };
        let told = (&*queue::name(task), None, &[state.to_owned()][..]);
        return Said {
            order,
            line: line(told, task.session_id, cockpit),
        };
    }
    let over = Over::of(task, cockpit);
    let state = (over.outcome == Outcome::Failed).then(say::night::failed);
    let words = [Some(&over.result), over.notice.as_ref()];
    let words = words.into_iter().flatten().map(ToString::to_string);
    let words: Vec<String> = words.collect();
    Said {
        order: over.outcome,
        line: line((&over.name, state, &words), task.session_id, cockpit),
    }
}

fn of_a_session(entry: &Entry, cockpit: &Cockpit) -> Said {
    let (order, state) = match (entry.section, entry.line.sign) {
        (HomeKey::NeedsYou, _) => (Outcome::WaitsForYou, Some(say::night::waits())),
        (_, Sign::Failed) => (Outcome::Failed, Some(say::night::failed())),
        _ => (Outcome::NotProven, None),
    };
    let words: Vec<String> = text_of(entry).into_iter().collect();
    let session: &TaskSession = &entry.session;
    Said {
        order,
        line: line(
            (session.shown_title(), state, &words),
            Some(session.id),
            cockpit,
        ),
    }
}

pub(crate) fn text(cockpit: &Entity<Cockpit>, cx: &App) -> Option<String> {
    let view = cockpit.read(cx);
    let away = Away::told_whole(view);
    let queued = view.state().queue();
    let is_begun = |task: &&Arc<QueuedTask>| task.step.holds_its_folder();
    let tasks = over(view, &away).chain(queued.not_over().filter(is_begun));
    let tasks: Vec<&Arc<QueuedTask>> = tasks.collect();
    let of_the_queue = |id: SessionId| tasks.iter().any(|task| task.session_id == Some(id));
    let all = entries(cockpit, &away, cx);
    let sessions = all.iter().filter(|entry| {
        let is_told = matches!(entry.section, HomeKey::NeedsYou | HomeKey::Away);
        is_told && !of_the_queue(entry.session.id)
    });
    let sessions: Vec<&Entry> = sessions.collect();
    let ended = |entry: &&Entry| entry.section == HomeKey::Away;
    let night = Night::counted(over(view, &away), queued, |it| view.changed_since_night(it));
    if night.is_none() && !sessions.iter().any(ended) {
        return None;
    }
    let head = night.map_or_else(
        || format!("{}.", say::home::while_away()),
        |night| night.told(when(view, &away)),
    );
    let mut projects = Projects::known(view);
    for task in tasks {
        let project = view.state().project(task.project_id);
        let root = project.map(|project| project.root.clone());
        projects.takes(root.unwrap_or_default(), of_a_task(task, view));
    }
    for entry in sessions {
        let project = view.state().project_of(&entry.session);
        let root = project.map_or(&entry.session.project_root, |project| &project.root);
        projects.takes(root.clone(), of_a_session(entry, view));
    }
    let blocks = std::iter::once(head).chain(projects.told());
    Some(blocks.collect::<Vec<_>>().join("\n\n"))
}

pub(crate) fn copy(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) {
    let told = match text(cockpit, cx) {
        Some(text) => {
            cx.write_to_clipboard(ClipboardItem::new_string(text));
            say::home::summary_copied()
        }
        None => say::home::no_summary(),
    };
    toasts::push(Toast::info(told).key(COPIED_KEY), window, cx);
}
