use gpui_kit::{Pixels, SharedString, TextRun, Window};

use crate::tokens::face;

const MORE: &str = "…";

fn lines(text: &str, runs: &[TextRun], wide: Pixels, window: &Window) -> usize {
    let system = window.text_system();
    let text = SharedString::from(text.to_owned());
    let shaped = system.shape_text(text, face::META.px(), runs, Some(wide), None);
    let counted = |lines: &[gpui_kit::WrappedLine]| {
        let wraps = lines.iter().map(|line| line.wrap_boundaries().len() + 1);
        wraps.sum()
    };
    shaped.map_or(1, |lines| counted(&lines))
}

fn cut_at(text: &str, runs: &[TextRun], end: usize) -> (String, Vec<TextRun>) {
    let mut left = end;
    let mut kept = Vec::new();
    for run in runs {
        let len = run.len.min(left);
        left -= len;
        if len > 0 {
            kept.push(TextRun { len, ..run.clone() });
        }
    }
    if let Some(last) = kept.last_mut() {
        last.len += MORE.len();
    }
    (format!("{}{MORE}", &text[..end]), kept)
}

pub(super) fn within(
    (text, runs): (SharedString, Vec<TextRun>),
    most: usize,
    wide: Pixels,
    window: &Window,
) -> (SharedString, Vec<TextRun>) {
    if lines(&text, &runs, wide, window) <= most {
        return (text, runs);
    }
    let ends: Vec<usize> = text.char_indices().map(|(at, _)| at).skip(1).collect();
    let fits = |end: &usize| {
        let (text, runs) = cut_at(&text, &runs, *end);
        lines(&text, &runs, wide, window) <= most
    };
    let kept = ends.partition_point(fits);
    let end = ends
        .get(kept.saturating_sub(1))
        .copied()
        .unwrap_or_default();
    let (shown, runs) = cut_at(&text, &runs, end);
    (shown.into(), runs)
}

#[cfg(test)]
mod tests {
    use gpui_kit::{Hsla, TestAppContext, font, px};

    use super::*;

    fn run(len: usize) -> TextRun {
        TextRun {
            len,
            font: font(".SystemUIFont"),
            color: Hsla::default(),
            background_color: None,
            underline: None,
            strikethrough: None,
        }
    }

    #[gpui_kit::test]
    fn a_command_is_whole_or_says_that_it_goes_on(cx: &mut TestAppContext) {
        let text = "Wants to run  flutter pub add image_cropper --hosted-url";
        let runs = vec![run(14), run(text.len() - 14)];
        let cx = cx.add_empty_window();
        cx.update(|window, _| {
            let told = || (SharedString::from(text), runs.clone());
            let (whole, kept) = within(told(), 8, px(160.), window);
            assert_eq!((whole.as_ref(), kept.len()), (text, 2));
            let (cut, kept) = within(told(), 2, px(160.), window);
            assert!(cut.ends_with(MORE) && cut.len() < text.len(), "{cut}");
            assert_eq!(kept.iter().map(|run| run.len).sum::<usize>(), cut.len());
            assert!(lines(&cut, &kept, px(160.), window) <= 2);
        });
    }
}
