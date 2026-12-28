use ade_core::Glass as Stop;

use super::super::shade::ratio;
use super::super::{ready, usual};
use super::*;
use crate::desk::{Behind, Eyes};

const PARTS: f32 = 1.3;
const POINTED: f32 = 1.12;
const MOST: f32 = 1.45;
const NEAR: f32 = 0.005;

fn desks() -> Vec<Desk> {
    let stops = [Stop::Tinted, Stop::Clear];
    let eyes = [false, true].map(|more_contrast| Eyes {
        less_clear: false,
        more_contrast,
    });
    let all = stops.into_iter().flat_map(|stop| {
        eyes.map(|eyes| Desk {
            behind: Behind::Blurred,
            stop,
            eyes,
            full_screen: false,
        })
    });
    all.collect()
}

#[test]
fn the_two_drawn_looks_say_their_glass_and_the_others_get_it_by_the_rule() {
    let black = usual();
    assert_eq!(super::super::hex(black.glass.window), "#0000009e");
    assert_eq!(super::super::hex(black.glass.pane), "#050505f5");
    for look in ready() {
        let glass = look.glass;
        assert_eq!(glass.overlay.a, 1.0, "{} covers what it lies on", look.id);
        assert_eq!(glass.field.a, 1.0, "{} has a field of its own", look.id);
        assert!(glass.window.a < glass.chrome.a, "{}", look.id);
        assert!(glass.clear.a < glass.window.a, "{}", look.id);
        assert!(glass.chrome.a < glass.card.a, "{}", look.id);
        assert!(glass.card.a < glass.pane.a, "{}", look.id);
        assert!(glass.pane.a < 1.0, "{}", look.id);
        assert_eq!(thin(glass.pane, 1.), look.ground.page, "{}", look.id);
    }
}

#[test]
fn the_hairline_parts_an_island_from_the_field_and_from_its_own_fill() {
    let mut all = desks();
    all.push(Desk::default());
    let mut lost = Vec::new();
    for look in ready() {
        for desk in &all {
            let glass = seen(look, *desk).glass;
            let fields = match desk.shows_through() {
                true => [white(), black()].map(|behind| over(glass.window, behind)),
                false => [glass.field; 2],
            };
            for field in fields {
                for island in [glass.chrome, glass.card, glass.pane] {
                    let fill = over(island, field);
                    let hair = over(glass.hair, fill);
                    let parts = ratio(hair, field).min(ratio(hair, fill));
                    if parts < PARTS {
                        lost.push(format!("{} {desk:?}: {parts:.2}", look.id));
                    }
                }
            }
        }
    }
    assert!(lost.is_empty(), "{}", lost.join("\n"));
}

fn unread(told: &str, sheets: &[Hsla], inks: &[(&str, Hsla, f32)]) -> Vec<String> {
    let pairs = sheets
        .iter()
        .flat_map(|sheet| inks.iter().map(move |ink| (sheet, ink)));
    let lost = pairs.filter(|(sheet, (_, ink, least))| ratio(*ink, **sheet) < *least);
    let said = lost.map(|(sheet, (name, ink, least))| {
        let found = ratio(*ink, *sheet);
        format!(
            "{told}: {name} is {found:.2}, under {least:.2}, on {}",
            super::super::hex(*sheet)
        )
    });
    said.collect()
}

