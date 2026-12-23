use chrono::{DateTime, Utc};
use serde::Deserialize;

use super::claude::{Installed, SHELL_IS_UP};
use super::version::CliVersion;

const GATEWAY: &str = "usta-gateway";
const TOLD: &str = "usta-account:";
const TOKEN: &str = "ANTHROPIC_AUTH_TOKEN";
const CLAUDE_LOGIN: &str = "claude.ai";
const LONG_LIVED: &str = "oauth_token";
const API_KEY: &str = "api_key";
const THIRD_PARTY: &str = "third_party";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Method {
    Subscription(Option<String>),
    ApiKey,
    Cloud(String),
    Gateway,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Untold {
    NotAsked,
    NoAnswer,
    Unreadable,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Account {
    #[default]
    Checking,
    SignedIn(Method),
    SignedOut,
    Expired,
    Unknown(Untold),
}

impl Account {
    pub fn needs_sign_in(&self) -> bool {
        matches!(self, Account::SignedOut | Account::Expired)
    }

    pub fn is_known(&self) -> bool {
        !matches!(self, Account::Checking | Account::Unknown(_))
    }
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Status {
    logged_in: Option<bool>,
    auth_method: Option<String>,
    api_provider: Option<String>,
    api_key_source: Option<String>,
    subscription_type: Option<String>,
    login_expires_at: Option<String>,
}

impl Status {
    fn method(self) -> Method {
        match self.auth_method.as_deref() {
            Some(CLAUDE_LOGIN | LONG_LIVED) => Method::Subscription(self.subscription_type),
            Some(API_KEY) => Method::ApiKey,
            Some(THIRD_PARTY) => Method::Cloud(self.api_provider.unwrap_or_default()),
            _ if self.api_key_source.is_some() => Method::ApiKey,
            _ => Method::Other,
        }
    }

    fn has_expired(&self, now: DateTime<Utc>) -> bool {
        self.auth_method.as_deref() == Some(CLAUDE_LOGIN)
            && self
                .login_expires_at
                .as_deref()
                .and_then(|at| DateTime::parse_from_rfc3339(at).ok())
                .is_some_and(|at| at < now)
    }
}

pub fn account_question(claude: &Installed) -> Option<String> {
    claude
        .version
        .filter(|version| *version >= CliVersion::TELLS_THE_ACCOUNT_SAFELY)?;
    let program = match &claude.aside {
        Some(_) => claude.program(),
        None => "command claude".to_owned(),
    };
    let files = "\"$CLAUDE_CONFIG_DIR/settings.json\" \"$HOME/.claude/settings.json\"";
    let steps = [
        format!("echo {SHELL_IS_UP}"),
        format!("[ -n \"${TOKEN}\" ] && echo {GATEWAY}"),
        format!("grep -qs '\"{TOKEN}\" *:' {files} && echo {GATEWAY}"),
        format!("{program} auth status --json 2>/dev/null | sed 's/^/{TOLD}/'"),
    ];
    Some(steps.join("; "))
}

pub fn read_account(said: &[String], finished: bool, now: DateTime<Utc>) -> Account {
    if !finished {
        return Account::Unknown(Untold::NoAnswer);
    }
    let told: String = said
        .iter()
        .filter_map(|line| line.strip_prefix(TOLD))
        .collect();
    let status = told
        .find('{')
        .and_then(|start| serde_json::from_str::<Status>(&told[start..]).ok());
    let gateway = said.iter().any(|line| line == GATEWAY);
    let Some((status, logged_in)) = status.and_then(|status| {
        let logged_in = status.logged_in?;
        Some((status, logged_in))
    }) else {
        return Account::Unknown(Untold::Unreadable);
    };
    match logged_in {
        true if status.has_expired(now) => Account::Expired,
        true => Account::SignedIn(status.method()),
        false if gateway => Account::SignedIn(Method::Gateway),
        false => Account::SignedOut,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: &str = "2026-12-23T12:00:00Z";

    fn read(lines: &[&str], finished: bool) -> Account {
        let said: Vec<String> = lines.iter().map(|line| (*line).to_owned()).collect();
        let now = DateTime::parse_from_rfc3339(NOW).unwrap().to_utc();
        read_account(&said, finished, now)
    }

    fn told(status: &str) -> Account {
        let line = format!("{TOLD}{status}");
        read(&[SHELL_IS_UP, &line], true)
    }

    #[test]
    fn every_kind_of_account_is_a_valid_one() {
        for (status, method) in [
            (
                r#"{"loggedIn":true,"authMethod":"claude.ai","subscriptionType":"max"}"#,
                Method::Subscription(Some("max".to_owned())),
            ),
            (
                r#"{"loggedIn":true,"authMethod":"oauth_token"}"#,
                Method::Subscription(None),
            ),
            (
                r#"{"loggedIn":true,"authMethod":"api_key","apiKeySource":"ANTHROPIC_API_KEY"}"#,
                Method::ApiKey,
            ),
            (
                r#"{"loggedIn":true,"authMethod":"none","apiKeySource":"apiKeyHelper"}"#,
                Method::ApiKey,
            ),
            (
                r#"{"loggedIn":true,"authMethod":"third_party","apiProvider":"bedrock"}"#,
                Method::Cloud("bedrock".to_owned()),
            ),
            (r#"{"loggedIn":true,"authMethod":"new"}"#, Method::Other),
        ] {
            assert_eq!(told(status), Account::SignedIn(method), "{status}");
        }
    }

    #[test]
    fn signed_out_is_said_only_when_claude_code_says_so() {
        let out = r#"{"loggedIn":false,"authMethod":"none"}"#;
        assert_eq!(told(out), Account::SignedOut);
        assert!(told(out).needs_sign_in());
        for unclear in ["", "{}", "{\"loggedIn\":", "command not found", "[]"] {
            assert_eq!(told(unclear), Account::Unknown(Untold::Unreadable));
        }
        assert_eq!(
            read(&[SHELL_IS_UP], false),
            Account::Unknown(Untold::NoAnswer)
        );
        assert!(!Account::Unknown(Untold::NoAnswer).needs_sign_in());
    }

    #[test]
    fn a_token_of_a_gateway_counts_though_claude_code_does_not_report_it() {
        let out = format!("{TOLD}{{\"loggedIn\":false}}");
        let known = read(&[SHELL_IS_UP, GATEWAY, &out], true);
        assert_eq!(known, Account::SignedIn(Method::Gateway));
    }

    #[test]
    fn a_login_past_its_end_has_expired() {
        let ending = |at: &str, method: &str| {
            told(&format!(
                r#"{{"loggedIn":true,"authMethod":"{method}","loginExpiresAt":{at}}}"#
            ))
        };
        let past = "\"2026-12-23T11:59:59.000Z\"";
        assert_eq!(ending(past, "claude.ai"), Account::Expired);
        assert_eq!(ending(past, "api_key"), Account::SignedIn(Method::ApiKey));
        for later in ["\"2026-12-24T00:00:00.000Z\"", "null", "\"soon\""] {
            assert_eq!(
                ending(later, "claude.ai"),
                Account::SignedIn(Method::Subscription(None)),
                "{later}"
            );
        }
    }

    #[test]
    fn a_status_over_many_lines_after_a_notice_is_read() {
        let lines = [
            "usta-account:A new version is available",
            "usta-account:{",
            "usta-account:  \"loggedIn\": true,",
            "usta-account:  \"authMethod\": \"claude.ai\",",
            "usta-account:  \"email\": \"someone@example.com\"",
            "usta-account:}",
        ];
        let known = read(&lines, true);
        assert_eq!(known, Account::SignedIn(Method::Subscription(None)));
        assert!(!format!("{known:?}").contains("someone"));
    }

    #[test]
    fn an_old_version_is_not_asked_because_the_question_could_sign_the_person_out() {
        let of = |version| Installed {
            version,
            aside: None,
        };
        assert_eq!(account_question(&of(None)), None);
        assert_eq!(
            account_question(&of(Some(CliVersion::new(2, 1, 316)))),
            None
        );
        assert!(account_question(&of(Some(CliVersion::new(2, 1, 317)))).is_some());
    }
}
