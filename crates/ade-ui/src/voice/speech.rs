use ade_voice::{Door, FetchFail, Going, HearFail, Lang, Listening, Pack, Told};

pub trait Listens: Send {
    fn told(&self) -> Told;
    fn stops(&self);
    fn does_without(&self);
}

pub trait Speech: Send + Sync {
    fn is_ready_for(&self, lang: Lang) -> bool;
    fn readies(&self, lang: Lang, going: &Going) -> Result<(), FetchFail>;
    fn listens(&self, first: Lang) -> Result<Box<dyn Listens>, HearFail>;
    fn forgets(&self, pack: Pack);
}

impl Listens for Listening {
    fn told(&self) -> Told {
        Listening::told(self)
    }

    fn stops(&self) {
        Listening::stops(self);
    }

    fn does_without(&self) {
        Listening::does_without(self);
    }
}

impl Speech for Door {
    fn is_ready_for(&self, lang: Lang) -> bool {
        Door::is_ready_for(self, lang)
    }

    fn readies(&self, lang: Lang, going: &Going) -> Result<(), FetchFail> {
        Door::readies(self, lang, going)
    }

    fn listens(&self, first: Lang) -> Result<Box<dyn Listens>, HearFail> {
        Door::listens(self, first).map(|listening| Box::new(listening) as Box<dyn Listens>)
    }

    fn forgets(&self, pack: Pack) {
        Door::forgets(self, pack);
    }
}
