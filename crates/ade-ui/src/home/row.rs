use ade_core::{TaskProgress, TaskSession, TaskState, enclosed, time};
use ade_words as say;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, Entity, Hsla, Pixels, SharedString, TestSupportExt, Window, div,
};

use super::ask::to_the_chat;
use super::keys::{Keys, Spot};
use super::leaf::{Columns, Leaf};
use super::line::{clock, last_place, line_frame, sign};
use super::{Entry, PLACE};
use crate::cockpit::{Cockpit, HomeKey};
use crate::fill;
use crate::lazy::{Lazy, lazy};
use crate::signal::{self, Sign, Told, changed, mark};
use crate::tokens::{Type, home, press, size, space};
use crate::words::Words as _;
use crate::{ids, session_menu};

const MOST_SEGMENTS: usize = 8;

fn first_of(prompt: &str) -> Option<String> {
    let mut lines = prompt.lines().map(str::trim);
    lines.find(|line| !line.is_empty()).map(str::to_owned)
}

fn step_now(session: &TaskSession) -> Option<String> {
    session.steps_now()?;
    let is = |state: TaskState| session.tasks.iter().find(move |task| task.state == state);
    let step = is(TaskState::InProgress).or_else(|| is(TaskState::Pending))?;
    Some(step.title.clone())
}

pub(super) fn text_of(entry: &Entry) -> Option<String> {
    let line = &entry.line;
    let told = match (entry.section, line.sign) {
        (HomeKey::Working, Sign::Paused | Sign::Silent) => line.said(),
        (HomeKey::Working, _) => {
            let asked = || first_of(&enclosed::told(&entry.session.prompt));
            step_now(&entry.session).or_else(asked)
        }
        (HomeKey::Review, _) => line.proof.clone(),
        _ => line.said(),
    };
    told.or_else(|| line.said())
}

pub(super) fn height(leaf: Leaf) -> Pixels {
    match leaf {
        Leaf::Annotated => home::LINE.px(),
        Leaf::Plain => home::LINE_TWO.px(),
    }
}

fn spoken(entry: &Entry) -> SharedString {
    let session = &entry.session;
    let whole = signal::spoken(session, &entry.line).to_string();
    let steps = session.steps_now().unwrap_or_default();
    let is_told_by_step = entry.section == HomeKey::Working && steps.total > 0;
    let told = match text_of(entry).filter(|_| is_told_by_step) {
        Some(text) => {
            let at = (steps.done + 1).min(steps.total);
            let step = say::home::spoken_step(at, steps.total);
            let working = say::signal::spoken_working();
            [&session.title, working, &step, &text].join(", ")
        }
        None => whole,
    };
    let diff = session.diff;
    let lines = say::home::spoken_lines(diff.added, diff.removed);
    match diff.files {
        0 => told.into(),
        _ => [told, lines].join(", ").into(),
    }
}

fn segment(ink: Hsla) -> Div {
    div()
        .flex_none()
        .w(home::SEGMENT)
        .h(size::STRIPE)
        .rounded_full()
        .bg(ink)
}

fn segments_width(steps: TaskProgress) -> Pixels {
    home::SEGMENT * steps.total as f32 + space::S1 * steps.total as f32 + space::S1
}

fn has_room_for_segments(steps: TaskProgress, columns: Columns) -> bool {
    let taken = home::NAME + space::S4 * 4. + home::STEPS + home::LINES + home::AGE;
    let left = columns.text - taken - segments_width(steps);
    columns.leaf.annotated() && steps.total <= MOST_SEGMENTS && left >= home::LEAST_TEXT
}

fn steps_of(entry: &Entry, columns: Columns, cx: &App) -> Option<Div> {
    let steps = entry.session.steps_now().filter(|steps| steps.total > 0)?;
    let theme = cx.theme();
    let works = entry.line.sign.works();
    let drawn = has_room_for_segments(steps, columns).then(|| {
        let inks = (0..steps.total).map(|at| match at.cmp(&steps.done) {
            std::cmp::Ordering::Less => theme.muted_foreground,
            std::cmp::Ordering::Equal if works => theme.ring,
            _ => fill::off(cx),
        });
        h_flex().gap(space::S1).children(inks.map(segment))
    });
    let told = SharedString::from(format!("{}/{}", steps.done, steps.total));
    Some(
        h_flex().flex_none().gap(space::S2).children(drawn).child(
            div()
                .min_w(home::STEPS)
                .text_right()
                .type_meta()
                .tabular()
                .text_color(fill::idle(cx))
                .child(told.clone())
                .test_text(told),
        ),
    )
}

