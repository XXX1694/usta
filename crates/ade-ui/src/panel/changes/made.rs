use ade_core::TaskSession;
use ade_git::Made;
use ade_words as say;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Div, Role, SharedString, TestSupportExt, div};

use super::footer::quiet;
use super::next::{Foot, Next};
use super::road::{Road, Stop};
use super::top::{Heading, heading, heading_comes, over_the_heading, proof, rest_comes};
use crate::cockpit::GitView;
use crate::focus::Keyboard as _;
use crate::panel::Panel;
use crate::tokens::{Type, radius, road, size, space};
use crate::widgets::{mono, plain};
use crate::{figures, fill, ids, page};

fn commits(view: &GitView) -> usize {
    let sent = view.snapshot.ahead as usize;
    match view.is_on_a_copy_of_its_own() && sent > 0 {
        true => sent,
        false => (view.unmerged as usize).max(view.made.len()),
    }
}

fn words(view: &GitView, foot: &Foot, road: &Road, is_anothers: bool) -> String {
    let made = || match commits(view) {
        1 => say::road::committed().to_owned(),
        many => say::road::commits_made(many),
    };
    match road.stop() {
        _ if foot.pr.is_some() || foot.next == Some(Next::Get) => foot.line.clone(),
        _ if is_anothers => foot.line.clone(),
        Some(Stop::Pr) => say::acts::pushed().to_owned(),
        Some(_) => made(),
        None if road.is_a_line() => say::acts::pushed().to_owned(),
        None => made(),
    }
}

fn explains(view: &GitView, foot: &Foot, road: &Road) -> Option<String> {
    let is_told = foot.pr.is_some() || foot.next == Some(Next::Get);
    match (road.stop(), view.made.as_slice()) {
        _ if is_told => None,
        (Some(Stop::Pr | Stop::Merged), _) => Some(foot.line.clone()),
        (_, [only]) => Some(say::next::files(only.files as usize)),
        _ => None,
    }
}

fn row(session: &TaskSession, made: &Made, cx: &Context<Panel>) -> AnyElement {
    let theme = cx.theme();
    let (project, id) = (session.project_id, made.id);
    let hover = fill::hover(cx);
    let short = id.short();
    h_flex()
        .id(ids::commit_made(&short))
        .role(Role::Button)
        .aria_label(SharedString::from(made.subject.clone()))
        .min_h(size::CHECK)
        .mx(-space::S2)
        .px(space::S2)
        .gap(space::S3)
        .rounded(radius::MD)
        .hover(move |row| row.bg(hover))
        .keyboard_stop(cx)
        .on_click(cx.listener(move |this, _, _, cx| {
            if let Some(project) = project {
                this.cockpit
                    .update(cx, |cockpit, cx| cockpit.read_commit(project, id, cx));
            }
        }))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .type_body()
                .child(plain(made.subject.clone().into())),
        )
        .child(
            mono(short, cx)
                .flex_none()
                .text_color(theme.muted_foreground),
        )
        .test_support()
        .into_any_element()
}

fn sum(made: &[Made], session: &TaskSession, cx: &App) -> Div {
    let count = |of: fn(&Made) -> u32| made.iter().map(of).fold(0u32, u32::saturating_add);
    let id = ids::changed_figures(session.id);
    figures::stat(
        &id,
        count(|made| made.added),
        count(|made| made.removed),
        cx,
    )
}

pub(super) fn made(
    panel: &Panel,
    session: &TaskSession,
    view: &GitView,
    (foot, road): (&Foot, &Road),
    cx: &Context<Panel>,
) -> AnyElement {
    let passage = panel.review.road.passage(cx);
    let cockpit = panel.cockpit.read(cx);
    let is_anothers = cockpit.were_made_by_another(session, &view.made);
    let words = Heading {
        id: ids::CHANGES_REVIEW.into(),
        words: words(view, foot, road, is_anothers),
        told: foot.line.clone(),
        is_the_end: false,
        figures: Some(sum(&view.made, session, cx)),
    };
    let left = commits(view).saturating_sub(view.made.len());
    let has_more = left > 0 && !view.made.is_empty();
    let evidence = cockpit.evidence_of(session);
    let proven = evidence.zip(cockpit.proven_from(session, view));
    let after_it = proven.as_ref().map_or(0, |(_, from)| *from);
    let (after_it, under_it) = view.made.split_at(after_it);
    let rows = |made: &[Made]| {
        let rows = made.iter().map(|made| row(session, made, cx));
        let rows = rows.collect::<Vec<_>>();
        v_flex().w_full().pt(space::S4).children(rows)
    };
    let rest = v_flex()
        .w_full()
        .opacity(rest_comes(&passage))
        .children((!after_it.is_empty()).then(|| rows(after_it)))
        .children(proven.map(|(evidence, _)| proof(evidence, cx)))
        .child(
            rows(under_it)
                .children(has_more.then(|| quiet(say::home::more(left), cx).pt(space::S1))),
        );
    let body = v_flex()
        .id(ids::CHANGES_MADE)
        .w_full()
        .px(space::S5)
        .pt(road::TOP)
        .pb(space::S5)
        .children(over_the_heading(Some(road), &passage, cx))
        .child(heading(words, &passage, cx))
        .children(explains(view, foot, road).map(|told| {
            quiet(told, cx)
                .pt(road::UNDER_THE_HEADING)
                .opacity(heading_comes(&passage))
        }))
        .child(rest)
        .test_support();
    page::scrolled(ids::CHANGES_PAGE, &panel.review.page, body, cx).into_any_element()
}
