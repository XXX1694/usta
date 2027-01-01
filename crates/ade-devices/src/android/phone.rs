use super::QUICK;
use super::avd::{self, Avd};
use super::link::Link;

const MODEL: &str = "ro.product.model";
const SIZE: &str = "size:";
const DENSITY: &str = "density:";

pub(super) const OFFLINE: &str = "The phone does not answer. Unlock it and check the cable.";
pub(super) const GONE: &str = "The phone is gone. Check the cable.";
pub(super) const FORBIDDEN: &str = "The phone does not allow USB debugging any more.";
pub(super) const NO_SETTINGS: &str =
    "This is the phone of a person, its settings stay as they are. Use an emulator for this.";

fn last_after<'a>(said: &'a str, sign: &str) -> Option<&'a str> {
    said.lines()
        .filter_map(|line| line.split_once(sign))
        .map(|(_, value)| value.trim())
        .next_back()
}

fn sides(size: &str) -> Option<(i32, i32)> {
    let (width, height) = size.split_once('x')?;
    Some((width.parse().ok()?, height.parse().ok()?))
}

pub(super) fn panel(link: &Link) -> Option<(i32, i32)> {
    let size = link.shell(&["wm", "size"], QUICK).ok()?;
    last_after(&size, SIZE).and_then(sides)
}

pub(super) fn described(link: &Link) -> Avd {
    let asked = |words: &[&str]| link.shell(words, QUICK).unwrap_or_default();
    let panel = panel(link);
    let density = asked(&["wm", "density"]);
    Avd {
        model: asked(&["getprop", MODEL]).trim().to_owned(),
        ..avd::of_a_phone(
            panel,
            last_after(&density, DENSITY).and_then(|density| density.parse().ok()),
            &asked(&["dumpsys", "display"]),
        )
    }
}

pub(super) fn why_lost(said: &str) -> &'static str {
    if said.contains("unauthorized") {
        FORBIDDEN
    } else if said.contains("not found") || said.contains("no devices") {
        GONE
    } else {
        OFFLINE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_size_that_was_changed_wins_over_the_physical_one() {
        let said = "Physical size: 1440x3120\nOverride size: 1080x2340\n";
        assert_eq!(last_after(said, SIZE).and_then(sides), Some((1080, 2340)));
        assert_eq!(last_after("", SIZE), None);
    }

    #[test]
    fn a_lost_phone_is_told_by_what_adb_says() {
        assert_eq!(why_lost("adb: device 'R58' not found"), GONE);
        assert_eq!(why_lost("adb: device unauthorized."), FORBIDDEN);
        assert_eq!(why_lost("adb: device offline"), OFFLINE);
    }
}
