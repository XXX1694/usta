use super::{Account, ClaudeCode, Readiness};

const INSTALLER: &str = "curl -fsSL https://claude.ai/install.sh | bash";
const PLAIN: &str = "claude";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Step {
    Install,
    Update,
    SignIn,
    SignInToConsole,
}

impl Step {
    pub fn line(self, readiness: &Readiness) -> String {
        let program = readiness
            .claude
            .installed()
            .map_or_else(|| PLAIN.to_owned(), |installed| installed.program());
        match self {
            Step::Install => INSTALLER.to_owned(),
            Step::Update => format!("{program} update"),
            Step::SignIn => format!("{program} auth login"),
            Step::SignInToConsole => format!("{program} auth login --console"),
        }
    }

    pub fn is_done(self, readiness: &Readiness) -> bool {
        match self {
            Step::Install | Step::Update => matches!(readiness.claude, ClaudeCode::Found(_)),
            Step::SignIn | Step::SignInToConsole => {
                matches!(
                    readiness.account,
                    Account::SignedIn(_) | Account::Unknown(_)
                )
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::readiness::{CliVersion, Installed, Method, Silence, Untold};

    fn found(aside: Option<&str>) -> ClaudeCode {
        ClaudeCode::Found(Installed {
            version: Some(CliVersion::new(2, 1, 357)),
            aside: aside.map(PathBuf::from),
        })
    }

    fn readiness(claude: ClaudeCode, account: Account) -> Readiness {
        Readiness { claude, account }
    }

    #[test]
    fn each_state_leads_to_its_own_step() {
        let old = ClaudeCode::Outdated(Installed::default());
        for (claude, account, step) in [
            (ClaudeCode::Checking, Account::Checking, None),
            (ClaudeCode::Silent(Silence::Shell), Account::Checking, None),
            (ClaudeCode::Missing, Account::Checking, Some(Step::Install)),
            (ClaudeCode::Broken, Account::Checking, Some(Step::Install)),
            (old, Account::Checking, Some(Step::Update)),
            (found(None), Account::Checking, None),
            (found(None), Account::SignedOut, Some(Step::SignIn)),
            (found(None), Account::Expired, Some(Step::SignIn)),
            (found(None), Account::Unknown(Untold::NotAsked), None),
            (found(None), Account::SignedIn(Method::ApiKey), None),
        ] {
            let known = readiness(claude, account);
            assert_eq!(known.next_step(), step, "{known:?}");
        }
    }

    #[test]
    fn what_is_not_known_blocks_nobody() {
        for (account, ready, settled) in [
            (Account::Checking, false, false),
            (Account::SignedOut, false, false),
            (Account::Unknown(Untold::NoAnswer), true, false),
            (Account::Unknown(Untold::NotAsked), true, true),
            (Account::Unknown(Untold::Unreadable), true, true),
            (Account::SignedIn(Method::Gateway), true, true),
        ] {
            let known = readiness(found(None), account);
            assert_eq!(known.is_ready(), ready, "{known:?}");
            assert_eq!(known.is_settled(), settled, "{known:?}");
        }
        let gone = readiness(ClaudeCode::Missing, Account::SignedIn(Method::ApiKey));
        assert!(!gone.is_ready());
    }

    #[test]
    fn the_line_that_is_shown_is_the_line_that_runs() {
        let nothing = Readiness::default();
        assert_eq!(
            Step::Install.line(&nothing),
            "curl -fsSL https://claude.ai/install.sh | bash"
        );
        let on_path = readiness(found(None), Account::SignedOut);
        assert_eq!(Step::Update.line(&on_path), "claude update");
        assert_eq!(Step::SignIn.line(&on_path), "claude auth login");
        assert_eq!(
            Step::SignInToConsole.line(&on_path),
            "claude auth login --console"
        );
        let aside = readiness(found(Some("/Users/a b/claude")), Account::SignedOut);
        assert_eq!(Step::SignIn.line(&aside), "'/Users/a b/claude' auth login");
    }

    #[test]
    fn a_step_is_done_when_what_it_was_for_is_there() {
        let missing = readiness(ClaudeCode::Missing, Account::Checking);
        assert!(!Step::Install.is_done(&missing));
        let signed_out = readiness(found(None), Account::SignedOut);
        assert!(Step::Install.is_done(&signed_out));
        assert!(!Step::SignIn.is_done(&signed_out));
        let ready = readiness(found(None), Account::SignedIn(Method::Other));
        assert!(Step::SignIn.is_done(&ready));
    }
}
