use std::time::Duration;

use ade_terminal::{Command, SpawnOptions};

use super::*;

const PATIENCE: u32 = 600;

fn runs(seats: &Seats, script: &str) -> Arc<Seat> {
    let options = SpawnOptions::new(Command::new("/bin/sh", ["-c", script]));
    let spawn = Spawn::of(TerminalId::new(), None, &options);
    seats.begins(&spawn, None).unwrap();
    seats.seat(spawn.terminal).unwrap()
}

fn until(what: &str, is_so: impl Fn() -> bool) {
    for _ in 0..PATIENCE {
        if is_so() {
            return;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    panic!("waited in vain for {what}");
}

#[test]
fn an_end_nobody_was_told_of_is_kept_until_somebody_is() {
    let (seats, window) = (Seats::default(), Arc::<Outbox>::default());
    let all: Vec<Arc<Seat>> = (0..40).map(|_| runs(&seats, "exit 3")).collect();
    until("all to end", || seats.live().is_empty());
    for seat in &all {
        let mut page = seat.page();
        page.watchers.clear();
        page.was_told_of = false;
        page.rests();
    }
    seats.forgets_the_oldest_ends();
    assert_eq!(seats.everyone().len(), 40, "a window has to hear of each");
    for seat in &all {
        seat.shows(&window);
    }
    seats.forgets_the_oldest_ends();
    assert_eq!(seats.everyone().len(), MOST_ENDED);
}

#[test]
fn the_number_of_an_ended_program_is_forgotten_once_nobody_is_left_of_it() {
    let seats = Seats::default();
    let gone = runs(&seats, "exit 0");
    let leaves_one_behind = runs(&seats, "nohup /bin/sleep 6 > /dev/null 2>&1 & sleep 1");
    until("both to end", || seats.live().is_empty());
    let remembers = |seat: &Seat| {
        seats.forgets_the_gone();
        seats.sessions().contains(&seat.process())
    };
    assert!(remembers(&leaves_one_behind));
    until("the first to be forgotten", || !remembers(&gone));
    assert_eq!(seats.everyone().len(), 2, "both can still be looked at");
    assert!(!seats.may_be_ended(&gone), "its number may be another's");
    assert!(seats.may_be_ended(&leaves_one_behind));
    until("the second to be forgotten", || {
        !remembers(&leaves_one_behind)
    });
    assert!(!seats.is_anybody_left());
}
