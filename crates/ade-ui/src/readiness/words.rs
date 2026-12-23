use ade_bridge::readiness::{
    Account, ClaudeCode, CliVersion, Installed, Method, Readiness, Silence, Step,
};
use gpui_kit::SharedString;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stands {
    Ready,
    Looking,
    Missing,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Told {
    pub stands: Stands,
    pub title: SharedString,
    pub note: Option<SharedString>,
    pub step: Option<Step>,
}

impl Told {
    fn new(stands: Stands, title: impl Into<SharedString>) -> Self {
        Self {
            stands,
            title: title.into(),
            note: None,
            step: None,
        }
    }

    pub(crate) fn missing(title: &'static str, note: impl Into<SharedString>) -> Self {
        Self::new(Stands::Missing, title).noted(note)
    }

    fn noted(mut self, note: impl Into<SharedString>) -> Self {
        self.note = Some(note.into());
        self
    }

    fn mended_by(mut self, step: Step) -> Self {
        self.step = Some(step);
        self
    }
}

pub(crate) fn label(step: Step, readiness: &Readiness) -> &'static str {
    match step {
        Step::Install if readiness.claude == ClaudeCode::Broken => "Install again",
        Step::Install => "Install",
        Step::Update => "Update",
        Step::SignIn => "Sign in",
        Step::SignInToConsole => "Pay per use instead",
    }
}

fn version(installed: &Installed) -> Option<String> {
    installed.version.map(|version| version.to_string())
}

pub(crate) fn claude(readiness: &Readiness) -> Told {
    match &readiness.claude {
        ClaudeCode::Checking => Told::new(Stands::Looking, "Looking for Claude Code"),
        ClaudeCode::Found(_) => Told::new(Stands::Ready, "Claude Code"),
        ClaudeCode::Missing => Told::missing(
            "Install Claude Code",
            "The agent Usta works with. Needs a paid Claude plan, or you pay per use.",
        )
        .mended_by(Step::Install),
        ClaudeCode::Broken => Told::missing(
            "Install Claude Code again",
            "It is on this Mac but does not start.",
        )
        .mended_by(Step::Install),
        ClaudeCode::Outdated(installed) => {
            let yours = version(installed).unwrap_or_default();
            let needed = CliVersion::TELLS_WHAT_IT_SAYS;
            Told::missing(
                "Update Claude Code",
                format!("You have {yours}. Usta needs {needed} or newer."),
            )
            .mended_by(Step::Update)
        }
        ClaudeCode::Silent(Silence::Shell) => {
            Told::new(Stands::Looking, "Still looking for Claude Code")
                .noted("Your shell takes long to start. Usta keeps asking.")
        }
        ClaudeCode::Silent(Silence::Claude) => {
            Told::new(Stands::Looking, "Waiting for Claude Code")
                .noted("Its first start can take a minute.")
        }
    }
}

pub(crate) fn claude_there(readiness: &Readiness) -> Option<SharedString> {
    let ClaudeCode::Found(installed) = &readiness.claude else {
        return None;
    };
    Some(version(installed).map_or_else(
        || "Claude Code".into(),
        |version| format!("Claude Code {version}").into(),
    ))
}

fn plan(name: &str) -> String {
    let mut letters = name.chars();
    let first = letters.next().map(|first| first.to_uppercase().to_string());
    format!("Claude {}{}", first.unwrap_or_default(), letters.as_str())
}

fn cloud(provider: &str) -> &str {
    match provider {
        "bedrock" => "Amazon Bedrock",
        "vertex" => "Google Cloud",
        "foundry" => "Microsoft Foundry",
        _ => "Company cloud",
    }
}

fn signed_in(method: &Method) -> String {
    match method {
        Method::Subscription(Some(name)) => plan(name),
        Method::Subscription(None) | Method::Other => "Signed in".to_owned(),
        Method::ApiKey => "API key".to_owned(),
        Method::Cloud(provider) => cloud(provider).to_owned(),
        Method::Gateway => "Company gateway".to_owned(),
    }
}

pub(crate) fn account_there(readiness: &Readiness) -> Option<SharedString> {
    if !matches!(readiness.claude, ClaudeCode::Found(_)) {
        return None;
    }
    match &readiness.account {
        Account::SignedIn(method) => Some(signed_in(method).into()),
        Account::Unknown(_) => Some("Account not checked".into()),
        Account::Checking | Account::SignedOut | Account::Expired => None,
    }
}

pub(crate) fn account(readiness: &Readiness) -> Told {
    match &readiness.account {
        Account::Checking => Told::new(Stands::Looking, "Looking for your account"),
        Account::SignedIn(_) | Account::Unknown(_) => Told::new(Stands::Ready, "Account"),
        Account::SignedOut => Told::missing(
            "Sign in to Claude",
            "Opens your browser. Needs a paid plan, such as Pro.",
        )
        .mended_by(Step::SignIn),
        Account::Expired => Told::missing(
            "Sign in to Claude again",
            "Your sign-in has ended. Nothing is lost.",
        )
        .mended_by(Step::SignIn),
    }
}
