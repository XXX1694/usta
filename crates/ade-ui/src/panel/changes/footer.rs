use ade_core::forge::PrState;
use ade_core::{AgentStatus, DiffStat, SessionId, TaskSession, time};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Escape, Input, MoveDown};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Focusable as _, Hsla, Role, SharedString, TestSupportExt,
    Window, div,
};

use super::next::Foot;
use super::steps::Steps;
use crate::closed::Part;
use crate::cockpit::GitView;
use crate::focus::Keyboard as _;
use crate::forge::{PrLine, sign as sign_of};
use crate::panel::Panel;
use crate::shortcuts::FocusComposer;
use crate::tokens::{Type, size, space, width};
use crate::widgets::{inline_icon, plain};
use crate::words::Words as _;
use crate::{evidence, figures, fill, ids};

fn frame(cx: &App) -> Div {
    v_flex()
        .flex_none()
        .px(space::S5)
        .bg(cx.theme().background)
        .border_t_1()
        .border_color(cx.theme().border)
}

pub(super) fn quiet(text: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .child(plain(text.into()))
}

fn viewed(stat: DiffStat, seen: usize) -> Option<String> {
    (seen > 0).then(|| say::panel::viewed_of(seen, stat.files))
}

fn summary(session: SessionId, stat: DiffStat, seen: usize, cx: &App) -> Div {
    h_flex()
        .h(size::SUBBAR)
        .gap(space::S3)
        .when(stat.files > 0, |row| {
            row.children(viewed(stat, seen).map(|said| quiet(said, cx).flex_none()))
                .child(figures::stat(
                    &ids::changed_figures(session),
                    stat.added,
                    stat.removed,
                    cx,
                ))
        })
}

pub(super) fn without_git(
    session: SessionId,
    stat: DiffStat,
    seen: usize,
    known: bool,
    cx: &Context<Panel>,
) -> AnyElement {
    let set_up = || {
        Button::new(ids::CHANGES_SET_UP_GIT)
            .label(say::panel::set_up_git())
            .offered(cx.theme().foreground, cx)
            .flex_none()
            .tooltip(say::panel::keeps_history_here_sends())
            .on_click(cx.listener(move |this, _, _, cx| {
                this.cockpit
                    .update(cx, |cockpit, cx| cockpit.begin_git(session, cx));
            }))
    };
    frame(cx)
        .child(summary(session, stat, seen, cx).when(known, |row| {
            row.child(
                quiet(say::panel::without_git_only_agents(), cx)
                    .flex_1()
                    .min_w_0()
                    .truncate(),
            )
            .child(set_up())
        }))
        .into_any_element()
}

fn layout_button(split: bool, cx: &Context<Panel>) -> Button {
    let (icon, hint) = if split {
        (IconName::Rows2, say::panel::one_column())
    } else {
        (IconName::Columns2, say::panel::side_by_side())
    };
    Button::new(ids::CHANGES_VIEW)
        .ghost()
        .icon(icon)
        .text_color(cx.theme().muted_foreground)
        .tooltip(hint)
        .on_click(cx.listener(move |this, _, _, cx| this.set_split(!split, cx)))
}

fn branch(view: &GitView, cx: &App) -> impl IntoElement {
    h_flex()
        .id(ids::CHANGES_BRANCH)
        .flex_1()
        .min_w(width::BRANCH)
        .gap(space::S1)
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .child(inline_icon(IconName::GitBranch).flex_none())
        .child(
            div()
                .min_w_0()
                .truncate()
                .child(SharedString::from(view.branch_label())),
        )
        .test_support()
}

impl Panel {
    pub(super) fn leads(&self, cx: &App) -> bool {
        let session = self.cockpit.read(cx).session_of_the_panel();
        let rests = session.is_some_and(|session| {
            let status = session.agent_status;
            !matches!(status, AgentStatus::Working | AgentStatus::NeedsYou)
        });
        rests && !self.yields(cx)
    }

    pub(super) fn yields(&self, cx: &App) -> bool {
        self.chat_leads || self.comments(cx)
    }

