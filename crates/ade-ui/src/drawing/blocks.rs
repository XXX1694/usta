use ade_draw::{Body, Drawing, mermaid, picture};
use ade_words as say;
use gpui_kit::base::MarkdownExtensions;
use gpui_kit::base::text::MarkdownNode;
use gpui_kit::base::text::markdown_ast::Node;
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, SharedString, Window, div};

use super::laid::Sheet;
use super::plate::Plate;
use crate::code::code_block;
use crate::detail::{DetailLine, LineTone};
use crate::ids;
use crate::tokens::drawing::MORE;
use crate::tokens::{Type, space};

const DRAWN: &str = "drawn";
const UNDRAWN: &str = "undrawn";
const FENCES: [&str; 2] = ["```", "~~~"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Drawn {
    pub room: f32,
    pub arrives: bool,
}

struct Undrawn {
    source: String,
    why: SharedString,
}

fn is_closed(source: &str) -> bool {
    let mut lines = source.trim_end().lines();
    let opened = lines.next().is_some();
    let last = lines.next_back().map(str::trim).unwrap_or_default();
    opened && FENCES.iter().any(|fence| last.starts_with(fence))
}

fn read(lang: &str, source: &str) -> Option<Result<Drawing, String>> {
    match lang {
        "mermaid" => Some(mermaid::read(source).map_err(|why| why.to_string())),
        "svg" => {
            let cleaned = picture::clean(source).map(|cleaned| Drawing {
                title: String::new(),
                says: String::new(),
                body: Body::Picture(cleaned.picture),
            });
            Some(cleaned.map_err(|why| why.to_string()))
        }
        _ => None,
    }
}

pub(crate) fn drawn(extensions: MarkdownExtensions, look: Drawn) -> MarkdownExtensions {
    extensions
        .block_parser(|node, cx| {
            let Node::Code(code) = node else {
                return None;
            };
            let lang = code.lang.as_deref()?.to_ascii_lowercase();
            let source = cx.node_source(node)?;
            if !is_closed(source) {
                return None;
            }
            let node = match read(&lang, &code.value)? {
                Ok(drawing) => {
                    let sheet = Sheet::of(drawing);
                    let spoken = sheet.spoken.clone();
                    MarkdownNode::new(DRAWN, sheet).accessibility_label(spoken)
                }
                Err(why) => MarkdownNode::new(
                    UNDRAWN,
                    Undrawn {
                        source: code.value.clone(),
                        why: say::window::not_drawn(why.trim_end_matches('.')).into(),
                    },
                ),
            };
            Some(node.text(code.value.clone()).markdown(source.to_owned()))
        })
        .block_renderer(DRAWN, move |node, window, cx| {
            let at = node.source_range().map_or(0, |range| range.start);
            match node.data::<Sheet>() {
                Some(sheet) => plate(sheet, at, look, window, cx),
                None => div().into_any_element(),
            }
        })
        .block_renderer(UNDRAWN, |node, _, cx| match node.data::<Undrawn>() {
            Some(undrawn) => told(undrawn, cx).into_any_element(),
            None => div().into_any_element(),
        })
}

fn plate(
    sheet: &Sheet,
    at: usize,
    look: Drawn,
    window: &mut Window,
    cx: &mut App,
) -> gpui_kit::AnyElement {
    let id = ids::drawn_block(&ids::DRAWING.into(), at);
    let own = id.clone();
    let plate = window.use_keyed_state(id, cx, |_, cx| {
        Plate::new(own, sheet.clone(), look.arrives, cx)
    });
    plate.update(cx, |plate, cx| {
        plate.show(sheet.clone(), cx);
        plate.fit(look.room - MORE, cx);
    });
    div().w_full().py(space::S2).child(plate).into_any_element()
}

fn told(undrawn: &Undrawn, cx: &App) -> impl IntoElement + use<> {
    let lines: Vec<DetailLine> = undrawn
        .source
        .lines()
        .map(|line| DetailLine::new(line, LineTone::Plain))
        .collect();
    v_flex()
        .w_full()
        .gap(space::S1)
        .child(code_block(&lines, None, cx))
        .child(
            div()
                .type_meta()
                .text_color(cx.theme().muted_foreground)
                .child(undrawn.why.clone()),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_is_drawn_only_when_it_is_whole() {
        assert!(is_closed("```mermaid\ngraph TD\nA-->B\n```"));
        assert!(!is_closed("```mermaid\ngraph TD\nA-->B"));
        assert!(!is_closed("```mermaid"));
        assert!(read("rust", "fn main() {}").is_none());
        assert!(read("mermaid", "graph TD\nA-->B").unwrap().is_ok());
        let why = read("mermaid", "gantt\n").unwrap().unwrap_err();
        assert!(why.contains("gantt"), "{why}");
    }
}
