use std::rc::Rc;

use ade_core::team::Member;
use ade_core::{Standing, Word, WordKind};
use gpui_kit::assets::IconName;
use gpui_kit::base::MotionReveal;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Hsla, Role as Aria, SharedString, Stateful, StyledText,
    TestSupportExt, TextStyle, Window, canvas, div, px,
};

use super::TeamView;
use super::around::Around;
use super::eye::{Came, Fold};
use super::light::running;
use super::look::{Icon, Look};
use super::plan::{Key, Place, Row};
use super::ring::{Mood, state, worn};
use super::spots::Spot;
use super::who::{ink, mark};
use super::words::{self, Urgent};
use crate::fill;
use crate::focus::Keyboard as _;
use crate::ids;
use crate::tokens::{Type, mix, radius, space, team};
use crate::widgets::inline_icon;

const AIR: &str = "  ";

fn wide_open(text: &Urgent, base: &TextStyle, cx: &App) -> StyledText {
    let command = text.command.clone().unwrap_or_default();
    let air = if command.is_empty() { "" } else { AIR };
    let whole = format!("{}{air}{command}", text.told);
    let command = command.len();
    let plain = whole.len() - command;
    let mut mono = base.clone();
    mono.font_family = cx.theme().mono_font_family.clone();
    let runs = [base.to_run(plain), mono.to_run(command)];
    let runs = runs.into_iter().filter(|run| run.len > 0).collect();
    StyledText::new(whole).with_runs(runs)
}

fn told_under(urgent: &Urgent, window: &Window, cx: &App) -> Div {
    let mut base = window.text_style();
    base.font_family = cx.theme().font_family.clone();
    base.color = cx.theme().foreground;
    div()
        .w_full()
        .type_code()
        .text_ellipsis()
        .line_clamp(team::URGENT_LINES)
        .text_color(cx.theme().foreground)
        .child(wide_open(urgent, &base, cx))
}

fn is_at_work(member: &Member) -> bool {
    matches!(member.standing(), Standing::Starts | Standing::Works)
}

fn idle(is_lit: bool, cx: &App) -> Hsla {
    match is_lit {
        true => fill::idle_lit(cx),
        false => fill::idle(cx),
    }
}

fn clock(member: &Member, is_lit: bool, around: &Around<'_>, cx: &App) -> Option<AnyElement> {
    let stands = cx.reduce_motion() && !around.eye.is_a_film();
    if member.is_main() || !is_at_work(member) || stands {
        return None;
    }
    let spent = words::span(member.worked(around.eye.at));
    let clock = div()
        .id(ids::team_clock(member.key()))
        .flex_none()
        .min_w(team::TIME)
        .text_right()
        .tabular()
        .text_color(idle(is_lit, cx))
        .child(SharedString::from(spent))
        .test_support();
    Some(clock.into_any_element())
}

fn said_in_the_row(member: &Member, around: &Around<'_>) -> Option<String> {
    let near = |text: &str| around.cast.near(text);
    let task = Some(member.task())
        .filter(|task| !task.is_empty())
        .map(near);
    let is_told = around.found == Some(member.key());
    let every = around.look.tells_every_task();
    match member.standing() {
        Standing::Done if member.is_main() || is_told => None,
        Standing::Done if every => words::report(member).map(|told| near(&told)).or(task),
        Standing::Starts | Standing::Works | Standing::AsksYou => {
            task.or_else(|| Some(words::now(member, around.cast)))
        }
        _ if member.is_main() => Some(words::now(member, around.cast)),
        _ => task.filter(|_| every),
    }
}

fn mood(member: &Member, around: &Around<'_>) -> Mood {
    Mood {
        is_asked_beside: around.is_asked_beside(member),
        turns: !around.eye.is_a_film(),
    }
}

fn runs(member: &Member, around: &Around<'_>, cx: &App) -> bool {
    is_at_work(member) && !around.eye.is_a_film() && !cx.reduce_motion()
}

fn task(
    member: &Member,
    (stands, is_lit): (bool, bool),
    around: &Around<'_>,
    cx: &App,
) -> Option<Div> {
    let theme = cx.theme();
    let told = match (stands, member.task()) {
        (true, task) if !task.is_empty() => around.cast.near(task),
        _ => said_in_the_row(member, around)?,
    };
    let told = SharedString::from(told.replace('\n', " "));
    let base = match member.is_open() || stands {
        true => theme.muted_foreground,
        false => idle(is_lit, cx),
    };
    let line = div().flex_1().min_w_0().truncate().text_color(base);
    Some(match runs(member, around, cx) {
        true => line.child(running(told, base, theme.foreground)),
        false => line.child(told),
    })
}

