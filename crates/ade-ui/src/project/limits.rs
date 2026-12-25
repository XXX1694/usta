use ade_core::ProjectId;
use ade_project::Gates;
use ade_words as say;
use gpui_kit::{App, Context, Div, Stateful};

use super::ProjectView;
use crate::choice::{Hang, Options, choice};
use crate::ids;
use crate::page::{self, Aside};

const RETRY_CHOICES: [u32; 6] = [0, 1, 2, 3, 5, 10];
const TIME_LIMITS: [u64; 6] = [60, 300, 600, 1_200, 1_800, 3_000];

fn minutes(seconds: u64) -> String {
    match seconds / 60 {
        0 => say::units::seconds(seconds),
        whole if seconds.is_multiple_of(60) => say::units::whole_minutes(whole),
        whole => say::project::minutes_and_seconds(whole, seconds % 60),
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
            say::project::retries,
            Aside::told(say::project::how_often_agent_may()),
            retries,
            cx,
        ),
        page::setting(
            say::project::time,
            Aside::told(say::project::for_all_checks_together()),
            time,
            cx,
        ),
    ]
}
