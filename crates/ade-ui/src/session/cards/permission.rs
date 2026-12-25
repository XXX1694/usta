use std::sync::Arc;

use ade_core::deeds::SHELL_TOOL;
use ade_core::strangers::Strangers;
use ade_core::{
    AgentKind, Asked, EventId, PermissionDecision, PermissionMode, TimelineItem, TraceEvent,
    TracePayload, UserReply, Wish,
};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, ClickEvent, Context, ListOffset, Pixels, Role as Aria, TestSupportExt, Window,
    div,
};

use super::super::SessionView;
use super::super::entry;
use super::super::sheet::Sheet;
use super::asker::Asker;
use super::beside;
use super::face::{Asks, Face, actions, face, is_about_edits, is_plan, says};
use super::trust::stops_asking;
use crate::emblem::emblem;
use crate::ids;
use crate::motion::Reveal;
use crate::role::Role;
use crate::status::name_of;
use crate::tips::{self, Tip};
use crate::tokens::{press, sheet as paper, size, space};
use crate::widgets::{Idle as _, mono};
use crate::words::Words as _;

pub(crate) fn decided(
    decision: PermissionDecision,
    tool: &str,
    asked: Option<&Asked>,
) -> &'static str {
    let plan = is_plan(tool);
    match decision {
        PermissionDecision::AllowOnce if plan => say::cards::approved(),
        PermissionDecision::AllowAcceptingEdits if plan => say::cards::approved_with_edits(),
        PermissionDecision::Deny if plan => say::cards::kept_planning(),
        PermissionDecision::AllowOnce => say::cards::allowed(),
        PermissionDecision::AllowAlways if asked.is_some_and(is_about_edits) => {
            say::cards::edits_allowed()
        }
        PermissionDecision::AllowAlways => say::cards::always_allowed(),
        PermissionDecision::AllowAcceptingEdits => say::cards::allowed_with_edits(),
        PermissionDecision::AllowInAuto => say::cards::allowed_then_auto(),
        PermissionDecision::Deny => say::cards::denied(),
        PermissionDecision::Cancelled => say::cards::cancelled(),
        PermissionDecision::NotAsked => say::cards::not_asked(),
    }
}

pub(crate) fn icon_of(decision: PermissionDecision) -> IconName {
    match decision {
        PermissionDecision::Deny => IconName::Ban,
        PermissionDecision::Cancelled => IconName::X,
        PermissionDecision::NotAsked => IconName::TriangleAlert,
        _ => IconName::Check,
    }
}

fn answered(
    event: &TraceEvent,
    (tool, asked): (&str, Option<&Asked>),
    detail: &str,
    decision: PermissionDecision,
    sheet: Sheet,
    cx: &Context<SessionView>,
) -> AnyElement {
    let word = decided(decision, tool, asked);
    let icon = icon_of(decision);
    let detail = ade_core::asked::revealed(detail).into_owned();
    let is_of_a_subagent = event.subagent().is_some();
    let plan = is_plan(tool);
    let said = if plan {
        div().child(detail)
    } else {
        mono(detail, cx).line_height(paper::ENTRY)
    };
    let body = h_flex()
        .gap(space::S2)
        .child(said.min_w_0().truncate().when(!is_of_a_subagent, |said| {
            said.text_color(cx.theme().foreground)
        }))
        .child(
            div()
                .id(ids::decided(event.id))
                .flex_none()
                .role(Aria::Label)
                .aria_label(word)
                .child(word)
                .test_support(),
        );
    entry::answered(
        ids::permission_card(event.id),
        event.id,
        icon,
        word,
        body,
        sheet,
        cx,
    )
}

fn into_auto(id: EventId, is_shut: bool, cx: &App) -> Button {
    Button::new(ids::permission_action(id, "auto"))
        .px(press::TIGHT)
        .label(say::cards::switch_to_auto())
        .tooltip(say::cards::claude_decides_from_here())
        .word(cx.theme().muted_foreground, cx)
        .idle(cx, is_shut)
}

