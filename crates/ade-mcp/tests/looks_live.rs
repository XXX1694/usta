#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, sleep};
use std::time::{Duration, Instant};

use ade_board::{Pair, RunIs, RunState, Stands, accept, pairs, side_by_side};
use ade_core::{EventBus, SessionId};
use ade_devices::ios::{SCREEN_FLAG, serve_screen};
use ade_mcp::{Asked, Toolbox};
use serde_json::{Value, json};

const TIMES: usize = 10;
const PATIENCE: Duration = Duration::from_secs(600);
const LOOKS_EVERY: Duration = Duration::from_millis(300);
const SHOTS: &str = "USTA_SHOTS";
const BRANCH: &str = "main";
const RED: &str = "#c81e1e";
const BLUE: &str = "#1e3cc8";
const COVER: [u8; 3] = [128, 128, 128];

fn page(colour: &str) -> String {
    format!(
        "<!doctype html><meta charset=utf-8><meta name=viewport \
         content='width=device-width, initial-scale=1'><title>Ferry</title><style>\
         body{{margin:16px;font:18px sans-serif;background:#fff}}\
         input{{display:block;width:220px;height:36px;margin:8px 0 20px;font-size:18px}}\
         button{{width:220px;height:64px;border:0;color:#fff;background:{colour};\
         font-size:20px}}</style><h1>Ferry tickets</h1>\
         <label>Password<input type=password value=hunter2></label>\
         <button>Pay now</button><p>Two tickets to the island</p>"
    )
}

fn served(is_blue: Arc<AtomicBool>) -> u16 {
    let listener = TcpListener::bind("0.0.0.0:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut asked = [0; 2048];
            let _ = stream.read(&mut asked);
            let colour = if is_blue.load(Ordering::SeqCst) {
                BLUE
            } else {
                RED
            };
            let page = page(colour);
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nCache-Control: no-store\r\n\
                 Connection: close\r\nContent-Length: {}\r\n\r\n{page}",
                page.len()
            );
        }
    });
    port
}

struct Bench {
    toolbox: Toolbox,
    session: SessionId,
    device: String,
    accepted: PathBuf,
    platform: String,
}

impl Bench {
    fn call(&self, tool: &str, arguments: Value) -> String {
        let reply = self.toolbox.answer_now(&Asked {
            session: self.session,
            tool: tool.to_owned(),
            arguments,
            tool_use: None,
        });
        assert!(!reply.failed, "{tool}: {}", reply.text);
        reply.text
    }

    fn run(&self) -> RunState {
        let order = json!({ "name": "pay", "devices": [self.device] });
        let started = self.call("scenario_run", order);
        let id = started.split_whitespace().nth(2).unwrap().to_owned();
        let begun = Instant::now();
        loop {
            let state = self.toolbox.board().state().borrow().clone();
            let run = state.run(&id).unwrap();
            if run.is != RunIs::Going {
                assert_eq!(run.is, RunIs::Passed, "{}: {run:#?}", self.platform);
                return run.as_ref().clone();
            }
            assert!(begun.elapsed() < PATIENCE, "{run:#?}");
            sleep(LOOKS_EVERY);
        }
    }

    fn only_pair(&self, run: &RunState) -> Pair {
        let mut pairs = pairs(run, &self.accepted, BRANCH);
        assert_eq!(pairs.len(), 1, "one screen: {pairs:?}");
        pairs.remove(0)
    }

    fn keeps(&self, name: &str, pair: &Pair) {
        let Some(folder) = std::env::var_os(SHOTS).map(PathBuf::from) else {
            return;
        };
        std::fs::create_dir_all(&folder).unwrap();
        let read = |file: &Path| image::open(file).unwrap().into_rgb8();
        let raw = |when: &str| folder.join(format!("raw-{}-{name}-{when}.png", self.platform));
        std::fs::copy(&pair.after.file, raw("after")).unwrap();
        if let Some(before) = &pair.before {
            std::fs::copy(&before.file, raw("before")).unwrap();
        }
        let before = pair.before.as_ref().map(|look| read(&look.file));
        let places = match &pair.stands {
            Stands::Changed(places) => places.clone(),
            _ => Vec::new(),
        };
        let both = side_by_side(before.as_ref(), &read(&pair.after.file), &places);
        both.save(folder.join(format!("looks-{}-{name}.png", self.platform)))
            .unwrap();
    }
}

