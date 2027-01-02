mod called;
mod names;
mod table;
mod whose;

use ade_words::{self as say, Tongue, said_in};
use serde_json::Value;

pub use called::Named;
pub use names::{
    act_of, app, device, direction, is_an_id, key, looks_like_ours, server, spoken_device,
};
pub use table::{Deed, OURS, Tense};
pub use whose::{Namesake, is_ours, namesake, of_a_server, own_tools, spelled_out, spoken};

use names::{numbers, text};
use table::{CLAUDES, FAILED_CHECK};
use whose::{SERVER, SPOKEN};

use crate::toil::Toil;

pub const SHELL_TOOL: &str = "Bash";
pub const WRITE_TOOL: &str = "Write";
pub const OFFERS_A_RULE: &str = "usta: suggest_rule";
const SILENT: [&str; 6] = [
    "ToolSearch",
    "report_progress",
    "draw_diagram",
    "draw_chart",
    "draw_picture",
    "suggest_rule",
];

fn parts(tool: &str) -> Option<(&str, &str)> {
    match tool.starts_with(SPOKEN) {
        true => of_a_server(tool),
        false => tool.split_once(": "),
    }
}

pub fn server_and_tool(tool: &str) -> Option<(&str, &str)> {
    let is_one_name = |name: &str| !name.is_empty() && !name.contains(char::is_whitespace);
    parts(tool).filter(|(_, name)| is_one_name(name))
}

pub fn of(tool: &str) -> Option<&'static Deed> {
    let (_, name) = parts(tool).filter(|(server, _)| *server == SERVER)?;
    OURS.iter().find(|deed| deed.tool == name)
}

pub(crate) fn is_known(tool: &str) -> bool {
    of(tool).or_else(|| of_claude(tool)).is_some()
}

fn of_claude(tool: &str) -> Option<&'static Deed> {
    CLAUDES.iter().find(|deed| deed.tool == tool)
}

pub fn is_silent(tool: &str) -> bool {
    let name = match parts(tool) {
        Some((SERVER, name)) => name,
        Some(_) => return false,
        None => tool,
    };
    SILENT.contains(&name)
}

pub fn other_server(tool: &str) -> Option<String> {
    let (name, _) = parts(tool).filter(|_| of(tool).is_none())?;
    Some(server(name))
}

pub fn named(tool: &str, input: &Value) -> Option<String> {
    let deed = of(tool)?;
    let field = |field: &str| text(input, field);
    match deed.tool {
        "device_start" => Some(device(field("device").unwrap_or_default())),
        "device_stop" => field("device").map(device),
        "open_app" => app(field("target")?),
        "device_key" => field("key").map(key),
        "device_swipe" => {
            let number = |name: &str| i32::try_from(input.get(name)?.as_i64()?).ok();
            let from = number("from_x").zip(number("from_y"))?;
            let to = number("to_x").zip(number("to_y"))?;
            Some(direction(from, to).to_owned())
        }
        "verify_begin" | "verify_check" | "scenario_save" | "scenario_run" => {
            field("name").map(str::to_owned)
        }
        _ => None,
    }
}

pub fn say(tool: &str, tense: Tense, named: Option<&str>) -> String {
    if let Some(deed) = of(tool).or_else(|| of_claude(tool)) {
        return deed.say(tense, named);
    }
    if let Some((server_name, name)) = parts(tool) {
        return format!("{}: {}", server(server_name), act_of(server_name, name));
    }
    let verb = match tense {
        Tense::Asked => say::deeds::employ_asked(),
        Tense::Running => say::deeds::employ_running(),
        Tense::Done => say::deeds::employ_done(),
    };
    say::deeds::with_a_name(verb, act_of("", tool))
}

pub fn say_named(tool: &str, tense: Tense, named: Option<&Named>) -> String {
    match (of(tool), named) {
        (Some(deed), Some(named)) => deed.say_of(tense, named),
        _ => say(tool, tense, named.map(|named| named.said.as_str())),
    }
}

pub fn counts(said: &str) -> Option<String> {
    let (passed, failed) = said.split_once(" passed, ")?;
    let failed = failed.strip_suffix(" failed")?;
    let counted = |count: &str| count.parse::<usize>().ok();
    Some(say::deeds::counts(counted(passed)?, counted(failed)?))
}

