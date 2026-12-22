const STEPS: [f64; 5] = [1.0, 2.0, 2.5, 5.0, 10.0];
const THIN: char = '\u{202f}';

#[derive(Clone, Debug, PartialEq)]
pub struct Scale {
    pub low: f64,
    pub high: f64,
    pub step: f64,
}

impl Scale {
    pub fn over(low: f64, high: f64, most: usize, from_zero: bool) -> Self {
        let (mut low, mut high) = (low.min(high), low.max(high));
        if !low.is_finite() || !high.is_finite() {
            (low, high) = (0.0, 1.0);
        }
        if from_zero {
            low = low.min(0.0);
            high = high.max(0.0);
        }
        if high - low < f64::EPSILON * high.abs().max(1.0) {
            let room = if high == 0.0 { 1.0 } else { high.abs() * 0.5 };
            low = if from_zero && high > 0.0 {
                0.0
            } else {
                low - room
            };
            high += room;
        }
        let step = nice((high - low) / most.max(1) as f64);
        Self {
            low: (low / step + 1e-9).floor() * step,
            high: (high / step - 1e-9).ceil() * step,
            step,
        }
    }

    pub fn share(&self, value: f64) -> f32 {
        ((value - self.low) / (self.high - self.low)) as f32
    }

    pub fn ticks(&self) -> Vec<f64> {
        let count = ((self.high - self.low) / self.step).round();
        (0..=count as usize)
            .map(|ix| {
                let value = self.low + self.step * ix as f64;
                if value.abs() < self.step * 1e-6 {
                    0.0
                } else {
                    value
                }
            })
            .collect()
    }

    pub fn write(&self, value: f64) -> String {
        let most = self.high.abs().max(self.low.abs());
        if most >= 10_000.0 {
            let (over, sign) = scaled(most);
            let digits = digits(self.step / over);
            return if value == 0.0 {
                "0".to_owned()
            } else {
                format!("{}{sign}", grouped(value / over, digits))
            };
        }
        grouped(value, digits(self.step))
    }
}

fn nice(rough: f64) -> f64 {
    let power = 10f64.powf(rough.log10().floor());
    let share = rough / power;
    let step = STEPS.iter().find(|step| share <= **step + 1e-9);
    step.unwrap_or(&10.0) * power
}

fn scaled(most: f64) -> (f64, &'static str) {
    if most >= 1e9 {
        (1e9, "B")
    } else if most >= 1e6 {
        (1e6, "M")
    } else {
        (1e3, "K")
    }
}

fn digits(step: f64) -> usize {
    (0..6)
        .find(|digits| {
            let scaled = step * 10f64.powi(*digits);
            (scaled - scaled.round()).abs() < 1e-6 * scaled.abs().max(1.0)
        })
        .map_or(6, |digits| usize::try_from(digits).unwrap_or(0))
}

fn grouped(value: f64, digits: usize) -> String {
    let text = format!("{:.*}", digits, value.abs());
    let (whole, rest) = match text.split_once('.') {
        Some((whole, rest)) => (whole.to_owned(), format!(".{rest}")),
        None => (text, String::new()),
    };
    let mut spaced = String::new();
    for (ix, digit) in whole.chars().enumerate() {
        if ix > 0 && (whole.len() - ix).is_multiple_of(3) && whole.len() > 3 {
            spaced.push(THIN);
        }
        spaced.push(digit);
    }
    let is_zero = spaced
        .chars()
        .chain(rest.chars())
        .all(|it| "0.".contains(it));
    let minus = if value < 0.0 && !is_zero { "−" } else { "" };
    format!("{minus}{spaced}{rest}")
}

pub fn exact(value: f64, unit: &str) -> String {
    let digits = digits(value).min(match value.abs() {
        size if size >= 1000.0 => 0,
        size if size >= 100.0 => 1,
        size if size >= 1.0 => 2,
        _ => 4,
    });
    let text = grouped(value, digits);
    let text = if text.contains('.') {
        text.trim_end_matches('0').trim_end_matches('.').to_owned()
    } else {
        text
    };
    with_unit(&text, unit)
}

pub fn with_unit(text: &str, unit: &str) -> String {
    match unit {
        "" => text.to_owned(),
        "%" | "°" | "×" | "x" => format!("{text}{unit}"),
        "$" | "€" | "£" => match text.strip_prefix('−') {
            Some(rest) => format!("−{unit}{rest}"),
            None => format!("{unit}{text}"),
        },
        _ => format!("{text}\u{a0}{unit}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_axis_has_few_round_steps_that_hold_every_value() {
        for (low, high) in [
            (0.0, 7.0),
            (3.2, 981.0),
            (-14.0, 22.0),
            (0.001, 0.0092),
            (120_000.0, 2_400_000.0),
            (5.0, 5.0),
            (0.0, 0.0),
            (-3.0, -1.0),
        ] {
            let scale = Scale::over(low, high, 4, true);
            let ticks = scale.ticks();
            assert!(
                scale.low <= low && scale.high >= high,
                "{low} {high} {scale:?}"
            );
            assert!((2..=6).contains(&ticks.len()), "{low} {high} {ticks:?}");
            assert!(ticks.iter().any(|tick| *tick == 0.0));
        }
    }

    #[test]
    fn numbers_are_written_for_people() {
        let scale = Scale::over(0.0, 48_000.0, 4, true);
        let words: Vec<String> = scale
            .ticks()
            .iter()
            .map(|tick| scale.write(*tick))
            .collect();
        assert_eq!(words, ["0", "20K", "40K", "60K"]);
        assert_eq!(exact(68_833.0, ""), "68\u{202f}833");
        assert_eq!(exact(-0.25, "%"), "−0.25%");
        assert_eq!(exact(12.5, "ms"), "12.5\u{a0}ms");
        assert_eq!(exact(-40.0, "$"), "−$40");
        assert_eq!(exact(3.0, "s"), "3\u{a0}s");
    }

    #[test]
    fn values_that_are_not_numbers_do_not_break_the_axis() {
        let scale = Scale::over(f64::INFINITY, f64::NAN, 4, true);
        assert!(scale.low.is_finite() && scale.high > scale.low);
    }
}
