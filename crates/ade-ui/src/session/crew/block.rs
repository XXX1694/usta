use std::sync::Arc;

use ade_core::{EventId, Subagent};
use gpui_kit::assets::IconName;
use gpui_kit::base::MotionReveal;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, FontWeight, Pixels, Role as Aria, SharedString, TestSupportExt,
    Window, div,
};

use super::super::SessionView;
use super::super::subagent::inside;
use super::super::walk::Spot;
use super::disc::{closed_width, disc, flown, icon_of, origin, placed, stand};
use super::order::{Launched, under_their_leads};
use super::row::{Shown, line};
use super::told::{self, Form, Head};
use crate::fill;
use crate::ids;
use crate::motion::{Edge, now};
use crate::team::measure::width_of;
use crate::tokens::{Type, crew, face, inner_ring, radius, size, space};
use crate::widgets::{ROW_GROUP, inline_icon};

fn fits(head: &Head, room: f32, window: &Window, cx: &App) -> bool {
    let wide = |text: &str, weight| width_of(text, face::BODY.px(), weight, window, cx);
    let quiet = wide(&format!("{},", head.quiet), FontWeight::NORMAL);
    let failed = head.failed.as_deref().unwrap_or_default();
    let failed = wide(failed, FontWeight::NORMAL);
    let gaps = f32::from(space::S2 * 3. + size::ICON_SM);
    wide(&head.bright, FontWeight::MEDIUM) + quiet + failed + gaps <= room
}

fn words(lead: EventId, head: Head, edge: Edge, cx: &App) -> impl IntoElement + Styled + use<> {
    let theme = cx.theme();
    let is_failed = head.failed.is_some();
    let (after_the_names, after_the_rest) = match (is_failed, head.quiet.is_empty()) {
        (true, true) => (",", ""),
        (true, false) => ("", ","),
        (false, _) => ("", ""),
    };
    let seen = head.in_words();
    h_flex()
        .id(ids::crew_told(lead))
        .aria_label(seen)
        .test_support()
        .min_w_0()
        .gap(space::S2)
        .type_body()
        .child(
            div()
                .flex_none()
                .font_medium()
                .child(SharedString::from(format!(
                    "{}{after_the_names}",
                    head.bright
                ))),
        )
        .when(!head.quiet.is_empty(), |line| {
            line.child(
                div()
                    .min_w_0()
                    .truncate()
                    .text_color(theme.muted_foreground)
                    .child(SharedString::from(format!(
                        "{}{after_the_rest}",
                        head.quiet
                    ))),
            )
        })
        .children(head.failed.map(|failed| {
            div()
                .flex_none()
                .text_color(theme.danger)
                .child(SharedString::from(failed))
        }))
        .child(
            inline_icon(if edge.opened > 0.5 {
                IconName::ChevronDown
            } else {
                IconName::ChevronRight
            })
            .text_color(fill::idle(cx)),
        )
}

impl SessionView {
    fn is_of_the_latest_team(&self, member: EventId, cx: &App) -> bool {
        let picture = self.cockpit.read(cx).picture_of_the_team();
        picture.is_some_and(|picture| picture.member(member).is_some())
    }

    fn came(&self, member: EventId, cx: &App) -> Edge {
        let since = self.fresh_since(member, cx).filter(|_| !cx.reduce_motion());
        match since {
            Some(since) if since > now(cx) => Edge::NOTHING,
            since => Edge::at(true, since, now(cx)),
        }
    }
}

