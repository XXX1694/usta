use ade_core::{SessionId, TaskProgress};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::tooltip::Tooltip;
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
use crate::motion::{Words, child, part_of, said_anew};
use crate::session_sign;
use crate::shortcuts::asks_where_it_pushes;
use crate::signal::{Told, flag, own};
use crate::tokens::{Type, home, mix, press, size, space};
use crate::widgets::inline_icon;
use crate::words::Words as _;
use crate::workline::{Drawn, at_home};
use crate::{ids, session_menu};

const HINT: &str = "hint";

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
    (id, name): (SessionId, SharedString),
    (text, state): (Option<SharedString>, AnyElement),
    (leaf, is_asked, bright): (Leaf, bool, Hsla),
    cx: &App,
) -> Div {
    let theme = cx.theme();
    let ink = match is_asked {
        true => theme.foreground,
        false => theme.muted_foreground,
    };
    let text = text.map(|text| {
        let said = said_anew(ids::said_now(PLACE, id), text, |text, shown, words| {
            let said = div().truncate().child(part_of(text.clone(), &shown));
            match words {
                Words::Stand => said.test_text(text).into_any_element(),
                Words::Leave => said.into_any_element(),
            }
        });
        said.min_w_0().text_color(ink)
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
            .gap(space::S2)
            .child(name.flex_none().w(home::NAME).mr(space::S2))
            .child(state)
            .children(text.map(|text| text.flex_1().type_body())),
        Leaf::Plain => v_flex()
            .flex_1()
            .min_w_0()
            .child(
                h_flex()
                    .min_w_0()
                    .gap(space::S2)
                    .child(name.min_w_0())
                    .child(state),
            )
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

fn to_the_changes(label: &'static str, cockpit: &Entity<Cockpit>, id: SessionId) -> Button {
    let cockpit = cockpit.clone();
    Button::new(ids::home_review(id))
        .label(label)
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            cockpit.update(cx, |cockpit, cx| cockpit.review_session(id, cx));
        })
}

fn to_the_push(cockpit: &Entity<Cockpit>, id: SessionId) -> Button {
    let cockpit = cockpit.clone();
    Button::new(ids::home_review(id))
        .label(say::publish::push())
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            cockpit.update(cx, |cockpit, cx| cockpit.review_session(id, cx));
            asks_where_it_pushes(&cockpit, id, window, cx);
        })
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

    fn segments(&self, all: TaskProgress, cx: &App) -> Div {
        let theme = cx.theme();
        let (width, works) = (segment_width(all), self.shown.sign.works());
        let inks = (0..all.total).map(|at| match at.cmp(&all.done) {
            std::cmp::Ordering::Less => theme.muted_foreground,
            std::cmp::Ordering::Equal if works => session_sign::ink_of(self.shown.id, cx),
            _ => fill::off(cx),
        });
        h_flex()
            .flex_none()
            .gap(space::S1)
            .children(inks.map(|ink| segment(width, ink)))
    }

    fn steps(&self, steps: Steps, cx: &App) -> impl IntoElement + use<> {
        let all = steps.all;
        let id = ids::steps_of(PLACE, self.shown.id);
        let told = SharedString::from(format!("{}/{}", all.done, all.total));
        let hint = say::signal::spoken_steps(all.done, all.total);
        let hint = SharedString::from(say::capital(&hint));
        let count = h_flex()
            .flex_none()
            .min_w(home::STEPS)
            .justify_end()
            .type_meta()
            .tabular()
            .text_color(fill::idle(cx))
            .child(figures(id.clone(), told.clone()))
            .test_text(told);
        h_flex()
            .id(child(&id, HINT))
            .flex_none()
            .h_full()
            .justify_end()
            .gap(space::S2)
            .when(self.shown.leaf.annotated(), |column| {
                column.w(home::PROGRESS)
            })
            .children(steps.are_drawn.then(|| self.segments(all, cx)))
            .child(count)
            .tooltip(move |window, cx| Tooltip::new(hint.clone()).build(window, cx))
    }

    fn work(&self, drawn: &Drawn) -> impl IntoElement + use<> {
        let counted = self.shown.steps.map(|steps| steps.all);
        let hint = counted.map(|all| {
            let told = say::signal::spoken_steps(all.done, all.total);
            SharedString::from(say::capital(&told))
        });
        div()
            .id(ids::line_on_home(self.shown.id))
            .flex_none()
            .w(home::PROGRESS)
            .h_full()
            .child(at_home(drawn.clone()))
            .when_some(hint, |line, hint| {
                line.tooltip(move |window, cx| Tooltip::new(hint.clone()).build(window, cx))
            })
            .test_support()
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
            Way::Review => to_the_changes(say::home::review(), cockpit, id),
            Way::Send => to_the_push(cockpit, id),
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
        let way = shown.way.map(|way| self.way(way, cx));
        let way = way.map(|way| match is_asked {
            true => way.child(inline_icon(IconName::ChevronRight).text_color(fill::idle(cx))),
            false => way,
        });
        let (name, text) = (shown.name.clone(), shown.text.clone());
        let state = flag((id, shown.agent), shown.sign, false, PLACE);
        let steps = shown.steps.filter(|_| shown.work.is_none());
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
                    .child(sign(own(id, PLACE)))
                    .child(words(
                        (id, name),
                        (text, state),
                        (leaf, is_asked, bright),
                        cx,
                    ))
                    .tooltip(told),
            )
            .children(shown.work.as_ref().map(|drawn| self.work(drawn)))
            .children(steps.map(|steps| self.steps(steps, cx)))
            .when(has_ended, |row| row.child(self.lines(cx)))
            .child(last_place(
                cockpit,
                (id, PLACE),
                shown.hand.acts,
                Some(clock(shown.age.clone(), cx)),
            ))
            .map(|row| match has_ended {
                true => row.child(
                    h_flex()
                        .flex_none()
                        .w(home::WAY)
                        .justify_end()
                        .children(way),
                ),
                false => row.children(way),
            })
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
