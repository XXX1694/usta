#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use ade_devices::ios::{Boots, Simctl};
use ade_devices::{Loans, Program};
use support::{Fake, Stage, Turn, fails, says, stalls};

const UDID: &str = "0A1B2C3D-2222-4AAA-8BBB-000000000002";
const LIST: &str = "simctl list devices --json";
const OURS: &str = "2026-12-22T12:21:40Z";
const LATER: &str = "2026-12-22T15:02:11Z";
const ALREADY_BOOTED: &str = "Unable to boot device in current state: Booted\n";
const BOOTING: &str = "Unable to boot device in current state: Booting\n";
const GENEROUS: Duration = Duration::from_secs(20);

fn listing(state: &str, booted_at: &str) -> Turn {
    says(&format!(
        r#"{{ "devices": {{ "com.apple.CoreSimulator.SimRuntime.iOS-26-4": [
            {{ "udid": "{UDID}", "name": "Shop SE", "state": "{state}", "isAvailable": true,
               "lastBootedAt": "{booted_at}" }} ] }} }}"#
    ))
}

struct Mac {
    xcrun: Fake,
    ps: Fake,
    notes: PathBuf,
    _stage: Stage,
}

fn mac(boot: Turn, bootstatus: Turn, listed: &[Turn]) -> Mac {
    mac_running("/sbin/launchd\n", boot, bootstatus, listed)
}

fn mac_running(commands: &str, boot: Turn, bootstatus: Turn, listed: &[Turn]) -> Mac {
    let stage = Stage::open();
    let xcrun = stage
        .fake("xcrun")
        .in_turns(LIST, listed)
        .on(&format!("simctl boot {UDID}"), boot)
        .on(&format!("simctl bootstatus {UDID}"), bootstatus)
        .on(&format!("simctl shutdown {UDID}"), says(""))
        .build();
    let ps = stage
        .fake("ps")
        .on("-axww -o command=", says(commands))
        .build();
    Mac {
        xcrun,
        ps,
        notes: stage.path().join("simulators.json"),
        _stage: stage,
    }
}

impl Mac {
    fn usta(&self) -> Simctl {
        let xcrun = self.xcrun.program().with(&["simctl"]);
        Simctl::with(xcrun, None)
            .noting(Boots::noted_in(&self.notes))
            .seeing_processes_by(self.ps.program())
    }

    fn shutdowns(&self) -> usize {
        let shutdown = format!("simctl shutdown {UDID}");
        self.xcrun
            .calls()
            .iter()
            .filter(|call| **call == shutdown)
            .count()
    }
}

fn mentions(file: &Path) -> bool {
    std::fs::read_to_string(file).is_ok_and(|text| text.contains(UDID))
}

#[test]
fn what_a_killed_usta_left_on_is_shut_down_at_the_next_start() {
    let mac = mac(says(""), says(""), &[listing("Booted", OURS)]);
    mac.usta().boot(UDID, GENEROUS).unwrap();
    assert!(mentions(&mac.notes));

    mac.usta().end_what_was_left_on();
    assert_eq!(mac.shutdowns(), 1);

    let calls = mac.xcrun.calls().len();
    mac.usta().end_what_was_left_on();
    assert_eq!(mac.xcrun.calls().len(), calls, "the note was not removed");
}

#[test]
fn what_the_person_still_looks_at_is_left_on_for_good() {
    let window = "/Applications/Xcode.app/Contents/Developer/Applications/Simulator.app/Contents/\
                  MacOS/Simulator\n";
    let listed = [listing("Booted", OURS)];
    let mac = mac_running(window, says(""), says(""), &listed);
    mac.usta().boot(UDID, GENEROUS).unwrap();

    mac.usta().end_what_was_left_on();

    assert_eq!(mac.shutdowns(), 0);
    assert!(!mentions(&mac.notes), "it would be looked at again");
}

