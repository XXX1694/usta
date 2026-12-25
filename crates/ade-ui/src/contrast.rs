use ade_draw::Ink;
use gpui_kit::component::ActiveTheme;
use gpui_kit::{App, Hsla, Rgba, TestAppContext};

use crate::agent_look::sign_of;
use crate::drawing::ink as drawn;
use crate::look::pairs::{HIGH, MARK as LARGE_OR_CONTROL, TEXT};
use crate::look::shade::{luminance, over, ratio};
use crate::{berkut, fill, look};

const SAME_SHADE: f32 = 0.002;

fn surfaces(cx: &App) -> [(&'static str, Hsla); 8] {
    let theme = cx.theme();
    [
        ("the selected fill", fill::selected(cx)),
        ("canvas", theme.background),
        ("chrome", theme.sidebar),
        ("card", fill::card(cx)),
        ("inset", fill::inset(cx)),
        ("popover", theme.popover),
        ("the row of a menu", fill::menu_row(cx)),
        ("hover", fill::hover(cx)),
    ]
}

#[track_caller]
fn at_least(least: f32, name: &str, ink: Hsla, place: &str, surface: Hsla) {
    let found = ratio(ink, surface);
    assert!(
        found >= least,
        "{name} on {place} is {found:.2}:1, under {least}:1"
    );
}

#[gpui_kit::test]
fn text_reads_on_every_surface(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        for look in look::ready() {
            look::wear(look, false, cx);
            let text = if look.id == "contrast" { HIGH } else { TEXT };
            let theme = cx.theme();
            for (place, surface) in surfaces(cx) {
                at_least(text, "text", theme.foreground, place, surface);
                at_least(text, "soft text", fill::soft(cx), place, surface);
                at_least(text, "quiet text", theme.muted_foreground, place, surface);
                at_least(text, "the accent", theme.primary, place, surface);
                let amber = if look.is_dark { text } else { LARGE_OR_CONTROL };
                at_least(amber, "amber", fill::waiting(cx), place, surface);
                at_least(
                    text,
                    "a word in amber",
                    fill::waiting_word(cx),
                    place,
                    surface,
                );
                at_least(text, "red", theme.danger, place, surface);
                at_least(text, "green", theme.success, place, surface);
            }
            for (place, surface) in [
                ("canvas", theme.background),
                ("chrome", theme.sidebar),
                ("card", fill::card(cx)),
            ] {
                at_least(text, "idle text", fill::idle(cx), place, surface);
            }
            at_least(
                text,
                "idle text under the pointer",
                fill::idle_lit(cx),
                "hover",
                fill::hover(cx),
            );
            at_least(
                text,
                "a primary label",
                theme.primary_foreground,
                "the accent",
                theme.primary,
            );
        }
    });
}

#[gpui_kit::test]
fn code_reads_as_it_is_and_on_what_a_change_adds_and_removes(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        for look in look::ready() {
            look::wear(look, false, cx);
            let least = if look.id == "contrast" { HIGH } else { TEXT };
            let code = &look.code;
            let words = [
                ("plain code", code.text),
                ("a keyword", code.keyword),
                ("a string", code.string),
                ("a number", code.number),
                ("a function", code.function),
                ("a type", code.kind),
                ("a property", code.property),
                ("a tag", code.tag),
                ("a comment", code.comment),
                ("an operator", code.operator),
                ("the text of the page", look.ink.text),
            ];
            for (ground, below) in [
                ("the page", look.ground.page),
                ("an inset", look.ground.inset),
                ("a card", look.ground.card),
            ] {
                let added = over(look.diff.added, below);
                let removed = over(look.diff.removed, below);
                for (band, surface) in [("", below), (", added", added), (", removed", removed)] {
                    let place = format!("{ground}{band} in {}", look.id);
                    for (name, ink) in words {
                        at_least(least, name, ink, &place, surface);
                    }
                    at_least(
                        LARGE_OR_CONTROL,
                        "a number of a line",
                        look.ink.idle,
                        &place,
                        surface,
                    );
                }
                at_least(least, "a new line", code.added, ground, added);
                at_least(least, "an old line", code.removed, ground, removed);
                at_least(TEXT, "a plus", look.state.passed, ground, added);
                at_least(TEXT, "a minus", look.state.failed, ground, removed);
            }
            let (page, inset) = (look.ground.page, look.ground.inset);
            let stands = [("the page", page), ("an inset", inset)];
            let bands = [
                ("an added line", over(look.diff.added, inset)),
                ("a removed line", over(look.diff.removed, inset)),
            ];
            let bands = bands.into_iter().filter(|_| !look.is_dark);
            for (place, surface) in stands.into_iter().chain(bands) {
                let place = format!("{place} in {}", look.id);
                let arrow = fill::at_rest(cx);
                at_least(LARGE_OR_CONTROL, "an arrow at rest", arrow, &place, surface);
            }
            if !look.is_dark {
                let head = fill::idle(cx).opacity(berkut::DENSE);
                at_least(
                    LARGE_OR_CONTROL,
                    "the head of an eagle",
                    head,
                    &look.id,
                    page,
                );
            }
        }
    });
}

