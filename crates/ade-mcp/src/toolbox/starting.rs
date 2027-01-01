use std::sync::{Arc, MutexGuard};

use super::acting::{Manners, let_through};
use super::bench::{Bench, Choice, Work};
use super::handle::advice;
use super::machine::WEB;
use super::screen::Screen;
use crate::gatekeeper::{Gatekeeper, Phase};
use crate::reply::Reply;

const RUN_DROPPED: &str = " The verification run was dropped because the tools now act on \
                           another device: begin again with verify_begin.";

pub(super) const ONLY_SHOWN: &str = "The screen of an iPhone stands in Preview for the person alone. It \
                          cannot be started, read or touched: use device_run, device_install and \
                          device_logs.";

const CLOSED: &str = "This session was closed while the device started.";

pub(super) fn list(bench: &Bench) -> Reply {
    let listed = bench.machine.list_for(Some(bench.session));
    bench.names.learn(&listed);
    let mut lines: Vec<String> = listed.iter().map(|listed| listed.line()).collect();
    let work = bench.work();
    let active = work.active.as_deref().filter(|_| work.screens.len() > 1);
    let started: Vec<String> = work
        .screens
        .iter()
        .filter(|screen| !screen.is_only_shown)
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
    let screen = bench.bring(id)?;
    if screen.is_only_shown {
        bench.send_away(&screen);
        return Err(ONLY_SHOWN.to_owned());
    }
    let (mut work, same) = beside(bench, &screen);
    if !bench.is_open() {
        drop(work);
        bench.send_away(&screen);
        return Err(CLOSED.to_owned());
    }
    if let Some(same) = same {
        let run_dropped = switch(bench, &mut work, &same);
        drop(work);
        bench.send_away(&screen);
        return Ok(Reply::ok(said(already(id), run_dropped)));
    }
    let (platform, name) = (screen.platform, spoken(&screen));
    let run_dropped = work.active.is_some() && drop_run(&mut work);
    bench.attach(&mut work, screen);
    drop(work);
    bench.step(platform, "device_start", &name, None);
    let text = format!(
        "Started {id}. Open something with open_app, then read it with get_accessibility_tree."
    );
    Ok(Reply::ok(said(text, run_dropped)))
}

fn spoken(screen: &Screen) -> String {
    if screen.platform == WEB {
        WEB.to_owned()
    } else {
        screen.name()
    }
}

fn beside<'a>(bench: &'a Bench, newcomer: &Screen) -> (MutexGuard<'a, Work>, Option<String>) {
    let mut others: Vec<Arc<Screen>> = Vec::new();
    loop {
        let work = bench.work();
        if work.find(&newcomer.id).is_some() {
            return (work, Some(newcomer.id.clone()));
        }
        let is_known = |screen: &Arc<Screen>| others.iter().any(|it| Arc::ptr_eq(it, screen));
        let mut alike = work.screens.iter().filter(|it| it.is_named_like(newcomer));
        let Some(alike) = alike.find(|it| !is_known(it)).map(Arc::clone) else {
            return (work, None);
        };
        drop(work);
        let is_the_same = alike.is_the_same(newcomer.device().as_ref());
        let work = bench.work();
        if is_the_same && work.find(&alike.id).is_some() {
            return (work, Some(alike.id.clone()));
        }
        others.push(alike);
    }
}

fn already_running(bench: &Bench, id: &str) -> Result<Option<Reply>, String> {
    let known = bench.work().find(id).map(Arc::clone);
    let Some(screen) = known else {
        return Ok(None);
    };
    if screen.is_only_shown {
        return Err(ONLY_SHOWN.to_owned());
    }
    if screen.device().crashed() {
        let gone = bench.let_go(id);
        return gone.map(|()| None).map_err(|error| error.to_string());
    }
    let mut work = bench.work();
    if work.find(id).is_none() {
        return Ok(None);
    }
    let run_dropped = switch(bench, &mut work, id);
    Ok(Some(Reply::ok(said(already(id), run_dropped))))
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
    bench.step(screen.platform, "device_stop", &spoken(&screen), None);
    let text = match left {
        Some(left) if was_active => format!("Stopped. The tools act on {left} now."),
        _ => "Stopped.".to_owned(),
    };
    Ok(Reply::ok(said(text, run_dropped)))
}
