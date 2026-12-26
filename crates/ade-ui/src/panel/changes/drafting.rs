use ade_core::{Lack, SessionId};
use ade_forge::Draft;
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::input::{InputState, TextareaState};
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{ActiveTheme, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, ElementId, Entity, Focusable as _, FontWeight, ScrollHandle,
    SharedString, TestSupportExt, Window, div,
};

use super::footer::quiet;
use super::road::Road;
use super::top::{Heading, heading, over_the_heading};
use crate::choice::{Hang, Options, choice};
use crate::cockpit::{Cockpit, Drafted, Drafting, GitAction, PrDeed, holds_a_key, issue_closed_by};
use crate::folio::{blank, lines};
use crate::panel::Panel;
use crate::publish::{self, Sends};
use crate::theme::layout;
use crate::tokens::{Type, press, road, space};
use crate::words::Words as _;
use crate::{ids, page};

pub(super) struct Form {
    drafted: Drafted,
    title: Entity<InputState>,
    body: Entity<TextareaState>,
    is_shown: bool,
    scroll: ScrollHandle,
}

impl Form {
    fn new(drafted: Drafted, window: &mut Window, cx: &mut Context<Panel>) -> Self {
        let (name, words) = (drafted.draft.title.clone(), drafted.draft.body.clone());
        let title = cx.new(|cx| InputState::new(window, cx).default_value(name));
        let body = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(layout::PR_LEAST_LINES, layout::PR_MOST_LINES)
                .placeholder(say::pr::its_words())
                .default_value(words)
        });
        cx.observe(&title, |_, _, cx| cx.notify()).detach();
        cx.observe(&body, |_, _, cx| cx.notify()).detach();
        Self {
            drafted,
            title,
            body,
            is_shown: true,
            scroll: ScrollHandle::new(),
        }
    }

    fn written(&self, cx: &App) -> Drafted {
        let draft = Draft {
            title: self.title.read(cx).value().trim().to_owned(),
            body: self.body.read(cx).value().to_string(),
            ..self.drafted.draft.clone()
        };
        Drafted {
            draft,
            ..self.drafted.clone()
        }
    }
}

impl Panel {
    pub(super) fn shown_form(&self, session: SessionId) -> Option<&Form> {
        let form = self.review.forms.get(&session)?;
        form.is_shown.then_some(form)
    }

