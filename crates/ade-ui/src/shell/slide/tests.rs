use std::time::Duration;

use gpui_kit::px;

use super::*;

fn moving(side: Side, open: bool, after: u64) -> Moving {
    let start = Instant::now();
    let edge = Edge::at(open, Some(start), start + Duration::from_millis(after));
    Moving {
        side,
        open,
        edge,
        width: px(480.),
        spare: Pixels::ZERO,
        turned: after == 0,
    }
}

#[test]
fn the_page_starts_where_it_stood_and_ends_at_its_new_place() {
    assert_eq!(moving(Side::Right, true, 0).pushes(), px(240.));
    assert_eq!(moving(Side::Right, false, 0).pushes(), px(-240.));
    assert_eq!(moving(Side::Left, true, 0).pushes(), px(-240.));
    assert_eq!(moving(Side::Left, false, 0).pushes(), px(240.));
    for (side, open) in [(Side::Left, true), (Side::Right, false)] {
        assert_eq!(moving(side, open, 500).pushes(), px(0.));
        assert!(moving(side, open, 500).is_at_rest());
    }
}

#[test]
fn the_middle_gives_way_as_the_island_grows() {
    let opening = moving(Side::Right, true, 0);
    assert!(opening.reach() > px(400.), "{:?}", opening.reach());
    let open = moving(Side::Right, true, 500);
    assert_eq!(open.reach(), px(0.));
    let leaving = moving(Side::Right, false, 80);
    assert_eq!(leaving.reach(), px(0.));
}

#[test]
fn the_islands_of_the_chat_reach_from_the_edge_to_the_panel_at_every_moment() {
    let (across, gap, room) = (px(12.), px(8.), px(1424.));
    for after in [0, 60, 160, 300, 500] {
        for open in [true, false] {
            let moving = moving(Side::Right, open, after);
            let (pushed, stretch) = (moving.pushes(), moving.stretch(across, gap));
            assert_eq!(
                pushed - stretch.left,
                px(0.),
                "{open} {after}: the left edge"
            );
            let right = room - (moving.reach() - pushed) + stretch.right;
            let panel = (moving.width - across) * moving.edge.opened;
            let ends = match open {
                true => room,
                false => room - panel - gap * moving.edge.opened,
            };
            let off = (right - ends).abs();
            assert!(off < px(0.01), "{open} {after}: {right:?} and {ends:?}");
        }
    }
}

#[test]
fn a_half_of_two_chats_reaches_its_edges_while_the_other_comes_and_goes() {
    let room = px(1_000.);
    for after in [0, 60, 160, 300] {
        for (side, open) in [
            (Side::Left, true),
            (Side::Left, false),
            (Side::Right, true),
            (Side::Right, false),
        ] {
            let moving = moving(side, open, after);
            let (pushed, stretch) = (moving.pushes(), moving.stretch_of_a_half());
            let stands = match (side, open) {
                (_, false) => (px(0.), room),
                (Side::Left, true) => (moving.width, room),
                (Side::Right, true) => (px(0.), room - moving.width),
            };
            let reaches = (
                stands.0 + pushed - stretch.left,
                stands.1 + pushed + stretch.right,
            );
            let other = moving.width * moving.edge.opened;
            let wanted = match side {
                Side::Left => (other, room),
                Side::Right => (px(0.), room - other),
            };
            let off = (reaches.0 - wanted.0).abs() + (reaches.1 - wanted.1).abs();
            assert!(
                off < px(0.01),
                "{side:?} {open} {after}: {reaches:?} {wanted:?}"
            );
        }
    }
}
