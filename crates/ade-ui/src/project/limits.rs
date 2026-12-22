use ade_core::ProjectId;
use ade_project::Gates;
use gpui_kit::{App, Context, Div, Stateful};

use super::ProjectView;
use crate::choice::{Hang, Options, choice};
use crate::ids;
use crate::page;

const RETRY_CHOICES: [u32; 6] = [0, 1, 2, 3, 5, 10];
const TIME_LIMITS: [u64; 6] = [60, 300, 600, 1_200, 1_800, 3_000];

fn minutes(seconds: u64) -> String {
    match seconds / 60 {
        0 => format!("{seconds} s"),
        whole if seconds.is_multiple_of(60) => format!("{whole} min"),
        whole => format!("{whole} min {} s", seconds % 60),
    }
}

fn tries(count: u32) -> String {
    match count {
        0 => "No more tries".to_owned(),
        1 => "1 more try".to_owned(),
        many => format!("{many} more tries"),
    }
}

pub(super) fn picked<T: 'static>(
    cx: &Context<ProjectView>,
    pick: impl Fn(&mut ProjectView, T, &mut Context<ProjectView>) + 'static,
) -> impl Fn(T, &mut App) + 'static {
    let view = cx.weak_entity();
    move |value, cx| {
        view.update(cx, |this, cx| pick(this, value, cx)).ok();
    }
}

pub(super) fn limit_rows(
    project: ProjectId,
    gates: &Gates,
    cx: &Context<ProjectView>,
) -> [Stateful<Div>; 2] {
    let retries = choice(
        ids::CHECKS_RETRIES,
        Hang::End,
        Options::named(gates.retries, &RETRY_CHOICES, tries),
        picked(cx, move |this, retries, cx| {
            this.set_retries(project, retries, cx);
        }),
        cx,
    );
    let time = choice(
        ids::CHECKS_TIME_LIMIT,
        Hang::End,
        Options::named(gates.timeout_seconds, &TIME_LIMITS, minutes),
        picked(cx, move |this, seconds, cx| {
            this.set_time_limit(project, seconds, cx);
        }),
        cx,
    );
    [
        page::setting(
            "After a failure",
            "How many times the agent may try again",
            retries,
            cx,
        ),
        page::setting("Time limit", "For all checks together", time, cx),
    ]
}
