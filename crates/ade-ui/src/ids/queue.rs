use ade_core::QueueTaskId;
use gpui_kit::ElementId;

pub const QUEUE_HEAD: &str = "queue-head";
pub const QUEUE_STANDS: &str = "queue-stands";
pub const QUEUE_ACT: &str = "queue-act";
pub const QUEUE_PAUSE: &str = "queue-pause";
pub const QUEUE_SETTINGS: &str = "queue-settings";
pub const QUEUE_IN_THE_SIDEBAR: &str = "queue-in-the-sidebar";

fn of(what: &'static str, id: QueueTaskId) -> ElementId {
    ElementId::Name(format!("{what}-{id}").into())
}

pub fn queue_task(id: QueueTaskId) -> ElementId {
    of("queue-task", id)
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

pub fn queue_undo(id: QueueTaskId) -> ElementId {
    of("queue-undo", id)
}

pub fn queue_start(id: QueueTaskId) -> ElementId {
    of("queue-start", id)
}
