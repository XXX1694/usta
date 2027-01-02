use std::sync::Arc;

use ade_bridge::Asked;
use ade_core::deeds;
use ade_devices::live::Calm;
use ade_devices::web::web_address;
use ade_devices::{Key, Node, Target};
use serde_json::Value;

use super::acting::{Aim, Manners, Plan, act, pick, seen_after_all};
use super::acts::{Deed, Look};
use super::bench::{Bench, Choice};
use super::board::a_step_types_a_password;
use super::looking::{after_opening, answered};
use super::machine::WEB;
use super::naming;
use super::screen::{Focus, Screen};
use super::starting::{ONLY_SHOWN, list, start, stop};
use super::verify::{begin, check, finish, screenshot};
use super::words::{self, Field};
use crate::catalog;
use crate::reply::Reply;

const NO_DEVICE: &str = "No device is started. Start one with device_start (see list_devices), \
                         or open a web address with open_app.";
const SEVERAL: &str = "Several devices of that kind are started. Pass device with the id that \
                       list_devices shows under Started now.";
const UNKNOWN: &str = "No started device matches that. list_devices shows the started ones \
                       under Started now; start it first with device_start.";
const LEAVE_A_FIELD: [char; 3] = ['\t', '\n', '\r'];
const SHOWN: usize = 80;

pub(crate) fn handle(bench: &Arc<Bench>, asked: &Asked) -> Reply {
    answer(bench, asked).unwrap_or_else(Reply::refused)
}

fn answer(bench: &Arc<Bench>, asked: &Asked) -> Result<Reply, String> {
    let arguments = &asked.arguments;
    match asked.tool.as_str() {
        catalog::REPORT_PROGRESS => progress(bench, arguments),
        catalog::LIST_DEVICES => Ok(list(bench)),
        catalog::DEVICE_START => start(bench, word(arguments, "device").unwrap_or(WEB)),
        catalog::DEVICE_STOP => stop(bench, word(arguments, "device")),
        catalog::OPEN_APP => open(bench, asked, needed(arguments, "target")?),
        catalog::GET_TREE => tree(bench, asked),
        catalog::DEVICE_TAP => tap(bench, asked),
        catalog::DEVICE_TYPE => type_text(bench, asked),
        catalog::DEVICE_KEY => key(bench, asked, needed(arguments, "key")?),
        catalog::DEVICE_SWIPE => swipe(bench, asked),
        catalog::VERIFY_BEGIN => begin(bench, arguments, needed(arguments, "name")?),
        catalog::VERIFY_CHECK => check(bench, asked),
        catalog::VERIFY_FINISH => finish(bench, asked),
        catalog::DEVICE_SCREENSHOT => screenshot(bench, asked, needed(arguments, "reason")?),
        catalog::WEB_CONSOLE => console(bench, asked),
        other => Err(format!("There is no tool {other}.")),
    }
}

pub(super) fn word<'a>(arguments: &'a Value, name: &str) -> Option<&'a str> {
    arguments[name]
        .as_str()
        .map(str::trim)
        .filter(|text| !text.is_empty())
}

pub(super) fn needed<'a>(arguments: &'a Value, name: &str) -> Result<&'a str, String> {
    word(arguments, name).ok_or_else(|| format!("The argument {name} is missing."))
}

fn number(arguments: &Value, name: &str) -> Option<i32> {
    arguments[name]
        .as_i64()
        .and_then(|value| i32::try_from(value).ok())
}

pub(super) fn shortened(text: &str) -> String {
    if text.chars().count() <= SHOWN {
        return text.to_owned();
    }
    let mut kept: String = text.chars().take(SHOWN).collect();
    kept.push('…');
    kept
}

pub(super) fn advice(choice: Choice) -> String {
    match choice {
        Choice::Nothing => NO_DEVICE,
        Choice::Unknown => UNKNOWN,
        Choice::Several => SEVERAL,
        Choice::OnlyShown => ONLY_SHOWN,
    }
    .to_owned()
}

pub(super) fn platform(bench: &Bench) -> &'static str {
    bench
        .work()
        .active()
        .map_or("device", |screen| screen.platform)
}

