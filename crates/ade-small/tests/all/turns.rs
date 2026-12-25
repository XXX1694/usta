use std::sync::{Arc, Mutex};

use ade_small::Line;
use tokio::task::yield_now;

#[tokio::test]
async fn one_job_runs_three_wait_and_the_oldest_gives_way() {
    let line = Line::default();
    let first = line.turn().await.unwrap();
    let done = Arc::new(Mutex::new(Vec::new()));
    let mut waiting = Vec::new();
    for number in 1..=4 {
        let (line, done) = (line.clone(), Arc::clone(&done));
        waiting.push(tokio::spawn(async move {
            let turn = line.turn().await;
            let came = turn.is_some();
            done.lock().unwrap().push((number, came));
        }));
        yield_now().await;
    }
    yield_now().await;
    assert_eq!(*done.lock().unwrap(), [(1, false)]);
    drop(first);
    for one in waiting {
        one.await.unwrap();
    }
    assert_eq!(
        *done.lock().unwrap(),
        [(1, false), (2, true), (3, true), (4, true)]
    );
    assert!(line.turn().await.is_some());
}

#[tokio::test]
async fn whoever_left_the_line_does_not_stop_it() {
    let line = Line::default();
    let first = line.turn().await.unwrap();
    let gone = {
        let line = line.clone();
        tokio::spawn(async move { line.turn().await.is_some() })
    };
    yield_now().await;
    gone.abort();
    drop(gone.await);
    drop(first);
    assert!(line.turn().await.is_some());
}
