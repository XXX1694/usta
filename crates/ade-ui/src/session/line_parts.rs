use ade_core::EventId;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::h_flex;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, SharedString, TestSupportExt, div};

use crate::ids;
use crate::tokens::size;

const BETWEEN: &str = ", ";

pub(super) fn seen(parts: Vec<String>, text: &str) -> Vec<String> {
    let Some(from) = parts.join(BETWEEN).find(text) else {
        return Vec::new();
    };
    let to = from + text.len();
    let mut starts = 0;
    let within = parts.into_iter().filter_map(|part| {
        let (start, end) = (starts, starts + part.len());
        starts = end + BETWEEN.len();
        let (start_seen, end_seen) = (start.max(from), end.min(to));
        (start_seen < end_seen).then(|| part[start_seen - start..end_seen - start].to_owned())
    });
    within.collect()
}

pub(super) fn drawn(key: EventId, parts: Vec<String>, whole: String) -> AnyElement {
    let whole = SharedString::from(whole);
    let told = whole.clone();
    let parts = parts.into_iter().enumerate().map(|(at, part)| {
        let part = SharedString::from(match at {
            0 => part,
            _ => format!("{BETWEEN}{part}"),
        });
        div()
            .min_w_0()
            .max_w_full()
            .truncate()
            .child(part.clone())
            .test_text(part)
    });
    h_flex()
        .id(ids::row_parts(key))
        .min_w_0()
        .h(size::META_LINE)
        .items_start()
        .flex_wrap()
        .overflow_hidden()
        .aria_label(whole)
        .children(parts)
        .tooltip(move |window, cx| Tooltip::new(told.clone()).build(window, cx))
        .test_support()
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_parts_of_a_line_follow_what_the_sign_left_of_it() {
        let parts = || vec!["Edited 2 files".to_owned(), "ran 1 command".to_owned()];
        let left = |text| seen(parts(), text);
        assert_eq!(left("Edited 2 files, ran 1 command"), parts());
        assert_eq!(left("2 files, ran 1 command"), ["2 files", "ran 1 command"]);
        assert_eq!(left("Edited 2 files, ran 1"), ["Edited 2 files", "ran 1"]);
        assert!(left("something else").is_empty());
    }
}
