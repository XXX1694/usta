mod asking;
mod board;
mod components;
mod composer;
mod controls;
mod devices;
mod foundations;
mod look;
mod pages;
mod sessions;
mod steps;
mod subagents;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{ActiveTheme, StyledExt, TitleBar, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, Context, Div, ScrollHandle, Stateful, Window, WindowBounds,
    WindowOptions, div, size,
};

use crate::ids;
use crate::offscreen;
use crate::smoke;
use crate::theme::layout;
use crate::tokens::{Type, space};

type Sample = fn(&App) -> AnyElement;

const SECTIONS: [(&str, &str, Sample); 34] = [
    (
        "Controls",
        "A button is a word with room around it: the ground comes under the pointer and answers a press with a lighter fill. One solid word commits. A field is a line on the sheet.",
        controls::controls,
    ),
    (
        "Colour",
        "Neutral greys on black: the window is one ground, then code, what waits, menus, hover and selected. Turquoise is the agent at work, focus and the one primary action; amber is what waits for you.",
        foundations::colors,
    ),
    (
        "Type",
        "SF Pro for the interface and the text, SF Mono for code, paths and figures. Every role carries its weight.",
        foundations::typography,
    ),
    (
        "Spacing",
        "One scale for every gap. Parts of a control sit closer than groups, groups closer than sections.",
        foundations::spacing,
    ),
    (
        "Heights",
        "Every row, bar and head takes one of these. ROW_TWO is an active session in the sidebar, leaf::HEIGHT a row on Home, HEAD the line that the three columns share.",
        look::heights,
    ),
    (
        "Radius",
        "Buttons and rows take MD, code, cards, menus and toasts LG, dialogs and the palette XL. Inner corners follow the outer corner minus the gap.",
        foundations::radii,
    ),
    (
        "Elevation",
        "The window is flat: solid fills, one-pixel lines and space. What floats has a lighter ground and a line, no shadow.",
        foundations::elevation,
    ),
    (
        "Buttons",
        "One solid turquoise block commits; with nothing to commit it rests in grey. An answer that waits is a neutral block with amber words. Everything else is a word with room around it.",
        components::buttons,
    ),
    (
        "Segmented",
        "The chosen word is bright and underlined, the others are quiet. A count sits after its word; amber counts what waits for you. A choice that cannot be made says why.",
        look::segments,
    ),
    (
        "Column heads",
        "The first 52 px of every column. The empty part moves the window and a double click zooms it, so there is no title strip.",
        look::heads,
    ),
    (
        "Effort",
        "A word and a quiet chevron in the composer. The popover slides between levels; a click or a release applies at once, arrows preview and Enter applies.",
        composer::effort,
    ),
    (
        "Context",
        "How full the conversation is, in quiet figures in the composer's row; a narrow composer shows the share alone. From 70 % the figure turns bright and Compact appears beside it; in the narrowest one Compact carries the share.",
        composer::context,
    ),
    (
        "Commands",
        "Typing / opens the list right above the field. The + menu holds the same commands. Clear sits apart in red and asks first.",
        composer::commands,
    ),
    (
        "Queue",
        "While the agent works, Enter queues the message here, right above the composer; ⌘Enter sends it at once. Quiet lines, no box: each goes in order when the agent finishes, X takes it out, and after a Stop the queue waits for Send now.",
        composer::queue,
    ),
    (
        "Goal",
        "Goal mode turns the composer's line turquoise and swaps Send for Start goal. An active goal is one entry under the tasks: its target in the margin, the condition, how long it has run, Status and Stop goal.",
        composer::goal,
    ),
    (
        "Task steps",
        "A session's tasks as steps on a rail: done steps lit, the current one ringed and saying what the agent does now, the rest quiet. On Home the rail unfolds inside the row; in a session the tasks are one count in the margin with the current and the next beside it.",
        steps::steps,
    ),
    (
        "Subagents",
        "One entry per subagent: the icon of its role in the margin, its task, a tally of its steps and how long. The line under the task says what it does now, then what it reported. Neighbours touch; a click unfolds the steps and the whole report.",
        subagents::subagents,
    ),
    (
        "Toasts",
        "At the top centre of the middle column, under the head, newest first, three at most. A passing note leaves after 6 s, a note about a session after 10 s, a problem stays until it is closed.",
        composer::toasts,
    ),
    (
        "Cards",
        "A lighter ground means one thing in the chat: an agent waits for an answer. An amber rule stands beside it.",
        components::cards,
    ),
    (
        "Asking",
        "One frame for everything that waits: a change of tone and an amber rule, no shadow. A command, a change or a plan is shown whole and scrolls inside its card, and the buttons stay under it. Words written in the field go back with a denial.",
        asking::asking,
    ),
    (
        "Grouped rows",
        "A section title in body 600 with its count, then one card with rows split by hairlines. Marks, figures and actions keep fixed lanes, so titles take all the room that is left.",
        look::inbox,
    ),
    (
        "Pages",
        "Settings and the project page stand on the leaf of Home: names in the narrow left margin, one column, a hairline under every row, the control at its right end. Under 760 px the names go above.",
        pages::rows,
    ),
    (
        "Answers",
        "Yes and no part ways: the one solid button stands at the left edge of the text, Cancel is a word at the end of the line. What waits for the person has the amber rule.",
        pages::answers,
    ),
    (
        "Rows",
        "Selected is stronger than hovered, and the row the keyboard is on has a ring. A row never draws a leading bar. An empty state says what is missing, one line on why, and offers one action.",
        components::rows,
    ),
    (
        "Past sessions",
        "Ended sessions fold into one quiet line under their project, a page at a time, with the archived ones behind a line of their own. A row under the pointer trades its age for ⋯, the same menu as a right-click.",
        sessions::past,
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
        "The logo a project shows for its stack, and its silhouette for places with one colour.",
        components::stacks,
    ),
    (
        "Tools",
        "One glyph for each kind of action in the activity feed.",
        components::tools,
    ),
    (
        "Diffs",
        "One look in the feed, in requests and in Changes: one line number that never runs backwards, so a removed line has none, the sign in a lane of its own, a 2 px stripe and a 10 % tint. A hunk is one quiet line. A long line wraps between words and its rows hang two columns right of its start.",
        components::diffs,
    ),
    (
        "Live screens",
        "The screen of a device or a page, drawn flat: one solid bezel in the real proportions, one outline, the island or the hole. The outline turns turquoise while the keyboard goes to the screen. The line under it says the state, and the source when it is not the best one.",
        devices::devices,
    ),
    (
        "Agents on a screen",
        "Every agent has a shape and a colour from its id, the same everywhere. Its cursor frames the element, says in at most five words what it does, and leaves when it is quiet. The person's touches are plain white dots.",
        devices::agents,
    ),
    (
        "Device board",
        "One scenario on several devices. The steps stand once, each lane has a mark per step, and the row where lanes part is the only bright one. A finished lane keeps its last picture. The name of the run says the result.",
        board::board,
    ),
    (
        "Text helpers",
        "Section labels and inline code.",
        components::text,
    ),
];

