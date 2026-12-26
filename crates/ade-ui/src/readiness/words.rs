use ade_bridge::readiness::{
    Account, ClaudeCode, CliVersion, Installed, Method, Readiness, Silence, Step,
};
use ade_words as say;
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
        Step::Install if readiness.claude == ClaudeCode::Broken => say::readiness::install_again(),
        Step::Install => say::readiness::install(),
        Step::Update => say::readiness::update(),
        Step::SignIn => say::readiness::sign_in(),
        Step::SignInToConsole => say::readiness::pay_per_use_instead(),
    }
}

fn version(installed: &Installed) -> Option<String> {
    installed.version.map(|version| version.to_string())
}

pub(crate) fn claude(readiness: &Readiness) -> Told {
    match &readiness.claude {
        ClaudeCode::Checking => {
            Told::new(Stands::Looking, say::readiness::looking_for_claude_code())
        }
        ClaudeCode::Found(_) => Told::new(Stands::Ready, "Claude Code"),
        ClaudeCode::Missing => Told::missing(
            say::readiness::install_claude_code(),
            say::readiness::agent_usta_works_with(),
        )
        .mended_by(Step::Install),
        ClaudeCode::Broken => Told::missing(
            say::readiness::install_claude_code_again(),
            say::readiness::it_is_on_this(),
        )
        .mended_by(Step::Install),
        ClaudeCode::Outdated(installed) => {
            let yours = version(installed).unwrap_or_default();
            let needed = CliVersion::TELLS_WHAT_IT_SAYS;
            Told::missing(
                say::readiness::update_claude_code(),
                say::readiness::you_have_an_old_one(yours, needed),
            )
            .mended_by(Step::Update)
        }
        ClaudeCode::Silent(Silence::Shell) => {
            Told::new(Stands::Looking, say::readiness::still_looking_for_claude())
                .noted(say::readiness::your_shell_takes_long())
        }
        ClaudeCode::Silent(Silence::Claude) => {
            Told::new(Stands::Looking, say::readiness::waiting_for_claude_code())
                .noted(say::readiness::its_first_start_can())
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
        _ => say::readiness::company_cloud(),
    }
}

fn signed_in(method: &Method) -> String {
    match method {
        Method::Subscription(Some(name)) => plan(name),
        Method::Subscription(None) | Method::LongLived | Method::Other => {
            say::readiness::signed_in().to_owned()
        }
        Method::ApiKey => say::readiness::api_key().to_owned(),
        Method::Cloud(provider) => cloud(provider).to_owned(),
        Method::Gateway => say::readiness::company_gateway().to_owned(),
    }
}

pub(crate) fn account_there(readiness: &Readiness) -> Option<SharedString> {
    if !matches!(readiness.claude, ClaudeCode::Found(_)) {
        return None;
    }
    match &readiness.account {
        Account::SignedIn(method) => Some(signed_in(method).into()),
        Account::Unknown(_) => Some(say::readiness::account_not_checked().into()),
        Account::Checking | Account::SignedOut | Account::Expired => None,
    }
}

pub(crate) fn account(readiness: &Readiness) -> Told {
    match &readiness.account {
        Account::Checking => Told::new(Stands::Looking, say::readiness::looking_for_your_account()),
        Account::SignedIn(_) | Account::Unknown(_) => {
            Told::new(Stands::Ready, say::readiness::account())
        }
        Account::SignedOut => Told::missing(
            say::readiness::sign_in_to_claude(),
            say::readiness::opens_your_browser_needs(),
        )
        .mended_by(Step::SignIn),
        Account::Expired => Told::missing(
            say::readiness::sign_in_to_claude_again(),
            say::readiness::your_sign_in_has(),
        )
        .mended_by(Step::SignIn),
    }
}
