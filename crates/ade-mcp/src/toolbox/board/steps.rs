use std::cell::Cell;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_board::{
    Act, Aim, Done, Outcome, Patience, Player, Scenario, Script, Step, Stop, Variant, steps_in,
};
use ade_bridge::Asked;
use ade_devices::Node;
use ade_devices::live::Clock;
use ade_devices::web::web_address;
use serde_json::Value;

use super::lender::platform_of;
use super::record::model_of;
use super::seat::LaneSeat;
use crate::gatekeeper::Signal;
use crate::reply::Reply;
use crate::toolbox::Toolbox;
use crate::toolbox::acting::{Manners, let_through, pick};
use crate::toolbox::bench::Bench;
use crate::toolbox::handle::shortened;
use crate::toolbox::looking::told;
use crate::toolbox::machine::WEB;
use crate::toolbox::screen::Screen;
use crate::toolbox::starting::start;
use crate::toolbox::words::{self, Field};

const LONGEST: Duration = Duration::from_secs(120);
const PLAYING: &str = "A list of steps is played on this device now. Wait for its answer.";
const TOO_LONG: &str = "it took longer than two minutes";
const CUT_OFF: &str = "the call was cancelled";

fn opens_first(steps: &Value) -> Option<&str> {
    steps.as_array()?.first()?["open"].as_str()
}

fn seen_as(tree: &Node, reference: &str, device: &str) -> Option<Aim> {
    let node = tree.find(reference)?;
    Some(Aim {
        reference: Some(reference.to_owned()),
        ..Aim::of(node, tree, device)
    })
}

fn said_of(step: &Step) -> String {
    match &step.act {
        Act::Type { into, .. } => match into {
            Some(into) => format!("type into {}", into.words()),
            None => "type".to_owned(),
        },
        _ => {
            let words = step.words();
            let mut letters = words.chars();
            let first = letters.next().map(|first| first.to_lowercase().to_string());
            first.unwrap_or_default() + letters.as_str()
        }
    }
}

fn points_at_what_was_seen(steps: &[Step]) -> bool {
    let is_seen = |aim: &Aim| aim.reference.is_some();
    steps.iter().any(|step| match &step.act {
        Act::Tap(aim) | Act::WaitFor(aim) | Act::Check { of: aim, .. } => is_seen(aim),
        Act::Type { into: aim, .. } | Act::Swipe { on: aim, .. } => {
            aim.as_ref().is_some_and(is_seen)
        }
        _ => false,
    })
}

pub(super) fn play(toolbox: &Toolbox, asked: &Asked, stop: &Stop) -> Result<Reply, String> {
    let bench = toolbox.bench(asked.session);
    let given = &asked.arguments["steps"];
    let nothing_started = !bench.work().has_one_to_act_on();
    if nothing_started && opens_first(given).is_some_and(|target| web_address(target).is_ok()) {
        start(&bench, WEB)?;
    }
    let screen = pick(&bench, &asked.arguments)?;
    let before = screen.tree();
    let known = |reference: &str| seen_as(before.as_deref()?, reference, model_of(&screen));
    let steps = steps_in(given, known)?;
    let manners = if points_at_what_was_seen(&steps) {
        Manners::GoesOnFromTheTree
    } else {
        Manners::BeginsAnew
    };
    let_through(&screen, manners)?;
    let scenario = Scenario::default();
    let (variant, values, clock) = (Variant::default(), BTreeMap::new(), Clock::default());
    let script = Script {
        scenario: &scenario,
        platform: platform_of(&screen.id)?,
        variant: &variant,
        values: &values,
        patience: Patience::of_a_list(),
        clock: &clock,
    };
    let lease = screen.lend_to_a_run(PLAYING)?;
    let ledger = Arc::clone(&toolbox.shared.boards.ledger);
    let tool_use = asked.tool_use.clone();
    let mut seat = LaneSeat::for_a_list(
        Arc::clone(&screen),
        Arc::clone(&bench),
        ledger,
        lease,
        tool_use,
    );
    let (begun, is_late) = (Instant::now(), Cell::new(false));
    let mut checks = 0;
    let played = {
        let mut player = Player::new(script, &mut seat, stop);
        player.plays(&steps, |step, done| {
            checks += usize::from(noted(&bench, &screen, step, done));
            if begun.elapsed() > LONGEST {
                is_late.set(true);
                stop.now();
            }
        })
    };
    drop(seat);
    let took = begun.elapsed().as_secs_f32();
    if played.all {
        bench.tape.can_be_kept(&screen);
    }
    let count = steps.len();
    let done = if played.all { count } else { played.at };
    let summary = format!("{done} of {count} steps");
    let passed = match screen.app() {
        Some(app) => format!("{app}, {summary}"),
        None => summary,
    };
    bench.step(screen.platform, "steps", &passed, None);
    let said = match &played.last.outcome {
        Outcome::Failed(why) => screen.covered(failed(&steps, played.at, why)),
        Outcome::Stopped => {
            let why = if is_late.get() { TOO_LONG } else { CUT_OFF };
            format!("Stopped at step {} of {count}: {why}.", played.at + 1)
        }
        Outcome::Passed | Outcome::NotChecked => {
            let checked = match checks {
                0 => String::new(),
                1 => ", one check passed".to_owned(),
                many => format!(", {many} checks passed"),
            };
            let steps = if count == 1 { "step" } else { "steps" };
            format!("Played {count} {steps} in {took:.1} s{checked}.")
        }
    };
    let _ = bench.work().gate.signal(Signal::Look);
    let shown = screen
        .tree()
        .map(|now| told(&screen, before.as_deref(), &now, false));
    Ok(Reply::ok(said + &shown.unwrap_or_default()))
}