fn is_talk_to(word: &Word, key: Key) -> bool {
    word.to.is(key) && matches!(word.kind, WordKind::Message | WordKind::Report)
}

impl TeamView {
    pub(super) fn measured(&self, place: Place) -> impl IntoElement + use<> {
        let places = Rc::clone(&self.places);
        canvas(
            move |bounds, _, _| {
                places.borrow_mut().insert(place, bounds);
            },
            |_, (), _, _| {},
        )
        .absolute()
        .inset_0()
    }

    pub(super) fn framed(
        &self,
        id: impl Into<gpui_kit::ElementId>,
        place: Place,
        label: String,
        window: &Window,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let row = v_flex()
            .id(id)
            .relative()
            .flex_none()
            .w_full()
            .rounded(radius::MD)
            .role(Aria::Button)
            .aria_label(label)
            .cursor_pointer()
            .child(self.measured(place))
            .children(
                self.walk
                    .is_here(place)
                    .then(|| self.walk.sight_in(&self.rows)),
            );
        match self.walked && self.walk.is_focused(window) && self.walk.is_here(place) {
            true => self.walk.stop(place, row.keyboard_ring(cx)),
            false => self.walk.stop(place, row),
        }
    }

    pub(super) fn lit_for(&self, key: Key, around: &Around<'_>) -> f32 {
        let words = around.picture.words.iter().rev();
        let mut lit = 0.0_f32;
        for word in words {
            if self.lit == Some(word.id()) && word.is_by_or_to(key) {
                return 1.0;
            }
            if is_talk_to(word, key) {
                lit = lit.max(around.eye.light(word.id(), word.at));
            }
        }
        lit
    }

    fn icon(member: &Member, around: &Around<'_>, name: Hsla, cx: &App) -> Div {
        let slot = f32::from(team::SLOT);
        let row = around.plan.row;
        if around.look.wears_its_state() {
            let out = (f32::from(team::RING_WORN) - slot) / 2.0;
            let icon = worn(member, mood(member, around), name, cx);
            let top = (row - f32::from(team::RING_WORN)) / 2.0;
            return div().absolute().top(px(top)).ml(px(-out)).child(icon);
        }
        div().absolute().top_0().child(mark(member, px(row), cx))
    }

    fn head_of_a_row(
        &self,
        (member, depth): (&Member, usize),
        spot: Spot,
        came: Came,
        around: &Around<'_>,
        cx: &Context<Self>,
    ) -> Div {
        let (row, turn) = (around.plan.row, around.turn);
        let folded = around.eye.folded(member);
        let is_over = !member.is_open();
        let quiet = if is_over { folded.share() } else { 0.0 };
        let theme = cx.theme();
        let name_ink = mix(theme.foreground, theme.muted_foreground, quiet);
        let tree = Spot {
            icon: f32::from(space::S2) + depth as f32 * team::LANE,
            name: around.look.text_left(depth),
            wide: spot.wide,
        };
        let stays = match around.look.icon() {
            Icon::OnlyInTheTree => false,
            Icon::InTheBar => !member.is_main(),
            Icon::AheadOfTheBars => true,
        };
        let shown = came.words * around.uncovered(member.key(), spot);
        let icon = Self::icon(member, around, ink(member.standing(), cx), cx)
            .left(px(turn.between(tree.icon, spot.icon)))
            .opacity(shown * if stays { 1.0 } else { turn.tree });
        let name = div()
            .absolute()
            .top(px((row - team::LINE) / 2.0))
            .left(px(turn.between(tree.name, spot.name)))
            .w(px(spot.wide + 1.0))
            .truncate()
            .type_body()
            .font_medium()
            .text_color(name_ink)
            .opacity(shown)
            .child(SharedString::from(around.cast.name(member.key())));
        let stands = is_over && folded == Fold::Stands;
        let is_lit = self.plate.is_over(Place::Member(member.key()));
        let words = folded.words();
        let rise = space::S1 * (1.0 - words);
        let tail = (turn.tree > 0.0).then(|| {
            let left = tree.name + spot.wide + f32::from(space::S3);
            h_flex()
                .absolute()
                .top_0()
                .bottom_0()
                .left(px(left))
                .right(space::S2)
                .justify_end()
                .gap(space::S2)
                .type_body()
                .opacity(shown * turn.tree)
                .children(
                    task(member, (stands, is_lit), around, cx)
                        .map(|task| task.opacity(words).relative().top(rise)),
                )
                .children(clock(member, is_lit, around, cx))
                .when(!around.look.wears_its_state(), |tail| {
                    tail.child(state(member, mood(member, around), cx))
                })
        });
        div()
            .relative()
            .flex_none()
            .w_full()
            .h(px(row))
            .child(icon)
            .child(name)
            .children(tail)
    }