    pub(crate) fn draft_a_pr(
        &mut self,
        session: SessionId,
        sends: Sends,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(form) = self.review.forms.get_mut(&session) {
            form.is_shown = true;
            form.title.focus_handle(cx).focus(window, cx);
            cx.notify();
            return;
        }
        let drafts =
            |cockpit: &mut Cockpit, cx: &mut Context<Cockpit>| cockpit.drafts_a_pr(session, cx);
        let drafted = self.cockpit.update(cx, drafts);
        cx.spawn_in(window, async move |this, cx| {
            let drafted = drafted.await;
            this.update_in(cx, |this, window, cx| match drafted {
                Drafting::Here(drafted) => {
                    let form = Form::new(*drafted, window, cx);
                    form.title.focus_handle(cx).focus(window, cx);
                    this.review.forms.insert(session, form);
                    cx.notify();
                }
                Drafting::Needs(repo, way) => {
                    let learns = |cockpit: &mut Cockpit, cx: &mut Context<Cockpit>| {
                        cockpit.read_the_rules(&repo, true, cx);
                    };
                    this.cockpit.update(cx, learns);
                    this.goes_in(way, repo, window, cx);
                }
                Drafting::OnThePage => {
                    this.open_the_page_instead(session, sends, window, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    fn open_the_page_instead(
        &mut self,
        session: SessionId,
        sends: Sends,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let panel = cx.weak_entity();
        window.defer(cx, move |window, cx| {
            publish::confirm(&sends, GitAction::OpenPr, window, cx, move |action, cx| {
                panel
                    .update(cx, |panel, cx| {
                        panel.publish_the_branch(session, action, cx)
                    })
                    .ok();
            });
        });
    }

    pub(super) fn put_the_form_away(&mut self, session: SessionId, cx: &mut Context<Self>) {
        if let Some(form) = self.review.forms.get_mut(&session) {
            form.is_shown = false;
            cx.notify();
        }
    }

    pub(super) fn send_the_form(&mut self, session: SessionId, cx: &mut Context<Self>) {
        let Some(form) = self.shown_form(session) else {
            return;
        };
        let written = form.written(cx);
        if written.draft.title.is_empty() {
            return;
        }
        let creates = |cockpit: &mut Cockpit, cx: &mut Context<Cockpit>| {
            cockpit.create_the_pr(session, written, cx)
        };
        self.cockpit.update(cx, creates);
    }
}

fn why_not(panel: &Panel, session: SessionId, server: &str, cx: &App) -> Option<String> {
    Some(match panel.cockpit.read(cx).why_no_pr_was_made(session)? {
        Lack::NotAllowed(words) | Lack::Said(words) if !words.is_empty() => {
            say::pr::server_said(server, words)
        }
        Lack::NoSignIn => say::pr::not_signed_in(server),
        Lack::SignInExpired => say::pr::sign_in_expired(server),
        Lack::Offline => say::pr::no_connection(server),
        Lack::Moved => say::pr::branch_not_sent().to_owned(),
        _ => say::pr::no_answer(server),
    })
}

pub(super) fn form(
    panel: &Panel,
    session: SessionId,
    (form, road): (&Form, Option<&Road>),
    cx: &Context<Panel>,
) -> AnyElement {
    let theme = cx.theme();
    let passage = panel.review.road.passage(cx);
    let words = Heading {
        id: ids::PR_HEADING.into(),
        words: say::pr::new().to_owned(),
        told: say::pr::new().to_owned(),
        is_the_end: false,
        figures: None,
    };
    let server = form.drafted.repo.kind.name();
    let base = form.drafted.draft.base.clone();
    let bases = form.drafted.bases.clone();
    let at = bases.iter().position(|known| *known == base);
    let places: Vec<usize> = (0..bases.len()).collect();
    let picks = cx.weak_entity();
    let into: AnyElement = match places.len() {
        0 | 1 => div().child(SharedString::from(base)).into_any_element(),
        _ => choice(
            ids::PR_BASE,
            Hang::Start,
            Options::named(at.unwrap_or_default(), &places, |at| bases[at].clone()),
            move |at: usize, cx: &mut App| {
                let sets = |panel: &mut Panel, cx: &mut Context<Panel>| {
                    if let Some(form) = panel.review.forms.get_mut(&session) {
                        let base = form.drafted.bases.get(at).cloned();
                        form.drafted.draft.base = base.unwrap_or_default();
                        cx.notify();
                    }
                };
                picks.update(cx, sets).ok();
            },
            cx,
        )
        .into_any_element(),
    };
    let id = ids::PR_AS_A_DRAFT;
    let switch = Switch::new(ElementId::from((ElementId::from(id), "switch")))
        .accessibility_label(say::pr::as_a_draft())
        .checked(form.drafted.draft.is_draft)
        .small()
        .on_click(cx.listener(move |this, wanted: &bool, _, cx| {
            if let Some(form) = this.review.forms.get_mut(&session) {
                form.drafted.draft.is_draft = *wanted;
                cx.notify();
            }
        }));
    let draft = form.written(cx).draft;
    let has_a_key = holds_a_key(&draft, &form.drafted.secrets);
    let closes = issue_closed_by(&draft.body);
    let usual = form
        .drafted
        .bases
        .first()
        .filter(|usual| **usual != draft.base);
    let only_from = usual.filter(|_| closes.is_some());
    let only_from = only_from.map(|usual| say::issue::only_from(server, usual));
    let refused = why_not(panel, session, server, cx);
    let body = v_flex()
        .w_full()
        .pb(space::S5)
        .gap(space::S3)
        .child(
            h_flex()
                .w_full()
                .gap(space::S3)
                .child(heading(words, &passage, cx))
                .child(
                    Button::new(ids::PR_FORM_CLOSE)
                        .label(say::common::cancel())
                        .word(theme.muted_foreground, cx)
                        .mr(-press::PAD)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.put_the_form_away(session, cx);
                        })),
                ),
        )
        .child(blank(ids::PR_TITLE, &form.title).named(say::pr::its_name()))
        .child(lines(ids::PR_BODY, &form.body, say::pr::its_words()))
        .child(
            h_flex()
                .gap(space::S3)
                .type_body()
                .child(quiet(say::pr::into_branch(), cx))
                .child(into)
                .child(quiet(form.drafted.repo.path.clone(), cx).truncate()),
        )
        .child(
            h_flex()
                .gap(space::S3)
                .type_body()
                .child(div().id(id).child(switch).test_support())
                .child(say::pr::as_a_draft()),
        )
        .children(closes.map(|number| quiet(say::issue::will_close(number), cx)))
        .children(only_from.map(|told| quiet(told, cx)))
        .children(has_a_key.then(|| quiet(say::pr::looks_like_a_key(), cx)))
        .children(refused.map(|refused| quiet(refused, cx)));
    let body = v_flex()
        .w_full()
        .px(space::S5)
        .pt(road::TOP)
        .children(over_the_heading(road, &passage, cx))
        .child(body);
    page::scrolled(ids::PR_FORM, &form.scroll, body, cx).into_any_element()
}

pub(super) fn sends(
    panel: &Panel,
    session: SessionId,
    form: &Form,
    leads: bool,
    cx: &Context<Panel>,
) -> Button {
    let draft = form.written(cx).draft;
    let is_going = panel.cockpit.read(cx).pr_deed(session) == Some(PrDeed::Creating);
    let has_a_key = holds_a_key(&draft, &form.drafted.secrets);
    let label = match (is_going, has_a_key) {
        (true, _) => say::pr::opening(),
        (_, true) => say::pr::open_anyway(),
        _ => say::acts::open_pr(),
    };
    let rests = is_going || draft.title.is_empty();
    let button = Button::new(ids::CHANGES_OPEN_PR).label(label);
    button
        .first(leads && !has_a_key, rests, cx)
        .font_weight(FontWeight::MEDIUM)
        .on_click(cx.listener(move |this, _, _, cx| this.send_the_form(session, cx)))
}
