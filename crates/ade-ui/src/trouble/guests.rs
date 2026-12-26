use ade_core::{Cause, Guest, GuestTrouble, Trouble};
use ade_words as say;
use chrono::{DateTime, Utc};

use super::acts::{Act, Acts, Case, acts};
use super::words::{Told, kept, told_of};

fn after_it_ended(trouble: &Trouble, case: Case) -> &'static str {
    match case.runs || case.returns {
        true => kept(trouble),
        false => say::guests::stays_to_read(),
    }
}

fn how_to_sign_in(id: &str) -> &'static str {
    let known = ade_host::known_guest(id);
    match known.is_some_and(|known| known.instead.is_some()) {
        true => say::guests::sign_in_with_a_key(),
        false => say::guests::sign_in_there_then_start(),
    }
}

pub fn told_of_a_guest(trouble: &Trouble, guest: &Guest, now: DateTime<Utc>, case: Case) -> Told {
    let name = guest.name.as_str();
    let ended = after_it_ended(trouble, case);
    let (headline, advice) = match &trouble.cause {
        Cause::RanUnasked => (
            say::guests::ran_unasked(name),
            say::guests::usta_stopped_it().to_owned(),
        ),
        Cause::RanAnother => (
            say::guests::ran_another(name),
            say::guests::usta_stopped_it().to_owned(),
        ),
        Cause::Guest(lacks) => match lacks {
            GuestTrouble::Program => (
                say::guests::is_not_here(name),
                say::guests::install_it_then_start().to_owned(),
            ),
            GuestTrouble::SignIn => (
                say::guests::not_signed_in(name),
                how_to_sign_in(&guest.id).to_owned(),
            ),
            GuestTrouble::Access => (
                say::guests::account_not_let_in(name),
                how_to_sign_in(&guest.id).to_owned(),
            ),
            GuestTrouble::Trust => (
                say::guests::asks_to_trust(name),
                say::guests::answer_there_then_start().to_owned(),
            ),
            GuestTrouble::Update => (
                say::guests::is_too_old(name),
                say::guests::update_it_then_start().to_owned(),
            ),
            GuestTrouble::Node => (
                say::guests::needs_node(name),
                say::guests::install_node_then_start().to_owned(),
            ),
            GuestTrouble::Protocol(version) => (
                say::guests::cannot_talk_yet().to_owned(),
                say::guests::speaks_another_acp(version),
            ),
            GuestTrouble::Acp => (
                say::guests::does_not_speak_acp().to_owned(),
                say::guests::check_its_command().to_owned(),
            ),
            GuestTrouble::NotStarted => (say::guests::did_not_start(name), ended.to_owned()),
            GuestTrouble::Closed { .. } => (say::guests::closed_by_itself(name), ended.to_owned()),
            GuestTrouble::Deaf => (say::guests::did_not_listen(name), ended.to_owned()),
        },
        Cause::Cut | Cause::Crashed { .. } | Cause::Killed { .. } => {
            (told_of(trouble, now, case).headline, ended.to_owned())
        }
        _ => return told_of(trouble, now, case),
    };
    Told::new(headline, advice)
}

pub fn acts_of_a_guest(trouble: &Trouble, now: DateTime<Utc>, case: Case) -> Acts {
    let goes_on = match (case.runs, case.returns) {
        (true, _) => Act::GoOn,
        (false, true) if trouble.cut_short => Act::GoOn,
        (false, true) => Act::Resume,
        (false, false) => Act::NewSession,
    };
    match &trouble.cause {
        Cause::RanUnasked | Cause::RanAnother => Acts::only(Act::SeeChanges).and(goes_on),
        Cause::Guest(guest) => match guest {
            GuestTrouble::SignIn | GuestTrouble::Access | GuestTrouble::Trust => {
                Acts::only(Act::OpenTheGuest).and(Act::StartAgain)
            }
            GuestTrouble::Program | GuestTrouble::Update | GuestTrouble::Node => {
                Acts::only(Act::StartAgain)
            }
            GuestTrouble::Protocol(_) | GuestTrouble::Acp => Acts::only(Act::NewSession),
            GuestTrouble::NotStarted => Acts::only(Act::StartAgain).and(Act::OpenTheGuest),
            GuestTrouble::Closed { .. } | GuestTrouble::Deaf => Acts::only(goes_on),
        },
        Cause::NotStarted | Cause::FolderMissing | Cause::FolderRefused => acts(trouble, now, case),
        _ => Acts::only(goes_on),
    }
}

