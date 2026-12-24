use std::thread;
use std::time::Duration;

use ade_core::{Scene, time};
use chrono::Utc;

use crate::common::own_process::ran_in_its_own_process;

fn runs() -> bool {
    (time::now() - Utc::now()).num_seconds().abs() < 5
}

#[test]
fn the_clock_stands_still_once_it_is_held() {
    assert!(runs());
    time::hold(Scene::held_at());
    assert_eq!(time::now(), Scene::held_at());
    thread::sleep(Duration::from_millis(5));
    assert_eq!(time::now(), Scene::held_at());
}

#[test]
fn a_clock_held_here_runs_everywhere_else() {
    time::hold(Scene::held_at());
    assert!(thread::spawn(runs).join().unwrap());
}

#[test]
fn a_clock_held_for_all_stands_still_on_every_thread() {
    if ran_in_its_own_process() {
        return;
    }
    time::hold_for_all(Scene::held_at());
    assert_eq!(time::now(), Scene::held_at());
    assert_eq!(thread::spawn(time::now).join().unwrap(), Scene::held_at());
}
