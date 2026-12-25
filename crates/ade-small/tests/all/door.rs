use std::sync::atomic::{AtomicUsize, Ordering};

use ade_small::{Door, Job, SmallError, USUAL_PORT, is_low};
use serde_json::json;

use crate::pretend::{Pretend, answer, says};

#[test]
fn only_this_mac_is_ever_called() {
    for here in [
        "127.0.0.1",
        "localhost",
        "http://127.0.0.1:11434/",
        "[::1]:11434",
        "::1",
    ] {
        assert_eq!(Door::named(here).unwrap().port(), USUAL_PORT, "{here}");
    }
    assert_eq!(Door::named("localhost:9000").unwrap().port(), 9_000);
    for elsewhere in [
        "192.168.0.5",
        "0.0.0.0:11434",
        "https://ollama.example",
        "127.0.0.1.example.com:11434",
        "localhost.example.com",
        "",
    ] {
        let told = Door::named(elsewhere);
        assert!(matches!(told, Err(SmallError::NotHere)), "{elsewhere}");
    }
}

#[tokio::test]
async fn a_model_that_sends_the_text_to_a_cloud_is_told_apart() {
    let gigabytes = 4_000_000_000_u64;
    let models = json!({ "models": [
        { "name": "small:4b", "size": gigabytes },
        { "name": "large:cloud", "size": gigabytes },
        { "name": "far", "size": gigabytes, "remote_host": "https://ollama.example" },
        { "name": "other", "size": gigabytes, "remote_model": "large" },
        { "name": "stub", "size": 380 },
    ]});
    let pretend = Pretend::that(move |_| answer("200 OK", &models.to_string())).await;
    assert!(pretend.door.is_open().await);
    let told = pretend.door.models().await.unwrap();
    let here: Vec<&str> = told
        .iter()
        .filter(|model| !model.leaves_this_mac)
        .map(|model| model.name.as_str())
        .collect();
    assert_eq!((told.len(), here), (5, vec!["small:4b"]));
}

#[tokio::test]
async fn every_way_to_fail_is_an_error_and_never_an_answer() {
    let job = Job::title("Fix the cart");
    let nobody = Door::on(1);
    assert!(!nobody.is_open().await);
    let told = nobody.ask("small", &job).await;
    assert!(matches!(told, Err(SmallError::Nobody)));

    for (status, body) in [
        ("503 Service Unavailable", "{}"),
        ("200 OK", "not json"),
        ("200 OK", "{\"message\":{}}"),
        ("302 Found", "{\"message\":{\"content\":\"Fix\"}}"),
    ] {
        let pretend = Pretend::that(move |_| answer(status, body)).await;
        assert!(
            pretend.door.ask("small", &job).await.is_err(),
            "{status} {body}"
        );
        assert!(pretend.asked().len() <= 1, "{status}");
    }
    let empty = Pretend::that(|_| says(" \n ")).await;
    assert!(empty.door.ask("small", &job).await.is_err());
}

#[tokio::test(start_paused = true)]
async fn a_silent_model_is_left_when_its_time_is_over() {
    let pretend = Pretend::that(|_| None).await;
    let told = pretend.door.ask("small", &Job::title("Fix the cart")).await;
    assert!(matches!(told, Err(SmallError::Late)));
}

#[tokio::test]
async fn a_model_that_cannot_think_is_asked_once_more_without_the_word() {
    let turns = AtomicUsize::new(0);
    let pretend = Pretend::that(move |_| match turns.fetch_add(1, Ordering::SeqCst) {
        0 => answer(
            "400 Bad Request",
            "{\"error\":\"does not support thinking\"}",
        ),
        _ => says("Fix the cart"),
    })
    .await;
    let told = pretend
        .door
        .ask("small", &Job::title("cart"))
        .await
        .unwrap();
    assert_eq!(told, "Fix the cart");
    let asked = pretend.asked();
    assert_eq!(asked.len(), 2);
    assert!(asked[0].contains("\"think\":false") && !asked[1].contains("think\""));
    assert!(asked[0].contains("\"keep_alive\":\"2m\"") && asked[0].contains("\"stream\":false"));
}

#[tokio::test]
async fn a_key_in_the_diff_never_reaches_the_model() {
    let pretend = Pretend::that(|_| says("Add the key")).await;
    let secret = "ghp_0123456789abcdefghijABCDEFGHIJ012345";
    let job = Job::commit("src/a.rs | 1 +", &format!("+let key = \"{secret}\";"));
    pretend.door.ask("small", &job).await.unwrap();
    let asked = pretend.asked().remove(0);
    assert!(asked.contains("src/a.rs") && !asked.contains(secret));
}

#[test]
fn a_battery_that_runs_low_is_known() {
    let told = |from: &str, left: u8| {
        format!("Now drawing from '{from}'\n -InternalBattery-0 (id=1)\t{left}%; discharging\n")
    };
    assert!(is_low(&told("Battery Power", 19)));
    assert!(!is_low(&told("Battery Power", 20)));
    assert!(!is_low(&told("AC Power", 5)));
    assert!(!is_low("Now drawing from 'AC Power'\n"));
}
