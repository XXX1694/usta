use ade_core::{DiffStat, SessionId, TaskSession};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Escape, Input};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Focusable as _, Hsla, SharedString, TestSupportExt, Window, div,
};

use super::drafts::MESSAGE;
use crate::cockpit::{GitAction, GitView, Review};
use crate::format::counted;
use crate::panel::Panel;
use crate::shortcuts::FocusComposer;
use crate::tokens::{Type, size, space};
use crate::widgets::{Idle as _, diff_stat, dot, inline_icon};
use crate::words::Words as _;
use crate::{ids, publish};

const PUSH: &str = "Push";
const PUSH_SOMEWHERE: &str = "Push…";
const OPEN_PR: &str = "Open PR";
const PUSHES: &str = "Push and open a pull request";
const NEEDS_A_BRANCH: &str = "Switch to a branch first";
const NEEDS_A_COMMIT: &str = "Commit something first";
const NO_SERVER: &str = "This project has no server yet";
const ALL_PUSHED: &str = "Every commit is pushed";
const NOTHING_NEW: &str = "Every change is committed";
const SAY_WHAT: &str = "Say in one line what changed";
const NO_REPOSITORY: &str = "Without git: only the agent's edits";
const SET_UP: &str = "Set up git";
const SETS_UP: &str = "Keeps a history here, sends nothing anywhere";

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
    (seen > 0).then(|| format!("{seen} of {} viewed", stat.files))
}

fn summary(stat: DiffStat, seen: usize, cx: &App) -> Div {
    h_flex()
        .h(size::SUBBAR)
        .gap(space::S3)
        .when(stat.files > 0, |row| {
            row.children(viewed(stat, seen).map(|said| quiet(said, cx).flex_none()))
                .child(diff_stat(stat.added, stat.removed, true, cx))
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
            .label(SET_UP)
            .offered(cx.theme().foreground, cx)
            .flex_none()
            .tooltip(SETS_UP)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.cockpit
                    .update(cx, |cockpit, cx| cockpit.begin_git(session, cx));
            }))
    };
    frame(cx)
        .child(summary(stat, seen, cx).when(known, |row| {
            row.child(quiet(NO_REPOSITORY, cx).flex_1().min_w_0().truncate())
                .child(set_up())
        }))
        .into_any_element()
}

fn standing(review: Review, cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    let tone: Hsla = match review {
        Review::Conflicts => theme.danger,
        Review::ReadyToMerge => theme.success,
        Review::Uncommitted | Review::Clean => theme.muted_foreground,
    };
    h_flex()
        .id(ids::CHANGES_REVIEW)
        .flex_none()
        .gap(space::S2)
        .type_meta()
        .child(dot(tone))
        .child(review.label())
        .test_support()
}

fn layout_button(split: bool, cx: &Context<Panel>) -> Button {
    let (icon, hint) = if split {
        (IconName::Rows2, "One column")
    } else {
        (IconName::Columns2, "Side by side")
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
        .min_w_0()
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
    label: &'static str,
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
        let stands = |label, hint: &str, step| Self {
            label,
            hint: hint.to_owned(),
            step,
        };
        let Some(branch) = &view.snapshot.branch else {
            return stands(PUSH, NEEDS_A_BRANCH, None);
        };
        if view.snapshot.head.is_none() {
            return stands(PUSH, NEEDS_A_COMMIT, None);
        }
        if !view.remote {
            return stands(PUSH_SOMEWHERE, NO_SERVER, Some(Step::AddServer));
        }
        if view.base.is_some() && !view.on_base() {
            if view.unmerged == 0 {
                return stands(OPEN_PR, NEEDS_A_COMMIT, None);
            }
            return stands(OPEN_PR, PUSHES, Some(Step::OpenPr));
        }
        let is_there = view.snapshot.upstream.is_some() && view.snapshot.ahead == 0;
        if is_there {
            return stands(PUSH, ALL_PUSHED, None);
        }
        stands(PUSH, &format!("Push {branch} to origin"), Some(Step::Push))
    }
}