#[cfg(test)]
pub(crate) fn tools() -> Vec<String> {
    let ours = OURS.iter().map(|deed| format!("{SERVER}: {}", deed.tool));
    let theirs = CLAUDES.iter().map(|deed| deed.tool.to_owned());
    ours.chain(theirs).collect()
}

pub fn recalled(running: &str) -> Option<(String, Option<String>)> {
    let ours = OURS
        .iter()
        .map(|deed| (format!("{SERVER}: {}", deed.tool), deed));
    let theirs = CLAUDES.iter().map(|deed| (deed.tool.to_owned(), deed));
    ours.chain(theirs).find_map(|(tool, deed)| {
        let named = deed.does_now(running)?;
        Some((tool, named.map(str::to_owned)))
    })
}

pub fn toil(tool: &str) -> Toil {
    let deed = of(tool).or_else(|| of_claude(tool));
    deed.map(Deed::toil).unwrap_or_default()
}

pub fn label(tool: &str) -> String {
    match parts(tool) {
        Some((server_name, name)) => {
            format!("{}: {}", server(server_name), act_of(server_name, name))
        }
        None => tool.to_owned(),
    }
}

pub fn retold(tool: &str, said: &str, input: &Value, tense: Tense) -> String {
    let known = of(tool)
        .and_then(|deed| deed.named_in(said))
        .map(str::to_owned);
    let named = known.or_else(|| named(tool, input));
    say_named(tool, tense, named.map(Named::from).as_ref())
}

fn is_human(detail: &str) -> bool {
    let is_place = detail
        .chars()
        .all(|letter| letter.is_ascii_digit() || " ,-".contains(letter));
    !detail.is_empty() && !is_place && !is_an_id(detail) && !detail.ends_with(" elements")
}

pub fn written_step(action: &str, detail: &str) -> String {
    said_in(Tongue::English, || told_step(action, detail))
}

pub fn told_step(action: &str, detail: &str) -> String {
    let detail = detail.trim();
    let step = OURS
        .iter()
        .find(|deed| deed.step == action && !action.is_empty())
        .or((action == FAILED_CHECK.step).then_some(&FAILED_CHECK));
    let Some(deed) = step else {
        let words = act_of("", action);
        let words = names::key(&words);
        return match is_human(detail) {
            true => format!("{words} {detail}"),
            false => words,
        };
    };
    let named = match action {
        "device_start" | "device_stop" => Some(device_or_name(detail)),
        "open_app" => app_or_name(detail),
        "key" => Some(key(detail)),
        "swipe" => match numbers(detail).as_slice() {
            [from_x, from_y, to_x, to_y] => {
                Some(direction((*from_x, *from_y), (*to_x, *to_y)).to_owned())
            }
            _ => Some(detail.to_owned()),
        },
        "verify_finish" => {
            let told = || counts(detail).unwrap_or_else(|| detail.to_owned());
            let counts = is_human(detail).then(|| say::deeds::check_with_counts(told()));
            return deed.say(Tense::Done, counts.as_deref());
        }
        "screenshot" => None,
        "steps" => steps_of(detail).or_else(|| is_human(detail).then(|| detail.to_owned())),
        _ => is_human(detail).then(|| detail.to_owned()),
    };
    deed.say(Tense::Done, named.as_deref())
}

fn steps_of(detail: &str) -> Option<String> {
    let (done, count) = detail.strip_suffix(" steps")?.rsplit_once(" of ")?;
    let (app, done) = match done.rsplit_once(", ") {
        Some((app, done)) => (format!("{app}, "), done),
        None => (String::new(), done),
    };
    Some(say::deeds::steps_done(app, done, count.parse().ok()?))
}

fn device_or_name(detail: &str) -> String {
    let is_id = detail == "web" || detail.contains(':');
    if is_id || detail.is_empty() {
        device(detail)
    } else {
        detail.to_owned()
    }
}

fn app_or_name(detail: &str) -> Option<String> {
    if detail.contains(char::is_whitespace) {
        return Some(detail.to_owned());
    }
    app(detail).filter(|name| !name.is_empty())
}
