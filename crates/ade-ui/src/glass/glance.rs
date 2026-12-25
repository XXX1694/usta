use ade_devices::live::Area;

const ACROSS: usize = 24;
const DOWN: usize = 48;
const ANOTHER_TONE: u8 = 24;
const STRONGLY: f32 = 0.5;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Glance {
    tones: Vec<u8>,
}

fn cells(from: f32, length: f32, count: usize) -> std::ops::Range<usize> {
    let whole = count as f32;
    let first = ((from.clamp(0., 1.) * whole).floor() as usize).min(count - 1);
    let last = ((from + length).clamp(0., 1.) * whole).ceil() as usize;
    first..last.clamp(first + 1, count)
}

impl Glance {
    pub(super) fn of(size: (usize, usize), tone: impl Fn(usize, usize) -> u8) -> Self {
        let middle = |cell: usize, count: usize, side: usize| (2 * cell + 1) * side / (2 * count);
        let tones = (0..DOWN)
            .flat_map(|down| (0..ACROSS).map(move |across| (across, down)))
            .map(|(across, down)| tone(middle(across, ACROSS, size.0), middle(down, DOWN, size.1)))
            .collect();
        Self { tones }
    }

    pub(super) fn is_another(&self, later: &Self, area: Area) -> bool {
        let across = cells(area.left, area.width, ACROSS);
        let down = cells(area.top - area.height, area.height * 3., DOWN);
        let count = across.len() * down.len();
        let changed = down
            .flat_map(|down| across.clone().map(move |across| down * ACROSS + across))
            .filter(|at| self.tones[*at].abs_diff(later.tones[*at]) > ANOTHER_TONE)
            .count();
        changed as f32 >= count as f32 * STRONGLY
    }

    pub(super) fn share_changed(&self, later: &Self) -> f32 {
        let both = self.tones.iter().zip(&later.tones);
        let changed = both.filter(|(one, other)| one.abs_diff(**other) > ANOTHER_TONE);
        changed.count() as f32 / self.tones.len() as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIELD: Area = Area {
        left: 0.1,
        top: 0.5,
        width: 0.8,
        height: 0.06,
    };

    fn picture(tone: impl Fn(usize, usize) -> u8) -> Glance {
        Glance::of((240, 480), tone)
    }

    #[test]
    fn a_new_screen_is_another_one_and_a_pressed_or_filled_field_is_not() {
        let before = picture(|_, _| 240);
        let pressed = picture(|_, y| if (240..269).contains(&y) { 190 } else { 240 });
        assert!(!before.is_another(&before, FIELD));
        assert!(!before.is_another(&pressed, FIELD));
        let next = picture(|x, y| if (x / 20 + y / 20) % 3 == 0 { 240 } else { 60 });
        assert!(before.is_another(&next, FIELD));
        let below = picture(|_, y| if y > 400 { 10 } else { 240 });
        assert!(
            !before.is_another(&below, FIELD),
            "only what lies there counts"
        );
    }

    #[test]
    fn a_clock_that_ticks_is_no_change_and_a_list_that_scrolls_is_one() {
        let list = |by: usize| picture(move |_, y| if (y + by) / 40 % 2 == 0 { 240 } else { 90 });
        let ticks = picture(|x, y| match (x, y) {
            (20..60, 0..10) => 90,
            (_, y) => [240, 90][y / 40 % 2],
        });
        assert!(list(0).share_changed(&ticks) < 0.02);
        assert!(list(0).share_changed(&list(30)) > 0.4);
        assert!(list(0).share_changed(&list(0)) < f32::EPSILON);
    }

    #[test]
    fn an_element_at_the_edge_has_cells_too() {
        let (before, after) = (picture(|_, _| 0), picture(|_, _| 255));
        for (left, top) in [(0., 0.), (0.99, 0.99), (1., 1.), (-0.2, -0.2)] {
            let area = Area {
                left,
                top,
                width: 0.01,
                height: 0.01,
            };
            assert!(before.is_another(&after, area), "{left} {top}");
        }
    }
}