    pub(super) fn leads_with_a_step(&self, cx: &App) -> bool {
        let view = self.cockpit.read(cx);
        let Some(session) = view.panel_session() else {
            return false;
        };
        let fault = view.git_note(session).and_then(|note| note.fault.as_ref());
        let is_repaired = fault.is_some_and(|fault| fault.main.is_some());
        let is_read = view.fault_of_reading(session).is_none();
        self.leads(cx) && is_read && !is_repaired
    }

    pub(super) fn leads_with_commit(&self, cx: &App) -> bool {
        self.leads(cx) && (self.review.writes || self.written_message(cx).is_some())
    }

    pub(super) fn ground_of_commit(&self, cx: &App) -> Hsla {
        match self.leads_with_commit(cx) {
            true => cx.theme().primary,
            false => fill::menu_row(cx),
        }
    }

    pub(super) fn a_fault_yields(&self, view: &GitView, cx: &App) -> bool {
        let commits_next = self.leads_with_commit(cx) && view.has_a_commit();
        self.yields(cx) || commits_next
    }

    pub(in crate::panel) fn see_who_writes(&mut self, window: &Window, cx: &App) {
        let field = self.review.message.focus_handle(cx);
        self.review.writes = field.is_focused(window);
    }
}

fn told(foot: &Foot, stat: DiffStat, seen: usize, session: SessionId, cx: &App) -> Div {
    let pr = foot.pr.as_ref();
    let is_dim = pr.is_some_and(PrLine::is_dim);
    let sign = pr.and_then(|pr| pr.sign);
    let line = div()
        .id(ids::CHANGES_REVIEW)
        .aria_label(SharedString::from(foot.line.clone()))
        .min_w_0()
        .truncate()
        .type_meta()
        .when(is_dim, |line| line.text_color(cx.theme().muted_foreground))
        .child(plain(foot.line.clone().into()))
        .test_support();
    h_flex()
        .min_w_0()
        .flex_1()
        .gap(space::S3)
        .child(
            h_flex()
                .min_w_0()
                .gap(space::S2)
                .children(sign.map(|kind| sign_of(kind, is_dim, cx)))
                .child(line),
        )
        .children(
            pr.and_then(|pr| pr.as_of.clone())
                .map(|as_of| quiet(as_of, cx).flex_none().ml_auto()),
        )
        .when(pr.is_none(), |row| {
            row.child(summary(session, stat, seen, cx).flex_none())
        })
}

fn over(foot: &Foot, session: SessionId, cx: &Context<Panel>) -> Option<impl IntoElement + use<>> {
    let line = foot.over.clone()?;
    let row = h_flex()
        .id(ids::CHANGES_PR_OVER)
        .pt(space::S3)
        .gap(space::S1)
        .text_color(cx.theme().muted_foreground)
        .cursor_pointer()
        .role(Role::Button)
        .aria_label(SharedString::from(line.clone()))
        .keyboard_stop(cx)
        .on_click(cx.listener(move |this, _, _, cx| this.turn_the_sheet(session, true, cx)))
        .child(quiet(line, cx).min_w_0().truncate())
        .child(inline_icon(IconName::ChevronRight).flex_none());
    Some(row.test_support())
}

fn told_of_the_issue(panel: &Panel, session: SessionId, cx: &App) -> Option<String> {
    let cockpit = panel.cockpit.read(cx);
    let link = cockpit.issue_of(session)?;
    let seen = cockpit.pr_of(session)?.seen.as_ref()?;
    let is_merged = seen.state == PrState::Merged;
    match (link.closed_at, cockpit.issue_is_still_open(session)) {
        (Some(_), _) if is_merged => Some(say::issue::is_closed(link.id.number)),
        (None, true) if is_merged => Some(say::issue::is_still_open(link.id.number)),
        _ => None,
    }
}

