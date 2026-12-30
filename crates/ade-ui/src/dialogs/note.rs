use gpui_kit::prelude::*;
use gpui_kit::{IntoElement, SharedString, TestSupportExt, div};

use crate::ids;

pub(super) fn said(note: SharedString) -> impl IntoElement + use<> {
    div()
        .id(ids::QUESTION_NOTE)
        .aria_label(note.clone())
        .child(note)
        .test_support()
}
