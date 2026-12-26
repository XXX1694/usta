use std::fs;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::PoisonError;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Instant;

use crate::board::{Going, Shared};
use crate::film::film;
use crate::lane::{Player, Script};
use crate::looks::screens::{DID_NOT_PASS, SECRET, ends_a_screen, told};
use crate::outcome::Outcome;
use crate::report::keep_still;
use crate::ring::{Ring, Snap};
use crate::room::BUSY;
use crate::scenario::Platform;
use crate::seat::Seat;
use crate::state::{LaneIs, StepIs};
use crate::variant::{Place, Variant};

const UNSEEN: &str = "No picture and no film are kept: a value that is never written down may be \
                      on them.";
const BROKEN: &str = "the runner itself broke, this is a fault of Usta";

pub(crate) struct Job {
    pub lane: usize,
    pub variant: Variant,
    pub has_shown: AtomicBool,
}

pub(crate) struct Group {
    pub place: Place,
    pub jobs: Vec<Job>,
}

pub(crate) fn work(shared: &Shared, going: &Going, group: &Group, ticket: u64) {
    let whole = AssertUnwindSafe(|| run_group(shared, going, group, ticket));
    if catch_unwind(whole).is_err() {
        for job in &group.jobs {
            shared.lane(&going.id, job.lane, |lane| {
                if !lane.state.is_over() {
                    lane.state = LaneIs::Failed {
                        step: None,
                        why: BROKEN.to_owned(),
                    };
                }
            });
        }
    }
    shared.group_is_over(going);
}

fn run_group(shared: &Shared, going: &Going, group: &Group, ticket: u64) {
    let each = |state: LaneIs| {
        for job in &group.jobs {
            shared.lane(&going.id, job.lane, |lane| {
                if !lane.state.is_over() {
                    lane.state = state.clone();
                }
            });
        }
    };
    let is_stopped = |job: &Job| going.stops[job.lane].is_wanted();
    let all_stopped = || group.jobs.iter().all(is_stopped);
    let waits = |why: String| each(LaneIs::Waiting { why });
    let Some(_pass) = shared.room.enter(ticket, &group.place, all_stopped, waits) else {
        each(LaneIs::Stopped);
        return;
    };
    let why = BUSY.to_owned();
    each(LaneIs::Waiting { why });
    let mut left = group.jobs.iter().filter(|job| !is_stopped(job));
    let first = left.next().map(|job| job.lane).unwrap_or_default();
    shared.lane(&going.id, first, |lane| lane.state = LaneIs::Preparing);
    let mut seat = match shared.seats.take(&going.owner, &group.place, &all_stopped) {
        Ok(seat) => seat,
        Err(_) if all_stopped() => {
            each(LaneIs::Stopped);
            return;
        }
        Err(why) => {
            each(LaneIs::Failed {
                step: None,
                why: format!("the device could not be used: {why}"),
            });
            return;
        }
    };
    let screen = seat.screen();
    let mut has_shown = false;
    for job in &group.jobs {
        if is_stopped(job) {
            shared.lane(&going.id, job.lane, |lane| lane.state = LaneIs::Stopped);
            continue;
        }
        shared.lane(&going.id, job.lane, |lane| {
            lane.state = LaneIs::Preparing;
            lane.screen = Some(screen.clone());
        });
        has_shown = run_lane(shared, going, group, job, seat.as_mut(), has_shown);
        shared.lane(&going.id, job.lane, |lane| lane.screen = None);
    }
    if let Err(why) = seat.leave() {
        let last = group.jobs.last().map(|job| job.lane).unwrap_or_default();
        shared.lane(&going.id, last, |lane| {
            lane.left_changed
                .push(format!("{} could not be let go: {why}.", group.place.name));
        });
    }
}

fn run_lane(
    shared: &Shared,
    going: &Going,
    group: &Group,
    job: &Job,
    seat: &mut dyn Seat,
    has_shown: bool,
) -> bool {
    job.has_shown.store(has_shown, Ordering::SeqCst);
    let ring = seat.live().map(|live| Ring::around(&live));
    let script = Script {
        scenario: &going.scenario,
        platform: group.place.platform,
        variant: &job.variant,
        values: &going.values,
        patience: shared.patience,
        clock: &shared.clock,
    };
    let stop = &going.stops[job.lane];
    let mut evidence = None;
    let (state, left_changed, shows) = {
        let mut player = Player::new(script, seat, stop);
        let state = match player.prepare() {
            Ok(()) => play(shared, going, job, &mut player),
            Err(_) if stop.is_wanted() => LaneIs::Stopped,
            Err(why) => LaneIs::Failed { step: None, why },
        };
        let shows = has_shown || player.shows_a_value();
        if matches!(state, LaneIs::Failed { .. }) && !shows {
            let snaps = ring.as_ref().map(until_now).unwrap_or_default();
            evidence = Some((player.still(), snaps));
        }
        shared.lane(&going.id, job.lane, |lane| {
            lane.curtain.fall();
            lane.state = LaneIs::Tidying;
        });
        (state, player.put_back(), shows)
    };
    let base = going.folder.join(format!("lane-{}", job.lane + 1));
    let mut still = None;
    let mut filmed = None;
    if let Some((shot, snaps)) = evidence
        && fs::create_dir_all(&going.folder).is_ok()
    {
        let file = base.with_extension("png");
        match shot.and_then(|frame| keep_still(&file, &frame)) {
            Ok(()) => still = Some(file),
            Err(why) => tracing::warn!(why, "a failed step has no still"),
        }
        let file = base.with_extension("mp4");
        match film(&snaps, &file) {
            Ok(()) => filmed = Some(file),
            Err(error) => tracing::warn!(%error, "a failed step has no film"),
        }
    }
    shared.lane(&going.id, job.lane, |lane| {
        lane.left_changed.extend(left_changed);
        lane.still = still;
        lane.film = filmed;
        lane.unseen = (shows && matches!(state, LaneIs::Failed { .. })).then(|| UNSEEN.to_owned());
        lane.state = state;
        for step in &mut lane.steps {
            if matches!(step.is, StepIs::Ahead | StepIs::Now) {
                step.is = StepIs::NotReached;
            }
        }
    });
    for step in 0..going.scenario.steps.len() {
        shared.compare(going, step);
    }
    shows
}

