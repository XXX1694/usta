use std::ops::Range;

const FENCES: [&str; 2] = ["```", "~~~"];
const BULLETS: [&str; 3] = ["- ", "* ", "+ "];
const CALLED: [&str; 4] = ["Step ", "step ", "Шаг ", "Пункт "];
const LONGEST_NUMBER: usize = 3;
const DEEPEST_HEADING: usize = 6;
const WORDS_OF_A_NAME: usize = 5;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Step {
    pub number: usize,
    pub said: Range<usize>,
    level: usize,
    under: usize,
    indent: usize,
}

struct Marked {
    number: usize,
    level: usize,
    skipped: usize,
}

fn heading(words: &str) -> usize {
    let level = words.len() - words.trim_start_matches('#').len();
    let is_one = (1..=DEEPEST_HEADING).contains(&level) && words[level..].starts_with(' ');
    if is_one { level } else { 0 }
}

fn marked(words: &str) -> Option<Marked> {
    let level = heading(words);
    let mut rest = words[level..].trim_start();
    if level > 0 {
        let mut called = CALLED.iter();
        rest = called
            .find_map(|name| rest.strip_prefix(name))
            .unwrap_or(rest);
    }
    let digits = rest.len()
        - rest
            .trim_start_matches(|it: char| it.is_ascii_digit())
            .len();
    if !(1..=LONGEST_NUMBER).contains(&digits) {
        return None;
    }
    let (number, after) = rest.split_at(digits);
    let ends = |it: char| matches!(it, '.' | ')') || (level > 0 && it == ':');
    let said = after.strip_prefix(ends)?;
    if !said.starts_with([' ', '\t']) || said.trim().is_empty() {
        return None;
    }
    Some(Marked {
        number: number.parse().ok()?,
        level,
        skipped: words.len() - said.trim_start().len(),
    })
}

#[derive(Default)]
struct Walk {
    steps: Vec<Step>,
    is_in_one: bool,
    is_in_words: bool,
    is_fenced: bool,
}

impl Walk {
    fn hears(&mut self, line: &str, at: usize) {
        let bare = line.trim_end();
        let words = bare.trim_start();
        let is_at_the_edge = words.len() == bare.len();
        let end = at + bare.len();
        if FENCES.iter().any(|fence| words.starts_with(fence)) {
            self.is_fenced = !self.is_fenced;
            self.is_in_words = false;
        } else if self.is_fenced {
            self.is_in_words = false;
        } else if words.is_empty() {
            self.is_in_words = false;
            return;
        } else if let Some(marked) = marked(words).filter(|_| is_at_the_edge) {
            self.begins(&marked, at, end);
        } else {
            let is_a_bullet = BULLETS.iter().any(|bullet| words.starts_with(bullet));
            if is_at_the_edge && self.is_left_by(words, is_a_bullet) {
                self.is_in_one = false;
            }
            self.is_in_words &= !is_a_bullet && marked(words).is_none() && self.is_in_one;
            if let Some(step) = self.steps.last_mut().filter(|_| self.is_in_words) {
                step.under = end;
            }
        }
        if let Some(step) = self.steps.last_mut().filter(|_| self.is_in_one) {
            step.said.end = end;
        }
    }

    fn is_left_by(&self, words: &str, is_a_bullet: bool) -> bool {
        let level = self.steps.last().map_or(0, |step| step.level);
        match (heading(words), level) {
            (0, 0) => is_a_bullet || !self.is_in_words,
            (0, _) => false,
            (_, 0) => true,
            (next, level) => next <= level,
        }
    }

    fn begins(&mut self, marked: &Marked, at: usize, end: usize) {
        let before = self.steps.last();
        let before = before.filter(|step| self.is_in_one && step.level == 0 && marked.level == 0);
        self.steps.push(Step {
            number: before.map_or(marked.number, |step| step.number + 1),
            said: at + marked.skipped..end,
            level: marked.level,
            under: end,
            indent: if marked.level > 0 { 0 } else { marked.skipped },
        });
        self.is_in_one = true;
        self.is_in_words = marked.level == 0;
    }
}

pub(super) fn steps(text: &str) -> Vec<Step> {
    let mut walk = Walk::default();
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        walk.hears(line, at);
        at += line.len();
    }
    walk.steps
}

