use super::{Why, half_done};
use crate::cockpit::GitWork;
use ade_words as say;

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
    pub files: &'a [String],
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
            Why::Asked => say::quit::when_usta_quits(),
            Why::LogOut => say::quit::when_you_log_out(),
            Why::Restart => say::quit::when_the_mac_restarts(),
            Why::ShutDown => say::quit::when_the_mac_shuts_down(),
        }
    }

    pub(super) fn answer(self) -> &'static str {
        match self {
            Why::Asked => say::quit::quit_usta_too(),
            Why::LogOut => say::quit::stop_and_log_out(),
            Why::Restart => say::quit::stop_and_restart(),
            Why::ShutDown => say::quit::stop_and_shut_down(),
        }
    }
}

pub fn parting(why: Why, work: &Work<'_>) -> Option<Parting> {
    if !work.git.is_empty() {
        return Some(half_done::parting(why, work));
    }
    let warning = warning(work)?;
    let (title, note) = match why {
        Why::Asked => (say::quit::quit_usta().to_owned(), warning),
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
    match work {
        _ if work.agents() > 0 => say::quit::sessions_stop(work.agents(), when),
        Work { running, .. } if *running > 0 => say::quit::terminals_stop(*running, when),
        Work { runs, .. } if !runs.is_empty() => say::quit::scenarios_stop(runs.len(), when),
        Work { files: [name], .. } => say::quit::changes_are_lost(name, when),
        Work { files, .. } if !files.is_empty() => {
            say::quit::changes_in_files_are_lost(files.len(), when)
        }
        Work { unsaved, .. } if *unsaved > 0 => say::quit::chat_lines_wait(*unsaved),
        Work { queued, .. } => say::quit::queue_is_lost(*queued, when),
    }
}

fn what_stays(why: Why, work: &Work<'_>) -> String {
    let said = [
        saved(work),
        others(work),
        played(work.runs),
        typed(work),
        missing(why, work),
        waits(work),
    ];
    said.into_iter().flatten().collect::<Vec<_>>().join(" ")
}

fn saved(work: &Work<'_>) -> Option<String> {
    let is_saved = work.is_kept && work.unsaved == 0;
    let said = match (work.agents(), is_saved) {
        (0, _) => return None,
        (1, true) => say::quit::talk_is_saved(),
        (_, true) => say::quit::talks_are_saved(),
        (1, false) => say::quit::talk_cannot_be_saved(),
        (_, false) => say::quit::talks_cannot_be_saved(),
    };
    Some(said.to_owned())
}

fn others(work: &Work<'_>) -> Option<String> {
    match (work.agents(), work.running.saturating_sub(work.agents())) {
        (_, 0) => None,
        (0, 1) => Some(say::quit::what_runs_in_it().to_owned()),
        (0, _) => Some(say::quit::what_runs_in_them().to_owned()),
        (_, more) => Some(say::quit::more_terminals_stop(more)),
    }
}

fn stops_nothing(work: &Work<'_>) -> bool {
    work.agents() == 0 && work.running == 0 && work.runs.is_empty()
}

fn typed(work: &Work<'_>) -> Option<String> {
    match stops_nothing(work) && !work.files.is_empty() {
        true => Some(say::quit::cancel_lets_you_save().to_owned()),
        false => changes_go(work.files),
    }
}

fn changes_go(files: &[String]) -> Option<String> {
    match files {
        [] => None,
        [name] => Some(say::quit::changes_will_be_lost(name)),
        many => Some(say::quit::changes_in_files_will_be_lost(many.len())),
    }
}

fn missing(why: Why, work: &Work<'_>) -> Option<String> {
    match (stops_nothing(work) && work.files.is_empty(), work.unsaved) {
        (_, 0) => None,
        (true, lines) => Some(say::quit::lines_are_lost(lines, why.when())),
        (false, lines) => Some(say::quit::chat_lines_may_be_lost(lines)),
    }
}

fn waits(work: &Work<'_>) -> Option<String> {
    let is_all = stops_nothing(work) && work.unsaved == 0 && work.files.is_empty();
    match (is_all, work.queued) {
        (true, 1) => Some(say::quit::cancel_keeps_it_here().to_owned()),
        (true, _) => Some(say::quit::cancel_keeps_them_here().to_owned()),
        (false, queued) => lost(queued),
    }
}

fn lost(queued: usize) -> Option<String> {
    (queued > 0).then(|| say::quit::queued_will_be_lost(queued))
}

fn played(runs: &[&str]) -> Option<String> {
    match runs {
        [] => None,
        [only] => Some(say::quit::the_scenario_runs(only)),
        many => Some(say::quit::scenarios_run(many.len())),
    }
}

fn at_work(work: &Work<'_>) -> Option<String> {
    (work.working > 0).then(|| say::quit::sessions_still_work(work.working))
}

fn left(work: &Work<'_>) -> Option<String> {
    (work.left_running > 0).then(|| say::quit::sessions_left_commands(work.left_running))
}

pub fn warning(work: &Work<'_>) -> Option<String> {
    let stopped = (work.running > 0).then(|| say::quit::terminals_still_run(work.running));
    let unsaved = (work.unsaved > 0).then(|| say::quit::chat_lines_may_be_lost(work.unsaved));
    let agents = stopped.is_some().then(|| [at_work(work), left(work)]);
    let said: Vec<String> = agents
        .into_iter()
        .flatten()
        .chain([
            stopped,
            played(work.runs),
            changes_go(work.files),
            unsaved,
            lost(work.queued),
        ])
        .flatten()
        .collect();
    (!said.is_empty()).then(|| said.join(" "))
}

#[cfg(test)]
mod tests;
