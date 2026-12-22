use std::collections::HashMap;
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use ade_devices::live::{Live, Pace};
use ade_mcp::{Machine, ThisMac};

use crate::page;

const WATCHED: Duration = Duration::from_secs(12);
const WARM: Duration = Duration::from_secs(8);
const BETWEEN_LOOKS: Duration = Duration::from_millis(250);

struct Lane {
    name: String,
    pictures: Arc<AtomicUsize>,
    looks: Arc<AtomicUsize>,
    over: Arc<AtomicBool>,
    working: Vec<JoinHandle<()>>,
}

fn counting(live: &Live, pictures: Arc<AtomicUsize>, over: Arc<AtomicBool>) -> JoinHandle<()> {
    live.pace(Pace::Full);
    let live = live.clone();
    thread::spawn(move || {
        let mut newest = live.pictures();
        let mut last = 0;
        while !over.load(Ordering::SeqCst) {
            if newest.has_changed().unwrap_or(false) {
                let number = newest
                    .borrow_and_update()
                    .as_ref()
                    .map_or(0, |it| it.number);
                if number != last {
                    last = number;
                    pictures.fetch_add(1, Ordering::Relaxed);
                }
            }
            thread::sleep(Duration::from_millis(1));
        }
    })
}

impl Lane {
    fn on(mac: &ThisMac, id: &str, address: &str) -> Self {
        let mut device = mac.start(id).unwrap();
        device.open(address).unwrap();
        let [pictures, looks]: [Arc<AtomicUsize>; 2] = Default::default();
        let over: Arc<AtomicBool> = Arc::default();
        let watching = device
            .live()
            .map(|live| counting(&live, Arc::clone(&pictures), Arc::clone(&over)));
        let (looked, ended) = (Arc::clone(&looks), Arc::clone(&over));
        let reading = thread::spawn(move || {
            while !ended.load(Ordering::SeqCst) {
                if device.tree().is_ok() {
                    looked.fetch_add(1, Ordering::Relaxed);
                }
                thread::sleep(BETWEEN_LOOKS);
            }
            device.stop().unwrap();
        });
        Self {
            name: id.to_owned(),
            pictures,
            looks,
            over,
            working: watching.into_iter().chain([reading]).collect(),
        }
    }

    fn end(self) {
        self.over.store(true, Ordering::SeqCst);
        for working in self.working {
            working.join().unwrap();
        }
    }
}

struct Process {
    parent: u32,
    seconds: f64,
    command: String,
}

fn said(program: &str, words: &[&str]) -> String {
    let output = Command::new(program).args(words).output().unwrap();
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn seconds(time: &str) -> f64 {
    time.split(':').fold(0.0, |sum, part| {
        sum * 60.0 + part.parse::<f64>().unwrap_or(0.0)
    })
}

fn processes() -> HashMap<u32, Process> {
    said("ps", &["-axo", "pid=,ppid=,time=,command="])
        .lines()
        .filter_map(|line| {
            let mut words = line.split_whitespace();
            let (pid, parent) = (words.next()?.parse().ok()?, words.next()?.parse().ok()?);
            let seconds = seconds(words.next()?);
            let command = words.collect::<Vec<_>>().join(" ");
            Some((
                pid,
                Process {
                    parent,
                    seconds,
                    command,
                },
            ))
        })
        .collect()
}

fn family_of(pid: u32, all: &HashMap<u32, Process>) -> &'static str {
    let known = |process: &Process| {
        let command = process.command.as_str();
        if command.contains("/qemu-system") {
            Some("emulator")
        } else if command.contains("CoreSimulator") || command.contains("launchd_sim") {
            Some("simulator")
        } else {
            None
        }
    };
    let (me, mut at, mut family) = (std::process::id(), pid, None);
    for _ in 0..12 {
        let Some(process) = all.get(&at) else { break };
        family = family.or(known(process));
        if family.is_some() {
            break;
        }
        if at == me {
            return "usta";
        }
        if process.parent == me && process.command.to_lowercase().contains("chrome") {
            return "web";
        }
        at = process.parent;
    }
    family.unwrap_or("other")
}

