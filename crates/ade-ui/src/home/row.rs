use ade_core::SessionId;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Entity, Hsla, Pixels, SharedString, TestSupportExt, Window, div,
};

use super::PLACE;
use super::ask::to_the_chat;
use super::keys::{Keys, Spot};
use super::leaf::Leaf;
use super::line::{clock, last_place, line_frame, sign};
use super::shown::{Shown, Steps, Way, segment_width};
use super::turn::{turned, words as comes};
use crate::cockpit::{Cockpit, HomeKey};
use crate::figures::figures;
use crate::fill;
use crate::signal::{Told, flag};
use crate::tokens::{Type, home, mix, press, size, space};
use crate::widgets::inline_icon;
use crate::words::Words as _;
use crate::{ids, session_menu};

pub(super) fn height(leaf: Leaf) -> Pixels {
    match leaf {
        Leaf::Annotated => home::LINE.px(),
        Leaf::Plain => home::LINE_TWO.px(),
    }
}

fn segment(width: Pixels, ink: Hsla) -> Div {
    div()
        .flex_none()
        .w(width)
        .h(size::STRIPE)
        .rounded_full()
        .bg(ink)
}

fn words(
    name: SharedString,
    text: Option<SharedString>,
    (leaf, is_asked, bright): (Leaf, bool, Hsla),
    cx: &App,
) -> Div {
    let theme = cx.theme();
    let ink = match is_asked {
        true => theme.foreground,
        false => theme.muted_foreground,
    };
    let text = text.map(|text| {
        let said = div().min_w_0().truncate().text_color(ink);
        said.child(text.clone()).test_text(text)
    });
    let name = div()
        .truncate()
        .type_body()
        .font_medium()
        .text_color(bright)
        .child(name.clone())
        .test_text(name);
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

pub(super) fn ink_of(id: SessionId, is_seen: bool, window: &mut Window, cx: &mut App) -> Hsla {
    let since = turned(ids::home_seen(id), &is_seen, window, cx);
    let share = comes(since, window, cx);
    let theme = cx.theme();
    match is_seen {
        true => mix(theme.foreground, theme.muted_foreground, share),
        false => theme.foreground,
    }
}

pub(super) struct Row {
    cockpit: Entity<Cockpit>,
    keys: Keys,
    pub(super) shown: Shown,
}

impl Row {
    pub(super) fn new(cockpit: Entity<Cockpit>, keys: Keys, shown: Shown) -> Self {
        Self {
            cockpit,
            keys,
            shown,
        }
    }

    pub(super) fn takes(&mut self, shown: Shown) -> bool {
        let is_the_same = self.shown == shown;
        self.shown = shown;
        is_the_same
    }

    fn steps(&self, steps: Steps, cx: &App) -> Div {
        let theme = cx.theme();
        let (all, works) = (steps.all, self.shown.sign.works());
        if steps.are_drawn {
            let width = segment_width(all);
            let inks = (0..all.total).map(|at| match at.cmp(&all.done) {
                std::cmp::Ordering::Less => theme.muted_foreground,
                std::cmp::Ordering::Equal if works => theme.ring,
                _ => fill::off(cx),
            });
            return h_flex()
                .flex_none()
                .w(home::SEGMENTS)
                .gap(space::S1)
                .children(inks.map(|ink| segment(width, ink)));
        }
        let told = SharedString::from(format!("{}/{}", all.done, all.total));
        let count = h_flex()
            .type_meta()
            .tabular()
            .text_color(fill::idle(cx))
            .child(figures(ids::steps_of(PLACE, self.shown.id), told.clone()))
            .test_text(told);
        let column = h_flex().flex_none().child(count);
        match self.shown.leaf {
            Leaf::Annotated => column.w(home::SEGMENTS),
            Leaf::Plain => column.min_w(home::STEPS).justify_end(),
        }
    }

    fn lines(&self, cx: &App) -> Div {
        let id = ids::lines_of(PLACE, self.shown.id);
        let told = self.shown.changed.clone();
        h_flex()
            .flex_none()
            .w(home::LINES)
            .justify_end()
            .type_meta()
            .tabular()
            .text_color(fill::idle(cx))
            .children(told.map(|told| figures(id, told)))
    }

    fn way(&self, way: Way, cx: &App) -> Button {
        let (id, cockpit) = (self.shown.id, &self.cockpit);
        let button = match way {
            Way::Compare(group) => {
                let opens = cockpit.clone();
                Button::new(ids::home_review(id))
                    .label(say::variants::compare())
                    .on_click(move |_, _, cx| {
                        cx.stop_propagation();
                        opens.update(cx, |cockpit, cx| cockpit.open_variants(group, cx));
                    })
            }
            Way::Review => {
                let reviewer = cockpit.clone();
                Button::new(ids::home_review(id))
                    .label(say::home::review())
                    .on_click(move |_, _, cx| {
                        cx.stop_propagation();
                        reviewer.update(cx, |cockpit, cx| cockpit.review_session(id, cx));
                    })
            }
            Way::Chat(label) => to_the_chat(ids::home_answer(id), cockpit, id).label(label),
        };
        button
            .word(cx.theme().foreground, cx)
            .mr(-press::PAD)
            .tab_stop(self.shown.hand.is_here)
    }

    fn whole(&self, window: &mut Window, cx: &mut App) -> AnyElement {
        let shown = &self.shown;
        let (cockpit, keys, id, leaf) = (&self.cockpit, &self.keys, shown.id, shown.leaf);
        let spot = Spot::Session(id);
        let told = Told::when_asked(id, shown.name.clone(), cockpit);
        let entered = cockpit.clone();
        let press = move |_: &mut Window, cx: &mut App| {
            entered.update(cx, |cockpit, cx| cockpit.open_session(id, cx));
        };
        let is_asked = shown.section == HomeKey::NeedsYou;
        let bright = match shown.section {
            HomeKey::Away => ink_of(id, shown.is_seen, window, cx),
            _ => cx.theme().foreground,
        };
        let has_ended = matches!(shown.section, HomeKey::Review | HomeKey::Away);
        let mut way = shown.way.map(|way| self.way(way, cx));
        let asked = way
            .take_if(|_| is_asked)
            .map(|way| way.child(inline_icon(IconName::ChevronRight).text_color(fill::idle(cx))));
        let (name, text) = (shown.name.clone(), shown.text.clone());
        let row = h_flex().id(ids::session_menu(PLACE, id)).size_full();
        let row = keys
            .walkable(row, spot, shown.spoken.clone(), press, cx)
            .cursor_pointer()
            .gap(space::S4)
            .child(
                h_flex()
                    .id(ids::session_words(PLACE, id))
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .child(sign(flag((id, shown.agent), shown.sign, false, PLACE)))
                    .child(words(name, text, (leaf, is_asked, bright), cx))
                    .tooltip(told),
            )
            .children(way)
            .children(shown.steps.map(|steps| self.steps(steps, cx)))
            .when(has_ended, |row| row.child(self.lines(cx)))
            .child(last_place(
                cockpit,
                (id, PLACE),
                shown.hand.acts,
                shown.age.clone().map(|age| clock(age, cx)),
            ))
            .children(asked)
            .test_support()
            .map(|row| keys.stop(spot, row, cx))
            .context_menu(session_menu::menu(cockpit, id))
            .occlude(true);
        let opened = cockpit.clone();
        line_frame(ids::home_card(id), height(leaf), keys, spot, window, cx)
            .cursor_pointer()
            .on_click(move |_, _, cx| opened.update(cx, |cockpit, cx| cockpit.open_session(id, cx)))
            .child(row)
            .test_support()
            .into_any_element()
    }
}

impl Render for Row {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(self.whole(window, cx))
    }
}
