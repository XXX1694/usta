use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use ade_board::{LaneIs, RunIs};
use serde_json::json;

use crate::page;
use crate::phones::{Emulator, Simulator, booted_simulators, emulators_on, looks_of_the_emulator};
use crate::run::Agent;

const BEGINS_WITHIN: Duration = Duration::from_secs(300);
const GOES_OFF_WITHIN: Duration = Duration::from_secs(60);
type Looks = (Vec<String>, Vec<String>);

const GLANCE: Duration = Duration::from_millis(100);

fn long_one(project: &Path, port: u16) {
    let folder = project.join(".ade/scenarios");
    std::fs::create_dir_all(&folder).unwrap();
    let text = format!(
        "version = 1\nname = \"long\"\n\n[apps]\nios = \"http://127.0.0.1:{port}/\"\n\
         android = \"http://10.0.2.2:{port}/\"\n\n[[steps]]\nwait = 120\n"
    );
    std::fs::write(folder.join("long.toml"), text).unwrap();
}

fn in_the_middle(agent: &Agent, devices: &[String]) -> String {
    let changed = json!([{ "theme": "dark", "text_size": "huge", "orientation": "landscape" }]);
    let order = json!({ "name": "long", "devices": devices, "variants": changed });
    let started = agent.told("scenario_run", order);
    let run = started.split_whitespace().nth(2).unwrap().to_owned();
    let begun = Instant::now();
    loop {
        let state = agent.toolbox.board().state().borrow().clone();
        let lanes = &state.run(&run).unwrap().lanes;
        let plays = |state: &LaneIs| matches!(state, LaneIs::Playing { .. });
        if lanes.iter().all(|lane| plays(&lane.state)) {
            println!("--- all play after {:.1} s", begun.elapsed().as_secs_f32());
            return run;
        }
        assert!(begun.elapsed() < BEGINS_WITHIN, "{lanes:#?}");
        assert!(!lanes.iter().any(|lane| lane.state.is_over()), "{lanes:#?}");
        thread::sleep(GLANCE);
    }
}

fn the_person_keeps_their_devices(udid: &str, avd: &str, home: &Path, port: u16) -> Looks {
    let project = home.join("quit");
    long_one(&project, port);
    let agent = Agent::at(home, &project);
    let simulator = Simulator::booted(udid);
    let emulator = Emulator::booted_for_nothing_to_stay(avd);
    let looks = || (simulator.looks(), emulator.looks());
    let before = looks();
    let run = in_the_middle(&agent, &[simulator.id(), emulator.id()]);
    let changed = looks();
    assert!(
        changed.0 != before.0 && changed.1 != before.1,
        "{changed:?}"
    );

    let asked = Instant::now();
    assert!(agent.toolbox.end_runs(), "the run did not end in time");
    println!(
        "--- the run ended in {:.1} s",
        asked.elapsed().as_secs_f32()
    );
    let state = agent.toolbox.board().state().borrow().clone();
    let run = state.run(&run).unwrap();
    assert_eq!(run.is, RunIs::Stopped);
    for lane in &run.lanes {
        assert_eq!(lane.left_changed, Vec::<String>::new(), "{}", lane.name);
    }
    agent.toolbox.close_all();
    assert_eq!(looks(), before);
    assert!(
        booted_simulators().contains(udid),
        "their simulator went off"
    );
    println!("--- both have their looks back and stay on: {before:?}");
    before
}

fn what_the_run_booted_goes_off(udid: &str, avd: &str, home: &Path) {
    let agent = Agent::at(home, &home.join("quit"));
    let devices = [format!("ios:{udid}"), format!("android:{avd}")];
    in_the_middle(&agent, &devices);
    assert!(booted_simulators().contains(udid) && emulators_on());

    let asked = Instant::now();
    let toolbox = agent.toolbox.clone();
    let closing = thread::spawn(move || toolbox.close_all());
    let (mut simulator, mut emulator) = (None, None);
    while simulator.is_none() || emulator.is_none() {
        let now = asked.elapsed();
        if simulator.is_none() && !booted_simulators().contains(udid) {
            simulator = Some(now);
        }
        if emulator.is_none() && !emulators_on() {
            emulator = Some(now);
        }
        assert!(now < GOES_OFF_WITHIN, "{simulator:?} {emulator:?}");
        thread::sleep(GLANCE);
    }
    closing.join().unwrap();
    println!("--- off after: the simulator {simulator:?}, the emulator {emulator:?}");
}

fn until_all_is_off() {
    let begun = Instant::now();
    while booted_simulators().contains("(Booted)") || emulators_on() {
        assert!(begun.elapsed() < GOES_OFF_WITHIN, "a device stays on");
        thread::sleep(GLANCE);
    }
}

fn the_next_usta_pays_what_is_owed(udid: &str, avd: &str, home: &Path, before: &Looks) {
    let owed = home.join("reports/owed.json");
    assert!(owed.exists(), "nothing was written down");
    let agent = Agent::at(home, &home.join("quit"));
    agent.told("device_start", json!({ "device": format!("ios:{udid}") }));
    agent.told(
        "device_start",
        json!({ "device": format!("android:{avd}") }),
    );
    let simulator = Simulator(udid.to_owned());
    assert_eq!((simulator.looks(), looks_of_the_emulator()), *before);
    assert!(!owed.exists(), "a debt is left");
    println!("--- the next start paid everything");
    agent.toolbox.close_all();
}

pub fn in_the_middle_of_a_run(udid: &str, avd: &str, home: &Path) {
    let port = page::serve();
    let before = the_person_keeps_their_devices(udid, avd, home, port);
    until_all_is_off();
    what_the_run_booted_goes_off(udid, avd, home);
    the_next_usta_pays_what_is_owed(udid, avd, home, &before);
    until_all_is_off();
}
