use ade_core::{Ability, EventId, TraceEvent, enclosed};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::base::TextSelection;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::menu::{PopupMenu, PopupMenuItem};
use gpui_kit::component::{ActiveTheme, Sizable, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, ClipboardItem, Context, Div, Entity, SharedString, TestSupportExt, Window, div,
};

use super::SessionView;
use super::apart::apart;
use super::back;
use super::items::body_of;
use super::rule;
use crate::closed::Part;
use crate::fill;
use crate::ids;
use crate::saved;
use crate::tokens::{Type, inner_ring, sheet, size, space};
use crate::widgets::{ROW_GROUP, inline_icon};
use crate::words::Words as _;

impl SessionView {
    pub(super) fn is_led_to(&self, message: EventId, window: &Window) -> bool {
        let signs = [&self.pencil, &self.way_back, &self.rules.sign];
        let is_on_a_sign = signs.iter().any(|sign| sign.is_focused(window));
        self.rings(message, window) || (is_on_a_sign && self.walk.is_here(message.into()))
    }
}

fn pencil(
    view: &SessionView,
    message: EventId,
    window: &Window,
    cx: &Context<SessionView>,
) -> Button {
    let button = Button::new(ids::prompt_change(message))
        .xsmall()
        .icon(inline_icon(IconName::Pencil))
        .word(cx.theme().muted_foreground, cx)
        .accessibility_label(say::editing::change())
        .tooltip(say::editing::change())
        .when(view.rings(message, window), |pencil| {
            pencil.shadow(inner_ring(cx.theme().ring))
        })
        .on_click(cx.listener(move |view, _, window, cx| {
            view.changes_a_message(message, window, cx);
        }));
    match view.is_led_to(message, window) {
        true => button.track_focus(&view.pencil),
        false => button.tab_stop(false),
    }
}

fn over_the_text(hour: AnyElement, is_led: bool) -> Div {
    div()
        .absolute()
        .bottom_full()
        .left_full()
        .w(sheet::MARGIN + sheet::LANE_GAP)
        .pl(sheet::LANE_GAP)
        .when(!is_led, |hour| hour.invisible())
        .group_hover(ROW_GROUP, |hour| hour.visible())
        .child(hour)
}

fn steps_aside(hour: AnyElement, is_led: bool) -> Div {
    div()
        .when(is_led, |hour| hour.invisible())
        .group_hover(ROW_GROUP, |hour| hour.invisible())
        .child(hour)
}

fn fits_beside_the_hour(view: &SessionView, signs: usize) -> bool {
    let margin = view.sheet().text_left(view.room.get()) - sheet::GAP;
    margin - sheet::LANE >= sheet::SIGN * signs as f32
}

pub(super) fn beside_the_hour(
    view: &SessionView,
    event: &TraceEvent,
    hour: AnyElement,
    window: &Window,
    cx: &Context<SessionView>,
) -> AnyElement {
    let hour = back::explained(view, event, hour, cx);
    let is_annotated = view.sheet().annotated();
    let is_led = view.is_led_to(event.id, window);
    if view.is_behind() {
        return match is_annotated {
            true => hour,
            false => div()
                .relative()
                .child(over_the_text(hour, is_led))
                .into_any_element(),
        };
    }
    let way_back = back::sign(view, event, is_led, cx);
    let rule = rule::sign(view, event, is_led, cx);
    let rule = rule.filter(|_| is_annotated || way_back.is_none());
    let signs = [Some(pencil(view, event.id, window, cx)), way_back, rule];
    let signs: Vec<Button> = signs.into_iter().flatten().collect();
    let is_beside = is_annotated && fits_beside_the_hour(view, signs.len());
    let hour = match (is_annotated, is_beside) {
        (true, true) => div().child(hour),
        (true, false) => steps_aside(hour, is_led),
        (false, _) => over_the_text(hour, is_led),
    };
    let acts = h_flex()
        .absolute()
        .top_0()
        .h(size::CHAPTER_LINE)
        .map(|acts| match is_beside {
            true => acts.right_full().pr(space::S1),
            false => acts.right(-space::S0_5),
        })
        .when(!is_led, |acts| acts.invisible())
        .group_hover(ROW_GROUP, |acts| acts.visible())
        .children(signs);
    div().relative().child(hour).child(acts).into_any_element()
}

