use ade_core::{DiffStat, SessionId, TaskSession};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Escape, Input};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Focusable as _, FontWeight, Hsla, SharedString, TestSupportExt,
    Window, div, transparent_black,
};

use super::answers::{Act, Shown};
use super::takes::what_goes_in;
use crate::cockpit::{Cockpit, GitAction, GitView, Review};
use crate::panel::Panel;
use crate::shortcuts::FocusComposer;
use crate::tokens::{Type, size, space, width};
use crate::turning::Deed;
use crate::widgets::{Idle as _, dot, inline_icon};
use crate::words::Words as _;
use crate::{evidence, figures, fill, ids, publish};

fn frame(cx: &App) -> Div {
    v_flex()
        .flex_none()
        .px(space::S5)
        .bg(cx.theme().background)
        .border_t_1()
        .border_color(cx.theme().border)
}

fn quiet(text: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .child(text.into())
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

fn standing(review: Review, cx: &App) -> impl IntoElement {
    let clashes = review == Review::Conflicts;
    h_flex()
        .id(ids::CHANGES_REVIEW)
        .flex_none()
        .gap(space::S2)
        .type_meta()
        .children(clashes.then(|| dot(cx.theme().danger)))
        .child(review.label())
        .test_support()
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

struct Publishing {
    deed: Deed,
    hint: String,
    step: Option<Step>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Push,
    OpenPr,
    AddServer,
}

impl Publishing {
    fn of(view: &GitView) -> Self {
        let stands = |deed, hint: &str, step| Self {
            deed,
            hint: hint.to_owned(),
            step,
        };
        let Some(branch) = &view.snapshot.branch else {
            return stands(Deed::PUSH, say::panel::switch_to_branch_first(), None);
        };
        if view.snapshot.head.is_none() {
            return stands(Deed::PUSH, say::panel::commit_something_first(), None);
        }
        if !view.remote {
            return stands(
                Deed::PUSH_SOMEWHERE,
                say::panel::this_project_has_no(),
                Some(Step::AddServer),
            );
        }
        if view.base.is_some() && !view.on_base() {
            if view.unmerged == 0 {
                return stands(Deed::OPEN_PR, say::panel::commit_something_first(), None);
            }
            return stands(
                Deed::OPEN_PR,
                say::panel::push_and_open_pull(),
                Some(Step::OpenPr),
            );
        }
        let is_there = view.snapshot.upstream.is_some() && view.snapshot.ahead == 0;
        if is_there {
            return stands(Deed::PUSH, say::panel::every_commit_is_pushed(), None);
        }
        let hint = say::panel::push_a_branch(branch);
        stands(Deed::PUSH, &hint, Some(Step::Push))
    }
}

struct Around<'a> {
    panel: &'a Panel,
    session: &'a TaskSession,
    view: &'a GitView,
    busy: bool,
}

impl Around<'_> {
    fn publish(&self, cx: &Context<Panel>) -> Button {
        let session = self.session.id;
        let Publishing { deed, hint, step } = Publishing::of(self.view);
        let branch = self.view.branch_label();
        let nothing_new = !self.panel.cockpit.read(cx).has_new_commits(self.session);
        let is_dead = self.busy || step.is_none();
        let ink = match is_dead || nothing_new && step == Some(Step::AddServer) {
            true => fill::off(cx),
            false => cx.theme().foreground,
        };
        let button = Button::new(ids::CHANGES_OPEN_PR)
            .word(ink, cx)
            .tooltip(hint)
            .idle(cx, is_dead)
            .on_click(cx.listener(move |_, _, window, cx| {
                let panel = cx.weak_entity();
                let told = (Act::Publish, deed, transparent_black());
                let pushes = move |action: GitAction, cx: &mut App| {
                    let does = |cockpit: &mut Cockpit, cx: &mut Context<Cockpit>| {
                        cockpit.git_act(session, action, cx)
                    };
                    let acts = |panel: &mut Panel, cx: &mut Context<Panel>| {
                        panel.act_and_answer(session, told, does, cx);
                    };
                    panel.update(cx, acts).ok();
                };
                let action = match step {
                    None => return,
                    Some(Step::AddServer) => {
                        return publish::ask_for_a_server(None, window, cx, pushes);
                    }
                    Some(Step::Push) => GitAction::Push,
                    Some(Step::OpenPr) => GitAction::OpenPr,
                };
                publish::confirm(&branch, action, window, cx, pushes);
            }));
        let act = Act::Publish;
        let shown = Shown {
            act,
            deed,
            button,
            ink,
            ground: transparent_black(),
        };
        self.panel.answering(session, shown, cx)
    }

    fn merge(&self, cx: &Context<Panel>) -> Button {
        let session = self.session.id;
        let base = self.view.base.clone().unwrap_or_default();
        let question = say::panel::merge_a_branch(self.view.branch_label(), &base);
        let is_dead = self.busy || !self.panel.cockpit.read(cx).can_merge_slot(session);
        let ink = match is_dead {
            true => fill::off(cx),
            false => cx.theme().foreground,
        };
        let button = Button::new(ids::CHANGES_MERGE_SLOT)
            .word(ink, cx)
            .tooltip(say::panel::merge_into(&base))
            .idle(cx, is_dead)
            .on_click(cx.listener(move |this, _, window, cx| {
                this.confirm_merge(session, question.clone(), window, cx);
            }));
        let shown = Shown {
            act: Act::Merge,
            deed: Deed::MERGE,
            button,
            ink,
            ground: transparent_black(),
        };
        self.panel.answering(session, shown, cx)
    }

    fn commit(&self, cx: &Context<Panel>) -> Button {
        let session = self.session.id;
        let theme = cx.theme();
        let is_named = self.panel.commit_message(cx).is_some();
        let rests = self.busy || self.view.files.is_empty() || !is_named;
        let leads = self.panel.leads_with_commit(cx);
        let button = Button::new(ids::CHANGES_COMMIT).tooltip(what_goes_in(self.view, is_named));
        let (button, ink) = match (rests, leads) {
            (true, _) => (button.commit(true, cx), fill::off(cx)),
            (false, true) => (button.commit(false, cx), theme.primary_foreground),
            (false, false) => (button.offered(theme.foreground, cx), theme.foreground),
        };
        let ground = match rests {
            true => transparent_black(),
            false => self.panel.ground_of_commit(cx),
        };
        let button = button
            .font_weight(FontWeight::MEDIUM)
            .on_click(cx.listener(move |this, _, _, cx| this.commit(session, cx)));
        let shown = Shown {
            act: Act::Commit,
            deed: Deed::COMMIT,
            button,
            ink,
            ground,
        };
        self.panel.answering(session, shown, cx)
    }
}

