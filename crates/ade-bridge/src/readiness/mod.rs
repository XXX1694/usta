mod account;
mod claude;
mod places;
mod step;
mod version;

pub use account::{Account, Method, Untold, account_question, names_a_gateway, read_account};
pub use claude::{
    ClaudeCode, Installed, Programs, Silence, asking_for_others, programs_question, read_programs,
};
pub use places::Places;
pub use step::Step;
pub use version::CliVersion;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Readiness {
    pub claude: ClaudeCode,
    pub account: Account,
}

impl Readiness {
    pub fn is_ready(&self) -> bool {
        matches!(self.claude, ClaudeCode::Found(_))
            && matches!(self.account, Account::SignedIn(_) | Account::Unknown(_))
    }

    pub fn is_settled(&self) -> bool {
        self.is_ready() && self.account != Account::Unknown(Untold::NoAnswer)
    }

    pub fn is_checking(&self) -> bool {
        match &self.claude {
            ClaudeCode::Checking => true,
            ClaudeCode::Found(_) => self.account == Account::Checking,
            _ => false,
        }
    }

    pub fn next_step(&self) -> Option<Step> {
        match &self.claude {
            ClaudeCode::Missing | ClaudeCode::Broken => Some(Step::Install),
            ClaudeCode::Outdated(_) => Some(Step::Update),
            ClaudeCode::Found(_) if self.account.needs_sign_in() => Some(Step::SignIn),
            _ => None,
        }
    }
}
