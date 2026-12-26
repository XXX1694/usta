use ade_core::{Folder, VariantGroupId, VariantsDo, WhyStays};
use ade_words as say;
use chrono::{DateTime, Utc};
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, Entity};

use crate::cockpit::Cockpit;
use crate::dialogs::{Question, Weight, ask};
use crate::ids;
use crate::tokens::space;
use crate::variants::words::{day, why_it_stays};
use crate::words::Words as _;

pub(super) struct Lies {
    group: VariantGroupId,
    no: u8,
    until: Option<DateTime<Utc>>,
    stays: Option<WhyStays>,
    is_whole: bool,
}

pub(super) fn lost_variant(cockpit: &Cockpit, holder: Option<&str>) -> Option<Lies> {
    let session = holder?.parse().ok()?;
    let group = cockpit.state().ways().of_session(session)?;
    let variant = group.of_session(session)?;
    if !group.is_decided() || group.chosen == Some(variant.no) {
        return None;
    }
    let stays = match &variant.folder {
        Folder::Stays(why) => Some(why.clone()),
        Folder::Here | Folder::ComesBack(_) | Folder::NotBack(_) => None,
        Folder::Gone(_) | Folder::WithThePerson => return None,
    };
    Some(Lies {
        group: group.id,
        no: variant.no,
        until: variant.kept.as_ref().map(|kept| kept.leaves_at),
        stays,
        is_whole: !variant.folder.is_gone(),
    })
}

impl Lies {
    pub(super) fn told(&self) -> String {
        match (&self.stays, self.until) {
            _ if !self.is_whole => say::variants::did_not_come_back(self.no),
            (Some(why), _) => why_it_stays(self.no, why),
            (None, Some(until)) => say::variants::kept_until(day(until)),
            (None, None) => say::variants::variant(self.no),
        }
    }

    pub(super) fn answers(self, cockpit: &Entity<Cockpit>, cx: &App) -> Option<Div> {
        if !self.is_whole {
            return None;
        }
        let (group, no, ink) = (self.group, self.no, cx.theme().foreground);
        let (removes, keeps) = (cockpit.clone(), cockpit.clone());
        let remove = Button::new(ids::variants_let_go(group, no))
            .label(say::variants::remove())
            .word(ink, cx)
            .on_click(move |_, window, cx| {
                let question = Question {
                    title: say::variants::remove_question(no).into(),
                    note: say::variants::remove_note().into(),
                    answer: say::variants::remove_yes(),
                    weight: Weight::Destructive,
                };
                let cockpit = removes.clone();
                ask(question, window, cx, move |_, cx| {
                    cockpit.update(cx, |cockpit, cx| {
                        cockpit.tells_the_variants(VariantsDo::TakeAway { group, no }, cx);
                    });
                });
            });
        let keep = self.stays.is_some().then(|| {
            Button::new(ids::variants_kept(group, no))
                .label(say::variants::keep())
                .word(ink, cx)
                .on_click(move |_, _, cx| {
                    keeps.update(cx, |cockpit, cx| {
                        let left = VariantsDo::LeaveToThePerson { group, no };
                        cockpit.tells_the_variants(left, cx);
                    });
                })
        });
        Some(
            h_flex()
                .flex_none()
                .mx(-space::S2)
                .child(remove)
                .children(keep),
        )
    }
}
