use std::path::{Path, PathBuf};

use ade_bridge::phone::LEAST;
use ade_core::PhoneLack;
use ade_words as say;

const PLANS: &str = "https://claude.com/pricing";
const HOW: &str = "https://code.claude.com/docs/en/remote-control#remote-control-requires-feature-flag-evaluation";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Act {
    Send,
    Again,
    BringBack,
    Update,
    SignIn,
    SignInWithAPlan,
    Open(&'static str),
    OpenFile(PathBuf),
    Terminal,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reason {
    pub headline: String,
    pub advice: Option<String>,
    pub act: Option<Act>,
}

impl Act {
    pub fn label(&self) -> &'static str {
        match self {
            Act::Send => say::phone::send(),
            Act::Again => say::phone::try_again(),
            Act::BringBack => say::phone::bring_it_back(),
            Act::Update => say::phone::update(),
            Act::SignIn => say::phone::sign_in(),
            Act::SignInWithAPlan => say::phone::sign_in_with_a_plan(),
            Act::Open(PLANS) => say::phone::see_plans(),
            Act::Open(_) => say::phone::show_how(),
            Act::OpenFile(_) => say::phone::open_the_file(),
            Act::Terminal => say::phone::open_terminal(),
        }
    }
}

fn told(headline: impl Into<String>, advice: Option<String>, act: Option<Act>) -> Reason {
    Reason {
        headline: headline.into(),
        advice,
        act,
    }
}

fn name_of(file: &Path) -> String {
    let name = file.file_name().unwrap_or(file.as_os_str());
    name.to_string_lossy().into_owned()
}

pub fn reason(lack: &PhoneLack) -> Reason {
    let some = |text: &str| Some(text.to_owned());
    match lack {
        PhoneLack::Missing => told(
            say::phone::needs_newer(),
            Some(say::phone::needs_version(LEAST)),
            Some(Act::Update),
        ),
        PhoneLack::Old(found) => told(
            say::phone::needs_newer(),
            Some(say::phone::needs_newer_than(LEAST, found)),
            Some(Act::Update),
        ),
        PhoneLack::SignedOut | PhoneLack::Expired => {
            told(say::phone::not_signed_in(), None, Some(Act::SignIn))
        }
        PhoneLack::Key(name) => told(
            say::phone::needs_a_plan(),
            Some(match name {
                Some(name) => say::phone::signed_in_with_the_key(name),
                None => say::phone::signed_in_with_a_key().to_owned(),
            }),
            Some(Act::SignInWithAPlan),
        ),
        PhoneLack::LongToken => told(
            say::phone::needs_an_ordinary_sign_in(),
            some(say::phone::made_with_a_token()),
            Some(Act::SignIn),
        ),
        PhoneLack::Elsewhere => told(
            say::phone::does_not_work_here(),
            some(say::phone::through_a_gateway()),
            None,
        ),
        PhoneLack::NoPlan => told(
            say::phone::needs_a_plan(),
            some(say::phone::which_plans()),
            Some(Act::Open(PLANS)),
        ),
        PhoneLack::ByOrganization => told(say::phone::by_your_organization(), None, None),
        PhoneLack::ByFile(file) => told(
            say::phone::off_in_a_file(name_of(file)),
            None,
            Some(Act::OpenFile(file.clone())),
        ),
        PhoneLack::UntilTheNextStart => told(
            say::phone::off_until_the_next_start(),
            some(say::phone::you_turned_it_off()),
            None,
        ),
        PhoneLack::Flags(name) => told(
            say::phone::shell_in_the_way(),
            name.as_ref().map(say::phone::it_is),
            Some(Act::Open(HOW)),
        ),
        PhoneLack::Consent => told(
            say::phone::answer_once(),
            some(say::phone::answer_once_there()),
            Some(Act::Terminal),
        ),
        PhoneLack::Trust => told(
            say::phone::confirm_this_mac(),
            some(say::phone::sign_in_once_more()),
            Some(Act::SignIn),
        ),
        PhoneLack::Offline => told(say::phone::no_connection(), None, Some(Act::Again)),
        PhoneLack::TakenOver | PhoneLack::Ended => {
            told(say::phone::taken_over(), None, Some(Act::BringBack))
        }
        PhoneLack::Unknown(said) => told(
            say::phone::did_not_connect(),
            Some(said.clone()).filter(|said| !said.is_empty()),
            Some(Act::Terminal),
        ),
    }
}

pub fn why(lack: &PhoneLack) -> &'static str {
    match lack {
        PhoneLack::Missing | PhoneLack::Old(_) => say::phone::why_old(),
        PhoneLack::SignedOut | PhoneLack::Expired | PhoneLack::Trust => {
            say::phone::why_signed_out()
        }
        PhoneLack::Key(_) => say::phone::why_a_key(),
        PhoneLack::LongToken => say::phone::why_a_token(),
        PhoneLack::Elsewhere => say::phone::why_a_gateway(),
        PhoneLack::NoPlan => say::phone::why_no_plan(),
        PhoneLack::ByOrganization
        | PhoneLack::ByFile(_)
        | PhoneLack::UntilTheNextStart
        | PhoneLack::Flags(_) => say::phone::why_turned_off(),
        PhoneLack::Offline => say::phone::why_offline(),
        PhoneLack::Consent
        | PhoneLack::TakenOver
        | PhoneLack::Ended
        | PhoneLack::Unknown(_) => say::phone::why_not_known(),
    }
}

