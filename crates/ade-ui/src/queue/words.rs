use ade_core::{
    AfterRule, QueueReason, QueueStep, QueueTaskId, QueuedTask, TaskAfter, TaskPlace, Trouble,
    time, title_of,
};
use ade_words::{self as say, Told};
use chrono::{DateTime, Utc};

use super::copies::{self, Room};
use crate::cockpit::{CockpitState, Queued};
use crate::trouble::{comes_at, reset_time, told};

const LONGEST_NAME: usize = 40;
const TESTS: &str = "tests";

pub fn name(task: &QueuedTask) -> String {
    title_of(&task.text).unwrap_or_else(|| task.text.trim().to_owned())
}

fn name_of(id: QueueTaskId, queued: &Queued) -> Option<String> {
    let whole = name(queued.task(id)?);
    let short: String = whole.chars().take(LONGEST_NAME).collect();
    Some(match short.len() < whole.len() {
        true => format!("{}…", short.trim_end()),
        false => whole,
    })
}

fn checks_failed(told: &str) -> String {
    let names = match Told::recalled(told) {
        Some(Told::ChecksFailed { names } | Told::ChecksFailedAgain { names, .. }) => names,
        _ => told.to_owned(),
    };
    match names.as_str() {
        TESTS => say::queue::tests_failed().to_owned(),
        many if many.contains(',') => say::queue::some_checks_failed(many),
        one => say::queue::checks_failed(one),
    }
}

pub fn reason(task: &QueuedTask, state: &CockpitState) -> String {
    reason_at(task, state, Room::OfARow, time::now())
}

pub fn whole_reason(task: &QueuedTask, state: &CockpitState) -> String {
    reason_at(task, state, Room::OfATooltip, time::now())
}

fn reason_at(task: &QueuedTask, state: &CockpitState, room: Room, now: DateTime<Utc>) -> String {
    let queued = state.queue();
    let Some(why) = &task.reason else {
        return of_the_step(task, queued).to_owned();
    };
    match why {
        QueueReason::Places => places(task, queued).to_owned(),
        QueueReason::AfterTask(id) => after(task, *id, queued),
        QueueReason::AfterTime(at) => say::queue::at_time(comes_at(*at, now)),
        QueueReason::Late => match task.after {
            TaskAfter::Time(at) => say::queue::late(comes_at(at, now)),
            TaskAfter::Now | TaskAfter::Task(..) => say::queue::late_somehow().to_owned(),
        },
        QueueReason::FiveHour | QueueReason::Weekly | QueueReason::Unnamed => {
            match goes_on(task, now) {
                Some(at) => say::queue::after_the_limit_at(at),
                None => say::queue::after_the_limit().to_owned(),
            }
        }
        QueueReason::Model(model) => match task.continue_at {
            Some(at) => say::queue::model_limit_at(model, reset_time(at, now)),
            None => say::queue::model_limit(model),
        },
        QueueReason::Reserve if task.step == QueueStep::Limited => match goes_on(task, now) {
            Some(at) => say::queue::stopped_at_reserve_until(at),
            None => say::queue::stopped_at_reserve().to_owned(),
        },
        QueueReason::FolderBusy if is_in_a_copy_of_another(task, queued) => {
            say::queue::after_your_chat().to_owned()
        }
        QueueReason::NoSpace if task.step == QueueStep::Waiting => {
            copies::awaited(task, state, room)
        }
        QueueReason::BeforeNotGood => {
            let before = task.waits_for().and_then(|id| name_of(id, queued));
            before.map_or_else(
                || say::queue::skipped().to_owned(),
                say::queue::skipped_after,
            )
        }
        QueueReason::Missed(times) | QueueReason::StillGoes(times) => {
            let at = task.call.map(|call| comes_at(call.due, now));
            let at = at.unwrap_or_default();
            match (why, *times) {
                (QueueReason::Missed(_), ..=1) => say::queue::missed(at),
                (QueueReason::Missed(_), times) => say::queue::missed_times(times as usize),
                (_, ..=1) => say::queue::still_went(at),
                (_, times) => say::queue::still_went_times(times as usize),
            }
        }
        QueueReason::Checks(told) => checks_failed(told),
        QueueReason::ChecksNotRun(name) => say::queue::checks_not_run(name),
        QueueReason::Circles(what) => say::queue::circles(what),
        QueueReason::CrashAgain(cause) if !cause.ended_the_agent() => {
            let what = told(&Trouble::new(cause.clone()), now).headline;
            say::queue::happened_twice(what)
        }
        QueueReason::Fault(cause) => told(&Trouble::new(cause.clone()), now).headline,
        other => plain(other).to_owned(),
    }
}

