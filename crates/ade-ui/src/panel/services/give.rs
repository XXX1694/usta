use ade_core::strangers::Strangers;
use ade_core::{AgentKind, enclosed};
use ade_services::{Condition, Group, Line};
use ade_words as say;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, SharedString, TestSupportExt, Window, div};

use super::ServicesView;
use super::log::OpenLog;
use crate::cockpit::{Gift, Kind};
use crate::ids;
use crate::tokens::{Type, services, space};
use crate::words::Words as _;

pub(in crate::panel) fn name_of(agent: AgentKind) -> Option<&'static str> {
    match agent {
        AgentKind::Claude => Some("Claude"),
        AgentKind::Codex => Some("Codex"),
        AgentKind::Shell | AgentKind::Acp => None,
    }
}

fn asks(service: &str, condition: Option<&Condition>, is_a_part: bool) -> String {
    let what = match is_a_part {
        true => "These lines are from its log",
        false => "The end of its log is in the file",
    };
    match condition {
        Some(Condition::Failed(code)) => format!(
            "The service \"{service}\" failed with exit code {code}. {what}. \
             Find the cause and fix it."
        ),
        _ => format!("Look at the service \"{service}\". {what}. Find what is wrong and fix it."),
    }
}

fn told(lines: &[Line]) -> String {
    let lines: Vec<&str> = lines.iter().map(|line| &*line.text).collect();
    lines.join("\n")
}

fn told_of(group: &Group) -> String {
    let lines: Vec<&str> = group.example.iter().map(|line| &**line).collect();
    let (first, last) = (group.first.to_rfc3339(), group.last.to_rfc3339());
    format!(
        "Seen {} times, first at {first}, last at {last}. One example:\n\n{}",
        group.count,
        lines.join("\n")
    )
}

fn asks_about(name: &str, count: u64) -> String {
    format!(
        "The server log \"{name}\" has an error that came {count} times. One example is in \
         the file. Find the cause and fix it."
    )
}

fn asks_from_afar(name: &str) -> String {
    format!(
        "Look at the server log \"{name}\". Its last lines are in the file. Find what is wrong \
         and fix it."
    )
}

impl ServicesView {
    fn chosen_group(&self) -> Option<&Group> {
        let log = self.log.as_ref().filter(|log| log.only_faults)?;
        log.errors.as_ref()?.chosen(&log.page)
    }