impl Panel {
    fn leads_with_commit(&self, cx: &App) -> bool {
        self.review.writes || self.written_message(cx).is_some()
    }

    pub(super) fn ground_of_commit(&self, cx: &App) -> Hsla {
        match self.leads_with_commit(cx) {
            true => cx.theme().primary,
            false => fill::menu_row(cx),
        }
    }

    pub(super) fn commits_next(&self, view: &GitView, cx: &App) -> bool {
        self.written_message(cx).is_some() && !view.files.is_empty()
    }

    pub(in crate::panel) fn see_who_writes(&mut self, window: &Window, cx: &App) {
        let field = self.review.message.focus_handle(cx);
        self.review.writes = field.is_focused(window);
    }
}

pub(super) fn footer(
    panel: &Panel,
    session: &TaskSession,
    view: &GitView,
    busy: bool,
    cx: &Context<Panel>,
) -> impl IntoElement {
    let around = Around {
        panel,
        session,
        view,
        busy,
    };
    let stat = view.stat();
    let evidence = panel.cockpit.read(cx).evidence_of(session);
    let line = match panel.review.writes {
        true => cx.theme().ring,
        false => cx.theme().input,
    };
    frame(cx)
        .pb(space::S3)
        .child(
            h_flex()
                .gap(space::S3)
                .child(standing(view.review(), cx))
                .child(
                    summary(session.id, stat, panel.viewed_files(), cx)
                        .flex_1()
                        .min_w_0(),
                )
                .when(!view.files.is_empty() && panel.can_split(cx), |row| {
                    row.mr(-space::S2)
                        .child(layout_button(panel.shows_split(), cx))
                }),
        )
        .children(evidence.map(|evidence| {
            div()
                .id(ids::CHANGES_PROOF)
                .pb(space::S2)
                .child(evidence::note(evidence, cx))
                .test_support()
        }))
        .child(
            div()
                .id(ids::CHANGES_MESSAGE)
                .w_full()
                .border_b_1()
                .border_color(line)
                .on_action(|_: &Escape, window, cx| {
                    window.dispatch_action(Box::new(FocusComposer), cx);
                })
                .child(
                    div().ml(-size::FIELD_INSET).child(
                        Input::new(&panel.review.message)
                            .aria_label(say::panel::commit_message())
                            .appearance(false)
                            .type_body(),
                    ),
                )
                .test_support(),
        )
        .child(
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
                        .children(session.slot.map(|_| around.merge(cx)))
                        .child(around.publish(cx))
                        .child(around.commit(cx)),
                ),
        )
}
