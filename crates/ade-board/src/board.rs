use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use chrono::Local;
use tokio::sync::watch;

use crate::crew::{self, Group, Job};
use crate::lane::{Done, Patience};
use crate::limit::Limit;
use crate::report;
use crate::room::Room;
use crate::scenario::{Platform, Scenario};
use crate::seat::{Seats, Stop};
use crate::shelf::file_name;
use crate::state::{BoardState, LaneIs, LaneState, RunIs, RunState, StepState};
use crate::variant::{Place, Variant, lane_name};
use crate::words::conclude;
use crate::{differences, words};

const MOST_LANES: usize = 24;
const KEPT_RUNS: usize = 20;
const GLANCE: Duration = Duration::from_millis(20);
const THREAD: &str = "usta-lane";

pub struct Order {
    pub scenario: Scenario,
    pub owner: String,
    pub devices: Vec<String>,
    pub variants: Vec<Variant>,
    pub values: BTreeMap<String, String>,
}

pub(crate) struct Going {
    pub id: String,
    pub owner: String,
    pub scenario: Scenario,
    pub values: BTreeMap<String, String>,
    pub folder: PathBuf,
    pub stop: Stop,
    pub stops: Vec<Stop>,
    pub done: Mutex<Vec<Vec<Option<Done>>>>,
    pub begun: Instant,
    groups_left: Mutex<usize>,
}

pub(crate) struct Shared {
    pub seats: Arc<dyn Seats>,
    pub room: Arc<Room>,
    pub patience: Patience,
    limit: Limit,
    reports: PathBuf,
    state: watch::Sender<Arc<BoardState>>,
    stops: Mutex<HashMap<String, Arc<Going>>>,
    swept: AtomicBool,
    pages: AtomicUsize,
}

#[derive(Clone)]
pub struct Board {
    shared: Arc<Shared>,
}