pub(super) fn with_room_for_notes(
    text: &str,
    steps: &[Step],
    mark: &str,
    is_noted: impl Fn(usize) -> bool,
) -> String {
    let mut whole = String::with_capacity(text.len());
    let mut told = 0;
    for (ix, step) in steps.iter().enumerate().filter(|(ix, _)| is_noted(*ix)) {
        let margin = " ".repeat(step.indent);
        whole.push_str(&text[told..step.under]);
        whole.push_str(&format!("\n{margin}```{mark}\n{margin}{ix}\n{margin}```"));
        told = step.under;
    }
    whole.push_str(&text[told..]);
    whole
}

pub(super) fn name_if_needed(text: &str, steps: &[Step], ix: usize) -> Option<String> {
    let step = steps.get(ix)?;
    let alike = steps.iter().filter(|other| other.number == step.number);
    if alike.count() < 2 {
        return None;
    }
    let said = text[step.said.clone()].replace(['*', '`'], "");
    let words: Vec<&str> = said.split_whitespace().take(WORDS_OF_A_NAME).collect();
    Some(words.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(text: &str) -> Vec<(usize, &str)> {
        let steps = steps(text).into_iter();
        steps.map(|step| (step.number, &text[step.said])).collect()
    }

    #[test]
    fn the_steps_of_a_plan_are_its_numbered_lines() {
        let plan =
            "## Steps\n\n1. Read\n   the file\n2. Write `it`\n   - small\n\n   more\n\nAfter\n";
        assert_eq!(
            told(plan),
            [
                (1, "Read\n   the file"),
                (2, "Write `it`\n   - small\n\n   more")
            ]
        );
        assert_eq!(told("- one\n  1. inside\n- two"), []);
        assert_eq!(told("```\n1. in code\n```\n3) Three"), [(3, "Three")]);
        assert_eq!(told("In 2026. Yes\n1.5 times\n1.\n"), []);
    }

    #[test]
    fn a_number_is_the_one_that_is_drawn() {
        let numbers = |text| {
            let steps = steps(text).into_iter();
            steps.map(|step| step.number).collect::<Vec<_>>()
        };
        assert_eq!(numbers("1. a\n1. b\n1. c"), [1, 2, 3]);
        assert_eq!(numbers("1. a\n\n2. b\n\nText\n\n1. c"), [1, 2, 1]);
    }

    #[test]
    fn a_heading_with_a_number_is_a_step_with_all_it_holds() {
        let plan = "### 1. Read\nAll of it\n#### Why\nBecause\n### Step 2: Write\n## After\nEnd";
        assert_eq!(
            told(plan),
            [(1, "Read\nAll of it\n#### Why\nBecause"), (2, "Write")]
        );
    }

    #[test]
    fn a_note_stands_right_under_the_words_of_its_step() {
        let plan = "1. Read\n   the file\n   - small\n2. Write\n\nEnd";
        let own = steps(plan);
        let whole = with_room_for_notes(plan, &own, "mark", |ix| ix == 0);
        assert_eq!(
            whole,
            "1. Read\n   the file\n   ```mark\n   0\n   ```\n   - small\n2. Write\n\nEnd"
        );
        let numbers = |steps: Vec<Step>| steps.iter().map(|it| it.number).collect::<Vec<_>>();
        assert_eq!(numbers(steps(&whole)), numbers(own.clone()));
        assert_eq!(with_room_for_notes(plan, &own, "mark", |_| false), plan);
        let titled = "### 1. Read\nText";
        assert_eq!(
            with_room_for_notes(titled, &steps(titled), "mark", |_| true),
            "### 1. Read\n```mark\n0\n```\nText"
        );
    }

    #[test]
    fn a_step_is_named_only_when_its_number_is_not_enough() {
        let plan = "1. Read\n2. Write\n\nThen\n\n1. Check **all** of the many old tests";
        let own = steps(plan);
        assert_eq!(name_if_needed(plan, &own, 1), None);
        assert_eq!(name_if_needed(plan, &own, 0).as_deref(), Some("Read"));
        let named = name_if_needed(plan, &own, 2);
        assert_eq!(named.as_deref(), Some("Check all of the many"));
    }
}
