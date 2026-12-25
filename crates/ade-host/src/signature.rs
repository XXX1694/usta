use crate::caller::Token;

const PROGRAMS: [&str; 2] = ["dev.usta.app", "usta-host"];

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

pub(crate) fn is_wrong(token: Option<Token>) -> bool {
    let Some(team) = asked::own_team() else {
        return false;
    };
    let is_signed = |token| wanted(&team).is_some_and(|wanted| asked::meets(token, &wanted));
    !token.is_some_and(is_signed)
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

    use super::Token;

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

    fn team_of(code: &SecCode) -> Option<String> {
        let mut told: CFDictionaryRef = null_mut();
        let code = code.as_concrete_TypeRef().cast_const().cast();
        let done =
            unsafe { SecCodeCopySigningInformation(code, SIGNING_INFORMATION, &raw mut told) };
        if done != 0 || told.is_null() {
            return None;
        }
        let told: CFDictionary<CFString, CFType> =
            unsafe { CFDictionary::wrap_under_create_rule(told) };
        let name = unsafe { CFString::wrap_under_get_rule(kSecCodeInfoTeamIdentifier) };
        let team = told.find(&name)?.downcast::<CFString>()?;
        Some(team.to_string())
    }

    pub(super) fn own_team() -> Option<String> {
        static OWN: OnceLock<Option<String>> = OnceLock::new();
        let read = || team_of(&SecCode::for_self(Flags::NONE).ok()?);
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
    use super::Token;

    pub(super) fn own_team() -> Option<String> {
        None
    }

    pub(super) fn meets(_: Token, _: &str) -> bool {
        false
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use std::os::fd::AsRawFd as _;
    use std::os::unix::net::UnixListener;
    use std::process::Command;

    use super::*;

    fn token_of(stream: &std::os::unix::net::UnixStream) -> Token {
        let mut token = Token::default();
        let mut length = libc::socklen_t::try_from(size_of::<Token>()).unwrap();
        let read = unsafe {
            libc::getsockopt(
                stream.as_raw_fd(),
                libc::SOL_LOCAL,
                libc::LOCAL_PEERTOKEN,
                token.as_mut_ptr().cast(),
                &raw mut length,
            )
        };
        assert_eq!(read, 0);
        token
    }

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
        let token = token_of(&stream);
        assert!(asked::meets(token, "anchor apple"));
        assert!(asked::meets(token, "identifier \"com.apple.nc\""));
        assert!(!asked::meets(token, "identifier \"com.apple.ls\""));
        assert!(!asked::meets(token, &wanted("ABCDE12345").unwrap()));
        assert!(!asked::meets(Token::default(), "anchor apple"));
        apples.kill().unwrap();
        apples.wait().unwrap();
        assert_eq!(asked::own_team(), None, "the tests are signed by nobody");
        assert!(!is_wrong(Some(token)));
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
