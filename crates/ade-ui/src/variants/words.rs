use ade_core::{
    AgentStatus, Expected, Forecast, GroupHeld, NoPicture, PlanWindow, QueueStep, TaskSession,
    Touched, Variant, VariantCheck, VariantChecks, VariantGroup, WhatIsJudged, WhyStays,
};
use ade_words::{self as say, figures};
use chrono::{DateTime, Datelike as _, Local, TimeDelta, Utc};

use crate::cockpit::{Cockpit, none_worked};
use crate::format::disk;
use crate::queue::morning::written;
use crate::signal::{Around, Line, Sign, line};
use crate::trouble::comes_at;

pub fn day(at: DateTime<Utc>) -> String {
    let at = at.with_timezone(&Local);
    figures::day_in_full(at.month0() as usize, at.day())
}

pub fn lasted(time: TimeDelta) -> String {
    figures::left(time.num_seconds().max(0).unsigned_abs())
}

pub fn dollars(dollars: f64) -> String {
    say::queue::about_dollars(written(dollars))
}

fn all(group: &VariantGroup) -> usize {
    group.variants.len()
}

pub fn is_at_work(variant: &Variant, cockpit: &Cockpit) -> bool {
    !variant.course.step.is_over() || cockpit.goes_on_again(variant)
}

fn held_back(held: &GroupHeld) -> String {
    match held {
        GroupHeld::NoCopies { needed, free } => say::variants::too_few_copies(needed, free),
        GroupHeld::NoSpace { needed, free } => {
            say::variants::too_little_space(disk(*needed), disk(*free))
        }
        GroupHeld::Copy(_) => say::variants::no_copy().to_owned(),
    }
}

fn of_the_whole(group: &VariantGroup, finished: usize) -> String {
    if let Some(held) = &group.held {
        return held_back(held);
    }
    if let Some(judging) = group.judging {
        return match judging.what {
            WhatIsJudged::Checks => say::variants::checks_one(judging.no, all(group)),
            WhatIsJudged::Picture => say::variants::snaps_one(judging.no, all(group)),
        };
    }
    if !group.has_copies {
        return say::variants::prepares().to_owned();
    }
    let is_over = finished == all(group);
    if is_over && none_worked(group) {
        return say::variants::none_worked(all(group));
    }
    if !is_over {
        return match finished {
            0 => say::variants::at_work(all(group)),
            done => say::variants::some_finished(all(group), done),
        };
    }
    let checked = |checks: &VariantChecks| matches!(checks, VariantChecks::Ran(_));
    let mut variants = group.variants.iter();
    if !variants.any(|variant| checked(&variant.proof.checks)) {
        return say::variants::all_not_checked(all(group));
    }
    let variants = group.variants.iter();
    let passed = variants.filter(|it| it.proof.checks.passed()).count();
    say::variants::all_passed(all(group), passed)
}

fn plain(sign: Sign, text: String) -> Line {
    Line {
        sign,
        text: Some(text),
        lasts: None,
        shorter: None,
        proof: None,
        steps: None,
    }
}

fn of_the_plan(group: &VariantGroup, cockpit: &Cockpit, now: DateTime<Utc>) -> String {
    let ways = cockpit.state().ways();
    let tasks = group.variants.iter().filter_map(|it| ways.task(it.task));
    let goes_on = tasks.filter_map(|task| task.continue_at).min();
    match goes_on {
        Some(at) => say::variants::waits_for_the_plan(comes_at(at, now)),
        None => say::variants::waits_for_the_plan_somehow().to_owned(),
    }
}

pub fn told_in_a_list(
    session: &TaskSession,
    cockpit: &Cockpit,
    now: DateTime<Utc>,
) -> Option<Line> {
    let ways = cockpit.state().ways();
    let group = ways.open_one(session.id)?;
    let face = ways.face_of(group.id)?;
    let lead = group.of_session(face.id)?;
    let known = cockpit.state().session(lead.session);
    let own = known.map(|known| line(known, &Around::of(known, cockpit), now));
    let variants = group.variants.iter();
    let finished = variants.filter(|it| !is_at_work(it, cockpit)).count();
    let whole = || of_the_whole(group, finished);
    if face.agent_status == AgentStatus::NeedsYou {
        let what = own.as_ref().and_then(Line::said).unwrap_or_default();
        let told = say::variants::of_one(lead.no, what);
        return Some(plain(Sign::NeedsYou, told));
    }
    if none_worked(group) && group.is_judged {
        return Some(plain(Sign::Failed, whole()));
    }
    if finished == all(group) {
        let sign = match group.is_judged {
            true => Sign::Ready,
            false => Sign::Starts,
        };
        return Some(plain(sign, whole()));
    }
    Some(match lead.course.step {
        QueueStep::Limited => plain(Sign::Paused, of_the_plan(group, cockpit, now)),
        QueueStep::Working | QueueStep::Done => {
            let sign = own.map(|own| own.sign).filter(|sign| sign.works());
            plain(sign.unwrap_or(Sign::Silent), whole())
        }
        _ => plain(Sign::Starts, whole()),
    })
}

pub fn models(variant: &Variant) -> String {
    [variant.model.label(), variant.effort.label()].join(" · ")
}

pub fn state(variant: &Variant, cockpit: &Cockpit, now: DateTime<Utc>) -> String {
    let session = cockpit.state().session(variant.session);
    let own = |session| line(session, &Around::of(session, cockpit), now).said();
    if cockpit.goes_on_again(variant) {
        return session.and_then(|session| own(session)).unwrap_or_default();
    }
    match variant.course.step {
        QueueStep::Waiting => say::variants::waits_in_line().to_owned(),
        QueueStep::Done => say::variants::finished().to_owned(),
        QueueStep::Failed | QueueStep::Stopped | QueueStep::Skipped => {
            let task = cockpit.state().ways().task(variant.task);
            task.map(|task| crate::queue::reason(task, cockpit.state()))
                .unwrap_or_default()
        }
        _ => session.and_then(|session| own(session)).unwrap_or_default(),
    }
}

