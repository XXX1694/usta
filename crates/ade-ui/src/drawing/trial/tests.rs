use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use super::{Slow, Trial};

const SOON: Duration = Duration::from_millis(40);
const LONG: Duration = Duration::from_secs(30);

#[test]
fn a_trial_that_takes_too_long_is_left_and_none_begins_beside_it() {
    let trial = Trial::default();
    let begun = Arc::new(AtomicUsize::new(0));
    let (let_go, held) = mpsc::channel::<()>();
    let count = Arc::clone(&begun);
    let slow = trial.of(SOON, move || {
        count.fetch_add(1, Ordering::SeqCst);
        let _ = held.recv();
    });
    assert_eq!(slow, Err(Slow::TookTooLong));

    for _ in 0..3 {
        let count = Arc::clone(&begun);
        let beside = trial.of(LONG, move || count.fetch_add(1, Ordering::SeqCst));
        assert_eq!(beside, Err(Slow::Held));
    }
    assert_eq!(begun.load(Ordering::SeqCst), 1);

    let_go.send(()).unwrap();
    let after = loop {
        match trial.of(LONG, || 7) {
            Err(Slow::Held) => thread::yield_now(),
            other => break other,
        }
    };
    assert_eq!(after, Ok(7));
}

#[test]
fn trials_wait_for_their_turn_and_one_that_falls_frees_the_bench() {
    let trial = Trial::default();
    let at_once = Arc::new(Mutex::new((0usize, 0usize)));
    let hands: Vec<_> = (0..6)
        .map(|_| {
            let (trial, at_once) = (trial.clone(), Arc::clone(&at_once));
            thread::spawn(move || {
                trial.of(LONG, move || {
                    let mut seen = at_once.lock().unwrap();
                    seen.0 += 1;
                    seen.1 = seen.1.max(seen.0);
                    drop(seen);
                    thread::yield_now();
                    at_once.lock().unwrap().0 -= 1;
                })
            })
        })
        .collect();
    for hand in hands {
        assert_eq!(hand.join().unwrap(), Ok(()));
    }
    assert_eq!(at_once.lock().unwrap().1, 1);

    let fell: Result<(), Slow> = trial.of(LONG, || panic!("the renderer fell"));
    assert_eq!(fell, Err(Slow::Fell));
    assert_eq!(trial.of(LONG, || 3), Ok(3));
}