pub(super) fn asker_of(view: &SessionView, event: &TraceEvent, cx: &App) -> Asker {
    let cockpit = view.cockpit.read(cx);
    let state = cockpit.state();
    let session_id = event.session_id;
    let main = match state.session(session_id) {
        Some(session) => name_of(session),
        None => say::cards::the_agent(),
    };
    let launch = event
        .parent_id
        .and_then(|launch| state.timeline(session_id)?.event(launch));
    let short = event.parent_id.and_then(|key| cockpit.short_name_of(key));
    Asker::of(event, main, launch.map(Arc::as_ref), short)
}

pub(super) fn wish_of(event: &TraceEvent) -> Wish {
    match &event.payload {
        TracePayload::Permission {
            tool,
            detail,
            asked,
            ..
        } => Wish::asked(tool, detail, asked.as_ref()),
        _ => Wish::default(),
    }
}

pub(super) fn sign_of(asker: &Asker, id: EventId, cx: &App) -> Option<AnyElement> {
    let kind = asker.kind.as_ref()?;
    let ink = cx.theme().muted_foreground;
    let task = asker.task.as_deref().unwrap_or_default();
    let icon = Role::of_agent(kind, task).icon();
    let sign = emblem(
        ids::emblem(id),
        icon,
        kind.clone(),
        size::HEADLINE.px(),
        ink,
    );
    Some(sign.test_support().into_any_element())
}

pub(in super::super) fn allowed_command(event: &TraceEvent) -> Option<&str> {
    match &event.payload {
        TracePayload::Permission {
            tool,
            detail,
            decision:
                Some(
                    PermissionDecision::AllowOnce
                    | PermissionDecision::AllowAlways
                    | PermissionDecision::AllowInAuto,
                ),
            ..
        } if tool == SHELL_TOOL && event.subagent().is_some() => Some(detail),
        _ => None,
    }
}

pub(in super::super) fn permission(
    view: &SessionView,
    event: &Arc<TraceEvent>,
    sheet: Sheet,
    window: &Window,
    cx: &Context<SessionView>,
) -> AnyElement {
    let TracePayload::Permission {
        request_id,
        tool,
        detail,
        asked,
        decision,
    } = &event.payload
    else {
        return div().into_any_element();
    };
    if let Some(decision) = decision {
        return answered(event, (tool, asked.as_ref()), detail, *decision, sheet, cx);
    }
    let id = event.id;
    let Some(held) = view.cards.get(id) else {
        return div().into_any_element();
    };
    let session_id = event.session_id;
    let sent = view.has_replied(id);
    let asker = asker_of(view, event, cx);
    let is_a_guest = view.cockpit.read(cx).is_a_guest(session_id);
    let in_terminal = !is_a_guest && view.cockpit.read(cx).has_agent(session_id, cx);
    let moved = event.waits_in_terminal();
    let terminal = in_terminal.then(|| {
        Button::new(ids::permission_action(id, "terminal"))
            .word(cx.theme().foreground, cx)
            .label(if moved {
                say::cards::answer_in_terminal()
            } else {
                say::cards::show_in_terminal()
            })
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                this.cockpit
                    .update(cx, |cockpit, cx| cockpit.open_agent_terminal(window, cx));
            }))
    });
    let asks = Asks {
        id,
        tool,
        asked: asked.as_ref(),
        is_final: held.is_final,
        is_a_guest,
        leads: view.card_leads(id, cx),
        sent,
        says: held.says,
        writes: held.words(cx).is_some(),
    };
    let offers_auto =
        !held.is_final && !is_plan(tool) && view.cockpit.read(cx).offers_auto(session_id);
    let auto = offers_auto.then(|| {
        let is_shut = sent || held.says;
        (PermissionDecision::AllowInAuto, into_auto(id, is_shut, cx))
    });
    let given = |(decision, button): (PermissionDecision, Button)| {
        let request_id = request_id.clone();
        button.on_click(cx.listener(move |this, click: &ClickEvent, window, cx| {
            let reason = (decision == PermissionDecision::Deny)
                .then(|| this.cards.get(id).and_then(|held| held.words(cx)))
                .flatten();
            let reply = UserReply::Permission {
                session_id,
                request_id: request_id.clone(),
                decision,
                reason,
            };
            this.reply_if_meant(id, Some(click), reply, window, cx);
        }))
    };
    let answers = actions(&asks, held, cx).into_iter().map(given);
    let says = says(id, held.says, sent, cx).on_click(
        cx.listener(move |this, _: &ClickEvent, window, cx| this.say_instead(id, window, cx)),
    );
    let wish = wish_of(event);
    let session = view.cockpit.read(cx).state().session(session_id);
    let in_auto = session.is_some_and(|session| {
        session.agent == AgentKind::Claude && session.permission_mode == PermissionMode::Auto
    });
    let is_watched = session
        .and_then(|session| session.strangers.as_ref())
        .is_some_and(Strangers::are_watched);
    let trusts = (is_watched && wish.strangers().is_some())
        .then(|| stops_asking(id, session_id, view.cockpit.clone(), sent, cx));
    let (footer, terminal) = if moved {
        (terminal.into_iter().collect(), None)
    } else {
        let all = answers.chain([says]).chain(auto.map(given)).chain(trusts);
        (all.collect(), terminal)
    };
    let sign = sign_of(&asker, id, cx);
    let (beside_it, inline) = match sheet.has_a_lane() {
        true => (sign, None),
        false => (None, sign),
    };
    let card = held.card.clone();
    let shown = Face {
        id,
        agent: &asker.name,
        kind: asker.kind.as_deref(),
        sign: inline,
        task: asker.task.as_deref(),
        tool,
        asked: asked.as_ref(),
        detail,
        wish: &wish,
        in_auto,
        is_a_guest,
        held,
        sent,
        ready: view.ready_share(id, cx),
        words: Reveal::new(
            &ids::permission_reason(id),
            held.says,
            held.said_since,
            window,
            cx,
        ),
    };
    let open = Button::new(ids::permission_action(id, "whole"))
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.read_whole(id, cx)));
    let tip = tips::line(Tip::Answer, &view.cockpit, cx);
    let slip = view
        .guarded(
            id,
            face(shown, footer, terminal, open, cx).children(tip.filter(|_| !is_plan(tool))),
        )
        .test_support()
        .track_focus(&card);
    let note = beside(event, beside_it, sheet, cx);
    sheet.row(note, slip).into_any_element()
}

