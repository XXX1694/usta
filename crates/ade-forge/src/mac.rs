use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use ade_core::forge::Kind;
use ade_core::lack::Lack;
use ade_core::program::{Program, find_program};

use crate::door::Door;
use crate::hub::Hub;
use crate::watch::Doors;

const GH: &str = "gh";
const SOON: Duration = Duration::from_secs(20);

type History = Box<dyn Fn(&Path, &str) -> bool + Send + Sync>;

pub struct OnThisMac {
    shell: PathBuf,
    history: History,
    hub: Mutex<Option<(PathBuf, Arc<Hub>)>>,
}

impl OnThisMac {
    pub fn new(
        login_shell: impl Into<PathBuf>,
        is_in_the_history: impl Fn(&Path, &str) -> bool + Send + Sync + 'static,
    ) -> Self {
        Self {
            shell: login_shell.into(),
            history: Box::new(is_in_the_history),
            hub: Mutex::new(None),
        }
    }

    fn hub(&self) -> Result<Arc<Hub>, Lack> {
        let path = find_program(GH, &[]).ok_or(Lack::NoProgram)?;
        let mut known = self.hub.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((at, hub)) = &*known
            && *at == path
        {
            return Ok(Arc::clone(hub));
        }
        let hub = Hub::new(Program::at(&path)).or_as_in_the_terminal(&self.shell);
        let hub = Arc::new(hub);
        *known = Some((path, Arc::clone(&hub)));
        Ok(hub)
    }
}

pub fn is_signed_in_to_github() -> bool {
    let asks = ["auth", "status", "--hostname", "github.com"];
    let gh = find_program(GH, &[]).map(|path| Program::at(path).unattended());
    gh.is_some_and(|gh| gh.ask(&asks, SOON).is_ok_and(|answer| answer.is_good()))
}

impl Doors for OnThisMac {
    fn door(&self, kind: Kind) -> Result<Arc<dyn Door>, Lack> {
        match kind {
            Kind::GitHub => Ok(self.hub()?),
            Kind::GitLab => Err(Lack::NoProgram),
        }
    }

    fn is_in_the_history(&self, root: &Path, sha: &str) -> bool {
        (self.history)(root, sha)
    }
}