#[test]
fn what_the_person_booted_since_is_left_on() {
    let turns = [
        listing("Booted", OURS),
        listing("Booted", OURS),
        listing("Booted", LATER),
    ];
    let mac = mac(says(""), says(""), &turns);
    mac.usta().boot(UDID, GENEROUS).unwrap();

    mac.usta().end_what_was_left_on();

    assert_eq!(mac.shutdowns(), 0);
    assert!(!mentions(&mac.notes));
}

#[test]
fn a_simulator_somebody_else_booted_is_not_noted() {
    let mac = mac(fails(ALREADY_BOOTED), says(""), &[listing("Booted", LATER)]);
    mac.usta().boot(UDID, GENEROUS).unwrap();
    assert!(!mentions(&mac.notes));
}

#[test]
fn a_simulator_that_was_given_back_is_forgotten() {
    let mac = mac(says(""), says(""), &[listing("Booted", OURS)]);
    let usta = mac.usta();
    usta.boot(UDID, GENEROUS).unwrap();
    usta.shut_down(UDID).unwrap();
    assert!(!mentions(&mac.notes));
}

#[test]
fn quitting_during_a_boot_ends_the_boot_for_good() {
    let mac = mac(says(""), stalls(30), &[listing("Booted", OURS)]);
    let usta = mac.usta();
    let booting = {
        let usta = usta.clone();
        thread::spawn(move || usta.boot(UDID, GENEROUS))
    };
    let waits = format!("simctl bootstatus {UDID}");
    let started = Instant::now();
    while !mac.xcrun.calls().contains(&waits) {
        assert!(started.elapsed() < GENEROUS, "{:?}", mac.xcrun.calls());
        thread::sleep(Duration::from_millis(5));
    }

    let asked = Instant::now();
    usta.shut_down_unwaited(UDID).unwrap();

    assert!(booting.join().unwrap().is_err());
    assert!(asked.elapsed() < Duration::from_secs(10));
    let line = format!("{} {waits}", mac.xcrun.program().path().display());
    let is_waited_for = || {
        let found = Command::new("pgrep").args(["-f", &line]).output();
        found.unwrap().status.success()
    };
    while is_waited_for() {
        let left = asked.elapsed() < Duration::from_secs(5);
        assert!(left, "a boot is still waited for");
        thread::sleep(Duration::from_millis(20));
    }
    assert!(usta.boot(UDID, GENEROUS).is_err(), "it was booted again");
    assert_eq!(
        mac.xcrun
            .calls()
            .iter()
            .filter(|call| call.starts_with("simctl boot "))
            .count(),
        1
    );
}

#[test]
fn a_simulator_that_somebody_is_just_booting_is_waited_for_and_stays_theirs() {
    let mac = mac(fails(BOOTING), says(""), &[listing("Booted", LATER)]);
    let loan = mac.usta().boot(UDID, GENEROUS).unwrap();
    assert!(loan.is_none(), "it was taken for a boot of Usta");
    let waits = format!("simctl bootstatus {UDID}");
    assert!(mac.xcrun.calls().contains(&waits));
    assert_eq!(mac.shutdowns(), 0);
    assert!(!mentions(&mac.notes));
}

#[test]
fn quitting_while_somebody_elses_boot_is_waited_for_leaves_it_on() {
    let mac = mac(fails(BOOTING), stalls(30), &[listing("Booting", LATER)]);
    let loans = Loans::default();
    let usta = mac.usta().lending(loans.clone());
    let waiting = thread::spawn(move || usta.boot(UDID, GENEROUS).map(drop));
    let waits = format!("simctl bootstatus {UDID}");
    let started = Instant::now();
    while !mac.xcrun.calls().contains(&waits) {
        assert!(started.elapsed() < GENEROUS, "{:?}", mac.xcrun.calls());
        thread::sleep(Duration::from_millis(5));
    }

    let asked = Instant::now();
    loans.call_in();

    assert!(waiting.join().unwrap().is_err());
    assert!(asked.elapsed() < Duration::from_secs(5), "it still waited");
    assert_eq!(mac.shutdowns(), 0);
}

