const CLOSERS: [char; 10] = ['*', '_', '~', '"', '\'', '»', '”', '’', ')', ']'];
const ASKS: [char; 3] = ['?', '？', '؟'];
const FENCES: [&str; 2] = ["```", "~~~"];
const ENDS: [char; 8] = ['.', '!', '?', '…', '。', '？', '！', '؟'];
const LEADS: [char; 5] = ['#', '-', '+', '*', '>'];
const MARKS: [&str; 4] = ["**", "~~", "*", "`"];
const LONGEST: usize = 240;

fn is_in_a_block_of_code(text: &str) -> bool {
    let is_fence = |line: &&str| {
        FENCES
            .iter()
            .any(|fence| line.trim_start().starts_with(fence))
    };
    text.lines().filter(is_fence).count() % 2 == 1
}

fn is_around(letter: char) -> bool {
    letter.is_whitespace() || CLOSERS.contains(&letter)
}

pub(super) fn ends_with_a_question(text: &str) -> bool {
    let end = text.trim_end_matches(is_around);
    let last = end.lines().next_back().unwrap_or_default();
    let is_quoted = last.trim_start().starts_with('>');
    let is_shell = last.starts_with("    ") || last.starts_with('\t');
    end.ends_with(ASKS) && !is_quoted && !is_shell && !is_in_a_block_of_code(end)
}

fn last_phrase(line: &str) -> &str {
    let (mut begins, mut in_code, mut ended, mut spaced) = (0, false, false, false);
    for (at, letter) in line.char_indices() {
        if letter.is_whitespace() {
            spaced = true;
            continue;
        }
        if spaced && ended && !in_code {
            begins = at;
        }
        in_code ^= letter == '`';
        ended = ENDS.contains(&letter);
        spaced = false;
    }
    let leads = |letter: char| letter.is_whitespace() || LEADS.contains(&letter);
    line[begins..].trim_start_matches(leads)
}

fn without_marks(phrase: &str) -> String {
    let plain = MARKS
        .iter()
        .fold(phrase.to_owned(), |plain, mark| plain.replace(mark, ""));
    plain.trim().to_owned()
}

pub(super) fn asked(text: &str) -> Option<String> {
    if !ends_with_a_question(text) {
        return None;
    }
    let end = text.trim_end_matches(is_around);
    let closed = text[end.len()..]
        .chars()
        .take_while(|letter| CLOSERS.contains(letter));
    let closed = end.len() + closed.map(char::len_utf8).sum::<usize>();
    let line = text[..closed].lines().next_back()?;
    let phrase = without_marks(last_phrase(line));
    let fits = phrase.chars().count() <= LONGEST;
    (fits && phrase.ends_with(|letter| ASKS.contains(&letter) || CLOSERS.contains(&letter)))
        .then_some(phrase)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_asked_is_the_last_phrase_in_plain_words() {
        for (text, question) in [
            ("Что сделать вместо этого?", "Что сделать вместо этого?"),
            (
                "Не стал. Что сделать **вместо этого?**",
                "Что сделать вместо этого?",
            ),
            (
                "I did not run it. What should I do instead?\n",
                "What should I do instead?",
            ),
            ("Done.\n\n**Продолжить?**", "Продолжить?"),
            ("Rename `__init__` too?", "Rename __init__ too?"),
            ("He asked «Готово?»", "He asked «Готово?»"),
            (
                "Look at `total?` first. Shall I go on?  \n\n",
                "Shall I go on?",
            ),
            (
                "Read `a. b` first, then push?",
                "Read a. b first, then push?",
            ),
            ("It passed.\n\n- Push it to `main`?", "Push it to main?"),
            (
                "## Which one (the first or the second?)",
                "Which one (the first or the second?)",
            ),
        ] {
            assert_eq!(asked(text).as_deref(), Some(question), "{text}");
        }
        assert_eq!(asked("Готово."), None);
        let long = format!("{} or not?", "very ".repeat(60));
        assert_eq!(asked(&long), None, "too long to stand on a card");
    }

    #[test]
    fn only_the_very_end_of_an_answer_asks() {
        for asks in [
            "Что сделать вместо этого?",
            "I did not run it. What should I do instead?\n",
            "**Продолжить?**",
            "Which one (the first or the second?)",
            "He asked «Готово?»",
            "Look at `total?` first. Shall I go on?  \n\n",
            "```sh\nls\n```\nRun it?",
        ] {
            assert!(ends_with_a_question(asks), "{asks}");
        }
        for rests in [
            "",
            "?!",
            "Готово.",
            "Why? Because it was slow.",
            "What should I do?\n\n1. Nothing\n2. Everything",
            "The type is `Option<u8>?`",
            "```\nis it so?\n```",
            "```\nis it so?",
            "They wrote:\n> is it done?",
            "Like this:\n\n    ready?",
        ] {
            assert!(!ends_with_a_question(rests), "{rests}");
        }
    }
}
