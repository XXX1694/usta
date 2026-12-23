use std::rc::Rc;

use ade_core::WordKind;
use ade_core::team::Member;
use gpui_kit::assets::IconName;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, FontWeight, Pixels, Role as Aria, SharedString, Stateful,
    TestSupportExt, Window, canvas, div, px,
};

use super::TeamView;
use super::act::{act, state, width_of};
use super::around::Around;
use super::plan::{Key, Place, Row, text_left};
use super::who::{mark, sign};
use super::words::{self, Urgent, urgent};
use crate::fill;
use crate::focus::Keyboard as _;
use crate::ids;
use crate::tokens::{Type, mix, radius, size, space, team};
use crate::widgets::{inline_icon, mono};

const LEADS: &str = "Answer in the chat";
const TIGHT_LINE: f32 = 20.;
const BODY: f32 = 14.;
const NOTE: f32 = 12.;

fn in_full(urgent: Urgent, is_beside: bool, cx: &App) -> Div {
    let whole = |text: String| {
        div()
            .w_full()
            .text_ellipsis()
            .line_clamp(team::URGENT_LINES)
            .child(SharedString::from(text))
    };
    match urgent {
        Urgent::Asks(what) => {
            let label = match what.is_empty() || is_beside {
                true => words::NEEDS_YOU.to_owned(),
                false => format!("{}:", words::NEEDS_YOU),
            };
            h_flex()
                .w_full()
                .items_start()
                .gap(space::S1)
                .type_meta()
                .text_color(fill::waiting(cx))
                .child(div().flex_none().child(SharedString::from(label)))
                .when(!is_beside, |line| {
                    line.child(
                        mono(what, cx)
                            .flex_1()
                            .min_w_0()
                            .text_ellipsis()
                            .line_clamp(team::URGENT_LINES),
                    )
                })
        }
        Urgent::Failed { why, next } => v_flex()
            .w_full()
            .type_meta()
            .child(whole(why).text_color(cx.theme().danger))
            .when(!next.is_empty(), |told| {
                told.child(whole(next).text_color(cx.theme().muted_foreground))
            }),
    }
}

