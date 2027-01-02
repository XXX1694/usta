use ade_core::forge::{Outcome, PrId, PrState};
use ade_core::{AgentKind, SessionId, TaskSession};
use ade_words as say;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::Button;
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, FontWeight, Window};

use super::answers::{Act, Shown};
use super::merging::may_merge_anyway;
use super::next::Foot;
use super::steps::Steps;
use crate::closed::Part;
use crate::cockpit::{Cockpit, GitAction, Heard, PrDeed};
use crate::fault::{Errand, Mend};
use crate::forge::{PrOther, PrStep, about_conflicts, sign_in_beside_its_name};
use crate::panel::Panel;
use crate::session_menu::end_and_put_away;
use crate::shortcuts::FocusComposer;
use crate::status::name_of;
use crate::turning::Deed;
use crate::words::Words as _;
use crate::{fill, ids};

const FILES: &str = "/files";
const CHECKS: &str = "/checks";
const CONFLICTS: &str = "/conflicts";

impl PrStep {
    fn rests(self) -> bool {
        matches!(
            self,
            PrStep::Merge { rests: true } | PrStep::GiveTheLog { rests: true }
        )
    }

    fn gives(self) -> bool {
        matches!(self, PrStep::GiveTheLog { .. } | PrStep::GiveTheComments(_))
    }

    fn label(self, server: &str, agent: &str) -> String {
        match self {
            PrStep::GiveTheLog { .. } => say::pr::give_to(agent),
            PrStep::GiveTheComments(1) => say::pr::give_to(agent),
            PrStep::GiveTheComments(count) => say::pr::give_comments(agent, count),
            PrStep::SeeWhatFailed => say::pr::see_what_failed().to_owned(),
            PrStep::SeeConflicts => say::next::see_conflicts().to_owned(),
            PrStep::RunAgain => say::pr::run_again().to_owned(),
            PrStep::SeeComments => say::pr::see_the_comments().to_owned(),
            PrStep::Merge { .. } => say::panel::merge().to_owned(),
            PrStep::Get => say::acts::get_them().to_owned(),
            PrStep::EndSession => say::commands::end_session().to_owned(),
            PrStep::StopFixing => say::pr::stop_fixing().to_owned(),
            PrStep::SignIn => say::pr::sign_in().to_owned(),
            PrStep::SignInAgain => say::pr::sign_in_again().to_owned(),
            PrStep::OpenPage => say::pr::open_page(server),
        }
    }
}

pub(crate) fn asks_to_resolve(session: Option<&TaskSession>) -> String {
    match session.filter(|session| session.agent != AgentKind::Shell) {
        Some(session) => say::code::give_the_merge(called(session)),
        None => say::next::ask_to_resolve().to_owned(),
    }
}

pub(super) fn called(session: &TaskSession) -> &str {
    match session.agent {
        AgentKind::Acp => name_of(session),
        AgentKind::Codex => say::pr::codex(),
        _ => say::pr::claude(),
    }
}

