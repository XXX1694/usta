use std::sync::{Arc, PoisonError, RwLock};

use ade_core::SessionId;

use crate::toolbox::Toolbox;

pub trait Workshop: Send + Sync + 'static {
    fn plans(&self, session: SessionId, phone: &str) -> Result<String, String>;

    fn runs(&self, session: SessionId, phone: &str, line: &str) -> Result<(), String>;

    fn printed(&self, session: SessionId) -> Option<String>;
}

#[derive(Default)]
pub(crate) struct Shop(RwLock<Option<Arc<dyn Workshop>>>);

const NOBODY_RUNS: &str = "The project cannot be run from here. Ask the person to press Run.";

impl Shop {
    pub(super) fn open(&self) -> Result<Arc<dyn Workshop>, String> {
        let shop = self.0.read().unwrap_or_else(PoisonError::into_inner);
        shop.clone().ok_or_else(|| NOBODY_RUNS.to_owned())
    }
}

impl Toolbox {
    pub fn use_workshop(&self, shop: Arc<dyn Workshop>) {
        let place = &self.shared.shop.0;
        *place.write().unwrap_or_else(PoisonError::into_inner) = Some(shop);
    }
}
