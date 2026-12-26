use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use ade_core::counted::Mark;

fn scripts() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/usage")
}

#[test]
fn the_page_of_the_open_numbers_adds_them_up() {
    let mut test = Command::new("python3");
    let ran = test.arg("-B").arg(scripts().join("test_page.py")).output();
    let ran = ran.unwrap();
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "{said}");
}

#[test]
fn what_usta_asks_for_is_put_there_and_added_up() {
    let read = |name| fs::read_to_string(scripts().join(name)).unwrap();
    let (put, counted, told) = (read("release.sh"), read("counted.py"), read("release.md"));
    for mark in Mark::ALL {
        let file = mark.file();
        assert!(put.contains(&format!("\"$room/{file}\"")), "{file}");
        assert!(counted.contains(&format!("\"{file}\": ")), "{file}");
        assert!(told.contains(&format!("`{file}`")), "{file}");
    }
}
