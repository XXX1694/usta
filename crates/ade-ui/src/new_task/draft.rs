use ade_core::{QueueDo, QueueDraft, QueueTaskId, TaskAfter, TaskCheck, TaskIssue, TaskPlace};
use ade_words as say;
use chrono::{DateTime, Local, Utc};
use gpui_kit::App;

use super::{Check, NewTaskForm, Place, Purpose, Start, when};

impl NewTaskForm {
    pub(super) fn written(&self, cx: &App) -> String {
        self.text.read(cx).value().trim().to_owned()
    }

    pub(super) fn time(&self, cx: &App) -> Option<DateTime<Utc>> {
        let clock = when::clock_in(&self.clock.read(cx).value())?;
        when::next(clock, &Local::now())
    }

    pub(super) fn task_above(&self, cx: &App) -> Option<QueueTaskId> {
        let own = match self.purpose {
            Purpose::Edit(id) => Some(id),
            Purpose::Add | Purpose::Again(..) | Purpose::Reschedule(_) => None,
        };
        let queue = self.cockpit.read(cx).state().queue();
        let is_other = |id: &QueueTaskId| Some(*id) != own;
        let named = self.before.filter(|id| queue.task(*id).is_some());
        named.or_else(|| queue.not_over().map(|task| task.id).filter(is_other).last())
    }

    pub(super) fn may_share_a_copy(&self, cx: &App) -> bool {
        let queue = self.cockpit.read(cx).state().queue();
        let above = self.task_above(cx).and_then(|id| queue.task(id));
        let is_after = matches!(self.start, Start::After(_));
        is_after && above.is_some_and(|task| Some(task.project_id) == self.project)
    }

    pub(super) fn draft(&self, cx: &App) -> Result<QueueDraft, &'static str> {
        self.draft_of(self.written(cx), self.taken_issue(), cx)
    }

    pub(super) fn draft_of(
        &self,
        text: String,
        issue: Option<Box<TaskIssue>>,
        cx: &App,
    ) -> Result<QueueDraft, &'static str> {
        let project = self.project.ok_or_else(say::queue::refused_no_project)?;
        let mut draft = QueueDraft::new(project, text);
        if draft.text.is_empty() {
            return Err(say::queue::refused_empty());
        }
        let above = || {
            let above = self.task_above(cx);
            above.ok_or_else(say::queue::refused_unknown)
        };
        draft.after = match self.start {
            Start::WhenFree | Start::Repeats => TaskAfter::Now,
            Start::After(rule) => TaskAfter::Task(above()?, rule),
            Start::At => TaskAfter::Time(self.time(cx).ok_or_else(say::queue::refused_time)?),
        };
        draft.place = match self.place {
            _ if self.is_on_a_schedule() => TaskPlace::NewCopy,
            Place::NewCopy => TaskPlace::NewCopy,
            Place::SameCopy if self.may_share_a_copy(cx) => TaskPlace::SameCopy(above()?),
            Place::SameCopy => TaskPlace::NewCopy,
            Place::Folder => TaskPlace::Main,
        };
        draft.check = match self.check {
            Check::Project => TaskCheck::Project,
            Check::Own => {
                let command = self.own_check.read(cx).value().trim().to_owned();
                if command.is_empty() {
                    return Err(say::queue::refused_no_check());
                }
                TaskCheck::Own(command)
            }
            Check::Nothing => TaskCheck::None,
        };
        draft.model = self.choices.model;
        draft.effort = self.choices.effort;
        draft.mode = self.choices.mode;
        draft.issue = issue;
        Ok(draft)
    }

    pub(super) fn wants(&self, cx: &App) -> Result<QueueDo, &'static str> {
        if self.is_on_a_schedule() {
            return self.wants_a_schedule(cx);
        }
        if let Some(list) = &self.list {
            return self.wants_all_of(list, cx);
        }
        let draft = self.draft(cx)?;
        Ok(match &self.purpose {
            Purpose::Edit(id) => QueueDo::Edit(*id, draft),
            Purpose::Again(id, before) if **before == draft => QueueDo::Again(*id),
            _ => QueueDo::Add(draft),
        })
    }
}
