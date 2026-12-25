use ade_words as say;
use gpui_kit::assets::IconName;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Role {
    Guard,
    Data,
    Release,
    Designer,
    Checker,
    Reviewer,
    Explorer,
    Planner,
    Writer,
    Maker,
    Anyone,
}

const WORDS: [(Role, &[&str]); 10] = [
    (Role::Guard, &["security", "secure", "auditor", "pentester"]),
    (
        Role::Data,
        &["data", "database", "db", "sql", "migration", "migrations"],
    ),
    (
        Role::Release,
        &[
            "release", "releaser", "build", "deploy", "deployer", "devops", "ci", "infra",
            "packager",
        ],
    ),
    (Role::Designer, &["design", "designer", "ui", "ux"]),
    (
        Role::Checker,
        &[
            "qa",
            "test",
            "tests",
            "tester",
            "testing",
            "check",
            "checker",
            "gate",
            "gatekeeper",
            "verify",
            "verifier",
            "validator",
        ],
    ),
    (
        Role::Reviewer,
        &["review", "reviewer", "critic", "judge", "simplifier"],
    ),
    (
        Role::Explorer,
        &[
            "explore",
            "explorer",
            "research",
            "researcher",
            "search",
            "searcher",
            "scout",
            "investigator",
            "analyst",
            "guide",
        ],
    ),
    (
        Role::Planner,
        &[
            "plan",
            "planner",
            "planning",
            "architect",
            "orchestrator",
            "lead",
        ],
    ),
    (
        Role::Writer,
        &[
            "docs",
            "doc",
            "documentation",
            "writer",
            "editor",
            "translator",
        ],
    ),
    (
        Role::Maker,
        &[
            "implement",
            "implementer",
            "implementor",
            "developer",
            "dev",
            "coder",
            "engineer",
            "builder",
            "programmer",
            "fixer",
            "debugger",
            "frontend",
            "backend",
            "mobile",
            "ios",
            "android",
        ],
    ),
];

const DEEDS: [(Role, &[&str]); 7] = [
    (Role::Reviewer, &["review", "critique", "ревью"]),
    (
        Role::Checker,
        &["test", "verify", "check", "validate", "провер", "протест"],
    ),
    (
        Role::Explorer,
        &[
            "find",
            "explore",
            "research",
            "look",
            "investigate",
            "read",
            "search",
            "trace",
            "locate",
            "study",
            "найд",
            "изуч",
            "посмотр",
            "исслед",
        ],
    ),
    (Role::Planner, &["plan", "спланир"]),
    (
        Role::Writer,
        &["document", "describe", "опиш", "задокумент"],
    ),
    (Role::Designer, &["design", "нарис"]),
    (
        Role::Maker,
        &[
            "add",
            "implement",
            "fix",
            "build",
            "create",
            "refactor",
            "port",
            "move",
            "rename",
            "update",
            "make",
            "remove",
            "replace",
            "добав",
            "исправ",
            "сдела",
            "перенес",
            "реализ",
            "создай",
        ],
    ),
];

fn words(name: &str) -> Vec<String> {
    let mut words = vec![String::new()];
    let mut small = false;
    for letter in name.chars() {
        if !letter.is_alphanumeric() || (small && letter.is_uppercase()) {
            words.push(String::new());
        }
        if letter.is_alphanumeric()
            && let Some(word) = words.last_mut()
        {
            word.extend(letter.to_lowercase());
        }
        small = letter.is_lowercase();
    }
    words
}

impl Role {
    pub fn of(name: &str) -> Self {
        let said = words(name);
        WORDS
            .iter()
            .find(|(_, known)| said.iter().any(|word| known.contains(&word.as_str())))
            .map_or(Role::Anyone, |(role, _)| *role)
    }

    pub fn of_agent(kind: &str, task: &str) -> Self {
        let known = Self::of(kind);
        if known != Role::Anyone {
            return known;
        }
        let first = task.split_whitespace().next().unwrap_or_default();
        let first = first.to_lowercase();
        let is_russian = |deed: &str| !deed.is_ascii();
        let says = |deed: &str| match is_russian(deed) {
            true => first.starts_with(deed),
            false => first == deed,
        };
        DEEDS
            .iter()
            .find(|(_, deeds)| deeds.iter().any(|deed| says(deed)))
            .map_or(Role::Anyone, |(role, _)| *role)
    }

    pub fn noun(self) -> &'static str {
        match self {
            Role::Guard => say::roles::security(),
            Role::Data => say::roles::data(),
            Role::Release => say::roles::release(),
            Role::Designer => say::roles::designer(),
            Role::Checker => say::roles::tester(),
            Role::Reviewer => say::roles::reviewer(),
            Role::Explorer => say::roles::explorer(),
            Role::Planner => say::roles::planner(),
            Role::Writer => say::roles::writer(),
            Role::Maker => say::roles::builder(),
            Role::Anyone => say::roles::agent(),
        }
    }

    pub fn icon(self) -> IconName {
        match self {
            Role::Guard => IconName::Shield,
            Role::Data => IconName::Database,
            Role::Release => IconName::Package,
            Role::Designer => IconName::Palette,
            Role::Checker => IconName::FlaskConical,
            Role::Reviewer => IconName::Glasses,
            Role::Explorer => IconName::Compass,
            Role::Planner => IconName::Route,
            Role::Writer => IconName::BookOpen,
            Role::Maker => IconName::Hammer,
            Role::Anyone => IconName::Bot,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Role;

    #[test]
    fn a_role_is_read_from_the_words_of_its_name() {
        for (name, role) in [
            ("planner", Role::Planner),
            ("Plan", Role::Planner),
            ("implementer", Role::Maker),
            ("frontend-developer", Role::Maker),
            ("reviewer", Role::Reviewer),
            ("phase-reviewer", Role::Reviewer),
            ("codeReviewer", Role::Reviewer),
            ("qa", Role::Checker),
            ("rust-gatekeeper", Role::Checker),
            ("test_engineer", Role::Checker),
            ("Explore", Role::Explorer),
            ("gpui-researcher", Role::Explorer),
            ("ui-designer", Role::Designer),
            ("docs-writer", Role::Writer),
            ("security-reviewer", Role::Guard),
            ("data-engineer", Role::Data),
            ("release", Role::Release),
            ("builder", Role::Maker),
            ("general-purpose", Role::Anyone),
            ("claude", Role::Anyone),
            ("", Role::Anyone),
        ] {
            assert_eq!(Role::of(name), role, "{name}");
        }
    }

    #[test]
    fn a_general_agent_is_known_by_the_first_word_of_its_task() {
        for (kind, task, role) in [
            ("general-purpose", "Add the sub function", Role::Maker),
            ("general-purpose", "Find who calls add", Role::Explorer),
            ("general-purpose", "Проверь сборку", Role::Checker),
            ("general-purpose", "Добавь поле", Role::Maker),
            ("general-purpose", "Parser reads calc.py", Role::Anyone),
            ("general-purpose", "Readiness of the app", Role::Anyone),
            ("reviewer", "Add notes", Role::Reviewer),
            ("general-purpose", "", Role::Anyone),
        ] {
            assert_eq!(Role::of_agent(kind, task), role, "{task}");
        }
    }

    #[test]
    fn a_word_inside_another_word_is_not_a_role() {
        assert_eq!(Role::of("latest"), Role::Anyone);
        assert_eq!(Role::of("aquarium"), Role::Anyone);
    }
}
