use std::collections::BTreeMap;

use ade_board::{Order, Platform, Stop, Variant};
use ade_bridge::Asked;
use ade_core::{SessionId, board_platform};
use ade_devices::{Orientation, TextSize, Theme};
use serde_json::Value;

use super::steps::play;
use crate::catalog;
use crate::reply::Reply;
use crate::toolbox::Toolbox;
use crate::toolbox::handle::{needed, word};

const NO_RUN: &str = "There is no finished verification run in this session. Open the app, act \
                      between verify_begin and verify_finish, then save it.";
const NOT_ITS_OWN: &str = "There is no such run in this session. Start one with scenario_run.";
const MOST_REMARKS: usize = 5;

pub(crate) fn answer(toolbox: &Toolbox, asked: &Asked, until: &Stop) -> Option<Reply> {
    if asked.tool == catalog::DEVICE_STEPS {
        return Some(play(toolbox, asked, until).unwrap_or_else(Reply::refused));
    }
    let session = asked.session;
    let arguments = &asked.arguments;
    let answer = match asked.tool.as_str() {
        catalog::SCENARIO_SAVE => save(toolbox, session, arguments),
        catalog::SCENARIO_LIST => list(toolbox, session),
        catalog::SCENARIO_RUN => run(toolbox, session, arguments),
        catalog::SCENARIO_RESULT => result(toolbox, session, arguments),
        catalog::SCENARIO_STOP => stop(toolbox, session, arguments),
        _ => return None,
    };
    Some(answer.map_or_else(Reply::refused, Reply::ok))
}

fn save(toolbox: &Toolbox, session: SessionId, arguments: &Value) -> Result<String, String> {
    let draft = toolbox.bench(session).tape.last().ok_or(NO_RUN)?;
    let about = word(arguments, "about").unwrap_or_default();
    let mut draft = draft.named(word(arguments, "name"), about);
    let given = arguments["apps"].as_object();
    for (platform, app) in given.into_iter().flatten() {
        let known = Platform::named(platform)
            .ok_or_else(|| format!("apps takes ios, android and web, not {platform}."))?;
        let app = app.as_str().map(str::trim).filter(|app| !app.is_empty());
        let app = app.ok_or_else(|| format!("The app for {platform} is empty."))?;
        draft.scenario.apps.insert(known, app.to_owned());
    }
    if draft.scenario.steps.is_empty() {
        return Err(NO_RUN.to_owned());
    }
    let replace = arguments["replace"].as_bool() == Some(true);
    let path = toolbox.shelf(session)?.put(&draft.scenario, replace)?;
    let mut said = vec![format!(
        "Saved {} with {} steps in {}.",
        draft.scenario.name,
        draft.scenario.steps.len(),
        path.display()
    )];
    let missing: Vec<&str> = draft.missing_apps().into_values().collect();
    if !missing.is_empty() {
        said.push(format!(
            "It runs on {} only after you add the app under [apps].",
            missing.join(" and ")
        ));
    }
    let secrets = draft.scenario.placeholders();
    if !secrets.is_empty() {
        said.push(format!(
            "A run asks for {}: the value was not written down.",
            secrets.join(", ")
        ));
    }
    said.extend(draft.remarks.iter().take(MOST_REMARKS).cloned());
    let more = draft.remarks.len().saturating_sub(MOST_REMARKS);
    if more > 0 {
        said.push(format!("And {more} more remarks: read the file."));
    }
    Ok(said.join("\n"))
}

fn list(toolbox: &Toolbox, session: SessionId) -> Result<String, String> {
    let all = toolbox.shelf(session)?.all()?;
    let mut lines: Vec<String> = all
        .iter()
        .map(|kept| match &kept.scenario {
            Ok(scenario) => {
                let on: Vec<&str> = scenario.apps.keys().map(|app| app.word()).collect();
                let secrets = scenario.placeholders();
                let asks = if secrets.is_empty() {
                    String::new()
                } else {
                    format!(", needs values for {}", secrets.join(", "))
                };
                let steps = scenario.steps.len();
                format!("{}: {steps} steps, on {}{asks}", kept.file, on.join(", "))
            }
            Err(why) => format!("{}: cannot be read, {why}", kept.file),
        })
        .collect();
    if lines.is_empty() {
        lines.push("This project has no scenarios yet.".to_owned());
    }
    lines.push(toolbox.board().board.limit().words());
    Ok(lines.join("\n"))
}

