mod checks;
mod comments;
mod log;
mod strip;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Instant;

use ade_core::forge::{Commit, Followed, Pr};
use ade_core::{SessionId, TaskSession};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, FocusHandle, KeyDownEvent, ScrollHandle, TestSupportExt, div,
};

use super::footer::quiet;
use crate::closed::Part;
use crate::cockpit::GitView;
use crate::forge::name_of;
use crate::motion::now;
use crate::panel::Panel;
use crate::shortcuts::FocusComposer;
use crate::theme::layout;
use crate::tokens::{Type, press, size, space, waits};
use crate::widgets::{inline_icon, plain, section_label};
use crate::words::Words as _;
use crate::{figures, ids, page};

const FILES: &str = "/files";

#[derive(Default)]
pub(super) struct Sheet {
    over_the_files: HashSet<SessionId>,
    turned: HashSet<(SessionId, String)>,
    shows_the_passed: HashSet<SessionId>,
    shows_every_comment: HashSet<SessionId>,
    given: Option<(SessionId, Instant)>,
    strips: HashMap<SessionId, strip::Strip>,
    scroll: ScrollHandle,
    top: Option<FocusHandle>,
}

impl Sheet {
    pub(super) fn top(&mut self, cx: &App) -> FocusHandle {
        self.top.get_or_insert_with(|| cx.focus_handle()).clone()
    }

    pub(super) fn forget(&mut self, session: SessionId) {
        self.over_the_files.remove(&session);
        self.strips.remove(&session);
        self.shows_the_passed.remove(&session);
        self.shows_every_comment.remove(&session);
        self.turned.retain(|(owner, _)| *owner != session);
    }
}

fn head(title: &str, count: Option<usize>, cx: &App) -> Div {
    h_flex()
        .w_full()
        .pt(space::S5)
        .pb(space::S1)
        .justify_between()
        .border_b_1()
        .border_color(cx.theme().border)
        .child(section_label(title.to_owned(), cx).test_text(title.to_owned()))
        .children(count.map(|count| section_label(count.to_string(), cx)))
}

impl Panel {
    pub(super) fn sheet_of(
        &self,
        session: SessionId,
        view: &GitView,
        cx: &App,
    ) -> Option<Arc<Followed>> {
        let followed = self.cockpit.read(cx).pr_of(session);
        let followed = followed.filter(|pr| Part::Links.is_open() && pr.seen.is_some())?;
        let is_wanted = self.review.sheet.over_the_files.contains(&session);
        let head = view.snapshot.head.as_deref().unwrap_or_default();
        let is_ours = followed
            .seen
            .as_ref()
            .is_some_and(|pr| !pr.is_over() || pr.head.starts_with(head));
        let is_free = view.files.is_empty() && view.under_way.is_none();
        (is_ours && (is_free || is_wanted)).then(|| Arc::clone(followed))
    }

    pub(super) fn was_given_now(&self, session: SessionId, cx: &App) -> bool {
        let given = self.review.sheet.given;
        given.is_some_and(|(to, at)| to == session && now(cx).duration_since(at) < waits::GIVEN)
    }

    pub(super) fn tell_it_was_given(&mut self, session: SessionId, cx: &mut Context<Self>) {
        self.review.sheet.given = Some((session, now(cx)));
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(waits::GIVEN).await;
            this.update(cx, |_, cx| cx.notify()).ok();
        })
        .detach();
    }

    pub(super) fn turn_the_sheet(
        &mut self,
        session: SessionId,
        is_shown: bool,
        cx: &mut Context<Self>,
    ) {
        let over = &mut self.review.sheet.over_the_files;
        match is_shown {
            true => over.insert(session),
            false => over.remove(&session),
        };
        cx.notify();
    }
}

