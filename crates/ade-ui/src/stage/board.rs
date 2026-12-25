use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use ade_board::{
    Archived, Kept, LaneIs, LaneState, Order, RunIs, RunState, StepIs, StepState, Variant,
};
use ade_core::{
    BusEvent, BusRecv, Scene, SessionId, Stage, TraceEvent, TraceKind, TracePayload,
    board_platform, time,
};
use ade_devices::{TextSize, Theme};
use ade_mcp::{BoardView, DemoMachine, Toolbox};
use chrono::{Local, TimeDelta};
use gpui_kit::{App, Entity};

use super::phones;
use crate::board::{BoardPage, Desk, Place};
use crate::cockpit::Cockpit;

const PASSWORD: &str = "lighthouse-26";
const SECRET: &str = "password";
const TOOL: &str = "scenario_run";
const ANOTHER_VERSION: &str = "Written by another version of Usta";
const STAMP: &str = "%Y%m%d-%H%M";
const BEGUN: &str = "%Y-%m-%d %H:%M";

pub(super) struct OnTheBoard {
    engine: BoardView,
    run: String,
    desk: Entity<Desk>,
    page: Entity<BoardPage>,
    is_a_report: bool,
}

impl OnTheBoard {
    fn run(&self) -> Option<Arc<RunState>> {
        self.engine.state().borrow().run(&self.run).cloned()
    }

    fn is_over(&self) -> bool {
        self.run().is_none_or(|run| run.is != RunIs::Going)
    }

    fn is_told(&self, cx: &App) -> bool {
        let shown = self.desk.read(cx).run(&self.run);
        shown.map(|run| run.is) == self.run().map(|run| run.is)
    }

    fn has_its_evidence(&self, cx: &App) -> bool {
        let mut films = self.page.read(cx).films();
        films.all(|film| film.read(cx).has_its_still())
    }

    pub(super) fn is_ready(&self, cx: &App) -> bool {
        if !self.is_told(cx) {
            return false;
        }
        let screens = || self.page.read(cx).screens();
        if self.is_over() {
            return self.page.read(cx).films().next().is_some() && self.has_its_evidence(cx);
        }
        !self.is_a_report
            && screens().next().is_some()
            && screens().all(|screen| screen.read(cx).is_filled())
    }

    pub(super) fn is_settled(&self, cx: &App) -> bool {
        if !self.is_told(cx) {
            return false;
        }
        if self.is_over() || self.is_a_report {
            return self.has_its_evidence(cx);
        }
        let works = |lane: &&LaneState| {
            let state = &lane.state;
            matches!(
                state,
                LaneIs::Preparing | LaneIs::Playing { .. } | LaneIs::Tidying
            )
        };
        let working = self
            .run()
            .map_or(0, |run| run.lanes.iter().filter(works).count());
        let page = self.page.read(cx);
        let held = page
            .screens()
            .filter(|screen| screen.read(cx).live().hold().is_held())
            .count();
        phones::waited_for() + held >= working
            && page.screens().all(|screen| screen.read(cx).is_settled())
    }
}

fn earlier(ago: TimeDelta, scenario: &str, lanes: &[bool]) -> Archived {
    let begun = (time::now() - ago).with_timezone(&Local);
    let id = format!("{}-demo", begun.format(STAMP));
    let kept = DemoMachine::saved().into_iter().find_map(|kept| {
        let scenario_kept = kept.scenario.ok()?;
        (scenario_kept.name == scenario).then_some(scenario_kept)
    });
    let steps: Vec<String> = kept
        .iter()
        .flat_map(|kept| &kept.steps)
        .map(ade_board::Step::words)
        .collect();
    let last = steps.len().saturating_sub(1);
    let lane = |(at, passed): (usize, &bool)| LaneState {
        name: format!("Lane {}", at + 1),
        platform: "ios".to_owned(),
        state: if *passed {
            LaneIs::Passed
        } else {
            LaneIs::Failed {
                step: Some(last),
                why: "it was not there".to_owned(),
            }
        },
        steps: (0..steps.len())
            .map(|step| StepState {
                is: if *passed || step < last {
                    StepIs::Passed
                } else {
                    StepIs::Failed
                },
                ..StepState::default()
            })
            .collect(),
        ..LaneState::default()
    };
    let all = lanes.iter().all(|passed| *passed);
    let run = RunState {
        id: id.clone(),
        scenario: scenario.to_owned(),
        begun: begun.format(BEGUN).to_string(),
        is: if all { RunIs::Passed } else { RunIs::Failed },
        lanes: lanes.iter().enumerate().map(lane).collect(),
        steps,
        ..RunState::default()
    };
    Archived {
        id,
        page: None,
        run: Ok(run),
    }
}