impl Steps<'_> {
    fn merging_word(&self, leads: bool, cx: &Context<Panel>) -> Button {
        let theme = cx.theme();
        let (ink, ground) = match leads {
            true => (theme.primary_foreground, theme.primary),
            false => (theme.foreground, fill::menu_row(cx)),
        };
        let shown = Shown {
            act: Act::MergePr,
            deed: Deed::MERGE,
            button: Button::new(ids::CHANGES_PR).font_weight(FontWeight::MEDIUM),
            ink,
            ground,
            rests: None,
        };
        self.panel.answering(self.session.id, shown, cx)
    }

    fn ends_the_session(&self, button: Button, cx: &Context<Panel>) -> Button {
        let shown = Shown {
            act: Act::MergePr,
            deed: Deed::MERGE,
            button: button.offered(cx.theme().foreground, cx),
            ink: cx.theme().foreground,
            ground: fill::menu_row(cx),
            rests: Some(say::commands::end_session()),
        };
        self.panel.answering(self.session.id, shown, cx)
    }

    pub(super) fn pr_step(&self, step: PrStep, foot: &Foot, cx: &Context<Panel>) -> Button {
        let pr = foot.pr.as_ref().map(|pr| pr.id.clone());
        let server = pr.as_ref().map_or("", |pr| pr.repo.kind.name());
        let rests = self.busy || step.rests();
        let leads = self.panel.leads_with_a_step(cx);
        let session = self.session.id;
        let is_given = step.gives() && self.panel.was_given_now(session, cx);
        let deed = self.panel.cockpit.read(cx).pr_deed(session);
        let rests = rests || deed.is_some();
        let label = match deed {
            Some(PrDeed::Merging) => say::acts::merging().to_owned(),
            Some(PrDeed::RunningAgain) => say::pr::starting_again().to_owned(),
            Some(PrDeed::Creating) => say::pr::opening().to_owned(),
            None if is_given => say::pr::in_the_field().to_owned(),
            None => match (step, &pr) {
                (PrStep::SignIn, Some(pr)) => sign_in_beside_its_name(&pr.repo, say::pr::sign_in()),
                (PrStep::SignInAgain, Some(pr)) => {
                    sign_in_beside_its_name(&pr.repo, say::pr::sign_in_again())
                }
                _ => step.label(server, called(self.session)),
            },
        };
        if self.panel.is_merging_the_pr(session, cx) {
            return self.merging_word(leads, cx);
        }
        let button = Button::new(ids::CHANGES_PR);
        let button = match step {
            PrStep::EndSession if !rests => self.ends_the_session(button, cx),
            _ => button.label(label),
        };
        let button = match step {
            PrStep::EndSession if !rests => button,
            _ if is_given && !rests => button.offered(cx.theme().foreground, cx),
            _ if step.gives() => button.first(leads, rests, cx),
            PrStep::Merge { .. } => button.first(leads, rests, cx),
            _ if rests => button.commit(true, cx),
            _ => button.offered(cx.theme().foreground, cx),
        };
        button
            .font_weight(FontWeight::MEDIUM)
            .on_click(cx.listener(move |this, _, window, cx| {
                if let Some(pr) = &pr {
                    this.take_the_step(session, pr, step, window, cx);
                }
            }))
    }
}

impl Panel {
    pub(super) fn what_can_be_given(&self, session: &TaskSession, cx: &App) -> Option<PrStep> {
        if session.agent == AgentKind::Shell {
            return None;
        }
        let cockpit = self.cockpit.read(cx);
        let pr = cockpit.pr_of(session.id)?.seen.as_ref()?;
        if pr.failed().next().is_none() {
            let count = cockpit.threads_of(&pr.id).len();
            return (count > 0).then_some(PrStep::GiveTheComments(count));
        }
        let mut logs = pr.failed().filter_map(|check| cockpit.log_of(check.job?));
        let is_reading = logs.any(|log| matches!(log, Heard::Reading));
        match cockpit.log_to_give(pr) {
            Some(_) => Some(PrStep::GiveTheLog { rests: false }),
            None => is_reading.then_some(PrStep::GiveTheLog { rests: true }),
        }
    }

    fn give(
        &mut self,
        session: SessionId,
        step: PrStep,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let seen = self.cockpit.read(cx).pr_of(session);
        let Some(pr) = seen.and_then(|known| known.seen.clone()) else {
            return;
        };
        let gives = |cockpit: &mut Cockpit, cx: &mut Context<Cockpit>| match step {
            PrStep::GiveTheLog { .. } => cockpit.give_the_log(session, &pr, cx),
            _ => cockpit.give_the_comments(session, &pr, None, cx),
        };
        if self.cockpit.update(cx, gives) {
            self.tell_it_was_given(session, cx);
            window.dispatch_action(Box::new(FocusComposer), cx);
        }
    }