fn plain(why: &QueueReason) -> &'static str {
    use QueueReason as Why;
    match why {
        Why::FolderBusy => say::queue::folder_busy(),
        Why::Paused | Why::HostWasDown | Why::Battery | Why::AskedMany | Why::Reserve => {
            say::queue::see_above()
        }
        Why::Copy(_) => say::queue::no_copy(),
        Why::FolderGone => say::queue::folder_gone(),
        Why::Setup(_) => say::queue::setup_failed(),
        Why::NoSpace => say::queue::no_space(),
        Why::Hooks(_) => say::queue::no_hooks(),
        Why::Trust => say::queue::trust(),
        Why::SignIn => say::queue::sign_in(),
        Why::NotHeard => say::queue::not_heard(),
        Why::Permission => say::queue::permission(),
        Why::Question => say::queue::question(),
        Why::Plan => say::queue::plan(),
        Why::Terminal => say::queue::in_the_terminal(),
        Why::AsksInWords => say::queue::asks_in_words(),
        Why::Person => say::queue::by_person(),
        Why::CrashAgain(_) => say::queue::crash_again(),
        Why::Silent => say::queue::silent(),
        Why::LimitAgain => say::queue::limit_again(),
        Why::AfterTask(_)
        | Why::AfterTime(_)
        | Why::Places
        | Why::Late
        | Why::BeforeNotGood
        | Why::FiveHour
        | Why::Weekly
        | Why::Model(_)
        | Why::Unnamed
        | Why::Checks(_)
        | Why::ChecksNotRun(_)
        | Why::Fault(_)
        | Why::Missed(_)
        | Why::StillGoes(_)
        | Why::Circles(_) => "",
    }
}

fn of_the_step(task: &QueuedTask, queued: &Queued) -> &'static str {
    match task.step {
        QueueStep::Waiting => places(task, queued),
        QueueStep::Preparing => say::queue::preparing(),
        QueueStep::Starting => say::queue::starting(),
        QueueStep::Working | QueueStep::Asked => say::queue::working(),
        QueueStep::Limited => say::queue::after_the_limit(),
        QueueStep::Checking => say::queue::checking(),
        QueueStep::Done => say::queue::not_checked(),
        QueueStep::Failed => say::queue::not_heard(),
        QueueStep::Stopped => say::queue::by_person(),
        QueueStep::Skipped => say::queue::skipped(),
    }
}

fn places(task: &QueuedTask, queued: &Queued) -> &'static str {
    match queued.next() == Some(task.id) {
        true => say::queue::next(),
        false => say::queue::places(),
    }
}

fn is_in_a_copy_of_another(task: &QueuedTask, queued: &Queued) -> bool {
    let TaskPlace::SameCopy(owner) = task.place else {
        return false;
    };
    let owner = queued.task(owner);
    owner.is_none_or(|owner| owner.place != TaskPlace::Main)
}

fn after(task: &QueuedTask, id: QueueTaskId, queued: &Queued) -> String {
    let Some(name) = name_of(id, queued) else {
        return say::queue::after_a_gone_one().to_owned();
    };
    match task.after {
        TaskAfter::Task(_, AfterRule::Any) => say::queue::after_any(name),
        _ => say::queue::after_good(name),
    }
}

