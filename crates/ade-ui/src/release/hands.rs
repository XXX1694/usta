use std::io;
use std::path::PathBuf;
use std::sync::Arc;

use ade_release::{Fault, Going, Offer, Place, Plan, Signer, Staged, Web};

use crate::demo;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Itself,
    Unsigned,
    Elsewhere,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Brought {
    Staged(Staged),
    Image(PathBuf),
}

type Finds = dyn Fn() -> Way + Send + Sync;
type Brings = dyn Fn(&Offer, Way, &Going) -> Result<Brought, Fault> + Send + Sync;
type Begins = dyn Fn(&Staged) -> io::Result<()> + Send + Sync;

#[derive(Clone)]
pub struct Hands {
    pub finds: Arc<Finds>,
    pub brings: Arc<Brings>,
    pub begins: Arc<Begins>,
}

#[derive(Clone, Debug)]
pub(crate) struct Grounds {
    pub web: Web,
    pub signer: Signer,
    pub room: PathBuf,
    pub lock: PathBuf,
    pub program: PathBuf,
    pub arguments: Vec<String>,
}

impl Grounds {
    fn way(&self) -> Way {
        if let Err(Fault::Elsewhere(_)) = Place::of(&self.program) {
            return Way::Elsewhere;
        }
        let bundle = demo::bundle_of(&self.program);
        match bundle.is_some_and(|bundle| self.signer.has_signed(&bundle)) {
            true => Way::Itself,
            false => Way::Unsigned,
        }
    }

    fn bring(&self, offer: &Offer, way: Way, going: &Going) -> Result<Brought, Fault> {
        let (room, signer) = (self.room.as_path(), &self.signer);
        if way != Way::Itself {
            let image = ade_release::fetch(&self.web, offer, room, going)?;
            ade_release::examine(&image, offer, signer, room)?;
            return Ok(Brought::Image(image));
        }
        let place = Place::of(&self.program)?;
        let image = ade_release::fetch(&self.web, offer, room, going)?;
        let staged = ade_release::stage(&image, offer, &place, signer, room, going)?;
        Ok(Brought::Staged(staged))
    }

    fn begin(&self, staged: &Staged) -> io::Result<()> {
        let arguments = self.arguments.clone();
        Plan::of(staged, &self.room, &self.lock, arguments).begin(&self.program)
    }
}

impl Hands {
    pub(crate) fn of(grounds: Grounds) -> Self {
        let grounds = Arc::new(grounds);
        let (finds, brings, begins) = (Arc::clone(&grounds), Arc::clone(&grounds), grounds);
        Self {
            finds: Arc::new(move || finds.way()),
            brings: Arc::new(move |offer, way, going| brings.bring(offer, way, going)),
            begins: Arc::new(move |staged| begins.begin(staged)),
        }
    }
}
