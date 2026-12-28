use std::sync::atomic::Ordering;

use ade_core::{GroupHeld, QueueReason, QueueStep};

use crate::variants::{steps, ways};
use crate::yard::Yard;

const GIB: u64 = 1024 * 1024 * 1024;
const ASKED_FOR: u64 = 15 * GIB;

#[tokio::test(flavor = "multi_thread")]
async fn with_too_little_room_no_copy_is_made_and_the_task_says_why() {
    let mut yard = Yard::opens().await;
    yard.house.room.store(ASKED_FOR - 1, Ordering::SeqCst);
    let id = yard.adds(yard.draft("Fix the rounding")).await;

    let waits = yard
        .until("the task to say that it lacks room", |task| {
            task.id == id && task.reason == Some(QueueReason::NoSpace)
        })
        .await;
    assert_eq!(waits.step, QueueStep::Waiting);
    assert!(!yard.at("worktrees").exists(), "no copy was made");
    assert_eq!(yard.steps_of(id), [QueueStep::Waiting], "nothing began");

    yard.house.room.store(ASKED_FOR, Ordering::SeqCst);
    yard.is_in(id, QueueStep::Done).await;
    assert!(yard.at("worktrees").exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn ways_that_lack_room_for_a_copy_each_say_how_much_they_need() {
    let mut yard = Yard::opens().await;
    yard.house.room.store(ASKED_FOR, Ordering::SeqCst);
    let draft = ways(&yard, "Fix the total", &["", ""]);
    yard.tries(draft).await;

    let held = yard
        .until_ways("the reason", |group| group.held.is_some())
        .await;
    let Some(GroupHeld::NoSpace { needed, free }) = held.held else {
        panic!("held by something else: {:?}", held.held);
    };
    assert_eq!(
        free, ASKED_FOR,
        "what the test told, not the disk of this Mac"
    );
    assert!(needed > ASKED_FOR, "two copies weigh something");
    assert_eq!(steps(&held), [QueueStep::Waiting; 2]);
    assert!(!held.has_copies);
}