fn one_of<T: Copy>(
    given: &Value,
    name: &str,
    known: &[T],
    say: fn(T) -> &'static str,
) -> Result<Option<T>, String> {
    let Some(wanted) = word(given, name) else {
        return Ok(None);
    };
    let found = known.iter().copied().find(|known| say(*known) == wanted);
    found.map(Some).ok_or_else(|| {
        let known: Vec<&str> = known.iter().copied().map(say).collect();
        format!("{name} takes {}, not {wanted}.", known.join(", "))
    })
}

fn variant(given: &Value) -> Result<Variant, String> {
    const KNOWN: [&str; 4] = ["theme", "text_size", "language", "orientation"];
    let fields = given
        .as_object()
        .ok_or("A variant is an object, for example {\"theme\": \"dark\"}.")?;
    if let Some(stray) = fields.keys().find(|key| !KNOWN.contains(&key.as_str())) {
        return Err(format!(
            "A variant knows {}, not {stray}.",
            KNOWN.join(", ")
        ));
    }
    let language = word(given, "language").map(str::to_owned);
    let plain = |letter: char| letter.is_ascii_alphanumeric() || letter == '-';
    if let Some(odd) = language.as_ref().filter(|it| !it.chars().all(plain)) {
        return Err(format!(
            "A language is written like ru or en-GB, not {odd}."
        ));
    }
    Ok(Variant {
        theme: one_of(given, "theme", &Theme::ALL, Theme::word)?,
        text_size: one_of(given, "text_size", &TextSize::ALL, TextSize::word)?,
        orientation: one_of(given, "orientation", &Orientation::ALL, Orientation::word)?,
        language,
    })
}

fn run(toolbox: &Toolbox, session: SessionId, arguments: &Value) -> Result<String, String> {
    let name = needed(arguments, "name")?;
    let scenario = toolbox.shelf(session)?.get(name)?;
    let shown = &toolbox.shared.boards.shown;
    shown.agrees(session, name, &scenario)?;
    let devices = arguments["devices"].as_array();
    let devices: Vec<String> = devices
        .into_iter()
        .flatten()
        .filter_map(|device| device.as_str().map(str::to_owned))
        .collect();
    let variants = arguments["variants"].as_array();
    let variants = variants
        .into_iter()
        .flatten()
        .map(variant)
        .collect::<Result<Vec<Variant>, String>>()?;
    let values: BTreeMap<String, String> = arguments["values"]
        .as_object()
        .into_iter()
        .flatten()
        .filter_map(|(name, value)| Some((name.clone(), value.as_str()?.to_owned())))
        .collect();
    let view = toolbox.board();
    let name = scenario.name.clone();
    let id = view.board.start(Order {
        scenario,
        owner: session.to_string(),
        devices,
        variants,
        values,
    })?;
    let state = view.state().borrow().clone();
    let lanes = state.run(&id).map_or(0, |run| run.lanes.len());
    let on = format!(
        "{name} on {lanes} {}",
        if lanes == 1 { "lane" } else { "lanes" }
    );
    let bench = toolbox.bench(session);
    bench.step(&board_platform(&id), catalog::SCENARIO_RUN, &on, None);
    Ok(format!(
        "Started run {id} with {lanes} {}. It goes on without you: call scenario_result with this \
         id after a while. {}",
        if lanes == 1 { "lane" } else { "lanes" },
        view.board.limit().words()
    ))
}

fn is_its_own(toolbox: &Toolbox, session: SessionId, run: &str) -> bool {
    let state = toolbox.board().state().borrow().clone();
    let owner = state.run(run).map(|run| run.owner.as_str());
    owner == Some(session.to_string().as_str())
}

fn result(toolbox: &Toolbox, session: SessionId, arguments: &Value) -> Result<String, String> {
    let view = toolbox.board();
    if word(arguments, "run").is_some_and(|run| !is_its_own(toolbox, session, run)) {
        return Err(NOT_ITS_OWN.to_owned());
    }
    view.board
        .result(word(arguments, "run"), &session.to_string())
}

fn stop(toolbox: &Toolbox, session: SessionId, arguments: &Value) -> Result<String, String> {
    let run = needed(arguments, "run")?;
    if is_its_own(toolbox, session, run) && toolbox.board().stop(run) {
        Ok("Stopping. The settings are put back first.".to_owned())
    } else {
        Err(format!("The run {run} is not going on."))
    }
}