fn publish_button(
    session: SessionId,
    view: &GitView,
    busy: bool,
    nothing_new: bool,
    cx: &Context<Panel>,
) -> Button {
    let Publishing { label, hint, step } = Publishing::of(view);
    let branch = view.branch_label();
    let rests = nothing_new && step == Some(Step::AddServer);
    Button::new(ids::CHANGES_OPEN_PR)
        .label(label)
        .map(|button| match rests {
            true => button.at_rest(cx),
            false => button.word(cx.theme().foreground, cx),
        })
        .tooltip(hint)
        .idle(cx, busy || step.is_none())
        .on_click(cx.listener(move |this, _, window, cx| {
            let cockpit = &this.cockpit;
            let action = match step {
                None => return,
                Some(Step::AddServer) => {
                    return publish::add_server(cockpit, session, None, window, cx);
                }
                Some(Step::Push) => GitAction::Push,
                Some(Step::OpenPr) => GitAction::OpenPr,
            };
            publish::confirm(cockpit, session, &branch, action, window, cx);
        }))
}

fn what_goes_in(view: &GitView, is_named: bool) -> String {
    match (view.files.len(), is_named, view.private_file()) {
        (0, ..) => NOTHING_NEW.to_owned(),
        (_, false, Some(private)) => format!("{private} looks private. {SAY_WHAT}"),
        (_, false, None) => SAY_WHAT.to_owned(),
        (files, true, Some(private)) => {
            format!("The {} you see, {private} too", counted(files, "file"))
        }
        (files, true, None) => format!("The {} you see", counted(files, "file")),
    }
}

fn actions(
    panel: &Panel,
    session: &TaskSession,
    view: &GitView,
    busy: bool,
    cx: &Context<Panel>,
) -> impl IntoElement {
    let id = session.id;
    let ink = cx.theme().foreground;
    let is_named = panel.commit_message(cx).is_some();
    let rests = busy || view.files.is_empty() || !is_named;
    let leads = panel.review.writes || panel.written_message(cx).is_some();
    let mergeable = panel.cockpit.read(cx).can_merge_slot(id);
    let nothing_new = !panel.cockpit.read(cx).has_new_commits(session);
    let base = view.base.clone().unwrap_or_default();
    let question = format!("Merge {} into {base}?", view.branch_label());
    h_flex()
        .flex_none()
        .gap(space::S1)
        .when(session.slot.is_some(), |row| {
            row.child(
                Button::new(ids::CHANGES_MERGE_SLOT)
                    .label("Merge")
                    .word(ink, cx)
                    .tooltip(format!("Merge into {base}"))
                    .idle(cx, busy || !mergeable)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.confirm_merge(id, question.clone(), window, cx);
                    })),
            )
        })
        .child(publish_button(id, view, busy, nothing_new, cx))
        .child(
            Button::new(ids::CHANGES_COMMIT)
                .label("Commit")
                .map(|button| match leads || rests {
                    true => button.commit(rests, cx),
                    false => button.offered(ink, cx),
                })
                .tooltip(what_goes_in(view, is_named))
                .on_click(cx.listener(move |this, _, _, cx| this.commit(id, cx))),
        )
}

impl Panel {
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
    let stat = view.stat();
    let shown = !view.files.is_empty();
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
                .child(summary(stat, panel.viewed_files(), cx).flex_1().min_w_0())
                .when(shown && panel.can_split(cx), |row| {
                    row.mr(-space::S2)
                        .child(layout_button(panel.shows_split(), cx))
                }),
        )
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
                            .aria_label(MESSAGE)
                            .appearance(false)
                            .type_body(),
                    ),
                )
                .test_support(),
        )
        .child(
            h_flex()
                .pt(space::S2)
                .gap(space::S3)
                .child(branch(view, cx))
                .child(actions(panel, session, view, busy, cx)),
        )
}
