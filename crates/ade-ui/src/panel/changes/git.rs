use ade_core::forge::{Pr, PrState};
use ade_core::{AgentStatus, SessionId, TaskSession};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, SharedString, TestSupportExt, div};

use super::Stands;
use super::blind::not_followed;
use super::comment::without_its_file;
use super::drafting::form;
use super::footer::footer;
use super::made::made;
use super::merging::question;
use super::next::Foot;
use super::road::Road;
use super::sheet::sheet;
use super::steps::Steps;
use crate::cockpit::{GitNote, GitView};
use crate::fault::{Fault, Notice};
use crate::format::home_path;
use crate::ids;
use crate::panel::Panel;
use crate::tokens::{Type, space};
use crate::widgets::empty_state;
use crate::words::Words as _;

pub(super) fn review(
    panel: &Panel,
    session: &TaskSession,
    view: &GitView,
    stands: &Stands,
    cx: &Context<Panel>,
) -> AnyElement {
    let cockpit = panel.cockpit.read(cx);
    let busy = cockpit.git_busy(session.id) || panel.was_just_refused(session.id, cx);
    let followed = panel.sheet_of(session.id, view, cx);
    let seen = followed
        .as_ref()
        .and_then(|followed| followed.seen.as_ref());
    let road = stands.road.as_ref();
    let body = if let Some(drafting) = panel.shown_form(session.id).filter(|_| seen.is_none()) {
        form(panel, session.id, (drafting, road), cx)
    } else if let Some(pr) = seen {
        let stood = panel.is_on_its_way_to_main(session.id, cx).then(|| Pr {
            state: PrState::Open,
            ..pr.clone()
        });
        sheet(
            panel,
            session,
            view,
            (stood.as_ref().unwrap_or(pr), &stands.foot, road),
            cx,
        )
    } else if !view.files.is_empty() {
        super::why::changes(panel, session.id, cx)
    } else if let Some(road) = road.filter(|road| tells(panel, (session, view), road, cx)) {
        made(panel, session, view, (&stands.foot, road), cx)
    } else {
        clean(&stands.foot, cx).into_any_element()
    };
    let known = cockpit.pr_of(session.id);
    let known = known.and_then(|known| known.seen.as_ref());
    let asks = known.and_then(|pr| question(panel, session.id, pr, cx));
    let steps = Steps {
        panel,
        session,
        view,
        busy,
    };
    v_flex()
        .size_full()
        .child(
            div()
                .relative()
                .flex_1()
                .min_h_0()
                .overflow_hidden()
                .child(body)
                .children(panel.what_leaves(cx)),
        )
        .children(without_its_file(panel, session.id, &view.files, cx))
        .children(noted(panel, session.id, panel.a_fault_yields(view, cx), cx))
        .children(asks.or_else(|| {
            let foot = footer(&steps, (&stands.answered, road), cx)?;
            Some(foot.into_any_element())
        }))
        .into_any_element()
}

fn goes_on_after_the_commit(session: &TaskSession, view: &GitView) -> bool {
    let is_at_work = matches!(
        session.agent_status,
        AgentStatus::Working | AgentStatus::NeedsYou
    );
    let began = session.turn_started_at.map(|began| began.timestamp());
    is_at_work && began.is_some() && began >= view.snapshot.committed_at
}

fn tells(panel: &Panel, (session, view): (&TaskSession, &GitView), road: &Road, cx: &App) -> bool {
    let cockpit = panel.cockpit.read(cx);
    let has_its_own = || {
        let is_new = cockpit.has_new_commits(session);
        is_new && !cockpit.were_made_by_another(session, &view.made)
    };
    let has_made = !road.is_over() || has_its_own();
    has_made && !goes_on_after_the_commit(session, view)
}

fn clean(foot: &Foot, cx: &App) -> impl IntoElement + use<> {
    let said = say::panel::nothing_to_commit_yet();
    div()
        .id(ids::CHANGES_REVIEW)
        .aria_label(SharedString::from(foot.line.clone()))
        .size_full()
        .child(empty_state(said, None, cx))
        .test_support()
}