fn progress(bench: &Bench, arguments: &Value) -> Result<Reply, String> {
    let summary = needed(arguments, "summary")?;
    let text = match (number(arguments, "done"), number(arguments, "total")) {
        (Some(done), Some(total)) if total > 0 => format!("{summary} ({done} of {total})"),
        _ => summary.to_owned(),
    };
    bench.say(&text);
    Ok(Reply::ok("Noted."))
}

fn open(bench: &Arc<Bench>, asked: &Asked, target: &str) -> Result<Reply, String> {
    let nothing_started = !bench.work().has_one_to_act_on();
    if nothing_started && web_address(target).is_ok() {
        start(bench, WEB)?;
    }
    let plan = |_: &Screen| Plan::new(Aim::Nowhere(Deed::Open), words::open(target));
    let used = act(bench, asked, Manners::BeginsAnew, plan, |device| {
        device.open(target)
    })?;
    used.screen.has_opened(deeds::app(target));
    let app = deeds::app(target).unwrap_or_default();
    bench.step(used.platform, "open_app", &app, None);
    bench.tape.opened(&used.screen, target);
    let said = format!("Opened {target}.");
    Ok(answered(
        bench,
        asked,
        &used,
        said,
        after_opening(used.platform),
    ))
}

fn looking(look: Look) -> impl FnOnce(&Screen) -> Plan {
    move |_| Plan::new(Aim::Nowhere(Deed::Look(look)), look.words())
}

fn tree(bench: &Bench, asked: &Asked) -> Result<Reply, String> {
    let as_json = word(&asked.arguments, "format") == Some("json");
    let screen = pick(bench, &asked.arguments)?;
    let seen = seen_after_all(&screen)?;
    let touches = screen.live.hold().touches();
    let used = act(
        bench,
        asked,
        Manners::OnlyLooks,
        looking(Look::Screen),
        |device| seen.map_or_else(|| device.tree().map(Arc::new), Ok),
    )?;
    screen.looked(Arc::clone(&used.value), touches);
    bench.step(used.platform, "read_screen", "", None);
    let shown = screen.shown(&used.value);
    let text = if as_json {
        serde_json::to_string(&shown).map_err(|error| error.to_string())?
    } else {
        shown.outline()
    };
    Ok(used.reply(text))
}

fn tap(bench: &Bench, asked: &Asked) -> Result<Reply, String> {
    let arguments = &asked.arguments;
    let (target, said) = match (
        word(arguments, "ref"),
        number(arguments, "x"),
        number(arguments, "y"),
    ) {
        (Some(reference), _, _) => (Target::Element(reference.to_owned()), reference.to_owned()),
        (None, Some(x), Some(y)) => (Target::Point { x, y }, format!("{x}, {y}")),
        _ => return Err("Give a ref, or both x and y.".to_owned()),
    };
    let reference = word(arguments, "ref");
    let mut named = None;
    let plan = |screen: &Screen| {
        let element = reference.and_then(|reference| screen.element(reference));
        let words = words::tap(element.as_ref());
        named = naming::element(element.as_ref());
        Plan {
            focus: reference.map_or(Focus::Unknown, |on| Focus::On(on.to_owned())),
            ..Plan::new(Aim::At(Deed::Tap, target.clone()), words)
        }
    };
    let used = act(bench, asked, Manners::GoesOnFromTheTree, plan, |device| {
        device.tap(&target)
    })?;
    let named = used.screen.covered(named.unwrap_or_default());
    bench.step(used.platform, "tap", &named, None);
    let at = match target {
        Target::Point { x, y } => (x, y),
        Target::Element(_) => (0, 0),
    };
    bench.tape.tapped(&used.screen, reference, at);
    let said = format!("Tapped {said}.");
    Ok(answered(bench, asked, &used, said, Calm::default()))
}

struct Typing {
    on: Focus,
    element: Option<Node>,
    leaves: bool,
    field: Field,
}

fn typing(screen: &Screen, into: Option<&str>, text: &str) -> Typing {
    let on = into.map_or_else(|| screen.focus(), |into| Focus::On(into.to_owned()));
    let element = screen.field(&on);
    let leaves = text.contains(LEAVE_A_FIELD);
    let field = words::field(element.as_ref(), leaves);
    Typing {
        on,
        element,
        leaves,
        field,
    }
}

