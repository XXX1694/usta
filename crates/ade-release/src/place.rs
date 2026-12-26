use std::ffi::CString;
use std::mem::MaybeUninit;
use std::os::unix::ffi::OsStrExt as _;
use std::path::{Path, PathBuf};

use crate::fault::{Elsewhere, Fault};
use crate::hold::is_held;

const PROGRAMS: &str = "Contents/MacOS";
const MOVED: &str = "AppTranslocation";
const BESIDE: &str = "update";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    bundle: PathBuf,
}

impl Place {
    pub fn of(program: &Path) -> Result<Self, Fault> {
        let nowhere = Fault::Elsewhere(Elsewhere::NoApp);
        let program = program.canonicalize().map_err(|_| nowhere.clone())?;
        let folder = program.parent().filter(|it| it.ends_with(PROGRAMS));
        let bundle = folder.and_then(|it| it.ancestors().nth(2));
        Self::at(bundle.ok_or(nowhere)?)
    }

    pub fn at(bundle: &Path) -> Result<Self, Fault> {
        let folder = bundle.parent().ok_or(Fault::Elsewhere(Elsewhere::NoApp))?;
        if bundle.iter().any(|part| part == MOVED) {
            return Err(Fault::Elsewhere(Elsewhere::Moved));
        }
        if is_read_only(folder) {
            return Err(Fault::Elsewhere(Elsewhere::Image));
        }
        if !can_be_written(folder) || !can_be_written(bundle) {
            return Err(Fault::NoRights {
                folder: folder.to_owned(),
            });
        }
        Ok(Self {
            bundle: bundle.to_owned(),
        })
    }

    pub fn bundle(&self) -> &Path {
        &self.bundle
    }

    pub(crate) fn folder(&self) -> &Path {
        self.bundle.parent().unwrap_or(&self.bundle)
    }

    pub(crate) fn beside(&self) -> PathBuf {
        let name = self.bundle.file_name().unwrap_or_default();
        self.bundle
            .with_file_name(format!(".{}.{BESIDE}", name.to_string_lossy()))
    }
}

pub fn is_being_replaced(program: &Path) -> bool {
    Place::of(program).is_ok_and(|place| is_held(place.bundle()))
}

fn as_c(path: &Path) -> Option<CString> {
    CString::new(path.as_os_str().as_bytes()).ok()
}

fn is_read_only(folder: &Path) -> bool {
    let Some(path) = as_c(folder) else {
        return true;
    };
    let mut found = MaybeUninit::<libc::statvfs>::zeroed();
    let read = unsafe { libc::statvfs(path.as_ptr(), found.as_mut_ptr()) };
    let found = unsafe { found.assume_init() };
    read == 0 && found.f_flag & libc::ST_RDONLY != 0
}

fn can_be_written(path: &Path) -> bool {
    as_c(path).is_some_and(|path| unsafe { libc::access(path.as_ptr(), libc::W_OK) } == 0)
}