fn clock(member: &Member, line: Pixels, around: &Around<'_>, cx: &App) -> Option<AnyElement> {
    let stands = member.is_open() && cx.reduce_motion() && !around.eye.is_a_film();
    let spent = words::span(member.worked(around.eye.at));
    let told = words::runs(member).map(|runs| {
        div()
            .id(ids::team_runs(member.key()))
            .aria_label(runs.clone())
            .flex_none()
            .text_color(fill::idle(cx))
            .child(SharedString::from(runs))
            .test_support()
    });
    (!member.is_main() && !stands).then(|| {
        h_flex()
            .flex_none()
            .gap(space::S2)
            .type_note()
            .line_height(line)
            .children(told)
            .child(
                div()
                    .id(ids::team_spent(member.key()))
                    .aria_label(spent.clone())
                    .flex_none()
                    .min_w(team::TIME)
                    .text_right()
                    .text_color(cx.theme().muted_foreground)
                    .child(SharedString::from(spent))
                    .test_support(),
            )
            .into_any_element()
    })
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
        let hover = fill::hover(cx);
        let row = v_flex()
            .id(id)
            .relative()
            .flex_none()
            .w_full()
            .pr(space::S2)
            .rounded(radius::MD)
            .role(Aria::Button)
            .aria_label(label)
            .hover(move |row| row.bg(hover))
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

    fn lit_by_a_message(key: Key, around: &Around<'_>) -> f32 {
        let said = around.picture.words.iter().rev();
        let to_it = said.filter(|word| {
            word.to.is(key) && matches!(word.kind, WordKind::Message | WordKind::Report)
        });
        to_it
            .map(|word| around.eye.light(word.id(), word.at))
            .fold(0.0, f32::max)
    }

    fn member_row(
        &self,
        (member, depth): (&Member, usize),
        around: &Around<'_>,
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        let key = member.key();
        let place = Place::Member(key);
        let is_tight = around.plan.is_tight;
        let name = around.cast.name(key);
        let urgent = urgent(member, around.picture).map(|told| told.near(around.cast));
        let is_urgent = urgent.is_some();
        let asks = member.asks().first().map(|ask| ask.id);
        let is_beside = asks.is_some_and(|ask| around.beside.contains(&ask));
        let (came, folded) = (around.eye.came(member), around.eye.folded(member));
        let line = match is_tight {
            true => px(TIGHT_LINE),
            false => size::TITLE_LINE,
        };
        let is_over = !member.is_open();
        let quiet = if is_over {
            folded.share().max(f32::from(is_urgent))
        } else {
            0.0
        };
        let is_found = around.found == Some(key);
        let is_told = !is_urgent && !is_found && !(is_tight && is_over);
        let title = div()
            .min_w_0()
            .truncate()
            .type_body()
            .line_height(line)
            .text_color(mix(cx.theme().foreground, fill::soft(cx), quiet))
            .when(!is_over, |title| title.font_medium())
            .when(is_told, |title| title.flex_shrink_0().max_w_full())
            .child(SharedString::from(name.clone()));
        let marked = key.is_some_and(|key| around.marked.contains(&key));
        let room = is_told.then(|| {
            let face = cx.theme().font_family.clone();
            let weight = match is_over {
                true => FontWeight::NORMAL,
                false => FontWeight::MEDIUM,
            };
            let gap = f32::from(space::S2);
            let name = width_of(&name, BODY, face.clone(), weight, window);
            let spent = words::span(member.worked(around.eye.at));
            let clock = width_of(&spent, NOTE, face, FontWeight::NORMAL, window);
            let clock = clock.max(f32::from(team::TIME)) + f32::from(space::S1);
            let runs = words::runs(member).map_or(0.0, |runs| {
                let face = cx.theme().font_family.clone();
                width_of(&runs, NOTE, face, FontWeight::NORMAL, window) + gap
            });
            let clock = clock + runs;
            let clock = if member.is_main() { 0.0 } else { clock };
            let sign = if marked {
                f32::from(team::SIGN) + gap
            } else {
                0.0
            };
            let ends = clock + f32::from(team::SLOT) + gap * 2.0;
            around.plan.width - text_left(depth) - name - sign - gap - ends
        });
        let act = room.and_then(|room| act(member, around, room, window, cx));
        let first = h_flex()
            .w_full()
            .h(line)
            .gap(space::S2)
            .child(mark(member, line, cx))
            .child(
                h_flex()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .gap(space::S2)
                    .child(title)
                    .when(marked, |line| {
                        line.children(sign(member).map(|sign| sign.mark(team::SIGN)))
                    })
                    .children(act.map(|act| act.opacity(folded.words()))),
            )
            .child(
                h_flex()
                    .flex_none()
                    .gap(space::S1)
                    .children(clock(member, line, around, cx))
                    .child(state(member, cx)),
            );
        let second = urgent.map(|urgent| {
            div()
                .w_full()
                .pl(space::S2 + team::SLOT)
                .pr(space::S5)
                .child(in_full(urgent, is_beside, cx))
        });
        let (over, whole) = match is_tight {
            true => (px(1.), team::TIGHT),
            false => (
                space::S0_5,
                team::OPEN + (team::FOLDED - team::OPEN) * folded.share(),
            ),
        };
        let under = match is_tight {
            true => team::BAR_TIGHT + team::UNDER_BAR_TIGHT,
            false => team::BAR + team::UNDER_BAR + f32::from(space::S1),
        };
        let light = Self::lit_by_a_message(key, around);
        let hint = match asks {
            Some(_) if is_beside => None,
            Some(_) => Some(SharedString::from(LEADS)),
            None => Some(SharedString::from(words::now(member, around.cast).whole())),
        };
        let label = match is_beside {
            true => format!("{name}, {}", words::NEEDS_YOU),
            false => format!("{name}, {}", words::spoken(member, around.cast)),
        };
        self.framed(ids::team_member(key), place, label, window, cx)
            .pl(space::S2 + px(depth as f32 * team::LANE))
            .pt(over)
            .map(|row| match is_urgent {
                true => row.pb(px(under)),
                false => row.h(px(whole * came.opened)),
            })
            .when(came.moves(), |row| {
                row.overflow_hidden().opacity(came.words)
            })
            .when(light > 0.0, |row| {
                let ground = fill::hover(cx);
                row.child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded(radius::MD)
                        .bg(ground.opacity(light)),
                )
            })
            .child(first)
            .children(second)
            .child(self.bar(member, around, cx))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.press_member(key, window, cx);
            }))
            .when_some(hint, |row, hint| {
                row.tooltip(move |window, cx| Tooltip::new(hint.clone()).build(window, cx))
            })
            .test_support()
            .into_any_element()
    }

    fn fold_row(
        &self,
        row: &Row<'_>,
        text: String,
        needs_you: bool,
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        let place = row.place();
        let ink = match needs_you {
            true => fill::waiting(cx),
            false => cx.theme().muted_foreground,
        };
        let left = space::S2 + px(row.depth() as f32 * team::LANE);
        self.framed(ids::team_fold(place), place, text.clone(), window, cx)
            .h(px(team::TIGHT))
            .justify_center()
            .pl(left)
            .type_meta()
            .text_color(ink)
            .child(
                h_flex()
                    .gap(space::S2)
                    .child(
                        h_flex()
                            .flex_none()
                            .w(team::SLOT)
                            .justify_center()
                            .child(inline_icon(IconName::ChevronRight)),
                    )
                    .child(SharedString::from(text)),
            )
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
        match row {
            Row::Member { member, depth } => self.member_row((member, *depth), around, window, cx),
            Row::Done { count, .. } => {
                self.fold_row(row, format!("{count} done"), false, window, cx)
            }
            Row::More { count, asks: 0 } => {
                self.fold_row(row, format!("{count} more"), false, window, cx)
            }
            Row::More { count, asks } => {
                let verb = if *asks == 1 { "needs you" } else { "need you" };
                let text = format!("{count} more, {asks} {verb}");
                self.fold_row(row, text, true, window, cx)
            }
        }
    }
}
