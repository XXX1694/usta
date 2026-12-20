use ade_core::EventId;
use gpui_kit::base::{MarkdownExtensions, TextView};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::{App, ImageCacheError, ImageSource, SharedUri, Window};

use crate::code::markdown_highlighter;
use crate::format::is_web_address;
use crate::ids;

const NO_PICTURES: &str = "pictures in agent text are not loaded";

pub fn said(id: EventId, text: &str) -> TextView {
    TextView::markdown(ids::agent_text(id), text.to_owned())
        .markdown_extensions(MarkdownExtensions::default().raw_html(false))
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
