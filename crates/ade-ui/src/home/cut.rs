use gpui_kit::component::ActiveTheme;
use gpui_kit::{App, FontWeight, Pixels, SharedString, Window};

use crate::tokens::face;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Cut {
    pub(super) shown: SharedString,
    pub(super) lines: usize,
    pub(super) hidden: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Face {
    Words,
    Code,
}

fn folded(text: &str, wraps: &[Vec<usize>], most: usize) -> Cut {
    let total: usize = wraps.iter().map(|wraps| wraps.len() + 1).sum();
    let (mut shown, mut lines) = (String::new(), 0);
    for (line, wraps) in text.split('\n').zip(wraps) {
        let left = most - lines;
        if left == 0 {
            break;
        }
        let taken = left.min(wraps.len() + 1);
        let end = wraps.get(taken - 1).copied().unwrap_or(line.len());
        if lines > 0 {
            shown.push('\n');
        }
        shown.push_str(line[..end].trim_end());
        lines += taken;
    }
    let whole = shown.trim_end_matches('\n');
    let blank = shown.len() - whole.len();
    Cut {
        shown: SharedString::from(whole.to_owned()),
        lines: lines - blank,
        hidden: total - (lines - blank),
    }
}

pub(super) fn cut(
    text: &str,
    face: Face,
    most: usize,
    width: Pixels,
    window: &Window,
    cx: &App,
) -> Cut {
    let mut style = window.text_style();
    let (family, size) = match face {
        Face::Words => (cx.theme().font_family.clone(), face::BODY),
        Face::Code => (cx.theme().mono_font_family.clone(), face::META),
    };
    style.font_family = family;
    style.font_weight = FontWeight::NORMAL;
    let run = style.to_run(text.len());
    let system = window.text_system();
    let shaped = system.shape_text(text.to_owned().into(), size.px(), &[run], Some(width), None);
    let wraps: Vec<Vec<usize>> = match &shaped {
        Ok(lines) => lines
            .iter()
            .map(|line| {
                let starts = line.wrap_boundaries().iter();
                let starts = starts.map(|at| line.runs()[at.run_ix].glyphs[at.glyph_ix].index);
                starts.collect()
            })
            .collect(),
        Err(_) => text.split('\n').map(|_| Vec::new()).collect(),
    };
    folded(text, &wraps, most)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(text: &str, wraps: &[&[usize]], most: usize) -> (String, usize, usize) {
        let wraps: Vec<Vec<usize>> = wraps.iter().map(|wraps| wraps.to_vec()).collect();
        let cut = folded(text, &wraps, most);
        (cut.shown.to_string(), cut.lines, cut.hidden)
    }

    #[test]
    fn what_fits_is_whole() {
        assert_eq!(told("npm test", &[&[]], 2), ("npm test".into(), 1, 0));
        assert_eq!(told("a\nb", &[&[], &[]], 2), ("a\nb".into(), 2, 0));
        assert_eq!(told("one two", &[&[4]], 2), ("one two".into(), 2, 0));
    }

    #[test]
    fn what_does_not_fit_says_how_many_lines_are_missing() {
        let four: [&[usize]; 4] = [&[], &[], &[], &[]];
        assert_eq!(told("a\nb\nc\nd", &four, 2), ("a\nb".into(), 2, 2));
        assert_eq!(told("a\n\nc\nd", &four, 2), ("a".into(), 1, 3));
        assert_eq!(told("one two six", &[&[4, 8]], 2), ("one two".into(), 2, 1));
        assert_eq!(
            told("a\none two six", &[&[], &[4, 8]], 2),
            ("a\none".into(), 2, 2)
        );
    }
}
