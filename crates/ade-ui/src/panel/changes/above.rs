use ade_core::SessionId;
use ade_core::forge::PrState;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Role, SharedString, TestSupportExt};

use super::footer::quiet;
use super::next::Foot;
use crate::focus::Keyboard as _;
use crate::ids;
use crate::panel::Panel;
use crate::tokens::space;
use crate::widgets::inline_icon;

pub(super) fn over(
    foot: &Foot,
    session: SessionId,
    cx: &Context<Panel>,
) -> Option<impl IntoElement + use<>> {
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

pub(super) fn told_of_the_issue(panel: &Panel, session: SessionId, cx: &App) -> Option<String> {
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

pub(super) fn under(
    foot: &Foot,
    (refused, issue): (Option<String>, Option<String>),
    cx: &App,
) -> Option<impl IntoElement + use<>> {
    let missing = foot.pr.as_ref().and_then(|pr| pr.under.clone());
    let line = SharedString::from(refused.or(missing).or(issue)?);
    let said = line.clone();
    let line = quiet(line, cx).id(ids::CHANGES_PR_UNDER).aria_label(said);
    Some(line.pt(space::S3).test_support())
}