#[gpui_kit::test]
fn a_task_reads_in_its_bar_of_the_score(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        for look in look::ready() {
            look::wear(look, false, cx);
            let least = if look.id == "contrast" { HIGH } else { TEXT };
            let theme = cx.theme();
            let works = theme.ring.opacity(look.team.works_share);
            let works = over(works, theme.background);
            for (name, ink, place, bar) in [
                ("who works", theme.foreground, "turquoise", works),
                ("who waits", fill::soft(cx), "grey", look.team.held),
                (
                    "who is done",
                    theme.muted_foreground,
                    "dark",
                    look.team.done,
                ),
            ] {
                let place = format!("{place} in {}", look.id);
                at_least(least, name, ink, &place, bar);
            }
        }
    });
}

#[gpui_kit::test]
fn a_terminal_and_an_unlit_phone_read_too(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        for look in look::ready() {
            look::wear(look, false, cx);
            let least = if look.id == "contrast" { HIGH } else { TEXT };
            let terminal = &look.terminal;
            let named = [
                terminal.text,
                terminal.white,
                terminal.bright_black,
                terminal.bright_white,
            ];
            let all = named
                .into_iter()
                .chain(terminal.normal)
                .chain(terminal.bright);
            for (at, ink) in all.enumerate() {
                let name = format!("colour {at} of a terminal");
                at_least(least, &name, ink, &look.id, terminal.ground);
            }
            at_least(
                TEXT,
                "a word on a phone",
                fill::on_bezel(cx),
                &look.id,
                fill::bezel(cx),
            );
        }
    });
}

#[gpui_kit::test]
fn the_words_of_a_bright_button_are_read(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        for look in look::ready() {
            look::wear(look, false, cx);
            let theme = cx.theme();
            for (place, surface) in [
                ("itself at rest", theme.foreground),
                ("itself under the pointer", fill::control(cx)),
                ("itself pressed", theme.muted_foreground),
            ] {
                at_least(TEXT, "a bright button", theme.background, place, surface);
            }
        }
    });
}

#[gpui_kit::test]
fn controls_and_rings_stand_out_from_what_they_sit_on(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        for look in look::ready() {
            look::wear(look, false, cx);
            let theme = cx.theme();
            for (place, surface) in [("canvas", theme.background), ("card", fill::card(cx))] {
                at_least(LARGE_OR_CONTROL, "a switch", theme.switch, place, surface);
                at_least(
                    LARGE_OR_CONTROL,
                    "a field's line",
                    theme.input,
                    place,
                    surface,
                );
                at_least(LARGE_OR_CONTROL, "focus", fill::ring(cx), place, surface);
                at_least(
                    LARGE_OR_CONTROL,
                    "what waits",
                    fill::waiting_ring(cx),
                    place,
                    surface,
                );
            }
            for (place, surface) in surfaces(cx) {
                at_least(
                    LARGE_OR_CONTROL,
                    "the ring of the keyboard",
                    theme.ring,
                    place,
                    surface,
                );
            }
            at_least(
                LARGE_OR_CONTROL,
                "a switch thumb",
                theme.switch_thumb,
                "its track",
                theme.switch,
            );
        }
    });
}