fn lines_of(entry: &Entry, cx: &App) -> Div {
    let told = changed(entry.session.diff);
    div()
        .flex_none()
        .w(home::LINES)
        .text_right()
        .type_meta()
        .tabular()
        .text_color(fill::idle(cx))
        .children(told.map(SharedString::from))
}

fn way_on(cockpit: &Entity<Cockpit>, entry: &Entry, keys: &Keys, cx: &App) -> Option<Button> {
    let id = entry.session.id;
    let here = keys.is_here(Spot::Session(id), cx);
    let ink = cx.theme().foreground;
    match entry.section {
        HomeKey::Review => {
            let reviewer = cockpit.clone();
            let button = Button::new(ids::home_review(id))
                .label(say::home::review())
                .word(ink, cx)
                .mr(-press::PAD)
                .tab_stop(here)
                .on_click(move |_, _, cx| {
                    cx.stop_propagation();
                    reviewer.update(cx, |cockpit, cx| cockpit.review_session(id, cx));
                });
            Some(button)
        }
        HomeKey::NeedsYou => Some(
            to_the_chat(ids::home_answer(id), cockpit, id)
                .label(entry.way())
                .word(ink, cx)
                .mr(-press::PAD)
                .tab_stop(here),
        ),
        _ => None,
    }
}

fn words(name: SharedString, text: Option<SharedString>, look: (Leaf, bool), cx: &App) -> Div {
    let theme = cx.theme();
    let (leaf, is_asked) = look;
    let ink = match is_asked {
        true => theme.foreground,
        false => theme.muted_foreground,
    };
    let text = text.map(|text| div().min_w_0().truncate().text_color(ink).child(text));
    let name = div().truncate().type_body().font_medium().child(name);
    match leaf {
        Leaf::Annotated => h_flex()
            .flex_1()
            .min_w_0()
            .gap(space::S4)
            .child(name.flex_none().w(home::NAME))
            .children(text.map(|text| text.flex_1().type_body())),
        Leaf::Plain => v_flex()
            .flex_1()
            .min_w_0()
            .child(name)
            .children(text.map(|text| text.type_meta())),
    }
}

pub(super) fn session_row(
    cockpit: &Entity<Cockpit>,
    entry: &Entry,
    name: &SharedString,
    keys: &Keys,
    columns: Columns,
    cx: &App,
) -> Lazy {
    let here = keys.is_here(Spot::Session(entry.session.id), cx);
    let (cockpit, entry, name) = (cockpit.clone(), entry.clone(), name.clone());
    let keys = keys.clone();
    lazy(height(columns.leaf), here, move |window, cx| {
        whole(&cockpit, &entry, name, &keys, columns, window, cx)
    })
}

fn whole(
    cockpit: &Entity<Cockpit>,
    entry: &Entry,
    name: SharedString,
    keys: &Keys,
    columns: Columns,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let (session, line) = (&entry.session, &entry.line);
    let id = session.id;
    let spot = Spot::Session(id);
    let told = Told::of(session, line, cockpit.read(cx));
    let acts = keys.acts(spot, window, cx);
    let entered = cockpit.clone();
    let press = move |_: &mut Window, cx: &mut App| {
        entered.update(cx, |cockpit, cx| cockpit.open_session(id, cx));
    };
    let is_asked = entry.section == HomeKey::NeedsYou;
    let text = text_of(entry).map(SharedString::from);
    let steps = steps_of(entry, columns, cx).filter(|_| entry.section == HomeKey::Working);
    let way = way_on(cockpit, entry, keys, cx);
    let row = h_flex().id(ids::session_menu(PLACE, id)).size_full();
    let row = keys
        .walkable(row, spot, spoken(entry), press, cx)
        .cursor_pointer()
        .gap(space::S4)
        .child(
            h_flex()
                .id(ids::session_words(PLACE, id))
                .flex_1()
                .min_w_0()
                .h_full()
                .child(sign(mark(session, line.sign, false, PLACE, cx)))
                .child(words(name, text, (columns.leaf, is_asked), cx))
                .tooltip(told.card()),
        )
        .children(way)
        .children(steps)
        .when(!is_asked, |row| row.child(lines_of(entry, cx)))
        .child(last_place(
            cockpit,
            (id, PLACE),
            acts,
            clock(session, time::now(), cx),
        ))
        .test_support()
        .map(|row| keys.stop(spot, row, cx))
        .context_menu(session_menu::menu(cockpit, id))
        .occlude(true);
    let opened = cockpit.clone();
    line_frame(
        ids::home_card(id),
        height(columns.leaf),
        keys,
        spot,
        window,
        cx,
    )
    .cursor_pointer()
    .on_click(move |_, _, cx| opened.update(cx, |cockpit, cx| cockpit.open_session(id, cx)))
    .child(row)
    .test_support()
    .into_any_element()
}