#[test]
fn every_ink_reads_on_every_island_over_a_white_and_over_a_black_desktop() {
    let mut lost = Vec::new();
    for look in ready() {
        for desk in desks() {
            let seen = seen(look, desk);
            let told = format!("{} {desk:?}", look.id);
            let least = match desk.eyes.more_contrast {
                true => pairs::HIGH,
                false => pairs::least_of_text(look),
            };
            let as_on_the_page = |ink: Hsla| ratio(ink, look.ground.page) - NEAR;
            let (amber, word) = match seen.is_dark {
                true => (least, seen.state.waits),
                false => (pairs::MARK, seen.state.waits_pressed),
            };
            let pale = [
                (
                    "text at rest",
                    seen.ink.at_rest,
                    as_on_the_page(look.ink.at_rest),
                ),
                (
                    "a word that is off",
                    seen.ink.off,
                    as_on_the_page(look.ink.off),
                ),
            ];
            let words = [
                ("text", seen.ink.text, least),
                ("soft text", seen.ink.soft, least),
                ("quiet text", seen.ink.quiet, least),
            ];
            let on_a_sheet = [
                ("idle text", seen.ink.idle, least),
                ("the accent", seen.accent.agent, least),
                ("amber", seen.state.waits, amber),
                ("a word in amber", word, least),
                ("red", seen.state.failed, least),
                ("green", seen.state.passed, least),
                ("plain code", seen.code.text, least),
                ("a comment", seen.code.comment, least),
                ("a mark", seen.accent.mark, pairs::MARK),
                ("a control", seen.ink.control, pairs::MARK),
                ("the edge of a field", seen.line.field, pairs::MARK),
            ];
            let marks = [
                ("the accent", seen.accent.agent, pairs::MARK),
                ("the sign of an agent", seen.accent.mark, pairs::MARK),
                ("amber", seen.state.waits, pairs::MARK),
                ("a word in amber", word, pairs::MARK),
                ("red", seen.state.failed, pairs::MARK),
                ("green", seen.state.passed, pairs::MARK),
                ("a control", seen.ink.control, pairs::MARK),
            ];
            let sheets = seen.glass.sheets();
            assert_eq!(
                (sheets.plain.len(), sheets.hovered.len(), sheets.held.len()),
                (12, 4, 8),
                "three islands, a plate under the pointer and two that are held, over four desks"
            );
            lost.extend(unread(&told, &sheets.plain, &on_a_sheet));
            lost.extend(unread(&told, &sheets.every(), &words));
            lost.extend(unread(&told, &sheets.every(), &pale));
            lost.extend(unread(&told, &sheets.plated(), &marks));
            let idle = seen.ink.idle;
            lost.extend(unread(
                &told,
                &sheets.hovered,
                &[("idle text under the pointer", idle, least)],
            ));
            lost.extend(unread(
                &told,
                &sheets.held,
                &[("idle text on a held plate", idle, pairs::MARK)],
            ));
        }
    }
    assert!(
        lost.is_empty(),
        "{} are not read:\n{}",
        lost.len(),
        lost.join("\n")
    );
}

#[test]
fn without_glass_no_ink_moves_and_more_contrast_firms_the_islands() {
    for look in ready() {
        let plain = seen(look, Desk::default());
        assert_eq!(plain.ink, look.ink, "{}", look.id);
        assert_eq!(plain.glass, look.glass, "{}", look.id);
        let firm = seen(
            look,
            Desk {
                behind: Behind::Blurred,
                stop: Stop::Tinted,
                eyes: Eyes {
                    less_clear: false,
                    more_contrast: true,
                },
                full_screen: false,
            },
        );
        assert!(firm.glass.pane.a >= FIRMEST && firm.glass.chrome.a >= FIRM);
        assert!(firm.glass.hair.a > look.glass.hair.a);
        assert!(firm.glass.window.a > look.glass.window.a);
    }
}

#[test]
fn a_theme_of_ones_own_gets_its_glass_from_its_own_page() {
    let text = "format = 1\nname = \"Navy\"\nbase = \"black\"\n[ground]\npage = \"#0a1030\"\n";
    let own = super::super::own::Own::read("navy", text).ok().unwrap();
    assert_eq!(super::super::hex(own.look.glass.pane), "#0a1030f5");
    let kept = "format = 1\nname = \"Mine\"\nbase = \"black\"\n[glass]\nhair = \"#ffffff40\"\n";
    let own = super::super::own::Own::read("mine", kept).ok().unwrap();
    assert_eq!(super::super::hex(own.look.glass.hair), "#ffffff40");
    assert_eq!(own.look.glass.pane, usual().glass.pane);
}

#[test]
fn a_plate_parts_from_the_sheet_it_lies_on_over_any_desk() {
    let mut all = desks();
    all.push(Desk::default());
    let mut lost = Vec::new();
    for look in ready() {
        for desk in &all {
            let glass = seen(look, *desk).glass;
            let fields = match desk.shows_through() {
                true => behind().map(|behind| over(glass.window, behind)).to_vec(),
                false => vec![glass.field],
            };
            for field in fields {
                let sheet = over(glass.chrome, field);
                let plates = [glass.plate, glass.plate_lit, glass.plate_down];
                let [hover, chosen, pressed] = plates.map(|plate| ratio(over(plate, sheet), sheet));
                let is_seen = hover >= POINTED && chosen >= PARTS && pressed > chosen;
                let is_quiet = hover < chosen && chosen <= MOST;
                let is_told = is_seen && is_quiet;
                if !is_told {
                    let found = format!("{hover:.2} {chosen:.2} {pressed:.2}");
                    lost.push(format!("{} {desk:?}: {found}", look.id));
                }
            }
        }
    }
    assert!(lost.is_empty(), "{}", lost.join("\n"));
}

#[test]
fn what_lies_under_a_plate_is_the_sheet_made_solid() {
    let glass = usual().glass;
    let solid = glass.solid(Material::Chrome);
    assert_eq!((solid.a, thin(solid, glass.chrome.a)), (1.0, glass.chrome));
    assert_eq!(
        glass.beneath(glass.plate, Material::Chrome),
        over(glass.plate, solid)
    );
    assert_eq!(glass.beneath(glass.plate, Material::Chrome).a, 1.0);
}

