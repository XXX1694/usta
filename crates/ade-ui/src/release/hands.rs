use std::io;
use std::path::PathBuf;
use std::sync::Arc;

use ade_release::{Errand, Fault, Going, Offer, Phase, Place, Plan, Release, Signer, Staged, Web};

use super::{Heard, network};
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
type Begins = dyn Fn(&Staged, Errand) -> io::Result<()> + Send + Sync;
type MayLoad = dyn Fn() -> bool + Send + Sync;
type Forgets = dyn Fn() + Send + Sync;

#[derive(Clone)]
pub struct Hands {
    pub finds: Arc<Finds>,
    pub brings: Arc<Brings>,
    pub begins: Arc<Begins>,
    pub may_load: Arc<MayLoad>,
    pub forgets: Arc<Forgets>,
    pub room: Option<PathBuf>,
}

impl Default for Hands {
    fn default() -> Self {
        Self {
            finds: Arc::new(|| Way::Elsewhere),
            brings: Arc::new(|_, _, _| Err(Fault::Cancelled)),
            begins: Arc::new(|_, _| Ok(())),
            may_load: Arc::new(|| true),
            forgets: Arc::new(|| {}),
            room: None,
        }
    }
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
            going.shows(Phase::Image);
            ade_release::examine(&image, offer, signer, room)?;
            return Ok(Brought::Image(image));
        }
        let place = Place::of(&self.program)?;
        let image = ade_release::fetch(&self.web, offer, room, going)?;
        let staged = ade_release::stage(&image, offer, &place, signer, room, going)?;
        going.shows(Phase::Trial);
        staged.begins()?;
        Ok(Brought::Staged(staged))
    }

    fn begin(&self, staged: &Staged, errand: Errand) -> io::Result<()> {
        let arguments = self.arguments.clone();
        Plan::of(staged, errand, &self.room, &self.lock, arguments).begin(&self.program)
    }
}

impl Hands {
    pub(crate) fn of(grounds: Grounds) -> Self {
        let grounds = Arc::new(grounds);
        let room = grounds.room.clone();
        let (finds, brings) = (Arc::clone(&grounds), Arc::clone(&grounds));
        let (begins, forgets) = (Arc::clone(&grounds), grounds);
        Self {
            finds: Arc::new(move || finds.way()),
            brings: Arc::new(move |offer, way, going| brings.bring(offer, way, going)),
            begins: Arc::new(move |staged, errand| begins.begin(staged, errand)),
            may_load: Arc::new(network::is_free),
            forgets: Arc::new(move || ade_release::forget(&forgets.room)),
            room: Some(room),
        }
    }
}

pub(super) fn offer_in(heard: &Heard, here: &Release) -> Result<Offer, Fault> {
    let answer = match heard {
        Heard::Answer(answer) => answer,
        Heard::Refused => return Err(Fault::Refused),
        Heard::Nobody => return Err(Fault::Stopped { at: 0 }),
    };
    Offer::from_answer(answer)
        .filter(|offer| offer.release.is_newer_than(here))
        .ok_or(Fault::AnotherVersion)
}
