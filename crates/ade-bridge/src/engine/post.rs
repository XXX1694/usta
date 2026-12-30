use std::time::Duration;

use tokio::time::Instant;

use super::room::Desk;
use super::{Live, brief, goal, keeper, transcript};
use crate::event::HookKind;
use crate::server::Incoming;

const HOOKS_MAY_REST: Duration = Duration::from_secs(10 * 60);

fn is_the_end(message: &Incoming) -> bool {
    matches!(message, Incoming::Event { event, .. }
        if matches!(event.kind, HookKind::SessionEnd { .. }))
}

impl Live {
    fn is_a_sign_of_life(&self, message: &Incoming, now: Instant) -> bool {
        match message {
            Incoming::Checked { .. } | Incoming::Abandoned { .. } => false,
            Incoming::Status { .. } => self
                .hooked
                .is_some_and(|spoke| now.saturating_duration_since(spoke) < HOOKS_MAY_REST),
            _ => !is_the_end(message),
        }
    }

    fn stirs(&mut self, message: &Incoming, now: Instant) {
        let begins = matches!(message, Incoming::Event { event, .. }
            if matches!(event.kind, HookKind::SessionStart { .. }));
        if self.is_a_sign_of_life(message, now) {
            self.heard(begins);
        }
        if matches!(message, Incoming::Event { .. } | Incoming::Ask { .. }) {
            self.stirred = now;
            self.hooked = (!is_the_end(message)).then_some(now);
        }
        if matches!(message, Incoming::Ask { .. }) {
            self.asked_lately = Some(now);
        }
    }

    pub(super) async fn take(&mut self, message: Incoming, desk: &Desk) {
        let (checks, bus) = (&desk.checks, &desk.bus);
        self.stirs(&message, Instant::now());
        let may_be_judged = goal::may_be_judged(&message);
        if let Incoming::Event { event, .. } | Incoming::Ask { event, .. } = &message {
            self.hears_the_phone(event);
        }
        match message {
            Incoming::Checked { run, step, .. } => self.checked(run, step, bus),
            Incoming::Ask {
                visit,
                event,
                looked,
                answer,
                ..
            } => {
                let Some(answer) = self.is_asked_again(&visit, answer) else {
                    return;
                };
                match event.kind {
                    HookKind::Stop {
                        last_assistant_message: last,
                        background_tasks: tasks,
                        ..
                    } => {
                        self.catch_up(bus).await;
                        self.absorb(&event.common);
                        self.count_the_crew(&tasks, bus);
                        let scratch = event.common.scratchpad_dir.as_deref();
                        self.gate_memory.keeps_logs_in(scratch);
                        self.stop_asked(visit, last.as_deref(), answer, checks, bus);
                    }
                    HookKind::UserPromptSubmit { prompt } => {
                        self.absorb(&event.common);
                        self.keep_files(&prompt, answer, &desk.neighbours, checks, bus);
                    }
                    HookKind::SessionStart { source } => {
                        self.absorb(&event.common);
                        keeper::warm_up(self.session.id, self.session.project_root.clone());
                        let plan = match self.session.project_id {
                            Some(project) => checks.approved(project).await,
                            None => None,
                        };
                        let named = plan.as_ref().and_then(brief::named);
                        let brief = self.brief_at_start(&source, named);
                        tokio::spawn(async move { answer.send(brief.told().await) });
                    }
                    _ => self.ask(visit, event, looked, answer, bus),
                }
            }
            Incoming::Event { event, passed, .. } => {
                if transcript::settles(&event.kind) {
                    self.catch_up(bus).await;
                }
                let fresh = matches!(
                    &event.kind,
                    HookKind::SessionStart { source } if source != "resume"
                );
                self.handle(event, bus);
                self.follow(fresh);
                drop(passed);
            }
            Incoming::Abandoned { visit, expired, .. } => {
                self.abandon(&visit, expired, checks, bus);
                self.checks_abandoned(&visit, bus);
            }
            Incoming::Status { status, line, .. } => {
                self.status_seen = true;
                self.status(&status);
                let _ = line.send(status.line());
            }
            Incoming::Thinks { thought, text, .. } => self.thinks(&thought, &text, bus),
            Incoming::Unasked { call, .. } => self.did_unasked(&call, bus),
            Incoming::AsksOddly { what, .. } => self.asked_oddly(what, bus),
            Incoming::Can { can, .. } => self.guest_can(*can),
            Incoming::AreYouThere { .. } | Incoming::Everybody(_) | Incoming::Files { .. } => {}
            #[cfg(test)]
            Incoming::Fall(_) => panic!("a test dropped the engine"),
            #[cfg(test)]
            Incoming::Hang(_) => std::future::pending().await,
        }
        if may_be_judged {
            self.waits_for_the_verdict();
        }
    }
}

#[cfg(test)]
mod tests;
