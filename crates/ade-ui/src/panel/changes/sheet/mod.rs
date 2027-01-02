mod checks;
mod comments;
mod log;
mod news;
mod strip;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Instant;

use ade_core::forge::{Commit, Followed, Pr, PrState};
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
use super::next::Foot;
use super::road::Road;
use super::top::{Heading, heading, heading_comes, over_the_heading};
use crate::closed::Part;
use crate::cockpit::GitView;
use crate::forge::name_of;
use crate::motion::now;
use crate::panel::Panel;
use crate::shortcuts::FocusComposer;
use crate::theme::layout;
use crate::tokens::{Type, press, road, size, space, waits};
use crate::widgets::{inline_icon, plain, section_label};
use crate::words::Words as _;
use crate::{figures, ids, page};

pub(super) use checks::offers_to_run_again;
pub(super) use news::tells_it_all;

use news::news_of;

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

fn words_of(pr: &Pr) -> String {
    let name = name_of(&pr.id);
    match pr.state {
        PrState::Merged => say::road::merged_into(&pr.base),
        PrState::Closed => say::pr::closed(name),
        _ if pr.is_draft => say::pr::draft(name),
        _ => news_of(pr).unwrap_or_else(|| say::pr::is_open(name)),
    }
}

fn counts(pr: &Pr, cx: &App) -> impl IntoElement + use<> {
    let (name, commits) = (name_of(&pr.id), pr.commit_count);
    let commits = match pr.state {
        PrState::Merged => format!("{name}, {}", say::pr::commits(commits)),
        _ if news_of(pr).is_some() => say::pr::facts(name, &pr.base, commits),
        _ => say::pr::into(&pr.base, commits),
    };
    let counted = |count: usize| u32::try_from(count).unwrap_or(u32::MAX);
    let (added, removed) = (counted(pr.added), counted(pr.removed));
    h_flex()
        .id(ids::PR_FILES)
        .min_w_0()
        .flex_1()
        .flex_wrap()
        .gap_x(space::S1)
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .child(div().min_w_0().child(plain(format!("{commits},").into())))
        .child(
            h_flex()
                .id(ids::PR_NUMBERS)
                .flex_none()
                .gap(space::S2)
                .child(plain(say::next::files(pr.files).into()))
                .child(figures::stat(&ids::PR_STAT.into(), added, removed, cx))
                .test_support(),
        )
        .test_support()
}

fn opening(
    panel: &Panel,
    session: SessionId,
    (pr, foot, road): (&Pr, &Foot, Option<&Road>),
    covers_the_files: bool,
    cx: &Context<Panel>,
) -> impl IntoElement + use<> {
    let theme = cx.theme();
    let server = pr.id.repo.kind.name();
    let page = pr.id.page();
    let back = covers_the_files.then(|| {
        Button::new(ids::PR_BACK)
            .label(say::pr::files())
            .icon(IconName::ChevronLeft)
            .word(theme.muted_foreground, cx)
            .ml(-press::PAD)
            .on_click(cx.listener(move |this, _, _, cx| this.turn_the_sheet(session, false, cx)))
    });
    let passage = panel.review.road.passage(cx);
    let is_merged = pr.state == PrState::Merged;
    let tells = tells_it_all(pr, foot);
    let id = match is_merged || tells {
        true => ids::CHANGES_REVIEW,
        false => ids::PR_HEADING,
    };
    let words = words_of(pr);
    let line = foot.pr.as_ref();
    let line = line.filter(|line| tells && line.is_over == pr.is_over());
    let words = Heading {
        id: id.into(),
        told: match line {
            _ if is_merged => say::pr::merged(name_of(&pr.id)),
            Some(line) => line.line.clone(),
            None => words.clone(),
        },
        words,
        is_the_end: is_merged,
        figures: None,
    };
    let sign = div()
        .id(ids::PR_OPENS_THERE)
        .flex_none()
        .child(inline_icon(IconName::ExternalLink))
        .test_support();
    let there = Button::new(ids::PR_PAGE)
        .label(server)
        .child(sign)
        .word(theme.muted_foreground, cx)
        .flex_none()
        .tooltip(say::pr::open_page(server))
        .mr(-press::PAD)
        .on_click(move |_, _, cx| cx.open_url(&page));
    v_flex()
        .w_full()
        .pt(road::TOP)
        .children(over_the_heading(
            road.filter(|_| !covers_the_files),
            &passage,
            cx,
        ))
        .children(back.map(|back| h_flex().pb(space::S2).child(back)))
        .child(
            h_flex()
                .w_full()
                .min_h(road::HEADING_OF_A_PR)
                .child(heading(words, &passage, cx)),
        )
        .child(
            v_flex()
                .w_full()
                .opacity(heading_comes(&passage))
                .child(
                    div()
                        .type_body()
                        .line_clamp(layout::PR_TITLE_LINES)
                        .child(plain(pr.title.clone().into())),
                )
                .child(
                    h_flex()
                        .w_full()
                        .gap(space::S2)
                        .child(counts(pr, cx))
                        .child(there),
                ),
        )
}

pub(super) fn sheet(
    panel: &Panel,
    session: &TaskSession,
    view: &GitView,
    (pr, foot, road): (&Pr, &Foot, Option<&Road>),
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
        .child(opening(panel, id, (pr, foot, road), covers_the_files, cx))
        .children(is_behind.then(|| newer(newer_there, pr.id.repo.kind.name(), cx)))
        .children(checks::checks(panel, session.id, pr, cx))
        .children(comments::comments(panel, session, pr, cx));
    let scroll = &panel.review.sheet.scroll;
    page::scrolled(ids::PR_SHEET, scroll, body, cx).into_any_element()
}