fn until_now(ring: &Ring) -> Vec<Snap> {
    let mut snaps = ring.last();
    let last = snaps.last().cloned();
    snaps.extend(last.map(|snap| Snap {
        at: Instant::now(),
        ..snap
    }));
    snaps
}

fn keep_the_look(
    shared: &Shared,
    going: &Going,
    job: &Job,
    number: usize,
    player: &mut Player<'_>,
) {
    let has_none = |why: &str| {
        shared.lane(&going.id, job.lane, |lane| {
            lane.steps[number].no_look = Some(why.to_owned());
        });
    };
    if job.has_shown.load(Ordering::SeqCst) || player.shows_a_value() {
        return has_none(SECRET);
    }
    let name = format!("lane-{}-step-{}.png", job.lane + 1, number + 1);
    match player.looks(&going.folder.join(name)) {
        Ok(look) => shared.lane(&going.id, job.lane, |lane| {
            lane.steps[number].no_look = None;
            lane.steps[number].look = Some(look);
        }),
        Err(why) => {
            tracing::info!(why, "a step has no picture to compare");
            has_none(told(&why));
        }
    }
}

fn play(shared: &Shared, going: &Going, job: &Job, player: &mut Player<'_>) -> LaneIs {
    for (number, step) in going.scenario.steps.iter().enumerate() {
        shared.lane(&going.id, job.lane, |lane| {
            lane.state = LaneIs::Playing { step: number };
            lane.steps[number].is = StepIs::Now;
        });
        player.comes_next(going.scenario.steps.get(number + 1));
        let done = player.play(step);
        let (is, why) = match &done.outcome {
            Outcome::Passed => (StepIs::Passed, None),
            Outcome::NotChecked => (StepIs::NotChecked, None),
            Outcome::Failed(why) => (StepIs::Failed, Some(why.clone())),
            Outcome::Stopped => (StepIs::NotReached, None),
        };
        shared.lane(&going.id, job.lane, |lane| {
            let step = &mut lane.steps[number];
            step.is = is;
            step.took = (is != StepIs::NotReached).then_some(done.took);
            step.why.clone_from(&why);
            step.seen.clone_from(&done.seen);
            if is == StepIs::Failed && step.no_look.is_some() {
                step.no_look = Some(DID_NOT_PASS.to_owned());
            }
        });
        let outcome = done.outcome.clone();
        going.done.lock().unwrap_or_else(PoisonError::into_inner)[job.lane][number] = Some(done);
        shared.compare(going, number);
        if shared.keeps_looks()
            && outcome == Outcome::Passed
            && ends_a_screen(&going.scenario.steps, number)
        {
            keep_the_look(shared, going, job, number, player);
        }
        match outcome {
            Outcome::Stopped => return LaneIs::Stopped,
            Outcome::Failed(why) => {
                return LaneIs::Failed {
                    step: Some(number),
                    why,
                };
            }
            Outcome::Passed | Outcome::NotChecked => {}
        }
    }
    LaneIs::Passed
}

pub(crate) fn grouped(places: &[Place], variants: &[Variant], pages: &AtomicUsize) -> Vec<Group> {
    let mut lanes = 0;
    let mut job = |variant: &Variant| {
        lanes += 1;
        Job {
            lane: lanes - 1,
            variant: variant.clone(),
            has_shown: AtomicBool::new(false),
        }
    };
    let mut groups = Vec::new();
    for place in places {
        if place.platform == Platform::Web {
            for variant in variants {
                let page = pages.fetch_add(1, Ordering::Relaxed) + 1;
                let device = format!("{}#{page}", place.device);
                groups.push(Group {
                    place: Place {
                        device,
                        ..place.clone()
                    },
                    jobs: vec![job(variant)],
                });
            }
        } else {
            groups.push(Group {
                place: place.clone(),
                jobs: variants.iter().map(&mut job).collect(),
            });
        }
    }
    groups
}