fn footprint(pids: &[u32]) -> f64 {
    let mut words = vec!["--noCategories".to_owned()];
    words.extend(pids.iter().map(ToString::to_string));
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let megabytes = |line: &str| {
        let (_, figure) = line.trim().split_once("phys_footprint: ")?;
        let (number, unit) = figure.split_once(' ')?;
        let scale = match unit {
            "GB" => 1024.0,
            "MB" => 1.0,
            "KB" => 1.0 / 1024.0,
            _ => 0.0,
        };
        Some(number.parse::<f64>().ok()? * scale)
    };
    said("footprint", &words)
        .lines()
        .filter_map(megabytes)
        .sum()
}

fn measured(what: &str, lanes: &[Lane]) {
    thread::sleep(WARM);
    let (before, begun) = (processes(), Instant::now());
    let counted = |lane: &Lane| {
        (
            lane.pictures.load(Ordering::Relaxed),
            lane.looks.load(Ordering::Relaxed),
        )
    };
    let first: Vec<_> = lanes.iter().map(counted).collect();
    thread::sleep(WATCHED);
    let took = begun.elapsed().as_secs_f64();
    let rates: Vec<String> = lanes
        .iter()
        .zip(first)
        .map(|(lane, (pictures, looks))| {
            let (now, read) = counted(lane);
            let short: String = lane.name.chars().take(7).collect();
            format!(
                "{short} {:.0}/{:.1}",
                (now - pictures) as f64 / took,
                (read - looks) as f64 / took
            )
        })
        .collect();
    let after = processes();
    println!("=== {what}");
    println!("    pictures/s and trees/s: {}", rates.join(", "));
    for family in ["web", "simulator", "emulator", "usta", "other"] {
        let pids: Vec<u32> = after
            .keys()
            .copied()
            .filter(|pid| family_of(*pid, &after) == family)
            .collect();
        let spent: f64 = pids
            .iter()
            .map(|pid| {
                let was = before.get(pid).map_or(0.0, |process| process.seconds);
                (after[pid].seconds - was).max(0.0)
            })
            .sum();
        let memory = if family == "other" || pids.is_empty() {
            String::new()
        } else {
            format!(", {:.0} MB in {} processes", footprint(&pids), pids.len())
        };
        println!("    {family}: {:.2} cores{memory}", spent / took);
    }
    let free = said("memory_pressure", &["-Q"]);
    let free = free.lines().last().unwrap_or_default().to_owned();
    let level = said("sysctl", &["-n", "kern.memorystatus_vm_pressure_level"]);
    println!("    {free}, pressure level {}", level.trim());
}

pub fn one_more(udid: Option<&str>, avd: Option<&str>, pages: usize) {
    let port = page::serve();
    let here = format!("http://127.0.0.1:{port}/?sail");
    let mac = ThisMac::default();
    let mut lanes = Vec::new();
    measured("nothing runs", &lanes);
    for page in 1..=pages {
        lanes.push(Lane::on(&mac, "web", &here));
        if page <= 2 || page % 2 == 0 {
            measured(&format!("{page} web pages"), &lanes);
        }
    }
    for page in lanes.split_off(1) {
        page.end();
    }
    measured("back to 1 web page", &lanes);
    if let Some(udid) = udid {
        lanes.push(Lane::on(&mac, &format!("ios:{udid}"), &here));
        measured("1 web page and the simulator", &lanes);
    }
    if let Some(avd) = avd {
        let there = format!("http://10.0.2.2:{port}/?sail");
        lanes.push(Lane::on(&mac, &format!("android:{avd}"), &there));
        measured("the same and the emulator", &lanes);
    }
    for _ in 1..4 {
        lanes.push(Lane::on(&mac, "web", &here));
    }
    measured("the same and 3 more web pages", &lanes);
    for lane in lanes {
        lane.end();
    }
    if let Some(udid) = udid {
        let _ = said("xcrun", &["simctl", "shutdown", udid]);
    }
}
