use std::net::{Ipv4Addr, TcpListener};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_core::StoreError;
use ade_git::Ports;

const FIRST: u16 = 42_000;
const LAST: u16 = 48_999;
const IN_A_BLOCK: u16 = 10;
const SOMEBODY_ELSE: &str = "/";

pub struct OwnPorts {
    known: Arc<dyn Ports>,
    own: Vec<(u16, TcpListener)>,
}

fn blocks() -> impl DoubleEndedIterator<Item = u16> {
    (FIRST..=LAST).step_by(usize::from(IN_A_BLOCK))
}

fn sits_on(port: u16) -> Option<TcpListener> {
    TcpListener::bind((Ipv4Addr::LOCALHOST, port)).ok()
}

fn taken_for_this_test(first: u16) -> Option<(u16, TcpListener)> {
    let sign = sits_on(first + IN_A_BLOCK - 1)?;
    sits_on(first).map(|_| (first, sign))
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