    fn member_row(
        &self,
        (whole, depth): (&Member, usize),
        around: &Around<'_>,
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        let key = whole.key();
        let place = Place::Member(key);
        let row = around.plan.row;
        let seen = around.picture.who(key).zip(around.spots.get(&key));
        let Some((member, spot)) = seen else {
            let empty = div().relative().flex_none().w_full().h(px(row));
            return empty.child(self.measured(place)).into_any_element();
        };
        let came = around.eye.came(member);
        let is_beside = around.is_asked_beside(member);
        let name = around.cast.name(key);
        let label = match is_beside {
            true => format!("{name}, {}", words::NEEDS_YOU),
            false => format!("{name}, {}", words::spoken(member, around.cast)),
        };
        let told = self.told.of(key);
        let under = told.map(|(urgent, opening)| {
            let edge = opening.edge(window, cx);
            let told = div()
                .w_full()
                .pl(px(around.look.text_left(depth)))
                .pr(space::S2)
                .pb(px(team::UNDER))
                .opacity(around.turn.tree * edge.words)
                .child(told_under(urgent, window, cx));
            let share = (1.0 - around.turn.share) * edge.opened;
            MotionReveal::new(
                ids::team_told(key, "urgent"),
                share,
                told.into_any_element(),
            )
        });
        let is_a_film = around.eye.is_a_film();
        let opened = if is_a_film { 1.0 } else { came.opened };
        self.framed(ids::team_member(key), place, label, window, cx)
            .when(opened < 1.0, |line| {
                line.h(px(row * opened)).overflow_hidden()
            })
            .child(self.head_of_a_row((member, depth), *spot, came, around, cx))
            .children(under)
            .on_hover(cx.listener(move |this, over: &bool, _, cx| {
                this.go_over(place, *over, cx);
            }))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.press_member(key, window, cx);
            }))
            .test_support()
            .into_any_element()
    }

    fn fold_row(
        &self,
        row: &Row<'_>,
        text: String,
        look: Look,
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        let place = row.place();
        let left = space::S2 + px(row.depth() as f32 * team::LANE);
        let air = look.text_left(0) - f32::from(space::S2 + team::SLOT);
        let sign = inline_icon(IconName::ChevronRight).text_color(fill::idle(cx));
        self.framed(ids::team_fold(place), place, text.clone(), window, cx)
            .h(px(team::TIGHT))
            .justify_center()
            .pl(left)
            .type_body()
            .text_color(cx.theme().muted_foreground)
            .child(
                h_flex()
                    .gap(px(air))
                    .child(
                        h_flex()
                            .flex_none()
                            .w(team::SLOT)
                            .justify_center()
                            .child(sign),
                    )
                    .child(SharedString::from(text)),
            )
            .on_hover(cx.listener(move |this, over: &bool, _, cx| {
                this.go_over(place, *over, cx);
            }))
            .on_click(cx.listener(move |this, _, _, cx| this.open_fold(place, cx)))
            .test_support()
            .into_any_element()
    }

    pub(super) fn row(
        &self,
        row: &Row<'_>,
        around: &Around<'_>,
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        let fold = |text: String| self.fold_row(row, text, around.look, window, cx);
        match row {
            Row::Member { member, depth } => self.member_row((member, *depth), around, window, cx),
            Row::Done { count, .. } => fold(format!("{count} done")),
            Row::More { count, asks: 0 } => fold(format!("{count} more")),
            Row::More { count, asks } => {
                let verb = if *asks == 1 { "needs you" } else { "need you" };
                fold(format!("{count} more, {asks} {verb}"))
            }
        }
    }
}
