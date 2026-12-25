use ade_core::{Going, QueuedTask, enclosed};
use ade_terminal::Why;

const GO_ON: &str = "continue";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum After {
    AFall,
    APause,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct OwnWords {
    text: String,
    why: Why,
}

impl OwnWords {
    pub(crate) fn of_a_task(task: &QueuedTask) -> Self {
        Self {
            text: task.text.clone(),
            why: Why::Task,
        }
    }

    pub(crate) fn that_it_goes_on(after: After) -> Self {
        Self {
            text: GO_ON.to_owned(),
            why: match after {
                After::AFall => Why::Mend,
                After::APause => Why::Reset,
            },
        }
    }

    pub(crate) fn put_ahead_by_the_person(going: &Going) -> Self {
        Self {
            text: going.text.clone(),
            why: Why::Said,
        }
    }

    pub(crate) fn of_a_repair(text: String) -> Self {
        Self {
            text,
            why: Why::Repair,
        }
    }

    pub(crate) fn text(&self) -> &str {
        &self.text
    }

    pub(crate) fn why(&self) -> Why {
        self.why
    }

    pub(crate) fn typed(&self) -> String {
        match enclosed::ends_in_a_mention(&self.text) {
            true => format!("{} ", self.text),
            false => self.text.clone(),
        }
    }
}
