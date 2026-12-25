use std::path::PathBuf;

use ade_core::{Standing, Subagent, time};
use ade_words as say;
use chrono::TimeDelta;
use gpui_kit::assets::IconName;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, ElementId, Hsla, Role as Aria, SharedString, Stateful,
    TestSupportExt, Window, div,
};

use super::super::SessionView;
use super::super::subagent::{inside, spent};
use super::disc::icon_of;
use super::told::{beside, word};
use crate::craft::shimmer;
use crate::emblem::emblem;
use crate::fill;
use crate::ids;
use crate::pulse::in_time;
use crate::tokens::{Type, crew, inner_ring, motion, radius, size, space};
use crate::widgets::{ROW_GROUP, inline_icon};

fn state(member: &Subagent, standing: Standing, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let ring = |ink: Hsla| {
        div()
            .size(crew::RING)
            .rounded_full()
            .border_1()
            .border_color(ink)
    };
    let sign = |icon, ink: Hsla| inline_icon(icon).text_color(ink).into_any_element();
    let mark = match standing {
        Standing::Starts | Standing::Works => ring(theme.ring).into_any_element(),
        Standing::Waits => ring(fill::idle(cx)).border_dashed().into_any_element(),
        Standing::AsksYou => div()
            .size(size::DOT)
            .rounded_full()
            .bg(theme.foreground)
            .into_any_element(),
        Standing::Done => sign(IconName::Check, fill::idle(cx)),
        Standing::Failed => sign(IconName::X, theme.danger),
        Standing::Stopped | Standing::Left => sign(IconName::Minus, fill::idle(cx)),
    };
    let told = word(standing);
    h_flex()
        .id(ids::subagent_mark(member.key()))
        .flex_none()
        .size(size::ICON)
        .justify_center()
        .role(Aria::Image)
        .aria_label(told)
        .child(mark)
        .tooltip(move |window, cx| Tooltip::new(told).build(window, cx))
        .test_support()
        .into_any_element()
}

fn task(text: String, standing: Standing, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let (quiet, bright) = (theme.muted_foreground, theme.foreground);
    let line = div().flex_1().min_w_0().truncate();
    let text = SharedString::from(text);
    let is_at_work = matches!(standing, Standing::Starts | Standing::Works);
    if is_at_work && !cx.reduce_motion() {
        return in_time(motion::LIGHT, move |at| {
            let lit = motion::lit(at);
            line.child(shimmer(text, quiet, bright, lit))
                .into_any_element()
        })
        .into_any_element();
    }
    let ink = match standing {
        Standing::Failed => theme.danger,
        Standing::AsksYou => bright,
        _ => quiet,
    };
    line.text_color(ink).child(text).into_any_element()
}

fn denied(member: &Subagent, cx: &App) -> Option<impl IntoElement + use<>> {
    let count = member.denied();
    (count > 0).then(|| {
        div()
            .id(ids::subagent_denied(member.key()))
            .flex_none()
            .type_note()
            .text_color(fill::idle(cx))
            .child(SharedString::from(say::crew::denied(count)))
            .test_support()
    })
}

fn hint(member: &Subagent, spent: Option<String>) -> String {
    let mut parts = vec![member.kind().to_owned()];
    parts.extend((member.steps() > 0).then(|| say::crew::steps(member.steps())));
    parts.extend(spent);
    let facts = parts.join(", ");
    match member.task() {
        Some(task) => format!("{task}\n{facts}"),
        None => facts,
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Shown {
    pub(crate) ix: usize,
    pub(crate) name: String,
    pub(crate) standing: Standing,
    pub(crate) counts: bool,
    pub(crate) worked: Option<TimeDelta>,
    pub(crate) root: PathBuf,
}

impl SessionView {
    pub(super) fn shown_member(&self, ix: usize, member: &Subagent, cx: &App) -> Shown {
        let cockpit = self.cockpit.read(cx);
        let session = self.shown.and_then(|id| cockpit.state().session(id));
        Shown {
            ix,
            name: cockpit
                .short_name_of(member.key())
                .unwrap_or_else(|| member.kind().to_owned()),
            standing: self.standing_of(member, cx),
            counts: cockpit.counts(member.key()),
            worked: cockpit.worked(member.key(), time::now()),
            root: session
                .map(|it| it.project_root.clone())
                .unwrap_or_default(),
        }
    }
}

pub(crate) fn face(
    id: ElementId,
    member: &Subagent,
    shown: &Shown,
    sign: Option<AnyElement>,
    cx: &App,
) -> Stateful<Div> {
    let theme = cx.theme();
    let hover = fill::hover(cx);
    let told = beside(member, shown.standing, &shown.root);
    let label = format!("{}, {}, {told}", shown.name, word(shown.standing));
    let hint = SharedString::from(hint(member, spent(member, shown.worked)));
    let ink = match shown.standing.is_open() {
        true => theme.foreground,
        false => fill::soft(cx),
    };
    h_flex()
        .id(id)
        .group(ROW_GROUP)
        .relative()
        .h(crew::ROW)
        .mx(-space::S2)
        .px(space::S2)
        .gap(space::S2)
        .rounded(radius::MD)
        .type_body()
        .cursor_pointer()
        .role(Aria::Button)
        .aria_label(label)
        .hover(move |row| row.bg(hover))
        .tooltip(move |window, cx| Tooltip::new(hint.clone()).build(window, cx))
        .children(sign)
        .child(
            div()
                .flex_none()
                .font_medium()
                .text_color(ink)
                .child(SharedString::from(shown.name.clone())),
        )
        .child(task(told, shown.standing, cx))
        .children(denied(member, cx))
        .child(state(member, shown.standing, cx))
}

pub(super) fn line(
    view: &SessionView,
    member: &Subagent,
    shown: &Shown,
    sign: Option<AnyElement>,
    window: &Window,
    cx: &Context<SessionView>,
) -> Div {
    let (key, ix) = (member.key(), shown.ix);
    let ring = inner_ring(cx.theme().ring);
    let row = face(ids::subagent(key), member, shown, sign, cx)
        .aria_expanded(view.is_expanded(key))
        .when(view.rings(key, window), |row| row.shadow(ring))
        .on_click(cx.listener(move |this, _, _, cx| this.toggle(key, ix, cx)))
        .children(view.sighted(key))
        .test_support();
    div().w_full().child(row)
}

pub(in super::super) fn alone(
    view: &SessionView,
    ix: usize,
    member: &Subagent,
    window: &Window,
    cx: &Context<SessionView>,
) -> AnyElement {
    let key = member.key();
    let sheet = view.sheet();
    let shown = view.shown_member(ix, member, cx);
    let kind = member.kind().to_owned();
    let ink = cx.theme().muted_foreground;
    let sign = emblem(ids::emblem(key), icon_of(member), kind, crew::ROW.px(), ink);
    let (beside, inline) = sheet.placed(sign.into_any_element());
    let reveal = view.reveal(key, window, cx);
    v_flex()
        .w_full()
        .child(sheet.row(beside, line(view, member, &shown, inline, window, cx)))
        .when(reveal.shown(), |frame| {
            let steps = inside(view, ix, member, window, cx);
            frame.child(sheet.row(None, reveal.wrap(steps)))
        })
        .into_any_element()
}