#[test]
fn a_refused_boot_shuts_nothing_down_and_a_broken_one_does() {
    let full = fails("Unable to boot device: the disk is full\n");
    let refused = mac(full, says(""), &[listing("Shutdown", LATER)]);
    assert!(refused.usta().boot(UDID, GENEROUS).is_err());
    assert_eq!(refused.shutdowns(), 0);

    let broken = mac(says(""), fails("it died\n"), &[listing("Booted", OURS)]);
    assert!(broken.usta().boot(UDID, GENEROUS).is_err());
    assert_eq!(broken.shutdowns(), 1);
    assert!(!mentions(&broken.notes));
}

const HOLDER: &str = "USTA_TEST_HOLDS_A_SIMULATOR";

#[test]
#[ignore = "only a helper of the tests below"]
fn holder() {
    let Some(xcrun) = std::env::var_os(HOLDER) else {
        return;
    };
    let gives_back = std::env::var_os("GIVES_BACK").is_some();
    let usta = Simctl::with(Program::at(xcrun).with(&["simctl"]), None);
    let loan = usta.boot(UDID, GENEROUS).unwrap();
    if gives_back {
        usta.shut_down(UDID).unwrap();
        drop(loan);
    }
    println!("holds");
    thread::sleep(GENEROUS);
}

fn holding(mac: &Mac, gives_back: bool) -> std::process::Child {
    let mut holder = Command::new(std::env::current_exe().unwrap());
    holder
        .args(["holder", "--exact", "--ignored", "--nocapture"])
        .env(HOLDER, mac.xcrun.program().path())
        .stdout(Stdio::piped());
    if gives_back {
        holder.env("GIVES_BACK", "1");
    }
    holder.spawn().unwrap()
}

fn killed_while_it_holds(mac: &Mac, gives_back: bool) {
    let mut holder = holding(mac, gives_back);
    let said = BufReader::new(holder.stdout.take().unwrap());
    let holds = said
        .lines()
        .map_while(Result::ok)
        .any(|line| line.contains("holds"));
    assert!(holds, "nothing was booted");
    holder.kill().unwrap();
    holder.wait().unwrap();
}

#[test]
fn a_simulator_goes_off_when_the_usta_that_booted_it_is_killed() {
    let mac = mac(says(""), says(""), &[listing("Booted", OURS)]);
    killed_while_it_holds(&mac, false);
    let killed = Instant::now();
    while mac.shutdowns() == 0 {
        assert!(killed.elapsed() < Duration::from_secs(10), "it stays on");
        thread::sleep(Duration::from_millis(10));
    }
    thread::sleep(Duration::from_millis(200));
    assert_eq!(mac.shutdowns(), 1);
}

#[test]
fn a_simulator_that_was_given_back_is_not_touched_when_usta_dies_later() {
    let mac = mac(says(""), says(""), &[listing("Booted", OURS)]);
    killed_while_it_holds(&mac, true);
    thread::sleep(Duration::from_millis(700));
    assert_eq!(mac.shutdowns(), 1, "only the one that gave it back");
}

#[test]
fn a_simulator_that_somebody_else_boots_stays_on_when_usta_is_killed_meanwhile() {
    let mac = mac(fails(BOOTING), stalls(20), &[listing("Booting", LATER)]);
    let mut holder = holding(&mac, false);
    let waits = format!("simctl bootstatus {UDID}");
    let started = Instant::now();
    while !mac.xcrun.calls().contains(&waits) {
        assert!(started.elapsed() < GENEROUS, "{:?}", mac.xcrun.calls());
        thread::sleep(Duration::from_millis(5));
    }
    thread::sleep(Duration::from_millis(100));
    holder.kill().unwrap();
    holder.wait().unwrap();
    thread::sleep(Duration::from_millis(700));
    assert_eq!(mac.shutdowns(), 0);
}
