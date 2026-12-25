use std::path::{Path, PathBuf};

use ade_files::{Access, Found, Span, Spans, open};
use gpui_kit::component::input::Rope;
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Window};

use super::CodePage;
use super::leaving::page;
use super::sweeping::{Origin, Stood, Sweep, says_what_was_left};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NewLine {
    pub(crate) path: PathBuf,
    pub(crate) line: usize,
    pub(crate) was: String,
    pub(crate) now: String,
}

fn edits(text: &str, new: &NewLine) -> Option<Spans> {
    let before = text.split_inclusive('\n').take(new.line.checked_sub(1)?);
    let start: usize = before.map(str::len).sum();
    let line = text.get(start..)?.lines().next()?;
    (line == new.was.trim_end_matches('\r')).then_some(())?;
    let span = Span {
        old: start..start + line.len(),
        new: new.now.clone(),
    };
    Spans::new(vec![span], text).ok()
}

fn sweep(new: &NewLine, opened: Option<Rope>) -> Option<Sweep> {
    let (edits, stood) = match opened {
        Some(text) => (edits(&text.to_string(), new)?, Stood::Open(text)),
        None => match open(&new.path) {
            Ok(Found::Text(found)) if found.access == Access::Free => {
                (edits(&found.text, new)?, Stood::Closed(Box::new(found)))
            }
            _ => return None,
        },
    };
    Some(Sweep {
        path: new.path.clone(),
        places: 1,
        edits,
        stood,
    })
}

pub(crate) fn changes_a_line(new: NewLine, window: &mut Window, cx: &mut App) {
    if let Some(page) = page(cx) {
        page.update(cx, |page, cx| page.changes_a_line(new, window, cx));
    }
}

impl CodePage {
    fn changes_a_line(&mut self, new: NewLine, window: &mut Window, cx: &mut Context<Self>) {
        let opened = self.opened_text(&new.path, cx);
        let made = cx.background_spawn(async move {
            let made = sweep(&new, opened);
            (new.path, made)
        });
        cx.spawn_in(window, async move |page, cx| {
            let (path, made) = made.await;
            cx.update(|window, cx| match made {
                Some(sweep) => {
                    page.update(cx, |page, cx| {
                        page.sweeps_from(Origin::Elsewhere, vec![sweep], window, cx)
                            .detach();
                    })
                    .ok();
                }
                None => says_what_was_left(&[path], window, cx),
            })
            .ok();
        })
        .detach();
    }

    fn opened_text(&self, path: &Path, cx: &App) -> Option<Rope> {
        let field = self.document(path)?.read(cx).field()?;
        Some(field.read(cx).text().clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn new(line: usize, was: &str) -> NewLine {
        NewLine {
            path: "/a".into(),
            line,
            was: was.into(),
            now: "2!".into(),
        }
    }

    #[test]
    fn a_line_is_changed_only_if_it_is_still_the_one_that_was_seen() {
        let text = "one\ntwo\n\nthree";
        let change = |line, was: &str| edits(text, &new(line, was))?.apply(text);
        assert_eq!(change(2, "two").as_deref(), Some("one\n2!\n\nthree"));
        assert_eq!(change(2, "two\r").as_deref(), Some("one\n2!\n\nthree"));
        assert_eq!(change(3, "").as_deref(), Some("one\ntwo\n2!\nthree"));
        assert_eq!(change(4, "three").as_deref(), Some("one\ntwo\n\n2!"));
        for (line, was) in [(1, "two"), (0, "one"), (9, "one")] {
            assert_eq!(change(line, was), None);
        }
    }
}
