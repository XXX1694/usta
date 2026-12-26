use std::path::PathBuf;

use gpui_kit::component::input::RopeExt as _;
use gpui_kit::{App, Context, Entity, Window};

use super::CodePage;
use crate::editor::desk::How;
use crate::editor::document::Document;
use crate::editor::spot::Spot;

fn line_of(document: &Document, cx: &App) -> Option<usize> {
    let field = document.field()?.read(cx);
    let row = field.text().offset_to_point(field.cursor()).row;
    (row > 0).then_some(row + 1)
}

impl CodePage {
    fn twin_of(&self, of: &Entity<Document>, cx: &App) -> Option<PathBuf> {
        let real = of.read(cx).real()?;
        let mut all = self.opened.iter().chain(&self.let_go);
        let twin = all.find(|(_, other)| {
            other.document != *of && other.document.read(cx).real() == Some(real)
        });
        twin.map(|(path, _)| path.clone())
    }

    pub(super) fn gives_way_to_its_twin(
        &mut self,
        of: &Entity<Document>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !of.update(cx, |document, _| document.has_just_arrived()) {
            return false;
        }
        let Some(twin) = self.twin_of(of, cx) else {
            return false;
        };
        let read = of.read(cx);
        let (path, line) = (read.path().to_owned(), line_of(read, cx));
        let is_in_front = self.desk.front() == Some(path.as_path());
        self.disk.leave(&path);
        self.desk.close(&path);
        self.opened.remove(&path);
        if is_in_front {
            self.puts_in_front(&twin, How::ToStay, window, cx);
            if let (Some(line), Some(front)) = (line, self.front().cloned()) {
                front.update(cx, |document, cx| {
                    document.goes_to_a_spot(Spot::line(line), cx);
                });
            }
            if self.focus.is_focused(window) {
                self.takes_the_keyboard(window, cx);
            }
        }
        self.remembers_soon(cx);
        cx.notify();
        true
    }
}