fn goes_on(task: &QueuedTask, now: DateTime<Utc>) -> Option<String> {
    task.continue_at.map(|at| comes_at(at, now))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use ade_core::{BusEvent, Cause, ProjectId, QueueDraft};
    use ade_words::{Tongue, said_in};

    use super::*;

    fn knowing<'a>(tasks: impl IntoIterator<Item = &'a QueuedTask>) -> CockpitState {
        let told = |task: &QueuedTask| BusEvent::QueueTask(Arc::new(task.clone()));
        CockpitState::after(tasks.into_iter().map(told))
    }

    fn task(text: &str, position: u32) -> QueuedTask {
        QueuedTask::new(
            QueueDraft::new(ProjectId::new(), text),
            position,
            time::now(),
        )
    }

    fn every_reason() -> Vec<QueueReason> {
        use QueueReason as Why;
        let text = || "tests".to_owned();
        vec![
            Why::AfterTask(QueueTaskId::new()),
            Why::AfterTime(time::now()),
            Why::Places,
            Why::FolderBusy,
            Why::Paused,
            Why::Late,
            Why::HostWasDown,
            Why::Battery,
            Why::AskedMany,
            Why::Reserve,
            Why::BeforeNotGood,
            Why::Copy(text()),
            Why::FolderGone,
            Why::Setup(text()),
            Why::NoSpace,
            Why::Hooks(text()),
            Why::Trust,
            Why::SignIn,
            Why::NotHeard,
            Why::Permission,
            Why::Question,
            Why::Plan,
            Why::Terminal,
            Why::FiveHour,
            Why::Weekly,
            Why::Model("Opus".to_owned()),
            Why::Unnamed,
            Why::AsksInWords,
            Why::Checks(text()),
            Why::ChecksNotRun(text()),
            Why::Fault(Cause::Crashed { code: 1 }),
            Why::Person,
            Why::CrashAgain(Cause::Crashed { code: 1 }),
            Why::CrashAgain(Cause::Offline),
            Why::Fault(Cause::Offline),
            Why::Circles(text()),
            Why::Silent,
            Why::LimitAgain,
            Why::Missed(1),
            Why::Missed(4),
            Why::StillGoes(1),
            Why::StillGoes(2),
        ]
    }

    #[test]
    fn every_reason_has_its_words_in_both_languages() {
        let queued = CockpitState::default();
        for step in QueueStep::ALL {
            let mut task = task("Trip export", 1);
            task.step = step;
            let given = every_reason().into_iter().map(Some);
            let given = given.filter(|why| why.as_ref().is_some_and(|it| it.may_be_given(step)));
            for why in given.chain([None]) {
                task.reason = why;
                let told = |tongue| said_in(tongue, || reason(&task, &queued));
                let (english, russian) = (told(Tongue::English), told(Tongue::Russian));
                assert!(!english.is_empty(), "{step:?} {:?}", task.reason);
                assert_ne!(english, russian, "{step:?} {:?}", task.reason);
                let is_of_a_copy = step == QueueStep::Preparing;
                let is_a_promise = |word: &str| {
                    let word = word.to_lowercase();
                    word.starts_with("ready") || word.starts_with("готов")
                };
                let mut words = english.split_whitespace().chain(russian.split_whitespace());
                assert!(
                    is_of_a_copy || !words.any(is_a_promise),
                    "{english} {russian}"
                );
            }
        }
    }

    #[test]
    fn a_task_names_the_one_it_waits_for() {
        let first = task("Trip export\nwith one row per expense", 0);
        let mut second = task("Cover the exporter with tests", 1);
        second.reason = Some(QueueReason::AfterTask(first.id));
        let queued = knowing([&first]);
        for (rule, english, russian) in [
            (
                AfterRule::Good,
                "after “Trip export” works out",
                "если получится «Trip export»",
            ),
            (
                AfterRule::Any,
                "after “Trip export” ends",
                "когда закончится «Trip export»",
            ),
        ] {
            second.after = TaskAfter::Task(first.id, rule);
            let told = |tongue| said_in(tongue, || reason(&second, &queued));
            assert_eq!(told(Tongue::English), english);
            assert_eq!(told(Tongue::Russian), russian);
        }
    }

    #[test]
    fn a_task_that_waits_for_the_person_does_not_name_a_task() {
        let mut first = task("Trip export", 0);
        let mut second = task("Cover the exporter with tests", 1);
        second.place = TaskPlace::SameCopy(first.id);
        second.reason = Some(QueueReason::FolderBusy);
        let told = |tongue, first: &QueuedTask| {
            let queued = knowing([first]);
            said_in(tongue, || reason(&second, &queued))
        };
        let english = "when you are done in the chat of the task before it";
        assert_eq!(told(Tongue::English, &first), english);
        let russian = "когда вы закончите в чате прошлой задачи";
        assert_eq!(told(Tongue::Russian, &first), russian);
        first.place = TaskPlace::Main;
        let folder = "when the project folder is free";
        assert_eq!(told(Tongue::English, &first), folder);
    }

    #[test]
    fn only_the_first_that_waits_for_a_place_is_the_next() {
        let mut later = task("Idempotency keys", 0);
        later.after = TaskAfter::Time(time::now() + chrono::TimeDelta::hours(3));
        let (first, second) = (task("Receipts", 1), task("Swims", 2));
        let queued = knowing([&later, &first, &second]);
        assert_eq!(reason(&first, &queued), "next, when a place is free");
        assert_eq!(reason(&second, &queued), "when a place is free");
    }

    #[test]
    fn a_task_that_found_no_copy_says_so_and_not_that_the_disk_is_full() {
        let mut failed = task("Trip export", 0);
        (failed.step, failed.reason) = (QueueStep::Failed, Some(QueueReason::NoSpace));
        let told = |tongue| said_in(tongue, || reason(&failed, &CockpitState::default()));
        assert_eq!(told(Tongue::English), "No copy of the project was free.");
        assert_eq!(told(Tongue::Russian), "Не нашлось свободной копии проекта.");
        assert_eq!(told(Tongue::Kazakh), "Жобаның бос көшірмесі табылмады.");
    }

    #[test]
    fn failed_checks_are_told_as_a_sentence() {
        for (told, english, russian) in [
            (
                "tests failed",
                "Tests failed after 3 tries.",
                "Тесты не прошли за 3 попытки.",
            ),
            (
                "lint failed again after 2 retries",
                "lint failed after 3 tries.",
                "Проверка lint не прошла за 3 попытки.",
            ),
            (
                "lint, types failed",
                "lint, types failed after 3 tries.",
                "Проверки lint, types не прошли за 3 попытки.",
            ),
        ] {
            let said = |tongue| said_in(tongue, || checks_failed(told));
            assert_eq!(said(Tongue::English), english);
            assert_eq!(said(Tongue::Russian), russian);
        }
    }
}
