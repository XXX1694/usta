use std::fmt::Display;

use ade_core::{QueueTaskId, RoutineId};
use gpui_kit::ElementId;

pub const QUEUE_HEAD: &str = "queue-head";
pub const QUEUE_STANDS: &str = "queue-stands";
pub const QUEUE_FORECAST: &str = "queue-forecast";
pub const QUEUE_ACT: &str = "queue-act";
pub const QUEUE_TASK_TOLD: &str = "queue-task-told";
pub const QUEUE_OPENS_CLAUDE: &str = "queue-opens-claude";
pub const QUEUE_PAUSE: &str = "queue-pause";
pub const QUEUE_SETTINGS: &str = "queue-settings";
pub const QUIET_PROJECTS: &str = "quiet-projects";
pub const QUEUE_ADD: &str = "queue-add";
pub const QUEUE_ADD_LINE: &str = "queue-add-line";
pub const NEW_TASK_FORM: &str = "new-task-form";
pub const NEW_TASK_TEXT: &str = "new-task-text";
pub const NEW_TASK_LIST: &str = "new-task-list";
pub const NEW_TASK_AS_ONE: &str = "new-task-as-one";
pub const NEW_TASK_PROJECT: &str = "new-task-project";
pub const NEW_TASK_CHOICES: &str = "new-task-choices";
pub const NEW_TASK_START: &str = "new-task-start";
pub const NEW_TASK_CLOCK: &str = "new-task-clock";
pub const NEW_TASK_TONIGHT: &str = "new-task-tonight";
pub const NEW_TASK_DAYS: &str = "new-task-days";
pub const NEW_TASK_HOUR: &str = "new-task-hour";
pub const NEW_TASK_PLACE: &str = "new-task-place";
pub const NEW_TASK_CHECK: &str = "new-task-check";
pub const NEW_TASK_COMMAND: &str = "new-task-command";
pub const NEW_TASK_MODEL: &str = "new-task-model";
pub const NEW_TASK_EFFORT: &str = "new-task-effort";
pub const NEW_TASK_MODE: &str = "new-task-mode";
pub const NEW_TASK_NEEDS: &str = "new-task-needs";
pub const NEW_TASK_TOLD: &str = "new-task-told";
pub const NEW_TASK_WITHOUT_CHECKS: &str = "new-task-without-checks";
pub const NEW_TASK_ADDS_CHECKS: &str = "new-task-adds-checks";
pub const NEW_TASK_OPENS_CLAUDE: &str = "new-task-opens-claude";
pub const NEW_TASK_ADD: &str = "new-task-add";
pub const NEW_TASK_CLOSE: &str = "new-task-close";

fn of(what: &'static str, id: impl Display) -> ElementId {
    ElementId::Name(format!("{what}-{id}").into())
}

pub fn queue_task(id: QueueTaskId) -> ElementId {
    of("queue-task", id)
}

pub fn queue_reason(id: QueueTaskId) -> ElementId {
    of("queue-reason", id)
}

pub fn queue_words(id: QueueTaskId) -> ElementId {
    of("queue-words", id)
}

pub fn queue_task_line(id: QueueTaskId) -> ElementId {
    of("queue-task-line", id)
}

pub fn queue_number(id: QueueTaskId) -> ElementId {
    of("queue-number", id)
}

pub fn queue_menu(id: QueueTaskId) -> ElementId {
    of("queue-menu", id)
}

pub fn queue_over(id: QueueTaskId) -> ElementId {
    of("queue-over", id)
}

pub fn new_task_row(at: usize) -> ElementId {
    of("new-task-row", at)
}

pub fn new_task_row_words(at: usize) -> ElementId {
    of("new-task-row-words", at)
}

pub fn new_task_row_beware(at: usize) -> ElementId {
    of("new-task-row-beware", at)
}

pub fn new_task_row_told(at: usize) -> ElementId {
    of("new-task-row-told", at)
}

pub fn queue_over_line(id: QueueTaskId) -> ElementId {
    of("queue-over-line", id)
}

pub fn queue_over_told(id: QueueTaskId) -> ElementId {
    of("queue-over-told", id)
}

pub fn queue_over_way(id: QueueTaskId) -> ElementId {
    of("queue-over-way", id)
}

pub fn queue_undo(id: QueueTaskId) -> ElementId {
    of("queue-undo", id)
}

pub fn queue_start(id: QueueTaskId) -> ElementId {
    of("queue-start", id)
}

pub fn routine(id: RoutineId) -> ElementId {
    of("routine", id)
}

pub fn routine_line(id: RoutineId) -> ElementId {
    of("routine-line", id)
}

pub fn routine_switch(id: RoutineId) -> ElementId {
    of("routine-switch", id)
}

pub fn routine_turns(id: RoutineId) -> ElementId {
    of("routine-turns", id)
}

pub fn routine_menu(id: RoutineId) -> ElementId {
    of("routine-menu", id)
}

pub fn routine_undo(id: RoutineId) -> ElementId {
    of("routine-undo", id)
}