    fn agent(&self, cx: &Context<Self>) -> Option<&'static str> {
        let session = self.cockpit.read(cx).session_of_the_panel()?;
        name_of(session.agent)
    }

    pub(super) fn foot(&self, log: &OpenLog, cx: &mut Context<Self>) -> Option<AnyElement> {
        let agent = self.agent(cx)?;
        let told = match self.chosen_group() {
            Some(group) => say::servers::one_example_goes(group.count),
            None if log.errors.is_some() && log.only_faults => return None,
            None if log.given().is_empty() => return None,
            None => say::services::lines_without_keys(log.given().len()),
        };
        let theme = cx.theme();
        let (quiet, line) = (theme.muted_foreground, theme.border);
        let label = match self.given.is_some() {
            true => say::services::in_the_field().to_owned(),
            false => say::services::give_to(agent),
        };
        let spoken = say::services::give_the_log_of(&log.name, agent);
        let button = Button::new(ids::SERVICE_LOG_GIVE)
            .label(label)
            .accessibility_label(spoken)
            .on_click(cx.listener(|this, _, window, cx| this.give(window, cx)));
        let button = match self.chat_leads {
            true => button.offered(theme.foreground, cx),
            false => button.commit(false, cx),
        };
        let told = SharedString::from(told);
        let warns = log.errors.is_some() && self.is_not_told_of_strangers(cx);
        let foot = h_flex()
            .id(ids::SERVICE_LOG_FOOT)
            .flex_none()
            .w_full()
            .px(space::S5)
            .py(space::S3)
            .gap(space::S3)
            .border_t_1()
            .border_color(line)
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .type_meta()
                    .text_color(quiet)
                    .children(warns.then(say::servers::claude_will_ask_here))
                    .child(div().truncate().child(told.clone()).test_text(told)),
            )
            .child(button)
            .test_support();
        Some(foot.into_any_element())
    }

    fn is_not_told_of_strangers(&self, cx: &Context<Self>) -> bool {
        let session = self.cockpit.read(cx).session_of_the_panel();
        session.is_some_and(|session| {
            let is_told = self.told_of_strangers.contains(&session.id);
            session.agent == AgentKind::Claude && !is_told
        })
    }

    pub(super) fn see_the_field(&mut self, cx: &mut Context<Self>) {
        let chat_leads = self.session.read(cx).leads(cx);
        if self.chat_leads != chat_leads {
            self.chat_leads = chat_leads;
            cx.notify();
        }
    }

    pub fn give(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(log), Some(of)) = (&self.log, self.of) else {
            return;
        };
        let cockpit = self.cockpit.read(cx);
        let Some(session) = cockpit.panel_session() else {
            return;
        };
        let name = log.name.clone();
        let group = self.chosen_group();
        let text = match group {
            Some(group) => told_of(group),
            None => told(log.given()),
        };
        if let Some((given, file)) = &self.gave
            && *given == text
            && self.session.read(cx).attached(session).contains(file)
        {
            return self.session.update(cx, |session, cx| {
                session.focus_composer(window, cx);
            });
        }
        let condition = self.service(log.key).map(|service| &service.condition);
        let words = match (group, &log.errors) {
            (Some(group), _) => asks_about(&name, group.count),
            (None, Some(_)) => asks_from_afar(&name),
            (None, None) => asks(&name, condition, log.has_a_choice()),
        };
        let from = match log.errors {
            Some(_) => format!("a server, the log \"{name}\""),
            None => format!("Docker, service \"{name}\""),
        };
        let strangers = log.errors.is_some().then(|| Strangers::place(&name));
        let gift = Gift {
            kind: Kind::Log,
            name: format!("log of {name}"),
            from,
            text: text.clone(),
            hold_secrets: cockpit
                .compose_file_of(of)
                .map(ToOwned::to_owned)
                .into_iter()
                .collect(),
        };
        let Some(wraps) = cockpit.wrap(session, gift, cx) else {
            return;
        };
        self.given = Some(cx.spawn(async move |this, cx| {
            let wrapped = wraps.await;
            let is_there = this.update(cx, |this, cx| match wrapped {
                Ok(wrapped) => {
                    let path = wrapped.file.to_string_lossy().into_owned();
                    let draft = enclosed::enclose(&words, [path]);
                    this.gave = Some((text, wrapped.file));
                    if strangers.is_some() {
                        this.told_of_strangers.insert(session);
                    }
                    this.cockpit.update(cx, |cockpit, cx| {
                        if let Some(strangers) = strangers {
                            cockpit.tell_of_strangers(session, strangers, cx);
                        }
                        cockpit.offer_draft(session, draft, cx);
                    });
                }
                Err(error) => tracing::warn!(%error, "a log was not given to the agent"),
            });
            if is_there.is_err() {
                return;
            }
            let stands = cx.background_executor().timer(services::GIVEN_STANDS);
            stands.await;
            let _ = this.update(cx, |this, cx| {
                this.given = None;
                cx.notify();
            });
        }));
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_agent_is_told_what_happened_and_what_to_do() {
        let fell = asks("api", Some(&Condition::Failed(3)), false);
        assert!(fell.starts_with("The service \"api\" failed with exit code 3. The end of"));
        let part = asks("api", Some(&Condition::Running), true);
        assert!(part.contains("These lines") && !part.contains("exit code"));
        assert_eq!(name_of(AgentKind::Shell), None);
    }
}
