use std::time::Instant;

use ade_core::{
    AgentKind, Begins, DraftRefused, Effort, MOST_VARIANTS, ModelChoice, PermissionMode, ProjectId,
    SessionId, TaskCheck, VariantDraft, VariantsDraft,
};
use ade_words as say;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, Subscription, Task, Window};

use super::{NewSessionForm, Place, Written};
use crate::closed::Part;
use crate::cockpit::{Before, Lacks};
use crate::motion;

pub(super) const FIRST: usize = 2;

pub(super) struct One {
    pub(super) key: u8,
    pub(super) model: ModelChoice,
    pub(super) effort: Effort,
    pub(super) hint: Entity<InputState>,
    pub(super) since: Instant,
    _writes: Subscription,
}

pub(super) struct Several {
    pub(super) each: Vec<One>,
    pub(super) before: Option<Before>,
    pub(super) goes_without_them: bool,
    pub(super) is_sending: bool,
    pub(super) refused: Option<&'static str>,
    next: u8,
    _looks: Option<Task<()>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum InTheWay {
    NotCommitted(usize),
    Lacks(Lacks),
}

impl NewSessionForm {
    pub(super) fn offers_several(&self, cx: &App) -> bool {
        Part::Variants.is_open()
            && self.choices.agent == AgentKind::Claude
            && self.from.is_none()
            && self.offers_worktree(cx)
            && self.cockpit.read(cx).has_a_queue()
    }

    pub(super) fn tries(&self, cx: &App) -> Option<&Several> {
        self.several.as_ref().filter(|_| self.offers_several(cx))
    }

    fn one(&mut self, key: u8, window: &mut Window, cx: &mut Context<Self>) -> One {
        let hint =
            cx.new(|cx| InputState::new(window, cx).placeholder(say::variants::do_differently()));
        let writes = cx.subscribe(&hint, |_, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        });
        One {
            key,
            model: self.choices.model,
            effort: self.choices.effort,
            hint,
            since: motion::now(cx),
            _writes: writes,
        }
    }

    pub fn try_several(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_waiting() || self.several.is_some() || !self.offers_several(cx) {
            return;
        }
        let each = (1..).take(FIRST).map(|key| self.one(key, window, cx));
        let each: Vec<One> = each.collect();
        self.several = Some(Several {
            next: each.last().map_or(1, |last| last.key + 1),
            each,
            before: None,
            goes_without_them: false,
            is_sending: false,
            refused: None,
            _looks: None,
        });
        self.looks_before(cx);
        cx.notify();
    }

    pub(super) fn looks_before(&mut self, cx: &mut Context<Self>) {
        let Some(project) = self.project.filter(|_| self.several.is_some()) else {
            return;
        };
        let looks = self
            .cockpit
            .update(cx, |cockpit, cx| cockpit.looks_before_variants(project, cx));
        let looks = cx.spawn(async move |form, cx| {
            let before = looks.await;
            let _ = form.update(cx, |form, cx| {
                if let Some(several) = &mut form.several {
                    several.before = before;
                    cx.notify();
                }
            });
        });
        if let Some(several) = &mut self.several {
            (several.before, several.goes_without_them) = (None, false);
            several._looks = Some(looks);
        }
    }

    pub(super) fn one_more(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(key) = self.several.as_ref().map(|several| several.next) else {
            return;
        };
        let one = self.one(key, window, cx);
        if let Some(several) = &mut self.several
            && several.each.len() < MOST_VARIANTS
        {
            one.hint.update(cx, |hint, cx| hint.focus(window, cx));
            several.next += 1;
            several.each.push(one);
        }
        cx.notify();
    }

    pub(super) fn takes_out(&mut self, key: u8, window: &mut Window, cx: &mut Context<Self>) {
        let Some(several) = &mut self.several else {
            return;
        };
        several.each.retain(|one| one.key != key);
        if several.each.len() > 1 {
            return cx.notify();
        }
        if let Some(last) = several.each.pop() {
            (self.choices.model, self.choices.effort) = (last.model, last.effort);
            let hint = last.hint.read(cx).value().trim().to_owned();
            if !hint.is_empty() {
                let task = self.task.read(cx).value().trim().to_owned();
                let whole = [task, hint].join("\n\n");
                self.task
                    .update(cx, |task, cx| task.set_value(whole, window, cx));
            }
        }
        self.several = None;
        self.place = Place::Worktree;
        cx.notify();
    }

