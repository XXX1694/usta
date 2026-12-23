use std::net::{TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::error::GitError;
use crate::remote::origin_address;
use crate::snag::{Snag, snag};

const PATIENCE: Duration = Duration::from_secs(2);
const ENOUGH: u64 = 64 * 1024 * 1024;
const HTTPS: u16 = 443;
const HTTP: u16 = 80;
const SSH: u16 = 22;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Passing {
    Server { host: String, port: u16 },
    Room(PathBuf),
    Lock(PathBuf),
}

impl Passing {
    pub fn is_over(&self) -> bool {
        match self {
            Passing::Server { host, port } => answers(host, *port),
            Passing::Room(folder) => free_space(folder).is_some_and(|free| free >= ENOUGH),
            Passing::Lock(file) => !file.exists(),
        }
    }
}

pub fn passing(error: &GitError, root: &Path) -> Option<Passing> {
    match snag(error, root) {
        Snag::Offline => {
            let (host, port) = server_of(&origin_address(root)?)?;
            Some(Passing::Server { host, port })
        }
        Snag::DiskFull => Some(Passing::Room(root.to_owned())),
        Snag::Busy => lock_in(error).map(Passing::Lock),
        _ => None,
    }
}

fn lock_in(error: &GitError) -> Option<PathBuf> {
    let GitError::Command { stderr, .. } = error else {
        return None;
    };
    let (before, _) = stderr.split_once(".lock'")?;
    let (_, file) = before.rsplit_once('\'')?;
    Some(PathBuf::from(format!("{file}.lock")))
}

fn server_of(address: &str) -> Option<(String, u16)> {
    let address = address.trim();
    let (usual, place) = match address.split_once("://") {
        Some(("https", rest)) => (HTTPS, rest.split('/').next()?),
        Some(("http", rest)) => (HTTP, rest.split('/').next()?),
        Some(("ssh", rest)) => (SSH, rest.split('/').next()?),
        Some(_) => return None,
        None => (SSH, address.split_once(':')?.0),
    };
    let host = place.rsplit_once('@').map_or(place, |(_, host)| host);
    let (host, port) = match host.rsplit_once(':') {
        Some((host, port)) => (host, port.parse().ok()?),
        None => (host, usual),
    };
    let is_name = !host.is_empty() && !host.contains(['/', '\\']);
    is_name.then(|| (host.to_owned(), port))
}

fn answers(host: &str, port: u16) -> bool {
    (host, port).to_socket_addrs().is_ok_and(|mut doors| {
        doors.any(|door| TcpStream::connect_timeout(&door, PATIENCE).is_ok())
    })
}

#[cfg(unix)]
fn free_space(folder: &Path) -> Option<u64> {
    use std::ffi::CString;
    use std::mem::MaybeUninit;
    use std::os::unix::ffi::OsStrExt;

    let path = CString::new(folder.as_os_str().as_bytes()).ok()?;
    let mut found = MaybeUninit::<libc::statvfs>::uninit();
    let read = unsafe { libc::statvfs(path.as_ptr(), found.as_mut_ptr()) };
    if read != 0 {
        return None;
    }
    let found = unsafe { found.assume_init() };
    Some(u64::from(found.f_bavail).saturating_mul(found.f_frsize))
}

#[cfg(not(unix))]
fn free_space(_: &Path) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use std::net::TcpListener;

    use super::*;

    #[test]
    fn a_server_is_found_in_every_form_of_an_address() {
        let found = |address: &str| server_of(address);
        let named = |host: &str, port| Some((host.to_owned(), port));
        assert_eq!(
            found("https://token@github.com/dev/shop.git"),
            named("github.com", 443)
        );
        assert_eq!(
            found("git@github.com:dev/shop.git"),
            named("github.com", 22)
        );
        assert_eq!(
            found("ssh://git@git.example.com:2222/shop"),
            named("git.example.com", 2222)
        );
        assert_eq!(
            found("http://localhost:3000/shop.git"),
            named("localhost", 3000)
        );
        for address in [
            "/srv/git/shop.git",
            "../shop.git",
            "file:///srv/shop.git",
            "",
        ] {
            assert_eq!(found(address), None, "{address}");
        }
    }

    #[test]
    fn what_may_pass_is_over_when_it_has_passed() {
        let door = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = door.local_addr().unwrap().port();
        let server = Passing::Server {
            host: "127.0.0.1".to_owned(),
            port,
        };
        assert!(server.is_over());
        let silent = Passing::Server {
            host: "127.0.0.1".to_owned(),
            port: 1,
        };
        assert!(!silent.is_over());

        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("index.lock");
        std::fs::write(&file, "").unwrap();
        let refused = GitError::Command {
            args: vec!["commit".to_owned()],
            stderr: format!("fatal: Unable to create '{}': File exists.", file.display()),
        };
        let lock = passing(&refused, folder.path()).unwrap();
        assert_eq!(lock, Passing::Lock(file.clone()));
        assert!(!lock.is_over());
        std::fs::remove_file(&file).unwrap();
        assert!(lock.is_over());
        assert!(Passing::Room(folder.path().to_owned()).is_over());
    }
}
