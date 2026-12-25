use ade_core::{QueueDo, RoutineDo, time};
use ade_words as say;
use chrono::{DateTime, Utc};
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Div, ElementId, SharedString, TestSupportExt, div};

use super::{NewTaskForm, Purpose};
use crate::folio::labelled;
use crate::page::hint;
use crate::queue::{self, routine};
use crate::tokens::{Type, press, size, space};
use crate::words::Words as _;
use crate::{ids, queue::routine::when};

const SHOWN: usize = 3;

struct Added {
    at: DateTime<Utc>,
    id: ElementId,
    name: SharedString,
    when: Option<SharedString>,
    undo: QueueDo,
}

impl NewTaskForm {
    fn added(&self, cx: &App) -> Vec<Added> {
        let queue = self.cockpit.read(cx).state().queue();
        let is_ours = |at: DateTime<Utc>| at >= self.opened_at;
        let tasks = queue.not_over().filter(|task| task.call.is_none());
        let tasks = tasks.map(|task| Added {
            at: task.created_at,
            id: ids::new_task_added(task.id),
            name: queue::name(task).into(),
            when: None,
            undo: QueueDo::Remove(task.id),
        });
        let routines = queue.routines().iter().map(|known| Added {
            at: known.created_at,
            id: ids::new_task_scheduled(known.id),
            name: routine::name(known).into(),
            when: Some(when(known, time::now()).into()),
            undo: QueueDo::Routine(RoutineDo::Remove(known.id)),
        });
        let mut added: Vec<Added> = tasks.chain(routines).filter(|it| is_ours(it.at)).collect();
        added.sort_by_key(|added| added.at);
        added
    }

    pub(super) fn added_rows(&self, cx: &Context<Self>) -> Option<Div> {
        if self.purpose != Purpose::Add {
            return None;
        }
        let added = self.added(cx);
        let takes_back = added.last()?.undo.clone();
        let theme = cx.theme();
        let undo = Button::new(ids::NEW_TASK_UNDO)
            .label(say::queue::undo())
            .word(theme.foreground, cx)
            .mr(-press::PAD)
            .on_click(cx.listener(move |form, _, _, cx| {
                let wants = takes_back.clone();
                form.cockpit
                    .update(cx, |it, cx| it.tells_the_queue(wants, cx));
            }));
        let mut undo = Some(undo);
        let more = added.len().saturating_sub(SHOWN);
        let rows = added.into_iter().rev().take(SHOWN).map(|added| {
            let when = added.when.map(|when| {
                let quiet = div().flex_none().type_meta().tabular();
                quiet.text_color(theme.muted_foreground).child(when)
            });
            h_flex()
                .id(added.id)
                .w_full()
                .h(size::ROW_SM)
                .gap(space::S3)
                .type_body()
                .child(div().flex_1().min_w_0().truncate().child(added.name))
                .children(when)
                .children(undo.take())
                .test_support()
        });
        let rows: Vec<_> = rows.collect();
        let more = (more > 0).then(|| hint(say::queue::and_more(more), cx));
        let list = v_flex().w_full().children(rows).children(more);
        Some(labelled(say::queue::in_the_queue_now(), list, cx).pt(space::S2))
    }
}
