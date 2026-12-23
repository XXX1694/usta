use ade_bridge::readiness::{
    Account, ClaudeCode, CliVersion, Installed, Method, Readiness, Silence, Step,
};
use gpui_kit::SharedString;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stands {
    Ready,
    Looking,
    Missing,
    Later,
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
        Step::SignInToConsole => "Use API billing",
    }
}

pub(crate) fn caption(step: Step) -> &'static str {
    match step {
        Step::Install => "Anthropic's own installer, in a terminal here",
        Step::Update => "Claude Code's own updater, in a terminal here",
        Step::SignIn | Step::SignInToConsole => "Claude Code's own sign-in, in a terminal here",
    }
}

fn named(installed: &Installed) -> String {
    installed.version.map_or_else(
        || "Claude Code".to_owned(),
        |version| format!("Claude Code {version}"),
    )
}

pub(crate) fn claude(readiness: &Readiness) -> Told {
    match &readiness.claude {
        ClaudeCode::Checking => Told::new(Stands::Looking, "Looking for Claude Code"),
        ClaudeCode::Found(installed) => Told::new(Stands::Ready, named(installed)),
        ClaudeCode::Missing => Told::new(Stands::Missing, "Claude Code is not installed")
            .noted("It is the agent that does the work in Usta.")
            .mended_by(Step::Install),
        ClaudeCode::Broken => Told::new(Stands::Missing, "Claude Code does not start")
            .noted("It is on this Mac but gives no answer. Installing it again repairs it.")
            .mended_by(Step::Install),
        ClaudeCode::Outdated(installed) => {
            Told::new(Stands::Missing, format!("{} is too old", named(installed)))
                .noted(format!(
                    "The chat needs {} or newer.",
                    CliVersion::TELLS_WHAT_IT_SAYS
                ))
                .mended_by(Step::Update)
        }
        ClaudeCode::Silent(Silence::Shell) => {
            Told::new(Stands::Looking, "Your shell takes long to start")
                .noted("Usta asks it where Claude Code is and is still waiting.")
        }
        ClaudeCode::Silent(Silence::Claude) => {
            Told::new(Stands::Looking, "Claude Code takes long to answer")
                .noted("Its first start can take a minute.")
        }
    }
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
        _ => "your company's cloud",
    }
}

fn signed_in(method: &Method) -> String {
    match method {
        Method::Subscription(Some(name)) => format!("Signed in, {}", plan(name)),
        Method::Subscription(None) | Method::Other => "Signed in".to_owned(),
        Method::ApiKey => "Signed in with an API key".to_owned(),
        Method::Cloud(provider) => format!("Signed in through {}", cloud(provider)),
        Method::Gateway => "Signed in through your company's gateway".to_owned(),
    }
}

pub(crate) fn account(readiness: &Readiness) -> Told {
    if readiness.claude.installed().is_none() {
        return Told::new(Stands::Later, "Claude account").noted("after Claude Code");
    }
    match &readiness.account {
        Account::Checking => Told::new(Stands::Looking, "Looking for your account"),
        Account::SignedIn(method) => Told::new(Stands::Ready, signed_in(method)),
        Account::SignedOut => Told::new(Stands::Missing, "You are not signed in to Claude")
            .noted("Your browser opens. It takes a paid Claude plan, such as Pro.")
            .mended_by(Step::SignIn),
        Account::Expired => Told::new(Stands::Missing, "Your sign-in to Claude has ended")
            .noted("Sign in again, nothing is lost.")
            .mended_by(Step::SignIn),
        Account::Unknown(_) => Told::new(Stands::Ready, "Claude account not checked")
            .noted("If you are signed out, Claude Code asks in the terminal."),
    }
}
