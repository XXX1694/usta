use ade_words as say;
use gpui_kit::{Hsla, white};

use super::pairs::{MARK, everywhere, least_of_text};
use super::shade::{Shade, ratio, readable};
use super::{Accent, Look, colour};

const APART: f64 = 25.0;
const GREY: f64 = 0.03;
const NEARLY_BLACK: Shade = Shade {
    light: 0.115,
    chroma: 0.0,
    hue: 0.0,
};
const HOVER: f64 = 0.07;
const PRESSED: f64 = 0.1;

pub const READY: [&str; 7] = [
    "#3aa9e0", "#5b8def", "#7c7cf2", "#a377ee", "#d16fc6", "#86b03c", "#a8a8a8",
];

const NAMES: [fn() -> &'static str; 7] = [
    say::settings::sky,
    say::settings::blue,
    say::settings::indigo,
    say::settings::violet,
    say::settings::orchid,
    say::settings::moss,
    say::settings::silver,
];

pub fn place_of(accent: Option<&str>) -> Option<usize> {
    let ready = |accent: &str| READY.iter().position(|ready| *ready == accent);
    accent.map(|accent| ready(accent).unwrap_or(READY.len()))
}

pub fn name_of(place: Option<usize>) -> &'static str {
    let Some(place) = place else {
        return say::settings::as_in_the_theme();
    };
    let ready = NAMES.get(place);
    ready.map_or_else(say::settings::your_own, |name| name())
}

pub(crate) fn sample(place: Option<usize>, look: &Look) -> Option<Hsla> {
    let Some(place) = place else {
        return Some(super::named(&look.id).unwrap_or(look).accent.mark);
    };
    let wanted = READY.get(place).and_then(|written| colour(written))?;
    let shown = dyed(look, wanted).map(|dyed| dyed.accent.mark);
    Some(shown.unwrap_or(wanted))
}

fn means_something(wanted: Shade, look: &Look) -> bool {
    let taken = [look.state.waits, look.state.failed].map(Shade::of);
    wanted.chroma > GREY && taken.iter().any(|taken| wanted.apart(*taken) < APART)
}

pub(crate) fn dyed(look: &Look, wanted: Hsla) -> Option<Look> {
    if means_something(Shade::of(wanted), look) {
        return None;
    }
    let places = everywhere(look);
    let agent = readable(wanted, &places, least_of_text(look))?;
    let mark = readable(wanted, &places, MARK)?;
    let shade = Shade::of(agent);
    let hover = if look.is_dark { HOVER } else { -HOVER };
    let black = NEARLY_BLACK.color();
    let on_agent = match ratio(black, agent) > ratio(white(), agent) {
        true => black,
        false => white(),
    };
    Some(Look {
        accent: Accent {
            agent,
            agent_hover: shade.lighter(hover).color(),
            agent_pressed: shade.lighter(-PRESSED).color(),
            on_agent,
            mark,
            selection: mark.alpha(look.accent.selection.a),
            ring: look.accent.ring,
        },
        ..look.clone()
    })
}

pub(super) fn with(look: &Look, accent: Option<&str>) -> Look {
    let wanted = accent.and_then(colour);
    let dyed = wanted.and_then(|wanted| dyed(look, wanted));
    dyed.unwrap_or_else(|| look.clone())
}

#[cfg(test)]
mod tests {
    use super::super::pairs::TEXT;
    use super::super::shade::reads_on;
    use super::super::{held, usual};
    use super::*;

    #[test]
    fn every_ready_accent_reads_in_every_look() {
        for look in held() {
            for accent in READY {
                let dyed = dyed(look, colour(accent).unwrap());
                let dyed = dyed.unwrap_or_else(|| panic!("{accent} in {}", look.id));
                let places = everywhere(look);
                assert!(reads_on(dyed.accent.agent, &places, least_of_text(look)));
                assert!(reads_on(dyed.accent.mark, &places, MARK));
                assert!(ratio(dyed.accent.on_agent, dyed.accent.agent) >= TEXT);
                assert_eq!(dyed.ground, look.ground);
                assert_eq!(dyed.state, look.state);
            }
        }
    }

    #[test]
    fn a_colour_that_means_something_else_is_not_an_accent() {
        for taken in ["#f7b53c", "#ff7a7a", "#e0a020", "#d03030"] {
            assert!(dyed(usual(), colour(taken).unwrap()).is_none(), "{taken}");
        }
        let usual = usual();
        assert_eq!(with(usual, Some("#f7b53c")).accent, usual.accent);
        assert_eq!(with(usual, Some("not a colour")).accent, usual.accent);
        assert_eq!(with(usual, None).accent, usual.accent);
        assert_ne!(with(usual, Some(READY[1])).accent, usual.accent);
    }
}
