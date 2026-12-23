mod face;

pub(crate) use face::{Glance, header, nested, report, state_of, who};

use ade_core::{RowKind, Subagent, TimelineItem, time};
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Role as Aria, SharedString, TestSupportExt, Window, div,
};

use super::arrivals::in_its_turn;
use super::items::{Shape, step};
use super::sheet::Sheet;
use super::{SessionView, composer};
use crate::agent_look::{Sign, sign_of};
use crate::fill;
use crate::format::counted;
use crate::ids;
use crate::role::Role;
use crate::tokens::{Type, entry, inner_ring, size, space};
use face::STARTING;

const NO_STEPS: &str = "No steps seen";

impl SessionView {
    fn sign_of_a_twin(&self, subagent: &Subagent, cx: &App) -> Option<Sign> {
        let own = subagent.agent_id().filter(|_| subagent.is_open())?;
        let timeline = self.cockpit.read(cx).state().timeline(self.shown?)?;
        let role = role_of(subagent);
        let touches = drives_a_device(subagent);
        let twin = timeline.items().iter().any(|item| match item {
            TimelineItem::Subagent(other) => {
                other.is_open()
                    && other.key() != subagent.key()
                    && (role_of(other) == role || (touches && drives_a_device(other)))
            }
            _ => false,
        });
        twin.then(|| sign_of(Some(own)))
    }
}

fn role_of(subagent: &Subagent) -> Role {
    Role::of_agent(subagent.kind(), subagent.task().unwrap_or_default())
}

fn drives_a_device(subagent: &Subagent) -> bool {
    subagent
        .items()
        .iter()
        .any(|item| matches!(item, TimelineItem::Row(row) if row.kind() == RowKind::Device))
}

pub(super) fn block(
    view: &SessionView,
    ix: usize,
    subagent: &Subagent,
    window: &Window,
    cx: &Context<SessionView>,
) -> AnyElement {
    let key = subagent.key();
    let sheet = view.sheet();
    let reveal = view.reveal(key, window, cx);
    let glance = Glance {
        subagent,
        state: state_of(subagent, view.shown_status(cx)),
        open: view.is_expanded(key),
        unfolded: reveal.progress(),
        turned: view.rested(window, cx),
        named_beside: sheet.has_a_lane(),
        keeps_its_height: in_its_turn(view.shown_status(cx)),
        room: composer::room(view.composer_width.get()),
        now: time::now(),
        sign: view.sign_of_a_twin(subagent, cx),
    };
    let hover = fill::hover(cx);
    let ring = inner_ring(cx.theme().ring);
    let who = glance.named_beside.then(|| {
        let line = size::HEADLINE + entry::OVER * 2.;
        who(subagent, glance.sign, line, cx).into_any_element()
    });
    let row = header(ids::subagent(key), &glance, cx)
        .role(Aria::Button)
        .aria_label(subagent.task().unwrap_or(subagent.kind()).to_owned())
        .aria_expanded(glance.open)
        .hover(move |style| style.bg(hover))
        .when(view.rings(key, window), |head| head.shadow(ring))
        .on_click(cx.listener(move |this, _, _, cx| this.toggle(key, ix, cx)))
        .children(view.sighted(key))
        .test_support();
    v_flex()
        .w_full()
        .child(sheet.row(who, row))
        .when(reveal.shown(), |frame| {
            frame.child(sheet.row(None, reveal.wrap(inside(view, ix, subagent, window, cx))))
        })
        .into_any_element()
}

fn inside(
    view: &SessionView,
    ix: usize,
    subagent: &Subagent,
    window: &Window,
    cx: &Context<SessionView>,
) -> Div {
    let key = subagent.key();
    let trimmed = usize::try_from(subagent.trimmed()).unwrap_or(usize::MAX);
    let mut before = None;
    let steps: Vec<AnyElement> = subagent
        .items()
        .iter()
        .map(|item| {
            let shape = Shape::of(item);
            let gap = before.map(|_| shape.gap_after(before));
            before = Some(shape);
            div()
                .w_full()
                .type_body()
                .when_some(gap, |row, gap| row.pt(gap))
                .child(step(view, ix, item, Sheet::Inner, window, cx))
                .into_any_element()
        })
        .collect();
    let written = report(subagent, view.readings.get(&key), view.page_room, cx);
    let empty = steps.is_empty() && written.is_none();
    let nothing = if subagent.is_open() {
        STARTING
    } else {
        NO_STEPS
    };
    nested().child(
        v_flex()
            .id(ids::subagent_steps(key))
            .flex_1()
            .min_w_0()
            .gap(space::S2)
            .when(trimmed > 0, |list| {
                list.child(hint(
                    format!("{} not kept", counted(trimmed, "earlier row")),
                    cx,
                ))
            })
            .when(!steps.is_empty(), |list| {
                list.child(v_flex().w_full().children(steps))
            })
            .children(written)
            .when(empty, |list| list.child(hint(nothing.to_owned(), cx)))
            .test_support(),
    )
}

fn hint(text: String, cx: &App) -> Div {
    div()
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .child(SharedString::from(text))
}
