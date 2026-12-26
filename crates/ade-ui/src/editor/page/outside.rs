use std::path::{Path, PathBuf};

use gpui_kit::component::input::RopeExt as _;
use gpui_kit::{App, Context, Window};

use super::CodePage;
use super::leaving::page;
use crate::outside::{self, Outside};

pub(crate) fn programs(cx: &App) -> Vec<Outside> {
    let last = page(cx).and_then(|page| page.read(cx).opens_in.clone());
    outside::found(last.as_deref(), cx)
}

pub(crate) fn opens_outside(with: Option<Outside>, path: &Path, window: &mut Window, cx: &mut App) {
    match (with, page(cx)) {
        (Some(outside), Some(page)) => page.update(cx, |page, cx| {
            page.opens_in_a_program(outside, path.to_owned(), window, cx);
        }),
        _ => cx.open_with_system(path),
    }
}

impl CodePage {
    fn opens_in_a_program(
        &mut self,
        outside: Outside,
        path: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let front = self.front().map(|front| front.read(cx));
        let field = front
            .filter(|front| front.path() == path)
            .and_then(|front| front.field());
        let place = field.map(|field| {
            let field = field.read(cx);
            let text = field.text();
            let point = text.offset_to_point(field.cursor());
            let start = text.line_start_offset(point.row);
            let before = text.slice(start..field.cursor()).to_string();
            (point.row + 1, before.chars().count() + 1)
        });
        self.opens_in = Some(outside.known.name.to_owned());
        self.remembers_soon(cx);
        outside::opens(outside, path, place, window, cx);
    }

    pub fn opens_the_front_outside(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(path) = self.path_in_front().map(Path::to_owned) else {
            return;
        };
        let first = outside::found(self.opens_in.as_deref(), cx)
            .into_iter()
            .next();
        match first {
            Some(first) => self.opens_in_a_program(first, path, window, cx),
            None => cx.open_with_system(&path),
        }
    }
}
