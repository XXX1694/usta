use ade_core::forge::PrId;
use ade_core::{AgentKind, SessionId, TaskSession};
use ade_words as say;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::Button;
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, FontWeight, Window};

use super::next::Foot;
use super::steps::Steps;
use crate::cockpit::{Cockpit, GitAction, Heard};
use crate::fault::{Errand, Mend};
use crate::forge::{PrStep, about_conflicts};
use crate::ids;
use crate::panel::Panel;
use crate::session_menu::end_and_put_away;
use crate::shortcuts::FocusComposer;
use crate::words::Words as _;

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
            PrStep::GiveTheComments(count) => say::pr::give_many_to(count, agent),
            PrStep::SeeWhatFailed => say::pr::see_what_failed().to_owned(),
            PrStep::SeeConflicts => say::next::see_conflicts().to_owned(),
            PrStep::RunAgain => say::pr::run_again().to_owned(),
            PrStep::SeeComments => say::pr::see_the_comments().to_owned(),
            PrStep::Merge { .. } => say::panel::merge().to_owned(),
            PrStep::Get => say::acts::get_them().to_owned(),
            PrStep::EndSession => say::commands::end_session().to_owned(),
            PrStep::SignIn => say::pr::sign_in().to_owned(),
            PrStep::SignInAgain => say::pr::sign_in_again().to_owned(),
            PrStep::OpenPage => say::pr::open_page(server),
        }
    }
}

fn called(agent: AgentKind) -> &'static str {
    match agent {
        AgentKind::Codex => say::pr::codex(),
        _ => say::pr::claude(),
    }
}

impl Steps<'_> {
    pub(super) fn pr_step(&self, step: PrStep, foot: &Foot, cx: &Context<Panel>) -> Button {
        let pr = foot.pr.as_ref().map(|pr| pr.id.clone());
        let server = pr.as_ref().map_or("", |pr| pr.repo.kind.name());
        let rests = self.busy || step.rests();
        let leads = self.panel.leads_with_a_step(cx);
        let session = self.session.id;
        let is_given = step.gives() && self.panel.was_given_now(session, cx);
        let label = match is_given {
            true => say::pr::in_the_field().to_owned(),
            false => step.label(server, called(self.session.agent)),
        };
        let button = Button::new(ids::CHANGES_PR).label(label);
        let button = match step {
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
            PrStep::SeeWhatFailed | PrStep::RunAgain => cx.open_url(&page(CHECKS)),
            PrStep::SeeComments => cx.open_url(&page(FILES)),
            PrStep::SeeConflicts => cx.open_url(&page(CONFLICTS)),
            PrStep::Merge { .. } | PrStep::OpenPage => cx.open_url(&page("")),
            PrStep::Get => {
                if let Some(base) = self.base_of_the_pr(session, cx) {
                    self.act(session, GitAction::GetTheBase(base), cx);
                }
            }
            PrStep::EndSession => {
                let cockpit = self.cockpit.clone();
                window.defer(cx, move |window, cx| {
                    end_and_put_away(&cockpit, session, window, cx);
                });
            }
            PrStep::SignIn | PrStep::SignInAgain => {
                let cockpit = self.cockpit.clone();
                window.defer(cx, move |window, cx| {
                    Mend::Run(Errand::SignInToGitHub).run(&cockpit, window, cx);
                });
            }
        }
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
