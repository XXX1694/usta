use super::{CORNERS, LEAST_RULE, RULES, Reading, SIGNS, Screen, length};

const OFFERED: &str = "Try \"";
const PUT_BY: &str = "draft stashed";

pub(super) fn width_of(rule: &str) -> usize {
    let is_before = |sign: &char| sign.is_whitespace() || CORNERS.contains(sign);
    let before = rule.chars().take_while(is_before).count();
    let ruled = rule.chars().skip(before);
    match ruled.take_while(|sign| RULES.contains(sign)).count() {
        ruled if ruled >= LEAST_RULE => before + ruled,
        _ => length(rule),
    }
}

impl Screen {
    pub fn holds_a_draft(&self) -> bool {
        self.draft().is_some()
    }

    pub fn draft(&self) -> Option<String> {
        if self.reading() != Reading::Rests {
            return None;
        }
        let within = |line: &String| -> String { line.chars().take(self.width).collect() };
        let written: Vec<String> = self.between().iter().map(within).collect();
        let lines = written.iter().map(|line| line.trim());
        let mut lines = lines.skip_while(|line| line.is_empty());
        let first = lines.next().unwrap_or_default();
        let first = first.trim_start_matches(SIGNS).trim();
        let first = Some(first).filter(|first| !first.starts_with(OFFERED));
        let written = first.into_iter().chain(lines);
        let written: Vec<&str> = written.filter(|line| !line.is_empty()).collect();
        (!written.is_empty()).then(|| written.join("\n"))
    }

    pub fn has_put_a_draft_by(&self) -> bool {
        self.lines.iter().any(|line| line.contains(PUT_BY))
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::screens;
    use super::*;

    const WRITTEN: [&str; 7] = [
        "2.1.358-a-draft-of-two-lines",
        "2.1.358-a-list-in-the-answer",
        "2.1.358-a-message-half-typed",
        "2.1.358-commands-offered",
        "composed-1.0-typed-list-in-the-box",
        "composed-shell-mode",
        "composed-typed-list",
    ];

    #[test]
    fn a_draft_is_what_somebody_wrote_into_the_prompt() {
        let drafts: Vec<String> = screens("rests")
            .into_iter()
            .filter(|(_, lines)| Screen::of(lines).holds_a_draft())
            .map(|(name, _)| name)
            .collect();
        assert_eq!(drafts, WRITTEN);
    }

    #[test]
    fn a_draft_is_read_in_its_own_words() {
        let drafts = screens("rests").into_iter().filter_map(|(name, lines)| {
            let draft = Screen::of(&lines).draft()?;
            Some((name, draft))
        });
        for (name, draft) in drafts {
            assert!(!draft.trim().is_empty(), "{name}");
            assert!(!draft.starts_with(SIGNS), "{name}: {draft}");
        }
    }

    #[test]
    fn a_draft_that_is_put_by_is_known() {
        let screens = screens("rests");
        let put_by = screens
            .iter()
            .filter(|(_, lines)| Screen::of(lines).has_put_a_draft_by());
        let names: Vec<&str> = put_by.map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, ["2.1.358-a-draft-put-by"]);
    }

    #[test]
    fn a_sheet_over_the_prompt_holds_none() {
        for (name, lines) in screens("unclear") {
            assert!(!Screen::of(&lines).holds_a_draft(), "{name}");
        }
    }
}
