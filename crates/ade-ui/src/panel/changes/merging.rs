use ade_core::forge::{Gate, Merging, Outcome, Pr, Stands};
use ade_core::{Lack, SessionId};
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, FocusHandle, KeyDownEvent, Role, SharedString, TestSupportExt,
    Window, div,
};

use super::answers::Act;
use super::before_merging::before_merging;
use super::footer::quiet;
use crate::choice::{Hang, Options, choice};
use crate::cockpit::Cockpit;
use crate::dialogs::{Question, Weight, ask};
use crate::forge::name_of;
use crate::ids;
use crate::motion::now;
use crate::panel::Panel;
use crate::surface::Card as _;
use crate::tokens::{Type, space, waits};
use crate::turning::Deed;
use crate::widgets::plain;
use crate::words::Words as _;

pub(super) struct Asks {
    session: SessionId,
    head: String,
    is_anyway: bool,
    focus: FocusHandle,
}

fn name_of_the_way(way: Merging, base: &str) -> String {
    match way {
        Merging::Squash => say::pr::as_one().to_owned(),
        Merging::Merge => say::pr::with_every().to_owned(),
        Merging::Rebase => say::pr::on_top(base),
    }
}

fn called_there(way: Merging) -> &'static str {
    match way {
        Merging::Squash => "squash",
        Merging::Merge => "merge",
        Merging::Rebase => "rebase",
    }
}

fn is_red(pr: &Pr) -> Option<String> {
    let names: Vec<&str> = pr.failed().map(|check| check.name.as_str()).collect();
    match names.as_slice() {
        [] => None,
        [one] => Some(say::pr::check_is_red(one)),
        many => Some(say::pr::checks_are_red(many.len())),
    }
}

pub(super) fn may_merge_anyway(pr: &Pr) -> bool {
    let is_open = pr.gate == Gate::OpenWithFailures && !pr.is_draft && !pr.is_over();
    let is_still_going = pr.checks.iter().any(|check| check.outcome.is_going());
    let has_a_bad_one = pr
        .checks
        .iter()
        .any(|check| matches!(check.outcome, Outcome::Failed | Outcome::Cancelled));
    is_open && has_a_bad_one && !is_still_going
}

impl Asks {
    fn still_stands(&self, session: SessionId, pr: &Pr) -> bool {
        let is_ready = matches!(
            pr.stands(),
            Stands::Ready {
                may_merge: true,
                ..
            }
        );
        let is_right = match self.is_anyway {
            true => may_merge_anyway(pr),
            false => is_ready,
        };
        self.session == session && self.head == pr.head && is_right
    }
}

impl Panel {
    pub(super) fn ask_to_merge(
        &mut self,
        session: SessionId,
        is_anyway: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let seen = self.cockpit.read(cx).pr_of(session);
        let Some(pr) = seen.and_then(|known| known.seen.as_ref()) else {
            return;
        };
        let (head, repo) = (pr.head.clone(), pr.id.repo.clone());
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.read_the_rules(&repo, true, cx));
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        self.review.asks = Some(Asks {
            session,
            head,
            is_anyway,
            focus,
        });
        cx.notify();
    }

    pub(super) fn drop_a_stale_question(&mut self, session: SessionId, cx: &App) {
        let cockpit = self.cockpit.read(cx);
        let seen = cockpit.pr_of(session).and_then(|known| known.seen.as_ref());
        let stands = |asks: &Asks| seen.is_some_and(|pr| asks.still_stands(session, pr));
        if self.review.asks.as_ref().is_some_and(|asks| !stands(asks)) {
            self.review.asks = None;
        }
    }

    pub(super) fn forgets_the_question(&mut self) {
        self.review.asks = None;
    }

    fn answer_the_merge(&mut self, merges: bool, cx: &mut Context<Self>) {
        let Some(asks) = &self.review.asks else {
            return;
        };
        let cockpit = self.cockpit.read(cx);
        let known = cockpit.pr_of(asks.session).map(|known| &known.repo);
        let way = known.and_then(|repo| cockpit.way_of_merging(repo));
        if merges && way.is_none() {
            return;
        }
        let asks = self.review.asks.take();
        cx.notify();
        let Some((asks, way)) = asks.zip(way).filter(|_| merges) else {
            return;
        };
        let session = asks.session;
        let does = |cockpit: &mut Cockpit, cx: &mut Context<Cockpit>| {
            cockpit.merge_the_pr(session, asks.head, way, cx)
        };
        let told = (Act::MergePr, Deed::MERGE, cx.theme().primary);
        self.act_and_answer(session, told, does, cx);
    }

    pub(super) fn was_just_refused(&self, session: SessionId, cx: &App) -> bool {
        let refusal = self.cockpit.read(cx).refusal_of(session);
        refusal.is_some_and(|it| now(cx).duration_since(it.at) < waits::AFTER_A_REFUSAL)
    }

    pub(super) fn why_it_was_refused(&self, session: SessionId, cx: &App) -> Option<String> {
        let cockpit = self.cockpit.read(cx);
        let id = cockpit.pr_of(session)?.id()?;
        let server = id.repo.kind.name();
        if let Some(why) = cockpit.why_the_branch_stays(&id) {
            return Some(match why {
                Lack::Moved => say::pr::branch_has_newer().to_owned(),
                Lack::NotAllowed(words) | Lack::Said(words) if !words.is_empty() => {
                    say::pr::branch_stays(say::pr::server_said(server, words))
                }
                Lack::Offline => say::pr::branch_stays(say::pr::no_connection(server)),
                _ => say::pr::branch_stays(say::pr::no_answer(server)),
            });
        }
        let refusal = cockpit.refusal_of(session)?;
        Some(match &refusal.why {
            Lack::Moved => say::pr::not_merged(name_of(&id)),
            Lack::NotAllowed(words) | Lack::Said(words) if !words.is_empty() => {
                say::pr::server_said(server, words)
            }
            Lack::Offline => say::pr::no_connection(server),
            Lack::NoSignIn => say::pr::not_signed_in(server),
            Lack::SignInExpired => say::pr::sign_in_expired(server),
            _ => say::pr::no_answer(server),
        })
    }

    pub(super) fn ask_to_close_the_issue(
        &mut self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(link) = self.cockpit.read(cx).issue_of(session).cloned() else {
            return;
        };
        let server = link.id.repo.kind.name();
        let question = Question {
            title: say::issue::close_there(link.id.number, server).into(),
            note: link.title.clone().into(),
            answer: say::issue::closes(),
            weight: Weight::Bright,
        };
        let cockpit = self.cockpit.clone();
        ask(question, window, cx, move |_, cx| {
            cockpit.update(cx, |cockpit, cx| cockpit.close_the_issue(session, cx));
        });
    }

    pub(super) fn ask_to_delete_the_branch(
        &mut self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let seen = self.cockpit.read(cx).pr_of(session);
        let Some(pr) = seen.and_then(|known| known.seen.as_ref()) else {
            return;
        };
        let server = pr.id.repo.kind.name();
        let question = Question {
            title: say::pr::delete_the_branch_there(&pr.branch, server).into(),
            note: say::pr::commits_stay().into(),
            answer: say::pr::deletes_the_branch(),
            weight: Weight::Destructive,
        };
        let cockpit = self.cockpit.clone();
        ask(question, window, cx, move |_, cx| {
            cockpit.update(cx, |cockpit, cx| cockpit.delete_the_branch(session, cx));
        });
    }
}

