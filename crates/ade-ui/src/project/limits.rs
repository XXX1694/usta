use ade_core::ProjectId;
use ade_project::Gates;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu, PopupMenuItem};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Div, Stateful, div};

use super::ProjectView;
use crate::ids;
use crate::page;
use crate::tokens::{Type, width};

const RETRY_CHOICES: [u32; 6] = [0, 1, 2, 3, 5, 10];
const TIME_LIMITS: [u64; 6] = [60, 300, 600, 1_200, 1_800, 3_000];

fn minutes(seconds: u64) -> String {
    match seconds / 60 {
        0 => format!("{seconds} s"),
        whole if seconds.is_multiple_of(60) => format!("{whole} min"),
        whole => format!("{whole} min {} s", seconds % 60),
    }
}

pub(super) fn choice<T: Copy + PartialEq + 'static>(
    id: &'static str,
    label: String,
    choices: Vec<(T, String)>,
    current: T,
    cx: &Context<ProjectView>,
    pick: impl Fn(&mut ProjectView, T, &mut Context<ProjectView>) + Clone + 'static,
) -> impl IntoElement {
    let view = cx.weak_entity();
    Button::new(id)
        .outline()
        .w(width::CHOICE)
        .accessibility_label(label.clone())
        .child(div().type_meta().child(label))
        .dropdown_caret(true)
        .dropdown_menu(move |menu, _, _| {
            choices.iter().fold(menu, |menu, (value, label)| {
                let (view, pick, value) = (view.clone(), pick.clone(), *value);
                menu.item(
                    PopupMenuItem::new(label.clone())
                        .checked(value == current)
                        .on_click(move |_, _, cx| {
                            view.update(cx, |this, cx| pick(this, value, cx)).ok();
                        }),
                )
            })
        })
}

pub(super) fn limit_rows(
    project: ProjectId,
    gates: &Gates,
    cx: &Context<ProjectView>,
) -> [Stateful<Div>; 2] {
    let tries = |count: u32| match count {
        0 => "No more tries".to_owned(),
        1 => "1 more try".to_owned(),
        many => format!("{many} more tries"),
    };
    let retries = choice(
        ids::CHECKS_RETRIES,
        tries(gates.retries),
        RETRY_CHOICES
            .iter()
            .map(|count| (*count, tries(*count)))
            .collect(),
        gates.retries,
        cx,
        move |this, retries, cx| this.set_retries(project, retries, cx),
    );
    let time = choice(
        ids::CHECKS_TIME_LIMIT,
        minutes(gates.timeout_seconds),
        TIME_LIMITS
            .iter()
            .map(|limit| (*limit, minutes(*limit)))
            .collect(),
        gates.timeout_seconds,
        cx,
        move |this, seconds, cx| this.set_time_limit(project, seconds, cx),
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
