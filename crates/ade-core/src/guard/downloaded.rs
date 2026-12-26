use std::collections::HashSet;
use std::ops::Range;

use super::unwrapped::{SHELLS, begin, called, last_part, said_after_c, setting};
use super::{Guard, Kind, SETS_A_NAME};
use crate::shell_steps::{Link, SUBSTITUTED, Step};
use crate::wish::Act;
use crate::wish::call::Call;
use crate::wish::files::names_what_it_saves;

const FETCHES: [&str; 7] = ["aria2c", "curl", "curlie", "http", "https", "wget", "xh"];
const FORGES: [&str; 2] = ["gh", "glab"];
const ONLY_HERE: [&str; 6] = ["alias", "auth", "completion", "config", "help", "version"];
const SPEAKS: [&str; 14] = [
    "bun",
    "deno",
    "lua",
    "node",
    "nodejs",
    "osascript",
    "perl",
    "php",
    "pwsh",
    "pypy",
    "python",
    "ruby",
    "Rscript",
    "tclsh",
];
const TAKES_ALONG: [&str; 4] = ["cp", "install", "ln", "mv"];
const READS_A_SCRIPT: [&str; 2] = [".", "source"];
const STDIN: [&str; 3] = ["-", "/dev/stdin", "/dev/fd/0"];

#[derive(Debug, Default)]
pub(super) struct Downloaded {
    files: HashSet<String>,
    names: HashSet<String>,
}

fn speaks(program: &str) -> bool {
    let bare = program.trim_end_matches(|sign: char| sign.is_ascii_digit() || sign == '.');
    SHELLS.contains(&program) || SPEAKS.contains(&bare)
}

fn fetches(call: Call<'_>) -> bool {
    let is_about_this_mac = |word: &str| ONLY_HERE.contains(&word);
    let asked = call.words().find(|word| !word.starts_with('-'));
    let asks_a_server = asked.is_some_and(|word| !is_about_this_mac(word));
    FETCHES.contains(&call.program) || (FORGES.contains(&call.program) && asks_a_server)
}

fn operand(call: Call<'_>) -> Option<&str> {
    let mut words = call.words();
    let is_one = |word: &&str| !word.starts_with('-') || *word == "-";
    let first = words.find(is_one)?;
    match (call.program, first) {
        ("bun" | "deno", "run") => words.find(is_one),
        _ => Some(first),
    }
}

fn takes_its_program_in(call: Call<'_>) -> bool {
    let is_told_to = SHELLS.contains(&call.program) && call.has_letter('s');
    speaks(call.program) && (is_told_to || operand(call).is_none_or(|first| STDIN.contains(&first)))
}

fn saved_by(call: Call<'_>) -> Vec<&str> {
    match call.program {
        "curl" | "wget" => names_what_it_saves(call),
        "gh" | "glab" => {
            let saved = call.value_of(Some('O'), &["--output"]);
            let picked = call.value_of(Some('p'), &["--pattern", "--asset-name"]);
            saved.into_iter().chain(picked).collect()
        }
        _ => call
            .value_of(Some('o'), &["--output", "--out"])
            .into_iter()
            .collect(),
    }
}

fn begins_with_it(script: &str) -> bool {
    script.trim_start().starts_with(SUBSTITUTED)
}

fn says_it(call: Call<'_>) -> bool {
    let is_a_reader = READS_A_SCRIPT.contains(&call.program);
    match call.program {
        "eval" => begins_with_it(&call.all.join(" ")),
        program if speaks(program) || is_a_reader => {
            let after_c = said_after_c(call).filter(|_| SHELLS.contains(&program));
            operand(call).is_some_and(begins_with_it)
                || after_c.is_some_and(|script| begins_with_it(&script))
        }
        _ => false,
    }
}

impl Downloaded {
    fn has(&self, path: &str) -> bool {
        self.files.contains(last_part(path))
    }

    fn keeps<'a>(&mut self, paths: impl IntoIterator<Item = &'a str>) {
        let names = paths.into_iter().map(last_part);
        let names = names.filter(|name| !name.is_empty() && *name != "-");
        self.files.extend(names.map(str::to_owned));
    }

    fn is_named_in(&self, word: &str) -> bool {
        let mut names = word.split('$').skip(1).map(|after| {
            let after = after.strip_prefix('{').unwrap_or(after);
            let ends = |sign: char| !sign.is_ascii_alphanumeric() && sign != '_';
            after.split(ends).next().unwrap_or_default()
        });
        names.any(|name| self.names.contains(name))
    }

    fn names<'a>(&mut self, is_inside: bool, all: impl Iterator<Item = (&'a str, &'a str)>) {
        let from_the_net = all.filter(|(_, value)| is_inside && value.contains(SUBSTITUTED));
        let names = from_the_net.map(|(name, _)| name.to_owned());
        self.names.extend(names);
    }

    pub(super) fn runs(
        &mut self,
        (step, link): (&Step, &Link),
        known: impl Fn(&[String]) -> Vec<String>,
        brought: &mut Vec<bool>,
    ) -> Option<Guard> {
        let came = |of: &Range<usize>| {
            let steps = brought.get(of.clone()).unwrap_or_default();
            steps.contains(&true)
        };
        let is_named = step.words.iter().any(|word| self.is_named_in(word));
        let is_inside = is_named || came(&link.inside);
        let is_given = is_inside && step.given.iter().any(|text| begins_with_it(text));
        let is_fed =
            came(&link.fed_by) || is_given || known(&link.reads).iter().any(|it| self.has(it));
        let words = known(&step.words);
        let begun = begin(&words);
        let Some((first, all)) = begun.words.split_first() else {
            self.names(is_inside, begun.settings.iter().copied());
            brought.push(false);
            return None;
        };
        let program = called(first);
        let call = Call { program, all };
        let runs_a_file = speaks(program) || READS_A_SCRIPT.contains(&program);
        let is_run = (is_inside && (begins_with_it(first) || says_it(call)))
            || (is_fed && takes_its_program_in(call))
            || self.has(first)
            || (runs_a_file && operand(call).is_some_and(|file| self.has(file)));
        let fetches = fetches(call);
        let shows = program == "cat" && call.rest().iter().any(|file| self.has(file));
        let carries = fetches || is_fed || is_inside || shows;
        if SETS_A_NAME.contains(&program) {
            self.names(is_inside, call.words().filter_map(setting));
        }
        self.follows(call, &known(&step.writes), (fetches, carries));
        brought.push(carries);
        is_run.then_some(Guard {
            kind: Kind::Final,
            act: Act::RunFromInternet,
        })
    }

    fn follows(&mut self, call: Call<'_>, writes: &[String], (fetches, carries): (bool, bool)) {
        if fetches {
            self.keeps(saved_by(call));
        }
        if carries {
            self.keeps(writes.iter().map(String::as_str));
        }
        if carries && call.program == "tee" {
            self.keeps(call.rest());
        }
        let rest = call.rest();
        if TAKES_ALONG.contains(&call.program)
            && let Some((to, from)) = rest.split_last()
            && from.iter().any(|file| self.has(file))
        {
            self.keeps([*to]);
        }
    }
}