fn locked<T>(shared: &Mutex<T>) -> MutexGuard<'_, T> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Board {
    pub fn new(seats: Arc<dyn Seats>, reports: &Path) -> Self {
        Self::with(seats, reports, Limit::of_this_mac(), Patience::default())
    }

    pub fn with(seats: Arc<dyn Seats>, reports: &Path, limit: Limit, patience: Patience) -> Self {
        let state = BoardState {
            limit,
            runs: Vec::new(),
        };
        Self {
            shared: Arc::new(Shared {
                seats,
                room: Room::of(limit),
                patience,
                limit,
                reports: reports.to_path_buf(),
                state: watch::channel(Arc::new(state)).0,
                stops: Mutex::default(),
                swept: AtomicBool::new(false),
                pages: AtomicUsize::new(0),
            }),
        }
    }

    pub fn state(&self) -> watch::Receiver<Arc<BoardState>> {
        self.shared.state.subscribe()
    }

    pub fn limit(&self) -> Limit {
        self.shared.limit
    }

    pub fn stop(&self, run: &str) -> bool {
        let known = locked(&self.shared.stops).get(run).cloned();
        let stopped = known.map(|going| going.stop.now()).is_some();
        self.shared.room.wake();
        stopped
    }

    pub fn stop_lane(&self, run: &str, lane: usize) -> bool {
        let known = locked(&self.shared.stops).get(run).cloned();
        let Some(stop) = known.as_ref().and_then(|going| going.stops.get(lane)) else {
            return false;
        };
        stop.now();
        self.shared.lane(run, lane, |lane| {
            if matches!(lane.state, LaneIs::New | LaneIs::Waiting { .. }) {
                lane.state = LaneIs::Stopped;
            }
        });
        self.shared.room.wake();
        true
    }

    pub fn reports(&self) -> &Path {
        &self.shared.reports
    }

    pub fn end(&self, owner: Option<&str>, patience: Duration) -> bool {
        let gives_up = Instant::now() + patience;
        loop {
            let state = self.state().borrow().clone();
            let of_owner = |run: &&Arc<RunState>| owner.is_none_or(|owner| run.owner == owner);
            let mut going = state.runs.iter().filter(of_owner);
            let mut is_over = true;
            for run in going.by_ref().filter(|run| run.is == RunIs::Going) {
                is_over = false;
                self.stop(&run.id);
            }
            if is_over || Instant::now() >= gives_up {
                return is_over;
            }
            thread::sleep(GLANCE);
        }
    }

    pub fn result(&self, run: Option<&str>, owner: &str) -> Result<String, String> {
        let state = self.state().borrow().clone();
        let found = match run {
            Some(id) => state.run(id),
            None => state.runs.iter().rev().find(|run| run.owner == owner),
        };
        found
            .map(|run| words::result(run))
            .ok_or_else(|| "There is no such run. Start one with scenario_run.".to_owned())
    }

    pub fn start(&self, order: Order) -> Result<String, String> {
        let Order {
            scenario,
            owner,
            devices,
            mut variants,
            values,
        } = order;
        if variants.is_empty() {
            variants.push(Variant::default());
        }
        asked_for_values(&scenario, &values)?;
        let places = self.places(&scenario, &owner, &devices)?;
        let groups = grouped(&places, &variants, &self.shared.pages);
        let lanes: usize = groups.iter().map(|group| group.jobs.len()).sum();
        if lanes > MOST_LANES {
            return Err(format!(
                "That is {lanes} lanes, a run takes {MOST_LANES} at most. Leave out devices or \
                 variants."
            ));
        }
        if !self.shared.swept.swap(true, Ordering::SeqCst) {
            report::sweep(&self.shared.reports, SystemTime::now());
        }
        let id = new_id(&scenario.name);
        let stop = Stop::default();
        let going = Arc::new(Going {
            folder: self.shared.reports.join(&id),
            stops: (0..lanes).map(|_| stop.of_a_part()).collect(),
            stop,
            done: Mutex::new(vec![vec![None; scenario.steps.len()]; lanes]),
            begun: Instant::now(),
            groups_left: Mutex::new(groups.len()),
            id: id.clone(),
            owner: owner.clone(),
            values,
            scenario,
        });
        locked(&self.shared.stops).insert(id.clone(), Arc::clone(&going));
        self.shared.announce(&going, owner, &groups);
        for group in groups {
            let ticket = self.shared.room.queue(&group.place);
            let (shared, its) = (Arc::clone(&self.shared), Arc::clone(&going));
            let working = thread::Builder::new()
                .name(THREAD.to_owned())
                .spawn(move || crew::work(&shared, &its, &group, ticket));
            if let Err(error) = working {
                tracing::error!(%error, "a lane has no thread");
                going.stop.now();
                self.shared.room.forget(ticket);
                self.shared.group_is_over(&going);
            }
        }
        Ok(id)
    }

    fn places(
        &self,
        scenario: &Scenario,
        owner: &str,
        devices: &[String],
    ) -> Result<Vec<Place>, String> {
        if devices.is_empty() {
            return Err("Name at least one device, see list_devices.".to_owned());
        }
        let mut places: Vec<Place> = Vec::new();
        for device in devices {
            let place = self.shared.seats.place(owner, device.trim())?;
            if !scenario.apps.contains_key(&place.platform) {
                let kind = place.platform.word();
                return Err(format!(
                    "The scenario names no app for {kind}: add {kind} = \"...\" under [apps]."
                ));
            }
            if !places.contains(&place) {
                places.push(place);
            }
        }
        Ok(places)
    }
}

fn asked_for_values(scenario: &Scenario, values: &BTreeMap<String, String>) -> Result<(), String> {
    let missing: Vec<String> = scenario
        .placeholders()
        .into_iter()
        .filter(|name| !values.contains_key(*name))
        .map(|name| match scenario.secrets.get(name) {
            Some(words) if !words.is_empty() => format!("{name} ({words})"),
            _ => name.to_owned(),
        })
        .collect();
    if missing.is_empty() {
        return Ok(());
    }
    Err(format!(
        "This scenario needs a value for {}. It is never written down. Ask the person if you do \
         not have it, then pass it in values.",
        missing.join(", ")
    ))
}