fn under(
    foot: &Foot,
    (refused, issue): (Option<String>, Option<String>),
    cx: &App,
) -> Option<impl IntoElement + use<>> {
    let missing = foot.pr.as_ref().and_then(|pr| pr.under.clone());
    let line = SharedString::from(refused.or(missing).or(issue)?);
    let said = line.clone();
    let line = quiet(line, cx).id(ids::CHANGES_PR_UNDER).aria_label(said);
    Some(line.pb(space::S1).test_support())
}

fn message(panel: &Panel, cx: &Context<Panel>) -> impl IntoElement + use<> {
    let line = match panel.review.writes {
        true => cx.theme().ring,
        false => cx.theme().input,
    };
    let field = Input::new(&panel.review.message)
        .aria_label(say::panel::commit_message())
        .appearance(false)
        .type_body();
    div()
        .id(ids::CHANGES_MESSAGE)
        .w_full()
        .border_b_1()
        .border_color(line)
        .on_action(|_: &Escape, window, cx| {
            window.dispatch_action(Box::new(FocusComposer), cx);
        })
        .capture_action(cx.listener(|panel, _: &MoveDown, window, cx| {
            window.focus(panel.review.walk.focus(), cx);
            cx.stop_propagation();
            cx.notify();
        }))
        .child(div().ml(-size::FIELD_INSET).child(field))
        .test_support()
}

pub(super) fn footer(
    panel: &Panel,
    session: &TaskSession,
    view: &GitView,
    busy: bool,
    cx: &Context<Panel>,
) -> impl IntoElement {
    let cockpit = panel.cockpit.read(cx);
    let stat = view.stat();
    let shown = !view.files.is_empty();
    let foot = Foot::of(
        view,
        cockpit.can_merge_slot(session.id),
        cockpit.someone_works_beside(session),
    );
    let pr = cockpit.pr_of(session.id).filter(|_| Part::Links.is_open());
    let pr = pr.and_then(|pr| PrLine::of(pr, time::now()));
    let busy = busy || panel.was_just_refused(session.id, cx);
    let foot = foot.with(pr, view).also(
        panel.other_things_to_do(session.id, cx),
        panel.may_not_merge(session.id, cx),
    );
    let foot = match panel.sheet_of(session.id, view, cx) {
        Some(_) => foot.on_the_sheet(panel.what_can_be_given(session, cx)),
        None => foot,
    };
    let foot = panel.foot_while_it_answers(session.id, foot, cx);
    let evidence = cockpit.evidence_of(session);
    let is_short = !shown && foot.next.is_none() && foot.others.is_empty();
    let refused = panel.why_it_was_refused(session.id, cx);
    let issue = told_of_the_issue(panel, session.id, cx);
    let steps = Steps {
        panel,
        session,
        view,
        busy,
    };
    frame(cx)
        .when(!is_short, |frame| frame.pb(space::S3))
        .children(over(&foot, session.id, cx))
        .child(
            h_flex()
                .min_h(size::SUBBAR)
                .gap(space::S3)
                .child(told(&foot, stat, panel.viewed_files(), session.id, cx))
                .when(is_short, |row| row.child(branch(view, cx)))
                .when(shown && panel.can_split(cx), |row| {
                    row.mr(-space::S2)
                        .child(layout_button(panel.shows_split(), cx))
                }),
        )
        .children(under(&foot, (refused, issue), cx))
        .children(evidence.map(|evidence| {
            div()
                .id(ids::CHANGES_PROOF)
                .pb(space::S2)
                .child(evidence::note(evidence, cx))
                .test_support()
        }))
        .when(shown, |foot| foot.child(message(panel, cx)))
        .children((!is_short).then(|| {
            h_flex()
                .pt(space::S2)
                .flex_wrap()
                .gap_x(space::S3)
                .gap_y(space::S1)
                .child(branch(view, cx))
                .child(
                    h_flex()
                        .min_w_0()
                        .ml_auto()
                        .flex_wrap()
                        .justify_end()
                        .gap(space::S1)
                        .children(steps.others(&foot, cx))
                        .children(steps.next(&foot, cx)),
                )
        }))
}