fn told_before() -> Vec<Archived> {
    let old = (time::now() - TimeDelta::days(19)).with_timezone(&Local);
    vec![
        earlier(
            TimeDelta::minutes(52),
            "Add an expense",
            &[false, true, false],
        ),
        earlier(TimeDelta::hours(3), "Sign in", &[true; 6]),
        earlier(TimeDelta::hours(27), "Sign in", &[true, true, false, true]),
        Archived {
            id: format!("{}-demo", old.format(STAMP)),
            page: None,
            run: Err(ANOTHER_VERSION.to_owned()),
        },
    ]
}

fn order(session: SessionId, devices: Vec<String>) -> Option<Order> {
    let scenario = DemoMachine::saved().into_iter().next()?.scenario.ok()?;
    let large = Variant {
        theme: Some(Theme::Dark),
        text_size: Some(TextSize::Large),
        ..Variant::default()
    };
    Some(Order {
        scenario,
        owner: session.to_string(),
        devices,
        variants: vec![Variant::default(), large],
        values: BTreeMap::from([(SECRET.to_owned(), PASSWORD.to_owned())]),
    })
}

fn line(session: SessionId, run: &str, words: String) -> BusEvent {
    let event = TraceEvent::new(
        session,
        Stage::Direct,
        "claude",
        TraceKind::DeviceAction,
        words.clone(),
    )
    .with_payload(TracePayload::Device {
        platform: board_platform(run),
        action: TOOL.to_owned(),
        detail: words,
        capture: None,
    });
    BusEvent::Trace(Arc::new(event.finished()))
}

pub(super) fn set(
    scene: Scene,
    session: SessionId,
    cockpit: &Entity<Cockpit>,
    page: Entity<BoardPage>,
    toolbox: &Toolbox,
    cx: &mut App,
) -> Option<OnTheBoard> {
    let engine = toolbox.board();
    let devices = engine.devices();
    let ids = devices.iter().map(|device| device.id.clone()).collect();
    let run = match engine.start(order(session, ids)?) {
        Ok(run) => run,
        Err(why) => {
            tracing::warn!(why, "the run of the demo did not start");
            return None;
        }
    };
    let state = engine.state().borrow().clone();
    let known = state.run(&run)?;
    let words = format!("{} on {} lanes", known.scenario, known.lanes.len());
    let told = line(session, &run, words);
    cockpit.update(cx, |cockpit, cx| {
        let known = cockpit.state().session(session).cloned();
        let own = known.as_ref().and_then(|session| session.project_id);
        let projects = cockpit.state().projects().iter();
        let mut shelves: Vec<(PathBuf, Vec<Kept>)> = projects
            .map(|project| {
                let is_own = Some(project.id) == own;
                let kept = is_own.then(DemoMachine::saved).unwrap_or_default();
                (project.root.clone(), kept)
            })
            .collect();
        shelves.extend(known.map(|it| (it.project_root.clone(), DemoMachine::saved())));
        cockpit.receive(vec![BusRecv::Event(told)], cx);
        cockpit.desk().clone().update(cx, |desk, cx| {
            desk.stand_in_runs(told_before(), cx);
            for (root, kept) in shelves {
                desk.stand_in(root, kept, cx);
            }
            desk.use_devices(devices, cx);
            desk.receive(state, cx);
        });
        cockpit.open_board_at(Place::Run(run.clone()), cx);
    });
    tracing::debug!(scene = scene.name(), run, "the board is set");
    Some(OnTheBoard {
        engine,
        run,
        desk: cockpit.read(cx).desk().clone(),
        page,
        is_a_report: scene == Scene::BoardReport,
    })
}