#[cfg(test)]
mod tests {
    use ade_words::{Tongue, said_in};

    use super::*;

    const LONGEST_HEADLINE: usize = 48;
    const LONGEST_ADVICE: usize = 90;

    fn all() -> Vec<PhoneLack> {
        vec![
            PhoneLack::Missing,
            PhoneLack::Old("2.1.310".to_owned()),
            PhoneLack::SignedOut,
            PhoneLack::Expired,
            PhoneLack::Key(Some("ANTHROPIC_AUTH_TOKEN".to_owned())),
            PhoneLack::Key(None),
            PhoneLack::LongToken,
            PhoneLack::Elsewhere,
            PhoneLack::NoPlan,
            PhoneLack::ByOrganization,
            PhoneLack::ByFile("/work/shop/.claude/settings.local.json".into()),
            PhoneLack::UntilTheNextStart,
            PhoneLack::Flags(Some("CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC".to_owned())),
            PhoneLack::Consent,
            PhoneLack::Trust,
            PhoneLack::Offline,
            PhoneLack::TakenOver,
            PhoneLack::Ended,
            PhoneLack::Unknown(String::new()),
        ]
    }

    #[test]
    fn every_lack_has_short_words_in_both_tongues() {
        for tongue in [Tongue::English, Tongue::Russian] {
            for lack in all() {
                let told = said_in(tongue, || reason(&lack));
                let headline = told.headline.chars().count();
                assert!(headline <= LONGEST_HEADLINE, "{}", told.headline);
                let advice = told.advice.unwrap_or_default();
                assert!(advice.chars().count() <= LONGEST_ADVICE, "{advice}");
                assert!(!said_in(tongue, || why(&lack)).is_empty());
            }
        }
    }

    #[test]
    fn only_what_nobody_here_can_mend_has_no_button() {
        let without: Vec<PhoneLack> = all()
            .into_iter()
            .filter(|lack| reason(lack).act.is_none())
            .collect();
        let expected = [
            PhoneLack::Elsewhere,
            PhoneLack::ByOrganization,
            PhoneLack::UntilTheNextStart,
        ];
        assert_eq!(without, expected);
    }

    #[test]
    fn an_unknown_refusal_is_told_in_its_own_words() {
        let said = "Remote Control failed: the moon is in the way";
        let told = reason(&PhoneLack::Unknown(said.to_owned()));
        assert_eq!(told.advice.as_deref(), Some(said));
        assert_eq!(told.act, Some(Act::Terminal));
    }
}
