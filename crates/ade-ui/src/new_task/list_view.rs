use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::{ActiveTheme, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, ElementId, Role, SharedString, TestSupportExt, div};

use super::NewTaskForm;
use super::issue::Sighted;
use super::list::{List, Row};
use crate::ids;
use crate::page::hint;
use crate::theme::layout;
use crate::tokens::{Type, press, space};
use crate::widgets::plain;
use crate::words::Words as _;

const BETWEEN: &str = " · ";

impl Row {
    fn name(&self) -> SharedString {
        let taken = self.issue.as_ref().and_then(|sighted| sighted.taken());
        let taken = taken.map(|issue| &issue.link);
        let of_the_issue = taken.filter(|link| !link.title.trim().is_empty());
        of_the_issue.map_or_else(
            || self.text.clone().into(),
            |link| format!("{} #{}", link.title.trim(), link.id.number).into(),
        )
    }
}

impl NewTaskForm {
    fn told_of(&self, row: &Row, cx: &App) -> Option<SharedString> {
        let sighted = row.issue.as_ref()?;
        let branch = || {
            let taken = sighted.taken().filter(|_| self.works_in_a_new_copy(cx))?;
            Some(say::issue::on_the_branch(&taken.branch))
        };
        sighted
            .found
            .told(&sighted.id)
            .or_else(branch)
            .map(Into::into)
    }

    fn row_of_the_list(
        &self,
        at: usize,
        row: &Row,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let (name, is_wanted) = (row.name(), row.is_wanted);
        let tick = Checkbox::new(ids::new_task_row(at))
            .small()
            .flex_none()
            .accessibility_label(name.clone())
            .checked(is_wanted)
            .on_click(cx.listener(move |form, checked: &bool, _, cx| {
                form.turns_a_row(at, *checked, cx);
            }));
        let quiet = cx.theme().muted_foreground;
        let words = div()
            .id(ids::new_task_row_words(at))
            .w_full()
            .type_body()
            .line_clamp(2)
            .cursor_pointer()
            .when(!is_wanted, |words| words.text_color(quiet))
            .child(plain(name))
            .on_click(cx.listener(move |form, _, _, cx| {
                form.turns_a_row(at, !is_wanted, cx);
            }));
        let quietly = |id: ElementId, told: SharedString| {
            hint(told.clone(), cx)
                .id(id)
                .role(Role::Status)
                .aria_label(told)
                .test_support()
        };
        let told = self.told_of(row, cx);
        let told = told.map(|told| quietly(ids::new_task_row_told(at), told));
        let beware = row.issue.as_ref().map(Sighted::beware).unwrap_or_default();
        let beware = (!beware.is_empty())
            .then(|| quietly(ids::new_task_row_beware(at), beware.join(BETWEEN).into()));
        h_flex()
            .w_full()
            .items_start()
            .gap(space::S3)
            .child(tick)
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .child(words)
                    .children(told)
                    .children(beware),
            )
    }

    pub(super) fn rows_of(&self, list: &List, cx: &Context<Self>) -> impl IntoElement + use<> {
        let rows = list.rows.iter().enumerate();
        let rows: Vec<_> = rows
            .map(|(at, row)| self.row_of_the_list(at, row, cx))
            .collect();
        let as_one = Button::new(ids::NEW_TASK_AS_ONE)
            .label(say::queue::keep_as_one())
            .word(cx.theme().muted_foreground, cx)
            .ml(-press::PAD)
            .on_click(cx.listener(|form, _, window, cx| form.keeps_it_as_one(window, cx)));
        let rows = v_flex()
            .id(ids::NEW_TASK_LIST)
            .role(Role::Group)
            .aria_label(say::queue::tasks_of_the_list())
            .w_full()
            .max_h(layout::ISSUE_ROOM)
            .overflow_y_scroll()
            .gap(space::S2)
            .children(rows)
            .test_support();
        v_flex()
            .w_full()
            .gap(space::S1)
            .child(rows)
            .child(h_flex().child(as_one))
    }
}
