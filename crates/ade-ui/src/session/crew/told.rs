use std::path::Path;

use ade_core::{Standing, Subagent, TimelineItem};

use super::super::said::first_words;
use crate::format::{counted, without_the_machine};

const AT_WORK: &str = "at work";
const DONE: &str = "Done";
const STOPPED: &str = "Stopped";
const NO_REPORT: &str = "Ended without a report";
const NO_REASON: &str = "Stopped without saying why";

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Head {
    pub(super) many: String,
    pub(super) quiet: String,
    pub(super) failed: Option<String>,
}

pub(super) fn word(standing: Standing) -> &'static str {
    match standing {
        Standing::Starts => "Starting",
        Standing::Works => "Working",
        Standing::AsksYou => "Needs you",
        Standing::Waits => "Waits for other agents",
        Standing::Done => DONE,
        Standing::Failed => "Failed",
        Standing::Stopped => STOPPED,
        Standing::Left => NO_REPORT,
    }
}

pub(super) fn head(standings: &[Standing]) -> Head {
    let count = |wanted: &[Standing]| {
        let all = standings.iter();
        all.filter(|standing| wanted.contains(standing)).count()
    };
    let asks = count(&[Standing::AsksYou]);
    let done = count(&[Standing::Done]);
    let failed = count(&[Standing::Failed]);
    let gone = count(&[Standing::Stopped, Standing::Left]);
    let runs = standings.iter().any(|standing| standing.is_open());
    let mut parts = Vec::new();
    if asks > 0 {
        let verb = if asks == 1 { "needs" } else { "need" };
        parts.push(format!("{asks} {verb} you"));
    }
    match (runs, done == standings.len()) {
        (false, true) => parts.push(DONE.to_lowercase()),
        _ if done > 0 => parts.push(format!("{done} done")),
        _ => {}
    }
    if gone > 0 {
        parts.push(format!("{gone} stopped"));
    }
    if parts.is_empty() && failed == 0 {
        parts.push(AT_WORK.to_owned());
    }
    Head {
        many: counted(standings.len(), "agent"),
        quiet: parts.join(", "),
        failed: (failed > 0).then(|| format!("{failed} failed")),
    }
}

fn why(member: &Subagent) -> Option<String> {
    member.items().iter().rev().find_map(|item| match item {
        TimelineItem::Error(event) => Some(event.summary.clone()),
        _ => None,
    })
}

pub(super) fn beside(member: &Subagent, standing: Standing, root: &Path) -> String {
    let report = || {
        let told = member.report().map(|(_, text)| first_words(text));
        told.map(|told| without_the_machine(&told, root))
    };
    match standing {
        Standing::Done => report().unwrap_or_else(|| DONE.to_owned()),
        Standing::Failed => report()
            .or_else(|| why(member))
            .unwrap_or_else(|| NO_REASON.to_owned()),
        Standing::Stopped => STOPPED.to_owned(),
        Standing::Left => NO_REPORT.to_owned(),
        _ => member.task().unwrap_or(member.kind()).to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(standings: &[Standing]) -> (String, Option<String>) {
        let head = head(standings);
        (head.quiet, head.failed)
    }

    #[test]
    fn the_head_counts_what_came_back_and_says_what_waits() {
        use Standing::*;
        assert_eq!(told(&[Works, Works]).0, "at work");
        assert_eq!(told(&[Works, Done, Waits]).0, "1 done");
        assert_eq!(told(&[AsksYou, Done]).0, "1 needs you, 1 done");
        assert_eq!(told(&[AsksYou, AsksYou]).0, "2 need you");
        assert_eq!(told(&[Done, Done]).0, "done");
        assert_eq!(told(&[Done, Stopped]).0, "1 done, 1 stopped");
        let both = told(&[Done, Failed]);
        assert_eq!(both, ("1 done".to_owned(), Some("1 failed".to_owned())));
        assert_eq!(told(&[Works, Failed]).0, "");
    }
}
