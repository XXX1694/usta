mod card;
mod told;

use ade_core::week::{Opened, Week, WeekAsk};
use ade_core::{StoreAsk, StoreTrouble, time};
use chrono::Local;
use gpui_kit::{App, AppContext as _, Task};

use crate::pen::Pen;
use crate::prefs;

pub(crate) use card::{card, takes_the_keys};
pub(crate) use told::{
    AnswerTold, WeekTold, answers_as_text, answers_told, opened_as_text, weeks_told,
};

pub(crate) fn kept(ask: WeekAsk, pen: Option<Pen>, cx: &App) -> Task<bool> {
    cx.background_spawn(async move {
        let Some(pen) = pen else {
            return false;
        };
        let written = pen.writes(StoreAsk::Week { ask }).await;
        match &written {
            Err(error) if error.trouble() != StoreTrouble::HostIsEarlier => {
                tracing::warn!(%error, "what the week holds was not kept");
            }
            _ => {}
        }
        written.is_ok()
    })
}

pub(crate) fn opened(what: Opened, pen: Option<Pen>, cx: &App) {
    let counts = prefs::read(cx).counts_what_opens && prefs::fault(cx).is_none();
    if counts && pen.is_some() {
        let week = Week::of(time::now(), &Local);
        kept(WeekAsk::Opened { week, opened: what }, pen, cx).detach();
    }
}