pub(in super::super) fn block(
    view: &SessionView,
    ix: usize,
    members: &[Arc<Subagent>],
    window: &Window,
    cx: &Context<SessionView>,
) -> AnyElement {
    let Some(lead) = members.first().map(|member| member.key()) else {
        return div().into_any_element();
    };
    let edge = view.crew_edge(lead, window, cx);
    let is_open = view.is_crew_open(lead);
    let places = &view.crews.places;
    let shown: Vec<Shown> = members
        .iter()
        .map(|member| view.shown_member(ix, member, cx))
        .collect();
    let named = shown.iter().filter(|member| member.counts);
    let named = named.map(|member| (member.name.clone(), member.standing));
    let named: Vec<told::Named> = named.collect();
    let is_bright = told::is_told_brightly(&named);
    let mut stood = 0;
    let slots: Vec<Option<usize>> = shown
        .iter()
        .map(|member| {
            let is_named = member.counts && is_bright(member.standing);
            let slot = (is_named && stood < crew::MOST).then_some(stood);
            stood += usize::from(slot.is_some());
            slot
        })
        .collect();
    let beside = closed_width(stood) + space::S2;
    let is_the_last = view.is_of_the_latest_team(lead, cx);
    let way = is_the_last
        .then(|| view.way_to_the_team(is_open, cx))
        .flatten();
    let taken = match (&way, is_open) {
        (Some(_), true) => view.width_of_the_way(window, cx),
        (_, true) => Pixels::ZERO,
        (_, false) => beside,
    };
    let room = f32::from(view.sheet().measure(view.room.get()) - taken);
    let is_sure = shown.iter().all(|member| member.counts);
    let forms = Form::FROM_THE_WIDEST.iter();
    let forms = forms.filter(|form| is_sure || !form.names_the_workers());
    let mut heads = forms.map(|form| told::head(&named, *form));
    let head = heads
        .find(|head| fits(head, room, window, cx))
        .unwrap_or_else(|| told::head(&named, Form::Least));
    let spoken = match is_sure {
        true => told::spoken(&named),
        false => told::head(&named, Form::Counts).in_words(),
    };
    let hover = fill::hover(cx);
    let ring = inner_ring(cx.theme().ring);
    let spot = Spot::Crew(lead);
    let line_of_all = h_flex()
        .id(ids::crew(lead))
        .group(ROW_GROUP)
        .relative()
        .h(crew::HEAD)
        .mx(-space::S2)
        .pr(space::S2)
        .pl(space::S2 + beside * (1.0 - edge.opened))
        .rounded(radius::MD)
        .cursor_pointer()
        .role(Aria::Button)
        .aria_label(spoken)
        .aria_expanded(is_open)
        .hover(move |row| row.bg(hover))
        .when(view.rings(spot, window), |row| row.shadow(ring))
        .on_click(cx.listener(move |this, _, _, cx| this.toggle_crew(lead, ix, cx)))
        .child(words(lead, head, edge, cx).flex_1())
        .children(way)
        .children(view.sighted(spot))
        .test_support();
    let is_whole = edge == Edge::WHOLE;
    let rows = (edge != Edge::NOTHING).then(|| {
        let launched = members.iter().map(|member| {
            let key = member.key();
            (key, view.cockpit.read(cx).launched_by(key))
        });
        let launched: Vec<Launched> = launched.collect();
        let order = under_their_leads(&launched).into_iter();
        let rows = order.map(|at| {
            let (member, shown) = (&members[at], &shown[at]);
            let key = member.key();
            let slot = div()
                .relative()
                .flex_none()
                .size(crew::DISC)
                .child(stand(places, lead, key))
                .when(is_whole, |slot| slot.child(disc(icon_of(member), cx)));
            let depth = view.cockpit.read(cx).depth_of(key).saturating_sub(1);
            let sign = Some(slot.into_any_element());
            let reveal = view.reveal(key, window, cx);
            v_flex()
                .w_full()
                .pl(crew::DEEPER * depth as f32)
                .child(line(view, member, shown, sign, window, cx))
                .when(reveal.shown(), |row| {
                    let steps = inside(view, ix, member, window, cx);
                    row.child(div().pl(crew::DISC + space::S2).child(reveal.wrap(steps)))
                })
        });
        let rows = v_flex()
            .w_full()
            .children(rows)
            .when(!is_whole, |rows| rows.opacity(edge.words));
        match is_whole {
            true => rows.into_any_element(),
            false => {
                let rows = rows.into_any_element();
                MotionReveal::new(ids::crew_rows(lead), edge.opened, rows).into_any_element()
            }
        }
    });
    let flying = (!is_whole).then(|| {
        let mut is_coming = false;
        let signs: Vec<Div> = members
            .iter()
            .zip(slots)
            .map(|(member, slot)| {
                let came = view.came(member.key(), cx);
                is_coming |= came != Edge::WHOLE;
                let flown = flown(places, member.key(), slot, came, edge);
                placed(disc(icon_of(member), cx), &flown)
            })
            .collect();
        if is_coming {
            window.request_animation_frame();
        }
        signs
    });
    let body = v_flex()
        .relative()
        .w_full()
        .child(origin(places, lead))
        .child(line_of_all)
        .children(rows)
        .children(flying.into_iter().flatten());
    view.sheet().row(None, body).into_any_element()
}
