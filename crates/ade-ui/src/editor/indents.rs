use gpui_kit::component::input::FoldRange;

const TAB: usize = 4;
const MOST_ROWS: usize = 20_000;

fn indent_of(line: &str) -> Option<usize> {
    let mut indent = 0;
    for letter in line.chars() {
        match letter {
            ' ' => indent += 1,
            '\t' => indent += TAB,
            letter if letter.is_whitespace() => {}
            _ => return Some(indent),
        }
    }
    None
}

pub(super) fn folds(text: &str) -> Vec<FoldRange> {
    let (mut folds, mut open) = (Vec::new(), Vec::<(usize, usize)>::new());
    let mut last = 0;
    let mut close = |open: &mut Vec<(usize, usize)>, indent: usize, last: usize, row: usize| {
        while let Some((start, _)) = open.pop_if(|(_, outer)| *outer >= indent) {
            if last > start && row - start >= 2 {
                folds.push(FoldRange::new(start, row));
            }
        }
    };
    for (row, line) in text.lines().enumerate() {
        if row == MOST_ROWS {
            return Vec::new();
        }
        if let Some(indent) = indent_of(line) {
            close(&mut open, indent, last, row);
            open.push((row, indent));
            last = row;
        }
    }
    close(&mut open, 0, last, last + 1);
    folds.sort_by_key(|fold| fold.start_line);
    folds
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_folds_down_to_the_line_that_closes_it() {
        let folded = |text: &str| -> Vec<(usize, usize)> {
            let folds = folds(text).into_iter();
            folds.map(|fold| (fold.start_line, fold.end_line)).collect()
        };
        let java = "class A {\n    int b() {\n        return 1;\n    }\n\n    int c;\n}\n";
        assert_eq!(folded(java), [(0, 6), (1, 3)]);
        let ruby = "def a\n\tb\n\n\tc\n";
        assert_eq!(folded(ruby), [(0, 4)], "it is open to the end");
        for flat in ["", "a\n\nb\n", "a\nb\nc\n", "\n\n  a\n"] {
            assert_eq!(folded(flat), [], "{flat:?}");
        }
        let long = "a\n b\n c\n".repeat(MOST_ROWS);
        assert_eq!(
            folded(&long),
            [],
            "too long to be looked at with every letter"
        );
    }
}
