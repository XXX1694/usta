use crate::shell_steps::SUBSTITUTED;
use crate::wish::call::Call;

const LEADS_ON: [&str; 10] = [
    "do", "then", "else", "elif", "if", "while", "until", "!", "{", "time",
];
pub(super) const SHELLS: [&str; 6] = ["sh", "bash", "zsh", "dash", "ksh", "fish"];
const RUNS_EACH: [&str; 4] = ["-exec", "-execdir", "-ok", "-okdir"];

#[derive(Clone, Copy)]
struct Wrapper {
    name: &'static str,
    verbs: &'static [&'static str],
    needs_a_verb: bool,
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
        needs_a_verb: false,
        valued,
        operands: 0,
    }
}

const fn for_a_time(name: &'static str) -> Wrapper {
    Wrapper {
        operands: 1,
        ..valued(name, &["-s", "-k", "--signal", "--kill-after"])
    }
}

const fn runner(name: &'static str, verbs: &'static [&'static str]) -> Wrapper {
    Wrapper {
        verbs,
        needs_a_verb: true,
        ..valued(
            name,
            &[
                "--package",
                "-p",
                "--python",
                "--directory",
                "--project",
                "--with",
                "--with-requirements",
                "--env-file",
                "--group",
                "--extra",
                "--filter",
                "-F",
                "-C",
                "--dir",
                "--cwd",
                "--prefix",
            ],
        )
    }
}

const fn runner_by_itself(name: &'static str, verbs: &'static [&'static str]) -> Wrapper {
    Wrapper {
        needs_a_verb: false,
        ..runner(name, verbs)
    }
}

const WRAPPERS: [Wrapper; 30] = [
    valued(
        "sudo",
        &[
            "-u",
            "-g",
            "-h",
            "-p",
            "-C",
            "-D",
            "-R",
            "-T",
            "-U",
            "--user",
            "--group",
            "--host",
            "--prompt",
            "--chdir",
            "--chroot",
            "--close-from",
            "--command-timeout",
            "--other-user",
        ],
    ),
    valued("doas", &["-u", "-C"]),
    valued("env", &["-u", "-C", "-S", "-P", "--unset", "--chdir"]),
    valued(
        "xargs",
        &[
            "-I", "-J", "-L", "-n", "-P", "-s", "-E", "-R", "-S", "-d", "-a",
        ],
    ),
    for_a_time("timeout"),
    for_a_time("gtimeout"),
    valued("nice", &["-n"]),
    valued("caffeinate", &["-t", "-w"]),
    valued("exec", &["-a"]),
    valued("stdbuf", &["-i", "-o", "-e"]),
    valued("arch", &["-arch"]),
    valued("sshpass", &["-p", "-f", "-d", "-P"]),
    valued("dotenv", &["-e", "-f", "-p", "-v"]),
    plain("command"),
    plain("builtin"),
    plain("nohup"),
    plain("setsid"),
    runner_by_itself("npx", &[]),
    runner_by_itself("bunx", &[]),
    runner_by_itself("uvx", &[]),
    runner_by_itself("yarn", &["dlx", "exec", "run"]),
    runner_by_itself("pnpm", &["exec", "dlx", "x", "run"]),
    Wrapper {
        verbs: &["run"],
        needs_a_verb: true,
        ..valued("dotenvx", &["-e", "-f", "-fk", "--env", "--env-file"])
    },
    Wrapper {
        verbs: &["run"],
        needs_a_verb: true,
        ..valued(
            "railway",
            &["-e", "-p", "-s", "--environment", "--project", "--service"],
        )
    },
    runner("bun", &["x", "run"]),
    runner("npm", &["exec", "x"]),
    runner("uv", &["run"]),
    runner("poetry", &["run"]),
    runner("pipenv", &["run"]),
    runner("bundle", &["exec"]),
];
const RUNS_WITH_LIVE_SETTINGS: [&str; 1] = ["railway"];
const RUNS_AFTER_DASHES: [&str; 11] = [
    "aws-vault",
    "chamber",
    "doppler",
    "dotenv",
    "dotenvx",
    "infisical",
    "mise",
    "op",
    "railway",
    "teller",
    "vaulted",
];
const ALSO_CALLED: [(&str, &str); 5] = [
    ("firebase-tools", "firebase"),
    ("k", "kubectl"),
    ("netlify-cli", "netlify"),
    ("sequelize-cli", "sequelize"),
    ("tf", "terraform"),
];

pub(super) struct Begun<'a> {
    pub(super) settings: Vec<(&'a str, &'a str)>,
    pub(super) passed: Vec<&'a str>,
    pub(super) is_live: bool,
    pub(super) words: &'a [String],
}

pub(super) fn begin(words: &[String]) -> Begun<'_> {
    let (mut settings, mut passed) = (Vec::new(), Vec::new());
    let (mut rest, mut by_env, mut is_live) = (words, false, false);
    while let Some((word, following)) = rest.split_first() {
        if let Some(setting) = setting(word) {
            settings.push(setting);
            rest = following;
        } else if LEADS_ON.contains(&word.as_str()) {
            rest = following;
        } else if by_env && word == SUBSTITUTED {
            passed.push(word.as_str());
            rest = following;
        } else if let Some(skipped) = wraps(called(word), following) {
            by_env = called(word) == "env";
            is_live |= RUNS_WITH_LIVE_SETTINGS.contains(&called(word));
            let (over, after) = following.split_at(skipped.min(following.len()));
            passed.extend(over.iter().map(String::as_str));
            rest = after;
        } else {
            break;
        }
    }
    Begun {
        settings,
        passed,
        is_live,
        words: rest,
    }
}

fn wraps(name: &str, following: &[String]) -> Option<usize> {
    if RUNS_AFTER_DASHES.contains(&name)
        && let Some(at) = following.iter().position(|word| word == "--")
    {
        return Some(at + 1);
    }
    let wrapper = WRAPPERS.iter().find(|wrapper| wrapper.name == name)?;
    let mut at = past_flags(following, wrapper.valued, 0);
    let verb = following.get(at).map(String::as_str);
    let is_said = verb.is_some_and(|verb| wrapper.verbs.contains(&verb));
    if is_said {
        at = past_flags(following, wrapper.valued, at + 1);
    }
    (is_said || !wrapper.needs_a_verb).then_some(at + wrapper.operands)
}

pub(super) fn called(word: &str) -> &str {
    let name = last_part(word);
    let bare = name.split('@').next().filter(|bare| !bare.is_empty());
    let name = bare.unwrap_or(name);
    let known = ALSO_CALLED.iter().find(|(other, _)| *other == name);
    known.map_or(name, |(_, name)| name)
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

pub(super) fn runs_a_file(call: Call<'_>) -> Option<&str> {
    let is_a_shell = SHELLS.contains(&call.program) || matches!(call.program, "source" | ".");
    let file = call.rest().first().copied();
    file.filter(|_| is_a_shell)
}

pub(super) fn said_after_c(call: Call<'_>) -> Option<String> {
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
