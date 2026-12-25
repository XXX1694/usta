use std::collections::HashMap;
use std::ops::Range;
use std::path::{Path, PathBuf};

use ade_files::search::{Ask, Hit, Search};
use ade_files::{Access, Found, open};
use gpui_kit::component::input::Rope;
use gpui_kit::prelude::*;
use gpui_kit::{Context, Window};

use super::super::page::CodePage;
use super::super::page::sweeping::{Stood, Sweep, says_what_was_left};

type Chosen = Vec<(PathBuf, Vec<Hit>)>;

fn swapped(
    (root, ask, with): (&Path, &Ask, &str),
    chosen: Chosen,
    texts: &HashMap<PathBuf, Rope>,
) -> (Vec<Sweep>, Vec<PathBuf>) {
    let Ok(search) = Search::new(root, ask) else {
        return (Vec::new(), Vec::new());
    };
    let (mut sweeps, mut left) = (Vec::new(), Vec::new());
    for (path, hits) in chosen {
        let read = match texts.get(&path) {
            Some(text) => Some((text.to_string().into(), Stood::Open(text.clone()))),
            None => match open(&path) {
                Ok(Found::Text(opened)) if opened.access == Access::Free => {
                    let text = opened.text.clone();
                    Some((text, Stood::Closed(Box::new(opened))))
                }
                _ => None,
            },
        };
        let made = read.and_then(|(text, stood)| Some((search.edits(&text, &hits, with)?, stood)));
        match made {
            Some((edits, stood)) => sweeps.push(Sweep {
                path,
                places: hits.iter().map(|hit| hit.places.len()).sum(),
                edits,
                stood,
            }),
            None => left.push(path),
        }
    }
    (sweeps, left)
}

pub(super) fn new_line(search: &Search, hit: &Hit, with: &str) -> (String, Vec<Range<usize>>) {
    let (mut line, mut lit, mut at) = (String::new(), Vec::new(), 0);
    for place in &hit.lit {
        line.push_str(&hit.shown[at..place.start]);
        let start = line.len();
        line.push_str(&search.instead(&hit.shown, place, with));
        lit.push(start..line.len());
        at = place.end;
    }
    line.push_str(&hit.shown[at..]);
    (line.replace('\n', " "), lit)
}

impl CodePage {
    pub fn goes_on_to_swap(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let texts = self.opened_texts(cx);
        let Some(hunt) = &mut self.hunt else {
            return;
        };
        if !hunt.model.is_replacing() {
            hunt.model.replaces(true);
            let instead = hunt.instead.clone();
            instead.update(cx, |instead, cx| instead.focus(window, cx));
            return cx.notify();
        }
        if hunt.is_running || hunt.is_old {
            return;
        }
        let files = hunt.model.files().iter();
        let chosen = files.map(|file| (hunt.root.join(&file.path), file.chosen()));
        let chosen: Chosen = chosen.filter(|(_, hits)| !hits.is_empty()).collect();
        if chosen.is_empty() {
            return;
        }
        let (root, ask) = (hunt.root.clone(), hunt.ask(cx));
        let with = hunt.instead.read(cx).value().to_string();
        let made =
            cx.background_spawn(async move { swapped((&root, &ask, &with), chosen, &texts) });
        cx.spawn_in(window, async move |page, cx| {
            let (sweeps, left) = made.await;
            cx.update(|window, cx| {
                says_what_was_left(&left, window, cx);
                page.update(cx, |page, cx| {
                    page.sweeps(sweeps, window, cx).detach();
                })
                .ok();
            })
            .ok();
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_line_is_shown_with_what_was_put_into_it() {
        let ask = Ask {
            words: r"(\w+)_id".into(),
            is_an_expression: true,
            ..Ask::default()
        };
        let search = Search::new(Path::new(""), &ask).unwrap();
        let hit = &search.in_text("  let a = shop_id + trip_id;\n")[0];
        let (line, lit) = new_line(&search, hit, "id_of_$1");
        assert_eq!(line, "let a = id_of_shop + id_of_trip;");
        let lit: Vec<&str> = lit.into_iter().map(|place| &line[place]).collect();
        assert_eq!(lit, ["id_of_shop", "id_of_trip"]);
    }
}