fn failed(steps: &[Step], at: usize, why: &str) -> String {
    let before = match at {
        0 => "Nothing was done before it.".to_owned(),
        1 => "Step 1 was done.".to_owned(),
        done => format!("Steps 1 to {done} were done."),
    };
    let (number, count) = (at + 1, steps.len());
    let step = said_of(&steps[at]);
    format!("Step {number} of {count} failed ({step}): {why}. {before}")
}

fn noted(bench: &Bench, screen: &Screen, step: &Step, done: &Done) -> bool {
    let passed = matches!(done.outcome, Outcome::Passed | Outcome::NotChecked);
    if passed {
        bench.tape.played(screen, step);
    }
    let mut work = bench.work();
    let Act::Check { name, .. } = &step.act else {
        if passed {
            let _ = work.gate.signal(Signal::Act);
        }
        return false;
    };
    if done.outcome == Outcome::Stopped {
        return false;
    }
    let is_open = work.gate.phase().is_open();
    let (signal, action) = if passed {
        (Signal::CheckPassed, "check_passed")
    } else {
        (Signal::CheckFailed, "check_failed")
    };
    if is_open && work.gate.signal(signal).is_ok() {
        drop(work);
        bench.step(screen.platform, action, &shortened(name), None);
    }
    passed
}

pub(crate) fn types_a_password(screen: Option<&Screen>, steps: &Value) -> bool {
    let tree = screen.and_then(Screen::tree);
    let is_secret = |step: &Value| {
        let into = &step["into"];
        let (name, reference) = match into {
            Value::String(text) => (Some(text.as_str()), Some(text.as_str())),
            fields => (fields["name"].as_str(), fields["ref"].as_str()),
        };
        let aim = Aim {
            role: into["role"].as_str().map(str::to_owned),
            name: name.map(str::to_owned),
            reference: reference.map(str::to_owned),
            ..Aim::default()
        };
        let found = tree.as_ref().and_then(|tree| aim.find(tree));
        let named = Node {
            name: name.unwrap_or_default().to_owned(),
            ..Node::new("textbox")
        };
        let node = found.as_ref().and_then(|found| found.node());
        [node, Some(&named)]
            .into_iter()
            .flatten()
            .any(|node| words::field(Some(node), false) == Field::Secret)
    };
    let steps = steps.as_array().into_iter().flatten();
    steps.filter(|step| step["type"].is_string()).any(is_secret)
}

pub(super) fn is_kept_by_the_seat(act: &Act) -> bool {
    match act {
        Act::Open(_) | Act::Tap(_) | Act::Type { .. } | Act::Press(_) | Act::Swipe { .. } => true,
        Act::Wait(_) | Act::WaitFor(_) | Act::Note(_) | Act::Check { .. } => false,
    }
}
