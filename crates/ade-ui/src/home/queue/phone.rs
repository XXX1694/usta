use ade_core::{PhoneLack, QueueDo, QueueStep, QueueTaskId, QueuedTask};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::menu::{PopupMenu, PopupMenuItem};
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Entity, Pixels, SharedString, TestSupportExt, div};

use crate::closed::Part;
use crate::cockpit::Cockpit;
use crate::phone::{reason, why};
use crate::tokens::{Type, size, space};
use crate::widgets::inline_icon;
use crate::{fill, ids, prefs};

#[derive(Clone)]
pub(super) struct Night {
    lack: Option<PhoneLack>,
}

impl Night {
    pub(super) fn of(cockpit: &Cockpit) -> Option<Self> {
        let lack = cockpit.night_without_the_phone()?;
        Some(Self { lack: Some(lack) })
    }

    pub(super) fn height(&self) -> Pixels {
        match self.lack {
            Some(_) => size::ROW.px(),
            None => Pixels::ZERO,
        }
    }

    pub(super) fn drawn(
        &self,
        cockpit: &Entity<Cockpit>,
        cx: &App,
    ) -> Option<impl IntoElement + use<>> {
        let lack = self.lack.as_ref()?;
        let told = SharedString::from(say::phone::tonight_without(why(lack)));
        let act = reason(lack).act;
        let (cockpit, quiet) = (cockpit.clone(), cx.theme().muted_foreground);
        let line = h_flex()
            .id(ids::PHONE_NIGHT)
            .w_full()
            .h(size::ROW)
            .gap(space::S1)
            .type_meta()
            .text_color(quiet)
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .child(told.clone())
                    .test_text(told),
            );
        Some(match act {
            Some(act) => line
                .cursor_pointer()
                .child(inline_icon(IconName::ChevronRight).text_color(fill::idle(cx)))
                .on_click(move |_, window, cx| {
                    cockpit.update(cx, |cockpit, cx| {
                        cockpit.mends_the_phone(&act, window, cx);
                    });
                })
                .test_support(),
            None => line.test_support(),
        })
    }
}

pub(super) fn switch(menu: PopupMenu, cx: &App) -> PopupMenu {
    if !Part::Phone.is_open() {
        return menu;
    }
    let is_on = prefs::read(cx).queue_phone;
    let item = PopupMenuItem::new(say::phone::answer_from_the_phone()).checked(is_on);
    let item = item.on_click(move |_, _, cx| {
        prefs::change(cx, |prefs| prefs.queue_phone = !is_on);
    });
    menu.separator().item(item)
}

pub(super) fn word(task: &QueuedTask) -> Option<&'static str> {
    match task.phone.filter(|_| Part::Phone.is_open())? {
        true => Some(say::phone::on_the_phone()),
        false => Some(say::phone::not_on_the_phone()),
    }
}

pub(super) fn turns(
    menu: PopupMenu,
    cockpit: &Entity<Cockpit>,
    id: QueueTaskId,
    cx: &App,
) -> PopupMenu {
    let view = cockpit.read(cx);
    let task = view.state().queue().task(id);
    let task = task.filter(|task| task.step == QueueStep::Waiting && Part::Phone.is_open());
    let Some(task) = task else {
        return menu;
    };
    let usual = prefs::read(cx).queue_phone;
    let is_on = task.phone.unwrap_or(usual);
    let mut draft = task.draft();
    draft.phone = Some(!is_on).filter(|wanted| *wanted != usual);
    let cockpit = cockpit.clone();
    let item = PopupMenuItem::new(say::phone::answer_from_the_phone()).checked(is_on);
    let item = item.on_click(move |_, _, cx| {
        let edit = QueueDo::Edit(id, draft.clone());
        cockpit.update(cx, |cockpit, cx| cockpit.tells_the_queue(edit, cx));
    });
    menu.separator().item(item)
}
