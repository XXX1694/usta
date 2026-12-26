use chrono::{DateTime, TimeDelta, Utc};

use super::GO_ON;
use crate::enclosed;
use crate::ids::EventId;
use crate::made::GitCommand;
use crate::proof::Ended;
use crate::session::GateStatus;
use crate::timeline::file_name;
use crate::trace::{TraceEvent, TraceKind, TracePayload};
use crate::wish::{self, Act};

const LONGEST: usize = 240;
const WRITTEN_WITHIN: TimeDelta = TimeDelta::milliseconds(1);

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Happened {
    Asked(String),
    Edited {
        file: String,
        added: u32,
        removed: u32,
    },
    Checked {
        check: String,
        command: String,
        passed: bool,
        ended: Option<Ended>,
    },
    Committed(Option<String>),
    WentBack {
        to: DateTime<Utc>,
        before: DateTime<Utc>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Happening {
    pub(crate) id: EventId,
    pub(crate) at: DateTime<Utc>,
    pub(crate) until: DateTime<Utc>,
    pub(crate) what: Happened,
}

fn in_a_line(text: &str) -> String {
    let told = enclosed::told(text);
    let line = told.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() <= LONGEST {
        return line;
    }
    let kept: String = line.chars().take(LONGEST).collect();
    format!("{}…", kept.trim_end())
}

fn figures(told: &str) -> Option<(u32, u32)> {
    let (added, removed) = told.strip_suffix(')')?.split_once(' ')?;
    let added = added.strip_prefix('+')?.parse().ok()?;
    let removed = removed.strip_prefix(['−', '-'])?.parse().ok()?;
    Some((added, removed))
}

pub(crate) fn edited(summary: &str) -> Happened {
    let told = summary.rsplit_once(" (");
    let counted = told.and_then(|(before, counts)| Some((before, figures(counts)?)));
    let (named, (added, removed)) = counted.unwrap_or((summary, (0, 0)));
    let file = named.split_once(' ').map_or(named, |(_, file)| file);
    Happened::Edited {
        file: file_name(file).to_owned(),
        added,
        removed,
    }
}

fn committed(event: &TraceEvent, exit_code: Option<i32>) -> Option<Happened> {
    let command = GitCommand::of(event)?;
    if let Some(subject) = command.subject_told() {
        return Some(Happened::Committed(Some(subject.to_owned())));
    }
    let makes = wish::of(&command.command).acts().contains(&Act::Commit);
    (makes && exit_code == Some(0)).then_some(Happened::Committed(None))
}

impl Happening {
    pub(crate) fn of(event: &TraceEvent) -> Option<Self> {
        let until = event.finished_at.unwrap_or(event.started_at);
        let what = match &event.payload {
            TracePayload::Text { text } => {
                let is_asked = event.kind == TraceKind::Prompt && event.parent_id.is_none();
                let is_new = is_asked && text.trim() != GO_ON;
                is_new.then(|| Happened::Asked(in_a_line(text)))?
            }
            TracePayload::FileEdit {
                path,
                added,
                removed,
                ..
            } => Happened::Edited {
                file: file_name(path).to_owned(),
                added: *added,
                removed: *removed,
            },
            TracePayload::Gate {
                check,
                command,
                status,
                ended,
                ..
            } if event.finished_at.is_some() => {
                let is_told = matches!(status, GateStatus::Passed | GateStatus::Failed);
                (is_told || ended.is_some()).then(|| Happened::Checked {
                    check: check.clone(),
                    command: command.clone(),
                    passed: *status == GateStatus::Passed,
                    ended: ended.clone(),
                })?
            }
            TracePayload::Command { exit_code, .. } => committed(event, *exit_code)?,
            TracePayload::WentBack { to, before } => Happened::WentBack {
                to: *to,
                before: before.taken_at,
            },
            _ => return None,
        };
        Some(Self {
            id: event.id,
            at: event.started_at,
            until,
            what,
        })
    }
}

fn has_lost_its_lines(told: &Happened, known: &Happened) -> bool {
    let lines = |of: &Happened| match of {
        Happened::Edited { added, removed, .. } => Some(added.saturating_add(*removed)),
        _ => None,
    };
    lines(told) == Some(0) && lines(known) > Some(0)
}

pub(super) fn keep(known: &mut Vec<Happening>, happening: Happening) -> bool {
    let near = known.partition_point(|it| it.at < happening.at - WRITTEN_WITHIN);
    let near = known[near..].iter_mut();
    let mut near = near.take_while(|it| it.at <= happening.at + WRITTEN_WITHIN);
    if let Some(same) = near.find(|it| it.id == happening.id) {
        let is_news = *same != happening && !has_lost_its_lines(&happening.what, &same.what);
        if !is_news {
            return false;
        }
        *same = happening;
        return true;
    }
    let place = known.partition_point(|it| (it.at, it.id) < (happening.at, happening.id));
    known.insert(place, happening);
    true
}

pub(super) fn split_at(known: &mut Vec<Happening>, at: DateTime<Utc>) -> Vec<Happening> {
    known.split_off(known.partition_point(|it| it.at < at))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_edit_is_read_from_its_line() {
        let told = |file: &str, added, removed| Happened::Edited {
            file: file.to_owned(),
            added,
            removed,
        };
        assert_eq!(edited("Edit cart.rs (+38 −0)"), told("cart.rs", 38, 0));
        let spaced = edited("Create my notes (old).md (+2 −1)");
        assert_eq!(spaced, told("my notes (old).md", 2, 1));
        assert_eq!(edited("Edit cart.rs"), told("cart.rs", 0, 0));
        assert_eq!(edited("cart.rs"), told("cart.rs", 0, 0));
    }
    #[test]
    fn a_poorer_word_of_an_edit_does_not_take_its_lines() {
        let at = Utc::now();
        let edit = |id: EventId, added| Happening {
            id,
            at,
            until: at,
            what: Happened::Edited {
                file: "cart.rs".to_owned(),
                added,
                removed: 0,
            },
        };
        let id = EventId::new();
        let mut known = Vec::new();
        assert!(keep(&mut known, edit(id, 0)) && keep(&mut known, edit(id, 4)));
        assert!(!keep(&mut known, edit(id, 0)));
        assert_eq!(known, [edit(id, 4)]);
        assert!(keep(&mut known, edit(id, 6)));
        assert_eq!(known, [edit(id, 6)]);
    }
}
