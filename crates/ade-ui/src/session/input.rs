use std::path::{Path, PathBuf};

use ade_core::{AgentKind, SessionId};
use gpui_kit::{Context, ExternalPaths, PathPromptOptions, Window};

use super::SessionView;
use crate::status::agent_name;

const GOAL_PLACEHOLDER: &str = "What done means";
pub(super) const CARD_OPEN: &str = "Answer above first";

pub(super) fn placeholder(agent: AgentKind, goal: bool, card: bool) -> String {
    if card {
        CARD_OPEN.to_owned()
    } else if goal {
        GOAL_PLACEHOLDER.to_owned()
    } else {
        format!("Message {}", agent_name(agent))
    }
}

pub fn mention_of(path: &Path, root: Option<&Path>) -> String {
    let inside = root.and_then(|root| path.strip_prefix(root).ok());
    let shown = inside.unwrap_or(path).to_string_lossy();
    if shown.contains(char::is_whitespace) {
        format!("\"{}\"", path.display())
    } else {
        format!("@{shown}")
    }
}

pub(super) fn mentioned(written: &str, paths: &[PathBuf], root: Option<&Path>) -> String {
    let mentions: Vec<String> = paths.iter().map(|path| mention_of(path, root)).collect();
    let glue = if written.is_empty() || written.ends_with(char::is_whitespace) {
        ""
    } else {
        " "
    };
    format!("{written}{glue}{} ", mentions.join(" "))
}

impl SessionView {
    pub(super) fn sync_placeholder(
        &mut self,
        agent: AgentKind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let card = self
            .shown
            .and_then(|session| self.cockpit.read(cx).state().timeline(session))
            .is_some_and(|timeline| timeline.awaiting_user().is_some());
        let text = placeholder(agent, self.goal.mode, card);
        if self.placeholder != text {
            self.placeholder.clone_from(&text);
            self.composer.update(cx, |composer, cx| {
                composer.set_placeholder(text, window, cx);
            });
        }
    }

    pub fn focus_composer(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.cockpit.read(cx).shown_session().is_none() {
            return;
        }
        self.cockpit.update(cx, |cockpit, cx| cockpit.show_chat(cx));
        self.composer
            .update(cx, |composer, cx| composer.focus(window, cx));
    }

    pub fn send(&mut self, now: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.goal.mode {
            self.send_goal(window, cx);
            return;
        }
        let text = self.composer.read(cx).value();
        let ended = self.shown.filter(|id| self.comes_back(*id, cx));
        if self.queue_or_submit(&text, now, cx) {
            self.composer
                .update(cx, |composer, cx| composer.set_value("", window, cx));
            if let Some(ended) = ended {
                self.resume(ended, window, cx);
            }
        }
    }

    pub(super) fn submit(&mut self, text: &str, cx: &mut Context<Self>) -> bool {
        let sent = self
            .cockpit
            .update(cx, |cockpit, cx| cockpit.send_prompt(text, cx));
        if let (true, Some(session)) = (sent, self.shown) {
            self.note_sent(session, text, cx);
            cx.notify();
        }
        sent
    }

    pub(super) fn run_command_in(
        &mut self,
        session: SessionId,
        command: &str,
        cx: &mut Context<Self>,
    ) -> bool {
        let sent = self.cockpit.update(cx, |cockpit, cx| {
            cockpit.send_prompt_to(session, command, cx)
        });
        if sent {
            self.note_sent(session, command, cx);
            cx.notify();
        }
        sent
    }

    fn project_root(&self, cx: &Context<Self>) -> Option<PathBuf> {
        self.cockpit
            .read(cx)
            .selected_session()
            .map(|session| session.project_root.clone())
    }

    pub(super) fn drop_files(
        &mut self,
        dropped: &ExternalPaths,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let root = self.project_root(cx);
        self.mention(dropped.paths(), root.as_deref(), window, cx);
    }

    pub(super) fn attach(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(session) = self.shown else {
            return;
        };
        let root = self.project_root(cx);
        let chosen = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some("Mention".into()),
        });
        let view = cx.weak_entity();
        window
            .spawn(cx, async move |cx| {
                let Ok(Ok(Some(paths))) = chosen.await else {
                    return;
                };
                cx.update(|window, cx| {
                    view.update(cx, |view, cx| {
                        view.mention_into(session, &paths, root.as_deref(), window, cx);
                    })
                    .ok();
                })
                .ok();
            })
            .detach();
    }

    pub fn take_drafts(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(session) = self.shown else {
            return;
        };
        let drafts = self
            .cockpit
            .update(cx, |cockpit, _| cockpit.take_drafts(session));
        if drafts.is_empty() {
            return;
        }
        let written = self.composer.read(cx).value().to_string();
        let written = match ade_project::is_first_task(&written) {
            true => String::new(),
            false => written,
        };
        let glue = if written.is_empty() || written.ends_with('\n') {
            ""
        } else {
            "\n"
        };
        let text = format!("{written}{glue}{}", drafts.join("\n"));
        self.write(text, window, cx);
        self.composer
            .update(cx, |composer, cx| composer.focus(window, cx));
    }

    pub fn mention(
        &mut self,
        paths: &[PathBuf],
        root: Option<&Path>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if paths.is_empty() {
            return;
        }
        let text = mentioned(&self.composer.read(cx).value(), paths, root);
        self.write(text, window, cx);
        self.composer
            .update(cx, |composer, cx| composer.focus(window, cx));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_is_mentioned_by_its_path_inside_the_project() {
        let root = Path::new("/work/harbor_app");
        assert_eq!(
            mention_of(Path::new("/work/harbor_app/lib/main.dart"), Some(root)),
            "@lib/main.dart"
        );
        assert_eq!(
            mention_of(Path::new("/elsewhere/shot.png"), Some(root)),
            "@/elsewhere/shot.png"
        );
        assert_eq!(
            mention_of(
                Path::new("/work/harbor_app/docs/release notes.md"),
                Some(root)
            ),
            "\"/work/harbor_app/docs/release notes.md\""
        );
        assert_eq!(mention_of(Path::new("/a/b.txt"), None), "@/a/b.txt");
    }
}
