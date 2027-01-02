use ade_core::{Cause, Limit, ModelChoice, SessionId};
use ade_words as say;
use gpui_kit::{App, AppContext as _, ClipboardItem, Context, Focusable as _, Window};

use crate::cockpit::{Going, PanelTab};
use crate::session::SessionView;
use crate::session::slash::{COMMANDS, model_command};
use crate::shortcuts::NewSession;
use crate::toasts::{self, Toast};
use crate::trouble::report::{Versions, report};
use crate::trouble::{Act, GO_ON};

const COPIED_KEY: &str = "details-copied";

impl SessionView {
    pub(super) fn act(
        &mut self,
        id: SessionId,
        act: Act,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let cockpit = self.cockpit.clone();
        match act {
            Act::GoOn => self.go_on(id, window, cx),
            Act::Resume | Act::StartAgain => {
                cockpit.update(cx, |cockpit, cx| cockpit.start_over(id, window, cx));
                self.focus_composer(window, cx);
            }
            Act::SignIn => {
                cockpit.update(cx, |cockpit, cx| cockpit.sign_in_for(id, window, cx));
            }
            Act::Install => {
                cockpit.update(cx, |cockpit, cx| cockpit.install_for(id, window, cx));
            }
            Act::InstallHooks => {
                let project = cockpit
                    .read(cx)
                    .state()
                    .session(id)
                    .and_then(|session| session.project_id);
                if let Some(project) = project {
                    cockpit.update(cx, |cockpit, cx| cockpit.install_hooks(project, cx));
                }
            }
            Act::PickModel => {}
            Act::Compact => {
                self.run_command(COMMANDS[0].text, cx);
            }
            Act::EditMessage => {
                self.brings_the_sent_one_back(window, cx);
                self.focus_composer(window, cx);
            }
            Act::SendAgain => {
                cockpit.update(cx, |cockpit, cx| cockpit.send_again(id, cx));
            }
            Act::ShowTerminal => {
                cockpit.update(cx, |cockpit, cx| cockpit.show_agent_terminal(window, cx));
            }
            Act::AnswerThere => {
                cockpit.update(cx, |cockpit, cx| cockpit.answer_in_terminal(window, cx));
            }
            Act::OpenShell => {
                cockpit.update(cx, |cockpit, cx| cockpit.new_terminal(window, cx));
            }
            Act::OpenTheGuest => {
                cockpit.update(cx, |cockpit, cx| cockpit.open_the_guest(id, window, cx));
            }
            Act::SeeChanges => {
                cockpit.update(cx, |cockpit, cx| {
                    cockpit.pick_panel(PanelTab::Changes, window, cx);
                });
            }
            Act::NewSession => window.dispatch_action(Box::new(NewSession), cx),
            Act::OpenPage(page) => cx.open_url(page),
            Act::Repair(_) => {
                let view = cockpit.read(cx);
                let session = view.state().session(id);
                let Some(project) = session.and_then(|session| session.project_id) else {
                    return;
                };
                match view.fault_of_project(project).and_then(|fault| fault.main) {
                    Some(mend) => mend.run(&cockpit, window, cx),
                    None => cockpit.update(cx, |cockpit, cx| cockpit.open_project(project, cx)),
                }
            }
        }
        cx.notify();
    }

    pub(in crate::session) fn resume(
        &mut self,
        id: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.cockpit.update(cx, |cockpit, cx| {
            cockpit.resume_session(id, window, cx) || cockpit.start_over(id, window, cx)
        });
    }

    pub(in crate::session) fn follow_the_agent(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let gives_back = self.cockpit.update(cx, |cockpit, cx| {
            cockpit.restart_the_signed_in(window, cx);
            cockpit.hands_back_the_keyboard(window, cx)
        });
        if gives_back || self.nobody_has_the_keyboard(window, cx) {
            self.composer.focus_handle(cx).focus(window, cx);
        }
        self.note_the_keyboard(window, cx);
        self.take_back_unsent(window, cx);
        self.forget_what_went_on(cx);
    }

    fn nobody_has_the_keyboard(&mut self, window: &Window, cx: &App) -> bool {
        let view = self.cockpit.read(cx);
        let shown = view.shown_session();
        let has_come = std::mem::replace(&mut self.notice.in_view, shown) != shown;
        let is_a_chat = shown
            .and_then(|id| view.state().session(id))
            .is_some_and(|session| session.talks_in_the_chat());
        let is_free =
            window.focused(cx).is_none() || view.page_focus().contains_focused(window, cx);
        has_come && is_a_chat && is_free
    }

    fn forget_what_went_on(&mut self, cx: &mut Context<Self>) {
        for (id, queued) in self.queued_first(GO_ON) {
            let state = self.cockpit.read(cx).state();
            let trouble = state.session(id).and_then(|known| known.trouble.as_ref());
            if trouble.is_some_and(|trouble| trouble.cause == Cause::ConversationGone) {
                self.unqueue(id, queued, cx);
            }
        }
    }

    fn go_on(&mut self, id: SessionId, window: &mut Window, cx: &mut Context<Self>) {
        let cut_short = self.cockpit.read(cx).returns(id);
        let going = self
            .cockpit
            .update(cx, |cockpit, cx| cockpit.go_on(id, window, cx));
        match going {
            Going::Sent => self.note_sent(id, GO_ON, cx),
            Going::Returning if cut_short => self.queue_first(id, GO_ON, cx),
            Going::Returning | Going::Nowhere => {}
        }
        self.focus_composer(window, cx);
    }

    pub(in crate::session) fn pick_model(&mut self, model: ModelChoice, cx: &mut Context<Self>) {
        let Some(id) = self.shown else {
            return;
        };
        let is_told = self.run_command(&model_command(model), cx);
        self.cockpit.update(cx, |cockpit, cx| {
            if !is_told && cockpit.has_agent(id, cx) {
                return;
            }
            if !is_told {
                cockpit.keep_model(id, model, cx);
            }
            let helps = cockpit
                .state()
                .session(id)
                .and_then(|session| session.trouble.as_ref())
                .is_some_and(|trouble| match &trouble.cause {
                    Cause::Limit(Limit::Model(family)) => family != model.label(),
                    Cause::ModelMissing => {
                        trouble.model.as_deref().and_then(ModelChoice::named) != Some(model)
                    }
                    Cause::Overloaded => true,
                    _ => false,
                });
            if helps {
                cockpit.ease(id, cx);
            }
        });
    }

    pub(super) fn copy_details(
        &mut self,
        id: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let cockpit = self.cockpit.read(cx);
        let trouble = cockpit
            .state()
            .session(id)
            .and_then(|session| session.trouble.clone());
        let Some(trouble) = trouble else {
            return;
        };
        let claude = cockpit
            .terminals()
            .read(cx)
            .claude_version()
            .map(|version| version.to_string());
        let read = cx.background_spawn(async move { report(&trouble, &Versions::read(claude)) });
        cx.spawn_in(window, async move |_, cx| {
            let told = read.await;
            cx.update(|window, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(told));
                toasts::push(
                    Toast::info(say::session::details_copied_without_paths()).key(COPIED_KEY),
                    window,
                    cx,
                );
            })
            .ok();
        })
        .detach();
    }
}
