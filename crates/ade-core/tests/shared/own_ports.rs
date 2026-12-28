use std::io::ErrorKind;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use ade_core::StoreError;
use ade_git::Ports;

const FIRST: u16 = 42_000;
const LAST: u16 = 48_999;
const IN_A_BLOCK: u16 = 10;
const SOMEBODY_ELSE: &str = "/";
const HERE: [IpAddr; 2] = [
    IpAddr::V4(Ipv4Addr::LOCALHOST),
    IpAddr::V6(Ipv6Addr::LOCALHOST),
];
const ANSWERS_WITHIN: Duration = Duration::from_millis(200);

pub struct OwnPorts {
    known: Arc<dyn Ports>,
    own: Vec<(u16, TcpListener)>,
}

fn blocks() -> impl DoubleEndedIterator<Item = u16> {
    (FIRST..=LAST).step_by(usize::from(IN_A_BLOCK))
}

fn is_free_as_the_lender_sees_it(port: u16) -> bool {
    HERE.iter().all(|here| {
        let door = SocketAddr::new(*here, port);
        let answers = TcpStream::connect_timeout(&door, ANSWERS_WITHIN).is_ok();
        let held = TcpListener::bind(door).is_err_and(|no| no.kind() == ErrorKind::AddrInUse);
        !answers && !held
    })
}

fn taken_for_this_test(first: u16) -> Option<(u16, TcpListener)> {
    let last = (Ipv4Addr::LOCALHOST, first + IN_A_BLOCK - 1);
    let sign = TcpListener::bind(last).ok()?;
    is_free_as_the_lender_sees_it(first).then_some((first, sign))
}

impl OwnPorts {
    pub fn of(known: Arc<impl Ports + 'static>, blocks_wanted: usize) -> Arc<Self> {
        let free = blocks().rev().filter_map(taken_for_this_test);
        let own: Vec<_> = free.take(blocks_wanted).collect();
        assert_eq!(own.len(), blocks_wanted, "this Mac has no free block");
        Arc::new(Self { known, own })
    }

    fn is_own(&self, first: u16) -> bool {
        self.own.iter().any(|(own, _)| *own == first)
    }
}

impl Ports for OwnPorts {
    fn lent(&self) -> Result<Vec<(u16, PathBuf)>, StoreError> {
        let mut lent = self.known.lent()?;
        let of_others = blocks().filter(|first| !self.is_own(*first));
        lent.extend(of_others.map(|first| (first, PathBuf::from(SOMEBODY_ELSE))));
        Ok(lent)
    }

    fn lend(&self, copy: &Path, first: u16) -> Result<bool, StoreError> {
        assert!(self.is_own(first), "{first} is a block of somebody else");
        self.known.lend(copy, first)
    }

    fn free(&self, copy: &Path) -> Result<(), StoreError> {
        self.known.free(copy)
    }
}
