const OPENING: &str = "<pasted_content id=\"";
const CLOSING: &str = "</pasted_content id=\"";
const END: &str = "\">";

pub fn without_paste_marks(prompt: &str) -> String {
    let lines: Vec<&str> = prompt.split_inclusive('\n').collect();
    let mut dropped = vec![false; lines.len()];
    let mut open: Vec<(usize, &str)> = Vec::new();
    for (at, line) in lines.iter().enumerate() {
        if let Some(id) = mark(line, OPENING) {
            open.push((at, id));
            continue;
        }
        let closed =
            mark(line, CLOSING).and_then(|id| open.iter().rposition(|(_, opened)| *opened == id));
        if let Some(found) = closed {
            dropped[open[found].0] = true;
            dropped[at] = true;
            open.truncate(found);
        }
    }
    if !dropped.contains(&true) {
        return prompt.to_owned();
    }
    let kept: String = lines
        .into_iter()
        .zip(dropped)
        .filter_map(|(line, dropped)| (!dropped).then_some(line))
        .collect();
    without_blank_edges(&kept).to_owned()
}

fn without_blank_edges(text: &str) -> &str {
    let text = text.trim_end();
    let blank: usize = text
        .split_inclusive('\n')
        .take_while(|line| line.trim().is_empty())
        .map(str::len)
        .sum();
    &text[blank..]
}

fn mark<'a>(line: &'a str, start: &str) -> Option<&'a str> {
    let id = line.trim().strip_prefix(start)?.strip_suffix(END)?;
    (!id.is_empty() && id.chars().all(|letter| letter.is_ascii_alphanumeric())).then_some(id)
}

#[cfg(test)]
mod tests {
    use super::without_paste_marks;

    #[test]
    fn a_pasted_message_is_shown_without_its_marks() {
        let sent = "\n<pasted_content id=\"56a8\">\nRename the money type.\nKeep the tests.\n</pasted_content id=\"56a8\">\n";
        assert_eq!(
            without_paste_marks(sent),
            "Rename the money type.\nKeep the tests."
        );
    }

    #[test]
    fn typed_words_around_a_paste_stay_where_they_were() {
        let sent = "Look at this log:\n<pasted_content id=\"a1\">\nerror: no such file\n</pasted_content id=\"a1\">\nWhy does it fail?";
        assert_eq!(
            without_paste_marks(sent),
            "Look at this log:\nerror: no such file\nWhy does it fail?"
        );
    }

    #[test]
    fn a_mark_without_its_pair_is_the_users_own_text() {
        let alone =
            "What does <pasted_content id=\"x\"> mean?\n<pasted_content id=\"77\">\nstill open";
        assert_eq!(without_paste_marks(alone), alone);
        let crossed = "<pasted_content id=\"1\">\ntext\n</pasted_content id=\"2\">";
        assert_eq!(without_paste_marks(crossed), crossed);
    }

    #[test]
    fn a_message_without_marks_is_left_exactly_as_it_is() {
        let typed = "  fix the login form\n\n";
        assert_eq!(without_paste_marks(typed), typed);
    }

    #[test]
    fn pasted_code_keeps_its_indentation_and_its_line_ends() {
        let sent = "<pasted_content id=\"c0\">\r\n    fn total() {\r\n        1\r\n    }\r\n</pasted_content id=\"c0\">\r\n";
        assert_eq!(
            without_paste_marks(sent),
            "    fn total() {\r\n        1\r\n    }"
        );
    }

    #[test]
    fn two_pastes_in_one_message_both_lose_their_marks() {
        let sent = "<pasted_content id=\"a\">\none\n</pasted_content id=\"a\">\nand\n<pasted_content id=\"b\">\ntwo\n</pasted_content id=\"b\">";
        assert_eq!(without_paste_marks(sent), "one\nand\ntwo");
    }
}
