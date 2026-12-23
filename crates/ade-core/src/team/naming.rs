use serde_json::Value;

const AT: char = '@';
const AFTER_A_NAME: [char; 5] = [':', '-', '–', '—', ','];

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Called {
    pub(super) name: Option<String>,
    pub(super) task: String,
}

fn is_in_a_name(letter: char) -> bool {
    letter.is_alphanumeric() || matches!(letter, '-' | '_' | '.')
}

fn mentioned(task: &str) -> Option<(&str, &str)> {
    let rest = task.trim_start().strip_prefix(AT)?;
    let end = rest
        .find(|letter| !is_in_a_name(letter))
        .unwrap_or(rest.len());
    let (name, rest) = rest.split_at(end);
    let name = name.trim_end_matches(['-', '.', '_']);
    let rest = rest.trim_start().trim_start_matches(AFTER_A_NAME);
    (!name.is_empty()).then_some((name, rest.trim_start()))
}

pub(super) fn called(input: &Value, task: &str) -> Called {
    let given = input.get("name").and_then(Value::as_str);
    let given = given
        .map(|name| name.trim().trim_start_matches(AT))
        .filter(|name| !name.is_empty());
    let (mention, rest) = mentioned(task).unzip();
    let task = rest.filter(|rest| !rest.is_empty()).unwrap_or(task);
    Called {
        name: given.or(mention).map(str::to_owned),
        task: task.trim().to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn read(input: Value, task: &str) -> (Option<String>, String) {
        let Called { name, task } = called(&input, task);
        (name, task)
    }

    #[test]
    fn a_name_is_the_one_that_was_given_or_the_one_the_task_begins_with() {
        let named = |name: &str, task: &str| (Some(name.to_owned()), task.to_owned());
        let given = json!({ "name": "parser" });
        assert_eq!(read(given, "Read calc.py"), named("parser", "Read calc.py"));
        let at = json!({ "name": "@parser" });
        assert_eq!(
            read(at, "@parser: Read calc.py"),
            named("parser", "Read calc.py")
        );
        assert_eq!(
            read(json!({}), "@fix-1 Repair the header"),
            named("fix-1", "Repair the header")
        );
        assert_eq!(
            read(json!({}), "@docs — README"),
            named("docs", "README")
        );
        assert_eq!(read(json!({}), "@docs"), named("docs", "@docs"));
    }

    #[test]
    fn nobody_gets_a_name_that_was_not_given() {
        let plain = |task: &str| (None, task.to_owned());
        for task in ["Add tests", "Mail a@b.c", "@ nobody", ""] {
            assert_eq!(read(json!({ "name": " " }), task), plain(task));
        }
    }
}
