use gpui_kit::Hsla;

use super::super::super::shade::{apart, over};
use super::super::super::{hex, ready, usual};
use super::super::{Desk, behind, seen};
use super::desks;

const PARTS: f32 = 6.0;
const COLOURS_APART: f32 = 15.0;
const LEVELS_APART: f32 = 5.0;

fn glassy() -> impl Iterator<Item = Desk> {
    desks().into_iter().filter(|desk| !desk.eyes.more_contrast)
}

#[test]
fn what_waits_is_one_warm_sheet_that_parts_from_the_pane_over_any_desk() {
    let mut least = f32::MAX;
    for look in ready() {
        assert_eq!(look.glass.card_lit.a, look.glass.card.a, "{}", look.id);
        assert_ne!(look.glass.card_lit, look.glass.card, "{}", look.id);
        for desk in glassy() {
            let glass = seen(look, desk).glass;
            for behind in behind() {
                let pane = over(glass.pane, over(glass.window, behind));
                let island = over(glass.card_lit, pane);
                let parts = apart(island, pane);
                least = least.min(parts);
                assert!(parts >= PARTS, "{} {desk:?}: {parts:.1}", look.id);
                let plain = apart(over(glass.card, pane), pane);
                assert!(parts > plain, "{}: no warmer than a card", look.id);
                let field = over(glass.window, behind);
                let (waits, beside) = (over(glass.card_lit, field), over(glass.card, field));
                let among = apart(waits, beside);
                least = least.min(among);
                let told = format!("{} {desk:?}: {among:.1} from a card beside it", look.id);
                assert!(among >= PARTS, "{told}");
            }
        }
    }
    assert!(least < PARTS * 2.5, "it is a tint, not a light: {least:.1}");
}

fn nearest(inks: [Hsla; 6]) -> f32 {
    let pairs =
        (0..inks.len()).flat_map(|one| (one + 1..inks.len()).map(move |other| (one, other)));
    let far = pairs.map(|(one, other)| apart(inks[one], inks[other]));
    far.fold(f32::MAX, f32::min)
}

#[test]
fn the_signs_of_sessions_keep_their_colours_on_glass() {
    for look in ready() {
        let written = look.sessions.inks;
        assert!(
            nearest(written) >= COLOURS_APART,
            "{}: {}",
            look.id,
            nearest(written)
        );
        for desk in desks() {
            let seen = seen(look, desk);
            assert_eq!(seen.sessions.inks, written, "{} {desk:?}", look.id);
        }
    }
    assert_eq!(hex(usual().session_words[0]), hex(usual().sessions.inks[0]));
}

#[test]
fn the_three_levels_of_text_stay_apart_on_glass() {
    for look in ready() {
        for desk in glassy() {
            let ink = seen(look, desk).ink;
            let levels = [apart(ink.text, ink.soft), apart(ink.soft, ink.quiet)];
            for level in levels {
                assert!(level >= LEVELS_APART, "{} {desk:?}: {levels:?}", look.id);
            }
        }
    }
    let tinted = glassy().find(|desk| !desk.is_clear()).unwrap_or_default();
    let black = seen(usual(), tinted).ink;
    assert_eq!(hex(black.quiet), "#aeaeae", "what waits moves no ink");
}
