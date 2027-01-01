use std::env;
use std::ffi::OsString;
use std::fmt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use ade_core::{Program, find_program};

const TOLD: &str = "SCRCPY_SERVER_PATH";
const SCRCPY: &str = "scrcpy";
const SERVER: &str = "scrcpy-server";
const SHARED: &str = "share/scrcpy/scrcpy-server";
const MACPORTS: &str = "/opt/local/bin";
const USUAL: [&str; 3] = ["/opt/homebrew", "/usr/local", "/opt/local"];
const ANSWERS_WITHIN: Duration = Duration::from_secs(10);
const LONGEST: usize = 24;
const DIFFERS: &str = "The server version (";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Dialect {
    SizeAtTheStart,
    SizeOnTheWay,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stranger {
    TooOld,
    TooNew,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Version(String);

impl fmt::Display for Version {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl Version {
    pub(super) fn unknown() -> Self {
        Self("0".to_owned())
    }

    pub(super) fn of(text: &str) -> Option<Self> {
        let text = text.trim();
        let text = text.strip_prefix('v').unwrap_or(text);
        let is_plain =
            |letter: char| letter.is_ascii_alphanumeric() || matches!(letter, '.' | '-' | '_');
        let is_one = text.starts_with(|first: char| first.is_ascii_digit())
            && text.len() <= LONGEST
            && text.chars().all(is_plain);
        is_one.then(|| Self(text.to_owned()))
    }

    pub(super) fn wanted_by(said: &str) -> Option<Self> {
        let (_, after) = said.split_once(DIFFERS)?;
        let (version, _) = after.split_once(')')?;
        Self::of(version)
    }

    pub(super) fn dialect(&self) -> Result<Dialect, Stranger> {
        let first = self.0.split(['.', '-', '_']).next().unwrap_or_default();
        match first.parse() {
            Ok(0 | 1) => Err(Stranger::TooOld),
            Ok(2 | 3) => Ok(Dialect::SizeAtTheStart),
            Ok(4 | 5) => Ok(Dialect::SizeOnTheWay),
            Ok(6..=u32::MAX) | Err(_) => Err(Stranger::TooNew),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Installed {
    pub(super) server: PathBuf,
    pub(super) program: Option<PathBuf>,
}

impl Installed {
    pub(super) fn here() -> Option<Self> {
        let program = find_program(SCRCPY, &[PathBuf::from(MACPORTS)]);
        Self::among(env::var_os(TOLD), program, &USUAL.map(PathBuf::from))
    }

    fn among(told: Option<OsString>, program: Option<PathBuf>, usual: &[PathBuf]) -> Option<Self> {
        let server = match told.filter(|told| !told.is_empty()) {
            Some(told) => Some(PathBuf::from(told)).filter(|server| server.is_file()),
            None => {
                let beside = program.as_deref().map(beside).unwrap_or_default();
                let shared = usual.iter().map(|prefix| prefix.join(SHARED));
                beside
                    .into_iter()
                    .chain(shared)
                    .find(|server| server.is_file())
            }
        };
        server.map(|server| Self { server, program })
    }

    pub(super) fn version(&self) -> Version {
        let named = self.server.file_name().and_then(|name| {
            let after = name.to_str()?.strip_prefix(SERVER)?;
            Version::of(after.strip_prefix('-')?.trim_end_matches(".jar"))
        });
        named
            .or_else(|| self.told_by_the_program())
            .unwrap_or_else(Version::unknown)
    }

    fn told_by_the_program(&self) -> Option<Version> {
        let program = Program::at(self.program.as_ref()?);
        let said = program.text(&["--version"], ANSWERS_WITHIN).ok()?;
        said.split_whitespace()
            .skip_while(|word| *word != SCRCPY)
            .nth(1)
            .and_then(Version::of)
    }
}

fn beside(program: &Path) -> Vec<PathBuf> {
    let real = program.canonicalize().ok();
    let folders = [real.as_deref(), Some(program)];
    folders
        .into_iter()
        .flatten()
        .filter_map(Path::parent)
        .flat_map(|folder| {
            let prefix = folder.parent().map(|prefix| prefix.join(SHARED));
            [prefix, Some(folder.join(SERVER))]
        })
        .flatten()
        .collect()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::fs;
    use std::os::unix::fs::symlink;

    use super::super::tests::script::script;
    use super::*;

    fn written(path: PathBuf) -> PathBuf {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "a server").unwrap();
        path
    }

    #[test]
    fn the_server_of_homebrew_is_found_beside_its_program() {
        let room = tempfile::tempdir().unwrap();
        let room = room.path().canonicalize().unwrap();
        let cellar = room.join("Cellar/scrcpy");
        written(cellar.join("3.2").join(SHARED));
        let server = written(cellar.join("3.3.4").join(SHARED));
        let kept = written(cellar.join("3.3.4/bin/scrcpy"));
        let program = room.join("bin/scrcpy");
        fs::create_dir_all(room.join("bin")).unwrap();
        symlink(&kept, &program).unwrap();
        let found = Installed::among(None, Some(program), &[]).unwrap();
        assert_eq!(found.server, server);
        let unpacked = written(room.join("scrcpy-macos/scrcpy"));
        let server = written(room.join("scrcpy-macos/scrcpy-server"));
        let found = Installed::among(None, Some(unpacked), &[]).unwrap();
        assert_eq!(found.server, server);
    }

    #[test]
    fn the_program_says_its_version_and_a_silent_one_leaves_it_open() {
        let room = tempfile::tempdir().unwrap();
        let program = room.path().join("scrcpy");
        let asked = |does: &str| {
            script(&program, does);
            let server = room.path().join("scrcpy-server");
            let program = Some(program.clone());
            Installed { server, program }.version()
        };
        let printed =
            "printf 'scrcpy 3.3.4 <https://github.com/Genymobile/scrcpy>\\n\\nDependencies:\\n'";
        assert_eq!(asked(printed), Version("3.3.4".to_owned()));
        assert_eq!(asked("exit 1"), Version::unknown());
    }

    #[test]
    fn the_path_that_scrcpy_documents_wins_and_a_wrong_one_is_not_replaced() {
        let room = tempfile::tempdir().unwrap();
        let usual = [room.path().join("usual")];
        let shared = written(usual[0].join(SHARED));
        let named = written(room.path().join("scrcpy-server-v4.0"));
        let told = Installed::among(Some(named.clone().into()), None, &usual).unwrap();
        assert_eq!(told.server, named);
        assert_eq!(told.version(), Version("4.0".to_owned()));
        let gone = room.path().join("gone");
        assert_eq!(Installed::among(Some(gone.into()), None, &usual), None);
        let found = Installed::among(Some(OsString::new()), None, &usual).unwrap();
        assert_eq!(found.server, shared);
        assert_eq!(found.version(), Version::unknown());
        assert_eq!(Installed::among(None, None, &[]), None);
    }

    #[test]
    fn a_version_is_known_by_its_first_number_and_is_safe_in_a_shell() {
        let dialect = |text: &str| Version::of(text).map(|version| version.dialect());
        assert_eq!(dialect("1.25"), Some(Err(Stranger::TooOld)));
        for old in ["2.0", "2.7", "v3.3.4"] {
            assert_eq!(dialect(old), Some(Ok(Dialect::SizeAtTheStart)), "{old}");
        }
        for new in ["4.0", "5.2"] {
            assert_eq!(dialect(new), Some(Ok(Dialect::SizeOnTheWay)), "{new}");
        }
        assert_eq!(dialect("6.0"), Some(Err(Stranger::TooNew)));
        for refused in ["", "x", "3.3;reboot", "3 3", "$(id)", &"3".repeat(40)] {
            assert_eq!(dialect(refused), None, "{refused}");
        }
    }

    #[test]
    fn a_server_that_refuses_says_which_version_it_is() {
        let said = "[server] ERROR: The server version (3.3.4) does not match the client (0)";
        assert_eq!(Version::wanted_by(said), Version::of("3.3.4"));
        assert_eq!(Version::wanted_by("[server] INFO: Device: x"), None);
    }
}
