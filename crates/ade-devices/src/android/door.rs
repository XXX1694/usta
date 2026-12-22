use std::collections::HashMap;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use http::HeaderValue;

use super::QUICK;
use super::grpc::Fault;
use super::link::Link;

const FILE_START: &str = "pid_";
const FILE_END: &str = ".ini";
const NO_DOOR: &str = "This emulator offers no live stream";
const SILENT: &str = "This emulator does not answer";
const SIGNED_ONLY: &str = "This emulator takes signed requests only";

#[derive(Clone, PartialEq, Eq)]
struct Token(String);

impl fmt::Debug for Token {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Token(hidden)")
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Door {
    pub(super) port: u16,
    pub(super) avd: PathBuf,
    pub(super) launcher: PathBuf,
    process: i32,
    token: Option<Token>,
}

#[derive(Debug, thiserror::Error)]
#[error("{why}")]
pub(super) struct Shut {
    why: String,
    pub(super) is_for_good: bool,
}

impl Shut {
    pub(super) fn for_good(why: impl Into<String>) -> Self {
        Self {
            why: why.into(),
            is_for_good: true,
        }
    }

    pub(super) fn for_now(why: impl Into<String>) -> Self {
        Self {
            why: why.into(),
            is_for_good: false,
        }
    }
}

impl Door {
    pub(super) fn of(link: &Link) -> Result<Self, Shut> {
        let said = link
            .text(&["emu", "avd", "discoverypath"], QUICK)
            .map_err(|error| {
                tracing::debug!(%error, "an emulator does not say where its stream is");
                Shut::for_now(SILENT)
            })?;
        let path = said.lines().next().map(str::trim).unwrap_or_default();
        Self::described_in(Path::new(path))
    }

    pub(super) fn described_in(file: &Path) -> Result<Self, Shut> {
        let shut = || Shut::for_good(NO_DOOR);
        let process = file
            .file_name()
            .and_then(|name| name.to_str())
            .and_then(|name| name.strip_prefix(FILE_START)?.strip_suffix(FILE_END))
            .and_then(|process| process.parse().ok())
            .filter(|process| *process > 1)
            .ok_or_else(shut)?;
        let text = fs::read_to_string(file).map_err(|_| shut())?;
        let fields: HashMap<&str, &str> = text
            .lines()
            .filter_map(|line| line.trim_end().split_once('='))
            .collect();
        let folder = |name: &str| fields.get(name).map(PathBuf::from).unwrap_or_default();
        let port = fields
            .get("grpc.port")
            .and_then(|port| port.parse().ok())
            .filter(|port| *port > 0)
            .ok_or_else(shut)?;
        let token = fields
            .get("grpc.token")
            .filter(|token| !token.is_empty())
            .map(|token| Token((*token).to_owned()));
        if token.is_none() && fields.contains_key("grpc.jwks") {
            return Err(Shut::for_good(SIGNED_ONLY));
        }
        Ok(Self {
            port,
            avd: folder("avd.dir"),
            launcher: folder("launcher.dir"),
            process,
            token,
        })
    }

    pub(super) fn file_of(registry: &Path, process: u32) -> PathBuf {
        registry.join(format!("{FILE_START}{process}{FILE_END}"))
    }

    pub(super) fn is_there(&self) -> bool {
        unsafe { libc::kill(self.process, 0) == 0 }
    }

    pub(super) fn pass(&self) -> Result<Option<HeaderValue>, Fault> {
        let Some(Token(token)) = &self.token else {
            return Ok(None);
        };
        let mut pass = HeaderValue::try_from(format!("Bearer {token}"))
            .map_err(|_| Fault::Silent("an unusable token".to_owned()))?;
        pass.set_sensitive(true);
        Ok(Some(pass))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DESCRIBED: &str = "avd.dir=/avds/Pixel.avd\ngrpc.port=8654\ngrpc.token=c2VjcmV0==\n\
        launcher.dir=/sdk/emulator\ngrpc.jwks=/somewhere\n";

    fn described(name: &str, text: &str) -> Result<Door, Shut> {
        let folder = tempfile::tempdir().map_err(|error| Shut::for_now(error.to_string()))?;
        let file = folder.path().join(name);
        fs::write(&file, text).map_err(|error| Shut::for_now(error.to_string()))?;
        Door::described_in(&file)
    }

    #[test]
    fn the_token_opens_the_door_and_is_never_printed() -> Result<(), Shut> {
        let door = described("pid_4711.ini", DESCRIBED)?;
        assert_eq!((door.port, door.process), (8654, 4711));
        assert_eq!(door.avd, Path::new("/avds/Pixel.avd"));
        let pass = door.pass().ok().flatten();
        assert_eq!(
            pass.as_ref().map(HeaderValue::as_bytes),
            Some(&b"Bearer c2VjcmV0=="[..])
        );
        assert!(!format!("{door:?} {pass:?}").contains("c2VjcmV0"));
        Ok(())
    }

    #[test]
    fn a_door_that_cannot_be_opened_says_why() {
        let why = |name: &str, text: &str| {
            described(name, text)
                .err()
                .map(|shut| shut.to_string())
                .unwrap_or_default()
        };
        assert_eq!(why("pid_4711.ini", "avd.dir=/a\n"), NO_DOOR);
        assert_eq!(why("somebody.ini", DESCRIBED), NO_DOOR);
        assert_eq!(
            why("pid_4711.ini", "grpc.port=8554\ngrpc.jwks=/keys\n"),
            SIGNED_ONLY
        );
        let open = described("pid_4711.ini", "grpc.port=8554\n");
        assert!(open.is_ok_and(|door| door.pass().is_ok_and(|pass| pass.is_none())));
    }
}
