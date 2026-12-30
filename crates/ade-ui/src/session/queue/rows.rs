use std::path::PathBuf;

use ade_core::{SessionId, enclosed};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, ElementId, SharedString, Stateful, TestSupportExt, div, relative,
};

use super::takes_messages;
use crate::cockpit::Wait;
use crate::fill;
use crate::ids;
use crate::session::SessionView;
use crate::tokens::{Type, sheet, shelf, size, space};
use crate::widgets::{Idle as _, ROW_GROUP, inline_icon};
use crate::words::Words as _;

pub fn queue_row(
    id: ElementId,
    text: &str,
    enclosed: Option<String>,
    remove: Button,
    cx: &App,
) -> Stateful<Div> {
    let theme = cx.theme();
    let enclosed = enclosed.map(SharedString::from).map(|named| {
        div()
            .flex_none()
            .max_w(relative(shelf::NAMED_IN_A_ROW))
            .truncate()
            .type_meta()
            .text_color(fill::idle(cx))
            .child(named.clone())
            .test_text(named)
    });
    h_flex()
        .id(id)
        .group(ROW_GROUP)
        .w_full()
        .h(sheet::ENTRY)
        .gap(space::S2)
        .type_body()
        .text_color(theme.muted_foreground)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .child(SharedString::from(enclosed::told(text).replace('\n', " "))),
        )
        .children(enclosed)
        .child(
            div().flex_none().mr(-space::ICON_EDGE).child(
                remove
                    .ghost()
                    .icon(inline_icon(IconName::X))
                    .text_color(fill::idle(cx))
                    .tooltip(say::session::remove()),
            ),
        )
}

pub fn queue_list(
    rows: impl IntoIterator<Item = AnyElement>,
    waits: Option<&'static str>,
    send_now: Option<Button>,
    at_once: Option<Button>,
    cx: &App,
) -> Div {
    let when = if send_now.is_some() {
        say::session::waits_for_send_now()
    } else {
        say::session::sent_when_agent_finishes()
    };
    let send_now = send_now.map(|button| {
        button
            .label(say::session::send_now())
            .word(cx.theme().foreground, cx)
    });
    let at_once = at_once.filter(|_| send_now.is_none()).map(|button| {
        button
            .label(say::session::send_now())
            .word(cx.theme().muted_foreground, cx)
    });
    v_flex()
        .w_full()
        .pb(space::S2)
        .child(
            h_flex()
                .w_full()
                .min_h(size::ROW_SM)
                .gap(space::S2)
                .type_note()
                .text_color(fill::idle(cx))
                .child(
                    div()
                        .id(ids::QUEUE_CAPTION)
                        .flex_none()
                        .child(say::session::queued())
                        .tooltip(move |window, cx| Tooltip::new(when).build(window, cx)),
                )
                .children(waits.map(|told| div().min_w_0().truncate().child(told)))
                .child(div().flex_1())
                .children(send_now)
                .children(at_once),
        )
        .children(rows)
}

fn looks_at_what_waits(view: &mut SessionView, session: SessionId, cx: &mut Context<SessionView>) {
    let waiting = view.queue.pending.get(&session).into_iter().flatten();
    let first = |text: &str| enclosed::opened(text).files.first().map(PathBuf::from);
    let files = waiting.filter_map(|queued| first(&queued.text));
    let files: Vec<PathBuf> = files.filter(|file| file.is_absolute()).collect();
    for file in files {
        view.look_at(&file, cx);
    }
}

pub(in crate::session) fn queued_rows(
    view: &mut SessionView,
    session: SessionId,
    cx: &mut Context<SessionView>,
) -> Option<AnyElement> {
    looks_at_what_waits(view, session, cx);
    let (view, cx) = (&*view, &*cx);
    let stands = view.stands_first(session, cx);
    let pending = view.queue.pending.get(&session)?.iter();
    let mut pending = pending
        .filter(|queued| Some(queued.id) != stands)
        .peekable();
    pending.peek()?;
    let rows = pending.map(|queued| {
        let id = queued.id;
        let remove = Button::new(ids::queued_remove(session, id))
            .on_click(cx.listener(move |view, _, _, cx| view.unqueue(session, id, cx)));
        let enclosed = view.names_what_is_enclosed(&queued.text);
        queue_row(ids::queued(session, id), &queued.text, enclosed, remove, cx)
            .test_support()
            .into_any_element()
    });
    let waits = view.goes_when(session, cx);
    let send_now = send_now(view, session, cx).filter(|_| stands.is_none());
    let at_once = view.queue_at_once(session, cx);
    Some(
        queue_list(rows, waits, send_now, at_once, cx)
            .id(ids::QUEUE)
            .test_support()
            .into_any_element(),
    )
}

pub(in crate::session) fn send_now(
    view: &SessionView,
    session: SessionId,
    cx: &Context<SessionView>,
) -> Option<Button> {
    let cockpit = view.cockpit.read(cx);
    let waits = cockpit.waits_for(session, cx);
    let cannot_go = waits.is_some_and(Wait::is_firm);
    let stuck = cockpit
        .state()
        .session(session)
        .is_some_and(|known| !known.main_agent_works() && !takes_messages(known));
    let held = stuck || waits.is_some() || view.queue.held.contains(&session);
    (held && !cannot_go).then(|| {
        let blocked = cockpit.send_block_for(session, cx).is_some();
        Button::new(ids::QUEUE_SEND)
            .idle(cx, blocked)
            .on_click(cx.listener(move |view, _, _, cx| view.send_queued_now(session, cx)))
    })
}
