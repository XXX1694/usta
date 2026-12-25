use ade_core::asked::revealed;
use ade_words::{self as say, Tongue, said_in};

type Phrase = fn() -> &'static str;
type Template = fn(&str) -> String;

const NOTES: [Phrase; 6] = [
    say::cards::outside_the_sandbox,
    say::cards::in_the_background,
    say::cards::every_occurrence,
    say::cards::empty_file,
    say::cards::no_text_of_the_plan,
    say::cards::replaces_the_file,
];
const WHOLE: [Phrase; 3] = [
    say::cards::accepts_every_edit,
    say::cards::allows_everything,
    say::cards::refuses_the_rest,
];
const REACHES: [Template; 5] = [
    |what| say::cards::for_everyone_in_this_project(what),
    |what| say::cards::in_this_project(what),
    |what| say::cards::for_this_session(what),
    |what| say::cards::to_the_end_of_the_session(what),
    |what| say::cards::in_every_project(what),
];
const RULES: [Template; 3] = [
    |uses| say::cards::allows(uses),
    |uses| say::cards::refuses(uses),
    |uses| say::cards::asks_each_time(uses),
];
const USES: [Template; 3] = [
    |what| say::cards::every_use_of(what),
    |what| say::cards::commands_that_start(what),
    |what| say::cards::the_command(what),
];
const HERE: &str = "\u{0}";

fn phrase(told: &str, known: &[Phrase]) -> Option<String> {
    let mut known = known.iter();
    let own = known.find(|phrase| said_in(Tongue::English, **phrase) == told)?;
    Some(own().to_owned())
}

fn within(told: &str, template: Template) -> Option<&str> {
    let english = said_in(Tongue::English, || template(HERE));
    let (before, after) = english.split_once(HERE)?;
    told.strip_prefix(before)?.strip_suffix(after)
}

fn retold(told: &str, known: &[Template], inner: fn(&str) -> String) -> Option<String> {
    let mut known = known.iter();
    known.find_map(|template| Some(template(&inner(within(told, *template)?))))
}

fn quoted(told: &str) -> String {
    let inside = told
        .strip_prefix('"')
        .and_then(|told| told.strip_suffix('"'));
    inside.map_or_else(|| told.to_owned(), |inside| say::cards::quoted(inside))
}

pub(super) fn is_about_every_edit(told: &str) -> bool {
    let known = || say::cards::to_the_end_of_the_session(say::cards::accepts_every_edit());
    said_in(Tongue::English, known) == told
}

pub(super) fn note(told: &str) -> String {
    phrase(told, &NOTES).unwrap_or_else(|| revealed(told).into_owned())
}

fn uses(told: &str) -> String {
    retold(told, &USES, quoted).unwrap_or_else(|| told.to_owned())
}

fn rule(told: &str) -> String {
    phrase(told, &WHOLE)
        .or_else(|| retold(told, &RULES, uses))
        .unwrap_or_else(|| quoted(told))
}

pub(super) fn lasting(told: &str) -> String {
    retold(told, &REACHES, rule).unwrap_or_else(|| rule(told))
}

#[cfg(test)]
mod tests {
    use ade_words::here;

    use super::*;

    const RULES_OF_THE_BRIDGE: [(&str, &str); 7] = [
        (
            "\"npm test …\" in this project",
            "«npm test …» в этом проекте",
        ),
        (
            "\"npm test …\" for this session",
            "«npm test …» в этой сессии",
        ),
        (
            "accepts every edit without asking for the rest of the session",
            "правки принимаются без вопроса до конца сессии",
        ),
        (
            "allows commands that start with \"npm test\" without asking in this project",
            "без вопроса разрешены команды, которые начинаются с «npm test» в этом проекте",
        ),
        (
            "allows the command \"ls -la\" without asking in this project for everyone who works on it",
            "без вопроса разрешены команды «ls -la» в этом проекте для всех, кто над ним работает",
        ),
        (
            "refuses every use of Bash for the rest of the session",
            "отказ получают любые обращения к Bash до конца сессии",
        ),
        ("something newer", "something newer"),
    ];

    #[test]
    fn what_the_bridge_wrote_in_english_is_said_in_the_tongue_of_the_window() {
        for (english, _) in RULES_OF_THE_BRIDGE {
            assert_eq!(lasting(english).replace(['“', '”'], "\""), english);
        }
        let _here = here(Tongue::Russian);
        for (english, russian) in RULES_OF_THE_BRIDGE {
            assert_eq!(lasting(english), russian);
        }
        assert_eq!(note("Runs outside the sandbox"), "Работает вне песочницы");
        assert_eq!(note("Something newer"), "Something newer");
    }
}
