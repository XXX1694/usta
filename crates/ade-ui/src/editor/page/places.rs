use ade_files::Choice;
use gpui_kit::{App, Context, Entity, Window};

use super::CodePage;
use crate::editor::beside::Block;
use crate::editor::document::{Document, Kind};
use crate::editor::settle::Pick;
use crate::editor::{peek, sites};

impl CodePage {
    pub(super) fn places_in(
        &self,
        document: &Entity<Document>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<Block> {
        let is_in_three = self.lays_out_the_merge(document, window, cx);
        let who = self.who_changed(document, cx);
        let other = document.read(cx).merges_with().map(str::to_owned);
        let names = other
            .as_deref()
            .map(|other| self.names_of_the_sides(other, cx));
        let names = names.filter(|names| names.all.is_some());
        let who = other.or(who);
        let mut blocks = match is_in_three {
            true => Vec::new(),
            false => sites::blocks(document, who.as_deref(), names.as_ref(), window, cx),
        };
        if blocks.is_empty() && !is_in_three {
            blocks.extend(peek::peek(document, window, cx));
        }
        let rooms = sites::rooms(&blocks, cx);
        document.update(cx, |document, cx| document.makes_room(rooms, cx));
        blocks
    }

    pub(super) fn place_at_the_cursor(&self, cx: &App) -> Option<usize> {
        let front = self.front()?.read(cx);
        if front.stage().is_some() {
            return Some(front.stands_at());
        }
        let cursor = front.field()?.read(cx).cursor();
        let (kind, _) = front.sites()?;
        front
            .site_at_the_cursor(cursor)
            .filter(|_| kind == Kind::Clash)
    }

    pub fn goes_to_a_place(&mut self, by: isize, cx: &mut Context<Self>) {
        if let Some(front) = self.front().cloned() {
            front.update(cx, |document, cx| document.goes_to_a_site(by, cx));
        }
    }

    pub fn puts_the_change_back_here(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(front) = self.front().cloned() {
            front.update(cx, |document, cx| {
                document.puts_back_what_is_here(window, cx);
            });
        }
    }

    pub fn answers_here(&mut self, choice: Choice, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(at), Some(front)) = (self.place_at_the_cursor(cx), self.front().cloned()) else {
            return;
        };
        front.update(cx, |document, cx| {
            if let Some(place) = document.site_place(at) {
                document.picks(Pick::One(place, choice), window, cx);
            }
        });
    }
}
