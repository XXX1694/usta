use ade_core::SessionId;
use ade_core::forge::PrId;
use ade_words as say;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, FontWeight, Window};

use super::next::Foot;
use super::steps::Steps;
use crate::fault::{Errand, Mend};
use crate::forge::PrStep;
use crate::panel::Panel;
use crate::session_menu::end_and_put_away;
use crate::words::Words as _;
use crate::{cockpit::GitAction, ids};

const FILES: &str = "/files";
const CHECKS: &str = "/checks";
const CONFLICTS: &str = "/conflicts";

impl PrStep {
    fn label(self, server: &str) -> String {
        match self {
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

impl Steps<'_> {
    pub(super) fn pr_step(&self, step: PrStep, foot: &Foot, cx: &Context<Panel>) -> Button {
        let pr = foot.pr.as_ref().map(|pr| pr.id.clone());
        let server = pr.as_ref().map_or("", |pr| pr.repo.kind.name());
        let rests = self.busy || step == PrStep::Merge { rests: true };
        let leads = matches!(step, PrStep::Merge { .. }) && self.is_free();
        let button = Button::new(ids::CHANGES_PR).label(step.label(server));
        let button = match rests || leads {
            true => button.commit(rests, cx),
            false => button.offered(cx.theme().foreground, cx),
        };
        let session = self.session.id;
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
        let words = format!(
            "PR {} conflicts with {base}. Fetch origin, merge origin/{base} into this branch, \
             resolve the conflicts, then commit and push.",
            pr.number
        );
        let cockpit = self.cockpit.clone();
        window.defer(cx, move |window, cx| {
            Mend::Ask(session, words).run(&cockpit, window, cx);
        });
    }
}
