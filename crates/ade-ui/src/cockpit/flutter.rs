use std::collections::HashMap;
use std::time::Duration;

use ade_core::SessionId;
use ade_project::{is_flutter_run, last_dart_change};
use gpui_kit::{App, AppContext as _, Context, Task};

use super::{Cockpit, RunState};
use crate::layout_memory;
use crate::terminals::RUN_TAB;
use crate::tokens::waits;

const LOOKS_EVERY: Duration = waits::A_SAVE_IS_LOOKED_FOR;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reload {
    Hot,
    Restart,
}

impl Reload {
    fn key(self) -> &'static str {
        match self {
            Reload::Hot => "r",
            Reload::Restart => "R",
        }
    }
}

#[derive(Default)]
pub(super) struct Reloads {
    watching: HashMap<SessionId, Task<()>>,
}

impl Cockpit {
    pub fn runs_flutter(&self, session: SessionId, cx: &App) -> bool {
        matches!(self.run_state(session, cx), RunState::Running(line) if is_flutter_run(&line))
    }

    pub fn reload(&mut self, session: SessionId, how: Reload, cx: &mut Context<Self>) {
        if !self.runs_flutter(session, cx) {
            return;
        }
        let tab = self.terminals.read(cx).named(session, RUN_TAB);
        if let Some(view) = tab.map(|tab| tab.view.clone()) {
            view.update(cx, |view, cx| view.type_text(how.key(), cx));
        }
    }

    pub fn is_flutter(&self, session: SessionId) -> bool {
        self.setup_of(session)
            .is_some_and(|setup| setup.suggestion.apps.is_flutter())
    }

    pub fn reloads_on_save(&self, session: SessionId, cx: &App) -> bool {
        let session = self.state.session(session);
        let project = session.and_then(|session| session.project_id);
        let kept = layout_memory::read(cx);
        project
            .zip(kept)
            .is_some_and(|(project, kept)| kept.reloads_on_save.contains(&project))
    }

    pub fn turn_reloads_on_save(&mut self, session: SessionId, cx: &mut Context<Self>) {
        let known = self.state.session(session);
        let Some(project) = known.and_then(|session| session.project_id) else {
            return;
        };
        let was_on = self.reloads_on_save(session, cx);
        layout_memory::change(cx, |kept| {
            kept.reloads_on_save.retain(|known| *known != project);
            if !was_on {
                kept.reloads_on_save.push(project);
            }
        });
        let of_the_project = self.state.sessions_in(project).map(|session| session.id);
        let mut watched: Vec<SessionId> = of_the_project
            .filter(|id| *id == session || self.runs_flutter(*id, cx))
            .collect();
        if !watched.contains(&session) {
            watched.push(session);
        }
        for session in watched {
            self.watch_for_saves(session, cx);
        }
        cx.notify();
    }

    pub(super) fn watch_for_saves(&mut self, session: SessionId, cx: &mut Context<Self>) {
        self.reloads.watching.remove(&session);
        let setup = self.setup_of(session);
        let inside = setup.and_then(|setup| setup.suggestion.apps.flutter_in.clone());
        let root = self.state.session(session);
        let folder = root.map(|session| session.project_root.clone()).zip(inside);
        let Some((root, inside)) = folder.filter(|_| self.reloads_on_save(session, cx)) else {
            return;
        };
        let folder = root.join(inside);
        let watching = cx.spawn(async move |this, cx| {
            let mut last = None;
            loop {
                cx.background_executor().timer(LOOKS_EVERY).await;
                let goes_on = this.update(cx, |this, cx| {
                    let goes_on = this.runs_flutter(session, cx);
                    if !goes_on {
                        this.reloads.watching.remove(&session);
                    }
                    goes_on
                });
                if !goes_on.unwrap_or(false) {
                    return;
                }
                let of = folder.clone();
                let looking = cx.background_spawn(async move { last_dart_change(&of) });
                let now = looking.await;
                if last.is_some_and(|last| now > last) {
                    let _ = this.update(cx, |this, cx| this.reload(session, Reload::Hot, cx));
                }
                last = Some(now);
            }
        });
        self.reloads.watching.insert(session, watching);
    }
}
