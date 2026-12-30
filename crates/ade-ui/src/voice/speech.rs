use ade_voice::{Door, FetchFail, Going, HearFail, Hearing, Pack, SayFail};

pub trait Speech: Send + Sync {
    fn has(&self, pack: Pack) -> bool;
    fn ensure(&self, pack: Pack, going: &Going) -> Result<(), FetchFail>;
    fn hear(&self) -> Result<Hearing, HearFail>;
    fn recognize(&self, pack: Pack, lang: &str, pcm: &[f32]) -> Result<String, SayFail>;
    fn forget(&self, pack: Pack);
}

impl Speech for Door {
    fn has(&self, pack: Pack) -> bool {
        Door::has(self, pack)
    }

    fn ensure(&self, pack: Pack, going: &Going) -> Result<(), FetchFail> {
        Door::ensure(self, pack, going)
    }

    fn hear(&self) -> Result<Hearing, HearFail> {
        Door::hear(self)
    }

    fn recognize(&self, pack: Pack, lang: &str, pcm: &[f32]) -> Result<String, SayFail> {
        Door::recognize(self, pack, lang, pcm)
    }

    fn forget(&self, pack: Pack) {
        Door::forget(self, pack);
    }
}
