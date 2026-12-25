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

    fn answer(self) -> &'static str {
        match self {
            Why::Asked => QUIT,
            Why::LogOut => "Stop and log out",
            Why::Restart => "Stop and restart",
            Why::ShutDown => "Stop and shut down",
        }
    }
}

pub fn parting(why: Why, work: &Work<'_>) -> Option<Parting> {
    let warning = warning(work);
    let (title, note) = match why {
        Why::Asked => (TITLE.to_owned(), warning?),
        Why::LogOut | Why::Restart | Why::ShutDown => {
            let others = warning.map(|_| what_stays(work));
            let git = half_done::note(work.git, others.is_none());
            let said: Vec<String> = others.into_iter().chain(git).collect();
            if said.is_empty() {
                return None;
            }
            (headline(why, work), said.join(" "))
        }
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
        _ if work.agents() > 0 => stops(work.agents(), "agent"),
        Work { running, .. } if *running > 0 => stops(*running, "terminal"),
        Work { runs, git, .. } if runs.is_empty() && !git.is_empty() => {
            half_done::headline(why, git)
        }
        Work { runs, .. } if !runs.is_empty() => stops(runs.len(), "scenario"),
        Work { queued: 1, .. } => format!("A queued message is lost {when}"),
        Work { queued, .. } => format!("{queued} queued messages are lost {when}"),
    }
}

fn what_stays(work: &Work<'_>) -> String {
    let said = [saved(work), others(work), played(work.runs), waits(work)];
    said.into_iter().flatten().collect::<Vec<_>>().join(" ")
}

fn saved(work: &Work<'_>) -> Option<String> {
    let whose = match work.agents() {
        0 => return None,
        1 => "Its conversation",
        _ => "Their conversations",
    };
    Some(match work.is_kept {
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

fn waits(work: &Work<'_>) -> Option<String> {
    let stops_nothing = work.agents() == 0 && work.running == 0 && work.runs.is_empty();
    match (stops_nothing, work.queued) {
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
        1 => Some("One agent is still working.".to_owned()),
        many => Some(format!("{many} agents are still working.")),
    }
}

fn left(work: &Work<'_>) -> Option<String> {
    match work.left_running {
        0 => None,
        1 => Some("One agent left a command running.".to_owned()),
        many => Some(format!("{many} agents left commands running.")),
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
    let agents = stopped.is_some().then(|| [at_work(work), left(work)]);
    let said: Vec<String> = agents
        .into_iter()
        .flatten()
        .chain([stopped, played(work.runs), lost(work.queued)])
        .flatten()
        .collect();
    (!said.is_empty()).then(|| said.join(" "))
}

#[cfg(test)]
mod tests;
