use gpui_kit::{App, Context, Entity};

use super::Bar;
use super::facts::{Reading, Spot};
use crate::editor::facts::{Facts, Speaks, facts};

impl Reading {
    pub(super) fn of_the_code(cx: &App) -> Option<Self> {
        let told = facts(cx);
        if told == Facts::default() {
            return None;
        }
        let speaks = |speaks| matches!(speaks, Speaks::Reading | Speaks::Ready | Speaks::Resting);
        let speaker = told.speaker.filter(|speaker| speaks(speaker.speaks));
        Some(Self {
            errors: speaker.as_ref().map_or(0, |speaker| speaker.errors),
            first_error: speaker.as_ref().and_then(|speaker| speaker.first.clone()),
            server: speaker.map(|speaker| speaker.name.to_owned()),
            place: told.place.map(|place| Spot {
                line: place.line,
                column: place.letter,
            }),
            mode: told.mode,
        })
    }
}

impl Bar {
    pub(super) fn hears_the_code(&mut self, cx: &mut Context<Self>) {
        let front = self.code.read(cx).front();
        let field = front.and_then(|front| front.read(cx).field().cloned());
        let of = field.as_ref().map(Entity::entity_id);
        if self.hears.as_ref().map(|(known, _)| *known) != of {
            self.hears = field.map(|field| {
                let hears = cx.observe(&field, |bar, _, cx| bar.looks_at_the_place(cx));
                (field.entity_id(), hears)
            });
        }
        self.looks_at_the_place(cx);
    }

    fn looks_at_the_place(&mut self, cx: &mut Context<Self>) {
        if self.reading.is_none() && Reading::of_the_code(cx) != self.facts.reading {
            self.looks(cx);
        }
    }
}
