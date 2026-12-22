use ade_core::EventId;
use gpui_kit::base::{MarkdownExtensions, TextView};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::{App, ImageCacheError, ImageSource, SharedUri, Window};

use super::setting::{arriving, setting};
use crate::code::markdown_highlighter;
use crate::drawing::{Drawn, drawn};
use crate::format::is_web_address;
use crate::ids;
use crate::tokens::drawing::ROOMS;

const NO_PICTURES: &str = "pictures in agent text are not loaded";

pub(crate) const AS_IT_IS: Drawn = Drawn {
    room: ROOMS.end,
    arrives: false,
};

pub fn said(id: EventId, text: &str, cx: &App) -> TextView {
    let text = TextView::markdown(ids::agent_text(id), text.to_owned());
    dressed(text, AS_IT_IS, cx)
}

pub fn dressed(text: TextView, look: Drawn, cx: &App) -> TextView {
    text.style(setting(cx))
        .motion(arriving(cx.reduce_motion()))
        .markdown_extensions(drawn(MarkdownExtensions::default().raw_html(false), look))
        .link(|link, _| is_web_address(&link.url).then(|| link.clone()))
        .link_tooltip(|address, window, cx| Tooltip::new(address.clone()).build(window, cx))
        .image_source(|_: &SharedUri| never_loaded())
        .shared_code_block_highlighter(markdown_highlighter())
}

fn never_loaded() -> ImageSource {
    ImageSource::from(|_: &mut Window, _: &mut App| {
        Some(Err(ImageCacheError::Asset(NO_PICTURES.into())))
    })
}

const FENCES: [&str; 2] = ["```", "~~~"];
const MARKS: [&str; 5] = ["- ", "* ", "+ ", "> ", "| "];

pub fn first_words(text: &str) -> String {
    let mut fenced = false;
    let mut heading = None;
    for line in text.lines().map(str::trim) {
        if FENCES.iter().any(|fence| line.starts_with(fence)) {
            fenced = !fenced;
            continue;
        }
        if fenced || !line.chars().any(char::is_alphanumeric) {
            continue;
        }
        if line.starts_with('#') {
            heading.get_or_insert_with(|| unmarked(line.trim_start_matches('#')));
            continue;
        }
        return unmarked(line);
    }
    heading.unwrap_or_else(|| text.lines().next().unwrap_or_default().trim().to_owned())
}

fn unmarked(line: &str) -> String {
    let line = MARKS
        .iter()
        .find_map(|mark| line.strip_prefix(mark))
        .unwrap_or(line);
    line.replace("**", "").replace('`', "").trim().to_owned()
}

#[cfg(test)]
mod tests {
    use super::first_words;

    #[test]
    fn a_report_is_summed_up_by_its_first_sentence() {
        assert_eq!(
            first_words("## Summary\n\nAdded `sub(a, b)` to **calc.py**.\n\n- one"),
            "Added sub(a, b) to calc.py."
        );
        assert_eq!(
            first_words("- `words.py` is written"),
            "words.py is written"
        );
        assert_eq!(first_words("```sh\nmake\n```\nIt builds."), "It builds.");
        assert_eq!(first_words("---\n# Done"), "Done");
        assert_eq!(first_words("```\nmake\n```"), "```");
        assert_eq!(first_words(""), "");
    }
}
