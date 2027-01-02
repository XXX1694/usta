use ade_core::{Effort, ModelChoice, PermissionMode, SessionId, TaskSession};
use ade_words as say;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::popover::Popover;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Anchor, AnyElement, App, Div, Entity, SharedString, TestSupportExt, Window, div};

use super::SessionView;
use super::chosen::{Choice, Leaves, said, whole};
use super::controls::Controls;
use super::effort;
use crate::cockpit::Cockpit;
use crate::folio::measure;
use crate::ids;
use crate::page::hint;
use crate::segmented::{Segment, segmented};
use crate::tokens::{Type, share, size, space, width};
use crate::widgets::Idle as _;
use crate::words::Words as _;

const NONE: usize = usize::MAX;

pub(super) struct Modes {
    pub offered: Vec<PermissionMode>,
    pub locked: bool,
}

fn model_of(session: &TaskSession) -> Option<ModelChoice> {
    session.model.as_deref().and_then(ModelChoice::named)
}

fn words_of(session: &TaskSession) -> Vec<Choice> {
    let model = model_of(session).map_or(say::session::model(), ModelChoice::label);
    let effort = session.effort.map(Effort::label);
    let mode = session.permission_mode.label();
    let words = [
        (Some(model), Leaves::Next),
        (effort, Leaves::First),
        (Some(mode), Leaves::Last),
    ];
    let words = words.into_iter().filter_map(|(word, leaves)| {
        let word = word?.to_owned();
        Some(Choice { word, leaves })
    });
    words.collect()
}

pub(super) fn chip(
    state: &SessionView,
    controls: &Controls,
    modes: Modes,
    window: &Window,
    cx: &App,
) -> AnyElement {
    let words = words_of(controls.session);
    let whole = whole(&words);
    let said = said(&words, state.room_of_the_choices.get(), window);
    let shown = said.clone();
    let session = controls.session.id;
    let view = controls.view.clone();
    let can_choose = controls.enabled || !modes.locked;
    let trigger = Button::new(ids::COMPOSER_CHOICES)
        .map(|button| controls.set(button, cx))
        .idle(cx, !can_choose)
        .tooltip(match can_choose {
            true if said == whole => say::session::model_effort_permissions().into(),
            true => SharedString::from(whole.clone()),
            false => controls.blocked.into(),
        })
        .label(said)
        .accessibility_label(whole)
        .opens(cx)
        .flex_shrink_1()
        .min_w_0();
    let opened = view.clone();
    let cockpit = state.cockpit.clone();
    let waits = (!controls.enabled).then_some(controls.blocked);
    Popover::new(ids::CHOICES_POPOVER)
        .anchor(Anchor::BottomLeft)
        .offset(space::S2)
        .open(state.effort.open && can_choose)
        .track_focus(&state.effort.focus)
        .on_open_change(move |open, window, cx| {
            opened.update(cx, |view, cx| view.effort_opened(*open, window, cx));
        })
        .trigger(trigger)
        .content(move |_, window, cx| {
            window_of(&view, &cockpit, session, (&modes, waits), window, cx)
        })
        .test_text(shown)
        .into_any_element()
}

fn row(name: &'static str, choice: impl IntoElement, cx: &App) -> Div {
    h_flex()
        .w_full()
        .min_h(size::ROW_LG)
        .gap(measure::LABEL_GAP)
        .child(
            div()
                .flex_none()
                .w(measure::LABEL)
                .type_meta()
                .text_color(cx.theme().muted_foreground)
                .child(name),
        )
        .child(div().flex_1().min_w_0().child(choice))
}

fn models(view: &Entity<SessionView>, chosen: Option<ModelChoice>, cx: &App) -> AnyElement {
    let at = chosen.and_then(|chosen| ModelChoice::ALL.iter().position(|model| *model == chosen));
    let view = view.clone();
    segmented(
        ids::CHOICES_MODEL,
        ModelChoice::ALL.map(|model| Segment::new(model.label())),
        at.unwrap_or(NONE),
        move |at, _, cx| {
            if let Some(model) = ModelChoice::ALL.get(*at).copied() {
                view.update(cx, |view, cx| view.pick_model(model, cx));
            }
        },
        cx,
    )
    .into_any_element()
}

fn permissions(
    cockpit: &Entity<Cockpit>,
    session: SessionId,
    (offered, chosen): (&[PermissionMode], PermissionMode),
    cx: &App,
) -> AnyElement {
    let at = offered.iter().position(|mode| *mode == chosen);
    let segments: Vec<Segment> = offered
        .iter()
        .map(|mode| Segment::new(mode.label()))
        .collect();
    let (cockpit, offered) = (cockpit.clone(), offered.to_vec());
    segmented(
        ids::CHOICES_MODE,
        segments,
        at.unwrap_or(NONE),
        move |at, _, cx| {
            if let Some(mode) = offered.get(*at).copied() {
                cockpit.update(cx, |cockpit, cx| cockpit.switch_mode(session, mode, cx));
            }
        },
        cx,
    )
    .into_any_element()
}

fn resting(row: Div, rests: bool) -> Div {
    row.when(rests, |row| {
        row.relative()
            .opacity(share::RESTS)
            .child(div().absolute().inset_0().occlude())
    })
}

fn window_of(
    view: &Entity<SessionView>,
    cockpit: &Entity<Cockpit>,
    session: SessionId,
    (modes, waits): (&Modes, Option<&'static str>),
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let known = cockpit.read(cx).state().session(session).cloned();
    let Some(known) = known else {
        return div().into_any_element();
    };
    let is_unsent = view.read(cx).has_an_effort_to_apply(session, cx);
    let effort = effort::track(view, session, window, cx);
    let told = match (waits, is_unsent) {
        (Some(waits), _) => Some(waits),
        (None, true) => Some(say::session::enter_applies()),
        (None, false) => None,
    };
    let model = models(view, model_of(&known), cx);
    let chosen = (&modes.offered[..], known.permission_mode);
    let permissions = permissions(cockpit, session, chosen, cx);
    v_flex()
        .id(ids::CHOICES)
        .w(width::CHOICES)
        .child(resting(
            row(say::session::model(), model, cx),
            waits.is_some(),
        ))
        .child(resting(
            row(say::session::effort(), effort, cx),
            waits.is_some(),
        ))
        .child(resting(
            row(say::session::permissions(), permissions, cx),
            modes.locked,
        ))
        .children(told.map(|told| {
            div()
                .w_full()
                .pt(space::S1)
                .pl(measure::LABEL + measure::LABEL_GAP)
                .child(hint(SharedString::from(told), cx))
        }))
        .test_support()
        .into_any_element()
}
