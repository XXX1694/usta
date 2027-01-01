use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use ade_release::{Arrival, Errand, Fault, Opens, Patience, Plan, Signer, finish_within};

use crate::yard::{App, Yard, image_with};

pub const SOON: Patience = Patience {
    quits: Duration::from_secs(5),
    lets_go: Duration::from_millis(500),
    starts: Duration::from_secs(8),
    begins: Duration::from_secs(20),
    hangs: Duration::from_secs(180),
};
pub const AT_ONCE: Patience = Patience {
    starts: Duration::from_secs(1),
    ..SOON
};
pub const ONLY_A_HANG_TAKES: Duration = Duration::from_secs(120);
pub const BEGINS_AND_NO_MORE: &str = r#"[ "$1" = --begins ] && exit 0"#;
pub fn ends_soon() -> i32 {
    let mut quits = Command::new("/bin/sleep").arg("0.3").spawn().unwrap();
    let pid = i32::try_from(quits.id()).unwrap();
    thread::spawn(move || quits.wait());
    pid
}

pub fn plan(yard: &Yard, does: &str) -> (Plan, PathBuf) {
    plan_for(yard, &format!("{BEGINS_AND_NO_MORE}\n{does}"))
}

pub fn plan_for(yard: &Yard, does: &str) -> (Plan, PathBuf) {
    let bytes = image_with(&App {
        does,
        ..App::default()
    });
    let staged = yard.staged(&bytes, 31, &Signer::nobody()).unwrap();
    assert_eq!(staged.begins(), Ok(()), "only what begins is put in place");
    let told = yard.folder.path().join("told");
    let words = vec![told.to_string_lossy().into_owned()];
    let lock = yard.folder.path().join("usta.lock");
    let mut plan = Plan::of(&staged, Errand::Restarts, &yard.room, &lock, words);
    plan.pid = ends_soon();
    (plan, told)
}

pub fn left(yard: &Yard) -> (Plan, PathBuf) {
    let (mut plan, told) = plan(yard, "");
    plan.errand = Errand::Leaves;
    (plan, told)
}

pub fn first_start(yard: &Yard, quit: &Plan) -> Plan {
    let mut plan = Plan::looks_after(&arrival(yard), &quit.lock, quit.arguments.clone());
    plan.pid = ends_soon();
    plan
}

pub fn finish(plan: &Plan, patience: Patience) -> Result<bool, Fault> {
    finish_within(plan, &Signer::nobody(), Opens::Plainly, patience)
}

pub fn comes_to_say(told: &Path, words: &str) {
    let hangs = Instant::now() + ONLY_A_HANG_TAKES;
    loop {
        let said = fs::read_to_string(told).unwrap_or_default();
        if said == words {
            return;
        }
        let may_come = words.starts_with(&said) && Instant::now() < hangs;
        assert!(may_come, "{words:?} was waited for, {said:?} was said");
        thread::sleep(Duration::from_millis(50));
    }
}

pub fn arrival(yard: &Yard) -> Arrival {
    let program = yard.place.join("Contents/MacOS/Usta");
    Arrival::of(&program, &yard.room).unwrap()
}
