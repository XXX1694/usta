use crate::caller::Token;

const PROGRAMS: [&str; 2] = ["dev.usta.app", "usta-host"];

#[derive(Clone, Debug, PartialEq, Eq)]
enum Team {
    Nobody,
    Named(String),
    NotRead,
}

fn wanted(team: &str) -> Option<String> {
    let is_plain = !team.is_empty() && team.chars().all(|it| it.is_ascii_alphanumeric());
    let programs = PROGRAMS.map(|program| format!("identifier \"{program}\""));
    is_plain.then(|| {
        format!(
            "anchor apple generic and certificate leaf[subject.OU] = \"{team}\" and ({})",
            programs.join(" or ")
        )
    })
}

fn is_wrong_beside(own: &Team, token: Option<Token>) -> bool {
    let team = match own {
        Team::Nobody => return false,
        Team::NotRead => return true,
        Team::Named(team) => team,
    };
    let is_signed = |token| wanted(team).is_some_and(|wanted| asked::meets(token, &wanted));
    !token.is_some_and(is_signed)
}

pub(crate) fn is_wrong(token: Option<Token>) -> bool {
    is_wrong_beside(&asked::own_team(), token)
}

#[cfg(target_os = "macos")]
mod asked {
    use std::ptr::null_mut;
    use std::sync::OnceLock;

    use core_foundation::base::{CFType, TCFType as _};
    use core_foundation::data::CFData;
    use core_foundation::dictionary::{CFDictionary, CFDictionaryRef};
    use core_foundation::string::{CFString, CFStringRef};
    use security_framework::os::macos::code_signing::{
        Flags, GuestAttributes, SecCode, SecRequirement,
    };

    use super::{Team, Token};

    const SIGNING_INFORMATION: u32 = 1 << 1;

    #[link(name = "Security", kind = "framework")]
    unsafe extern "C" {
        static kSecCodeInfoTeamIdentifier: CFStringRef;
        fn SecCodeCopySigningInformation(
            code: *const std::ffi::c_void,
            flags: u32,
            information: *mut CFDictionaryRef,
        ) -> i32;
    }

    fn team_of(code: &SecCode) -> Team {
        let mut told: CFDictionaryRef = null_mut();
        let code = code.as_concrete_TypeRef().cast_const().cast();
        let done =
            unsafe { SecCodeCopySigningInformation(code, SIGNING_INFORMATION, &raw mut told) };
        if done != 0 || told.is_null() {
            return Team::NotRead;
        }
        let told: CFDictionary<CFString, CFType> =
            unsafe { CFDictionary::wrap_under_create_rule(told) };
        let name = unsafe { CFString::wrap_under_get_rule(kSecCodeInfoTeamIdentifier) };
        let Some(team) = told.find(&name) else {
            return Team::Nobody;
        };
        let team = team.downcast::<CFString>();
        team.map_or(Team::NotRead, |team| Team::Named(team.to_string()))
    }

    pub(super) fn own_team() -> Team {
        static OWN: OnceLock<Team> = OnceLock::new();
        let read = || {
            let own = SecCode::for_self(Flags::NONE);
            own.map_or(Team::NotRead, |own| team_of(&own))
        };
        OWN.get_or_init(read).clone()
    }

    pub(super) fn meets(token: Token, wanted: &str) -> bool {
        let bytes: Vec<u8> = token.iter().flat_map(|part| part.to_ne_bytes()).collect();
        let token = CFData::from_buffer(&bytes);
        let mut attributes = GuestAttributes::new();
        attributes.set_audit_token(token.as_concrete_TypeRef());
        let code = SecCode::copy_guest_with_attribues(None, &attributes, Flags::NONE);
        let requirement = wanted.parse::<SecRequirement>();
        match (code, requirement) {
            (Ok(code), Ok(wanted)) => code.check_validity(Flags::NONE, &wanted).is_ok(),
            _ => false,
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod asked {
    use super::{Team, Token};

    pub(super) fn own_team() -> Team {
        Team::Nobody
    }

    pub(super) fn meets(_: Token, _: &str) -> bool {
        false
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use std::os::unix::net::UnixListener;
    use std::process::Command;

    use super::*;
    use crate::caller::Peer;

    #[test]
    fn a_program_is_known_by_its_signature_and_a_build_without_a_team_asks_for_none() {
        let folder = tempfile::tempdir().unwrap();
        let socket = folder.path().join("door");
        let door = UnixListener::bind(&socket).unwrap();
        let mut apples = Command::new("/usr/bin/nc")
            .arg("-U")
            .arg(&socket)
            .spawn()
            .unwrap();
        let (stream, _) = door.accept().unwrap();
        let token = Peer::of(&stream).unwrap().token().unwrap();
        assert!(asked::meets(token, "anchor apple"));
        assert!(asked::meets(token, "identifier \"com.apple.nc\""));
        assert!(!asked::meets(token, "identifier \"com.apple.ls\""));
        assert!(!asked::meets(token, &wanted("ABCDE12345").unwrap()));
        assert!(!asked::meets(Token::default(), "anchor apple"));
        apples.kill().unwrap();
        apples.wait().unwrap();
        assert_eq!(
            asked::own_team(),
            Team::Nobody,
            "the tests are signed by nobody"
        );
        assert!(!is_wrong(Some(token)));
        let ours = Team::Named("ABCDE12345".to_owned());
        assert!(is_wrong_beside(&ours, Some(token)), "nc is not of our team");
        assert!(is_wrong_beside(&Team::NotRead, Some(token)));
        assert!(
            is_wrong_beside(&Team::NotRead, None),
            "in doubt nobody comes in"
        );
    }

    #[test]
    fn a_team_goes_into_the_requirement_only_if_it_is_plain() {
        let told = wanted("ABCDE12345").unwrap();
        assert!(told.contains("leaf[subject.OU] = \"ABCDE12345\""), "{told}");
        assert!(told.ends_with("(identifier \"dev.usta.app\" or identifier \"usta-host\")"));
        assert_eq!(wanted(""), None);
        assert_eq!(wanted("A\" or true"), None);
    }
}
