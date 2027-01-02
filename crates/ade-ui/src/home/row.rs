use ade_core::{SessionId, TaskProgress};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::{ActiveTheme, Sizable as _, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Entity, Hsla, Pixels, SharedString, TestSupportExt, Window, div,
};

use super::PLACE;
use super::ask::to_the_chat;
use super::keys::{Keys, Spot};
use super::line::{Sheet, clock, island_frame, last_place, project_named};
use super::shown::{Shown, Steps, Way, segment_width};
use super::turn::{turned, words as comes};
use crate::cockpit::{Cockpit, HomeKey};
use crate::figures::figures;
use crate::fill;
use crate::motion::{Words, child, part_of, said_anew};
use crate::pill::{Says, pill};
use crate::session_sign;
use crate::shortcuts::asks_where_it_pushes;
use crate::signal::{Sign, Told, flag, own};
use crate::surface::Joint;
use crate::tip;
use crate::tokens::{Type, home, island, mix, radius, size, space};
use crate::widgets::{as_many_as_fit, inline_icon};
use crate::words::Words as _;
use crate::workline::{Drawn, at_home};
use crate::{ids, session_menu};

const HINT: &str = "hint";

pub(super) fn island_high() -> Pixels {
    home::ISLAND.px()
}

pub(super) fn height() -> Pixels {
    island_high() + island::GAP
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
    text: Option<SharedString>,
    (is_asked, bright): (bool, Hsla),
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
        said.min_w_0().type_meta().text_color(ink)
    });
    let name = div()
        .w_full()
        .truncate()
        .type_body()
        .font_medium()
        .text_color(bright)
        .child(name.clone())
        .test_text(name);
    v_flex().w_full().min_w_0().child(name).children(text)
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
        let all_of_them = (width + space::S1) * all.total as f32 - space::S1;
        let road = h_flex()
            .id(ids::road_of_steps(PLACE, self.shown.id))
            .flex_none()
            .h(home::FOOT)
            .gap(space::S1)
            .children(inks.map(|ink| segment(width, ink)))
            .test_support();
        as_many_as_fit(home::FOOT)
            .flex_shrink_1()
            .w(all_of_them.ceil())
            .child(div().flex_none().w_0().h(home::FOOT))
            .child(road)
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
            .flex_shrink_1()
            .min_w_0()
            .h_full()
            .justify_end()
            .gap(space::S2)
            .children(steps.are_drawn.then(|| self.segments(all, cx)))
            .child(count)
            .tooltip(move |window, cx| tip::words(hint.clone()).build(window, cx))
    }

    fn work(&self, drawn: &Drawn) -> impl IntoElement + use<> {
        let counted = self.shown.steps.map(|steps| steps.all);
        let hint = counted.map(|all| {
            let told = say::signal::spoken_steps(all.done, all.total);
            SharedString::from(say::capital(&told))
        });
        div()
            .id(ids::line_on_home(self.shown.id))
            .flex_shrink_1()
            .min_w_0()
            .w(home::PROGRESS)
            .h_full()
            .child(at_home(drawn.clone()))
            .when_some(hint, |line, hint| {
                line.tooltip(move |window, cx| tip::words(hint.clone()).build(window, cx))
            })
            .test_support()
    }

    fn lines(&self, cx: &App) -> AnyElement {
        let id = ids::lines_of(PLACE, self.shown.id);
        let told = self.shown.changed.clone();
        let lines = h_flex()
            .flex_none()
            .type_meta()
            .tabular()
            .text_color(fill::idle(cx));
        match told {
            Some(told) => {
                let lines = lines.child(figures(id, told.clone()));
                lines.test_text(told).into_any_element()
            }
            None => lines.into_any_element(),
        }
    }

    fn state(&self, cx: &App) -> AnyElement {
        let shown = &self.shown;
        let id = shown.id;
        if let Some(waits) = shown.waits.clone() {
            let said = pill(ids::waits_on_home(id), waits, Says::Waits, cx);
            return said.test_support().into_any_element();
        }
        let (word, says) = match shown.sign {
            sign if sign.works() => (say::labels::working(), Says::Works(id)),
            Sign::Failed => (say::labels::failed(), Says::Failed),
            Sign::Ready => (say::home::ready(), Says::Passed),
            _ => (say::home::at_rest(), Says::Rests),
        };
        let said = pill(ids::state_on_home(id), word, says, cx);
        said.test_support().into_any_element()
    }

    fn head(&self, cx: &App) -> Div {
        let shown = &self.shown;
        let id = shown.id;
        let sign = Some(shown.sign).filter(|sign| *sign != Sign::NeedsYou);
        let place = shown.place.as_ref();
        let place = place.map(|(name, stack)| project_named(name.clone(), stack.as_deref(), cx));
        h_flex()
            .w_full()
            .h(size::KEY)
            .gap(space::S2)
            .child(own(id, PLACE))
            .child(place.unwrap_or_else(|| div().flex_1()))
            .children(sign.map(|sign| flag((id, shown.agent), sign, false, PLACE)))
            .child(self.state(cx))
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
            .small()
            .offered(cx.theme().foreground, cx)
            .flex_none()
            .tab_stop(self.shown.hand.is_here)
    }

    fn whole(&self, window: &mut Window, cx: &mut App) -> AnyElement {
        let shown = &self.shown;
        let (cockpit, keys, id) = (&self.cockpit, &self.keys, shown.id);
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
        let way = shown.way.map(|way| self.way(way, cx));
        let way = way.map(|way| match is_asked {
            true => way.child(inline_icon(IconName::ChevronRight).text_color(fill::idle(cx))),
            false => way,
        });
        let (name, text) = (shown.name.clone(), shown.text.clone());
        let steps = shown.steps.filter(|_| shown.work.is_none());
        let said = words((id, name), text, (is_asked, bright), cx)
            .id(ids::session_words(PLACE, id))
            .tooltip(told);
        let age = (!is_asked).then(|| clock(shown.age.clone(), cx));
        let foot = h_flex()
            .w_full()
            .h(home::FOOT)
            .gap(space::S2)
            .child(self.lines(cx))
            .child(div().flex_1())
            .children(shown.work.as_ref().map(|drawn| self.work(drawn)))
            .children(steps.map(|steps| self.steps(steps, cx)))
            .child(last_place(cockpit, (id, PLACE), shown.hand.acts, age))
            .children(way);
        let over = v_flex()
            .w_full()
            .gap(home::ISLAND_GAP)
            .child(self.head(cx))
            .child(said);
        let row = v_flex().id(ids::session_menu(PLACE, id)).size_full();
        let row = keys
            .walkable(row, spot, shown.spoken.clone(), press, cx)
            .rounded(radius::XL)
            .cursor_pointer()
            .p(island::PAD)
            .justify_between()
            .child(over)
            .child(foot)
            .test_support()
            .map(|row| keys.stop(spot, row, cx))
            .context_menu(session_menu::menu(cockpit, id))
            .occlude(true);
        let sheet = match is_asked {
            true => Sheet::Waits(id),
            false => Sheet::Plain(Joint::Alone),
        };
        let opened = cockpit.clone();
        island_frame(ids::home_card(id), sheet, keys, spot, window, cx)
            .h(island_high())
            .cursor_pointer()
            .on_click(move |_, _, cx| opened.update(cx, |cockpit, cx| cockpit.open_session(id, cx)))
            .child(row)
            .test_support()
            .into_any_element()
    }
}

impl Render for Row {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .pb(island::GAP)
            .child(self.whole(window, cx))
    }
}
