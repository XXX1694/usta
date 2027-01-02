use ade_core::forge::PrState;
use ade_core::{AgentStatus, DiffStat, SessionId, TaskSession, time};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Focusable as _, Hsla, Pixels, Role, SharedString,
    TestSupportExt, Window, div,
};

use super::aside::set_aside;
use super::enter::needed;
use super::message::{message, offers_the_request};
use super::next::Foot;
use super::road::Road;
use super::sheet::{offers_to_run_again, tells_it_all};
use super::steps::Steps;
use super::stopping::{may_be_stopped, waits_for_the_server};
use super::taking::brings_it_in;
use super::unsaved::before_it_goes;
use crate::closed::Part;
use crate::cockpit::GitView;
use crate::focus::Keyboard as _;
use crate::forge::{PrLine, sign as sign_of};
use crate::panel::Panel;
use crate::surface::Foot as _;
use crate::tokens::{Type, press, size, space};
use crate::widgets::{inline_icon, plain};
use crate::words::Words as _;
use crate::{figures, fill, ids};

fn frame(cx: &App) -> Div {
    v_flex()
        .flex_none()
        .px(space::S5)
        .bg(cx.theme().background)
        .at_the_foot()
        .border_t_1()
        .border_color(cx.theme().border)
}

pub(super) fn quiet(text: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .child(plain(text.into()))
}

fn summary(session: SessionId, stat: DiffStat, seen: usize, cx: &App) -> Div {
    let viewed = (seen > 0).then(|| say::panel::viewed_of(seen, stat.files));
    h_flex()
        .h(size::SUBBAR)
        .gap(space::S3)
        .when(stat.files > 0, |row| {
            row.children(viewed.map(|said| quiet(said, cx).flex_none()))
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
        self.leads(cx) && (self.review.writes || self.commit_message(cx).is_some())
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
        self.review.index.sees(window);
        let field = self.review.message.focus_handle(cx);
        self.review.writes = field.is_focused(window);
    }
}

fn told(foot: &Foot, pr: &PrLine, is_marked: bool, cx: &App) -> Div {
    let is_dim = pr.is_dim();
    let sign = pr.sign.filter(|_| !is_marked);
    let line = div()
        .id(ids::CHANGES_REVIEW)
        .aria_label(SharedString::from(foot.line.clone()))
        .min_w_0()
        .truncate()
        .type_body()
        .when(is_dim, |line| line.text_color(cx.theme().muted_foreground))
        .child(plain(foot.line.clone().into()))
        .test_support();
    h_flex()
        .min_w_0()
        .flex_1()
        .gap(space::S2)
        .children(sign.map(|kind| sign_of(kind, is_dim, cx)))
        .child(line)
        .children(
            pr.as_of
                .clone()
                .map(|as_of| quiet(as_of, cx).flex_none().ml_auto()),
        )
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
    Some(line.pt(space::S3).test_support())
}

fn named(message: String) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .truncate()
        .type_body()
        .child(SharedString::from(message))
}

impl Panel {
    pub(super) fn foot_of(&self, session: &TaskSession, view: &GitView, cx: &App) -> Foot {
        let cockpit = self.cockpit.read(cx);
        let foot = Foot::of(
            view,
            cockpit.can_merge_slot(session.id),
            cockpit.someone_works_beside(session),
        );
        let foot = match cockpit.has_new_commits(session) {
            true => foot,
            false => foot.when_nothing_was_done(view),
        };
        let pr = cockpit.pr_of(session.id).filter(|_| Part::Links.is_open());
        let now = time::now();
        let mending = cockpit.mending_of(session.id).map(|mending| &**mending);
        let pr = pr.and_then(|pr| Some(PrLine::of(pr, now)?.mended_by(mending, now)));
        let way_in = view.repo.as_ref().and_then(|repo| cockpit.way_in_to(repo));
        let foot = foot.with(pr, view).also(
            self.other_things_to_do(session.id, cx),
            self.may_not_merge(session.id, cx),
        );
        let foot = foot.through(way_in.filter(|_| Part::Links.is_open()), view);
        let Some(sheet) = self.sheet_of(session.id, view, cx) else {
            return foot;
        };
        let pr = sheet.seen.as_ref();
        let runs = pr.is_some_and(|pr| offers_to_run_again(self, session.id, pr, cx));
        foot.on_the_sheet(self.what_can_be_given(session, cx))
            .without_what_stands_there(runs)
    }
}