    fn take_the_step(
        &mut self,
        session: SessionId,
        pr: &PrId,
        step: PrStep,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let page = |part: &str| format!("{}{part}", pr.page());
        match step {
            PrStep::GiveTheLog { .. } | PrStep::GiveTheComments(_) => {
                self.give(session, step, window, cx);
            }
            PrStep::SeeWhatFailed => cx.open_url(&page(CHECKS)),
            PrStep::RunAgain => {
                self.cockpit
                    .update(cx, |cockpit, cx| cockpit.run_the_checks_again(session, cx));
            }
            PrStep::SeeComments => cx.open_url(&page(FILES)),
            PrStep::SeeConflicts => match self.base_of_the_pr(session, cx) {
                Some(base) if Part::Code.is_open() => {
                    self.act(session, GitAction::MeetTheBase(base), cx);
                }
                _ => cx.open_url(&page(CONFLICTS)),
            },
            PrStep::Merge { .. } => self.ask_to_merge(session, false, window, cx),
            PrStep::OpenPage => cx.open_url(&page("")),
            PrStep::Get => {
                if let Some(base) = self.base_of_the_pr(session, cx) {
                    self.act(session, GitAction::GetTheBase(base), cx);
                }
            }
            PrStep::StopFixing => self
                .cockpit
                .update(cx, |cockpit, _| cockpit.stops_mending(session)),
            PrStep::EndSession => {
                let cockpit = self.cockpit.clone();
                window.defer(cx, move |window, cx| {
                    end_and_put_away(&cockpit, session, window, cx);
                });
            }
            PrStep::SignIn | PrStep::SignInAgain => {
                let (cockpit, repo) = (self.cockpit.clone(), pr.repo.clone());
                window.defer(cx, move |window, cx| {
                    Mend::Run(Errand::SignIn(repo)).run(&cockpit, window, cx);
                });
            }
        }
    }

    pub(super) fn other_things_to_do(&self, session: SessionId, cx: &App) -> Vec<PrOther> {
        let cockpit = self.cockpit.read(cx);
        let seen = cockpit.pr_of(session).and_then(|known| known.seen.as_ref());
        let Some(pr) = seen else {
            return Vec::new();
        };
        let rules = cockpit.rules_of(&pr.id.repo);
        let may_merge = rules.is_some_and(|rules| rules.may_merge);
        let may_run_again = |outcome: &Outcome| {
            matches!(outcome, Outcome::Failed | Outcome::Cancelled) && !pr.is_over()
        };
        let runs_again = pr.checks.iter().any(|it| may_run_again(&it.outcome));
        let has_a_branch = pr.state == PrState::Merged
            && !pr.from_a_fork
            && rules.is_some_and(|rules| rules.may_merge && !rules.deletes_branch)
            && rules.is_some_and(|rules| rules.base != pr.branch)
            && !cockpit.has_dropped_the_branch_of(&pr.id);
        let has_an_issue = pr.state == PrState::Merged && cockpit.issue_is_still_open(session);
        let may_tell = pr.state != PrState::Closed && cockpit.may_write_to_the_issue(session);
        let has_told = cockpit.wrote_to_the_issue_at(session).is_some();
        let all = [
            (may_tell && !has_told, PrOther::WriteToTheIssue),
            (runs_again, PrOther::RunAgain),
            (may_merge && may_merge_anyway(pr), PrOther::MergeAnyway),
            (has_a_branch, PrOther::DeleteTheBranch),
            (has_an_issue, PrOther::CloseTheIssue),
            (may_tell && has_told, PrOther::WriteToTheIssue),
        ];
        let these = all
            .into_iter()
            .filter_map(|(is_so, other)| is_so.then_some(other));
        these.collect()
    }

    pub(super) fn may_not_merge(&self, session: SessionId, cx: &App) -> bool {
        let cockpit = self.cockpit.read(cx);
        let repo = cockpit.pr_of(session).map(|known| &known.repo);
        let rules = repo.and_then(|repo| cockpit.rules_of(repo));
        rules.is_some_and(|rules| !rules.may_merge)
    }

    fn base_of_the_pr(&self, session: SessionId, cx: &App) -> Option<String> {
        let followed = self.cockpit.read(cx).pr_of(session)?;
        followed.seen.as_ref().map(|pr| pr.base.clone())
    }

    pub(super) fn ask_about_the_conflicts(
        &mut self,
        session: SessionId,
        pr: &PrId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(base) = self.base_of_the_pr(session, cx) else {
            return;
        };
        let words = about_conflicts(pr, &base);
        let cockpit = self.cockpit.clone();
        window.defer(cx, move |window, cx| {
            Mend::Ask(session, words).run(&cockpit, window, cx);
        });
    }
}
