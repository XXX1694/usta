use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use ade_files::search::{Hit, hit_at};
use ade_lsp::place::Lines;
use ade_lsp::{Lead, LspError, Target};
use ade_words as say;
use gpui_kit::component::input::Rope;
use gpui_kit::prelude::*;
use gpui_kit::{Context, Window};

use super::ask::spot_of;
use crate::command_palette::{Places, open_places};
use crate::editor::page::{CodePage, known};
use crate::toasts::{self, Toast};

const MOST_PLACES: usize = 1_000;

type Found = (Vec<Target>, Vec<(PathBuf, Hit)>);

fn line_of(target: &Target, text: &str) -> Option<Hit> {
    let lines = Lines::of(text);
    let place = lines.range(&target.place);
    let start = text[..place.start].rfind('\n').map_or(0, |at| at + 1);
    let line = text[start..].lines().next().unwrap_or_default();
    let end = place.end.min(start + line.len()).max(place.start);
    let number = u32::try_from(target.place.start.line + 1).ok()?;
    hit_at(number, line, place.start - start..end - start)
}

fn lines_of(targets: &[Target], unsaved: Vec<(PathBuf, Rope)>) -> Vec<(PathBuf, Hit)> {
    let texts = unsaved.into_iter();
    let mut texts: HashMap<PathBuf, String> =
        texts.map(|(path, text)| (path, text.to_string())).collect();
    let line = |target: &Target| {
        let text = texts
            .entry(target.path.clone())
            .or_insert_with(|| fs::read_to_string(&target.path).unwrap_or_default());
        Some((target.path.clone(), line_of(target, text)?))
    };
    targets.iter().take(MOST_PLACES).filter_map(line).collect()
}

impl CodePage {
    pub fn leads(&mut self, to: Lead, window: &Window, cx: &mut Context<Self>) {
        let Some(front) = self.front().cloned() else {
            return;
        };
        let read = front.read(cx);
        let (Some(field), Some(servers)) = (read.field(), self.tongues.servers()) else {
            return;
        };
        let (path, cursor) = (read.path().to_owned(), field.read(cx).cursor());
        let asked = servers.leads(&path, cursor, to);
        let unsaved = known::unsaved_texts_of(self, cx);
        let found = cx.background_spawn(async move {
            let found = asked.await?;
            let lines = match found.len() {
                0 | 1 => Vec::new(),
                _ => lines_of(&found, unsaved),
            };
            Ok((found, lines))
        });
        let handle = window.window_handle();
        cx.spawn(async move |page, cx| {
            let found = found.await;
            handle
                .update(cx, |_, window, cx| {
                    page.update(cx, |page, cx| page.has_been_led(to, found, window, cx))
                        .ok();
                })
                .ok();
        })
        .detach();
    }

    fn has_been_led(
        &mut self,
        to: Lead,
        found: Result<Found, LspError>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (found, lines) = found.unwrap_or_default();
        match found.as_slice() {
            [] => {
                let front = self.front().map(|front| front.read(cx).path());
                let is_reading = front.is_some_and(|path| self.tongues.is_reading(path));
                let words = match (is_reading, to) {
                    (true, _) => say::code::reads_the_project(),
                    (false, Lead::Definition) => say::code::no_definition(),
                    (false, Lead::References) => say::code::no_references(),
                };
                toasts::push(Toast::info(words), window, cx);
            }
            [only] => {
                let (path, spot) = (only.path.clone(), spot_of(only));
                self.cockpit
                    .update(cx, |cockpit, cx| cockpit.open_at(path, Some(spot), cx));
            }
            _ => {
                let title = match to {
                    Lead::Definition => say::code::so_many_definitions(lines.len()),
                    Lead::References => say::code::so_many_references(lines.len()),
                };
                let (cockpit, places) = (
                    self.cockpit.clone(),
                    Places {
                        title: title.into(),
                        lines,
                    },
                );
                window.defer(cx, move |window, cx| {
                    open_places(&cockpit, places, window, cx);
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use ade_lsp::place::Position;

    use super::*;

    #[test]
    fn a_place_is_shown_by_its_line() {
        let text = "one\n    let \u{446}\u{435}\u{43d}\u{430} = 1;\n";
        let at = |line: usize, wide: usize| Position { line, wide };
        let target = Target {
            path: "/a.rs".into(),
            place: at(1, 8)..at(1, 12),
        };
        let hit = line_of(&target, text).unwrap();
        assert_eq!(hit.line, 2);
        assert_eq!(hit.shown, "let \u{446}\u{435}\u{43d}\u{430} = 1;");
        assert_eq!(
            &hit.shown[hit.lit[0].clone()],
            "\u{446}\u{435}\u{43d}\u{430}"
        );
    }
}
