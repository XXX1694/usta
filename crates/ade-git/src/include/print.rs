use std::fs::{self, File};
use std::io::{self, Read as _};
use std::os::unix::ffi::OsStrExt as _;
use std::path::Path;

use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

const AT_ONCE: usize = 64 * 1024;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Print {
    sha256: String,
    #[serde(default)]
    is_link: bool,
}

impl Print {
    pub(crate) fn of(place: &Path) -> io::Result<Option<Self>> {
        let meta = fs::symlink_metadata(place)?;
        if meta.is_symlink() {
            let leads = fs::read_link(place)?;
            let sha256 = Sha256::digest(leads.as_os_str().as_bytes());
            return Ok(Some(Self::told(&sha256, true)));
        }
        if !meta.is_file() {
            return Ok(None);
        }
        let mut file = File::open(place)?;
        let room = usize::try_from(meta.len()).map_or(AT_ONCE, |size| AT_ONCE.min(size + 1));
        let (mut hasher, mut some) = (Sha256::new(), vec![0; room]);
        loop {
            match file.read(&mut some)? {
                0 => return Ok(Some(Self::told(&hasher.finalize(), false))),
                read => hasher.update(&some[..read]),
            }
        }
    }

    fn told(sha256: &[u8], is_link: bool) -> Self {
        let sha256 = sha256.iter().map(|byte| format!("{byte:02x}")).collect();
        Self { sha256, is_link }
    }
}
