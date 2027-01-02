use ade_core::SessionId;
use ade_core::forge::Kind;
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Context, SharedString, TestSupportExt};

use super::footer::quiet;
use crate::cockpit::{GitView, GitWork, PrDeed};
use crate::forge::name_of;
use crate::ids;
use crate::panel::Panel;
use crate::tokens::{press, space};
use crate::widgets::Idle as _;
use crate::words::Words as _;

pub(super) fn may_be_stopped(
    panel: &Panel,
    session: SessionId,
    cx: &Context<Panel>,
) -> Option<impl IntoElement + use<>> {
    let long = panel.cockpit.read(cx).git_runs_long(session, cx)?;
    let told = match (long.is_stopping, long.work) {
        (true, _) => say::git::is_stopping(),
        (false, GitWork::Push) => say::git::push_still_runs(),
        (false, _) => say::git::commit_still_runs(),
    };
    let told = SharedString::from(told);
    let stop = Button::new(ids::CHANGES_STOP)
        .label(say::panel::stop())
        .word(cx.theme().foreground, cx)
        .flex_none()
        .mr(-press::PAD)
        .idle(cx, long.is_stopping)
        .on_click(cx.listener(move |panel, _, _, cx| {
            panel
                .cockpit
                .update(cx, |cockpit, cx| cockpit.stop_git(session, cx));
        }));
    let row = h_flex()
        .id(ids::CHANGES_STOPPING)
        .aria_label(told.clone())
        .w_full()
        .pt(space::S2)
        .gap(space::S3)
        .child(quiet(told, cx).flex_1().min_w_0())
        .child(stop);
    Some(row.test_support())
}

pub(super) fn waits_for_the_server(
    panel: &Panel,
    session: SessionId,
    view: &GitView,
    cx: &Context<Panel>,
) -> Option<impl IntoElement + use<>> {
    let cockpit = panel.cockpit.read(cx);
    let told = match cockpit.server_takes_long(session, cx)? {
        PrDeed::Merging => {
            let id = cockpit.pr_of(session)?.id()?;
            say::pr::still_merging(id.repo.kind.name(), name_of(&id))
        }
        PrDeed::Creating => {
            let kind = view.repo.as_ref()?.kind;
            let name = match kind {
                Kind::GitHub => say::road::pr(),
                Kind::GitLab => say::road::mr(),
            };
            say::pr::still_opening(kind.name(), name)
        }
        PrDeed::RunningAgain => return None,
    };
    let told = SharedString::from(told);
    let row = quiet(told.clone(), cx)
        .id(ids::CHANGES_SERVER_WORKS)
        .aria_label(told)
        .w_full()
        .pt(space::S2);
    Some(row.test_support())
}
