use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_core::{Store, StoreAsk, StoreError};
use ade_git::Ports;

use super::Link;

pub struct FarPorts {
    host: Arc<Link>,
    reads: Arc<Store>,
}

impl FarPorts {
    pub fn through(host: Arc<Link>, reads: Arc<Store>) -> Self {
        Self { host, reads }
    }
}

impl Ports for FarPorts {
    fn lent(&self) -> Result<Vec<(u16, PathBuf)>, StoreError> {
        self.reads.ports_lent()
    }

    fn lend(&self, copy: &Path, first: u16) -> Result<bool, StoreError> {
        let wanted = copy.to_owned();
        let ask = StoreAsk::LendPort {
            copy: wanted.clone(),
            first,
        };
        self.host.writes_and_waits(ask)?;
        Ok(self.lent()?.contains(&(first, wanted)))
    }

    fn free(&self, copy: &Path) -> Result<(), StoreError> {
        let copy = copy.to_owned();
        Ok(self.host.writes_and_waits(StoreAsk::FreePort { copy })?)
    }
}
