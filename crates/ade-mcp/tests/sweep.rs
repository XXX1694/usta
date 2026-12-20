#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use ade_core::SessionId;
use serde_json::json;

const DAY: Duration = Duration::from_secs(24 * 60 * 60);

fn captures(home: &Path) -> PathBuf {
    home.join("captures")
}

fn folder(home: &Path, name: &str, days_ago: u64) -> PathBuf {
    let folder = captures(home).join(name);
    fs::create_dir_all(&folder).unwrap();
    let shot = folder.join("1-failure_capture.png");
    fs::write(&shot, b"png").unwrap();
    let at = SystemTime::now() - DAY * u32::try_from(days_ago).unwrap();
    File::options()
        .write(true)
        .open(&shot)
        .unwrap()
        .set_modified(at)
        .unwrap();
    File::open(&folder).unwrap().set_modified(at).unwrap();
    folder
}

#[tokio::test]
async fn the_first_tool_call_removes_captures_of_sessions_untouched_for_thirty_days() {
    let desk = support::desk();
    let home = desk.home.path();
    let stale = folder(home, &SessionId::new().to_string(), 45);
    let recent = folder(home, &SessionId::new().to_string(), 3);
    let own = folder(home, &desk.session.to_string(), 60);
    let foreign = folder(home, "kept-by-hand", 90);
    fs::write(captures(home).join("readme.txt"), "mine").unwrap();

    desk.call("list_devices", json!({})).await;

    assert!(!stale.exists());
    assert!(recent.exists());
    assert!(own.exists());
    assert!(foreign.exists());
    assert!(captures(home).join("readme.txt").exists());
}

#[tokio::test]
async fn the_sweep_runs_once_per_start() {
    let desk = support::desk();
    let home = desk.home.path();

    desk.call("list_devices", json!({})).await;
    let stale = folder(home, &SessionId::new().to_string(), 45);
    desk.call("list_devices", json!({})).await;

    assert!(stale.exists());
}

#[tokio::test]
async fn a_folder_with_a_recent_capture_inside_is_kept() {
    let desk = support::desk();
    let home = desk.home.path();
    let busy = folder(home, &SessionId::new().to_string(), 45);
    fs::write(busy.join("2-final_design_review.png"), b"png").unwrap();
    File::open(&busy)
        .unwrap()
        .set_modified(SystemTime::now() - DAY * 45)
        .unwrap();

    desk.call("list_devices", json!({})).await;

    assert!(busy.exists());
}