pub fn command_for(trouble: &Trouble, guest: &Guest) -> Option<&'static str> {
    let known = ade_host::known_guest(&guest.id).filter(|_| guest.line.is_none())?;
    let line = match &trouble.cause {
        Cause::Guest(GuestTrouble::Program) => &known.install,
        Cause::Guest(GuestTrouble::Update) => &known.update,
        _ => &None,
    };
    line.as_deref()
}

#[cfg(test)]
mod tests {
    use ade_words::{Tongue, said_in};

    use super::*;

    const LONGEST_HEADLINE: usize = 48;
    const LONGEST_ADVICE: usize = 90;

    fn every() -> [Cause; 13] {
        [
            GuestTrouble::Program,
            GuestTrouble::SignIn,
            GuestTrouble::Access,
            GuestTrouble::Trust,
            GuestTrouble::Update,
            GuestTrouble::Node,
            GuestTrouble::Protocol(2),
            GuestTrouble::Acp,
            GuestTrouble::NotStarted,
            GuestTrouble::Closed { code: Some(1) },
            GuestTrouble::Deaf,
        ]
        .map(Cause::Guest)
        .into_iter()
        .chain([Cause::RanUnasked, Cause::RanAnother])
        .collect::<Vec<_>>()
        .try_into()
        .unwrap()
    }

    #[test]
    fn every_reason_has_its_own_short_words_and_a_button_in_both_languages() {
        let guest = Guest::named("gemini", "Gemini CLI");
        for tongue in Tongue::ALL {
            let told = said_in(tongue, || {
                every().map(|cause| {
                    let trouble = Trouble::new(cause);
                    told_of_a_guest(&trouble, &guest, Utc::now(), Case::default())
                })
            });
            for (at, one) in told.iter().enumerate() {
                assert!(one.headline.chars().count() <= LONGEST_HEADLINE, "{one:?}");
                assert!(one.advice.chars().count() <= LONGEST_ADVICE, "{one:?}");
                let twins = told.iter().filter(|other| other.headline == one.headline);
                assert_eq!(twins.count(), 1, "{at}: {one:?}");
            }
        }
        for cause in every() {
            let acts = acts_of_a_guest(&Trouble::new(cause), Utc::now(), Case::default());
            assert!(acts.main.is_some_and(|act| !act.label().is_empty()));
        }
    }

    #[test]
    fn what_cannot_go_on_is_never_offered_to() {
        let died = Trouble::new(Cause::Guest(GuestTrouble::Closed { code: None }));
        let main = |case| acts_of_a_guest(&died, Utc::now(), case).main;
        assert_eq!(main(Case::default()), Some(Act::NewSession));
        let returns = Case {
            returns: true,
            ..Case::default()
        };
        assert_eq!(main(returns), Some(Act::Resume));
        let guest = Guest::named("gemini", "Gemini CLI");
        let told = told_of_a_guest(&died, &guest, Utc::now(), Case::default());
        assert_eq!(told.advice, say::guests::stays_to_read());
        let cut = Trouble::new(Cause::Cut).cutting_short(true);
        let main = |case| acts_of_a_guest(&cut, Utc::now(), case).main;
        assert_eq!(main(returns), Some(Act::GoOn));
        assert_eq!(main(Case::default()), Some(Act::NewSession));
        let told = told_of_a_guest(&cut, &guest, Utc::now(), Case::default());
        assert_eq!(told.advice, say::guests::stays_to_read());
    }

    #[test]
    fn the_command_is_the_one_of_the_agent_that_is_missing() {
        let missing = Trouble::new(Cause::Guest(GuestTrouble::Program));
        let known = Guest::named("gemini", "Gemini CLI");
        assert_eq!(
            command_for(&missing, &known),
            Some("brew install gemini-cli")
        );
        let own = known.clone().run_by("gemini --acp");
        assert_eq!(command_for(&missing, &own), None);
        let asks = Trouble::new(Cause::Guest(GuestTrouble::Trust));
        assert_eq!(command_for(&asks, &known), None);
    }
}
