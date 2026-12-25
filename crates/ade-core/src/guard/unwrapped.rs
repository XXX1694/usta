use crate::wish::call::Call;

const LEADS_ON: [&str; 10] = [
    "do", "then", "else", "elif", "if", "while", "until", "!", "{", "time",
];
const SHELLS: [&str; 6] = ["sh", "bash", "zsh", "dash", "ksh", "fish"];
const RUNS_EACH: [&str; 4] = ["-exec", "-execdir", "-ok", "-okdir"];

struct Wrapper {
    name: &'static str,
    verbs: &'static [&'static str],
    valued: &'static [&'static str],
    operands: usize,
}

const fn plain(name: &'static str) -> Wrapper {
    valued(name, &[])
}

const fn valued(name: &'static str, valued: &'static [&'static str]) -> Wrapper {
    Wrapper {
        name,
        verbs: &[],
        valued,
        operands: 0,
    }
}

const fn runner(name: &'static str, verbs: &'static [&'static str]) -> Wrapper {
    Wrapper {
        name,
        verbs,
        valued: &["--package", "-p", "--directory", "--project", "--with"],
        operands: 0,
    }
}

const WRAPPERS: [Wrapper; 24] = [
    valued(
        "sudo",
        &["-u", "-g", "-h", "-p", "-C", "-D", "-R", "-T", "-U"],
    ),
    valued("doas", &["-u", "-C"]),
    valued("env", &["-u", "-C", "-S", "-P"]),
    valued(
        "xargs",
        &[
            "-I", "-J", "-L", "-n", "-P", "-s", "-E", "-R", "-S", "-d", "-a",
        ],
    ),
    Wrapper {
        name: "timeout",
        verbs: &[],
        valued: &["-s", "-k", "--signal", "--kill-after"],
        operands: 1,
    },
    valued("nice", &["-n"]),
    valued("caffeinate", &["-t", "-w"]),
    valued("exec", &["-a"]),
    valued("stdbuf", &["-i", "-o", "-e"]),
    valued("arch", &["-arch"]),
    plain("command"),
    plain("builtin"),
    plain("nohup"),
    plain("setsid"),
    runner("npx", &[]),
    runner("bunx", &[]),
    runner("uvx", &[]),
    runner("yarn", &[]),
    runner("pnpm", &["exec", "dlx"]),
    runner("npm", &["exec", "x"]),
    runner("uv", &["run"]),
    runner("poetry", &["run"]),
    runner("pipenv", &["run"]),
    runner("bundle", &["exec"]),
];

pub(super) struct Begun<'a> {
    pub(super) settings: Vec<(&'a str, &'a str)>,
    pub(super) words: &'a [String],
}

pub(super) fn begin(words: &[String]) -> Begun<'_> {
    let mut settings = Vec::new();
    let mut rest = words;
    while let Some((word, following)) = rest.split_first() {
        if let Some(setting) = setting(word) {
            settings.push(setting);
            rest = following;
        } else if LEADS_ON.contains(&word.as_str()) {
            rest = following;
        } else if let Some(skipped) = wraps(last_part(word), following) {
            rest = following.get(skipped..).unwrap_or_default();
        } else {
            break;
        }
    }
    Begun {
        settings,
        words: rest,
    }
}

fn wraps(name: &str, following: &[String]) -> Option<usize> {
    let wrapper = WRAPPERS.iter().find(|wrapper| wrapper.name == name)?;
    let mut at = past_flags(following, wrapper.valued, 0);
    if !wrapper.verbs.is_empty() {
        let verb = following.get(at)?;
        if !wrapper.verbs.contains(&verb.as_str()) {
            return None;
        }
        at = past_flags(following, wrapper.valued, at + 1);
    }
    Some(at + wrapper.operands)
}

pub(super) fn past_flags(words: &[String], valued: &[&str], from: usize) -> usize {
    let mut at = from;
    while let Some(word) = words.get(at) {
        if word == "--" {
            return at + 1;
        }
        if word.len() < 2 || !word.starts_with('-') {
            break;
        }
        at += if valued.contains(&word.as_str()) {
            2
        } else {
            1
        };
    }
    at
}

pub(super) fn setting(word: &str) -> Option<(&str, &str)> {
    let (name, value) = word.split_once('=')?;
    let starts_well = name.starts_with(|first: char| first.is_ascii_alphabetic() || first == '_');
    let is_a_name = |letter: char| letter.is_ascii_alphanumeric() || letter == '_';
    (starts_well && name.chars().all(is_a_name)).then_some((name, value))
}

pub(super) fn last_part(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

pub(super) enum Inner<'a> {
    Script(String),
    Words(&'a [String]),
    Itself,
}

pub(super) fn inner<'a>(call: Call<'a>, given: &[String]) -> Inner<'a> {
    match call.program {
        "eval" => Inner::Script(call.all.join(" ")),
        "su" => said_after_c(call).map_or(Inner::Itself, Inner::Script),
        "find" => each_time(call).map_or(Inner::Itself, Inner::Words),
        program if SHELLS.contains(&program) => said_after_c(call)
            .or_else(|| fed(call, given))
            .map_or(Inner::Itself, Inner::Script),
        _ => Inner::Itself,
    }
}

fn said_after_c(call: Call<'_>) -> Option<String> {
    let is_c = |word: &str| {
        let short = word.strip_prefix('-').filter(|it| !it.starts_with('-'));
        short.is_some_and(|letters| letters.contains('c'))
    };
    let at = call.words().position(is_c)?;
    call.all.get(at + 1).cloned()
}

fn fed(call: Call<'_>, given: &[String]) -> Option<String> {
    let reads_a_file = !call.rest().is_empty() && !call.has_letter('s');
    (!reads_a_file && !given.is_empty()).then(|| given.join("\n"))
}

fn each_time(call: Call<'_>) -> Option<&[String]> {
    let from = call.words().position(|word| RUNS_EACH.contains(&word))? + 1;
    let rest = call.all.get(from..)?;
    let ends = rest.iter().position(|word| word == ";" || word == "+");
    rest.get(..ends.unwrap_or(rest.len()))
}
