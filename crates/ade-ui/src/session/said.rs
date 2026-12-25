use std::sync::Arc;

use ade_core::EventId;
use ade_words as say;
use gpui_kit::base::{MarkdownExtensions, TextView};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::{App, ImageCacheError, ImageSource, SharedUri, Window};

use super::paths::{drawn_link, opens, told};
use super::setting::{arriving, setting};
use crate::drawing::{Drawn, drawn};
use crate::ids;
use crate::look::ActiveLook as _;
use crate::tokens::drawing::ROOMS;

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
        .link(drawn_link)
        .on_link_click(|address, _, _, cx| opens(address, cx))
        .link_tooltip(|address, window, cx| Tooltip::new(told(address)).build(window, cx))
        .image_source(|_: &SharedUri| never_loaded())
        .shared_code_block_highlighter(Arc::clone(&cx.look().highlighter))
}

fn never_loaded() -> ImageSource {
    ImageSource::from(|_: &mut Window, _: &mut App| {
        Some(Err(ImageCacheError::Asset(
            say::session::pictures_in_agent_text().into(),
        )))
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

pub fn first_sentences(text: &str) -> String {
    let mut fenced = false;
    let mut told: Vec<String> = Vec::new();
    for line in text.lines().map(str::trim) {
        let is_a_fence = FENCES.iter().any(|fence| line.starts_with(fence));
        fenced ^= is_a_fence;
        let is_plain = line.chars().any(char::is_alphanumeric) && !line.starts_with('#');
        if fenced || is_a_fence || !is_plain {
            continue;
        }
        let is_marked = MARKS.iter().any(|mark| line.starts_with(mark));
        if is_marked && !told.is_empty() {
            break;
        }
        told.push(unmarked(line));
    }
    match told.is_empty() {
        true => first_words(text),
        false => told.join(" "),
    }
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
    use super::{first_sentences, first_words};

    #[test]
    fn the_first_sentences_leave_out_headings_code_and_lists() {
        let told =
            "# Done\n\nAll `8` tests pass.\n\n```\nok\n```\nOne gap is left:\n- negative\n\nBye.";
        assert_eq!(first_sentences(told), "All 8 tests pass. One gap is left:");
        assert_eq!(first_sentences("- one\n- two"), "one");
        assert_eq!(first_sentences("## Only a title"), "Only a title");
        assert_eq!(first_sentences(""), "");
    }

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
