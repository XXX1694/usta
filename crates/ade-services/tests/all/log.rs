use std::fs;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use ade_core::Program;
use ade_services::Log;

use crate::pretend::Says;
use crate::support::{Shop, at, until};

const BEAT: Duration = Duration::from_millis(100);

fn is_running(process: &str) -> bool {
    let words = ["-o", "stat=", "-p", process.trim()];
    let told = Program::at("/bin/ps").ask(&words, Duration::from_secs(20));
    let state = told.unwrap().text();
    !state.trim().is_empty() && !state.trim().starts_with('Z')
}

#[test]
fn both_voices_of_a_service_come_and_the_end_is_told() {
    let shop = Shop::open();
    let says = Says::does("echo ready; echo 'ERROR no config' >&2; exit 0");
    let docker = at(shop.docker().on(&["compose", "-p", "harbor", "logs"], says));
    let told = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&told);
    let tells = move || {
        count.fetch_add(1, Ordering::SeqCst);
    };
    let log = Log::of_a_service(&docker, "harbor", "api", BEAT, tells).unwrap();
    assert!(until(|| log.page().is_over));
    assert!(until(|| told.load(Ordering::SeqCst) > 0));
    let page = log.page();
    let texts: Vec<&str> = page.lines.iter().map(|line| &*line.text).collect();
    assert_eq!(texts, ["ready", "ERROR no config"]);
    assert_eq!(page.faults(), 1);
    assert_eq!(
        shop.pretend.lines(),
        ["docker compose -p harbor logs -f --tail 200 --no-color --no-log-prefix -- api"]
    );
}

#[test]
fn a_flood_is_told_ten_times_a_second_and_ends_with_its_log() {
    let shop = Shop::open();
    let file = shop.root.join("process");
    let floods = format!("echo $$ > '{}'; exec yes 'one more line'", file.display());
    let docker = at(shop.docker().on(&["compose"], Says::does(&floods)));
    let told = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&told);
    let tells = move || {
        count.fetch_add(1, Ordering::SeqCst);
    };
    let begun = Instant::now();
    let log = Log::of_a_service(&docker, "harbor", "loud", BEAT, tells).unwrap();
    assert!(until(|| log.page().skipped > 20_000));
    thread::sleep(BEAT * 5);
    let page = log.page();
    assert_eq!(page.lines.len(), 5_000);
    let beats = usize::try_from(begun.elapsed().as_millis() / BEAT.as_millis()).unwrap();
    assert!(told.load(Ordering::SeqCst) <= beats + 2);

    let process = fs::read_to_string(&file).unwrap();
    assert!(is_running(&process));
    drop(log);
    assert!(until(|| !is_running(&process)), "nobody reads it any more");
}
