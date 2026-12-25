use ade_core::ProjectId;
use ade_project::Gates;
use gpui_kit::{App, Context, Div, Stateful};

use super::ProjectView;
use crate::choice::{Hang, Options, choice};
use crate::ids;
use crate::page::{self, Aside};

const RETRY_CHOICES: [u32; 6] = [0, 1, 2, 3, 5, 10];
const TIME_LIMITS: [u64; 6] = [60, 300, 600, 1_200, 1_800, 3_000];

fn minutes(seconds: u64) -> String {
    match seconds / 60 {
        0 => format!("{seconds} s"),
        whole if seconds.is_multiple_of(60) => format!("{whole} min"),
        whole => format!("{whole} min {} s", seconds % 60),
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
        Options::named(gates.retries, &RETRY_CHOICES, |count| count.to_string()),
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
            || "Retries",
            Aside::told("How often the agent may try again after a failure"),
            retries,
            cx,
        ),
        page::setting(|| "Time", Aside::told("For all checks together"), time, cx),
    ]
}
