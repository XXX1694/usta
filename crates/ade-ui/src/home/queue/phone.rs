use ade_core::{PhoneLack, QueueDo, QueueStep, QueueTaskId, QueuedTask};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{PopupMenu, PopupMenuItem};
use gpui_kit::component::{ActiveTheme, Sizable as _, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, Entity, Pixels, SharedString, TestSupportExt, div};

use crate::closed::Part;
use crate::cockpit::Cockpit;
use crate::phone::{reason, why};
use crate::tokens::{Type, press, size};
use crate::widgets::inline_icon;
use crate::words::Words as _;
use crate::{fill, ids, prefs};

#[derive(Clone)]
pub(super) struct Night {
    lack: PhoneLack,
}

impl Night {
    pub(super) fn of(cockpit: &Cockpit, cx: &App) -> Option<Self> {
        let lack = cockpit.night_without_the_phone(cx)?;
        Some(Self { lack })
    }

    pub(super) fn height() -> Pixels {
        size::ROW.px()
    }

    pub(super) fn drawn(&self, cockpit: &Entity<Cockpit>, cx: &App) -> Div {
        let told = SharedString::from(say::phone::tonight_without(why(&self.lack)));
        let quiet = cx.theme().muted_foreground;
        let line = h_flex().w_full().h(size::ROW);
        let Some(act) = reason(&self.lack).act else {
            let told = div().type_meta().text_color(quiet).child(told);
            return line.child(told.id(ids::PHONE_NIGHT).test_support());
        };
        let cockpit = cockpit.clone();
        let mends = Button::new(ids::PHONE_NIGHT)
            .small()
            .label(told)
            .word(quiet, cx)
            .ml(-press::PAD_SM)
            .child(inline_icon(IconName::ChevronRight).text_color(fill::idle(cx)))
            .on_click(move |_, window, cx| {
                cockpit.update(cx, |cockpit, cx| {
                    cockpit.mends_the_phone(&act, window, cx);
                });
            });
        line.child(mends)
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
