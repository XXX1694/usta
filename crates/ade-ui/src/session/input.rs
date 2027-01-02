use std::path::PathBuf;

use ade_core::SessionId;
use ade_core::enclosed::{self, Opened};
use ade_words as say;
use gpui_kit::{App, Context, Focusable as _, PathPromptOptions, Window};

use super::SessionView;
use crate::layout_memory;

pub(super) fn placeholder(agent: &str, goal: bool, card: bool) -> String {
    if card {
        say::composer::answer_above_first().to_owned()
    } else if goal {
        say::composer::what_done_means().to_owned()
    } else {
        say::composer::write_to(agent)
    }
}

impl SessionView {
    pub(super) fn sync_placeholder(
        &mut self,
        agent: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let card = self
            .shown
            .and_then(|session| self.cockpit.read(cx).state().timeline(session))
            .is_some_and(|timeline| timeline.awaiting_user().is_some());
        let is_told = self.tells_the_way_up.is_some() && self.tells_the_way_up == self.shown;
        let text = match is_told && !self.goal.mode && !card {
            true if self.last_in_the_queue().is_some() => {
                say::editing::up_takes_it_from_the_queue().to_owned()
            }
            true => say::editing::up_brings_it_back().to_owned(),
            false => placeholder(agent, self.goal.mode, card),
        };
        if self.placeholder != text {
            self.placeholder.clone_from(&text);
            self.composer.update(cx, |composer, cx| {
                composer.set_placeholder(text, window, cx);
            });
        }
    }

    pub(crate) fn holds_the_keyboard(&self, window: &Window, cx: &App) -> bool {
        let composer = self.composer.read(cx).focus_handle(cx);
        composer.is_focused(window) || self.walk.holds(window, cx) || self.finds_by_key(window, cx)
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
        let is_kept = self.takes_a_side_question(window, cx);
        if is_kept || self.sends_when_it_is_here(now, window, cx) {
            return;
        }
        let text = self.message(cx);
        let ended = self.shown.filter(|id| self.comes_back(*id, cx));
        let went = match self.stops_before_it_sends(cx) {
            true => self.stops_and_sends(&text, cx),
            false => self.queue_or_submit(&text, now, cx),
        };
        if went {
            self.composer
                .update(cx, |composer, cx| composer.set_value("", window, cx));
            if let Some(session) = self.shown {
                self.clear_the_shelf(session, cx);
            }
            self.gives_the_draft_back(window, cx);
            self.tells_once_of_the_way_up(cx);
            if let Some(ended) = ended {
                self.resume(ended, window, cx);
            }
        }
    }

    fn tells_once_of_the_way_up(&mut self, cx: &mut Context<Self>) {
        if !layout_memory::current(cx).knows_the_way_up {
            layout_memory::change(cx, |kept| kept.knows_the_way_up = true);
            self.tells_the_way_up = self.shown;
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

    pub fn attach(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(session) = self.shown else {
            return;
        };
        let chosen = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: true,
            multiple: true,
            prompt: Some(say::project::add().into()),
        });
        let view = cx.weak_entity();
        window
            .spawn(cx, async move |cx| {
                let Ok(Ok(Some(paths))) = chosen.await else {
                    return;
                };
                cx.update(|window, cx| {
                    view.update(cx, |view, cx| {
                        view.put_files(session, &paths, window, cx);
                        if view.shown == Some(session) {
                            view.focus_composer(window, cx);
                        }
                    })
                    .ok();
                })
                .ok();
            })
            .detach();
    }

    pub fn take_drafts(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.cockpit.read(cx).selected() != self.shown {
            self.follow_selection(window, cx);
        }
        let mut offered = self
            .cockpit
            .update(cx, |cockpit, _| cockpit.take_drafts())
            .into_iter()
            .peekable();
        while let Some((session, first)) = offered.next() {
            let mut drafts = vec![first];
            while let Some((_, next)) = offered.next_if(|(owner, _)| *owner == session) {
                drafts.push(next);
            }
            self.takes_in(session, &drafts, window, cx);
        }
    }

    fn takes_in(
        &mut self,
        session: SessionId,
        drafts: &[String],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.shelf.take_the_promise_back(session);
        let mut words = Vec::with_capacity(drafts.len());
        for draft in drafts {
            let Opened { words: said, files } = enclosed::opened(draft);
            let root = self.root_of(session, cx).unwrap_or_default();
            let files: Vec<PathBuf> = files.into_iter().map(|file| root.join(file)).collect();
            let known = self.attached(session);
            if !files.is_empty() && files.iter().all(|file| known.contains(file)) {
                continue;
            }
            self.put_files(session, &files, window, cx);
            if !said.is_empty() {
                words.push(said);
            }
        }
        let is_shown = self.shown == Some(session);
        if words.is_empty() {
            if is_shown {
                self.focus_composer(window, cx);
            }
            return;
        }
        let (written, goal) = match is_shown {
            true => (self.composer.read(cx).value().to_string(), self.goal.mode),
            false => self.drafts.of(session),
        };
        let written = match ade_project::is_first_task(&written) {
            true => String::new(),
            false => written,
        };
        let glue = if written.is_empty() || written.ends_with('\n') {
            ""
        } else {
            "\n"
        };
        let text = format!("{written}{glue}{}", words.join("\n"));
        if !is_shown {
            self.drafts.put(session, text, goal);
            self.keep_unsent(session, cx);
            return;
        }
        self.write_words(text, window, cx);
        self.composer
            .update(cx, |composer, cx| composer.focus(window, cx));
    }
}
