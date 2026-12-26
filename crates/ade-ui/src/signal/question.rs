const CLOSERS: [char; 10] = ['*', '_', '~', '"', '\'', '»', '”', '’', ')', ']'];
const ASKS: [char; 3] = ['?', '？', '؟'];
const FENCES: [&str; 2] = ["```", "~~~"];

fn is_in_a_block_of_code(text: &str) -> bool {
    let is_fence = |line: &&str| {
        FENCES
            .iter()
            .any(|fence| line.trim_start().starts_with(fence))
    };
    text.lines().filter(is_fence).count() % 2 == 1
}

pub(super) fn ends_with_a_question(text: &str) -> bool {
    let is_around = |letter: char| letter.is_whitespace() || CLOSERS.contains(&letter);
    let end = text.trim_end_matches(is_around);
    let last = end.lines().next_back().unwrap_or_default();
    let is_quoted = last.trim_start().starts_with('>');
    let is_shell = last.starts_with("    ") || last.starts_with('\t');
    end.ends_with(ASKS) && !is_quoted && !is_shell && !is_in_a_block_of_code(end)
}

#[cfg(test)]
mod tests {
    use super::*;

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
