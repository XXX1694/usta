#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use ade_devices::web::{WebDevice, locate};
use ade_devices::{Device, FrameFormat, Key, Loans, Target};

static ONE_BROWSER: Mutex<()> = Mutex::new(());

const PAGE: &str = include_str!("fixtures/tip-calculator.html");
const PNG: [u8; 4] = [0x89, b'P', b'N', b'G'];
const JPEG: [u8; 3] = [0xff, 0xd8, 0xff];

fn site() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut request = [0_u8; 2048];
            let read = stream.read(&mut request).unwrap_or_default();
            let asked = String::from_utf8_lossy(&request[..read]).into_owned();
            let (status, body) = if asked.starts_with("GET / ") {
                ("200 OK", PAGE)
            } else {
                ("404 Not Found", "nothing here")
            };
            let answer = format!(
                "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(answer.as_bytes());
        }
    });
    port
}

fn reference(outline: &str, line_with: &str) -> String {
    let line = outline
        .lines()
        .find(|line| line.contains(line_with))
        .unwrap_or_else(|| panic!("{line_with} is not in\n{outline}"));
    let from = line.rfind('[').unwrap() + 1;
    line[from..line.len() - 1].to_owned()
}

#[test]
fn a_real_browser_is_driven_through_its_accessibility_tree() {
    let Ok(program) = locate() else {
        eprintln!("skipped: no Chrome on this machine");
        return;
    };
    let _alone = ONE_BROWSER.lock().unwrap_or_else(PoisonError::into_inner);
    let port = site();
    let mut device = WebDevice::launch(&program).unwrap();

    device.open(&format!("127.0.0.1:{port}")).unwrap();
    let before = device.tree().unwrap().outline();
    assert!(before.starts_with("- page \"Tip calculator\""), "{before}");
    assert!(
        before.contains("- text \"Enter a bill amount\""),
        "{before}"
    );

    device
        .type_text("80", Some(&reference(&before, "textbox \"Bill amount\"")))
        .unwrap();
    device
        .tap(&Target::Element(reference(
            &before,
            "checkbox \"Round up\"",
        )))
        .unwrap();
    device
        .tap(&Target::Element(reference(&before, "button \"Calculate\"")))
        .unwrap();
    let after = device.tree().unwrap().outline();
    assert!(after.contains("- text \"Total: 92.00\""), "{after}");
    assert!(after.contains("checkbox \"Round up\" (checked)"), "{after}");
    assert!(
        after.contains("textbox \"Bill amount\" value=\"80\""),
        "{after}"
    );

    assert!(device.screenshot().unwrap().bytes.starts_with(&PNG));
    let mut frame = None;
    for _ in 0..100 {
        frame = device.frame().unwrap();
        if frame.is_some() {
            break;
        }
        thread::sleep(Duration::from_millis(30));
    }
    let frame = frame.expect("a frame of the page");
    assert_eq!(frame.format, FrameFormat::Jpeg);
    assert!(frame.bytes.starts_with(&JPEG));
    device.rest();

    assert!(device.problems().is_empty());
    device
        .tap(&Target::Element(reference(
            &after,
            "link \"About this calculator\"",
        )))
        .unwrap();
    thread::sleep(Duration::from_millis(400));
    let problems = device.problems();
    assert!(
        problems.iter().any(
            |problem| problem.starts_with("http 404: GET http://127.0.0.1:")
                && problem.ends_with("/about.html")
        ),
        "{problems:?}"
    );
    device.key(Key::Back).unwrap();
    let back = device.tree().unwrap().outline();
    assert!(back.contains("button \"Calculate\""), "{back}");

    assert!(!device.crashed());
    device.stop().unwrap();
    assert!(device.crashed());
}

fn profiles() -> Vec<PathBuf> {
    std::fs::read_dir(std::env::temp_dir())
        .unwrap()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .is_some_and(|name| name.to_string_lossy().starts_with("usta-chrome-"))
        })
        .collect()
}

#[test]
fn a_browser_is_ended_and_its_profile_removed_when_the_loans_are_called_in() {
    let Ok(program) = locate() else {
        eprintln!("skipped: no Chrome on this machine");
        return;
    };
    let _alone = ONE_BROWSER.lock().unwrap_or_else(PoisonError::into_inner);
    let before = profiles();
    let loans = Loans::default();
    let mut device = WebDevice::launch_lending(&program, &loans).unwrap();
    let ours: Vec<PathBuf> = profiles()
        .into_iter()
        .filter(|profile| !before.contains(profile))
        .collect();
    assert_eq!(ours.len(), 1, "{ours:?}");
    assert_eq!(loans.outstanding(), 1);

    loans.call_in();

    assert!(!ours[0].exists(), "the profile was left behind");
    assert!(device.tree().is_err());
    assert_eq!(loans.outstanding(), 0);
}
