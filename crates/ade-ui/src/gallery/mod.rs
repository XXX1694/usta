mod components;
mod composer;
mod foundations;

use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{ActiveTheme, StyledExt, TitleBar, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, Context, Div, Window, WindowBounds, WindowOptions, div, size,
};

use crate::ids;
use crate::smoke;
use crate::theme::layout;
use crate::tokens::{Type, space};

type Sample = fn(&App) -> AnyElement;

const SECTIONS: [(&str, &str, Sample); 17] = [
    (
        "Colour",
        "Surfaces from darkest to lightest, then inks. Turquoise is the one accent: focus, the agent at work, the commit that Enter runs.",
        foundations::colors,
    ),
    (
        "Type",
        "Manrope for the interface, JetBrains Mono for code, paths and figures.",
        foundations::typography,
    ),
    (
        "Spacing",
        "One scale for every gap. Parts of a control sit closer than groups, groups closer than sections.",
        foundations::spacing,
    ),
    (
        "Radius",
        "Controls take MD, cards LG, dialogs XL. Inner corners follow the outer corner minus the gap.",
        foundations::radii,
    ),
    (
        "Elevation",
        "The window is flat. Glow marks what needs the person; the halo belongs only to the mark of a working agent (Agent marks).",
        foundations::elevation,
    ),
    (
        "Buttons",
        "Primary only for the commit that Enter runs. Ghost for toolbars, outline for a quiet boundary.",
        components::buttons,
    ),
    (
        "Effort",
        "The chip shows five notches and the level. The popover slides between levels; a click or a release applies at once, arrows preview and Enter applies.",
        composer::effort,
    ),
    (
        "Commands",
        "Typing / opens the list right above the field. The + menu holds the same commands. Clear sits apart in red and asks first.",
        composer::commands,
    ),
    (
        "Goal",
        "Goal mode lights the whole composer and swaps Send for Start goal. The card shows only what Usta knows: the condition, how long it has run, Status and Stop.",
        composer::goal,
    ),
    (
        "Toasts",
        "A column with a gap, newest first, three at most. Under the session header in a session, in the bottom corner on Home. A problem stays until it is closed; a passing note leaves by itself.",
        composer::toasts,
    ),
    (
        "Cards",
        "Every card is one call: hairline, canvas, LG and CARD padding. What waits for the person takes the waiting ring and the glow instead.",
        components::cards,
    ),
    (
        "Rows",
        "Selected is stronger than hovered. A row never draws a leading bar. An empty state says one sentence and offers one action.",
        components::rows,
    ),
    (
        "Status",
        "A dot and a word, never colour alone.",
        components::statuses,
    ),
    (
        "Agent marks",
        "Embers breathe while the agent works and rest when it waits.",
        components::agents,
    ),
    (
        "Stacks",
        "The logo a project shows for its stack, and its silhouette in the command palette.",
        components::stacks,
    ),
    (
        "Tools",
        "One glyph for each kind of action in the activity feed.",
        components::tools,
    ),
    (
        "Text helpers",
        "Section labels and inline code.",
        components::text,
    ),
];

pub struct Gallery;

fn section(title: &'static str, note: &'static str, sample: AnyElement, cx: &App) -> Div {
    let theme = cx.theme();
    v_flex()
        .gap(space::S5)
        .pb(space::S10)
        .border_b_1()
        .border_color(theme.border)
        .child(
            v_flex()
                .gap(space::S1)
                .child(div().type_title().font_semibold().child(title))
                .child(
                    div()
                        .type_body()
                        .text_color(theme.muted_foreground)
                        .child(note),
                ),
        )
        .child(sample)
}

impl Render for Gallery {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let sections = SECTIONS
            .iter()
            .map(|(title, note, sample)| section(title, note, sample(cx), cx));
        v_flex()
            .size_full()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(
                TitleBar::new().child(
                    h_flex()
                        .w_full()
                        .justify_center()
                        .type_meta()
                        .child("Usta design system"),
                ),
            )
            .child(
                div()
                    .id(ids::GALLERY_SCROLL)
                    .flex_1()
                    .min_h_0()
                    .child(
                        v_flex()
                            .max_w(layout::GALLERY_WIDTH)
                            .mx_auto()
                            .px(space::S8)
                            .py(space::S10)
                            .gap(space::S10)
                            .children(sections),
                    )
                    .overflow_y_scrollbar(),
            )
    }
}

pub fn open(smoking: bool, cx: &mut App) {
    let bounds = Bounds::centered(None, size(layout::WINDOW_WIDTH, layout::WINDOW_HEIGHT), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(layout::WINDOW_MIN_WIDTH, layout::WINDOW_MIN_HEIGHT)),
        focus: !smoking,
        show: true,
        ..TitleBar::window_options()
    };
    let opened = gpui_kit::open_window(options, cx, move |window, cx| {
        if smoking {
            smoke::arm(window, cx);
        }
        cx.new(|_| Gallery)
    });
    cx.spawn(async move |_| opened.await.map(|_| ()))
        .detach_and_log_err(cx);
}