fn newer(commits: &[Commit], server: &str, cx: &App) -> AnyElement {
    let rows = commits.iter().map(|commit| {
        h_flex()
            .w_full()
            .min_h(size::CHECK)
            .gap(space::S2)
            .type_body()
            .child(quiet(commit.sha.clone(), cx).flex_none())
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .child(plain(commit.title.clone().into())),
            )
            .child(quiet(commit.author.clone(), cx).ml_auto().flex_none())
    });
    v_flex()
        .id(ids::PR_NEW_THERE)
        .w_full()
        .child(head(&say::pr::new_there(server), None, cx))
        .children(rows)
        .test_support()
        .into_any_element()
}

fn opening(
    session: SessionId,
    pr: &Pr,
    covers_the_files: bool,
    cx: &Context<Panel>,
) -> impl IntoElement + use<> {
    let theme = cx.theme();
    let server = pr.id.repo.kind.name();
    let page = pr.id.page();
    let files = format!("{page}{FILES}");
    let back = covers_the_files.then(|| {
        Button::new(ids::PR_BACK)
            .label(say::pr::files())
            .icon(IconName::ChevronLeft)
            .word(theme.muted_foreground, cx)
            .ml(-press::PAD)
            .on_click(cx.listener(move |this, _, _, cx| this.turn_the_sheet(session, false, cx)))
    });
    let counted = |count: usize| u32::try_from(count).unwrap_or(u32::MAX);
    let stat = figures::stat(
        &ids::PR_STAT.into(),
        counted(pr.added),
        counted(pr.removed),
        cx,
    );
    let into = format!(
        "{}, {}",
        say::pr::into(&pr.base, pr.commit_count),
        say::next::files(pr.files)
    );
    v_flex()
        .w_full()
        .children(back)
        .child(
            h_flex()
                .w_full()
                .h(size::SUBBAR)
                .justify_between()
                .child(
                    div()
                        .type_running_head()
                        .child(plain(name_of(&pr.id).into())),
                )
                .child(
                    Button::new(ids::PR_PAGE)
                        .label(say::pr::open_page(server))
                        .word(theme.muted_foreground, cx)
                        .child(inline_icon(IconName::ExternalLink))
                        .mr(-press::PAD)
                        .on_click(move |_, _, cx| cx.open_url(&page)),
                ),
        )
        .child(
            div()
                .type_title()
                .line_clamp(layout::PR_TITLE_LINES)
                .child(plain(pr.title.clone().into())),
        )
        .child(
            h_flex()
                .id(ids::PR_FILES)
                .gap(space::S2)
                .type_meta()
                .text_color(theme.muted_foreground)
                .cursor_pointer()
                .on_click(move |_, _, cx| cx.open_url(&files))
                .child(plain(into.into()))
                .child(stat)
                .child(inline_icon(IconName::ChevronRight)),
        )
}

pub(super) fn sheet(
    panel: &Panel,
    session: &TaskSession,
    view: &GitView,
    pr: &Pr,
    cx: &Context<Panel>,
) -> AnyElement {
    let newer_there = panel.cockpit.read(cx).newer_there(session.id);
    let is_behind = view.snapshot.behind > 0 && !newer_there.is_empty();
    let (id, covers_the_files) = (session.id, !view.files.is_empty());
    let body = v_flex()
        .when_some(panel.review.sheet.top.as_ref(), |body, top| {
            body.track_focus(top)
        })
        .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
            if event.keystroke.modifiers.modified() {
                return;
            }
            match event.keystroke.key.as_str() {
                "down" => window.focus_next(cx),
                "up" => window.focus_prev(cx),
                "escape" if covers_the_files => this.turn_the_sheet(id, false, cx),
                "escape" => window.dispatch_action(Box::new(FocusComposer), cx),
                _ => return,
            }
            cx.stop_propagation();
        }))
        .w_full()
        .px(space::S5)
        .pb(space::S5)
        .child(opening(session.id, pr, covers_the_files, cx))
        .children(is_behind.then(|| newer(newer_there, pr.id.repo.kind.name(), cx)))
        .children(checks::checks(panel, session.id, pr, cx))
        .children(comments::comments(panel, session.id, pr, cx));
    let scroll = &panel.review.sheet.scroll;
    page::scrolled(ids::PR_SHEET, scroll, body, cx).into_any_element()
}
