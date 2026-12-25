use std::f32::consts::PI;

const LEFT: f32 = 10.0;
const REACH: f32 = 520.0;
const TOP: f32 = 110.0;
const ARCH: f32 = 58.0;
const ARCHED: f32 = 0.75;
const HANGS: f32 = 262.0;
const SPREADS: f32 = 86.0;
const IN_A_ROW: usize = 12;
const FIRST: usize = 10;
const SECOND: usize = 14;
pub(super) const MOST: usize = 40;
const QUILL: f32 = 0.92;
const NEAR: f32 = 12.0;

type Spot = (f32, f32);

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Perch {
    pub root: Spot,
    pub long: f32,
    pub points: f32,
}

fn mix(from: f32, to: f32, share: f32) -> f32 {
    from + (to - from) * share
}

fn share(index: usize, count: usize) -> f32 {
    index as f32 / count.saturating_sub(1).max(1) as f32
}

impl Perch {
    fn on_the_bone(at: f32, long: f32, lifted: f32) -> Self {
        Self {
            root: (
                LEFT + REACH * at,
                TOP - ARCH * (ARCHED * PI * at).sin() - lifted,
            ),
            long,
            points: HANGS + SPREADS * at * at,
        }
    }

    pub(super) fn side(&self) -> f32 {
        self.long / QUILL
    }

    fn tip(&self) -> Spot {
        let (sin, cos) = self.points.to_radians().sin_cos();
        (self.root.0 + self.long * cos, self.root.1 - self.long * sin)
    }

    fn far_from(&self, spot: Spot) -> f32 {
        let (root, tip) = (self.root, self.tip());
        let (across, down) = (tip.0 - root.0, tip.1 - root.1);
        let along = (spot.0 - root.0) * across + (spot.1 - root.1) * down;
        let share = (along / (self.long * self.long)).clamp(0.0, 1.0);
        let nearest = (root.0 + across * share, root.1 + down * share);
        (spot.0 - nearest.0).hypot(spot.1 - nearest.1)
    }
}

pub(super) fn wing(count: usize) -> Vec<Perch> {
    let count = count.min(MOST);
    if count == 1 {
        return vec![Perch {
            root: (LEFT, TOP + ARCH),
            long: 110.0,
            points: 45.0,
        }];
    }
    if count <= IN_A_ROW {
        let empty = IN_A_ROW - count;
        let perch = |index: usize| {
            let at = share(index + empty, IN_A_ROW);
            Perch::on_the_bone(at * 0.92 + 0.04, mix(74.0, 128.0, at), 0.0)
        };
        return (0..count).map(perch).collect();
    }
    let second = SECOND.min(count - FIRST);
    let covers = count - FIRST - second;
    let covers = (0..covers).map(|index| {
        let at = share(index, covers);
        Perch::on_the_bone(0.02 + at * 0.56, 44.0, 26.0)
    });
    let second = (0..second).map(|index| {
        let at = share(index, second);
        Perch::on_the_bone(0.02 + at * 0.56, mix(80.0, 100.0, at), 0.0)
    });
    let first = (0..FIRST).map(|index| {
        let at = share(index, FIRST);
        Perch::on_the_bone(0.62 + at * 0.36, mix(104.0, 136.0, at), 0.0)
    });
    covers.chain(second).chain(first).collect()
}

pub(super) fn under(perches: &[Perch], spot: Spot) -> Option<usize> {
    let far = perches.iter().map(|perch| perch.far_from(spot));
    let nearest = far
        .enumerate()
        .min_by(|one, other| one.1.total_cmp(&other.1));
    nearest
        .filter(|(_, far)| *far <= NEAR)
        .map(|(index, _)| index)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wing_grows_to_the_right_and_stays_in_its_room() {
        for count in 1..=60 {
            let perches = wing(count);
            assert_eq!(perches.len(), count.min(MOST));
            for perch in &perches {
                let (x, y) = perch.tip();
                assert!((-20.0..=672.0).contains(&x), "{count}: {perch:?} to {x}");
                assert!((0.0..=240.0).contains(&y), "{count}: {perch:?} to {y}");
            }
        }
        let row = wing(8);
        assert!(row.windows(2).all(|pair| pair[1].root.0 > pair[0].root.0));
        assert!((row[7].long - 128.0).abs() < 0.01);
    }

    #[test]
    fn a_click_finds_the_feather_under_it_and_nothing_far_away() {
        let perches = wing(8);
        for (index, perch) in perches.iter().enumerate() {
            let tip = perch.tip();
            assert_eq!(under(&perches, tip), Some(index));
        }
        assert_eq!(under(&perches, (10.0, 230.0)), None);
    }
}