impl Panel {
    fn pr_in_the_foot<'a>(
        &self,
        session: SessionId,
        view: &GitView,
        foot: &'a Foot,
        cx: &App,
    ) -> Option<&'a PrLine> {
        let pr = foot.pr.as_ref().filter(|pr| !pr.is_merged())?;
        let sheet = self.sheet_of(session, view, cx)?;
        let is_told = sheet.seen.as_ref().is_some_and(|pr| tells_it_all(pr, foot));
        (!is_told).then_some(pr)
    }

    pub(super) fn has_dots_in_the_foot(&self, view: &GitView, foot: &Foot, cx: &App) -> bool {
        let offers = !foot.others.is_empty() || self.columns_on_offer(view, cx).is_some();
        foot.next.is_some() && offers
    }

    pub(super) fn has_words_in_the_foot(
        &self,
        session: SessionId,
        view: &GitView,
        foot: &Foot,
        cx: &App,
    ) -> bool {
        !view.files.is_empty()
            || self.message_on_its_way(session, cx).is_some()
            || self.pr_in_the_foot(session, view, foot, cx).is_some()
            || (foot.next.is_none() && !foot.others.is_empty())
    }
}

fn first_row(
    steps: &Steps<'_>,
    (foot, road): (&Foot, Option<&Road>),
    cx: &Context<Panel>,
) -> Option<Div> {
    let (panel, session, view) = (steps.panel, steps.session, steps.view);
    let edge = panel.review.words.leaves(cx);
    let room = size::SUBBAR.px() * edge.opened;
    if room <= Pixels::ZERO {
        return None;
    }
    let is_marked = road.is_some_and(|road| road.needs_you);
    let others = foot.next.is_none().then(|| steps.others(foot, cx));
    let others = others.flatten();
    let row = h_flex().w_full().min_h(size::SUBBAR).gap(space::S3);
    let row = if let Some(message) = panel.message_on_its_way(session.id, cx) {
        row.child(named(message)).children(others)
    } else if !view.files.is_empty() {
        row.child(message(panel, cx)).children(others)
    } else if let Some(pr) = panel.pr_in_the_foot(session.id, view, foot, cx) {
        row.child(told(foot, pr, is_marked, cx)).children(others)
    } else if foot.only_tells() {
        let line = quiet(foot.line.clone(), cx).flex_1().min_w_0().truncate();
        row.child(line).children(others)
    } else {
        row.children(others.map(|others| div().ml(-press::PAD).child(others)))
    };
    let clip = div().flex_none().w_full();
    let clip = clip.when(edge.opened < 1., |clip| clip.h(room).overflow_hidden());
    Some(clip.child(row.opacity(edge.words)))
}

fn buttons(steps: &Steps<'_>, foot: &Foot, cx: &Context<Panel>) -> Option<Div> {
    let edge = steps.panel.review.presses.leaves(cx);
    let natural = space::S3 + size::ROW_XL + space::S5;
    let press = steps.next(foot, cx);
    let others = press.is_some().then(|| steps.others(foot, cx)).flatten();
    let press = press.map(|press| press.flex_1().min_w_0().h(size::ROW_XL));
    let dots = steps.panel.review.dots.edge(cx);
    let lane = (press::DOTS - space::GLYPH + space::S2) * dots.opened;
    let others = others.map(|others| {
        let place = h_flex().absolute().top_0().h_full();
        place.right(-space::GLYPH).child(others)
    });
    let lane = h_flex()
        .relative()
        .flex_none()
        .h(size::ROW_XL)
        .w(lane)
        .children(others);
    let body = h_flex()
        .absolute()
        .bottom_0()
        .left_0()
        .right_0()
        .h(natural)
        .pt(space::S3)
        .pb(space::S5)
        .opacity(edge.words)
        .children(press)
        .child(lane);
    let room = div().relative().flex_none().w_full().overflow_hidden();
    (edge.opened > 0.0).then(|| room.h(natural * edge.opened).child(body))
}

pub(super) fn footer(
    steps: &Steps<'_>,
    (foot, road): (&Foot, Option<&Road>),
    cx: &Context<Panel>,
) -> Option<Div> {
    let (panel, session) = (steps.panel, steps.session);
    let refused = panel.why_it_was_refused(session.id, cx);
    let issue = told_of_the_issue(panel, session.id, cx);
    let over = over(foot, session.id, cx);
    let under = under(foot, (refused, issue), cx);
    let needs = foot.needs.as_ref().map(|needs| needed(needs, cx));
    let row = first_row(steps, (foot, road), cx);
    let request = offers_the_request(panel, session.id, steps.view, cx);
    let buttons = buttons(steps, foot, cx);
    let taking = brings_it_in(panel, session.id, cx);
    let stopping = may_be_stopped(panel, session.id, cx);
    let waits = waits_for_the_server(panel, session.id, steps.view, cx);
    let has_words = over.is_some() || under.is_some() || row.is_some() || needs.is_some();
    let is_there = has_words || buttons.is_some() || taking.is_some() || stopping.is_some();
    is_there.then(|| {
        frame(cx)
            .children(over)
            .children(under)
            .children(needs)
            .children(row)
            .children(request)
            .children(set_aside(session.id, steps.view, cx))
            .children(before_it_goes(panel, session.id, foot, cx))
            .children(taking)
            .children(stopping)
            .children(waits)
            .children(buttons)
    })
}