fn reached_through_the_cable(device: &str, port: u16) {
    let serial = device.trim_start_matches("android:");
    let port = format!("tcp:{port}");
    let mut adb = std::process::Command::new("adb");
    let done = adb.args(["-s", serial, "reverse", &port, &port]).status();
    assert!(done.unwrap().success(), "adb reverse {port}");
}

fn scenario(address: &str) -> String {
    format!(
        "version = 1\nname = \"Pay\"\nabout = \"The button is there\"\n\n[apps]\n\
         ios = \"{address}\"\nandroid = \"{address}\"\nweb = \"{address}\"\n\n[[steps]]\n\
         check = \"The button is there\"\nthere = {{ name = \"Pay now\" }}\n"
    )
}

fn nothing_ten_times_and_then_the_button(platform: &str, device: &str) {
    let (home, project) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let is_blue = Arc::new(AtomicBool::new(false));
    let port = served(Arc::clone(&is_blue));
    if platform == "android" {
        reached_through_the_cable(device, port);
    }
    let scenarios = project.path().join(".ade/scenarios");
    std::fs::create_dir_all(&scenarios).unwrap();
    let text = scenario(&format!("http://127.0.0.1:{port}/"));
    std::fs::write(scenarios.join("pay.toml"), text).unwrap();
    let toolbox = Toolbox::new(EventBus::new(1024), home.path());
    let session = SessionId::new();
    toolbox.works_in(session, project.path());
    toolbox.board().keep_looks(true);
    let bench = Bench {
        toolbox,
        session,
        device: device.to_owned(),
        accepted: home.path().join("looks"),
        platform: platform.to_owned(),
    };
    if platform != "web" {
        bench.call("device_start", json!({ "device": device }));
    }

    let first = bench.run();
    let pair = bench.only_pair(&first);
    assert_eq!(pair.stands, Stands::First);
    let picture = image::open(&pair.after.file).unwrap().into_rgb8();
    let covered = picture.pixels().filter(|pixel| pixel.0 == COVER).count();
    assert!(covered > 220 * 36 / 2, "{platform}: the password is seen");
    println!(
        "{platform}: mood {:?}, moves {:?}",
        pair.after.mood, pair.after.moves
    );
    accept(&first, &pair, &bench.accepted, BRANCH).unwrap();

    let mut seen = Vec::new();
    for time in 1..=TIMES {
        let begun = Instant::now();
        let pair = bench.only_pair(&bench.run());
        println!(
            "{platform}: run {time} in {} ms, {:?}",
            begun.elapsed().as_millis(),
            pair.stands
        );
        if pair.stands != Stands::Same {
            bench.keeps(&format!("run-{time}"), &pair);
        }
        seen.push(pair.stands);
    }
    assert!(
        seen.iter().all(|it| *it == Stands::Same),
        "{platform}: {seen:?}"
    );

    is_blue.store(true, Ordering::SeqCst);
    let pair = bench.only_pair(&bench.run());
    bench.keeps("changed", &pair);
    let Stands::Changed(places) = &pair.stands else {
        panic!("{platform}: {:?}", pair.stands);
    };
    println!("{platform}: changed {places:?} of {:?}", pair.after.size);
    assert_eq!(places.len(), 1, "{platform}: only the button");
    let (wide, tall) = (places[0].width() as f32, places[0].height() as f32);
    let shape = wide / tall;
    assert!((shape - 220.0 / 64.0).abs() < 0.25, "{platform}: {shape}");
    bench.toolbox.close_all();
    println!("{platform}: works");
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
        ["web", ..] if is_asked => nothing_ten_times_and_then_the_button("web", "web"),
        [platform @ ("ios" | "android"), device, ..] if is_asked => {
            nothing_ten_times_and_then_the_button(platform, device);
        }
        _ => println!(
            "test only_what_changed_is_framed ... ignored, needs a real device: \
             cargo test -p ade-mcp --test looks_live -- web --ignored, or \
             -- ios ios:<udid> --ignored"
        ),
    }
}
