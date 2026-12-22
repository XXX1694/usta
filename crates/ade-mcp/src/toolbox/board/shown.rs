use std::collections::HashMap;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use ade_board::{Platform, Scenario, file_name, plan};
use ade_core::SessionId;
use serde_json::Value;

use super::lender::known_by;
use crate::toolbox::Toolbox;
use crate::toolbox::handle::word;
use crate::toolbox::machine::WEB;

const LONGEST_LIST: Duration = Duration::from_secs(2);
const CHANGED: &str = "The file of this scenario is not the one whose steps the person was shown. \
                       Call scenario_run again, so that they see what it does now.";
const UNSEEN: &str = "Which of the devices are already on could not be seen in time";

#[derive(Default)]
pub(super) struct Shown {
    waiting: Mutex<HashMap<(SessionId, String), Option<Scenario>>>,
}

impl Shown {
    fn waiting(&self) -> MutexGuard<'_, HashMap<(SessionId, String), Option<Scenario>>> {
        self.waiting.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn was(&self, session: SessionId, name: &str, scenario: Option<Scenario>) {
        self.waiting().insert((session, file_name(name)), scenario);
    }

    pub(super) fn agrees(
        &self,
        session: SessionId,
        name: &str,
        scenario: &Scenario,
    ) -> Result<(), String> {
        match self.waiting().remove(&(session, file_name(name))) {
            Some(shown) if shown.as_ref() != Some(scenario) => Err(CHANGED.to_owned()),
            _ => Ok(()),
        }
    }

    pub(super) fn forget(&self, session: SessionId) {
        self.waiting().retain(|(of, _), _| *of != session);
    }
}

fn devices_in(arguments: &Value) -> Vec<&str> {
    let devices = arguments["devices"].as_array();
    let named = devices.into_iter().flatten().filter_map(Value::as_str);
    named.map(str::trim).collect()
}

fn who_is_on(toolbox: &Toolbox, devices: &[&str]) -> Option<String> {
    if devices.iter().all(|device| *device == WEB) {
        return None;
    }
    let machine = Arc::clone(&toolbox.shared.machine);
    let (tell, told) = channel();
    thread::spawn(move || {
        let _ = tell.send(machine.list());
    });
    let Ok(listed) = told.recv_timeout(LONGEST_LIST) else {
        return Some(UNSEEN.to_owned());
    };
    let known = devices.iter().filter_map(|id| known_by(id, &listed).ok());
    let on: Vec<String> = known.filter(|it| it.is_on).map(|it| it.name).collect();
    match on.as_slice() {
        [] => None,
        [only] => Some(format!("Already on, the run takes it over: {only}")),
        many => Some(format!(
            "Already on, the run takes them over: {}",
            many.join(", ")
        )),
    }
}

pub(crate) fn plan_of(toolbox: &Toolbox, session: SessionId, arguments: &Value) -> String {
    let name = word(arguments, "name").unwrap_or_default();
    let devices = devices_in(arguments);
    let platforms: Vec<Platform> = devices
        .iter()
        .filter_map(|device| Platform::of_device(device))
        .collect();
    let scenario = toolbox.shelf(session).and_then(|shelf| shelf.get(name));
    let steps = match &scenario {
        Ok(scenario) => plan(scenario, &platforms),
        Err(why) => why.clone(),
    };
    let shown = &toolbox.shared.boards.shown;
    shown.was(session, name, scenario.ok());
    let on = who_is_on(toolbox, &devices);
    on.into_iter().chain([steps]).collect::<Vec<_>>().join("\n")
}
