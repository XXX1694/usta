use std::sync::Arc;

use ade_bridge::Asked;
use serde_json::Value;

use super::acting::pick;
use super::acts::{Deed, Draft, Look};
use super::bench::Bench;
use super::board::claim_in;
use super::handle::{advice, needed, platform, shortened, word};
use super::{picture, words};
use crate::gatekeeper::{Phase, Reason, Signal};
use crate::reply::Reply;

const SCALED: &str = " The picture is scaled down: act on elements by their reference, not by \
                      coordinates read from it.";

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

pub(super) fn begin(bench: &Bench, arguments: &Value, name: &str) -> Result<Reply, String> {
    if let Some(wanted) = word(arguments, "device") {
        let mut work = bench.work();
        let id = work.chosen(Some(wanted)).map_err(advice)?.id.clone();
        bench.choose(&mut work, &id);
    }
    let _ = bench.work().gate.signal(Signal::Begin);
    bench.step(platform(bench), "verify_begin", name, None);
    bench.tape.begun(bench, name);
    Ok(Reply::ok(
        "The run is open. Read the screen with get_accessibility_tree, report each check with \
         verify_check, then call verify_finish.",
    ))
}

pub(super) fn check(bench: &Bench, asked: &Asked) -> Result<Reply, String> {
    let arguments = &asked.arguments;
    let name = needed(arguments, "name")?;
    let passed = arguments["passed"]
        .as_bool()
        .ok_or("The argument passed is missing: true or false.")?;
    let screen = bench.work().active().map(Arc::clone);
    let said = format!("{name} {}", word(arguments, "detail").unwrap_or_default());
    let claim = claim_in(arguments, screen.as_deref(), &said)?;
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
    if let Some(screen) = screen {
        bench.tape.checked(&screen, name, passed, claim);
    }
    Ok(Reply::ok(match (passed, left) {
        (true, _) => "Recorded as passed.".to_owned(),
        (false, 0) => "Recorded as failed. No failure capture is left in this run.".to_owned(),
        (false, left) => format!(
            "Recorded as failed. One device_screenshot with the reason failure_capture is \
             allowed now ({left} left in this run)."
        ),
    }))
}

pub(super) fn finish(bench: &Bench, asked: &Asked) -> Result<Reply, String> {
    let (phase, passed, failed) = {
        let mut work = bench.work();
        work.gate
            .signal(Signal::Finish)
            .map_err(|refusal| refusal.advice())?;
        (work.gate.phase(), work.gate.passed(), work.gate.failed())
    };
    let counts = format!("{passed} passed, {failed} failed");
    bench.step(platform(bench), "verify_finish", &counts, None);
    bench.tape.finished(bench);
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

pub(super) fn screenshot(bench: &Bench, asked: &Asked, reason: &str) -> Result<Reply, String> {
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
        deed: Deed::Look(Look::Picture),
        area: None,
        words: Look::Picture.words().to_owned(),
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