pub(super) fn types_a_password(bench: &Bench, arguments: &Value) -> bool {
    if arguments["steps"].is_array() {
        let screen = pick(bench, arguments).ok();
        return a_step_types_a_password(screen.as_deref(), &arguments["steps"]);
    }
    let text = arguments["text"].as_str().unwrap_or_default();
    pick(bench, arguments)
        .is_ok_and(|screen| typing(&screen, word(arguments, "ref"), text).field == Field::Secret)
}

fn type_text(bench: &Bench, asked: &Asked) -> Result<Reply, String> {
    let text = asked.arguments["text"]
        .as_str()
        .filter(|text| !text.is_empty())
        .ok_or("The argument text is missing.")?;
    let into = word(&asked.arguments, "ref");
    let mut told = String::new();
    let (mut kind, mut place) = (Field::Unknown, None);
    let plan = |screen: &Screen| {
        let Typing {
            on,
            element,
            leaves,
            field,
        } = typing(screen, into, text);
        told = words::told_of_typing(shortened(text), &field);
        let at = into.map(str::to_owned).or_else(|| {
            let reference = element.map(|element| element.reference)?;
            (!reference.is_empty()).then_some(reference)
        });
        (kind, place) = (field, at.clone());
        let aim = match at {
            Some(at) => Aim::At(Deed::Type, Target::Element(at)),
            None => Aim::Nowhere(Deed::Type),
        };
        Plan {
            focus: if leaves { Focus::Unknown } else { on },
            hides: (field != Field::Open).then(|| text.to_owned()),
            ..Plan::new(aim, words::typed(text, &field))
        }
    };
    let used = act(bench, asked, Manners::GoesOnFromTheTree, plan, |device| {
        device.type_text(text, into)
    })?;
    bench.step(used.platform, "type", &told, None);
    bench.tape.typed(&used.screen, text, place.as_deref(), kind);
    if kind == Field::Secret {
        used.screen.keeps_secret(text);
    }
    let said = "Typed.".to_owned();
    Ok(answered(bench, asked, &used, said, Calm::after_typing()))
}

fn key(bench: &Bench, asked: &Asked, name: &str) -> Result<Reply, String> {
    let key = Key::named(name).ok_or_else(|| {
        let known: Vec<&str> = Key::ALL.iter().map(|key| key.name()).collect();
        format!("There is no key {name}. Known keys: {}.", known.join(", "))
    })?;
    let plan = |screen: &Screen| Plan {
        focus: match key {
            Key::Backspace => screen.focus(),
            _ => Focus::Unknown,
        },
        ..Plan::new(Aim::Nowhere(Deed::Key), words::press(key))
    };
    let used = act(bench, asked, Manners::GoesOnFromTheTree, plan, |device| {
        device.key(key)
    })?;
    bench.step(used.platform, "key", &deeds::key(key.name()), None);
    bench.tape.pressed(&used.screen, key);
    let said = format!("Pressed {}.", key.name());
    Ok(answered(bench, asked, &used, said, Calm::default()))
}

fn swipe(bench: &Bench, asked: &Asked) -> Result<Reply, String> {
    let arguments = &asked.arguments;
    let point = |x: &str, y: &str| Some((number(arguments, x)?, number(arguments, y)?));
    let (from, to) = point("from_x", "from_y")
        .zip(point("to_x", "to_y"))
        .ok_or("Give from_x, from_y, to_x and to_y.")?;
    let plan = |_: &Screen| Plan::new(Aim::Across(from, to), words::swipe(from, to));
    let used = act(bench, asked, Manners::GoesOnFromTheTree, plan, |device| {
        device.swipe(from, to)
    })?;
    bench.step(used.platform, "swipe", deeds::direction(from, to), None);
    bench.tape.swiped(&used.screen, from, to);
    let said = "Swiped.".to_owned();
    Ok(answered(bench, asked, &used, said, Calm::default()))
}

fn console(bench: &Bench, asked: &Asked) -> Result<Reply, String> {
    let used = act(
        bench,
        asked,
        Manners::OnlyLooks,
        looking(Look::Console),
        |device| Ok(device.problems()),
    )?;
    Ok(used.reply(if used.value.is_empty() {
        "Nothing went wrong on the page since the last call.".to_owned()
    } else {
        used.screen.covered(used.value.join("\n"))
    }))
}
