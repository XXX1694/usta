use std::sync::Arc;

use ade_devices::Device;

use super::acting::{Manners, let_through};
use super::bench::{Bench, Choice, Work};
use super::handle::advice;
use super::machine::WEB;
use crate::gatekeeper::{Gatekeeper, Phase};
use crate::reply::Reply;

const RUN_DROPPED: &str = " The verification run was dropped because the tools now act on \
                           another device: begin again with verify_begin.";

const CLOSED: &str = "This session was closed while the device started.";

pub(super) fn list(bench: &Bench) -> Reply {
    let mut lines: Vec<String> = bench
        .machine
        .list()
        .iter()
        .map(|listed| listed.line())
        .collect();
    let work = bench.work();
    let active = work.active.as_deref().filter(|_| work.screens.len() > 1);
    let started: Vec<String> = work
        .screens
        .iter()
        .map(|screen| {
            let mark = if Some(screen.id.as_str()) == active {
                " (the tools act on this one)"
            } else {
                ""
            };
            format!("{} {}{mark}", screen.platform, screen.label)
        })
        .collect();
    lines.push(if started.is_empty() {
        "Started now: nothing".to_owned()
    } else {
        format!("Started now: {}", started.join(", "))
    });
    Reply::ok(lines.join("\n"))
}

pub(super) fn start(bench: &Arc<Bench>, id: &str) -> Result<Reply, String> {
    if let Some(reply) = already_running(bench, id)? {
        return Ok(reply);
    }
    let device = bench.bring(id)?;
    let mut work = bench.work();
    if !bench.is_open() {
        drop(work);
        bench.send_away(device);
        return Err(CLOSED.to_owned());
    }
    let same = work
        .screens
        .iter()
        .find(|screen| screen.id == id || is_the_same(screen.device().as_ref(), device.as_ref()))
        .map(|screen| screen.id.clone());
    if let Some(same) = same {
        let run_dropped = switch(bench, &mut work, &same);
        drop(work);
        bench.send_away(device);
        return Ok(Reply::ok(said(already(id), run_dropped)));
    }
    let platform = device.platform();
    let run_dropped = work.active.is_some() && drop_run(&mut work);
    bench.attach(&mut work, id, device);
    drop(work);
    bench.step(platform, "device_start", id, None);
    let text = format!(
        "Started {id}. Open something with open_app, then read it with get_accessibility_tree."
    );
    Ok(Reply::ok(said(text, run_dropped)))
}

fn already_running(bench: &Bench, id: &str) -> Result<Option<Reply>, String> {
    let mut work = bench.work();
    let Some(screen) = work.find(id).map(Arc::clone) else {
        return Ok(None);
    };
    if !screen.device().crashed() {
        let run_dropped = switch(bench, &mut work, id);
        return Ok(Some(Reply::ok(said(already(id), run_dropped))));
    }
    bench
        .detach(&mut work, id)
        .map(|_| None)
        .map_err(|error| error.to_string())
}

fn switch(bench: &Bench, work: &mut Work, id: &str) -> bool {
    let moved = work.active.as_deref() != Some(id);
    let run_dropped = moved && drop_run(work);
    bench.choose(work, id);
    run_dropped
}

fn drop_run(work: &mut Work) -> bool {
    if work.gate.phase() == Phase::Idle {
        return false;
    }
    work.gate = Gatekeeper::default();
    true
}

fn said(mut text: String, run_dropped: bool) -> String {
    if run_dropped {
        text.push_str(RUN_DROPPED);
    }
    text
}

fn already(id: &str) -> String {
    format!(
        "{id} is already started; the tools act on it now. For a fresh one, call device_stop \
         first."
    )
}

pub(super) fn is_the_same(attached: &dyn Device, wanted: &dyn Device) -> bool {
    let same_screen = attached.platform() != WEB
        && attached.platform() == wanted.platform()
        && attached.label() == wanted.label();
    same_screen && (attached.lent() || !wanted.lent())
}

pub(super) fn stop(bench: &Bench, wanted: Option<&str>) -> Result<Reply, String> {
    let chosen = bench.work().chosen(wanted).map(Arc::clone);
    let screen = match chosen {
        Ok(screen) => screen,
        Err(Choice::Nothing) => return Ok(Reply::ok("No device was started.")),
        Err(choice) => return Err(advice(choice)),
    };
    let_through(&screen, Manners::BeginsAnew)?;
    let mut work = bench.work();
    let was_active = work.active.as_deref() == Some(screen.id.as_str());
    let run_dropped = was_active && drop_run(&mut work);
    let gone = bench.taken_out(&mut work, &screen.id);
    let left = work.active().map(|screen| screen.id.clone());
    drop(work);
    if let Some(gone) = gone {
        gone.stop().map_err(|error| error.to_string())?;
    }
    bench.step(screen.platform, "device_stop", &screen.id, None);
    let text = match left {
        Some(left) if was_active => format!("Stopped. The tools act on {left} now."),
        _ => "Stopped.".to_owned(),
    };
    Ok(Reply::ok(said(text, run_dropped)))
}
