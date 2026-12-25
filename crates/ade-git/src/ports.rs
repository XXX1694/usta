use std::io::ErrorKind;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use ade_core::{Store, StoreError};

const FIRST: u16 = 42_000;
const LAST: u16 = 48_999;
const IN_A_BLOCK: u16 = 10;
const HERE: [IpAddr; 2] = [
    IpAddr::V4(Ipv4Addr::LOCALHOST),
    IpAddr::V6(Ipv6Addr::LOCALHOST),
];
const ANSWERS_WITHIN: Duration = Duration::from_millis(200);
const LOOKS_EVERY: Duration = Duration::from_millis(50);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lent {
    pub first: u16,
    pub instead_of: Option<u16>,
}

pub trait Ports: Send + Sync {
    fn lent(&self) -> Result<Vec<(u16, PathBuf)>, StoreError>;
    fn lend(&self, copy: &Path, first: u16) -> Result<bool, StoreError>;
    fn free(&self, copy: &Path) -> Result<(), StoreError>;
}

impl Ports for Store {
    fn lent(&self) -> Result<Vec<(u16, PathBuf)>, StoreError> {
        self.ports_lent()
    }

    fn lend(&self, copy: &Path, first: u16) -> Result<bool, StoreError> {
        self.lend_port(copy, first)
    }

    fn free(&self, copy: &Path) -> Result<(), StoreError> {
        self.free_port_of(copy)
    }
}