fn grouped(places: &[Place], variants: &[Variant], pages: &AtomicUsize) -> Vec<Group> {
    let mut lanes = 0;
    let mut job = |variant: &Variant| {
        lanes += 1;
        Job {
            lane: lanes - 1,
            variant: variant.clone(),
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

fn new_id(name: &str) -> String {
    let unique = uuid::Uuid::now_v7().simple().to_string();
    let tail = &unique[unique.len() - 6..];
    let short: String = file_name(name).chars().take(32).collect();
    format!("{}-{short}-{tail}", Local::now().format("%Y%m%d-%H%M"))
}

impl Shared {
    fn announce(&self, going: &Going, owner: String, groups: &[Group]) {
        let steps = &going.scenario.steps;
        let lanes = groups
            .iter()
            .flat_map(|group| group.jobs.iter().map(|job| (&group.place, &job.variant)))
            .map(|(place, variant)| LaneState {
                name: lane_name(place, variant),
                device: place.device.clone(),
                platform: place.platform.word().to_owned(),
                variant: variant.words(),
                steps: vec![StepState::default(); steps.len()],
                ..LaneState::default()
            })
            .collect();
        let run = RunState {
            id: going.id.clone(),
            owner,
            scenario: going.scenario.name.clone(),
            begun: Local::now().format("%Y-%m-%d %H:%M").to_string(),
            steps: steps.iter().map(crate::scenario::Step::words).collect(),
            lanes,
            ..RunState::default()
        };
        self.state.send_modify(|state| {
            let state = Arc::make_mut(state);
            state.runs.push(Arc::new(run));
            while state.runs.len() > KEPT_RUNS {
                let over = state.runs.iter().position(|run| run.is != RunIs::Going);
                let Some(over) = over else { break };
                state.runs.remove(over);
            }
        });
    }

    fn change(&self, run: &str, change: impl FnOnce(&mut RunState)) {
        self.state.send_if_modified(|state| {
            let state = Arc::make_mut(state);
            let found = state.runs.iter_mut().find(|known| known.id == run);
            found.map(|run| change(Arc::make_mut(run))).is_some()
        });
    }

    pub(crate) fn lane(&self, run: &str, lane: usize, change: impl FnOnce(&mut LaneState)) {
        self.change(run, |run| {
            if let Some(lane) = run.lanes.get_mut(lane) {
                change(lane);
            }
        });
    }

    pub(crate) fn compare(&self, going: &Going, step: usize) {
        let done = locked(&going.done);
        self.change(&going.id, |run| {
            let waits_for = run
                .lanes
                .iter()
                .zip(done.iter())
                .any(|(lane, done)| !lane.state.is_over() && done[step].is_none());
            if waits_for {
                return;
            }
            let lanes: Vec<differences::Lane> = run
                .lanes
                .iter()
                .zip(done.iter())
                .enumerate()
                .map(|(at, (lane, done))| differences::Lane {
                    at,
                    name: &lane.name,
                    platform: &lane.platform,
                    done: done[step].as_ref(),
                })
                .collect();
            let found = differences::between(step, &lanes);
            run.differences.retain(|known| known.step != step);
            run.differences.extend(found);
            run.differences
                .sort_by_key(|known| (known.step, known.lane));
        });
    }

    pub(crate) fn group_is_over(&self, going: &Going) {
        {
            let mut left = locked(&going.groups_left);
            *left -= 1;
            if *left > 0 {
                return;
            }
        }
        for step in 0..going.scenario.steps.len() {
            self.compare(going, step);
        }
        let mut finished = None;
        self.change(&going.id, |run| {
            run.took = Some(going.begun.elapsed());
            for lane in &mut run.lanes {
                if !lane.state.is_over() {
                    lane.state = LaneIs::Stopped;
                }
            }
            let is = report::result_is(run, going.stop.is_wanted());
            let mut told = run.clone();
            told.is = is;
            told.conclusion = conclude(&told);
            finished = Some(told);
        });
        let Some(mut run) = finished else { return };
        match report::write(&going.folder, &run) {
            Ok(page) => run.report = Some(page),
            Err(error) => tracing::warn!(error, "the report of a run was not written"),
        }
        locked(&self.stops).remove(&going.id);
        self.change(&going.id, |known| *known = run);
    }
}