pub(super) fn noted(
    panel: &Panel,
    session: SessionId,
    yields: bool,
    cx: &Context<Panel>,
) -> Option<AnyElement> {
    let cockpit = panel.cockpit.read(cx);
    let blind = || {
        let is_blind = cockpit.does_not_follow_git(session);
        is_blind.then(|| not_followed(session, cx).into_any_element())
    };
    let Some(mut note) = cockpit.git_note(session).cloned() else {
        if let Some(unread) = cockpit.fault_of_reading(session) {
            let notice = Notice::new(ids::GIT, unread, &panel.cockpit);
            return Some(framed(notice.yields_when(yields), cx));
        }
        let Some(shared) = cockpit.fault_of_sharing(session) else {
            return blind();
        };
        return Some(fault_block(session, shared, true, panel, cx));
    };
    Some(match note.fault.take() {
        Some(fault) => fault_block(session, fault, yields, panel, cx),
        None if panel.review.answers.has_said(session, &note.text) => return blind(),
        None => note_line(session, note, cx).into_any_element(),
    })
}

fn dismissing(session: SessionId, cx: &Context<Panel>) -> Button {
    Button::new(ids::CHANGES_NOTE_CLOSE)
        .ghost()
        .icon(IconName::X)
        .text_color(cx.theme().muted_foreground)
        .tooltip(say::panel::dismiss())
        .on_click(cx.listener(move |this, _, _, cx| {
            this.cockpit.update(cx, |cockpit, cx| {
                if cockpit.git_note(session).is_some() {
                    cockpit.dismiss_git_note(session, cx);
                } else {
                    cockpit.dismiss_sharing(session, cx);
                }
            });
        }))
}

fn fault_block(
    session: SessionId,
    fault: Fault,
    yields: bool,
    panel: &Panel,
    cx: &Context<Panel>,
) -> AnyElement {
    let notice = Notice::new(ids::GIT, fault, &panel.cockpit).closed_by(dismissing(session, cx));
    framed(notice.yields_when(yields), cx)
}

fn framed(notice: Notice, cx: &App) -> AnyElement {
    div()
        .id(ids::CHANGES_NOTE)
        .flex_none()
        .w_full()
        .pl(space::S5)
        .pr(space::S3)
        .py(space::S3)
        .border_t_1()
        .border_color(cx.theme().border)
        .child(notice)
        .test_support()
        .into_any_element()
}

fn note_line(session: SessionId, note: GitNote, cx: &Context<Panel>) -> impl IntoElement {
    let theme = cx.theme();
    let kept = note
        .undo
        .as_ref()
        .map(|reverted| SharedString::from(say::panel::kept_in(home_path(&reverted.backup))));
    h_flex()
        .id(ids::CHANGES_NOTE)
        .flex_none()
        .items_start()
        .pl(space::S5)
        .pr(space::S3)
        .py(space::S2)
        .gap(space::S2)
        .border_t_1()
        .border_color(theme.border)
        .type_meta()
        .child(
            div()
                .id(ids::CHANGES_NOTE_TEXT)
                .flex_1()
                .min_w_0()
                .py(space::S1)
                .text_color(theme.muted_foreground)
                .child(SharedString::from(note.text))
                .when_some(kept, |text, kept| {
                    text.tooltip(move |window, cx| Tooltip::new(kept.clone()).build(window, cx))
                }),
        )
        .when(note.undo.is_some(), |row| {
            row.child(
                Button::new(ids::CHANGES_UNDO)
                    .label(say::panel::undo())
                    .word(theme.foreground, cx)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.cockpit
                            .update(cx, |cockpit, cx| cockpit.undo_revert(session, cx));
                    })),
            )
        })
        .child(dismissing(session, cx))
        .test_support()
}