pub fn port_env(first: u16) -> [(&'static str, String); 3] {
    [
        ("USTA_PORT", first.to_string()),
        ("USTA_PORTS", IN_A_BLOCK.to_string()),
        ("PORT", first.to_string()),
    ]
}

pub fn port_of(ports: &(impl Ports + ?Sized), copy: &Path) -> Result<Option<Lent>, StoreError> {
    match own(ports, copy)? {
        Some(first) => Ok(Some(Lent {
            first,
            instead_of: None,
        })),
        None => next(ports, copy, None, is_free),
    }
}

pub fn port_to_run(
    ports: &(impl Ports + ?Sized),
    copy: &Path,
    patience: Duration,
) -> Result<Option<Lent>, StoreError> {
    let Some(first) = own(ports, copy)? else {
        return next(ports, copy, None, is_free);
    };
    match gets_free(first, patience) {
        true => Ok(Some(Lent {
            first,
            instead_of: None,
        })),
        false => next(ports, copy, Some(first), is_free),
    }
}

pub fn free_ports_of_the_gone(ports: &(impl Ports + ?Sized)) -> Result<(), StoreError> {
    let lent = ports.lent()?;
    let mut gone = lent.iter().filter(|(_, copy)| !copy.exists());
    gone.try_for_each(|(_, copy)| ports.free(copy))
}

fn own(ports: &(impl Ports + ?Sized), copy: &Path) -> Result<Option<u16>, StoreError> {
    let lent = ports.lent()?;
    let own = lent.into_iter().find(|(_, holder)| holder == copy);
    Ok(own.map(|(first, _)| first))
}

fn next(
    ports: &(impl Ports + ?Sized),
    copy: &Path,
    taken: Option<u16>,
    is_free: impl Fn(u16) -> bool,
) -> Result<Option<Lent>, StoreError> {
    free_ports_of_the_gone(ports)?;
    let lent = ports.lent()?;
    let is_lent = |first: u16| lent.iter().any(|(known, _)| *known == first);
    for first in blocks_after(taken) {
        if !is_lent(first) && is_free(first) && ports.lend(copy, first)? {
            return Ok(Some(Lent {
                first,
                instead_of: taken,
            }));
        }
    }
    Ok(None)
}

fn blocks_after(taken: Option<u16>) -> impl Iterator<Item = u16> {
    let start = taken.map_or(FIRST, |taken| taken.saturating_add(IN_A_BLOCK));
    let later = (start..=LAST).step_by(usize::from(IN_A_BLOCK));
    later.chain((FIRST..start.min(LAST)).step_by(usize::from(IN_A_BLOCK)))
}

fn gets_free(port: u16, patience: Duration) -> bool {
    let until = Instant::now() + patience;
    loop {
        if is_free(port) {
            return true;
        }
        if Instant::now() >= until {
            return false;
        }
        thread::sleep(LOOKS_EVERY);
    }
}

fn is_free(port: u16) -> bool {
    HERE.iter().all(|here| {
        let door = SocketAddr::new(*here, port);
        let answers = TcpStream::connect_timeout(&door, ANSWERS_WITHIN).is_ok();
        let is_held =
            || TcpListener::bind(door).is_err_and(|refused| refused.kind() == ErrorKind::AddrInUse);
        !answers && !is_held()
    })
}

#[cfg(test)]
mod tests {
    use tempfile::TempDir;

    use super::*;

    struct Yard {
        folder: TempDir,
        store: Store,
    }

    impl Yard {
        fn new() -> Self {
            let folder = tempfile::tempdir().unwrap();
            let store = Store::open(&folder.path().join("usta.db")).unwrap();
            Self { folder, store }
        }

        fn copy(&self, name: &str) -> PathBuf {
            let copy = self.folder.path().join(name);
            std::fs::create_dir_all(&copy).unwrap();
            copy
        }
    }

    #[test]
    fn every_copy_has_a_block_of_its_own_and_keeps_it() {
        let yard = Yard::new();
        let (one, two) = (yard.copy("one"), yard.copy("two"));
        let first = next(&yard.store, &one, None, |_| true).unwrap().unwrap();
        let second = next(&yard.store, &two, None, |_| true).unwrap().unwrap();
        assert_eq!((first.first, second.first), (42_000, 42_010));
        assert_eq!(port_of(&yard.store, &one).unwrap(), Some(first));
        assert_eq!(port_of(&yard.store, &two).unwrap(), Some(second));
    }

    #[test]
    fn a_block_somebody_else_sits_on_is_left_for_the_next_one() {
        let yard = Yard::new();
        let copy = yard.copy("one");
        let is_free = |port| port >= 42_020;
        let lent = next(&yard.store, &copy, Some(42_000), is_free).unwrap();
        let moved = Lent {
            first: 42_020,
            instead_of: Some(42_000),
        };
        assert_eq!(lent, Some(moved));
        let known = yard.store.ports_lent().unwrap();
        assert_eq!(known, [(42_020, copy)], "one block for a copy");
    }

    #[test]
    fn the_block_of_a_copy_that_is_gone_is_lent_again() {
        let yard = Yard::new();
        let (one, two) = (yard.copy("one"), yard.copy("two"));
        next(&yard.store, &one, None, |_| true).unwrap();
        std::fs::remove_dir(&one).unwrap();
        let lent = next(&yard.store, &two, None, |_| true).unwrap().unwrap();
        assert_eq!(lent.first, 42_000);
    }

    #[test]
    fn when_all_are_taken_nothing_is_lent() {
        let yard = Yard::new();
        let copy = yard.copy("one");
        assert_eq!(next(&yard.store, &copy, None, |_| false).unwrap(), None);
        assert_eq!(blocks_after(None).count(), 700);
        assert_eq!(blocks_after(Some(48_990)).count(), 700);
        assert_eq!(blocks_after(Some(48_990)).next(), Some(42_000));
    }

    #[test]
    fn a_port_is_free_when_nobody_sits_on_either_address() {
        for place in ["127.0.0.1:0", "[::1]:0", "0.0.0.0:0", "[::]:0"] {
            let sits = TcpListener::bind(place).unwrap();
            let port = sits.local_addr().unwrap().port();
            assert!(!is_free(port), "{place}");
            assert!(!gets_free(port, Duration::ZERO), "{place}");
            thread::scope(|scope| {
                scope.spawn(|| {
                    thread::sleep(LOOKS_EVERY * 3);
                    drop(sits);
                });
                assert!(gets_free(port, Duration::from_secs(20)), "{place}");
            });
        }
    }
}
