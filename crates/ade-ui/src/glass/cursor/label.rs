use gpui_kit::{Bounds, Pixels, Point, Size, point};

use crate::tokens::cursor::size;

fn overlap(one: Bounds<Pixels>, other: Bounds<Pixels>) -> f32 {
    let shared = one.intersect(&other).size;
    let side = |length: Pixels| f32::from(length).max(0.);
    side(shared.width) * side(shared.height)
}

pub(super) fn clamped(
    origin: Point<Pixels>,
    size: Size<Pixels>,
    within: Bounds<Pixels>,
) -> Bounds<Pixels> {
    let end = within.bottom_right();
    let fit = |at: Pixels, least: Pixels, most: Pixels| at.min(most).max(least);
    Bounds::new(
        point(
            fit(origin.x, within.left(), end.x - size.width),
            fit(origin.y, within.top(), end.y - size.height),
        ),
        size,
    )
}

pub(super) fn place(
    label: Size<Pixels>,
    tip: Point<Pixels>,
    target: Option<Bounds<Pixels>>,
    taken: &[Bounds<Pixels>],
    within: Bounds<Pixels>,
) -> Bounds<Pixels> {
    let (right, left) = (
        tip.x + size::LABEL_BESIDE,
        tip.x - size::LABEL_BESIDE - label.width,
    );
    let (below, above) = (tip.y + size::LABEL_BELOW, tip.y - size::AWAY - label.height);
    let mut wanted = vec![
        point(right, below),
        point(left, below),
        point(right, above),
        point(left, above),
    ];
    if let Some(target) = target {
        let middle = tip.x - label.width / 2.;
        let (under, over) = (
            target.bottom() + size::AWAY,
            target.top() - size::AWAY - label.height,
        );
        wanted.extend([
            point(right, under),
            point(left, under),
            point(right, over),
            point(left, over),
            point(middle, under),
            point(middle, over),
        ]);
    }
    let arrow = Bounds::new(tip, gpui_kit::size(size::ARROW.0, size::ARROW.1));
    let hides = |place: Bounds<Pixels>| {
        let covered = target.map_or(0., |target| overlap(place, target));
        let others: f32 = taken.iter().map(|other| overlap(place, *other)).sum();
        covered * 4. + others * 2. + overlap(place, arrow)
    };
    let mut best = clamped(point(right, below), label, within);
    let mut least = f32::INFINITY;
    for origin in wanted {
        let place = clamped(origin, label, within);
        let moved =
            f32::from((place.origin.x - origin.x).abs() + (place.origin.y - origin.y).abs());
        let cost = hides(place) + moved * 0.5;
        if cost < least {
            (best, least) = (place, cost);
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use gpui_kit::size as area;

    use gpui_kit::px;

    use super::*;

    const LABEL: Size<Pixels> = Size {
        width: px(92.),
        height: px(22.),
    };

    fn phone() -> Bounds<Pixels> {
        Bounds::new(point(px(100.), px(50.)), area(px(196.), px(427.)))
    }

    fn inside(place: Bounds<Pixels>) -> bool {
        let phone = phone();
        place.left() >= phone.left()
            && place.top() >= phone.top()
            && place.right() <= phone.right()
            && place.bottom() <= phone.bottom()
    }

    #[test]
    fn a_label_never_leaves_the_picture_and_never_hides_the_element() {
        let phone = phone();
        for across in 0..=8 {
            for down in 0..=16 {
                let tip = phone.origin
                    + point(
                        phone.size.width * (across as f32 / 8.),
                        phone.size.height * (down as f32 / 16.),
                    );
                let half = point(px(20.), px(13.));
                let target = Bounds::new(tip - half, area(px(40.), px(26.))).intersect(&phone);
                let placed = place(LABEL, tip, Some(target), &[], phone);
                assert!(inside(placed), "{tip:?} {placed:?}");
                assert_eq!(overlap(placed, target), 0., "{tip:?} {placed:?}");
            }
        }
    }

    #[test]
    fn a_wide_button_keeps_its_words_free() {
        let phone = phone();
        for top in [60., 200., 340., 440.] {
            let button = Bounds::new(point(px(112.), px(top)), area(px(172.), px(26.)));
            let placed = place(LABEL, button.center(), Some(button), &[], phone);
            assert!(inside(placed));
            assert_eq!(overlap(placed, button), 0., "{top} {placed:?}");
        }
    }

    #[test]
    fn two_labels_do_not_lie_on_each_other() {
        let tip = phone().center();
        let first = place(LABEL, tip, None, &[], phone());
        let second = place(LABEL, tip + point(px(4.), px(4.)), None, &[first], phone());
        assert_eq!(overlap(first, second), 0.);
    }

    #[test]
    fn a_label_wider_than_the_room_stays_at_its_left_edge() {
        let narrow = Bounds::new(point(px(10.), px(10.)), area(px(60.), px(140.)));
        let placed = place(LABEL, point(px(30.), px(60.)), None, &[], narrow);
        assert_eq!(placed.left(), narrow.left());
    }
}
