use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{IntoElement, SharedString, TestSupportExt};

use crate::ids;
use crate::tokens::space;

const PARAGRAPH: &str = "\n\n";

pub(super) fn said(note: SharedString) -> impl IntoElement + use<> {
    let paragraphs = note.split(PARAGRAPH).map(str::to_owned);
    let paragraphs: Vec<SharedString> = paragraphs.map(Into::into).collect();
    v_flex()
        .id(ids::QUESTION_NOTE)
        .aria_label(note)
        .pt(space::S1)
        .gap(space::S3)
        .children(paragraphs)
        .test_support()
}
