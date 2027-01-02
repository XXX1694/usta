use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, SharedString, div};

use super::components::{gallery_id, labelled};
use crate::column_head::{Rule, column_head};
use crate::figures;
use crate::fill;
use crate::segmented::{Segment, segmented, segmented_lane};
use crate::tokens::scale::at;
use crate::tokens::{leaf, size, space, width};
use crate::turning::{Deed, Inks, Stage, Turn, Word};
use crate::widgets::mono;
use crate::words::Words as _;

const FILTER: &str = "gallery-filter";
const HEAD: &str = "gallery-head";
const AGENTS: &str = "gallery-agents";

pub fn segments(cx: &App) -> AnyElement {
    h_flex()
        .gap(space::S8)
        .child(segmented(
            FILTER,
            [
                Segment::new("All"),
                Segment::new("Waiting").counted(2, cx.theme().muted_foreground),
            ],
            0,
            |_, _, _| {},
            cx,
        ))
        .child(div().w(width::LANE).child(segmented_lane(
            AGENTS,
            [
                Segment::new("Claude Code"),
                Segment::new("Codex").missing(Some("not installed")),
                Segment::new("Shell"),
            ],
            0,
            |_, _, _| {},
            cx,
        )))
        .into_any_element()
}

pub fn heads(cx: &App) -> AnyElement {
    let theme = cx.theme();
    let row = h_flex()
        .px(space::S6)
        .gap(space::S3)
        .child(div().font_medium().child("Biometric unlock"))
        .child(div().flex_1())
        .child(
            Button::new(gallery_id("head", "waiting"))
                .label("1 needs you")
                .word(theme.foreground, cx),
        );
    div()
        .w(width::SAMPLE)
        .border_1()
        .border_color(theme.border)
        .child(column_head(HEAD, Rule::Ruled, row, cx))
        .child(div().h(size::ROW_XL))
        .into_any_element()
}

pub fn answering(cx: &App) -> AnyElement {
    let theme = cx.theme();
    let inks = Inks {
        rests: theme.foreground,
        does: theme.muted_foreground,
        did: theme.foreground,
    };
    let stages = [
        ("rests", Stage::Rests),
        ("does", Stage::Does),
        ("did", Stage::Did),
    ];
    let words = stages.into_iter().map(|(name, stage)| {
        labelled(
            name,
            Word::new(Deed::COMMIT, Turn::settled(stage), inks),
            cx,
        )
    });
    h_flex()
        .gap(space::S8)
        .children(words)
        .child(labelled(
            "figures",
            figures::stat(&gallery_id("figures", "stat"), 43, 4, cx),
            cx,
        ))
        .child(labelled(
            "figures, quiet",
            figures::quiet_stat(&gallery_id("figures", "quiet"), 1_430, 4, cx),
            cx,
        ))
        .into_any_element()
}

pub fn heights(cx: &App) -> AnyElement {
    let steps = [
        ("KEY", size::KEY),
        ("ROW_SM", size::ROW_SM),
        ("ROW", size::ROW),
        ("ROW_LG", size::ROW_LG),
        ("ROW_XL", size::ROW_XL),
        ("SUBBAR", size::SUBBAR),
        ("ROW_TWO", size::ROW_TWO),
        ("HEAD", at(f32::from(size::HEAD))),
        ("ISLAND_HEAD", at(f32::from(size::island_head()))),
        ("leaf::HEIGHT", leaf::HEIGHT),
    ];
    let theme = cx.theme();
    h_flex()
        .flex_wrap()
        .items_end()
        .gap(space::S4)
        .children(steps.into_iter().map(|(name, height)| {
            labelled(
                name,
                h_flex()
                    .h(height)
                    .w(width::LANE_ACTION)
                    .justify_center()
                    .bg(fill::card(cx))
                    .border_1()
                    .border_color(theme.border)
                    .child(mono(
                        SharedString::from(format!("{}", f32::from(height))),
                        cx,
                    )),
                cx,
            )
        }))
        .into_any_element()
}
