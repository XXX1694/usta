use ade_core::Asked;
use ade_core::asked::revealed;
use ade_words::{self as say, Tongue, said_in};

type Phrase = fn() -> &'static str;
type Template = fn(&str) -> String;
type Inner = fn(&str) -> String;

const NOTES: [Phrase; 10] = [
    say::cards::deletes_a_cell,
    say::cards::inserts_a_cell_at_the_top,
    say::cards::replaces_a_cell,
    say::cards::outside_the_sandbox,
    say::cards::in_the_background,
    say::cards::every_occurrence,
    say::cards::empty_file,
    say::cards::no_text_of_the_plan,
    say::cards::replaces_the_file,
    say::cards::command_is_not_named,
];
const CELLS: [Template; 3] = [
    |cell| say::cards::deletes_the_cell(cell),
    |cell| say::cards::inserts_a_cell_after(cell),
    |cell| say::cards::replaces_the_cell(cell),
];
const WHOLE: [Phrase; 4] = [
    say::cards::changes_an_unknown_setting,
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
const RULES: [(Template, Inner); 8] = [
    (|it| say::cards::allows(it), uses),
    (|it| say::cards::refuses(it), uses),
    (|it| say::cards::asks_each_time(it), uses),
    (|it| say::cards::takes_back_the_rule(it), uses),
    (|it| say::cards::no_longer_works_in(it), str::to_owned),
    (|it| say::cards::works_in(it), str::to_owned),
    (|it| say::cards::switches_to_the_mode(it), str::to_owned),
    (|it| say::cards::changes_the_setting(it), str::to_owned),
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

fn retold(told: &str, known: &[Template], inner: Inner) -> Option<String> {
    let mut known = known.iter();
    known.find_map(|template| Some(template(&inner(within(told, *template)?))))
}

fn quoted(told: &str) -> String {
    let inside = told
        .strip_prefix('"')
        .and_then(|told| told.strip_suffix('"'));
    inside.map_or_else(|| told.to_owned(), say::cards::quoted)
}

pub(super) fn is_about_every_edit(told: &str) -> bool {
    let known = || say::cards::to_the_end_of_the_session(say::cards::accepts_every_edit());
    said_in(Tongue::English, known) == told
}

pub(super) fn note(told: &str) -> String {
    phrase(told, &NOTES)
        .or_else(|| retold(told, &CELLS, |cell| revealed(cell).into_owned()))
        .unwrap_or_else(|| revealed(told).into_owned())
}

fn between(template: fn(&str, &str) -> String) -> String {
    let english = said_in(Tongue::English, || template(HERE, HERE));
    english.split(HERE).nth(1).unwrap_or_default().to_owned()
}

fn use_for(told: &str) -> Option<String> {
    let template = |tool: &str, what: &str| say::cards::a_use_for(tool, what);
    let (tool, what) = told.split_once(&between(template))?;
    let is_whole = !tool.contains('"') && what.len() > 1;
    let is_whole = is_whole && what.starts_with('"') && what.ends_with('"');
    is_whole.then(|| template(tool, &quoted(what)))
}

fn one_use(told: &str) -> Option<String> {
    let is_plain = match told.matches('"').count() {
        0 => true,
        2 => told.ends_with('"'),
        _ => false,
    };
    let known = || retold(told, &USES, quoted).or_else(|| use_for(told));
    is_plain.then(known).flatten()
}

fn listed(told: &str) -> Option<String> {
    let template = |rest: &str, last: &str| say::cards::and_the_last(rest, last);
    let (rest, last) = told.rsplit_once(&between(template))?;
    let rest: Option<Vec<String>> = rest.split(", ").map(one_use).collect();
    Some(template(&rest?.join(", "), &one_use(last)?))
}

fn uses(told: &str) -> String {
    listed(told)
        .or_else(|| one_use(told))
        .or_else(|| retold(told, &USES, quoted))
        .unwrap_or_else(|| told.to_owned())
}

fn rule(told: &str) -> String {
    let mut known = RULES.iter();
    let known = || known.find_map(|(template, inner)| retold(told, &[*template], *inner));
    let replaced = |told: &str| -> Option<String> {
        let rules = within(told, |rules| say::cards::replaces_the_rules(rules))?;
        Some(say::cards::replaces_the_rules(rule(rules)))
    };
    phrase(told, &WHOLE)
        .or_else(|| replaced(told))
        .or_else(known)
        .unwrap_or_else(|| quoted(told))
}

pub(super) fn lasting(told: &str) -> String {
    retold(told, &REACHES, rule).unwrap_or_else(|| rule(told))
}

pub(super) fn rules(asked: &Asked) -> String {
    let rules = asked.always.iter().map(|rule| lasting(rule));
    rules.collect::<Vec<_>>().join("; ")
}

pub(super) fn is_remembered(asked: &Asked) -> bool {
    let by_an_older_host = |rule: &String| rule.starts_with("allows this once, ");
    !asked.always.is_empty() && !asked.always.iter().any(by_an_older_host)
}

pub(super) fn is_about_edits(asked: &Asked) -> bool {
    matches!(asked.always.as_slice(), [only] if is_about_every_edit(only))
}

pub(super) fn always(asked: Option<&Asked>) -> String {
    if asked.is_some_and(is_about_edits) {
        return say::cards::allow_edits().to_owned();
    }
    match asked.and_then(|asked| asked.lasting.as_deref()) {
        Some(short) => say::cards::always_allow(lasting(short)),
        None => say::cards::allow_always().to_owned(),
    }
}

pub(super) fn sentence(text: &str) -> String {
    let mut letters = text.chars();
    let first = letters.next().map(char::to_uppercase);
    first.into_iter().flatten().chain(letters).collect()
}

#[cfg(test)]
mod tests {
    use ade_words::here;

    use super::*;

    const RULES_OF_THE_BRIDGE: [(&str, &str); 14] = [
        (
            "lets the agent work in /tmp/notes for the rest of the session",
            "агент сможет работать в /tmp/notes до конца сессии",
        ),
        (
            "no longer lets the agent work in /tmp/notes in every project",
            "агент больше не сможет работать в /tmp/notes во всех проектах",
        ),
        (
            "switches to the plan mode for the rest of the session",
            "включится режим plan до конца сессии",
        ),
        (
            "allows WebFetch for \"domain:example.com\" without asking in this project",
            "без вопроса будут разрешены WebFetch для «domain:example.com» в этом проекте",
        ),
        (
            "allows every use of Bash, the command \"ls\" and every use of Read without asking",
            "без вопроса будут разрешены любые обращения к Bash, команды «ls» и любые обращения к Read",
        ),
        (
            "refuses the command \"echo \"a, b\" and c\" for the rest of the session",
            "отказ будут получать команды «echo \"a, b\" and c» до конца сессии",
        ),
        (
            "replaces the earlier rules: refuses every use of Bash",
            "прежние правила заменятся: отказ будут получать любые обращения к Bash",
        ),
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
            "правки будут приниматься без вопроса до конца сессии",
        ),
        (
            "allows commands that start with \"npm test\" without asking in this project",
            "без вопроса будут разрешены команды, которые начинаются с «npm test» в этом проекте",
        ),
        (
            "allows the command \"ls -la\" without asking in this project for everyone who works on it",
            "без вопроса будут разрешены команды «ls -la» в этом проекте для всех, кто над ним работает",
        ),
        (
            "refuses every use of Bash for the rest of the session",
            "отказ будут получать любые обращения к Bash до конца сессии",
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
        assert_eq!(note("Inserts a cell after c3"), "Вставит ячейку после c3");
        assert_eq!(note("Something newer"), "Something newer");
    }
}
