use chrono::{DateTime, Utc};

use super::{QueueDraft, QueuedTask, TaskAfter, TaskPlace};

pub const MOST_LISTED: usize = 30;
const FEWEST: usize = 2;
const MARKERS: [char; 8] = ['-', '*', '+', '•', '◦', '‣', '–', '—'];
const EMPTY_BOXES: [&str; 4] = ["[ ]", "[]", "☐", "□"];
const TICKED_BOXES: [&str; 5] = ["[x]", "[X]", "☑", "☒", "✅"];
const CODE: &str = "```";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    pub text: String,
    pub is_ticked: bool,
}

fn after_a_space(rest: &str) -> Option<&str> {
    let trimmed = rest.trim_start();
    (trimmed.len() < rest.len()).then_some(trimmed)
}

fn without_a_number(line: &str) -> Option<&str> {
    let rest = line.trim_start_matches(|mark: char| mark.is_ascii_digit());
    let rest = rest
        .strip_prefix(['.', ')'])
        .filter(|_| rest.len() < line.len())?;
    after_a_space(rest)
}

fn without_a_marker(line: &str) -> &str {
    let marked = line.strip_prefix(MARKERS).and_then(after_a_space);
    marked.or_else(|| without_a_number(line)).unwrap_or(line)
}

fn without_a_box(line: &str) -> (&str, bool) {
    let of = |boxes: &[&str]| {
        let mut found = boxes.iter().filter_map(|it| line.strip_prefix(it));
        found.find_map(after_a_space)
    };
    match (of(&EMPTY_BOXES), of(&TICKED_BOXES)) {
        (Some(rest), _) => (rest, false),
        (None, Some(rest)) => (rest, true),
        (None, None) => (line, false),
    }
}

fn is_of_words(line: &str) -> bool {
    line.chars().any(char::is_alphanumeric)
}

pub fn listed(text: &str) -> Option<Vec<Listed>> {
    if text.contains(CODE) {
        return None;
    }
    let lines = text.lines().map(str::trim).filter(|line| is_of_words(line));
    let tasks = lines.map(|line| {
        let (text, is_ticked) = without_a_box(without_a_marker(line));
        Listed {
            text: text.to_owned(),
            is_ticked,
        }
    });
    let tasks: Vec<Listed> = tasks.take(MOST_LISTED + 1).collect();
    (FEWEST..=MOST_LISTED)
        .contains(&tasks.len())
        .then_some(tasks)
}

pub fn one_below_another(
    drafts: Vec<QueueDraft>,
    first: u32,
    at: DateTime<Utc>,
) -> Vec<QueuedTask> {
    let above = drafts.first().map(|draft| draft.after);
    let mut tasks: Vec<QueuedTask> = Vec::with_capacity(drafts.len());
    for (position, mut draft) in (first..).zip(drafts) {
        if let (Some(before), Some(TaskAfter::Task(id, rule))) = (tasks.last(), above)
            && draft.after == TaskAfter::Task(id, rule)
        {
            draft.after = TaskAfter::Task(before.id, rule);
            if draft.place == TaskPlace::SameCopy(id) {
                draft.place = TaskPlace::SameCopy(before.id);
            }
        }
        tasks.push(QueuedTask::new(draft, position, at));
    }
    tasks
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::queue::AfterRule;
    use crate::{ProjectId, QueueTaskId, time};

    fn texts(text: &str) -> Vec<String> {
        let tasks = listed(text).unwrap_or_default().into_iter();
        tasks.map(|task| task.text).collect()
    }

    #[test]
    fn every_line_of_a_note_is_a_task_without_its_marker() {
        let note = "- Receipts for expenses\n* Cover the exporter\n\n  3. Move the table\n\
                    4) https://github.com/harbor/app/issues/12\n• #14\n";
        assert_eq!(
            texts(note),
            [
                "Receipts for expenses",
                "Cover the exporter",
                "Move the table",
                "https://github.com/harbor/app/issues/12",
                "#14",
            ]
        );
        assert_eq!(texts("One\r\nTwo"), ["One", "Two"], "also without markers");
    }

    #[test]
    fn what_only_looks_like_a_marker_stays() {
        let odd = "3.5 seconds are too long\n-5 is taken\n**Bold** words\n---";
        assert_eq!(
            texts(odd),
            ["3.5 seconds are too long", "-5 is taken", "**Bold** words"]
        );
    }

    #[test]
    fn a_ticked_box_is_known() {
        let tasks = listed("- [ ] Open\n- [x] Done\n☐ Also open").unwrap();
        let ticked: Vec<(&str, bool)> = tasks
            .iter()
            .map(|task| (task.text.as_str(), task.is_ticked))
            .collect();
        assert_eq!(
            ticked,
            [("Open", false), ("Done", true), ("Also open", false)]
        );
    }

    #[test]
    fn one_line_a_piece_of_code_and_a_whole_page_are_no_list() {
        assert_eq!(listed("- Only one"), None);
        assert_eq!(listed("Fix this:\n```\nlet a = 1;\n```"), None);
        let page = "a line\n".repeat(MOST_LISTED + 1);
        assert_eq!(listed(&page), None);
        assert!(listed(&"a line\n".repeat(MOST_LISTED)).is_some());
    }

    #[test]
    fn who_waits_for_the_task_above_waits_for_the_one_above_it_in_the_list() {
        let above = QueueTaskId::new();
        let project = ProjectId::new();
        let after = |text: &str| QueueDraft {
            after: TaskAfter::Task(above, AfterRule::Any),
            place: TaskPlace::SameCopy(above),
            ..QueueDraft::new(project, text)
        };
        let drafts = ["one", "two", "three"].map(after).into();
        let tasks = one_below_another(drafts, 4, time::now());
        let positions: Vec<u32> = tasks.iter().map(|task| task.position).collect();
        assert_eq!(positions, [4, 5, 6]);
        for (task, before) in tasks.iter().zip([above, tasks[0].id, tasks[1].id]) {
            assert_eq!(task.after, TaskAfter::Task(before, AfterRule::Any));
            assert_eq!(task.place, TaskPlace::SameCopy(before));
        }
        let free = vec![QueueDraft::new(project, "a"), QueueDraft::new(project, "b")];
        let tasks = one_below_another(free, 0, time::now());
        assert!(tasks.iter().all(|task| task.after == TaskAfter::Now));
    }
}
