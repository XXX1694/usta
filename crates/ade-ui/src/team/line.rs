use ade_core::Standing;
use ade_core::team::Member;
use gpui_kit::base::MotionReveal;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Hsla, SharedString, StyledText, TestSupportExt, TextRun, Window,
    div, px,
};

use super::TeamView;
use super::around::Around;
use super::fold::{Came, Fold};
use super::plan::{Place, text_left};
use super::ring::{Mood, state};
use super::spots::Spot;
use super::who::mark;
use super::whole;
use super::words::{self, Urgent};
use crate::craft::shimmer;
use crate::fill;
use crate::ids;
use crate::pulse::in_time;
use crate::tokens::{Type, face, mix, motion, size, space, team};
use crate::widgets::dot;

const AIR: &str = "  ";

fn wish(urgent: &Urgent, window: &Window, cx: &App) -> (SharedString, Vec<TextRun>) {
    let command = urgent.command.clone().unwrap_or_default();
    let air = if command.is_empty() { "" } else { AIR };
    let whole = format!("{}{air}{command}", urgent.told).replace('\n', " ");
    let theme = cx.theme();
    let mut plain = window.text_style();
    plain.font_family = theme.font_family.clone();
    plain.color = theme.foreground;
    let mut mono = plain.clone();
    mono.font_family = theme.mono_font_family.clone();
    let runs = [
        plain.to_run(whole.len() - command.len()),
        mono.to_run(command.len()),
    ];
    let runs = runs.into_iter().filter(|run| run.len > 0).collect();
    (whole.into(), runs)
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

fn runs(member: &Member, around: &Around<'_>, cx: &App) -> bool {
    is_at_work(member) && !around.eye.is_a_film() && !cx.reduce_motion()
}

fn cleared(left: f32, depth: usize) -> f32 {
    let over = left - text_left(depth) - f32::from(space::S3);
    (1.0 - over / f32::from(space::S6)).clamp(0.0, 1.0)
}

fn task(
    member: &Member,
    (is_lit, cleared): (bool, f32),
    around: &Around<'_>,
    cx: &App,
) -> Option<Div> {
    let folded = around.eye.folded(member);
    let is_done = member.standing() == Standing::Done;
    let words = folded.words();
    if is_done && (words <= 0.0 || member.is_main()) {
        return None;
    }
    let told = match (member.is_main(), member.task()) {
        (true, _) | (_, "") => words::now(member, around.cast),
        (false, task) => around.cast.near(task),
    };
    let theme = cx.theme();
    let told = SharedString::from(told.replace('\n', " "));
    let base = match member.is_open() || is_done {
        true => theme.muted_foreground,
        false => idle(is_lit, cx),
    };
    let rise = match folded {
        Fold::Open(_) => space::S1 * (1.0 - words),
        Fold::Stands | Fold::Folds(_) => px(0.),
    };
    let ink = if is_done || member.is_open() {
        words
    } else {
        1.0
    };
    let line = div()
        .relative()
        .top(rise)
        .flex_1()
        .min_w_0()
        .truncate()
        .text_color(base)
        .opacity(ink * cleared);
    Some(match runs(member, around, cx) {
        true => {
            let bright = theme.foreground;
            line.child(in_time(motion::LIGHT, move |at| {
                shimmer(told, base, bright, motion::lit(at)).into_any_element()
            }))
        }
        false => line.child(told),
    })
}

fn asks_openly(member: &Member, around: &Around<'_>) -> bool {
    member.standing() == Standing::AsksYou && !around.is_asked_beside(member)
}

fn amber(member: &Member, spot: Spot, around: &Around<'_>, cx: &App) -> Option<AnyElement> {
    let turn = around.turn;
    let side = f32::from(size::DOT);
    let at_the_edge = around.lanes.right - (f32::from(team::SLOT) + side) / 2.0;
    let (left, ink) = match turn.tree > 0.0 {
        true => (at_the_edge, turn.tree),
        false => (spot.dot, turn.time * spot.ink_of_the_dot()),
    };
    asks_openly(member, around).then(|| {
        dot(fill::waiting(cx))
            .id(ids::team_asks(member.key()))
            .absolute()
            .top(px((team::ROW.points() - side) / 2.0))
            .left(px(left))
            .opacity(ink)
            .test_support()
            .into_any_element()
    })
}

impl TeamView {
    pub(super) fn head_of_a_row(
        &self,
        (member, depth): (&Member, usize),
        spot: Spot,
        came: Came,
        around: &Around<'_>,
        cx: &Context<Self>,
    ) -> Div {
        let turn = around.turn;
        let is_over = !member.is_open();
        let quiet = match is_over {
            true => around.eye.folded(member).share(),
            false => 0.0,
        };
        let theme = cx.theme();
        let name_ink = mix(theme.foreground, theme.muted_foreground, quiet);
        let shown = came.words * around.uncovered(member.key(), spot);
        let icon = div()
            .absolute()
            .top_0()
            .left(space::S2 + px(depth as f32 * team::LANE.points()))
            .opacity(turn.tree)
            .child(mark(member, px(team::ROW.points()), cx));
        let left = turn.between(text_left(depth), spot.name);
        let name = div()
            .absolute()
            .top(px((team::ROW.points() - team::LINE.points()) / 2.0))
            .left(px(left))
            .w(px(spot.wide + 1.0))
            .truncate()
            .type_body()
            .font_medium()
            .text_color(name_ink)
            .child(SharedString::from(around.cast.name(member.key())));
        let is_lit = self.plate.is_over(Place::Member(member.key()));
        let mood = Mood {
            is_asked_beside: around.is_asked_beside(member),
            turns: !around.eye.is_a_film(),
        };
        let state = match asks_openly(member, around) {
            true => div().flex_none().size(team::SLOT).into_any_element(),
            false => state(member, mood, cx),
        };
        let tail = (turn.tree > 0.0).then(|| {
            h_flex()
                .absolute()
                .top_0()
                .bottom_0()
                .left(px(text_left(depth) + spot.wide + f32::from(space::S3)))
                .right(space::S2)
                .justify_end()
                .gap(space::S2)
                .type_body()
                .opacity(turn.tree)
                .children(task(member, (is_lit, cleared(left, depth)), around, cx))
                .children(clock(member, is_lit, around, cx))
                .child(state)
        });
        div()
            .relative()
            .flex_none()
            .w_full()
            .h(px(team::ROW.points()))
            .opacity(shown)
            .child(icon)
            .child(name)
            .children(tail)
            .children(amber(member, spot, around, cx))
    }

    pub(super) fn told_under(
        &self,
        (member, depth): (&Member, usize),
        spot: Spot,
        around: &Around<'_>,
        window: &Window,
        cx: &Context<Self>,
    ) -> Option<MotionReveal> {
        let key = member.key();
        let (urgent, opening) = self.told.of(key)?;
        let (edge, turn) = (opening.edge(window, cx), around.turn);
        let (whole, runs) = wish(urgent, window, cx);
        let system = window.text_system();
        let line = system.shape_line(whole.clone(), face::META.px(), &runs, None);
        let room = around.lanes.right - text_left(depth);
        let wide = (f32::from(line.width()) + 1.0).min(room);
        let (shown, runs) = whole::within((whole, runs), urgent.most_lines(), px(wide), window);
        let last = around.lanes.right - team::BAR_PAD.points() - wide;
        let under_the_bar = spot.name.min(last).max(around.lanes.left);
        let (left, ink, opened) = match urgent.is_asked {
            true => (
                turn.between(text_left(depth), under_the_bar),
                edge.words,
                edge.opened,
            ),
            false => (
                text_left(depth),
                edge.words * turn.tree,
                edge.opened * (1.0 - turn.share),
            ),
        };
        let told = div()
            .w_full()
            .pl(px(left))
            .pb(px(team::UNDER.points()))
            .opacity(ink)
            .child(
                div()
                    .w(px(wide))
                    .type_code()
                    .child(StyledText::new(shown).with_runs(runs)),
            );
        let id = ids::team_told(key, "urgent");
        Some(MotionReveal::new(id, opened, told.into_any_element()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_task_waits_until_the_name_has_left_its_place() {
        let home = text_left(1);
        assert_eq!(cleared(home, 1), 1.0);
        assert_eq!(cleared(home + 200.0, 1), 0.0);
        assert_eq!(cleared(8.0, 1), 1.0, "it went the other way");
        let on_the_way = cleared(home + 24.0, 1);
        assert!(on_the_way > 0.0 && on_the_way < 1.0);
    }
}
