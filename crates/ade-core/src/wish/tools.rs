use super::act::Act;
use super::call::Call;
use super::step::{Found, name_of};

const SHELLS: [&str; 5] = ["sh", "bash", "zsh", "dash", "fish"];
const SPEAKERS: [&str; 6] = ["python", "python3", "node", "ruby", "perl", "deno"];
const RUNS_WORDS: [&str; 12] = [
    "-c",
    "-e",
    "--eval",
    "-p",
    "--print",
    "-r",
    "--require",
    "--import",
    "--loader",
    "-i",
    "--experimental-loader",
    "-E",
];
const TESTS: [&str; 7] = [
    "vitest", "jest", "pytest", "rspec", "phpunit", "mocha", "ctest",
];
const KNOWN_TO_NPX: [&str; 9] = [
    "vitest", "jest", "mocha", "tsc", "eslint", "prettier", "prisma", "vite", "next",
];
const REPLACES: [&str; 3] = ["--fix", "--write", "-w"];

pub(super) fn is_fed_a_script(call: Call<'_>) -> bool {
    let speaks = SHELLS.contains(&call.program) || SPEAKERS.contains(&call.program);
    let mut rest = call.rest().into_iter();
    speaks && (rest.next().is_none() || call.has(&["-s"]))
}

pub(super) fn act(call: Call<'_>) -> Option<Found> {
    let rest = call.rest();
    let sub = rest.first().copied().unwrap_or_default();
    let known = match call.program {
        "npm" | "pnpm" | "yarn" | "bun" => npm(call),
        "npx" | "bunx" | "uvx" if KNOWN_TO_NPX.contains(&sub) => return by_npx(call, sub),
        "npx" | "bunx" | "uvx" => match (sub, rest.get(1)) {
            ("playwright", Some(&"test")) => Some(Act::Test),
            _ => Some(Act::DownloadAndRun),
        },
        "pipx" if sub == "install" => Some(Act::InstallProgram),
        "pipx" => Some(Act::DownloadAndRun),
        program if TESTS.contains(&program) => Some(Act::Test),
        "tsc" | "mypy" => Some(Act::CheckCode),
        "black" if !call.has(&["--check", "--diff"]) => Some(Act::Format),
        "ruff" if sub == "format" && !call.has(&["--check", "--diff"]) => Some(Act::Format),
        "eslint" | "prettier" | "ruff" | "black" | "gofmt" | "swiftlint" | "swiftformat" => {
            Some(match call.has(&REPLACES) || call.program == "swiftformat" {
                true => Act::Format,
                false => Act::CheckCode,
            })
        }
        "cargo" => cargo(call),
        "go" if call.has(&["-exec", "-toolexec", "-vettool"]) => None,
        "go" => match sub {
            "test" => Some(Act::Test),
            "vet" => Some(Act::CheckCode),
            "build" => Some(Act::Build),
            "get" => Some(Act::AddPackage),
            "install" => Some(Act::InstallProgram),
            "mod" => Some(Act::InstallDependencies),
            "fmt" => Some(Act::Format),
            _ => None,
        },
        "flutter" | "dart" => flutter(call),
        "swift" => match sub {
            "test" => Some(Act::Test),
            "build" => Some(Act::Build),
            _ => None,
        },
        "xcodebuild" if rest.contains(&"test") => Some(Act::Test),
        "xcodebuild" if call.has(&["-list", "-version", "-showsdks"]) => {
            Some(Act::LookThroughFolders)
        }
        "xcodebuild" => Some(Act::Build),
        "pip" | "pip3" => pip(call),
        "brew" => match sub {
            "install" | "upgrade" => Some(Act::InstallProgram),
            "uninstall" | "remove" | "rm" => Some(Act::RemoveProgram),
            "list" | "info" | "search" => Some(Act::LookThroughFolders),
            _ => None,
        },
        "bundle" | "pod" => match (sub, rest.get(1).copied()) {
            ("install", _) => Some(Act::InstallDependencies),
            ("update", _) => Some(Act::UpdatePackages),
            ("trunk", Some("push")) => Some(Act::Publish),
            _ => None,
        },
        "gem" if sub == "push" => Some(Act::Publish),
        "twine" if sub == "upload" => Some(Act::Publish),
        "make" | "just" => make(call),
        program if SHELLS.contains(&program) || SPEAKERS.contains(&program) => script(call),
        _ => return None,
    };
    Some(known.into())
}

fn by_npx(call: Call<'_>, named: &str) -> Option<Found> {
    let at = call.all.iter().position(|word| word == named)?;
    let inner = call.after(at + 1);
    act(inner).or_else(|| super::servers::act(inner))
}

fn npm(call: Call<'_>) -> Option<Act> {
    let rest = call.without_values_of(&["--filter", "-F", "--prefix", "--workspace", "-w"]);
    let sub = rest.first().copied().unwrap_or_default();
    let packages = rest.len().saturating_sub(1);
    let for_the_mac = call.has(&["-g", "--global"]) || call.has(&["--location"]);
    Some(match sub {
        "install" | "i" | "add" | "ci" => match (packages, for_the_mac) {
            (0, _) => Act::InstallDependencies,
            (_, true) => Act::InstallProgram,
            (1, _) => Act::AddPackage,
            (many, _) => Act::AddPackages(many),
        },
        "uninstall" | "remove" | "rm" | "un" if for_the_mac => Act::RemoveProgram,
        "uninstall" | "remove" | "rm" | "un" => Act::RemovePackage,
        "update" | "up" | "upgrade" if for_the_mac => Act::InstallProgram,
        "update" | "up" | "upgrade" => Act::UpdatePackages,
        "test" | "t" => Act::Test,
        "publish" => Act::Publish,
        "start" => Act::ProjectScript(sub.to_owned()),
        "run" | "run-script" => Act::ProjectScript(name_of(rest.get(1)?)?),
        "dlx" | "exec" | "x" | "create" => Act::DownloadAndRun,
        "init" if packages > 0 => Act::DownloadAndRun,
        "" if call.program == "yarn" && call.all.is_empty() => Act::InstallDependencies,
        _ => return None,
    })
}

