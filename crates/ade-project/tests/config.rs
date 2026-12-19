#![allow(clippy::unwrap_used, clippy::expect_used)]

use ade_project::{Config, DEFAULT_SLOTS, SLOT_RANGE};

#[test]
fn the_number_of_worktrees_is_kept_in_the_project_file_within_its_range() {
    assert_eq!(Config::default().worktrees.slots, DEFAULT_SLOTS);
    assert_eq!(Config::parse("").unwrap().worktrees.slots, DEFAULT_SLOTS);
    assert!(SLOT_RANGE.contains(&DEFAULT_SLOTS));
    assert!(!Config::default().to_text().unwrap().contains("worktrees"));

    let three =
        Config::parse("[worktrees]\nslots = 3\n\n[devices]\nios = \"iPhone 17\"\n").unwrap();
    assert_eq!(three.worktrees.slots, 3);
    let text = three.to_text().unwrap();
    assert!(
        text.contains("[worktrees]") && text.contains("slots = 3"),
        "{text}"
    );
    assert!(text.contains("iPhone 17"));
    assert_eq!(Config::parse(&text).unwrap(), three);

    let many = Config::parse("[worktrees]\nslots = 9\n").unwrap_err();
    assert!(many.contains("between 1 and 4"), "{many}");
    assert!(Config::parse("[worktrees]\nslots = 0\n").is_err());
    let mut broken = Config::default();
    broken.worktrees.slots = 7;
    assert!(broken.to_text().is_err());
}