fn allowed_once(item: &TimelineItem) -> Option<&str> {
    let TimelineItem::Permission(event) = item else {
        return None;
    };
    match &event.payload {
        TracePayload::Permission {
            detail,
            decision: Some(PermissionDecision::AllowOnce),
            ..
        } => Some(detail),
        _ => None,
    }
}

fn is_the_call(item: &TimelineItem, allowed: &str) -> bool {
    let TimelineItem::Row(row) = item else {
        return false;
    };
    let alone = row.events().first().filter(|_| !row.is_merged());
    alone.is_some_and(|event| match &event.payload {
        TracePayload::Command { command, .. } => command == allowed,
        _ => false,
    })
}

impl SessionView {
    fn say_instead(&mut self, id: EventId, window: &mut Window, cx: &mut Context<Self>) {
        let says = self.cards.turn_the_words(id, cx);
        let Some(held) = self.cards.get(id) else {
            return;
        };
        if says == Some(true) {
            let reason = held.reason.clone();
            reason.update(cx, |reason, cx| reason.focus(window, cx));
        } else if held.field.contains_focused(window, cx) {
            window.focus(&held.card.clone(), cx);
        }
        cx.notify();
    }

    pub(in crate::session) fn is_told_by_its_call(
        &self,
        ix: usize,
        item: &TimelineItem,
        cx: &App,
    ) -> bool {
        let Some(allowed) = allowed_once(item) else {
            return false;
        };
        let cockpit = self.cockpit.read(cx);
        let timeline = self.shown.and_then(|id| cockpit.state().timeline(id));
        let before = ix.checked_sub(1);
        before
            .zip(timeline)
            .and_then(|(before, timeline)| timeline.items().get(before))
            .is_some_and(|before| is_the_call(before, allowed))
    }

    fn read_whole(&mut self, card: EventId, cx: &mut Context<Self>) {
        let whole = self.cards.show_whole(card);
        let row = (0..self.list.item_count()).rev().find(|ix| {
            self.item_at(*ix, cx)
                .is_some_and(|(item, _)| item.key() == card)
        });
        match row {
            Some(item_ix) if whole => {
                self.goes_elsewhere();
                self.list.scroll_to(ListOffset {
                    item_ix,
                    offset_in_item: Pixels::ZERO,
                });
            }
            _ => {
                self.goes_to_the_end();
            }
        }
        cx.notify();
    }
}