#[test]
fn the_inks_keep_their_order_on_glass() {
    let read = |ink: &Ink, page: Hsla| {
        let scale = [
            ink.text,
            ink.soft,
            ink.quiet,
            ink.idle,
            ink.at_rest,
            ink.off,
        ];
        scale.map(|ink| ratio(ink, page))
    };
    for look in ready() {
        let page = look.ground.page;
        let before = read(&look.ink, page);
        for desk in desks() {
            let after = read(&seen(look, desk).ink, page);
            for at in 1..before.len() {
                let was_in_order = before[at - 1] >= before[at];
                let is_in_order = after[at - 1] >= after[at];
                assert!(
                    !was_in_order || is_in_order,
                    "{} {desk:?}: {after:?}",
                    look.id
                );
            }
        }
    }
}

#[test]
fn every_session_ink_and_every_pill_reads_on_every_island_and_plate_over_any_desk() {
    let mut all = desks();
    all.push(Desk::default());
    let mut lost = Vec::new();
    for look in ready() {
        for desk in &all {
            let seen = seen(look, *desk);
            let told = format!("{} {desk:?}", look.id);
            let least = match desk.eyes.more_contrast {
                true => pairs::HIGH,
                false => pairs::least_of_text(look),
            };
            let sheets = match desk.shows_through() {
                true => seen.glass.sheets(),
                false => Sheets::default(),
            };
            assert_eq!(
                sheets.where_it_waits().len(),
                if desk.shows_through() { 32 } else { 0 }
            );
            let page = pairs::everywhere(look);
            let under_a_sign = [sheets.under_a_sign(), page.clone()].concat();
            let under_a_pill = [sheets.under_a_pill(), page].concat();
            let pills = seen.pills;
            let states = [
                ("waits", pills.waits),
                ("failed", pills.failed),
                ("passed", pills.passed),
            ];
            let own = seen.sessions.inks.map(|ink| ("a session", ink));
            for (name, ink) in own {
                let sign = [(name, ink, pairs::MARK)];
                lost.extend(unread(&told, &under_a_sign, &sign));
            }
            for (name, ink) in own.into_iter().chain(states) {
                let fills = under_a_pill.iter();
                let fills =
                    fills.map(|sheet| super::super::shade::tinted(ink, pills.share, *sheet));
                let fills: Vec<Hsla> = fills.collect();
                let word = [(name, ink, least)];
                let unread = unread(&told, &fills, &word);
                lost.extend(unread.into_iter().map(|lost| format!("in a pill, {lost}")));
            }
            let on_what_waits = [
                ("text", seen.ink.text, least),
                ("soft text", seen.ink.soft, least),
                ("quiet text", seen.ink.quiet, least),
                ("idle text", seen.ink.idle, pairs::MARK),
                ("a control", seen.ink.control, pairs::MARK),
            ];
            lost.extend(unread(&told, &sheets.where_it_waits(), &on_what_waits));
            let word = match seen.is_dark {
                true => seen.state.waits,
                false => seen.state.waits_pressed,
            };
            let on_its_sheet = [
                ("a word in amber", word, least),
                ("plain code", seen.code.text, least),
                ("a keyword", seen.code.keyword, least),
                ("a comment", seen.code.comment, least),
            ];
            let its_sheet = [&sheets.lit[..], &sheets.lit_rows[..]].concat();
            lost.extend(unread(&told, &its_sheet, &on_its_sheet));
        }
    }
    assert!(
        lost.is_empty(),
        "{} are not read:\n{}",
        lost.len(),
        lost.join("\n")
    );
}

#[test]
fn one_lamp_is_amber_and_what_waits_is_thinner_glass_so_that_it_is_seen() {
    let hue = |color: Hsla| color.h * 360.;
    for look in ready() {
        let glass = look.glass;
        assert!(glass.card_lit.a < glass.card.a, "{}", look.id);
        assert_eq!(
            glass.lamp.a, 1.0,
            "{}: the glass dims it, not the lamp",
            look.id
        );
        let apart = (hue(glass.lamp) - hue(look.state.waits)).abs();
        assert!(apart < 15., "{}: the lamp is {apart} from amber", look.id);
        for desk in desks() {
            let seen = seen(look, desk);
            let inks = seen.sessions.inks;
            for (at, ink) in inks.into_iter().enumerate() {
                let near = |other: Hsla| {
                    let apart = (hue(ink) - hue(other)).abs();
                    apart.min(360. - apart)
                };
                let states = [look.state.waits, look.state.failed, glass.lamp];
                let taken = inks[at + 1..].iter().copied().chain(states);
                for other in taken {
                    let apart = near(other);
                    assert!(apart > 25., "{} {desk:?}: {apart} on glass", look.id);
                }
            }
        }
    }
}
