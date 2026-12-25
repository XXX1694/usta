use super::*;

const MEGABYTE: u64 = 1024 * 1024;

fn is_worth_it(whole: u64, unused: u64, freed: u64, room: Option<u64>) -> bool {
    let space = Space {
        whole: whole * MEGABYTE,
        unused: unused * MEGABYTE,
        freed: freed * MEGABYTE,
        room: room.map(|room| room * MEGABYTE),
    };
    space.is_worth_giving_back()
}

#[test]
fn space_goes_back_when_it_is_worth_it_and_leaving_can_wait_for_it() {
    for (space, goes) in [
        ((10, 0, 0, None), false),
        ((10, 3, 0, None), false),
        ((10, 4, 0, None), true),
        ((10, 0, 5, None), true),
        ((400, 30, 9, None), false),
        ((400, 30, 10, None), true),
        ((400, 60, 0, Some(800)), false),
        ((400, 60, 0, Some(801)), true),
        ((2_000, 1_500, 0, None), true),
        ((2_000, 1_499, 0, None), false),
        ((2_000, 0, 1_900, None), false),
    ] {
        let (whole, unused, freed, room) = space;
        assert_eq!(is_worth_it(whole, unused, freed, room), goes, "{space:?}");
    }
}