pub fn no_picture(why: &NoPicture) -> String {
    match why {
        NoPicture::ServerDidNotStart(last) if last.trim().is_empty() => {
            say::variants::server_was_silent().to_owned()
        }
        NoPicture::ServerDidNotStart(last) => say::variants::server_did_not_start(last),
        NoPicture::AsksToSignIn => say::variants::asks_to_sign_in().to_owned(),
        NoPicture::NoDevCommand => say::variants::no_dev_command().to_owned(),
        NoPicture::ScreensDidNotChange => say::variants::screens_did_not_change().to_owned(),
        NoPicture::SnapInPreview => say::variants::snap_in_preview().to_owned(),
        NoPicture::NoBrowser => say::variants::no_browser().to_owned(),
        NoPicture::PageDidNotOpen(_) => say::variants::page_did_not_open().to_owned(),
        NoPicture::BaseNotKnown => say::broke::base_not_known().to_owned(),
        NoPicture::FolderGone => say::variants::folder_is_gone().to_owned(),
    }
}

pub fn checks(checks: &VariantChecks) -> (Option<bool>, String) {
    let quiet = |text: &str| (None, text.to_owned());
    match checks {
        VariantChecks::NotYet => quiet(say::variants::after_all()),
        VariantChecks::NoneChosen | VariantChecks::NoneApproved => {
            quiet(say::variants::not_checked())
        }
        VariantChecks::BaseNotKnown => quiet(say::broke::base_not_known()),
        VariantChecks::FolderGone => quiet(say::variants::folder_is_gone()),
        VariantChecks::Ran(all) if all.is_empty() => quiet(say::variants::not_checked()),
        VariantChecks::Ran(all) => match checks.fell() {
            Some(fell) => (Some(false), say::variants::check_failed(&fell.name)),
            None => {
                let names = |check: &VariantCheck| check.name.clone();
                let names: Vec<String> = all.iter().map(names).collect();
                (Some(true), say::variants::checks_passed(names.join(", ")))
            }
        },
    }
}

pub fn touched(touched: &Touched) -> Vec<String> {
    let tests = (touched.tests > 0).then(|| say::variants::changed_tests(touched.tests));
    let rules = (touched.rules > 0).then(|| say::variants::changed_rules().to_owned());
    let pipelines = touched.pipelines;
    let pipelines = (pipelines > 0).then(|| say::variants::changed_pipelines(pipelines));
    let likenesses = touched.likenesses;
    let likenesses = (likenesses > 0).then(|| say::variants::changed_likenesses(likenesses));
    let all = [tests, rules, pipelines, likenesses];
    all.into_iter().flatten().collect()
}

pub fn why_it_stays(no: u8, why: &WhyStays) -> String {
    match why {
        WhyStays::Changed => say::variants::changed_after(no),
        WhyStays::NotSaved(file) => say::variants::cannot_be_kept(file),
        WhyStays::OwnFiles(files) => say::variants::has_own_files(files.join(", ")),
        WhyStays::LooseCommits => say::variants::loose_commits().to_owned(),
        WhyStays::Failed(_) => say::variants::could_not_be_kept().to_owned(),
    }
}

pub fn came_to(group: &VariantGroup) -> Option<String> {
    let expected = group.expects.as_ref()?.expected();
    let Expected::Percent {
        window: PlanWindow::FiveHour,
        low,
        high,
        ..
    } = expected
    else {
        return None;
    };
    Some(say::variants::expected_and_came(
        figures::between(low, high),
        group.came_to?,
    ))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Told {
    pub text: String,
    pub is_near: bool,
}

pub fn forecast(forecast: &Forecast) -> Told {
    let used_now = |used: Option<u8>| used.map(say::variants::used_now);
    let mut is_near = false;
    let first = match forecast.expected() {
        Expected::Percent {
            low,
            high,
            may_reach: Some(kept),
            ..
        } => {
            is_near = true;
            vec![Some(match kept {
                0 => say::variants::may_use_up(figures::between(low, high)),
                kept => say::variants::may_reach(figures::between(low, high), kept),
            })]
        }
        Expected::Percent {
            window,
            low,
            high,
            used,
            ..
        } => {
            let used = used.unwrap_or_default();
            vec![Some(match window {
                PlanWindow::Weekly => {
                    say::variants::takes_the_week(figures::between(low, high), used)
                }
                _ => say::variants::takes_five_hours(figures::between(low, high), used),
            })]
        }
        Expected::Dollars { low, high } => vec![Some(say::variants::takes_dollars(
            figures::between(low, high),
        ))],
        Expected::FewTasks {
            model,
            finished,
            used,
        } => {
            let needed = ade_core::forecast::ENOUGH;
            let few = say::variants::few_tasks(finished, model.label(), needed);
            vec![Some(few), used_now(used)]
        }
        Expected::FewSteps { used } => {
            vec![Some(say::variants::few_steps().to_owned()), used_now(used)]
        }
    };
    let without = forecast
        .not_known
        .first()
        .filter(|_| forecast.dollars.is_some());
    let without = without.map(|it| say::variants::without_one(it.no, it.model.label()));
    let is_told = forecast.dollars.is_some() && forecast.is_from_everywhere;
    let everywhere = is_told.then(|| say::variants::from_all_projects().to_owned());
    let parts = first.into_iter().chain([without, everywhere]).flatten();
    Told {
        text: parts.collect::<Vec<_>>().join(" "),
        is_near,
    }
}

#[cfg(test)]
mod tests;
