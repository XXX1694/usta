use std::sync::Arc;

use ade_bridge::Asked;
use ade_devices::web::web_address;
use ade_devices::{Key, Target};
use serde_json::Value;

use super::acting::{Aim, Manners, Plan, act, pick};
use super::acts::{Deed, Draft};
use super::bench::{Bench, Choice};
use super::machine::WEB;
use super::screen::Screen;
use super::starting::{list, start, stop};
use super::{picture, words};
use crate::catalog;
use crate::gatekeeper::{Phase, Reason, Signal};
use crate::reply::Reply;

const NO_DEVICE: &str = "No device is started. Start one with device_start (see list_devices), \
                         or open a web address with open_app.";
const SEVERAL: &str = "Several devices of that kind are started. Pass device with the id that \
                       list_devices shows under Started now.";
const UNKNOWN: &str = "No started device matches that. list_devices shows the started ones \
                       under Started now; start it first with device_start.";
const SCALED: &str = " The picture is scaled down: act on elements by their reference, not by \
                      coordinates read from it.";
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

fn needed<'a>(arguments: &'a Value, name: &str) -> Result<&'a str, String> {
    word(arguments, name).ok_or_else(|| format!("The argument {name} is missing."))
}

fn number(arguments: &Value, name: &str) -> Option<i32> {
    arguments[name]
        .as_i64()
        .and_then(|value| i32::try_from(value).ok())
}

fn shortened(text: &str) -> String {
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
    }
    .to_owned()
}

fn platform(bench: &Bench) -> &'static str {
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
    let nothing_started = bench.work().screens.is_empty();
    if nothing_started && web_address(target).is_ok() {
        start(bench, WEB)?;
    }
    let plan = |screen: &Screen| {
        screen.pressed(None);
        Plan {
            aim: Aim::Nowhere(Deed::Open),
            words: words::open(target),
        }
    };
    let used = act(bench, asked, Manners::BeginsAnew, plan, |device| {
        device.open(target)
    })?;
    bench.step(used.platform, "open_app", target, None);
    Ok(used.reply(format!(
        "Opened {target}. Read it with get_accessibility_tree."
    )))
}

fn looking(words: &'static str) -> impl FnOnce(&Screen) -> Plan {
    move |_| Plan {
        aim: Aim::Nowhere(Deed::Look),
        words: words.to_owned(),
    }
}

