const REACH: f32 = 2.0;

pub(super) struct Taps {
    pub count: usize,
    pub first: Vec<i32>,
    pub weights: Vec<f32>,
}

impl Taps {
    pub(super) fn between(from: usize, to: usize) -> Self {
        let scale = from as f32 / to as f32;
        let wide = scale.max(1.0);
        let reach = REACH * wide;
        let count = (reach * 2.0).ceil() as usize + 1;
        let mut first = Vec::with_capacity(to);
        let mut weights = Vec::with_capacity(to * count);
        for at in 0..to {
            let middle = (at as f32 + 0.5) * scale;
            let start = (middle - reach).floor();
            let taps: Vec<f32> = (0..count)
                .map(|tap| lanczos((start + tap as f32 + 0.5 - middle) / wide))
                .collect();
            let sum: f32 = taps.iter().sum();
            first.push(start as i32);
            weights.extend(taps.into_iter().map(|tap| tap / sum));
        }
        Self {
            count,
            first,
            weights,
        }
    }
}

fn lanczos(x: f32) -> f32 {
    let x = x.abs();
    if x >= REACH {
        return 0.0;
    }
    sinc(x) * sinc(x / REACH)
}

fn sinc(x: f32) -> f32 {
    if x < 1e-5 {
        return 1.0;
    }
    let turned = std::f32::consts::PI * x;
    turned.sin() / turned
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_pixel_gets_the_whole_light_and_looks_at_its_own_place() {
        for (from, to) in [(1206, 600), (2622, 1304), (400, 400), (300, 700)] {
            let taps = Taps::between(from, to);
            assert_eq!(taps.first.len(), to);
            for (at, weights) in taps.weights.chunks(taps.count).enumerate() {
                let sum: f32 = weights.iter().sum();
                assert!((sum - 1.0).abs() < 1e-3, "{from} to {to} at {at}: {sum}");
                let middle = (at as f32 + 0.5) * from as f32 / to as f32;
                let seen: f32 = weights
                    .iter()
                    .enumerate()
                    .map(|(tap, weight)| (taps.first[at] as f32 + tap as f32 + 0.5) * weight)
                    .sum();
                assert!((seen - middle).abs() < 0.6, "{from} to {to} at {at}");
            }
        }
    }

    #[test]
    fn a_picture_of_the_same_size_is_left_as_it_is() {
        let taps = Taps::between(50, 50);
        for (at, weights) in taps.weights.chunks(taps.count).enumerate() {
            let own = usize::try_from(at as i32 - taps.first[at]).unwrap_or_default();
            assert!((weights[own] - 1.0).abs() < 1e-4);
        }
    }
}