const CONTENTS: &str = "Contents";

pub struct Gallery {
    scroll: ScrollHandle,
}

fn column() -> Div {
    v_flex().w_full().max_w(layout::GALLERY_WIDTH).px(space::S8)
}

fn contents(cx: &mut Context<Gallery>) -> Div {
    let links = SECTIONS.iter().enumerate().map(|(index, (title, _, _))| {
        Button::new(ids::gallery_contents(title))
            .ghost()
            .label(*title)
            .on_click(cx.listener(move |gallery, _, _, cx| {
                gallery.scroll.scroll_to_top_of_item(index + 1);
                cx.notify();
            }))
    });
    column().gap(space::S2).child(
        v_flex()
            .gap(space::S2)
            .child(
                div()
                    .type_caption()
                    .text_color(cx.theme().muted_foreground)
                    .child(CONTENTS),
            )
            .child(h_flex().flex_wrap().gap(space::S1).children(links)),
    )
}

fn section(title: &'static str, note: &'static str, sample: AnyElement, cx: &App) -> Stateful<Div> {
    let theme = cx.theme();
    column()
        .id(ids::gallery_section(title))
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
        let index = contents(cx);
        let theme = cx.theme();
        let sections: Vec<Stateful<Div>> = SECTIONS
            .iter()
            .map(|(title, note, sample)| section(title, note, sample(cx), cx))
            .collect();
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
                v_flex()
                    .id(ids::GALLERY_SCROLL)
                    .flex_1()
                    .min_h_0()
                    .items_center()
                    .py(space::S10)
                    .gap(space::S10)
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .child(index)
                    .children(sections)
                    .vertical_scrollbar(&self.scroll),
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
        offscreen::put_the_pointer_aside(window, cx);
        devices::set_up(window, cx);
        board::set_up(window, cx);
        cx.new(|_| Gallery {
            scroll: ScrollHandle::new(),
        })
    });
    cx.spawn(async move |_| opened.await.map(|_| ()))
        .detach_and_log_err(cx);
}