#[gpui_kit::test]
fn each_surface_is_a_step_above_the_one_below_it(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        for look in look::ready().iter().filter(|look| look.is_dark) {
            look::wear(look, false, cx);
            let theme = cx.theme();
            let ladder = [
                theme.background,
                fill::inset(cx),
                fill::card(cx),
                theme.popover,
                fill::hover(cx),
                fill::selected(cx),
                fill::menu_row(cx),
            ];
            let levels: Vec<f64> = ladder
                .into_iter()
                .map(|surface| luminance(surface.into()))
                .collect();
            assert!(
                levels.windows(2).all(|pair| pair[0] < pair[1]),
                "{levels:?}"
            );
            assert_eq!(theme.sidebar, theme.background);
        }
    });
}

#[gpui_kit::test]
fn no_grey_has_a_hue(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        for look in look::ready()
            .iter()
            .filter(|look| !["kiiz", "dala"].contains(&look.id.as_str()))
        {
            look::wear(look, false, cx);
            let theme = cx.theme();
            let greys = [
                theme.background,
                theme.sidebar,
                theme.border,
                theme.input,
                theme.foreground,
                theme.muted_foreground,
                theme.primary_foreground,
                theme.switch,
                theme.switch_thumb,
                theme.scrollbar_thumb,
                theme.overlay,
                fill::inset(cx),
                fill::card(cx),
                theme.popover,
                fill::hover(cx),
                fill::selected(cx),
                fill::pressed(cx),
                fill::soft(cx),
                fill::idle(cx),
                fill::bezel(cx),
                crate::code::text_color(cx),
            ];
            for grey in greys {
                let shade = Rgba::from(grey);
                let spread = [shade.g, shade.b].map(|part| (part - shade.r).abs());
                assert!(spread.iter().all(|by| *by < SAME_SHADE), "{shade:?}");
            }
        }
    });
}

#[gpui_kit::test]
fn the_sign_of_every_agent_is_seen_on_its_label_and_under_the_screen(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        for look in look::ready() {
            look::wear(look, false, cx);
            let theme = cx.theme();
            let agents = (0..64).map(|at| Some(format!("agent-{at}")));
            for agent in agents.chain([None]) {
                let ink = sign_of(agent.as_deref()).ink(cx);
                at_least(LARGE_OR_CONTROL, "a sign", ink, "popover", theme.popover);
                at_least(LARGE_OR_CONTROL, "a sign", ink, "canvas", theme.background);
            }
        }
    });
}

#[gpui_kit::test]
fn what_is_drawn_stands_out_from_the_page_and_from_its_blocks(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        for look in look::ready() {
            look::wear(look, false, cx);
            for (place, surface) in [("the page", Ink::Ground), ("a group", Ink::Inset)] {
                let surface = drawn(surface, cx);
                for (name, ink) in [
                    ("a name", Ink::Text),
                    ("a note", Ink::Quiet),
                    ("a tick", Ink::Idle),
                ] {
                    at_least(TEXT, name, drawn(ink, cx), place, surface);
                }
                for (name, ink) in [("a line", Ink::Line), ("what matters", Ink::Accent)] {
                    at_least(LARGE_OR_CONTROL, name, drawn(ink, cx), place, surface);
                }
            }
            let page = drawn(Ink::Ground, cx);
            for series in 0..5 {
                let block = drawn(Ink::Series(series), cx);
                let name = format!("series {series}");
                at_least(LARGE_OR_CONTROL, &name, block, "the page", page);
            }
            for series in 0..4 {
                let block = drawn(Ink::Series(series), cx);
                at_least(TEXT, "a share", page, &format!("series {series}"), block);
            }
        }
    });
}