    pub(super) fn sets_one(&mut self, key: u8, set: impl FnOnce(&mut One), cx: &mut Context<Self>) {
        let several = self.several.as_mut();
        let one = several.and_then(|it| it.each.iter_mut().find(|one| one.key == key));
        if let Some(one) = one {
            set(one);
            cx.notify();
        }
    }

    pub(super) fn is_in_the_way(&self) -> Option<InTheWay> {
        let several = self.several.as_ref()?;
        let before = several.before.as_ref()?;
        if let Some(lacks) = before.lacks(several.each.len()) {
            return Some(InTheWay::Lacks(lacks));
        }
        let left = Some(before.not_committed).filter(|left| *left > 0);
        left.filter(|_| !several.goes_without_them)
            .map(InTheWay::NotCommitted)
    }

    pub(super) fn can_try(&self, cx: &App) -> bool {
        let several = self.several.as_ref();
        let is_known = several.is_some_and(|it| it.before.is_some() && !it.is_sending);
        let has_words = self.written_task(cx).is_some();
        is_known && has_words && self.is_in_the_way().is_none() && self.can_start(cx)
    }

    fn variants_draft(&self, begins: Begins, cx: &App) -> Option<VariantsDraft> {
        let (several, project) = (self.several.as_ref()?, self.project?);
        let each = several.each.iter().map(|one| VariantDraft {
            model: one.model,
            effort: one.effort,
            hint: one.hint.read(cx).value().trim().to_owned(),
        });
        let mut draft = VariantsDraft::new(project, self.whole_task(cx)?, each);
        let has_checks = !self.cockpit.read(cx).approved_checks(project).is_empty();
        draft.check = match has_checks {
            true => TaskCheck::Project,
            false => TaskCheck::None,
        };
        draft.begins = begins;
        draft.mode = match self.choices.mode {
            PermissionMode::Plan => PermissionMode::default(),
            mode => mode,
        };
        let models: Vec<ModelChoice> = several.each.iter().map(|one| one.model).collect();
        draft.expects = several.before.as_ref().map(|it| it.forecast(&models));
        Some(draft)
    }

    pub fn start_all(&mut self, begins: Begins, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_try(cx) {
            return;
        }
        let Some(draft) = self.variants_draft(begins, cx) else {
            return;
        };
        if let Some(several) = &mut self.several {
            (several.is_sending, several.refused) = (true, None);
        }
        let opens = begins == Begins::Now;
        let answer = self
            .cockpit
            .update(cx, |cockpit, cx| cockpit.asks_to_try(draft, opens, cx));
        cx.spawn_in(window, async move |form, cx| {
            let answer = answer.await;
            let _ = form.update_in(cx, |form, window, cx| form.was_tried(answer, window, cx));
        })
        .detach();
        cx.notify();
    }

    fn was_tried(
        &mut self,
        answer: Option<Result<(), DraftRefused>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let refused = match answer {
            Some(Ok(())) => None,
            Some(Err(why)) => Some(crate::cockpit::why_refused(why)),
            None => Some(say::queue::not_added()),
        };
        if refused.is_none() {
            *cx.default_global::<Written>() = Written::default();
            return window.close_dialog(cx);
        }
        if let Some(several) = &mut self.several {
            (several.is_sending, several.refused) = (false, refused);
        }
        cx.notify();
    }

    pub(super) fn session_of_the_folder(&self, cx: &App) -> Option<SessionId> {
        let view = self.cockpit.read(cx);
        let project = view.state().project(self.project?)?;
        let sessions = view.state().sessions().iter();
        let here = sessions.filter(|session| session.project_root == project.root);
        here.max_by_key(|session| session.updated_at)
            .map(|session| session.id)
    }

    pub(super) fn commits_first(&self, id: SessionId, window: &mut Window, cx: &mut App) {
        window.close_dialog(cx);
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.review_session(id, cx));
    }

    pub(super) fn frees_some(&self, project: ProjectId, window: &mut Window, cx: &mut App) {
        window.close_dialog(cx);
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.open_copies_of(project, cx));
    }
}
