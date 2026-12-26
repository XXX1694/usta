use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use ade_core::forge::{Kind, Repo};
use ade_core::lack::Lack;
use ade_core::program::{Program, find_program};

use crate::door::Door;
use crate::hub::Hub;
use crate::lab::Lab;
use crate::watch::Doors;

const GH: &str = "gh";
const GLAB: &str = "glab";
const BREW: &str = "brew";
const SOON: Duration = Duration::from_secs(20);

type History = Box<dyn Fn(&Path, &str) -> bool + Send + Sync>;
type Known<T> = Mutex<Option<(PathBuf, Arc<T>)>>;

pub struct OnThisMac {
    shell: PathBuf,
    history: History,
    hub: Known<Hub>,
    lab: Known<Lab>,
}

fn kept<T>(known: &Known<T>, name: &str, make: impl FnOnce(Program) -> T) -> Result<Arc<T>, Lack> {
    let path = find_program(name, &[]).ok_or(Lack::NoProgram)?;
    let mut known = known.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((at, door)) = &*known
        && *at == path
    {
        return Ok(Arc::clone(door));
    }
    let door = Arc::new(make(Program::at(&path)));
    *known = Some((path, Arc::clone(&door)));
    Ok(door)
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
            lab: Mutex::new(None),
        }
    }
}

pub fn program_of(kind: Kind) -> &'static str {
    match kind {
        Kind::GitHub => GH,
        Kind::GitLab => GLAB,
    }
}

pub fn is_here(kind: Kind) -> bool {
    find_program(program_of(kind), &[]).is_some()
}

pub fn can_install_here() -> bool {
    find_program(BREW, &[]).is_some()
}

pub fn is_signed_in(repo: &Repo) -> bool {
    let asks = ["auth", "status", "--hostname", &repo.domain];
    let program = find_program(program_of(repo.kind), &[]);
    let program = program.map(|path| Program::at(path).unattended());
    program.is_some_and(|it| it.ask(&asks, SOON).is_ok_and(|answer| answer.is_good()))
}

impl Doors for OnThisMac {
    fn door(&self, kind: Kind) -> Result<Arc<dyn Door>, Lack> {
        match kind {
            Kind::GitHub => Ok(kept(&self.hub, GH, |gh| {
                Hub::new(gh).or_as_in_the_terminal(&self.shell)
            })?),
            Kind::GitLab => Ok(kept(&self.lab, GLAB, |glab| {
                Lab::new(glab).or_as_in_the_terminal(&self.shell)
            })?),
        }
    }

    fn is_in_the_history(&self, root: &Path, sha: &str) -> bool {
        (self.history)(root, sha)
    }

    fn can_install(&self) -> bool {
        can_install_here()
    }
}