fn the_way(panel: &Panel, pr: &Pr, cx: &Context<Panel>) -> Option<AnyElement> {
    let cockpit = panel.cockpit.read(cx);
    let repo = &pr.id.repo;
    let (rules, way) = (cockpit.rules_of(repo)?, cockpit.way_of_merging(repo)?);
    let there = quiet(called_there(way), cx);
    let row = h_flex().gap(space::S2).type_body();
    if rules.ways.len() < 2 {
        let named = plain(name_of_the_way(way, &pr.base).into());
        return Some(row.child(named).child(there).into_any_element());
    }
    let options = Options::named(way, &rules.ways, |way| name_of_the_way(way, &pr.base));
    let (chooses, repo) = (panel.cockpit.clone(), repo.clone());
    let pick = move |way: Merging, cx: &mut App| {
        chooses.update(cx, |cockpit, cx| cockpit.choose_the_way(&repo, way, cx));
    };
    let picks = choice(ids::PR_WAY, Hang::Start, options, pick, cx);
    Some(row.child(picks).child(there).into_any_element())
}

pub(super) fn question(
    panel: &Panel,
    session: SessionId,
    pr: &Pr,
    cx: &Context<Panel>,
) -> Option<AnyElement> {
    let asks = panel.review.asks.as_ref();
    let asks = asks.filter(|asks| asks.still_stands(session, pr))?;
    let is_anyway = asks.is_anyway;
    let theme = cx.theme();
    let title = say::pr::merge_asks(name_of(&pr.id), &pr.base);
    let what = format!(
        "{}, +{} −{}",
        say::next::files(pr.files),
        pr.added,
        pr.removed
    );
    let what = format!("{}, {what}", say::pr::commits(pr.commit_count));
    let red = is_anyway.then(|| is_red(pr)).flatten();
    let merges = Button::new(ids::PR_MERGES)
        .on_click(cx.listener(|this, _, _, cx| this.answer_the_merge(true, cx)));
    let is_known = panel.cockpit.read(cx).way_of_merging(&pr.id.repo).is_some();
    let merges = match (is_anyway, is_known) {
        (true, true) => merges
            .label(say::pr::merges_anyway())
            .offered(theme.foreground, cx),
        (true, false) => merges.label(say::pr::merges_anyway()).commit(true, cx),
        (false, _) => {
            let leads = panel.leads_with_a_step(cx);
            let merges = merges.label(say::acts::merge());
            merges.first(leads, !is_known, cx)
        }
    };
    let cancels = Button::new(ids::PR_MERGES_NOT)
        .label(say::common::cancel())
        .word(theme.foreground, cx)
        .on_click(cx.listener(|this, _, _, cx| this.answer_the_merge(false, cx)));
    let card = v_flex()
        .id(ids::PR_MERGE_ASKS)
        .role(Role::Group)
        .aria_label(SharedString::from(title.clone()))
        .track_focus(&asks.focus)
        .on_key_down(cx.listener(move |this, event: &KeyDownEvent, _, cx| {
            match event.keystroke.key.as_str() {
                "enter" => this.answer_the_merge(!is_anyway, cx),
                "escape" => this.answer_the_merge(false, cx),
                _ => return,
            }
            cx.stop_propagation();
        }))
        .w_full()
        .gap(space::S2)
        .card(cx)
        .children(red.map(|red| div().type_body().child(plain(red.into()))))
        .child(div().type_title().child(plain(title.into())))
        .child(quiet(what, cx))
        .children(before_merging(panel, session, pr, cx))
        .children(the_way(panel, pr, cx))
        .child(
            h_flex()
                .pt(space::S2)
                .gap(space::S3)
                .child(merges)
                .child(cancels),
        )
        .test_support();
    let around = div().flex_none().w_full().px(space::S5).pb(space::S5);
    Some(around.child(card).into_any_element())
}
