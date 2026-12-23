use std::path::Path;

use ade_board::RunIs;
use serde_json::{Value, json};

use crate::page;
use crate::phones::{Emulator, Simulator};
use crate::run::{Agent, follow};

fn scenario(project: &Path, name: &str, apps: &str, steps: &str) {
    let folder = project.join(".ade/scenarios");
    std::fs::create_dir_all(&folder).unwrap();
    let text = format!("version = 1\nname = \"{name}\"\n\n[apps]\n{apps}\n{steps}");
    std::fs::write(folder.join(format!("{name}.toml")), text).unwrap();
}

fn passes(agent: &Agent, name: &str, devices: &[String], variants: &Value) {
    let order = json!({ "name": name, "devices": devices, "variants": variants });
    let started = agent.told("scenario_run", order);
    let run = started.split_whitespace().nth(2).unwrap().to_owned();
    let over = follow(agent, &run);
    println!(
        "--- {}",
        agent.told("scenario_result", json!({ "run": run }))
    );
    assert_eq!(over.is, RunIs::Passed);
    for lane in &over.lanes {
        assert_eq!(lane.left_changed, Vec::<String>::new());
    }
}

pub fn turned_and_translated(udid: &str, avd: &str, home: &Path) {
    let project = home.join("settings");
    let agent = Agent::at(home, &project);
    let port = page::serve();
    let page =
        format!("ios = \"http://127.0.0.1:{port}/\"\nandroid = \"http://10.0.2.2:{port}/\"\n");
    let steps = "[[steps]]\ntap = \"Add a ticket\"\n\n[[steps]]\ncheck = \"It is counted\"\n\
                 there = \"1 ticket for\"\n";
    scenario(&project, "turned", &page, steps);
    let apps = "ios = \"com.apple.Preferences\"\nandroid = \"com.android.settings\"\n";
    let check = |ios: &str, android: &str| {
        format!(
            "[[steps]]\ncheck = \"The words are right\"\nthere = \"{ios}\"\n\
             android = {{ name = \"{android}\" }}\n"
        )
    };
    scenario(
        &project,
        "russian",
        apps,
        &check("Основные", "Подключенные устройства"),
    );
    scenario(
        &project,
        "english",
        apps,
        &check("General", "Connected devices"),
    );

    let simulator = Simulator::booted(udid);
    let emulator = Emulator::booted_for_nothing_to_stay(avd);
    let phones = [simulator.id(), emulator.id()];
    passes(&agent, "english", &phones, &json!([]));
    passes(&agent, "russian", &phones, &json!([{ "language": "ru" }]));
    passes(&agent, "english", &phones, &json!([]));
    passes(
        &agent,
        "turned",
        &phones,
        &json!([{ "orientation": "landscape" }, {}]),
    );
    agent.toolbox.close_all();
}
