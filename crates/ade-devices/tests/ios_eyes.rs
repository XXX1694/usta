#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::Command;
use std::thread::sleep;
use std::time::Duration;

use ade_devices::ios::{IosDevice, Simctl};
use ade_devices::{Device, Program};
use support::{Stage, says};
use tempfile::TempDir;

const SIMULATORS: &str = include_str!("fixtures/simulators.json");
const UDID: &str = "0A1B2C3D-1111-4AAA-8BBB-000000000001";

fn element(name: &str, identifier: &str, y: i32) -> String {
    let named = if name.is_empty() {
        "null".to_owned()
    } else {
        format!("\"{name}\"")
    };
    format!(
        r#"{{"type":"Group","role":"AXGroup","AXLabel":{named},"AXUniqueId":"{identifier}","enabled":true,"frame":{{"x":0,"y":{y},"width":402,"height":40}},"children":[]}}"#
    )
}

fn page(word: &str) -> String {
    let rows: Vec<String> = (0..9)
        .map(|row| element("", &format!("row{row}"), 100 + 50 * row))
        .collect();
    format!(
        r#"[{{"type":"Application","role":"AXApplication","AXLabel":"{word}","enabled":true,"frame":{{"x":0,"y":0,"width":402,"height":874}},"children":[{}]}}]"#,
        rows.join(",")
    )
}

struct Mac {
    folder: TempDir,
    axe: PathBuf,
    stage: Stage,
}

const ANSWERS: &str = r#"echo '{"command":"serve","data":{"result":{"ready":true}}}'
while read -r verb flag at; do
  if [ -z "$at" ]; then echo page >> "$here/asked"; cat "$here/kept"; continue; fi
  echo "$$ $at" >> "$here/asked"; row=$(( (${at#*,} - 120) / 50 ))
  printf '{"command":"describe-ui","didError":false,"data":{"result":{"type":"Group","role":"AXGroup","AXLabel":"Row %s","AXUniqueId":"row%s","enabled":true,"frame":{"x":0,"y":%s,"width":402,"height":40},"children":[]}}}\n' $row $row $((100 + 50 * row))
done"#;

impl Mac {
    fn whose_axe(answers: &str) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let axe = folder.path().join("axe");
        let script = format!(
            r#"#!/bin/sh
here="{}"
if [ "$1" = describe-ui ]; then echo process >> "$here/calls"; cat "$here/plain"; exit 0; fi
echo serve >> "$here/calls"
turn=$(grep -c serve "$here/calls")
{answers}
"#,
            folder.path().display()
        );
        let kept = format!(
            "{{\"command\":\"describe-ui\",\"didError\":false,\"data\":{{\"result\":{}}}}}\n",
            page("Kept")
        );
        fs::write(folder.path().join("kept"), kept).unwrap();
        fs::write(folder.path().join("plain"), page("Plain")).unwrap();
        fs::write(&axe, script).unwrap();
        fs::set_permissions(&axe, fs::Permissions::from_mode(0o755)).unwrap();
        Self {
            folder,
            axe,
            stage: Stage::open(),
        }
    }

    fn device(&self) -> IosDevice {
        let xcrun = self
            .stage
            .fake("xcrun")
            .on("simctl list devices --json", says(SIMULATORS))
            .build();
        Simctl::with(
            xcrun.program().with(&["simctl"]),
            Some(Program::at(&self.axe)),
        )
        .keeping_axe()
        .attach(UDID)
        .unwrap()
    }

    fn lines(&self, file: &str) -> Vec<String> {
        let lines = fs::read_to_string(self.folder.path().join(file));
        lines
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }

    fn still_runs(&self) -> bool {
        let line = format!("{} serve", self.axe.display());
        let found = Command::new("pgrep").args(["-f", &line]).output();
        found.unwrap().status.success()
    }
}

fn read(device: &mut IosDevice) -> String {
    device.tree().unwrap().outline()
}

#[test]
fn four_kept_serves_share_the_empty_rows_and_every_answer_finds_its_row() {
    let mac = Mac::whose_axe(ANSWERS);
    let mut device = mac.device();
    for _ in 0..3 {
        let outline = read(&mut device);
        assert!(outline.contains("Kept"), "{outline}");
        let rows: Vec<&str> = outline
            .lines()
            .filter_map(|line| line.split('"').nth(1))
            .filter(|name| name.starts_with("Row"))
            .collect();
        let wanted: Vec<String> = (0..9).map(|row| format!("Row {row}")).collect();
        assert_eq!(rows, wanted);
    }
    assert_eq!(mac.lines("calls"), ["serve"; 4]);
    let asked = mac.lines("asked");
    let mut serves: Vec<&str> = asked
        .iter()
        .filter_map(|line| line.split_once(' ').map(|(serve, _)| serve))
        .collect();
    serves.sort_unstable();
    serves.dedup();
    assert_eq!(serves.len(), 4, "{asked:?}");

    drop(device);
    sleep(Duration::from_millis(100));
    assert!(!mac.still_runs(), "a serve outlived its device");
}

#[test]
fn a_serve_that_died_since_the_last_reading_is_replaced_at_once() {
    let dies = format!(
        "if [ \"$turn\" = 1 ]; then echo ready; read -r line; cat \"$here/kept\"; exit 0; fi\n{ANSWERS}"
    );
    let mac = Mac::whose_axe(&dies);
    let mut device = mac.device();
    read(&mut device);
    sleep(Duration::from_millis(100));
    assert!(read(&mut device).contains("Kept"));
    assert!(!mac.lines("calls").contains(&"process".to_owned()));
}

#[test]
fn an_axe_that_does_not_stay_is_started_for_every_reading() {
    let mac = Mac::whose_axe("echo \"Error: Unknown option 'serve'\" >&2; exit 64");
    let mut device = mac.device();
    for _ in 0..5 {
        assert!(read(&mut device).contains("Plain"));
    }
    let calls = mac.lines("calls");
    assert_eq!(calls.iter().filter(|call| *call == "process").count(), 5);
}

#[test]
fn what_axe_refuses_is_said_in_its_own_words() {
    let refuses = r#"echo ready; while read -r line; do
echo '{"command":"describe-ui","didError":true,"error":{"message":"it is not booted"}}'; done"#;
    let mac = Mac::whose_axe(refuses);
    fs::write(mac.folder.path().join("plain"), "").unwrap();
    let error = mac.device().tree().unwrap_err();
    assert!(error.to_string().contains("JSON"), "{error}");
    assert!(mac.lines("calls").contains(&"process".to_owned()));
}
