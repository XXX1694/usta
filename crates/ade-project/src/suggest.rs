use std::path::Path;

use ade_core::Surface;

use crate::config::{Check, Run};
use crate::detect::{Finding, parts};
use crate::error::ProjectError;
use crate::node;
use crate::on_device::Apps;

const ROLES: [&str; 3] = ["planner", "implementer", "reviewer"];
const TESTER: &str = "qa";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Suggestion {
    pub run: Run,
    pub checks: Vec<Check>,
    pub agents: Vec<&'static str>,
    pub apps: Apps,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Part {
    pub(crate) setup: Option<String>,
    pub(crate) dev: Option<String>,
    pub(crate) preview: Option<String>,
    pub(crate) checks: Vec<(&'static str, String)>,
}

impl Part {
    pub(crate) fn check(&mut self, name: &'static str, line: impl Into<String>) {
        self.checks.push((name, line.into()));
    }

    fn with(mut self, name: &'static str, line: impl Into<String>) -> Self {
        self.check(name, line);
        self
    }

    fn with_if(self, wanted: bool, name: &'static str, line: impl Into<String>) -> Self {
        if wanted { self.with(name, line) } else { self }
    }

    fn setup(mut self, line: &str) -> Self {
        self.setup = Some(line.to_owned());
        self
    }

    fn dev_if(mut self, wanted: bool, line: &str) -> Self {
        if wanted {
            self.dev = Some(line.to_owned());
        }
        self
    }
}

pub fn suggest(root: &Path) -> Result<Suggestion, ProjectError> {
    if !root.is_dir() {
        return Err(ProjectError::NotAFolder(root.to_path_buf()));
    }
    let found = parts(root)?;
    let alone = found.len() == 1 && found.iter().all(|(folder, _)| folder == root);
    let mut suggestion = Suggestion {
        apps: Apps::read(root),
        ..Suggestion::default()
    };
    let mut setups = Vec::new();
    let mut tested = false;
    for (folder, finding) in &found {
        let part = part(folder, finding);
        tested |= finding
            .surfaces
            .iter()
            .any(|surface| *surface != Surface::Runtime);
        let place = folder
            .strip_prefix(root)
            .ok()
            .map(|inside| inside.to_string_lossy().into_owned())
            .filter(|inside| !inside.is_empty());
        let there = |line: String| match &place {
            Some(place) => format!("cd {} && {line}", quote(place)),
            None => line,
        };
        setups.extend(part.setup.map(there));
        if suggestion.run.dev.is_none() {
            suggestion.run.dev = part.dev.map(there);
            suggestion.run.preview = part.preview;
        }
        for (name, line) in part.checks {
            let name = match (&place, alone) {
                (Some(place), _) => format!("{place} {name}"),
                (None, true) => name.to_owned(),
                (None, false) => format!("{} {name}", finding.label.to_lowercase()),
            };
            if suggestion.checks.iter().all(|check| check.name != name) {
                suggestion.checks.push(Check::new(name, there(line)));
            }
        }
    }
    suggestion.run.setup = match setups.len() {
        0 => None,
        1 => setups.pop(),
        _ => Some(
            setups
                .iter()
                .map(|line| format!("({line})"))
                .collect::<Vec<_>>()
                .join(" && "),
        ),
    };
    suggestion.agents = ROLES.to_vec();
    if tested {
        suggestion.agents.push(TESTER);
    }
    Ok(suggestion)
}

fn part(folder: &Path, finding: &Finding) -> Part {
    let has = |name: &str| folder.join(name).exists();
    let holds = |file: &str, text: &str| {
        std::fs::read_to_string(folder.join(file)).is_ok_and(|content| content.contains(text))
    };
    let gradle = if has("gradlew") {
        "./gradlew"
    } else {
        "gradle"
    };
    let web = finding.surfaces.contains(&Surface::Web);
    match finding.label {
        "Flutter" => Part::default()
            .setup("flutter pub get")
            .dev_if(true, "flutter run")
            .with("analyze", "flutter analyze")
            .with_if(has("test"), "test", "flutter test"),
        "Dart" => Part::default()
            .setup("dart pub get")
            .with("analyze", "dart analyze")
            .with_if(has("test"), "test", "dart test"),
        "Swift" => {
            Part::default()
                .with("build", "swift build")
                .with_if(has("Tests"), "test", "swift test")
        }
        "Android" => Part::default()
            .with("lint", format!("{gradle} lint"))
            .with("test", format!("{gradle} test")),
        "Gradle" => Part::default().with("check", format!("{gradle} check")),
        "Rust" => {
            let all = if holds("Cargo.toml", "[workspace]") {
                " --workspace"
            } else {
                ""
            };
            Part::default()
                .dev_if(has("src/main.rs"), "cargo run")
                .with("check", format!("cargo check{all} --all-targets"))
                .with("test", format!("cargo test{all}"))
        }
        "Go" => Part::default()
            .dev_if(has("main.go"), "go run .")
            .with("vet", "go vet ./...")
            .with("test", "go test ./..."),
        "Django" => Part::default()
            .dev_if(true, "python manage.py runserver")
            .with("check", "python manage.py check")
            .with("test", "python manage.py test"),
        "Python" => {
            let lints =
                has("ruff.toml") || has(".ruff.toml") || holds("pyproject.toml", "[tool.ruff");
            let tests = has("tests") || holds("pyproject.toml", "[tool.pytest");
            Part::default()
                .with_if(lints, "lint", "ruff check .")
                .with_if(tests, "test", "pytest")
        }
        "Ruby" => Part::default()
            .setup("bundle install")
            .with_if(has("bin/rails"), "test", "bin/rails test")
            .with_if(
                !has("bin/rails") && has("spec"),
                "test",
                "bundle exec rspec",
            ),
        "PHP" => Part::default().setup("composer install").with_if(
            holds("composer.json", "\"test\""),
            "test",
            "composer test",
        ),
        "Maven" => Part::default().with("test", "mvn -q test"),
        "Xcode" => Part::default(),
        label => node::defaults(folder, label, web),
    }
}

pub(crate) fn quote(text: &str) -> String {
    let plain = text
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || b"-_./".contains(&byte));
    if plain && !text.is_empty() {
        text.to_owned()
    } else {
        format!("'{}'", text.replace('\'', "'\\''"))
    }
}
