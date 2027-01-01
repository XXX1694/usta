use std::path::Path;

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

fn is_wrong_for(own: &Team, meets: impl FnOnce(&str) -> bool) -> bool {
    match own {
        Team::Nobody => false,
        Team::NotRead => true,
        Team::Named(team) => !wanted(team).is_some_and(|wanted| meets(&wanted)),
    }
}

fn is_wrong_beside(own: &Team, token: Option<Token>) -> bool {
    is_wrong_for(own, |wanted| {
        token.is_some_and(|token| asked::meets(token, wanted))
    })
}

fn is_wrong_at_beside(own: &Team, program: &Path) -> bool {
    is_wrong_for(own, |wanted| asked::meets_at(program, wanted))
}

pub(crate) fn is_wrong(token: Option<Token>) -> bool {
    is_wrong_beside(&asked::own_team(), token)
}

pub(crate) fn is_wrong_at(program: &Path) -> bool {
    is_wrong_at_beside(&asked::own_team(), program)
}

#[cfg(all(test, target_os = "macos"))]
pub(crate) fn is_not_of_apple(program: &Path) -> bool {
    !asked::meets_at(program, "anchor apple")
}

#[cfg(target_os = "macos")]
mod asked {
    use std::path::Path;
    use std::ptr::null_mut;
    use std::sync::OnceLock;

    use core_foundation::base::{CFType, TCFType as _};
    use core_foundation::data::CFData;
    use core_foundation::dictionary::{CFDictionary, CFDictionaryRef};
    use core_foundation::string::{CFString, CFStringRef};
    use core_foundation::url::CFURL;
    use security_framework::os::macos::code_signing::{
        Flags, GuestAttributes, SecCode, SecRequirement, SecStaticCode,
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

    pub(super) fn meets_at(program: &Path, wanted: &str) -> bool {
        let Some(file) = CFURL::from_path(program, false) else {
            return false;
        };
        let code = SecStaticCode::from_path(&file, Flags::NONE);
        let requirement = wanted.parse::<SecRequirement>();
        let every_part = Flags::CHECK_ALL_ARCHITECTURES;
        match (code, requirement) {
            (Ok(code), Ok(wanted)) => code.check_validity(every_part, &wanted).is_ok(),
            _ => false,
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod asked {
    use std::path::Path;

    use super::{Team, Token};

    pub(super) fn own_team() -> Team {
        Team::Nobody
    }

    pub(super) fn meets(_: Token, _: &str) -> bool {
        false
    }

    pub(super) fn meets_at(_: &Path, _: &str) -> bool {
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
    fn a_file_is_known_by_its_signature_before_anybody_starts_it() {
        let folder = tempfile::tempdir().unwrap();
        let apples = Path::new("/usr/bin/nc");
        let unsigned = folder.path().join("Usta");
        std::fs::write(&unsigned, "#!/bin/sh\ncat\n").unwrap();
        let copied = folder.path().join("nc");
        std::fs::copy(apples, &copied).unwrap();
        let mut changed = std::fs::read(apples).unwrap();
        let last = changed.len() - 1;
        changed[last / 2] ^= 0xff;
        let spoiled = folder.path().join("spoiled");
        std::fs::write(&spoiled, changed).unwrap();

        assert!(asked::meets_at(apples, "anchor apple"));
        assert!(asked::meets_at(apples, "identifier \"com.apple.nc\""));
        assert!(asked::meets_at(&copied, "anchor apple"), "it is the file");
        assert!(!asked::meets_at(apples, "identifier \"com.apple.ls\""));
        assert!(!asked::meets_at(apples, &wanted("ABCDE12345").unwrap()));
        assert!(!asked::meets_at(&unsigned, "anchor apple"));
        assert!(!asked::meets_at(&spoiled, "anchor apple"), "changed since");
        assert!(!asked::meets_at(
            &folder.path().join("nothing"),
            "anchor apple"
        ));

        assert!(!is_wrong_at(&unsigned), "the tests are signed by nobody");
        let ours = Team::Named("ABCDE12345".to_owned());
        assert!(is_wrong_at_beside(&ours, apples), "nc is not of our team");
        assert!(is_wrong_at_beside(&ours, &unsigned));
        assert!(is_wrong_at_beside(&Team::NotRead, apples));
        assert!(!is_wrong_at_beside(&Team::Nobody, &unsigned));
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