fn cargo(call: Call<'_>) -> Option<Act> {
    let rest = call.rest();
    let mut rest = rest.iter().filter(|word| !word.starts_with('+'));
    Some(match rest.next().copied()? {
        "test" | "nextest" => Act::Test,
        "clippy" if call.has(&["--fix"]) => Act::Format,
        "clippy" | "check" => Act::CheckCode,
        "fmt" if call.has(&["--check"]) => Act::CheckCode,
        "fmt" => Act::Format,
        "build" => Act::Build,
        "add" => Act::AddPackage,
        "remove" => Act::RemovePackage,
        "update" => Act::UpdatePackages,
        "install" => Act::InstallProgram,
        "uninstall" => Act::RemoveProgram,
        "publish" if call.has(&["--dry-run", "-n"]) => Act::Build,
        "publish" => Act::Publish,
        _ => return None,
    })
}

fn flutter(call: Call<'_>) -> Option<Act> {
    let rest = call.rest();
    let sub = rest.first().copied()?;
    Some(match (sub, rest.get(1).copied().unwrap_or_default()) {
        ("test", _) => Act::Test,
        ("analyze", _) => Act::CheckCode,
        ("format", _) => Act::Format,
        ("build", _) => Act::Build,
        ("run", _) if call.program == "flutter" => Act::RunOnDevice,
        ("pub", "add") => Act::AddPackage,
        ("pub", "get") => Act::InstallDependencies,
        ("pub", "remove") => Act::RemovePackage,
        ("pub", "upgrade") => Act::UpdatePackages,
        ("pub", "publish") if call.has(&["--dry-run", "-n"]) => Act::CheckCode,
        ("pub", "publish") => Act::Publish,
        _ => return None,
    })
}

fn pip(call: Call<'_>) -> Option<Act> {
    let rest = call.rest();
    let named = rest.get(1..).unwrap_or_default();
    Some(match rest.first().copied()? {
        "install" if call.has(&["-r", "--requirement", "-e", "--editable"]) => {
            Act::InstallDependencies
        }
        "install" => match named {
            [] => return None,
            ["."] => Act::InstallDependencies,
            [_] => Act::AddPackage,
            many => Act::AddPackages(many.len()),
        },
        "uninstall" => Act::RemovePackage,
        "list" | "show" | "freeze" => Act::LookThroughFolders,
        _ => return None,
    })
}

fn make(call: Call<'_>) -> Option<Act> {
    let leads_away = [
        "-C",
        "-f",
        "--directory",
        "--file",
        "--makefile",
        "--justfile",
    ];
    if call.has(&leads_away)
        || call
            .flags()
            .any(|flag| flag.starts_with("-C") || flag.starts_with("-f"))
    {
        return None;
    }
    let is_a_goal =
        |word: &&str| !word.contains('=') && !word.chars().all(|it| it.is_ascii_digit());
    let goals: Vec<&str> = call.rest().into_iter().filter(is_a_goal).collect();
    match goals.as_slice() {
        [] => Some(Act::ProjectScript("default".to_owned())),
        ["test"] => Some(Act::Test),
        [goal] => name_of(goal).map(Act::ProjectScript),
        [goal, ..] if call.program == "just" => name_of(goal).map(Act::ProjectScript),
        _ => None,
    }
}

fn module(call: Call<'_>, at: usize) -> Option<Act> {
    let inner = call.after(at + 2);
    match inner.program {
        "pytest" | "unittest" => Some(Act::Test),
        "http.server" => Some(Act::Serve),
        "mypy" => Some(Act::CheckCode),
        "pip" => pip(inner),
        _ => None,
    }
}

fn runs_words(words: &[String]) -> bool {
    let call = Call {
        program: "",
        all: words,
    };
    call.has(&RUNS_WORDS)
}

fn script(call: Call<'_>) -> Option<Act> {
    let is_a_shell = SHELLS.contains(&call.program);
    let named = call.all.iter().position(|word| word == "-m");
    if let Some(at) = named.filter(|at| !is_a_shell && !runs_words(&call.all[..*at])) {
        return module(call, at);
    }
    let by_words = runs_words(call.all) || (is_a_shell && call.has_letter('c'));
    if by_words || call.all.is_empty() || call.program == "perl" {
        return None;
    }
    if call.program == "deno" {
        return match call.rest().as_slice() {
            ["test", ..] => Some(Act::Test),
            ["check" | "lint", ..] => Some(Act::CheckCode),
            ["run", file, ..] => name_of(file).map(Act::ScriptFile),
            _ => None,
        };
    }
    if call.has(&["--test"]) {
        return Some(Act::Test);
    }
    let rest = call.rest();
    let file = rest.first().filter(|file| !file.contains('$'))?;
    name_of(file).map(Act::ScriptFile)
}
