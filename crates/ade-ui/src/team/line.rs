use ade_core::Standing;
use ade_core::team::Member;
use gpui_kit::base::MotionReveal;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, FontWeight, Hsla, SharedString, StyledText, TestSupportExt,
    TextRun, Window, div, px,
};

use super::TeamView;
use super::around::Around;
use super::fold::{Came, Fold};
use super::measure::{fits, width_of};
use super::plan::{Place, text_left};
use super::ring::{Mood, state};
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
const BREAK: &str = "\n";

fn wish(urgent: &Urgent, between: &str, window: &Window, cx: &App) -> (SharedString, Vec<TextRun>) {
    let in_one_line = |text: &str| text.replace('\n', " ");
    let command = urgent.command.as_deref().map(in_one_line);
    let command = command.unwrap_or_default();
    let between = if command.is_empty() { "" } else { between };
    let whole = format!("{}{between}{command}", in_one_line(&urgent.told));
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
    if member.is_main() || !is_at_work(member) || cx.reduce_motion() {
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

fn runs(member: &Member, cx: &App) -> bool {
    is_at_work(member) && !cx.reduce_motion()
}

fn waiting_in(room: f32, member: &Member, told: String, window: &Window, cx: &App) -> String {
    let is_named = member.standing() == Standing::Waits;
    let measured = (face::BODY.px(), window, cx);
    match is_named && !fits(&told, room, measured) {
        true => words::waits_in_short(member),
        false => told,
    }
}

fn task(
    member: &Member,
    (is_lit, room): (bool, f32),
    around: &Around<'_>,
    window: &Window,
    cx: &App,
) -> Option<Div> {
    let folded = around.eye.folded(member);
    let is_done = member.standing() == Standing::Done;
    let words = folded.words();
    if is_done && (words <= 0.0 || member.is_main()) {
        return None;
    }
    let told = match (member.is_main(), member.task()) {
        (true, _) | (_, "") => {
            waiting_in(room, member, words::now(member, around.cast), window, cx)
        }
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
        .opacity(ink);
    Some(match runs(member, cx) {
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

fn amber(member: &Member, around: &Around<'_>, cx: &App) -> Option<AnyElement> {
    let side = f32::from(size::DOT);
    let at_the_edge = around.lanes.right - (f32::from(team::SLOT) + side) / 2.0;
    asks_openly(member, around).then(|| {
        dot(fill::waiting(cx))
            .id(ids::team_asks(member.key()))
            .absolute()
            .top(px((team::ROW.points() - side) / 2.0))
            .left(px(at_the_edge))
            .test_support()
            .into_any_element()
    })
}

fn name_width(name: &str, depth: usize, around: &Around<'_>, window: &Window, cx: &App) -> f32 {
    let wide = width_of(name, face::BODY.px(), FontWeight::MEDIUM, window, cx);
    let room = around.plan.width - text_left(depth) - f32::from(space::S2);
    wide.min(room * team::NAME_SHARE)
}

impl TeamView {
    pub(super) fn head_of_a_row(
        &self,
        (member, depth): (&Member, usize),
        came: Came,
        around: &Around<'_>,
        window: &Window,
        cx: &Context<Self>,
    ) -> Div {
        let quiet = match member.is_open() {
            true => 0.0,
            false => around.eye.folded(member).share(),
        };
        let theme = cx.theme();
        let name_ink = mix(theme.foreground, theme.muted_foreground, quiet);
        let icon = div()
            .absolute()
            .top_0()
            .left(space::S2 + px(depth as f32 * team::LANE.points()))
            .child(mark(member, px(team::ROW.points()), cx));
        let name = around.cast.name(member.key());
        let wide = name_width(&name, depth, around, window, cx);
        let name = div()
            .absolute()
            .top(px((team::ROW.points() - team::LINE.points()) / 2.0))
            .left(px(text_left(depth)))
            .w(px(wide + 1.0))
            .truncate()
            .type_body()
            .font_medium()
            .text_color(name_ink)
            .child(SharedString::from(name));
        let is_lit = self.plate.is_over(Place::Member(member.key()));
        let mood = Mood {
            is_asked_beside: around.is_asked_beside(member),
            turns: true,
        };
        let state = match asks_openly(member, around) {
            true => div().flex_none().size(team::SLOT).into_any_element(),
            false => state(member, mood, cx),
        };
        let room = around.plan.width
            - text_left(depth)
            - wide
            - f32::from(space::S3 + space::S2 * 2. + team::SLOT.px());
        let tail = h_flex()
            .absolute()
            .top_0()
            .bottom_0()
            .left(px(text_left(depth) + wide + f32::from(space::S3)))
            .right(space::S2)
            .justify_end()
            .gap(space::S2)
            .type_body()
            .children(task(member, (is_lit, room), around, window, cx))
            .children(clock(member, is_lit, around, cx))
            .child(state);
        div()
            .relative()
            .flex_none()
            .w_full()
            .h(px(team::ROW.points()))
            .opacity(came.words)
            .child(icon)
            .child(name)
            .child(tail)
            .children(amber(member, around, cx))
    }

    pub(super) fn told_under(
        &self,
        (member, depth): (&Member, usize),
        around: &Around<'_>,
        window: &Window,
        cx: &Context<Self>,
    ) -> Option<MotionReveal> {
        let key = member.key();
        let (urgent, opening) = self.told.of(key)?;
        let edge = opening.edge(window, cx);
        let (whole, runs) = wish(urgent, AIR, window, cx);
        let system = window.text_system();
        let line = system.shape_line(whole.clone(), face::META.px(), &runs, None);
        let room = around.lanes.right - text_left(depth);
        let wide = (f32::from(line.width()) + 1.0).min(room);
        let (whole, runs) = match f32::from(line.width()) > room {
            true => wish(urgent, BREAK, window, cx),
            false => (whole, runs),
        };
        let (shown, runs) = whole::within((whole, runs), urgent.most_lines(), px(wide), window);
        let told = div()
            .w_full()
            .pl(px(text_left(depth)))
            .pb(px(team::UNDER.points()))
            .opacity(edge.words)
            .child(
                div()
                    .w(px(wide))
                    .type_code()
                    .child(StyledText::new(shown).with_runs(runs)),
            );
        let id = ids::team_told(key, "urgent");
        Some(MotionReveal::new(id, edge.opened, told.into_any_element()))
    }
}
