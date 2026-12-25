use super::{Why, half_done};
use crate::cockpit::GitWork;
use crate::format::counted;

const TITLE: &str = "Quit Usta?";
const QUIT: &str = "Quit Usta";

#[derive(Clone, Copy, Debug, Default)]
pub struct Work<'a> {
    pub working: usize,
    pub left_running: usize,
    pub running: usize,
    pub queued: usize,
    pub unsaved: usize,
    pub is_kept: bool,
    pub runs: &'a [&'a str],
    pub git: &'a [GitWork],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parting {
    pub title: String,
    pub note: String,
    pub answer: &'static str,
}

impl Work<'_> {
    fn agents(&self) -> usize {
        self.working + self.left_running
    }
}

impl Why {
    pub(super) fn when(self) -> &'static str {
        match self {
            Why::Asked => "when Usta quits",
            Why::LogOut => "when you log out",
            Why::Restart => "when the Mac restarts",
            Why::ShutDown => "when the Mac shuts down",
        }
    }

    pub(super) fn answer(self) -> &'static str {
        match self {
            Why::Asked => QUIT,
            Why::LogOut => "Stop and log out",
            Why::Restart => "Stop and restart",
            Why::ShutDown => "Stop and shut down",
        }
    }
}

pub fn parting(why: Why, work: &Work<'_>) -> Option<Parting> {
    if !work.git.is_empty() {
        return Some(half_done::parting(why, work));
    }
    let warning = warning(work)?;
    let (title, note) = match why {
        Why::Asked => (TITLE.to_owned(), warning),
        Why::LogOut | Why::Restart | Why::ShutDown => (headline(why, work), what_stays(why, work)),
    };
    Some(Parting {
        title,
        note,
        answer: why.answer(),
    })
}

fn headline(why: Why, work: &Work<'_>) -> String {
    let when = why.when();
    let stops = |count: usize, noun: &str| {
        let verb = if count == 1 { "stops" } else { "stop" };
        format!("{} {verb} {when}", counted(count, noun))
    };
    match work {
        _ if work.agents() > 0 => stops(work.agents(), "session"),
        Work { running, .. } if *running > 0 => stops(*running, "terminal"),
        Work { runs, .. } if !runs.is_empty() => stops(runs.len(), "scenario"),
        Work { unsaved, .. } if *unsaved > 0 => waiting(*unsaved),
        Work { queued: 1, .. } => format!("A queued message is lost {when}"),
        Work { queued, .. } => format!("{queued} queued messages are lost {when}"),
    }
}

fn what_stays(why: Why, work: &Work<'_>) -> String {
    let said = [
        saved(work),
        others(work),
        played(work.runs),
        missing(why, work),
        waits(work),
    ];
    said.into_iter().flatten().collect::<Vec<_>>().join(" ")
}

fn saved(work: &Work<'_>) -> Option<String> {
    let whose = match work.agents() {
        0 => return None,
        1 => "Its conversation",
        _ => "Their conversations",
    };
    Some(match work.is_kept && work.unsaved == 0 {
        true => format!("{whose} and changes are saved. Open Usta again to go on."),
        false => format!("{whose} cannot be saved now, the changes stay."),
    })
}

fn others(work: &Work<'_>) -> Option<String> {
    match (work.agents(), work.running.saturating_sub(work.agents())) {
        (_, 0) => None,
        (0, 1) => Some("What runs in it ends.".to_owned()),
        (0, _) => Some("What runs in them ends.".to_owned()),
        (_, 1) => Some("One more terminal stops too.".to_owned()),
        (_, many) => Some(format!("{many} more terminals stop too.")),
    }
}

fn stops_nothing(work: &Work<'_>) -> bool {
    work.agents() == 0 && work.running == 0 && work.runs.is_empty()
}

fn missing(why: Why, work: &Work<'_>) -> Option<String> {
    let when = why.when();
    match (stops_nothing(work), work.unsaved) {
        (_, 0) => None,
        (true, 1) => Some(format!(
            "It may be lost {when}. Cancel leaves the disk time."
        )),
        (true, _) => Some(format!(
            "They may be lost {when}. Cancel leaves the disk time."
        )),
        (false, unsaved) => Some(not_saved(unsaved)),
    }
}

fn waiting(unsaved: usize) -> String {
    match unsaved {
        1 => "One line of your chats is not saved yet".to_owned(),
        many => format!("{many} lines of your chats are not saved yet"),
    }
}

fn not_saved(unsaved: usize) -> String {
    format!("{} and may be lost.", waiting(unsaved))
}

fn waits(work: &Work<'_>) -> Option<String> {
    match (stops_nothing(work) && work.unsaved == 0, work.queued) {
        (true, 1) => Some("Cancel keeps it here.".to_owned()),
        (true, _) => Some("Cancel keeps them here.".to_owned()),
        (false, queued) => lost(queued),
    }
}

fn lost(queued: usize) -> Option<String> {
    match queued {
        0 => None,
        1 => Some("One queued message will be lost.".to_owned()),
        many => Some(format!("{many} queued messages will be lost.")),
    }
}

fn played(runs: &[&str]) -> Option<String> {
    let (what, them) = match runs {
        [] => return None,
        [only] => (format!("The scenario \u{201c}{only}\u{201d} is"), "it"),
        many => (format!("{} scenarios are", many.len()), "them"),
    };
    Some(format!(
        "{what} still running. Usta stops {them} and gives the devices their settings back first."
    ))
}

fn at_work(work: &Work<'_>) -> Option<String> {
    match work.working {
        0 => None,
        1 => Some("One session is still working.".to_owned()),
        many => Some(format!("{many} sessions are still working.")),
    }
}

fn left(work: &Work<'_>) -> Option<String> {
    match work.left_running {
        0 => None,
        1 => Some("One session left a command running.".to_owned()),
        many => Some(format!("{many} sessions left commands running.")),
    }
}

pub fn warning(work: &Work<'_>) -> Option<String> {
    let stopped = match work.running {
        0 => None,
        1 => Some("One terminal is still running and will be stopped.".to_owned()),
        many => Some(format!(
            "{many} terminals are still running and will be stopped."
        )),
    };
    let unsaved = (work.unsaved > 0).then(|| not_saved(work.unsaved));
    let agents = stopped.is_some().then(|| [at_work(work), left(work)]);
    let said: Vec<String> = agents
        .into_iter()
        .flatten()
        .chain([stopped, played(work.runs), unsaved, lost(work.queued)])
        .flatten()
        .collect();
    (!said.is_empty()).then(|| said.join(" "))
}

#[cfg(test)]
mod tests;
