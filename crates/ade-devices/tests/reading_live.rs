#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread::{self, sleep};
use std::time::{Duration, Instant};

use ade_devices::android::Sdk;
use ade_devices::ios::{SCREEN_FLAG, Simctl, serve_screen};
use ade_devices::live::Pace;
use ade_devices::{Device, Program, find_program};

const TIMES: usize = 20;
const SETTLE: Duration = Duration::from_secs(4);
const TICKETS: &str = "<h1>Ferry tickets</h1><p><label>Passenger <input></label></p>\
    <button>Add a ticket</button><p>No tickets yet</p><button disabled>Pay</button>";

struct Read20 {
    first: Duration,
    times: Vec<Duration>,
    names: Vec<String>,
}

fn page(path: &str) -> String {
    let body = if path.contains("long") {
        let rows: String = (0..200)
            .map(|row| format!("<li><a href='#{row}'>Order {row}</a> <button>Open {row}</button>"))
            .collect();
        format!("<h1>Orders</h1><input placeholder='Search orders'><ul>{rows}</ul>")
    } else {
        TICKETS.to_owned()
    };
    format!(
        "<!doctype html><meta charset=utf-8><meta name=viewport \
         content='width=device-width'><title>Usta</title>{body}"
    )
}

fn served() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut asked = [0; 2048];
            let read = stream.read(&mut asked).unwrap_or(0);
            let page = page(&String::from_utf8_lossy(&asked[..read]));
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nConnection: close\r\n\
                 Content-Length: {}\r\n\r\n{page}",
                page.len()
            );
        }
    });
    port
}

fn names_in(outline: &str) -> Vec<String> {
    let without_reference = |line: &str| {
        line.rsplit_once(" [")
            .map_or(line, |(said, _)| said)
            .trim()
            .to_owned()
    };
    outline.lines().map(without_reference).collect()
}

fn read(mut device: Box<dyn Device>) -> Read20 {
    let begun = Instant::now();
    device.tree().unwrap();
    let first = begun.elapsed();
    let mut names = Vec::new();
    let times = (0..TIMES)
        .map(|_| {
            let begun = Instant::now();
            let tree = device.tree().unwrap();
            let took = begun.elapsed();
            names = names_in(&tree.outline());
            took
        })
        .collect();
    Read20 {
        first,
        times,
        names,
    }
}

fn load() -> f64 {
    let mut load = [0.0];
    unsafe { libc::getloadavg(load.as_mut_ptr(), 1) };
    load[0]
}

fn row(screen: &str, way: &str, read: &Read20) {
    let mut sorted = read.times.clone();
    sorted.sort_unstable();
    println!(
        "| {screen} | {way} | {} | {} | {} | {} | {:.0} |",
        read.first.as_millis(),
        sorted[TIMES / 2].as_millis(),
        sorted[TIMES * 95 / 100 - 1].as_millis(),
        read.names.len(),
        load()
    );
}

fn compared(screen: &str, before: &Read20, after: &Read20) {
    let lost: Vec<&String> = before
        .names
        .iter()
        .filter(|name| !after.names.contains(name))
        .collect();
    let new: Vec<&String> = after
        .names
        .iter()
        .filter(|name| !before.names.contains(name))
        .collect();
    if !(lost.is_empty() && new.is_empty()) {
        println!("  {screen}: only before {lost:?}, only after {new:?}");
    }
}

fn watched(device: impl Device + 'static) -> Box<dyn Device> {
    let live = device.live().unwrap();
    live.pace(Pace::Full);
    let begun = Instant::now();
    while live.pictures().borrow().is_none() && begun.elapsed() < SETTLE {
        sleep(Duration::from_millis(10));
    }
    Box::new(device)
}

fn table(
    screens: &[(&str, String)],
    old: impl Fn() -> Box<dyn Device>,
    new: impl Fn() -> Box<dyn Device>,
) {
    println!("| screen | way | first, ms | median | p95 | elements | load |");
    for (screen, target) in screens {
        old().open(target).unwrap();
        sleep(SETTLE);
        let before = read(old());
        row(screen, "before", &before);
        let after = read(new());
        row(screen, "after", &after);
        compared(screen, &before, &after);
    }
}

fn android() {
    let adb = find_program(
        "adb",
        &[std::env::home_dir()
            .unwrap()
            .join("Library/Android/sdk/platform-tools")],
    );
    let slow = Sdk::with(Program::at(adb.unwrap()), None);
    let fast = Sdk::locate().unwrap();
    let serial = fast.running().unwrap().remove(0).serial;
    let port = served();
    let screens = [
        (
            "Settings",
            "com.android.settings/.homepage.SettingsHomepageActivity".to_owned(),
        ),
        (
            "All apps",
            "com.android.settings/.Settings$ManageApplicationsActivity".to_owned(),
        ),
        ("Web page", format!("http://10.0.2.2:{port}/tickets")),
        ("Long web list", format!("http://10.0.2.2:{port}/long")),
    ];
    table(
        &screens,
        || Box::new(slow.attach(&serial).unwrap()),
        || Box::new(fast.attach(&serial).unwrap()),
    );
}

fn ios() {
    let program = |name: &str| Program::at(find_program(name, &[]).unwrap());
    let slow = Simctl::with(program("xcrun").with(&["simctl"]), Some(program("axe")));
    let fast = Simctl::locate().unwrap();
    let known = fast.simulators().unwrap();
    let udid = known.into_iter().find(|one| one.booted).unwrap().udid;
    let port = served();
    let screens = [
        ("Settings", "com.apple.Preferences".to_owned()),
        ("Photos", "com.apple.mobileslideshow".to_owned()),
        ("Web page", format!("http://127.0.0.1:{port}/tickets")),
        ("Long web list", format!("http://127.0.0.1:{port}/long")),
    ];
    table(
        &screens,
        || Box::new(slow.attach(&udid).unwrap()),
        || watched(fast.attach(&udid).unwrap()),
    );
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let is_asked = words.contains(&"--ignored");
    match words.as_slice() {
        [SCREEN_FLAG, udid, port] => {
            if let Err(error) = serve_screen(udid, port) {
                eprintln!("{error}");
                std::process::exit(1);
            }
        }
        ["android", ..] if is_asked => android(),
        ["ios", ..] if is_asked => ios(),
        _ => println!(
            "test how_long_a_reading_takes ... ignored, needs a running emulator or simulator: \
             cargo test -p ade-devices --test reading_live -- android --ignored"
        ),
    }
}