fn tree(bench: &Bench, asked: &Asked) -> Result<Reply, String> {
    let as_json = word(&asked.arguments, "format") == Some("json");
    let screen = pick(bench, &asked.arguments)?;
    let touches = screen.live.hold().touches();
    let used = act(
        bench,
        asked,
        Manners::OnlyLooks,
        looking("Read the screen"),
        |device| device.tree(),
    )?
    .into(Arc::new);
    screen.looked(Arc::clone(&used.value), touches);
    let elements = used.value.count();
    bench.step(
        used.platform,
        "read_screen",
        &format!("{elements} elements"),
        None,
    );
    let text = if as_json {
        serde_json::to_string(used.value.as_ref()).map_err(|error| error.to_string())?
    } else {
        used.value.outline()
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
    let plan = |screen: &Screen| {
        screen.pressed(reference);
        let element = reference.and_then(|reference| screen.element(reference));
        Plan {
            aim: Aim::At(Deed::Tap, target.clone()),
            words: words::tap(element.as_ref()),
        }
    };
    let used = act(bench, asked, Manners::GoesOnFromTheTree, plan, |device| {
        device.tap(&target)
    })?;
    bench.step(used.platform, "tap", &said, None);
    Ok(used.reply(format!("Tapped {said}.")))
}

fn type_text(bench: &Bench, asked: &Asked) -> Result<Reply, String> {
    let text = asked.arguments["text"]
        .as_str()
        .filter(|text| !text.is_empty())
        .ok_or("The argument text is missing.")?;
    let into = word(&asked.arguments, "ref");
    let mut told = String::new();
    let plan = |screen: &Screen| {
        let element = into.map_or_else(|| screen.field(), |into| screen.element(into));
        let field = words::field(element.as_ref());
        told = words::told_of_typing(shortened(text), &field);
        let at = into.map(str::to_owned).or_else(|| {
            let reference = element.map(|element| element.reference)?;
            (!reference.is_empty()).then_some(reference)
        });
        Plan {
            aim: match at {
                Some(at) => Aim::At(Deed::Type, Target::Element(at)),
                None => Aim::Nowhere(Deed::Type),
            },
            words: words::typed(text, &field),
        }
    };
    let used = act(bench, asked, Manners::GoesOnFromTheTree, plan, |device| {
        device.type_text(text, into)
    })?;
    bench.step(used.platform, "type", &told, None);
    Ok(used.reply("Typed."))
}

fn key(bench: &Bench, asked: &Asked, name: &str) -> Result<Reply, String> {
    let key = Key::named(name).ok_or_else(|| {
        let known: Vec<&str> = Key::ALL.iter().map(|key| key.name()).collect();
        format!("There is no key {name}. Known keys: {}.", known.join(", "))
    })?;
    let plan = |_: &Screen| Plan {
        aim: Aim::Nowhere(Deed::Key),
        words: words::press(key),
    };
    let used = act(bench, asked, Manners::GoesOnFromTheTree, plan, |device| {
        device.key(key)
    })?;
    bench.step(used.platform, "key", key.name(), None);
    Ok(used.reply(format!("Pressed {}.", key.name())))
}

fn swipe(bench: &Bench, asked: &Asked) -> Result<Reply, String> {
    let arguments = &asked.arguments;
    let point = |x: &str, y: &str| Some((number(arguments, x)?, number(arguments, y)?));
    let (from, to) = point("from_x", "from_y")
        .zip(point("to_x", "to_y"))
        .ok_or("Give from_x, from_y, to_x and to_y.")?;
    let plan = |_: &Screen| Plan {
        aim: Aim::Across(from, to),
        words: words::swipe(from, to).to_owned(),
    };
    let used = act(bench, asked, Manners::GoesOnFromTheTree, plan, |device| {
        device.swipe(from, to)
    })?;
    let said = format!("{}, {} to {}, {}", from.0, from.1, to.0, to.1);
    bench.step(used.platform, "swipe", &said, None);
    Ok(used.reply("Swiped."))
}

fn result(bench: &Bench, asked: &Asked, passed: bool, words: String) {
    let screen = bench.work().active().map(|screen| screen.id.clone());
    if let Some(screen) = screen {
        let draft = Draft {
            screen,
            deed: Deed::Check { passed },
            area: None,
            words,
        };
        bench
            .acts
            .begin(asked.tool_use.as_deref(), draft)
            .landed(None);
    }
}

fn begin(bench: &Bench, arguments: &Value, name: &str) -> Result<Reply, String> {
    if let Some(wanted) = word(arguments, "device") {
        let mut work = bench.work();
        let id = work.chosen(Some(wanted)).map_err(advice)?.id.clone();
        bench.choose(&mut work, &id);
    }
    let _ = bench.work().gate.signal(Signal::Begin);
    bench.step(platform(bench), "verify_begin", name, None);
    Ok(Reply::ok(
        "The run is open. Read the screen with get_accessibility_tree, report each check with \
         verify_check, then call verify_finish.",
    ))
}

fn check(bench: &Bench, asked: &Asked) -> Result<Reply, String> {
    let arguments = &asked.arguments;
    let name = needed(arguments, "name")?;
    let passed = arguments["passed"]
        .as_bool()
        .ok_or("The argument passed is missing: true or false.")?;
    let signal = if passed {
        Signal::CheckPassed
    } else {
        Signal::CheckFailed
    };
    let left = {
        let mut work = bench.work();
        work.gate
            .signal(signal)
            .map_err(|refusal| refusal.advice())?;
        work.gate.captures_left()
    };
    let detail = match word(arguments, "detail") {
        Some(detail) => format!("{name}: {}", shortened(detail)),
        None => name.to_owned(),
    };
    let action = if passed {
        "check_passed"
    } else {
        "check_failed"
    };
    bench.step(platform(bench), action, &detail, None);
    result(bench, asked, passed, words::check(name));
    Ok(Reply::ok(match (passed, left) {
        (true, _) => "Recorded as passed.".to_owned(),
        (false, 0) => "Recorded as failed. No failure capture is left in this run.".to_owned(),
        (false, left) => format!(
            "Recorded as failed. One device_screenshot with the reason failure_capture is \
             allowed now ({left} left in this run)."
        ),
    }))
}

fn finish(bench: &Bench, asked: &Asked) -> Result<Reply, String> {
    let (phase, passed, failed) = {
        let mut work = bench.work();
        work.gate
            .signal(Signal::Finish)
            .map_err(|refusal| refusal.advice())?;
        (work.gate.phase(), work.gate.passed(), work.gate.failed())
    };
    let counts = format!("{passed} passed, {failed} failed");
    bench.step(platform(bench), "verify_finish", &counts, None);
    result(bench, asked, phase == Phase::Passed, counts.clone());
    Ok(Reply::ok(if phase == Phase::Passed {
        format!(
            "The run passed ({counts}). One device_screenshot with the reason \
             final_design_review is allowed now."
        )
    } else {
        format!("The run is closed ({counts}). No screenshot is allowed.")
    }))
}

fn screenshot(bench: &Bench, asked: &Asked, reason: &str) -> Result<Reply, String> {
    let reason = Reason::ALL
        .into_iter()
        .find(|known| known.name() == reason)
        .ok_or("The reason is failure_capture or final_design_review.")?;
    let screen = pick(bench, &asked.arguments)?;
    let mut work = bench.work();
    let mut granted = work.gate;
    granted
        .screenshot(reason)
        .map_err(|refusal| refusal.advice())?;
    let platform = screen.platform;
    let looks = Draft {
        screen: screen.id.clone(),
        deed: Deed::Look,
        area: None,
        words: "Take a picture".to_owned(),
    };
    let taken = {
        let mut device = screen.device();
        let begun = bench.acts.begin(asked.tool_use.as_deref(), looks);
        match device.screenshot() {
            Ok(taken) => {
                begun.landed(None);
                taken
            }
            Err(error) => {
                begun.failed(error.to_string());
                return Err(error.to_string());
            }
        }
    };
    work.gate = granted;
    let (frame, scaled) = picture::fitted(taken);
    let kept = bench.keep(&mut work, reason.name(), &frame);
    drop(work);
    bench.step(platform, "screenshot", reason.name(), kept);
    let mut said = format!("Screenshot taken for {}.", reason.name());
    if scaled {
        said.push_str(SCALED);
    }
    Ok(Reply::ok(said).with_picture(&frame))
}

fn console(bench: &Bench, asked: &Asked) -> Result<Reply, String> {
    let used = act(
        bench,
        asked,
        Manners::OnlyLooks,
        looking("Read the console"),
        |device| Ok(device.problems()),
    )?;
    Ok(used.reply(if used.value.is_empty() {
        "Nothing went wrong on the page since the last call.".to_owned()
    } else {
        used.value.join("\n")
    }))
}
