use std::time::Duration;

use tokio::process::Command;
use tokio::time::timeout;

const LOW: u8 = 20;
const ASKS_FOR: Duration = Duration::from_secs(1);
const ON_BATTERY: &str = "Battery Power";

pub fn is_low(told: &str) -> bool {
    let left = told
        .split('%')
        .next()
        .and_then(|before| {
            before
                .rsplit(|letter: char| !letter.is_ascii_digit())
                .next()
        })
        .and_then(|figure| figure.parse::<u8>().ok());
    told.contains(ON_BATTERY) && left.is_some_and(|left| left < LOW)
}

pub async fn runs_low() -> bool {
    if !cfg!(target_os = "macos") {
        return false;
    }
    let asked = Command::new("/usr/bin/pmset")
        .args(["-g", "batt"])
        .kill_on_drop(true)
        .output();
    match timeout(ASKS_FOR, asked).await {
        Ok(Ok(told)) => is_low(&String::from_utf8_lossy(&told.stdout)),
        _ => false,
    }
}
