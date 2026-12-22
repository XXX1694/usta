use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use ade_board::{LaneIs, RunIs, RunState};
use ade_core::{EventBus, SessionId};
use ade_mcp::{Asked, ThisMac, Toolbox};
use serde_json::{Value, json};

use crate::page;
use crate::phones::{Emulator, Simulator};

const PATIENCE: Duration = Duration::from_secs(900);
const GLANCE: Duration = Duration::from_millis(100);

struct Agent {
    toolbox: Toolbox,
    session: SessionId,
}

impl Agent {
    fn told(&self, tool: &str, arguments: Value) -> String {
        let reply = self.toolbox.answer_now(&Asked {
            session: self.session,
            tool: tool.to_owned(),
            arguments,
            tool_use: None,
        });
        assert!(!reply.failed, "{tool}: {}", reply.text);
        reply.text
    }

    fn reference(&self, role: &str, name: &str) -> String {
        let outline = self.told("get_accessibility_tree", json!({}));
        let line = outline
            .lines()
            .find(|line| line.contains(&format!("{role} {name:?}")));
        let line = line.unwrap_or_else(|| panic!("no {name} in\n{outline}"));
        let from = line.rfind('[').unwrap() + 1;
        line[from..].trim_end_matches(']').to_owned()
    }

    fn records(&self, web: &str, ios: &str, android: &str) {
        self.told("device_start", json!({ "device": "web" }));
        self.told("open_app", json!({ "target": web }));
        self.told("verify_begin", json!({ "name": "Buy a ticket" }));
        let name = self.reference("textbox", "Passenger");
        self.told("device_type", json!({ "ref": name, "text": "Aigerim" }));
        let add = self.reference("button", "Add a ticket");
        self.told("device_tap", json!({ "ref": add }));
        let count = self.reference("text", "1 ticket for Aigerim");
        let there = json!({ "name": "The ticket is counted", "passed": true, "ref": count });
        self.told("verify_check", there);
        let pay = self.reference("button", "Pay");
        let enabled = json!({ "name": "One can pay", "passed": true, "ref": pay, "is": "enabled" });
        self.told("verify_check", enabled);
        self.told("device_tap", json!({ "ref": pay }));
        self.reference("text", "Paid, have a good trip");
        let words = json!({ "name": "It says Paid, have a good trip", "passed": true });
        self.told("verify_check", words);
        self.told("verify_finish", json!({}));
        let saved = self.told(
            "scenario_save",
            json!({ "about": "A ticket can be bought", "replace": true, "apps": { "ios": ios, "android": android } }),
        );
        println!("--- {saved}");
    }
}

fn line_of(state: &LaneIs) -> String {
    match state {
        LaneIs::Waiting { why } => why.clone(),
        LaneIs::Failed { why, .. } => format!("Failed: {why}"),
        other => format!("{other:?}"),
    }
}

fn follow(agent: &Agent, run: &str) -> Arc<RunState> {
    let begun = Instant::now();
    let mut state = agent.toolbox.board().state();
    let mut said: Vec<String> = Vec::new();
    loop {
        let now = state.borrow_and_update().run(run).unwrap().clone();
        said.resize(now.lanes.len(), String::new());
        for (lane, said) in now.lanes.iter().zip(&mut said) {
            let line = line_of(&lane.state);
            if *said != line {
                println!(
                    "{:7.1} s  {}: {line}",
                    begun.elapsed().as_secs_f32(),
                    lane.name
                );
                *said = line;
            }
        }
        if now.is != RunIs::Going {
            return now;
        }
        assert!(begun.elapsed() < PATIENCE, "{now:#?}");
        thread::sleep(GLANCE);
    }
}

fn with_its_own_field_on_android(file: &Path) {
    let text = std::fs::read_to_string(file).unwrap();
    let field = "into = { role = \"textbox\", name = \"Passenger\" }\n";
    let own = format!("{field}android = {{ role = \"textbox\" }}\n");
    assert!(text.contains(field), "{text}");
    std::fs::write(file, text.replacen(field, &own, 1)).unwrap();
}

pub fn real_things(udid: Option<&str>, avd: Option<&str>, home: &Path) {
    let project = home.join("project");
    std::fs::create_dir_all(&project).unwrap();
    let agent = Agent {
        toolbox: Toolbox::on(EventBus::new(4_096), home, Arc::new(ThisMac::default())),
        session: SessionId::new(),
    };
    agent.toolbox.works_in(agent.session, &project);
    let port = page::serve();
    agent.records(
        &format!("http://127.0.0.1:{port}/"),
        &format!("http://127.0.0.1:{port}/"),
        &format!("http://10.0.2.2:{port}/?planted-bug"),
    );
    let file = project.join(".ade/scenarios/buy-a-ticket.toml");
    with_its_own_field_on_android(&file);
    println!(
        "--- {}\n{}",
        file.display(),
        std::fs::read_to_string(&file).unwrap()
    );

    let simulator = udid.map(Simulator::booted);
    let emulator = avd.map(Emulator::booted_for_nothing_to_stay);
    let looks = || {
        (
            simulator.as_ref().map(Simulator::looks),
            emulator.as_ref().map(Emulator::looks),
        )
    };
    let before = looks();
    let phones = [
        simulator.as_ref().map(Simulator::id),
        emulator.as_ref().map(Emulator::id),
    ];
    let devices: Vec<String> = [Some("web".to_owned())]
        .into_iter()
        .chain(phones)
        .flatten()
        .collect();
    let started = agent.told(
        "scenario_run",
        json!({
            "name": "buy-a-ticket",
            "devices": devices,
            "variants": [{}, { "theme": "dark", "text_size": "large" }],
        }),
    );
    println!("--- {started}");
    let run = started.split_whitespace().nth(2).unwrap().to_owned();
    let over = follow(&agent, &run);
    println!(
        "--- {}",
        agent.told("scenario_result", json!({ "run": run }))
    );
    let after = looks();
    println!("--- the phones before {before:?}\n    and after         {after:?}");
    agent.toolbox.close_all();
    let report: &PathBuf = over.report.as_ref().unwrap();
    println!("--- the report: {}", report.display());

    assert_eq!(before, after, "a phone kept what the run changed");
    for lane in &over.lanes {
        assert_eq!(lane.left_changed, Vec::<String>::new());
        let LaneIs::Failed { why, .. } = &lane.state else {
            assert_eq!(
                (&lane.state, lane.platform == "android"),
                (&LaneIs::Passed, false)
            );
            continue;
        };
        assert_eq!(lane.platform, "android", "{}: {why}", lane.name);
        assert!(why.contains("should be enabled and is disabled"), "{why}");
        for evidence in [&lane.still, &lane.film] {
            let there = evidence.as_deref().is_some_and(Path::is_file);
            assert!(there, "{} has no {evidence:?}", lane.name);
        }
    }
}