pub(super) fn strip(
    view: &SessionView,
    cx: &Context<SessionView>,
) -> Option<impl IntoElement + use<>> {
    let changing = view.changing()?;
    let is_the_last = view.is_the_last_message(changing.message, cx);
    let said_at = changing.said_at.with_timezone(&chrono::Local);
    let time = said_at.format("%H:%M").to_string();
    let told = SharedString::from(say::editing::changing_the_one_from(&time));
    let leaves = Button::new(ids::COMPOSER_LEAVE_AS_IT_WAS)
        .xsmall()
        .ghost()
        .icon(inline_icon(IconName::X))
        .tooltip(say::editing::leave_as_it_was())
        .accessibility_label(say::editing::leave_as_it_was())
        .on_click(cx.listener(|view, _, window, cx| {
            view.leaves_it_as_it_was(window, cx);
        }));
    let line = h_flex()
        .w_full()
        .h(size::ROW_SM)
        .gap(space::S2)
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .child(inline_icon(IconName::Pencil))
        .child(div().flex_1().min_w_0().truncate().child(told.clone()))
        .child(leaves);
    let is_a_guest = view
        .shown
        .is_some_and(|session| view.cockpit.read(cx).is_a_guest(session));
    let stays = match is_a_guest {
        true => say::guests::it_remembers_the_earlier(),
        false => say::editing::earlier_one_stays(),
    };
    let earlier = (!is_the_last).then(|| {
        div()
            .id(ids::COMPOSER_CHANGING_EARLIER)
            .pb(space::S1)
            .type_note()
            .text_color(fill::idle(cx))
            .child(stays)
            .test_support()
    });
    let strip = v_flex()
        .id(ids::COMPOSER_CHANGING)
        .w_full()
        .aria_label(told)
        .child(line)
        .children(earlier)
        .test_support();
    Some(strip)
}

pub(super) fn menu(
    view: Entity<SessionView>,
    event: &TraceEvent,
) -> impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static {
    let (message, whole) = (event.id, body_of(event).to_owned());
    move |menu, window, cx| {
        let copies = |label: &'static str, text: String| {
            PopupMenuItem::new(label).on_click(move |_, _, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
            })
        };
        let selected = TextSelection::selected_text(window, cx);
        let selected = Some(selected.trim().to_owned()).filter(|text| !text.is_empty());
        let piece = selected.clone().unwrap_or_default();
        let said = piece.clone();
        let menu = match selected {
            Some(selected) => menu.item(copies(say::editing::copy_selected(), selected)),
            None => menu,
        };
        let keeper = view.clone();
        let keeps =
            PopupMenuItem::new(say::knowledge::save_a_decision()).on_click(move |_, window, cx| {
                keeper.update(cx, |view, cx| {
                    view.keep_a_piece(message, &piece, window, cx)
                });
            });
        let its = view.clone();
        let changes = PopupMenuItem::new(say::editing::change()).on_click(move |_, window, cx| {
            its.update(cx, |view, cx| view.changes_a_message(message, window, cx));
        });
        let maker = view.clone();
        let piece = said.clone();
        let is_kept = Part::Rules.is_open() && view.read(cx).shown_can(Ability::KeepsRules, cx);
        let ruled = is_kept.then(|| {
            PopupMenuItem::new(say::rule::make_it_a_rule()).on_click(move |_, window, cx| {
                maker.update(cx, |view, cx| {
                    view.makes_a_rule(message, &piece, window, cx)
                });
            })
        });
        let goes_back = view.read(cx).names_the_return(message, cx).map(|label| {
            let view = view.clone();
            PopupMenuItem::new(label).on_click(move |_, window, cx| {
                view.update(cx, |view, cx| view.opens_the_return(message, window, cx));
            })
        });
        let cockpit = view.read(cx).cockpit.clone();
        let menu = menu
            .item(copies(say::editing::copy_message(), whole.clone()))
            .separator()
            .item(changes);
        let words = enclosed::opened(&whole).words.to_owned();
        let menu = saved::menu_of(menu, words, None, &cockpit, window, cx).item(keeps);
        let menu = match ruled {
            Some(ruled) => menu.item(ruled),
            None => menu,
        };
        let menu = match goes_back {
            Some(goes_back) => menu.item(goes_back),
            None => menu,
        };
        apart(&view, message, cx)
            .into_iter()
            .fold(menu, PopupMenu::item)
    }
}
